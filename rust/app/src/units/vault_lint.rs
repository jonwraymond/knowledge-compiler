//! Glue from the front door to `vault-lint-rs`.

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

fn int_of(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn str_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn arr_of<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

fn py_or<'a>(value: &'a Value, key: &str, fallback: &'a str) -> &'a str {
    match value.get(key).and_then(Value::as_str) {
        Some(s) if !s.is_empty() => s,
        _ => fallback,
    }
}

fn print_report(results: &Value, auto_fix: bool, strict: bool) {
    let ep = results
        .get("epistemic_edge_counts")
        .cloned()
        .unwrap_or(json!({}));
    let tt = results
        .get("trust_tier_counts")
        .cloned()
        .unwrap_or(json!({}));
    let total_ep: i64 = ep
        .as_object()
        .map(|m| m.values().filter_map(Value::as_i64).sum())
        .unwrap_or(0);
    let sep60 = "=".repeat(60);
    let dash60 = "-".repeat(60);
    println!("{sep60}");
    println!("🔍 OKF v0.3 Knowledge Compiler Vault Audit Report");
    println!("{sep60}");
    let bver = py_or(results, "bundle_okf_version", "legacy/0.2");
    let broot = py_or(results, "bundle_root", ".");
    let cdir = py_or(results, "concepts_dir", "wiki");
    println!(
        "📁 Vault Path: {} (OKF Bundle Root: {}, Concepts: {}/, Spec: {})",
        str_of(results, "vault_path"),
        broot,
        cdir,
        bver
    );
    println!(
        "📄 Total Markdown Files: {}",
        int_of(results, "total_markdown_files")
    );
    println!(
        "📚 Total Wiki Concepts: {}",
        int_of(results, "total_wiki_notes")
    );
    println!(
        "🛡️ Trust Tiers (OKF §5.3): human-reviewed={}, machine-confirmed={}, unverified={}",
        int_of(&tt, "human-reviewed"),
        int_of(&tt, "machine-confirmed"),
        int_of(&tt, "unverified")
    );
    println!(
        "🧭 Explicit 5-Way Epistemic Frontmatter Edges: {total_ep} (CORROBORATES={}, COMPLEMENTS={}, EXTENDS={}, CONTRADICTS={}, SUPERSEDES={})",
        int_of(&ep, "CORROBORATES"),
        int_of(&ep, "COMPLEMENTS"),
        int_of(&ep, "EXTENDS"),
        int_of(&ep, "CONTRADICTS"),
        int_of(&ep, "SUPERSEDES")
    );
    println!("{dash60}");

    let migrated = arr_of(results, "migrated_v03_files");
    if !migrated.is_empty() {
        println!("🚀 Migrated Vault Files to OKF v0.3 ({}):", migrated.len());
        for mv in migrated {
            if let Some(s) = mv.as_str() {
                println!("   • {s}");
            }
        }
    }
    let portable = arr_of(results, "portable_links_files");
    if !portable.is_empty() {
        println!(
            "🔗 Converted Links to Portable OKF Markdown ({}):",
            portable.len()
        );
        for plf in portable {
            if let Some(s) = plf.as_str() {
                println!("   • {s}");
            }
        }
    }
    let migrated_sources = arr_of(results, "migrated_sources_files");
    if !migrated_sources.is_empty() {
        println!(
            "🔄 Migrated Legacy String Sources to {{id, resource}} ({}):",
            migrated_sources.len()
        );
        for mf in migrated_sources {
            if let Some(s) = mf.as_str() {
                println!("   • {s}");
            }
        }
    }

    let strict_passed = results
        .get("strict_passed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if strict_passed {
        println!(
            "✨ 100% HEALTHY! All links resolve, OKF conformance passes, and index is synchronized."
        );
    } else {
        let ce = arr_of(results, "conformance_errors");
        if !ce.is_empty() {
            println!("❌ OKF v0.3 Conformance Errors ({}):", ce.len());
            for err in ce {
                println!("   • [{}] {}", str_of(err, "file"), str_of(err, "message"));
            }
        }
        let bl = arr_of(results, "broken_links");
        if !bl.is_empty() {
            println!("❌ Broken Links ({}):", bl.len());
            for b in bl {
                let tgt = str_of(b, "target");
                let formatted = if tgt.to_lowercase().ends_with(".md") {
                    tgt.to_string()
                } else {
                    format!("[[{tgt}]]")
                };
                println!("   • [{}] -> {formatted}", str_of(b, "source"));
            }
        }
        let wp = arr_of(results, "wanted_pages");
        if !wp.is_empty() {
            println!("📌 Wanted Pages (Ranked by Inbound Refs, {}):", wp.len());
            for w in wp {
                let sources = arr_of(w, "sources");
                let preview_items: Vec<&str> =
                    sources.iter().take(5).filter_map(Value::as_str).collect();
                let mut preview = preview_items.join(", ");
                if sources.len() > 5 {
                    preview.push_str(&format!(", +{} more", sources.len() - 5));
                }
                println!(
                    "   • [[{}]] ({} inbound: {preview})",
                    str_of(w, "target"),
                    int_of(w, "inbound_count")
                );
            }
        }
        let tv = arr_of(results, "table_invariant_violations");
        if !tv.is_empty() {
            println!(
                "⚠️ Table Wikilink Pipe Invariant Violations ({}):",
                tv.len()
            );
            for v in tv {
                println!(
                    "   • [{}] {}  (Should be: {})",
                    str_of(v, "file"),
                    str_of(v, "snippet"),
                    str_of(v, "fix")
                );
            }
            let fixed = arr_of(results, "fixed_files");
            if auto_fix && !fixed.is_empty() {
                println!("   ⚡ Automatically fixed in {} files!", fixed.len());
            }
        }
        let sn = arr_of(results, "stale_notes");
        if !sn.is_empty() {
            let label = if strict { "❌" } else { "⚠️" };
            println!("{label} Stale Notes (now >= stale_after, {}):", sn.len());
            for s in sn {
                println!(
                    "   • {} (stale_after: {})",
                    str_of(s, "file"),
                    str_of(s, "stale_after")
                );
            }
        }
        let ln = arr_of(results, "legacy_sources_notes");
        if !ln.is_empty() {
            println!(
                "ℹ️ Legacy String `sources:` Notice (use --fix --migrate-sources, {}):",
                ln.len()
            );
            for s in ln {
                if let Some(s) = s.as_str() {
                    println!("   • {s}");
                }
            }
        }
        let df = arr_of(results, "dangling_footnotes");
        if !df.is_empty() {
            println!("⚠️ Dangling Footnote Citations ({}):", df.len());
            for d in df {
                println!("   • [{}] [^{}]", str_of(d, "file"), str_of(d, "label"));
            }
        }
        let ww = arr_of(results, "workspace_profile_warnings");
        if !ww.is_empty() {
            println!("⚠️ Workspace Profile Warnings ({}):", ww.len());
            for w in ww {
                println!("   • [{}] {}", str_of(w, "file"), str_of(w, "message"));
            }
        }
        let orphan = arr_of(results, "orphan_notes");
        if !orphan.is_empty() {
            println!("ℹ️ Orphan Notes (0 inbound links, {}):", orphan.len());
            for o in orphan {
                if let Some(s) = o.as_str() {
                    println!("   • {s}");
                }
            }
        }
        let mfi = arr_of(results, "missing_from_index");
        if !mfi.is_empty() {
            println!("ℹ️ Notes not mentioned in index.md ({}):", mfi.len());
            for m in mfi {
                if let Some(s) = m.as_str() {
                    println!("   • {s}");
                }
            }
        }
    }

    let sv = arr_of(results, "stale_verification_notes");
    if !sv.is_empty() {
        println!(
            "ℹ️ Stale Verifications (verified.at < generated.at, OKF v0.3 §5.3, {}):",
            sv.len()
        );
        for s in sv {
            if let Some(s) = s.as_str() {
                println!("   • {s}");
            }
        }
    }
    let ss = arr_of(results, "stale_syntheses");
    if !ss.is_empty() {
        let label = if results
            .get("strict_drift")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            "❌"
        } else {
            "⚠️"
        };
        println!("{label} Synthesis Drift Detected ({}):", ss.len());
        for s in ss {
            let deps: Vec<String> = arr_of(s, "newer_dependencies")
                .iter()
                .map(|d| format!("{} (updated {})", str_of(d, "file"), str_of(d, "updated")))
                .collect();
            println!(
                "   • {} (synthesis date {}): {}",
                str_of(s, "file"),
                str_of(s, "synthesis_date"),
                deps.join(", ")
            );
        }
    }
    let um = arr_of(results, "unlinked_mentions");
    if !um.is_empty() {
        println!("🔗 Unlinked Plain-Text Mentions ({}):", um.len());
        for m in um.iter().take(50) {
            let target = str_of(m, "target");
            let stem = Path::new(target)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| target.to_string());
            println!(
                "   • [{}:{}] '{}' -> [[{}]]",
                str_of(m, "file"),
                int_of(m, "line"),
                str_of(m, "matched_term"),
                stem
            );
        }
        if um.len() > 50 {
            println!("   • ... and {} more", um.len() - 50);
        }
    }
    if results
        .get("okf_upstream")
        .map(|v| !v.is_null())
        .unwrap_or(false)
    {
        println!("{dash60}");
    }
    println!("{sep60}");
}

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut vault_arg: Option<String> = None;
    let mut auto_fix = false;
    let mut migrate_sources = false;
    let mut migrate_v03 = false;
    let mut portable_links = false;
    let mut strict = false;
    let mut strict_drift = false;
    let mut mentions = false;
    let mut dedup_manifest: Option<String> = None;
    let mut apply_manifest: Option<String> = None;
    let mut approve_human: Option<String> = None;
    let mut actor: Option<String> = None;
    let mut check_okf_upstream = false;
    let mut as_json = false;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--dedup-manifest" | "--apply-manifest" | "--approve-human" | "--actor" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--dedup-manifest" => dedup_manifest = Some(value),
                    "--apply-manifest" => apply_manifest = Some(value),
                    "--approve-human" => approve_human = Some(value),
                    _ => actor = Some(value),
                }
            }
            "--fix" => auto_fix = true,
            "--migrate-sources" => migrate_sources = true,
            "--migrate-v03" => migrate_v03 = true,
            "--portable-links" => portable_links = true,
            "--strict" => strict = true,
            "--strict-drift" => strict_drift = true,
            "--mentions" => mentions = true,
            "--check-okf-upstream" => check_okf_upstream = true,
            "--json" => as_json = true,
            _ if word.starts_with("--dedup-manifest=") => {
                dedup_manifest = Some(word["--dedup-manifest=".len()..].to_string());
            }
            _ if word.starts_with("--apply-manifest=") => {
                apply_manifest = Some(word["--apply-manifest=".len()..].to_string());
            }
            _ if word.starts_with("--approve-human=") => {
                approve_human = Some(word["--approve-human=".len()..].to_string());
            }
            _ if word.starts_with("--actor=") => {
                actor = Some(word["--actor=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() > 1 {
        return None;
    }
    vault_arg = positionals.into_iter().next();
    let _ = actor;
    if approve_human.is_some() || apply_manifest.is_some() {
        return None;
    }
    if check_okf_upstream {
        return None;
    }
    let v_root: Value = if let Some(v) = &vault_arg {
        Value::String(v.clone())
    } else {
        let cwd = std::env::current_dir().ok()?;
        match vault_lint_rs::port::find_vault_root(Value::String(
            cwd.to_string_lossy().into_owned(),
        )) {
            Ok(v) => v,
            Err(_) => return None,
        }
    };
    if let Some(manifest) = &dedup_manifest {
        if manifest.is_empty() {
            return None;
        }
        let res = match vault_lint_rs::port::generate_dedup_manifest(
            v_root,
            Value::String(manifest.clone()),
        ) {
            Ok(v) => v,
            Err(_) => return None,
        };
        let success = res.get("success").and_then(Value::as_bool).unwrap_or(false);
        if as_json {
            println!("{}", common::py_json_dumps(&res, true, Some(2)));
        } else if success {
            println!(
                "📋 Wrote {} dedup proposal(s) to {}",
                int_of(&res, "proposal_count"),
                str_of(&res, "manifest_path")
            );
        } else {
            eprintln!(
                "❌ Error: {}",
                res.get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("Dedup scan failed")
            );
        }
        return Some(if success {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(2)
        });
    }
    let res = match vault_lint_rs::port::run_vault_lint(
        v_root,
        auto_fix,
        as_json,
        check_okf_upstream,
        strict,
        migrate_sources,
        migrate_v03,
        portable_links,
        strict_drift,
        mentions,
    ) {
        Ok(v) => v,
        Err(_) => return None,
    };
    let success = res.get("success").and_then(Value::as_bool).unwrap_or(false);
    if !success {
        let error = res.get("error").and_then(Value::as_str).unwrap_or("");
        if as_json {
            println!("{}", common::py_json_dumps(&res, true, Some(2)));
        } else {
            eprintln!("❌ Error: {error}");
        }
        return Some(ExitCode::from(2));
    }
    if as_json {
        println!("{}", common::py_json_dumps(&res, true, Some(2)));
    } else {
        print_report(&res, auto_fix, strict);
    }
    let healthy = res
        .get("is_healthy")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !healthy {
        return Some(ExitCode::from(1));
    }
    if strict
        && !res
            .get("strict_passed")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return Some(ExitCode::from(1));
    }
    if strict_drift
        && !res
            .get("strict_drift_passed")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return Some(ExitCode::from(1));
    }
    Some(ExitCode::SUCCESS)
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
