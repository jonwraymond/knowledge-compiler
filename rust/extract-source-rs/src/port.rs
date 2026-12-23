//! The Rust port of `skills/ingest/scripts/extract_source.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything
//! refresh` to regenerate the bindings. `rust-anything diff` checks behavior
//! against what the source recorded.
//!
//! `main` stays in Python (a command-line entry point). The private helpers
//! (`_xml_local_name`, `_read_member_bytes`, `_safe_parse_xml`,
//! `_extract_pptx_stdlib`, `_extract_docx_stdlib`, `_extract_xlsx_stdlib`)
//! are ported beside this file: `port/zipread.rs` reads OOXML ZIP archives
//! and implements `validate_safe_ooxml_zip`, `port/xml.rs` parses XML,
//! `port/html.rs` is `_HTMLTextExtractor`, `port/ooxml.rs` extracts
//! PPTX/DOCX/XLSX, `port/pdf.rs` reads PDFs and `port/csv.rs` parses CSV.
//!
//! Three generated files carry additions this port needs: `src/pyconv.rs`
//! and the Python shim get the `$path` marker additions from
//! `python3 rust/tools/kc_generated.py`; `src/lib.rs`'s `error` maps the OS
//! classes `open`/`mkdir`/`Path.stat` raise (`FileNotFoundError`,
//! `FileExistsError`, `PermissionError`, `NotADirectoryError`,
//! `IsADirectoryError`, `OSError`). Re-apply both after `rust-anything
//! refresh`, and format the patched `Path` check in `src/pyconv.rs` as a
//! let-chain so clippy stays clean.

#![forbid(unsafe_code)]

mod csv;
mod html;
mod ooxml;
mod pdf;
mod util;
mod xml;
mod zipread;

use std::path::{Path, PathBuf};

use kc_vault_shared::pypath::{
    marker_path, path_from_any, path_join_str, path_marker, path_method, pure_path_string,
    py_expanduser, py_home_dir, py_resolve,
};
use kc_vault_shared::pystr::py_truthy;
use kc_vault_shared::pytext::py_strip;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const MAX_URL_BYTES: u64 = 20 * 1024 * 1024;

fn error_text_for_read(err: &std::io::Error, path: &str) -> String {
    util::io_error(err, path)
}

fn os_error_for_fd() -> String {
    "OSError: [Errno 9] Bad file descriptor".to_string()
}

fn value_type_name(value: &Value) -> String {
    util::py_type_name(value)
}

fn exc_display(text: &str) -> String {
    if let Some((kind, rest)) = text.split_once(": ")
        && (kind.ends_with("Error") || kind == "JSONDecodeError")
        && kind.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return rest.to_string();
    }
    text.to_string()
}

fn fmt_commas(value: i64) -> String {
    let digits = value.to_string();
    let (sign, body) = if let Some(rest) = digits.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", digits.as_str())
    };
    let mut out = String::new();
    for (i, ch) in body.chars().enumerate() {
        if i > 0 && (body.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}{out}")
}

fn require_marker(value: &Value, method: &str) -> Result<PathBuf, String> {
    path_method(value, method)
}

fn vault_marker(value: &Value) -> Result<PathBuf, String> {
    match marker_path(value) {
        Some(path) => Ok(path),
        None => Err(format!(
            "TypeError: unsupported operand type(s) for /: '{}' and 'str'",
            value_type_name(value)
        )),
    }
}

/// Port of `validate_safe_ooxml_zip` (`skills/ingest/scripts/extract_source.py:124`).
pub fn validate_safe_ooxml_zip(file_path: Value) -> Result<bool, String> {
    let path = path_from_any(&file_path)?;
    Ok(zipread::validate_safe_ooxml_zip(&path))
}

// --- digests ---------------------------------------------------------------

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| error_text_for_read(&e, &util::path_str(path)))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 65536];
    loop {
        match std::io::Read::read(&mut file, &mut buffer) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buffer[..n]),
            Err(e) => return Err(error_text_for_read(&e, &util::path_str(path))),
        }
    }
    Ok(hex_digest(hasher.finalize().as_slice()))
}

fn hex_digest(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn sha256_string(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hex_digest(hasher.finalize().as_slice())
}

/// Port of `compute_sha256` (`skills/ingest/scripts/extract_source.py:555`).
pub fn compute_sha256(file_path: Value) -> Result<String, String> {
    let path = match &file_path {
        Value::String(text) => PathBuf::from(text),
        Value::Number(number) => {
            if number.is_i64() || number.is_u64() {
                return Err(os_error_for_fd());
            }
            return Err(format!(
                "TypeError: expected str, bytes or os.PathLike object, not {}",
                value_type_name(&file_path)
            ));
        }
        other => match marker_path(other) {
            Some(path) => path,
            None => {
                return Err(format!(
                    "TypeError: expected str, bytes or os.PathLike object, not {}",
                    value_type_name(other)
                ));
            }
        },
    };
    sha256_file(&path)
}

/// Port of `compute_string_sha256` (`skills/ingest/scripts/extract_source.py:564`).
pub fn compute_string_sha256(content: String) -> Result<String, String> {
    Ok(sha256_string(&content))
}

// --- vault root and cache --------------------------------------------------

fn find_vault_root_inner(start_path: Option<&Value>) -> Result<PathBuf, String> {
    if let Some(value) = start_path
        && py_truthy(value)
    {
        let path = path_from_any(value)?;
        let p = py_resolve(&path);
        if p.join("GEMINI.md").exists() || p.join("raw").exists() || p.join("wiki").exists() {
            return Ok(p);
        }
        if p.is_dir() {
            return Ok(p);
        }
    }
    let cwd = py_resolve(&std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let mut candidates: Vec<PathBuf> = vec![cwd.clone()];
    let mut parent = cwd.parent().map(Path::to_path_buf);
    while let Some(current) = parent {
        candidates.push(current.clone());
        parent = current.parent().map(Path::to_path_buf);
    }
    for candidate in &candidates {
        if candidate.join("GEMINI.md").exists()
            || candidate.join("raw").exists()
            || candidate.join("wiki").exists()
        {
            return Ok(candidate.clone());
        }
    }
    let vault_env = std::env::var("OBSIDIAN_VAULT_PATH").unwrap_or_default();
    let default_vault = if !vault_env.is_empty() {
        py_resolve(&py_expanduser(Path::new(&vault_env)))
    } else {
        py_home_dir().join("ObsidianVault")
    };
    if default_vault.exists() {
        return Ok(default_vault);
    }
    Ok(cwd)
}

/// Port of `find_vault_root` (`skills/ingest/scripts/extract_source.py:569`).
///
/// `start_path` defaults to `None` in the source.
pub fn find_vault_root(start_path: Option<Value>) -> Result<Value, String> {
    let path = find_vault_root_inner(start_path.as_ref())?;
    Ok(path_marker(&path))
}

fn get_cache_path_path(vault_root: &Value) -> Result<PathBuf, String> {
    path_join_str(vault_root, ".ingest_cache.json")
}

/// Port of `get_cache_path` (`skills/ingest/scripts/extract_source.py:599`).
pub fn get_cache_path(vault_root: Value) -> Result<Value, String> {
    let path = get_cache_path_path(&vault_root)?;
    Ok(path_marker(&path))
}

fn escape_json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn format_float(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let mut buffer = ryu::Buffer::new();
    let text = buffer.format(value).to_string();
    if text.contains('.') || text.contains('e') || text.contains('E') {
        // Python's repr uses `1e+16` style exponents; ryu formats the same
        // way except it keeps an explicit sign and trailing `.0` on floats.
        if text.contains('e') && !text.contains("e+") && !text.contains("e-") {
            return text.replace('e', "e+");
        }
        return text;
    }
    format!("{text}.0")
}

fn py_json_dumps_pretty(value: &Value) -> String {
    let mut out = String::new();
    write_pretty(value, 0, &mut out);
    out
}

fn write_pretty(value: &Value, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    let child_indent = "  ".repeat(depth + 1);
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => {
            if let Some(value) = number.as_i64() {
                out.push_str(&value.to_string());
            } else if let Some(value) = number.as_u64() {
                out.push_str(&value.to_string());
            } else {
                out.push_str(&format_float(number.as_f64().unwrap_or(0.0)));
            }
        }
        Value::String(text) => out.push_str(&escape_json_string(text)),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_indent);
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            out.push_str(&indent);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (index, (key, item)) in map.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_indent);
                out.push_str(&escape_json_string(key));
                out.push_str(": ");
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            out.push_str(&indent);
            out.push('}');
        }
    }
}

fn load_cache_at(cache_path: &Path) -> Value {
    if !cache_path.exists() {
        return Value::Object(Map::new());
    }
    match std::fs::read(cache_path) {
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(value) => value,
            Err(_) => Value::Object(Map::new()),
        },
        Err(_) => Value::Object(Map::new()),
    }
}

/// Port of `load_cache` (`skills/ingest/scripts/extract_source.py:604`).
pub fn load_cache(vault_root: Value) -> Result<Value, String> {
    let path = get_cache_path_path(&vault_root)?;
    Ok(load_cache_at(&path))
}

fn save_cache_at(cache_path: &Path, cache: &Value) -> Result<(), String> {
    let tmp_file = util::with_suffix(cache_path, ".tmp");
    let result = (|| -> Result<(), std::io::Error> {
        std::fs::write(&tmp_file, py_json_dumps_pretty(cache).as_bytes())?;
        std::fs::rename(&tmp_file, cache_path)?;
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("[!] Warning: Failed to write ingest cache: {error}");
    }
    Ok(())
}

/// Port of `save_cache` (`skills/ingest/scripts/extract_source.py:616`).
pub fn save_cache(vault_root: Value, cache: Value) -> Result<Value, String> {
    let path = get_cache_path_path(&vault_root)?;
    save_cache_at(&path, &cache)?;
    Ok(Value::Null)
}

// --- filenames and cache entries ------------------------------------------

fn sanitize_filename_inner(name: &str) -> String {
    let filtered: String = name
        .chars()
        .filter(|ch| !matches!(ch, '\\' | '/' | '*' | '?' | ':' | '"' | '<' | '>' | '|'))
        .collect();
    let mut collapsed = String::new();
    let mut in_space = false;
    for ch in filtered.chars() {
        if kc_vault_shared::pytext::is_py_space(ch) {
            if !in_space {
                collapsed.push(' ');
                in_space = true;
            }
        } else {
            collapsed.push(ch);
            in_space = false;
        }
    }
    py_strip(&collapsed).to_string()
}

/// Port of `sanitize_filename` (`skills/ingest/scripts/extract_source.py:628`).
pub fn sanitize_filename(name: Value) -> Result<Value, String> {
    match name {
        Value::String(text) => Ok(Value::String(sanitize_filename_inner(&text))),
        other => Err(format!(
            "TypeError: expected string or bytes-like object, got '{}'",
            value_type_name(&other)
        )),
    }
}

fn rel_source_name(file_path: &Path, vault_root: &Path) -> Result<String, String> {
    if util::is_relative_to(file_path, vault_root) {
        util::relative_to_posix(file_path, vault_root)
    } else {
        Ok(file_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default())
    }
}

fn rel_output_name(output_md: &Path, vault_root: &Path) -> Result<String, String> {
    if util::is_relative_to(output_md, vault_root) {
        util::relative_to_posix(output_md, vault_root)
    } else {
        Ok(output_md
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default())
    }
}

fn metadata_float_and_size(file_path: &Path) -> (f64, u64) {
    match std::fs::metadata(file_path) {
        Ok(metadata) => {
            let mtime = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| {
                    duration.as_secs() as f64 + (duration.subsec_nanos() as f64) / 1_000_000_000.0
                })
                .unwrap_or(0.0);
            (mtime, metadata.len())
        }
        Err(_) => (0.0, 0),
    }
}

fn record_cache_entry_path(
    vault_root: &Path,
    file_path: &Path,
    sha256_hash: &str,
    output_md: &Path,
    asset_count: i64,
) -> Result<(), String> {
    let cache_path = vault_root.join(".ingest_cache.json");
    let mut cache = load_cache_at(&cache_path);
    let rel_source = rel_source_name(file_path, vault_root)?;
    let rel_output = rel_output_name(output_md, vault_root)?;
    let (mtime, size_bytes) = metadata_float_and_size(file_path);
    let mut entry = Map::new();
    entry.insert("sha256".to_string(), Value::String(sha256_hash.to_string()));
    entry.insert("mtime".to_string(), json!(mtime));
    entry.insert("size_bytes".to_string(), json!(size_bytes));
    entry.insert("output_md".to_string(), Value::String(rel_output));
    entry.insert("asset_count".to_string(), json!(asset_count));
    entry.insert("extracted_at".to_string(), Value::String(util::iso_now()));
    if let Value::Object(map) = &mut cache {
        map.insert(rel_source, Value::Object(entry));
    }
    save_cache_at(&cache_path, &cache)
}

/// Port of `record_cache_entry` (`skills/ingest/scripts/extract_source.py:635`).
///
/// `asset_count` defaults to `0` in the source.
pub fn record_cache_entry(
    vault_root: Value,
    file_path: Value,
    sha256_hash: String,
    output_md: Value,
    asset_count: i64,
) -> Result<Value, String> {
    let cache_path = get_cache_path_path(&vault_root)?;
    let _ = load_cache_at(&cache_path);
    let file_path = require_marker(&file_path, "is_relative_to")?;
    let output_md = require_marker(&output_md, "is_relative_to")?;
    let vault_path = vault_marker(&vault_root)?;
    record_cache_entry_path(
        &vault_path,
        &file_path,
        &sha256_hash,
        &output_md,
        asset_count,
    )?;
    Ok(Value::Null)
}

fn is_source_cached_path(
    vault_root: &Path,
    file_path: &Path,
    sha256_hash: &str,
    target_md: &Path,
    force: bool,
) -> bool {
    if force {
        return false;
    }
    if !target_md.exists() {
        return false;
    }
    let cache = load_cache_at(&vault_root.join(".ingest_cache.json"));
    let rel_source = match rel_source_name(file_path, vault_root) {
        Ok(name) => name,
        Err(_) => return false,
    };
    if let Value::Object(map) = &cache
        && let Some(Value::Object(entry)) = map.get(&rel_source)
        && entry.get("sha256").and_then(Value::as_str) == Some(sha256_hash)
    {
        return true;
    }
    match std::fs::read_to_string(target_md) {
        Ok(content) => {
            let prefix: String = content.chars().take(1024).collect();
            let plain = format!("source_sha256: {sha256_hash}");
            let quoted = format!("source_sha256: \"{sha256_hash}\"");
            if prefix.contains(&plain) || prefix.contains(&quoted) {
                let _ = record_cache_entry_path(vault_root, file_path, sha256_hash, target_md, 0);
                return true;
            }
            false
        }
        Err(_) => false,
    }
}

/// Port of `is_source_cached` (`skills/ingest/scripts/extract_source.py:666`).
///
/// `force` defaults to `False` in the source.
pub fn is_source_cached(
    vault_root: Value,
    file_path: Value,
    sha256_hash: String,
    target_md: Value,
    force: bool,
) -> Result<bool, String> {
    if force {
        return Ok(false);
    }
    let target = require_marker(&target_md, "exists")?;
    if !target.exists() {
        return Ok(false);
    }
    let cache_path = get_cache_path_path(&vault_root)?;
    let vault_path = vault_marker(&vault_root)?;
    let file_path = require_marker(&file_path, "is_relative_to")?;
    let cache = load_cache_at(&cache_path);
    let rel_source = rel_source_name(&file_path, &vault_path)?;
    if let Value::Object(map) = &cache
        && let Some(Value::Object(entry)) = map.get(&rel_source)
        && entry.get("sha256").and_then(Value::as_str) == Some(sha256_hash.as_str())
    {
        return Ok(true);
    }
    if let Ok(content) = std::fs::read_to_string(&target) {
        let prefix: String = content.chars().take(1024).collect();
        let plain = format!("source_sha256: {sha256_hash}");
        let quoted = format!("source_sha256: \"{sha256_hash}\"");
        if prefix.contains(&plain) || prefix.contains(&quoted) {
            let _ = record_cache_entry_path(&vault_path, &file_path, &sha256_hash, &target, 0);
            return Ok(true);
        }
    }
    Ok(false)
}

// --- extractors ------------------------------------------------------------

fn extract_pptx_inner(file_path: &Value, vault_root: &Value, force: bool) -> Result<bool, String> {
    let path_for_validate = path_from_any(file_path)?;
    if !zipread::validate_safe_ooxml_zip(&path_for_validate) {
        eprintln!(
            "[!] Unsafe or invalid OOXML ZIP archive: {}",
            kc_vault_shared::pypath::value_string(file_path)
        );
        return Ok(false);
    }
    let sha256_hash = match file_path {
        Value::String(text) => sha256_file(Path::new(text))?,
        other => sha256_file(&require_marker(other, "stem")?)?,
    };
    let file_path_obj = require_marker(file_path, "stem")?;
    let stem = file_path_obj
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let clean_title =
        sanitize_filename_inner(stem.replace("Copy of ", "").replace("Copy of", "").trim());
    let raw_dir = path_join_str(vault_root, "raw")?;
    let raw_assets_dir = raw_dir.join("assets").join(&clean_title);
    let out_md = raw_dir.join(format!("{clean_title}.md"));
    let vault_path = vault_marker(vault_root)?;
    if is_source_cached_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, force) {
        println!(
            "[⚡ CACHE HIT] {} unchanged (SHA-256: {}...). Skipping extraction.",
            file_path_obj
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            sha256_hash.chars().take(10).collect::<String>()
        );
        return Ok(true);
    }
    std::fs::create_dir_all(&raw_assets_dir)
        .map_err(|e| util::io_error(&e, &util::path_str(&raw_assets_dir)))?;

    let archive = match zipread::ZipArchive::open(&file_path_obj) {
        Some(archive) => archive,
        None => return Ok(false),
    };
    let media_count = ooxml::unpack_media(&archive, &file_path_obj, &raw_assets_dir);
    let file_name = file_path_obj
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut result = ooxml::pptx_lib_lines(
        &archive,
        &file_path_obj,
        &clean_title,
        &sha256_hash,
        media_count,
    );
    let mut used_fallback = false;
    if let Ok(lines) = &result
        && util::write_text(&out_md, &lines.join("\n")).is_err()
    {
        result = Err("write failed".to_string());
    }
    if result.is_err() {
        used_fallback = true;
        let lines = ooxml::pptx_stdlib_lines(
            &archive,
            &file_path_obj,
            &clean_title,
            &sha256_hash,
            media_count,
        );
        match lines.and_then(|lines| util::write_text(&out_md, &lines.join("\n")).map(|_| lines)) {
            Ok(_) => {}
            Err(error) => {
                eprintln!("[!] Error extracting PPTX {file_name}: {error}");
                return Ok(false);
            }
        }
    }
    record_cache_entry_path(
        &vault_path,
        &file_path_obj,
        &sha256_hash,
        &out_md,
        media_count as i64,
    )?;
    let label = if used_fallback {
        format!(
            "[✓] Successfully extracted PPTX (stdlib fallback): {file_name} -> {}",
            relative_for_print(&out_md, &vault_path)
        )
    } else {
        format!(
            "[✓] Successfully extracted PPTX: {file_name} -> {} ({media_count} assets, SHA-256: {}...)",
            relative_for_print(&out_md, &vault_path),
            sha256_hash.chars().take(10).collect::<String>()
        )
    };
    println!("{label}");
    Ok(true)
}

fn relative_for_print(path: &Path, vault_root: &Path) -> String {
    util::relative_to_posix(path, vault_root).unwrap_or_else(|_| util::path_str(path))
}

/// Port of `extract_pptx` (`skills/ingest/scripts/extract_source.py:706`).
///
/// `force` defaults to `False` in the source.
pub fn extract_pptx(file_path: Value, vault_root: Value, force: bool) -> Result<Value, String> {
    extract_pptx_inner(&file_path, &vault_root, force).map(Value::Bool)
}

fn extract_pdf_inner(file_path: &Value, vault_root: &Value, force: bool) -> Result<bool, String> {
    let sha256_hash = match file_path {
        Value::String(text) => sha256_file(Path::new(text))?,
        other => sha256_file(&require_marker(other, "stem")?)?,
    };
    let file_path_obj = require_marker(file_path, "stem")?;
    let stem = file_path_obj
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let clean_title =
        sanitize_filename_inner(stem.replace("Copy of ", "").replace("Copy of", "").trim());
    let raw_dir = path_join_str(vault_root, "raw")?;
    let out_md = raw_dir.join(format!("{clean_title}.md"));
    let vault_path = vault_marker(vault_root)?;
    if is_source_cached_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, force) {
        println!(
            "[⚡ CACHE HIT] {} unchanged (SHA-256: {}...). Skipping extraction.",
            file_path_obj
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            sha256_hash.chars().take(10).collect::<String>()
        );
        return Ok(true);
    }
    let file_name = file_path_obj
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let (page_count, pages) = match pdf::extract_with_pypdf(&file_path_obj) {
        Ok(result) => result,
        Err(_) => match pdf::extract_with_pdftotext(&file_path_obj) {
            Ok(Some(result)) => result,
            Ok(None) => {
                eprintln!(
                    "[!] Failed to extract PDF {file_name}: install pypdf or poppler-utils (pdftotext)"
                );
                return Ok(false);
            }
            Err(error) => {
                eprintln!("[!] Failed to extract PDF {file_name} via pdftotext: {error}");
                return Ok(false);
            }
        },
    };
    let pages_text: Vec<String> = pages
        .iter()
        .enumerate()
        .map(|(idx, text)| format!("## Page {}\n\n{}\n\n---", idx + 1, text.trim()))
        .collect();
    let text_content = pages_text.join("\n\n");
    let lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        format!("pages_count: {page_count}"),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)\n"),
        "---\n".to_string(),
        text_content,
    ];
    util::write_text(&out_md, &lines.join("\n"))?;
    record_cache_entry_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, 0)?;
    println!(
        "[✓] Successfully extracted PDF: {file_name} -> {} (SHA-256: {}...)",
        relative_for_print(&out_md, &vault_path),
        sha256_hash.chars().take(10).collect::<String>()
    );
    Ok(true)
}

/// Port of `extract_pdf` (`skills/ingest/scripts/extract_source.py:876`).
///
/// `force` defaults to `False` in the source.
pub fn extract_pdf(file_path: Value, vault_root: Value, force: bool) -> Result<Value, String> {
    extract_pdf_inner(&file_path, &vault_root, force).map(Value::Bool)
}

fn extract_docx_inner(file_path: &Value, vault_root: &Value, force: bool) -> Result<bool, String> {
    let path_for_validate = path_from_any(file_path)?;
    if !zipread::validate_safe_ooxml_zip(&path_for_validate) {
        eprintln!(
            "[!] Unsafe or invalid OOXML ZIP archive: {}",
            kc_vault_shared::pypath::value_string(file_path)
        );
        return Ok(false);
    }
    let sha256_hash = match file_path {
        Value::String(text) => sha256_file(Path::new(text))?,
        other => sha256_file(&require_marker(other, "stem")?)?,
    };
    let file_path_obj = require_marker(file_path, "stem")?;
    let stem = file_path_obj
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let clean_title =
        sanitize_filename_inner(stem.replace("Copy of ", "").replace("Copy of", "").trim());
    let raw_dir = path_join_str(vault_root, "raw")?;
    let out_md = raw_dir.join(format!("{clean_title}.md"));
    let vault_path = vault_marker(vault_root)?;
    if is_source_cached_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, force) {
        println!(
            "[⚡ CACHE HIT] {} unchanged (SHA-256: {}...). Skipping extraction.",
            file_path_obj
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            sha256_hash.chars().take(10).collect::<String>()
        );
        return Ok(true);
    }
    let file_name = file_path_obj
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let archive = match zipread::ZipArchive::open(&file_path_obj) {
        Some(archive) => archive,
        None => return Ok(false),
    };
    let (paragraphs, tables) = match ooxml::docx_lib(&archive, &file_path_obj) {
        Ok(result) => result,
        Err(_) => match ooxml::docx_stdlib(&archive, &file_path_obj) {
            Ok(result) => result,
            Err(error) => {
                eprintln!("[!] Error extracting DOCX {file_name}: {error}");
                return Ok(false);
            }
        },
    };
    let tables_section = if tables.is_empty() {
        String::new()
    } else {
        format!("\n\n## Tables\n\n{}", tables.join("\n\n"))
    };
    let lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)\n"),
        "---\n".to_string(),
        paragraphs.join("\n\n"),
        tables_section,
    ];
    if let Err(error) = util::write_text(&out_md, &lines.join("\n")) {
        eprintln!("[!] Error extracting DOCX {file_name}: {error}");
        return Ok(false);
    }
    record_cache_entry_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, 0)?;
    println!(
        "[✓] Successfully extracted DOCX: {file_name} -> {}",
        relative_for_print(&out_md, &vault_path)
    );
    Ok(true)
}

/// Port of `extract_docx` (`skills/ingest/scripts/extract_source.py:960`).
///
/// `force` defaults to `False` in the source.
pub fn extract_docx(file_path: Value, vault_root: Value, force: bool) -> Result<Value, String> {
    extract_docx_inner(&file_path, &vault_root, force).map(Value::Bool)
}

fn json_sheet_names(names: &[String]) -> String {
    let mut out = String::from("[");
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&escape_json_string(name));
    }
    out.push(']');
    out
}

fn extract_xlsx_inner(
    file_path: &Value,
    vault_root: &Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<bool, String> {
    let path_for_validate = path_from_any(file_path)?;
    if !zipread::validate_safe_ooxml_zip(&path_for_validate) {
        eprintln!(
            "[!] Unsafe or invalid OOXML ZIP archive: {}",
            kc_vault_shared::pypath::value_string(file_path)
        );
        return Ok(false);
    }
    let sha256_hash = match file_path {
        Value::String(text) => sha256_file(Path::new(text))?,
        other => sha256_file(&require_marker(other, "stem")?)?,
    };
    let file_path_obj = require_marker(file_path, "stem")?;
    let stem = file_path_obj
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let clean_title =
        sanitize_filename_inner(stem.replace("Copy of ", "").replace("Copy of", "").trim());
    let raw_dir = path_join_str(vault_root, "raw")?;
    let out_md = raw_dir.join(format!("{clean_title}.md"));
    let vault_path = vault_marker(vault_root)?;
    if is_source_cached_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, force) {
        println!(
            "[⚡ CACHE HIT] {} unchanged (SHA-256: {}...). Skipping extraction.",
            file_path_obj
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            sha256_hash.chars().take(10).collect::<String>()
        );
        return Ok(true);
    }
    let file_name = file_path_obj
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let cap = match max_rows {
        Some(rows) => std::cmp::max(1, rows),
        None => 50,
    } as usize;
    let archive = match zipread::ZipArchive::open(&file_path_obj) {
        Some(archive) => archive,
        None => return Ok(false),
    };
    let sheets = match ooxml::xlsx_lib(&archive, &file_path_obj) {
        Ok(sheets) => sheets,
        Err(_) => match ooxml::xlsx_stdlib(&archive, &file_path_obj) {
            Ok(sheets) => sheets,
            Err(error) => {
                eprintln!("[!] Error extracting XLSX {file_name}: {error}");
                return Ok(false);
            }
        },
    };
    let sheet_names: Vec<String> = sheets.iter().map(|sheet| sheet.name.clone()).collect();
    let mut lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        format!("sheets: {}", json_sheet_names(&sheet_names)),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)"),
        format!("**Sheets**: {}\n", sheet_names.join(", ")),
        "---\n".to_string(),
    ];
    for sheet in &sheets {
        let max_cols = sheet.rows.iter().map(Vec::len).max().unwrap_or(0);
        let actual_cols = std::cmp::max(max_cols, sheet.true_width);
        let col_cap = std::cmp::min(actual_cols, 100);
        lines.push(format!(
            "## Sheet: {} ({} rows, {} cols)\n",
            sheet.name, sheet.total_rows, actual_cols
        ));
        if sheet.rows.is_empty() {
            continue;
        }
        let raw_header: Vec<String> = sheet.rows[0]
            .iter()
            .map(|c| c.replace('\n', " ").replace('|', "\\|").trim().to_string())
            .collect();
        let mut header: Vec<String> = raw_header.iter().take(col_cap).cloned().collect();
        while header.len() < col_cap {
            header.push(String::new());
        }
        lines.push(format!("| {} |", header.join(" | ")));
        let dashes: Vec<String> = vec!["---".to_string(); header.len()];
        lines.push(format!("| {} |", dashes.join(" | ")));
        let data_rows = &sheet.rows[1..];
        let sample_rows: Vec<&Vec<String>> = data_rows.iter().take(cap).collect();
        for row in sample_rows {
            let mut row_vals: Vec<String> = row
                .iter()
                .take(col_cap)
                .map(|c| c.replace('\n', " ").replace('|', "\\|").trim().to_string())
                .collect();
            if row_vals.len() < header.len() {
                row_vals.resize(header.len(), String::new());
            }
            let cells: Vec<String> = row_vals.into_iter().take(header.len()).collect();
            lines.push(format!("| {} |", cells.join(" | ")));
        }
        let total_data_count = if sheet.total_rows > 1 {
            sheet.total_rows - 1
        } else {
            data_rows.len()
        };
        if total_data_count > cap {
            lines.push(format!(
                "\n[TRUNCATED: showing {cap} of {total_data_count} data rows]\n"
            ));
        }
        if actual_cols > col_cap {
            if actual_cols == 101 && sheet.true_width <= 100 {
                lines.push("\n[TRUNCATED: showing 100 of more than 100 columns]\n".to_string());
            } else {
                lines.push(format!(
                    "\n[TRUNCATED: showing {col_cap} of {actual_cols} columns]\n"
                ));
            }
        }
        lines.push("\n---\n".to_string());
    }
    if let Err(error) = util::write_text(&out_md, &lines.join("\n")) {
        eprintln!("[!] Error extracting XLSX {file_name}: {error}");
        return Ok(false);
    }
    record_cache_entry_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, 0)?;
    println!(
        "[✓] Successfully extracted Excel: {file_name} -> {}",
        relative_for_print(&out_md, &vault_path)
    );
    Ok(true)
}

/// Port of `extract_xlsx` (`skills/ingest/scripts/extract_source.py:1040`).
///
/// `force` defaults to `False` in the source.
///
/// `max_rows` defaults to `None` in the source.
pub fn extract_xlsx(
    file_path: Value,
    vault_root: Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Value, String> {
    extract_xlsx_inner(&file_path, &vault_root, force, max_rows).map(Value::Bool)
}

fn csv_cell_value(cell: &str) -> String {
    py_strip(cell).replace('\n', " ").replace('|', "\\|")
}

fn extract_csv_inner(
    file_path: &Value,
    vault_root: &Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<bool, String> {
    let sha256_hash = match file_path {
        Value::String(text) => sha256_file(Path::new(text))?,
        other => sha256_file(&require_marker(other, "stem")?)?,
    };
    let file_path_obj = require_marker(file_path, "stem")?;
    let stem = file_path_obj
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let clean_title =
        sanitize_filename_inner(stem.replace("Copy of ", "").replace("Copy of", "").trim());
    let raw_dir = path_join_str(vault_root, "raw")?;
    let out_md = raw_dir.join(format!("{clean_title}.md"));
    let vault_path = vault_marker(vault_root)?;
    if is_source_cached_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, force) {
        println!(
            "[⚡ CACHE HIT] {} unchanged (SHA-256: {}...). Skipping extraction.",
            file_path_obj
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            sha256_hash.chars().take(10).collect::<String>()
        );
        return Ok(true);
    }
    let file_name = file_path_obj
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let text = match util::read_text_ignore(&file_path_obj) {
        Ok(text) => text,
        Err(error) => {
            eprintln!(
                "[!] Error extracting CSV {file_name}: {}",
                exc_display(&error)
            );
            return Ok(false);
        }
    };
    let rows: Vec<Vec<String>> = csv::parse_csv(&text)
        .into_iter()
        .map(|row| row.iter().map(|c| csv_cell_value(c)).collect())
        .collect();
    if rows.is_empty() {
        eprintln!("[!] Empty CSV: {file_name}");
        return Ok(false);
    }
    let header = rows[0].clone();
    let data_rows = &rows[1..];
    let mut lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        format!("row_count: {}", rows.len()),
        format!("col_count: {}", header.len()),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)\n"),
        format!(
            "**Dimensions**: {} rows, {} columns\n",
            rows.len(),
            header.len()
        ),
        "---\n".to_string(),
        format!("| {} |", header.join(" | ")),
        format!("| {} |", vec!["---"; header.len()].join(" | ")),
    ];
    let cap = match max_rows {
        Some(rows) => std::cmp::max(1, rows),
        None => 150,
    } as usize;
    for row in data_rows.iter().take(cap) {
        let mut row = row.clone();
        if row.len() < header.len() {
            row.resize(header.len(), String::new());
        }
        let cells: Vec<String> = row.into_iter().take(header.len()).collect();
        lines.push(format!("| {} |", cells.join(" | ")));
    }
    if data_rows.len() > cap {
        lines.push(format!(
            "\n[TRUNCATED: showing {cap} of {} data rows]\n",
            data_rows.len()
        ));
    }
    if let Err(error) = util::write_text(&out_md, &lines.join("\n")) {
        eprintln!(
            "[!] Error extracting CSV {file_name}: {}",
            exc_display(&error)
        );
        return Ok(false);
    }
    record_cache_entry_path(&vault_path, &file_path_obj, &sha256_hash, &out_md, 0)?;
    println!(
        "[✓] Successfully extracted CSV: {file_name} -> {}",
        relative_for_print(&out_md, &vault_path)
    );
    Ok(true)
}

/// Port of `extract_csv` (`skills/ingest/scripts/extract_source.py:1199`).
///
/// `force` defaults to `False` in the source.
///
/// `max_rows` defaults to `None` in the source.
pub fn extract_csv(
    file_path: Value,
    vault_root: Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Value, String> {
    extract_csv_inner(&file_path, &vault_root, force, max_rows).map(Value::Bool)
}

/// Port of `extract_html_text_and_title` (`skills/ingest/scripts/extract_source.py:1323`).
pub fn extract_html_text_and_title(html_doc: String) -> Result<Value, String> {
    let (title, text) = html::extract(&html_doc);
    Ok(json!({"$tuple": [title, text]}))
}

// --- URLs ------------------------------------------------------------------

fn url_error(message: String) -> String {
    format!("ValueError: {message}")
}

#[derive(Clone)]
struct ParsedUrl {
    scheme: String,
    hostname: String,
    port: Option<u32>,
    has_userinfo: bool,
}

fn parse_urlparts(url: &str) -> Result<ParsedUrl, String> {
    let (scheme, rest) = match url.split_once(':') {
        Some((scheme, rest)) => (scheme.to_lowercase(), rest.to_string()),
        None => (String::new(), url.to_string()),
    };
    let (authority, _path) = match rest.strip_prefix("//") {
        Some(after) => {
            let end = after.find(['/', '?', '#']).unwrap_or(after.len());
            (after[..end].to_string(), &after[end..])
        }
        None => (String::new(), rest.as_str()),
    };
    let has_userinfo = authority.contains('@');
    let host_port = match authority.rsplit_once('@') {
        Some((_, host)) => host,
        None => authority.as_str(),
    };
    let (hostname, port_text) = parse_host_port(host_port)?;
    let port = match port_text {
        Some(text) if !text.is_empty() => {
            if !text.chars().all(|c| c.is_ascii_digit()) {
                return Err(format!(
                    "Port could not be cast to integer value as '{text}'"
                ));
            }
            let value: u64 = text
                .parse()
                .map_err(|_| format!("Port could not be cast to integer value as '{text}'"))?;
            if value > 65535 {
                return Err("Port out of range 0-65535".to_string());
            }
            Some(value as u32)
        }
        _ => None,
    };
    Ok(ParsedUrl {
        scheme,
        hostname,
        port,
        has_userinfo,
    })
}

fn parse_host_port(authority: &str) -> Result<(String, Option<String>), String> {
    if authority.starts_with('[') {
        let close = authority
            .find(']')
            .ok_or_else(|| "Invalid IPv6 URL".to_string())?;
        let host = authority[1..close].to_string();
        let rest = &authority[close + 1..];
        if rest.is_empty() {
            return Ok((host, None));
        }
        if let Some(port) = rest.strip_prefix(':') {
            return Ok((host, Some(port.to_string())));
        }
        return Err("Invalid IPv6 URL".to_string());
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => Ok((host.to_string(), Some(port.to_string()))),
        _ => Ok((authority.to_string(), None)),
    }
}

fn is_disallowed_ip(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => is_disallowed_v4(*v4),
        std::net::IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_disallowed_v4(mapped);
            }
            is_disallowed_v6(*v6)
        }
    }
}

fn is_disallowed_v4(ip: std::net::Ipv4Addr) -> bool {
    let octets = ip.octets();
    let value = u32::from(ip);
    let in_cidr = |addr: u32, bits: u32| -> bool {
        let mask = if bits == 0 {
            0
        } else {
            u32::MAX << (32 - bits)
        };
        (value & mask) == (addr & mask)
    };
    if ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_broadcast()
    {
        return true;
    }
    let _ = octets;
    // Python's `ipaddress` marks these as non-global (reserved/private).
    in_cidr(0x0000_0000, 8)        // 0.0.0.0/8
        || in_cidr(0x0000_0000, 32)
        || in_cidr(0x0A00_0000, 8) // 10.0.0.0/8
        || in_cidr(0x6440_0000, 10) // 100.64.0.0/10 CGNAT (private)
        || in_cidr(0x7F00_0000, 8) // loopback
        || in_cidr(0xA9FE_0000, 16) // link-local
        || in_cidr(0xAC10_0000, 12) // 172.16.0.0/12
        || in_cidr(0xC0A8_0000, 16) // 192.168.0.0/16
        || in_cidr(0xC612_0000, 15) // 198.18.0.0/15 benchmarking
        || in_cidr(0xC633_6400, 24) // 198.51.100.0/24 TEST-NET-2 (private in Python)
        || in_cidr(0xCB00_7100, 24) // 203.0.113.0/24 TEST-NET-3 (private in Python)
        || in_cidr(0xE000_0000, 4) // multicast
        || in_cidr(0xF000_0000, 4) // reserved
        || in_cidr(0xC000_0000, 24) // 192.0.0.0/24
        || in_cidr(0xC000_0200, 24) // 192.0.2.0/24 TEST-NET-1
        || in_cidr(0xE000_0000, 4)
}

fn is_disallowed_v6(ip: std::net::Ipv6Addr) -> bool {
    let segments = ip.segments();
    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return true;
    }
    let first = segments[0];
    // fc00::/7 unique-local, fe80::/10 link-local.
    if (first & 0xFE00) == 0xFC00 || (first & 0xFFC0) == 0xFE80 {
        return true;
    }
    // 2001:db8::/32 documentation.
    if segments[0] == 0x2001 && segments[1] == 0x0DB8 {
        return true;
    }
    // IPv4-compatible/mapped handled by the caller.
    if ip.to_ipv4_mapped().is_some() {
        return false;
    }
    // Non-global ranges Python marks as not global: discard/teredo etc.
    if segments[0] == 0 && segments[1] == 0 && segments[2] == 0 {
        return true;
    }
    false
}

fn validate_public_https_url_inner(url: &str) -> Result<String, String> {
    let parsed = parse_urlparts(url).map_err(url_error)?;
    if parsed.scheme != "https" {
        return Err(url_error(format!(
            "Scheme must be https, got '{}'",
            parsed.scheme
        )));
    }
    if parsed.hostname.is_empty() {
        return Err(url_error("Missing hostname in URL".to_string()));
    }
    if parsed.has_userinfo {
        return Err(url_error(
            "Userinfo / credentials not allowed in URL".to_string(),
        ));
    }
    let port = parsed.port.unwrap_or(443);
    let host = parsed.hostname.clone();
    let addresses = std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), port as u16))
        .map_err(|e| {
            let errno = e.raw_os_error().unwrap_or(-2);
            let message = if errno == -2 {
                "Name or service not known".to_string()
            } else {
                e.to_string()
            };
            url_error(format!(
                "DNS resolution failed for {}: [Errno {}] {}",
                parsed.hostname, errno, message
            ))
        })?;
    let mut resolved: Vec<String> = Vec::new();
    for address in addresses {
        let ip = address.ip();
        let ip_str = ip.to_string();
        if is_disallowed_ip(&ip) {
            return Err(url_error(format!(
                "Disallowed IP address {ip_str} for {}",
                parsed.hostname
            )));
        }
        if !resolved.contains(&ip_str) {
            resolved.push(ip_str);
        }
    }
    if resolved.is_empty() {
        return Err(url_error(format!(
            "No valid public IP addresses resolved for {}",
            parsed.hostname
        )));
    }
    Ok(resolved.join("\n"))
}

/// Port of `validate_public_https_url` (`skills/ingest/scripts/extract_source.py:293`).
pub fn validate_public_https_url(url: String) -> Result<Vec<String>, String> {
    let joined = validate_public_https_url_inner(&url)?;
    Ok(joined.split('\n').map(str::to_string).collect())
}

fn fetch_url(url: &str) -> Result<Vec<u8>, String> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("too many redirects");
        }
        match validate_public_https_url_inner(attempt.url().as_str()) {
            Ok(_) => attempt.follow(),
            Err(error) => attempt.error(error),
        }
    });
    let client = reqwest::blocking::Client::builder()
        .redirect(policy)
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client.get(url).send().map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTPError: {:?}", response.status()));
    }
    if let Some(header) = response.headers().get("Content-Length")
        && let Ok(text) = header.to_str()
        && let Ok(length) = text.trim().parse::<i64>()
        && length > MAX_URL_BYTES as i64
    {
        return Err(format!(
            "URL Content-Length {length} exceeds limit of {MAX_URL_BYTES} bytes"
        ));
    }
    let mut chunks: Vec<u8> = Vec::new();
    let mut buffer = vec![0u8; 65536];
    loop {
        match std::io::Read::read(&mut response, &mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                if chunks.len() as u64 + n as u64 > MAX_URL_BYTES {
                    return Err(format!(
                        "URL response exceeded maximum size limit of {MAX_URL_BYTES} bytes"
                    ));
                }
                chunks.extend_from_slice(&buffer[..n]);
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(chunks)
}

fn extract_url_inner(url: &str, vault_root: &Value, force: bool) -> Result<bool, String> {
    if let Err(error) = validate_public_https_url_inner(url) {
        eprintln!("[!] Invalid URL {url}: {error}");
        return Ok(false);
    }
    let outcome = (|| -> Result<bool, String> {
        let raw_bytes = fetch_url(url)?;
        let html_doc = util::decode_utf8_ignore(&raw_bytes);
        let sha256_hash = sha256_string(&html_doc);
        let (title, text) = html::extract(&html_doc);
        let clean_title = sanitize_filename_inner(&title);
        let raw_dir = path_join_str(vault_root, "raw")?;
        let out_md = raw_dir.join(format!("{clean_title}.md"));
        let vault_path = vault_marker(vault_root)?;
        let url_path = PathBuf::from(pure_path_string(url));
        if is_source_cached_path(&vault_path, &url_path, &sha256_hash, &out_md, force) {
            println!(
                "[⚡ CACHE HIT] URL content unchanged (SHA-256: {}...). Skipping extraction.",
                sha256_hash.chars().take(10).collect::<String>()
            );
            return Ok(true);
        }
        let lines = vec![
            "---".to_string(),
            format!("title: \"{clean_title}\""),
            "type: raw-source".to_string(),
            format!("source_url: \"{url}\""),
            format!("source_sha256: \"{sha256_hash}\""),
            format!("extracted_at: \"{}\"", util::iso_now()),
            "---".to_string(),
            String::new(),
            format!(
                "# {title}\n\n**Source URL**: {url} (SHA-256: `{sha256_hash}`)\n\n---\n\n{text}"
            ),
        ];
        util::write_text(&out_md, &lines.join("\n"))?;
        record_cache_entry_path(&vault_path, &url_path, &sha256_hash, &out_md, 0)?;
        println!(
            "[✓] Successfully extracted URL: {url} -> {}",
            relative_for_print(&out_md, &vault_path)
        );
        Ok(true)
    })();
    match outcome {
        Ok(value) => Ok(value),
        Err(error) => {
            eprintln!("[!] Failed to fetch URL {url}: {error}");
            Ok(false)
        }
    }
}

/// Port of `extract_url` (`skills/ingest/scripts/extract_source.py:1331`).
///
/// `force` defaults to `False` in the source.
pub fn extract_url(url: String, vault_root: Value, force: bool) -> Result<bool, String> {
    extract_url_inner(&url, &vault_root, force)
}

// --- raw-directory scans ---------------------------------------------------

fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(reader) => reader
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect(),
        Err(_) => Vec::new(),
    };
    entries.sort_by(|a, b| {
        let a_name = a
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let b_name = b
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        a_name.cmp(&b_name)
    });
    entries
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn suffix_lower(path: &Path) -> String {
    path.extension()
        .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

fn stem_of(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn is_plain_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file())
        .unwrap_or(false)
}

fn scan_raw_directory_inner(
    vault_root: &Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<(), String> {
    let vault_path = vault_marker(vault_root)?;
    let raw_dir = path_join_str(vault_root, "raw")?;
    if !raw_dir.exists() {
        eprintln!(
            "[!] No raw/ directory found in {}",
            util::path_str(&vault_path)
        );
        return Ok(());
    }
    let mut processed = 0usize;
    for item in sorted_entries(&raw_dir) {
        let name = file_name_of(&item);
        if !is_plain_file(&item) || name.starts_with('.') {
            continue;
        }
        let suffix = suffix_lower(&item);
        let item_value = path_marker(&item);
        let vault_value = path_marker(&vault_path);
        let ok = match suffix.as_str() {
            ".pptx" => extract_pptx_inner(&item_value, &vault_value, force)?,
            ".pdf" => extract_pdf_inner(&item_value, &vault_value, force)?,
            ".docx" => extract_docx_inner(&item_value, &vault_value, force)?,
            ".xlsx" | ".xls" => extract_xlsx_inner(&item_value, &vault_value, force, max_rows)?,
            ".csv" => extract_csv_inner(&item_value, &vault_value, force, max_rows)?,
            _ => false,
        };
        if ok {
            processed += 1;
        }
    }
    println!("\n[📊 SCAN COMPLETE] Total processed/verified: {processed} files.");
    Ok(())
}

/// Port of `scan_raw_directory` (`skills/ingest/scripts/extract_source.py:1410`).
///
/// `force` defaults to `False` in the source.
///
/// `max_rows` defaults to `None` in the source.
pub fn scan_raw_directory(
    vault_root: Value,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Value, String> {
    scan_raw_directory_inner(&vault_root, force, max_rows)?;
    Ok(Value::Null)
}

fn rebuild_cache_inner(vault_root: &Value) -> Result<(), String> {
    let vault_path = vault_marker(vault_root)?;
    let raw_dir = path_join_str(vault_root, "raw")?;
    if !raw_dir.exists() {
        println!("[!] No raw directory found.");
        return Ok(());
    }
    let mut cache = Map::new();
    let mut count = 0usize;
    println!(
        "[*] Rebuilding SHA-256 cache across all raw files in {}...",
        util::path_str(&raw_dir)
    );
    for item in sorted_entries(&raw_dir) {
        let name = file_name_of(&item);
        if !is_plain_file(&item) || name.starts_with('.') {
            continue;
        }
        let suffix = suffix_lower(&item);
        if [".pptx", ".pdf", ".docx", ".xlsx", ".xls", ".csv"].contains(&suffix.as_str()) {
            let sha = sha256_file(&item)?;
            let clean_stem = sanitize_filename_inner(
                stem_of(&item)
                    .replace("Copy of ", "")
                    .replace("Copy of", "")
                    .trim(),
            );
            let target_md = raw_dir.join(format!("{clean_stem}.md"));
            let rel_source = match util::relative_to_posix(&item, &vault_path) {
                Ok(rel) => rel,
                Err(_) => file_name_of(&item),
            };
            let rel_output = if target_md.exists() {
                util::relative_to_posix(&target_md, &vault_path).unwrap_or_default()
            } else {
                String::new()
            };
            let (mtime, size_bytes) = metadata_float_and_size(&item);
            let mut entry = Map::new();
            entry.insert("sha256".to_string(), Value::String(sha.clone()));
            entry.insert("mtime".to_string(), json!(mtime));
            entry.insert("size_bytes".to_string(), json!(size_bytes));
            entry.insert("output_md".to_string(), Value::String(rel_output));
            entry.insert("extracted_at".to_string(), Value::String(util::iso_now()));
            cache.insert(rel_source, Value::Object(entry));
            count += 1;
            println!(
                "  [+] Binary source : {} ({} bytes) -> SHA-256: {}...",
                name,
                size_bytes,
                sha.chars().take(12).collect::<String>()
            );
        } else if suffix == ".md" {
            let sha = sha256_file(&item)?;
            let rel_source = match util::relative_to_posix(&item, &vault_path) {
                Ok(rel) => rel,
                Err(_) => file_name_of(&item),
            };
            let (mtime, size_bytes) = metadata_float_and_size(&item);
            let mut entry = Map::new();
            entry.insert("sha256".to_string(), Value::String(sha.clone()));
            entry.insert("mtime".to_string(), json!(mtime));
            entry.insert("size_bytes".to_string(), json!(size_bytes));
            entry.insert("output_md".to_string(), Value::String(rel_source.clone()));
            entry.insert("extracted_at".to_string(), Value::String(util::iso_now()));
            cache.insert(rel_source, Value::Object(entry));
            count += 1;
            println!(
                "  [+] Markdown source: {} ({} bytes) -> SHA-256: {}...",
                name,
                fmt_commas(size_bytes as i64),
                sha.chars().take(12).collect::<String>()
            );
        }
    }
    let cache_path = get_cache_path_path(vault_root)?;
    save_cache_at(&cache_path, &Value::Object(cache))?;
    println!(
        "\n[✓] Successfully rebuilt cache with {count} raw source entries in {}.",
        util::path_str(&cache_path)
    );
    Ok(())
}

/// Port of `rebuild_cache` (`skills/ingest/scripts/extract_source.py:1442`).
pub fn rebuild_cache(vault_root: Value) -> Result<Value, String> {
    rebuild_cache_inner(&vault_root)?;
    Ok(Value::Null)
}

// --- target processing -----------------------------------------------------

fn result_entry_success(order: &[&str], values: &[(&str, Value)]) -> Value {
    let mut map = Map::new();
    for key in order {
        if let Some((_, value)) = values.iter().find(|(name, _)| name == key) {
            map.insert((*key).to_string(), value.clone());
        }
    }
    Value::Object(map)
}

fn file_result(success: bool, kind: &str, title: &str, output_file: String) -> Value {
    result_entry_success(
        &["success", "type", "title", "output_file"],
        &[
            ("success", Value::Bool(success)),
            ("type", Value::String(kind.to_string())),
            ("title", Value::String(title.to_string())),
            ("output_file", Value::String(output_file)),
        ],
    )
}

fn copy_text_file(source: &Path, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| util::io_error(&e, &util::path_str(parent)))?;
    }
    if py_resolve(source) == py_resolve(dest) {
        return Ok(());
    }
    let content = util::read_text_ignore(source)?;
    util::write_text(dest, &content)
}

fn process_target_inner(
    target: &str,
    vault_root: Option<&Value>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Vec<Value>, String> {
    let vault_path = match vault_root {
        None => find_vault_root_inner(None)?,
        Some(value) => {
            let raw_path = path_from_any(value)?;
            py_resolve(&raw_path)
        }
    };
    let vault_value = path_marker(&vault_path);
    let mut results: Vec<Value> = Vec::new();
    if target.starts_with("http://") || target.starts_with("https://") {
        let success = extract_url_inner(target, &vault_value, force)?;
        let clean = sanitize_filename_inner(target);
        let output_file = vault_path.join("raw").join(format!("{clean}.md"));
        results.push(result_entry_success(
            &["success", "type", "target", "output_file"],
            &[
                ("success", Value::Bool(success)),
                ("type", Value::String("url".to_string())),
                ("target", Value::String(target.to_string())),
                ("output_file", Value::String(util::path_str(&output_file))),
            ],
        ));
        return Ok(results);
    }
    let mut target_path = py_resolve(&PathBuf::from(target));
    if !target_path.exists() {
        let raw_target = vault_path.join("raw").join(target);
        if raw_target.exists() {
            target_path = raw_target;
        } else {
            let mut map = Map::new();
            map.insert("success".to_string(), Value::Bool(false));
            map.insert(
                "error".to_string(),
                Value::String(format!("Target not found: {target}")),
            );
            return Ok(vec![Value::Object(map)]);
        }
    }
    if target_path.is_dir() {
        for item in sorted_entries(&target_path) {
            let name = file_name_of(&item);
            if !is_plain_file(&item) || name.starts_with('.') {
                continue;
            }
            let ext = suffix_lower(&item);
            let item_value = path_marker(&item);
            match ext.as_str() {
                ".pptx" => {
                    let ok = extract_pptx_inner(&item_value, &vault_value, force)?;
                    results.push(file_result(
                        ok,
                        "pptx",
                        &stem_of(&item),
                        util::path_str(
                            &vault_path
                                .join("raw")
                                .join(format!("{}.md", sanitize_filename_inner(&stem_of(&item)))),
                        ),
                    ));
                }
                ".pdf" => {
                    let ok = extract_pdf_inner(&item_value, &vault_value, force)?;
                    results.push(file_result(
                        ok,
                        "pdf",
                        &stem_of(&item),
                        util::path_str(
                            &vault_path
                                .join("raw")
                                .join(format!("{}.md", sanitize_filename_inner(&stem_of(&item)))),
                        ),
                    ));
                }
                ".docx" => {
                    let ok = extract_docx_inner(&item_value, &vault_value, force)?;
                    results.push(file_result(
                        ok,
                        "docx",
                        &stem_of(&item),
                        util::path_str(
                            &vault_path
                                .join("raw")
                                .join(format!("{}.md", sanitize_filename_inner(&stem_of(&item)))),
                        ),
                    ));
                }
                ".xlsx" | ".xls" => {
                    let ok = extract_xlsx_inner(&item_value, &vault_value, force, max_rows)?;
                    results.push(file_result(
                        ok,
                        "xlsx",
                        &stem_of(&item),
                        util::path_str(
                            &vault_path
                                .join("raw")
                                .join(format!("{}.md", sanitize_filename_inner(&stem_of(&item)))),
                        ),
                    ));
                }
                ".csv" => {
                    let ok = extract_csv_inner(&item_value, &vault_value, force, max_rows)?;
                    results.push(file_result(
                        ok,
                        "csv",
                        &stem_of(&item),
                        util::path_str(
                            &vault_path
                                .join("raw")
                                .join(format!("{}.md", sanitize_filename_inner(&stem_of(&item)))),
                        ),
                    ));
                }
                ".md" | ".txt" => {
                    let raw_dir = vault_path.join("raw");
                    std::fs::create_dir_all(&raw_dir)
                        .map_err(|e| util::io_error(&e, &util::path_str(&raw_dir)))?;
                    let dest = raw_dir.join(&name);
                    copy_text_file(&item, &dest)?;
                    let sha = sha256_file(&dest)?;
                    record_cache_entry_path(&vault_path, &dest, &sha, &dest, 0)?;
                    results.push(file_result(
                        true,
                        "text",
                        &stem_of(&item),
                        util::path_str(&dest),
                    ));
                }
                _ => {}
            }
        }
    } else if target_path.is_file() {
        let ext = suffix_lower(&target_path);
        let item_value = path_marker(&target_path);
        match ext.as_str() {
            ".pptx" => {
                let ok = extract_pptx_inner(&item_value, &vault_value, force)?;
                results.push(file_result(
                    ok,
                    "pptx",
                    &stem_of(&target_path),
                    util::path_str(&vault_path.join("raw").join(format!(
                        "{}.md",
                        sanitize_filename_inner(&stem_of(&target_path))
                    ))),
                ));
            }
            ".pdf" => {
                let ok = extract_pdf_inner(&item_value, &vault_value, force)?;
                results.push(file_result(
                    ok,
                    "pdf",
                    &stem_of(&target_path),
                    util::path_str(&vault_path.join("raw").join(format!(
                        "{}.md",
                        sanitize_filename_inner(&stem_of(&target_path))
                    ))),
                ));
            }
            ".docx" => {
                let ok = extract_docx_inner(&item_value, &vault_value, force)?;
                results.push(file_result(
                    ok,
                    "docx",
                    &stem_of(&target_path),
                    util::path_str(&vault_path.join("raw").join(format!(
                        "{}.md",
                        sanitize_filename_inner(&stem_of(&target_path))
                    ))),
                ));
            }
            ".xlsx" | ".xls" => {
                let ok = extract_xlsx_inner(&item_value, &vault_value, force, max_rows)?;
                results.push(file_result(
                    ok,
                    "xlsx",
                    &stem_of(&target_path),
                    util::path_str(&vault_path.join("raw").join(format!(
                        "{}.md",
                        sanitize_filename_inner(&stem_of(&target_path))
                    ))),
                ));
            }
            ".csv" => {
                let ok = extract_csv_inner(&item_value, &vault_value, force, max_rows)?;
                results.push(file_result(
                    ok,
                    "csv",
                    &stem_of(&target_path),
                    util::path_str(&vault_path.join("raw").join(format!(
                        "{}.md",
                        sanitize_filename_inner(&stem_of(&target_path))
                    ))),
                ));
            }
            _ => {
                let raw_dir = vault_path.join("raw");
                std::fs::create_dir_all(&raw_dir)
                    .map_err(|e| util::io_error(&e, &util::path_str(&raw_dir)))?;
                let dest = raw_dir.join(file_name_of(&target_path));
                copy_text_file(&target_path, &dest)?;
                let sha = sha256_file(&dest)?;
                record_cache_entry_path(&vault_path, &dest, &sha, &dest, 0)?;
                results.push(file_result(
                    true,
                    "text",
                    &stem_of(&target_path),
                    util::path_str(&dest),
                ));
            }
        }
    }
    Ok(results)
}

/// Port of `process_target` (`skills/ingest/scripts/extract_source.py:1499`).
///
/// `vault_root` defaults to `None` in the source.
///
/// `force` defaults to `False` in the source.
///
/// `max_rows` defaults to `None` in the source.
pub fn process_target(
    target: String,
    vault_root: Option<Value>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Vec<Value>, String> {
    process_target_inner(&target, vault_root.as_ref(), force, max_rows)
}
