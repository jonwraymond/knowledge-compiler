//! Glue from the front door to `wikiskill-eval-rs`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut baseline: Option<String> = None;
    let mut candidate: Option<String> = None;
    let mut suite: Option<String> = None;
    let mut max_bytes: i64 = 32768;
    let mut max_bytes_raw: Option<String> = None;
    let mut vault: Option<String> = None;
    let mut apply_impact = false;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--baseline-skill" | "--candidate-skill" | "--eval-suite" | "--max-bytes"
            | "--vault" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--baseline-skill" => baseline = Some(value),
                    "--candidate-skill" => candidate = Some(value),
                    "--eval-suite" => suite = Some(value),
                    "--max-bytes" => {
                        max_bytes_raw = Some(value.clone());
                        max_bytes = common::parse_py_int_saturating(&value)?;
                    }
                    _ => vault = Some(value),
                }
            }
            "--apply-impact" => apply_impact = true,
            "--json" => as_json = true,
            _ if word.starts_with("--baseline-skill=") => {
                baseline = Some(word["--baseline-skill=".len()..].to_string());
            }
            _ if word.starts_with("--candidate-skill=") => {
                candidate = Some(word["--candidate-skill=".len()..].to_string());
            }
            _ if word.starts_with("--eval-suite=") => {
                suite = Some(word["--eval-suite=".len()..].to_string());
            }
            _ if word.starts_with("--max-bytes=") => {
                let value = word["--max-bytes=".len()..].to_string();
                max_bytes_raw = Some(value.clone());
                max_bytes = common::parse_py_int_saturating(&value)?;
            }
            _ if word.starts_with("--vault=") => {
                vault = Some(word["--vault=".len()..].to_string());
            }
            _ => return None,
        }
        i += 1;
    }
    let baseline = baseline?;
    let candidate = candidate?;
    let suite = suite?;
    let (report, code) = match wikiskill_eval_rs::port::evaluate_skill_update(
        Value::String(baseline),
        Value::String(candidate),
        Value::String(suite),
        max_bytes,
        vault.map(Value::String),
        apply_impact,
    ) {
        Ok(Value::Object(mut map)) => match map.remove("$tuple") {
            Some(Value::Array(mut items)) if items.len() == 2 => {
                let code = items.pop().and_then(|v| v.as_i64()).unwrap_or(0) as u8;
                (items.pop().unwrap_or(Value::Null), code)
            }
            _ => return None,
        },
        Ok(_) => return None,
        Err(err) => {
            let (kind, message) = err.split_once(": ").unwrap_or(("", err.as_str()));
            let expected = matches!(
                kind,
                "FileNotFoundError"
                    | "ValueError"
                    | "JSONDecodeError"
                    | "RuntimeError"
                    | "OSError"
                    | "PermissionError"
                    | "IsADirectoryError"
            );
            if !expected && !kind.is_empty() {
                return None;
            }
            let text = if kind.is_empty() {
                err.as_str()
            } else {
                message
            };
            if as_json {
                let payload = json!({"success": false, "error": text});
                println!("{}", common::py_json_dumps(&payload, true, Some(2)));
            } else {
                eprintln!("Error: {text}");
            }
            return Some(ExitCode::from(2));
        }
    };
    if as_json {
        let mut rendered = common::py_json_dumps(&report, true, Some(2));
        if let Some(raw) = &max_bytes_raw
            && raw.trim().parse::<i64>().is_err()
            && let Some(original) = max_bytes_raw.as_deref().map(str::trim)
        {
            rendered = rendered.replace(
                &format!("\"max_bytes\": {max_bytes}"),
                &format!("\"max_bytes\": {original}"),
            );
        }
        println!("{rendered}");
    } else {
        let decision = report.get("decision").and_then(Value::as_str).unwrap_or("");
        let bp = report
            .get("baseline_passed")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let cp = report
            .get("candidate_passed")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let total = report
            .get("total_cases")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let regressions = report
            .get("regressions")
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        let isolation = report
            .get("isolation_violations")
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        println!(
            "WikiSkill Eval [{decision}]: baseline {bp}/{total} -> candidate {cp}/{total} (regressions={regressions}, isolation_violations={isolation})"
        );
        if let Some(ledger) = report.get("impact_ledger_updated").and_then(Value::as_str) {
            println!("Updated ledger: {ledger}");
        }
    }
    Some(ExitCode::from(code))
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
