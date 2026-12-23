//! `subprocess.run(capture_output=True, text=True)` as `run_cmd` calls it.
//!
//! `cwd` is passed as `str(cwd)`, so a non-string argument becomes Python's
//! `str()` of it and the error message quotes that. Errors carry CPython's
//! `[Errno N] ...` text with `repr()` of the offending filename, and the
//! result is the `CompletedProcess` `vars()` shape the recorder encodes as
//! `{"$object": "CompletedProcess", "attrs": {...}}`.

use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::pypath::{marker_path, py_type_name};
use super::pystr::py_repr_str;
use super::pytext::{py_splitlines, py_strip};

/// The parts of a `subprocess.CompletedProcess` result the source reads.
#[derive(Clone, Debug)]
pub struct ProcResult {
    pub returncode: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ProcResult {
    /// `vars(CompletedProcess)`: `args`, `returncode`, `stdout`, `stderr`.
    pub fn to_value(&self, args: &[String]) -> Value {
        let args_value: Vec<Value> = args.iter().cloned().map(Value::String).collect();
        json!({
            "$object": "CompletedProcess",
            "attrs": {
                "args": args_value,
                "returncode": self.returncode,
                "stdout": self.stdout,
                "stderr": self.stderr,
            },
        })
    }
}

/// `repr(filename)` for an OSError message.
fn py_errno(errno: i32, repr_name: &str, fallback: &str) -> String {
    let (class, text) = match errno {
        2 => ("FileNotFoundError", "No such file or directory"),
        13 => ("PermissionError", "Permission denied"),
        20 => ("NotADirectoryError", "Not a directory"),
        21 => ("IsADirectoryError", "Is a directory"),
        22 => ("OSError", "Invalid argument"),
        36 => ("OSError", "File name too long"),
        _ => ("OSError", fallback),
    };
    format!("{class}: [Errno {errno}] {text}: {repr_name}")
}

fn exec_error(errno: i32, filename: &str) -> String {
    py_errno(errno, &py_repr_str(filename), "Unknown error")
}

fn check_cwd(path: &str) -> Result<(), String> {
    match std::fs::metadata(path) {
        Ok(md) if md.is_dir() => Ok(()),
        Ok(_) => Err(exec_error(20, path)),
        Err(e) => Err(exec_error(e.raw_os_error().unwrap_or(2), path)),
    }
}

/// `subprocess._execute_child`'s `os.execvpe` search over `PATH`.
fn resolve_program(program: &str) -> Result<String, String> {
    if program.is_empty() {
        return Err(exec_error(13, program));
    }
    if program.contains('/') {
        return match std::fs::metadata(program) {
            Ok(md) if md.is_dir() => Err(exec_error(13, program)),
            Ok(md) if md.permissions().mode() & 0o111 == 0 => Err(exec_error(13, program)),
            Ok(_) => Ok(program.to_string()),
            Err(e) => Err(exec_error(e.raw_os_error().unwrap_or(2), program)),
        };
    }
    let path = std::env::var("PATH").unwrap_or_default();
    let mut first_errno: Option<(i32, String)> = None;
    for dir in path.split(':') {
        if dir.is_empty() {
            continue;
        }
        let candidate = std::path::Path::new(dir).join(program);
        if let Ok(md) = std::fs::metadata(&candidate) {
            if md.is_dir() {
                first_errno.get_or_insert((13, candidate.to_string_lossy().to_string()));
                continue;
            }
            if md.permissions().mode() & 0o111 != 0 {
                return Ok(candidate.to_string_lossy().to_string());
            }
            first_errno.get_or_insert((13, candidate.to_string_lossy().to_string()));
        }
    }
    match first_errno {
        Some((errno, name)) => Err(exec_error(errno, &name)),
        None => Err(exec_error(2, program)),
    }
}

/// `env.update(extra_env)` on the copied environment.
fn apply_extra_env(
    env: &mut Vec<(std::ffi::OsString, std::ffi::OsString)>,
    extra_env: &Value,
) -> Result<(), String> {
    let set = |env: &mut Vec<(std::ffi::OsString, std::ffi::OsString)>,
               k: &str,
               v: &Value|
     -> Result<(), String> {
        let value = match v {
            Value::String(s) => s.clone(),
            other => match marker_path(other) {
                Some(p) => p.to_string_lossy().to_string(),
                None => {
                    return Err(format!(
                        "TypeError: expected str, bytes or os.PathLike object, not {}",
                        py_type_name(other)
                    ));
                }
            },
        };
        let key = std::ffi::OsString::from(k);
        let value = std::ffi::OsString::from(value);
        if let Some(slot) = env.iter_mut().find(|(ek, _)| *ek == key) {
            slot.1 = value;
        } else {
            env.push((key, value));
        }
        Ok(())
    };
    match extra_env {
        Value::Object(map) => {
            for (k, v) in map {
                set(env, k, v)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let Value::Array(pair) = item else {
                    return Err(format!(
                        "ValueError: dictionary update sequence element #{i} has length 1; 2 is required"
                    ));
                };
                if pair.len() != 2 || pair[0].as_str().is_none() {
                    return Err(format!(
                        "ValueError: dictionary update sequence element #{i} has length {}; 2 is required",
                        pair.len()
                    ));
                }
                set(env, pair[0].as_str().unwrap_or_default(), &pair[1])?;
            }
            Ok(())
        }
        Value::String(s) => {
            if s.is_empty() {
                Ok(())
            } else {
                Err(
                    "ValueError: dictionary update sequence element #0 has length 1; 2 is required"
                        .to_string(),
                )
            }
        }
        _ => Ok(()),
    }
}

/// The `run_cmd` port: `subprocess.run` with capture and a timeout.
pub fn run_cmd(
    args: Vec<String>,
    cwd: Value,
    timeout: i64,
    extra_env: Option<Value>,
) -> Result<ProcResult, String> {
    let cwd_str = super::pypath::value_string(&cwd);
    if args.is_empty() {
        return Err("IndexError: list index out of range".to_string());
    }
    check_cwd(&cwd_str)?;
    let program = resolve_program(&args[0])?;

    let mut env: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os().collect();
    if !env.iter().any(|(k, _)| k == "GIT_TERMINAL_PROMPT") {
        env.push((
            std::ffi::OsString::from("GIT_TERMINAL_PROMPT"),
            std::ffi::OsString::from("0"),
        ));
    }
    if let Some(extra) = extra_env.as_ref().filter(|v| super::pystr::py_truthy(v)) {
        apply_extra_env(&mut env, extra)?;
    }

    let mut command = Command::new(&program);
    command.arg0(&args[0]);
    command.args(&args[1..]);
    command.current_dir(&cwd_str);
    command.env_clear();
    command.envs(env);
    command.stdin(Stdio::inherit());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|e| {
        let errno = e.raw_os_error().unwrap_or(2);
        exec_error(errno, &program)
    })?;
    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();
    let out_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(pipe) = stdout_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let err_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(pipe) = stderr_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let mut timed_out = timeout <= 0;
    if timeout <= 0 {
        let _ = child.kill();
    }
    let mut status: Option<std::process::ExitStatus> = None;
    if !timed_out {
        let deadline = Instant::now() + Duration::from_secs_f64(timeout as f64);
        loop {
            match child.try_wait() {
                Ok(Some(st)) => {
                    status = Some(st);
                    break;
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        timed_out = true;
                        let _ = child.kill();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(_) => {
                    let _ = child.kill();
                    break;
                }
            }
        }
    }
    if status.is_none() {
        status = child.wait().ok();
    }
    let out_bytes = out_reader.join().unwrap_or_default();
    let err_bytes = err_reader.join().unwrap_or_default();
    let stdout = String::from_utf8_lossy(&out_bytes).to_string();
    let stderr = String::from_utf8_lossy(&err_bytes).to_string();

    if timed_out {
        // `subprocess.TimeoutExpired(cmd, timeout)`: the binding builds the
        // instance from the command list and the timeout it prints.
        let args_json = serde_json::to_string(&args).unwrap_or_default();
        return Err(format!("TimeoutExpired: {args_json}\u{1f}{timeout}"));
    }
    let returncode = status.and_then(|s| s.code()).unwrap_or(-9);
    Ok(ProcResult {
        returncode,
        stdout,
        stderr,
    })
}

/// Whether the trimmed output is non-empty.
pub fn has_output(proc: &ProcResult) -> bool {
    !py_strip(&proc.stdout).is_empty()
}

/// `list` of non-empty stripped lines, as `splitlines()` gives them.
pub fn stripped_lines(text: &str) -> Vec<String> {
    py_splitlines(text)
        .into_iter()
        .map(|l| py_strip(&l).to_string())
        .filter(|l| !l.is_empty())
        .collect()
}
