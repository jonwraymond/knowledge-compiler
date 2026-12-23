//! Glue from the front door to `analyze-trace-rs`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut transcript_opt: Option<String> = None;
    let mut error_log: Option<String> = None;
    let mut propose = false;
    let mut proposal_dir: Option<String> = None;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--transcript" | "-t" | "--error-log" | "-e" | "--proposal-dir" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--transcript" | "-t" => transcript_opt = Some(value),
                    "--error-log" | "-e" => error_log = Some(value),
                    _ => proposal_dir = Some(value),
                }
            }
            "--propose" => propose = true,
            "--json" => {}
            _ if word.starts_with("--transcript=") => {
                transcript_opt = Some(word["--transcript=".len()..].to_string());
            }
            _ if word.starts_with("--error-log=") => {
                error_log = Some(word["--error-log=".len()..].to_string());
            }
            _ if word.starts_with("--proposal-dir=") => {
                proposal_dir = Some(word["--proposal-dir=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() > 1 {
        return None;
    }
    let transcript = transcript_opt.or_else(|| positionals.into_iter().next());
    if transcript.is_none() && error_log.is_none() {
        return None;
    }
    analyze_trace_rs::port::enable_hook_redaction();
    let report = match analyze_trace_rs::port::analyze_transcript(
        transcript.map(Value::String),
        error_log.map(Value::String),
        propose,
        proposal_dir.map(Value::String),
    ) {
        Ok(report) => report,
        Err(err) if err == "SystemExit: 1" => return Some(ExitCode::from(1)),
        Err(err) if err.starts_with("SystemExit: ") => {
            let code = err["SystemExit: ".len()..].parse::<u8>().unwrap_or(1);
            return Some(ExitCode::from(code));
        }
        Err(err) if err.starts_with("ValueError: ") => {
            eprintln!("Error: {}", &err["ValueError: ".len()..]);
            return Some(ExitCode::from(2));
        }
        Err(_) => return None,
    };
    println!("{}", common::py_json_dumps(&report, true, Some(2)));
    Some(ExitCode::SUCCESS)
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
