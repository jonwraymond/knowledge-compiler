//! The Rust port of `scripts/okf.py`.
//!
//! This crate is a faithful line-by-line port of the OKF YAML engine and the
//! OKF v0.3 semantic helpers. It implements **one** YAML engine — the OKF
//! stdlib parser from `scripts/okf.py` (`_check_forbidden_yaml_constructs`,
//! `_coerce_unquoted_scalar`, `_stdlib_parse_yaml`, and the fallback helpers).
//! The Python source first tries an optional PyYAML loader and falls through to
//! the stdlib parser; the Rust crate has no YAML dependency, so the `use_pyyaml`
//! keyword is accepted and ignored everywhere and the stdlib result is the
//! intended behavior. Where PyYAML and the stdlib parser disagreed, the Rust
//! port returns the stdlib-parser result; those intentional differences are
//! documented in `rust/okf-rs/known-diffs.jsonl` when a recorded case hits one.
//!
//! Two generated files carry additions this port needs: `src/lib.rs` maps the
//! `OKFParseError` exception (a `ValueError` subclass in the source) and
//! converts Python `datetime`/`date` objects to the internal JSON markers
//! `{"$datetime": ...}` / `{"$date": ...}` (and back for
//! `parse_iso_datetime`). `rust/tools` (`kc-tools generated`) supplies the `Path`
//! marker additions to `src/pyconv.rs` and the Python shim, plus the license
//! header.

#![forbid(unsafe_code)]

pub mod docs;
pub mod dt;
pub mod fallback;
pub mod jsonhash;
pub mod markdown;
pub mod util;
pub mod yaml;

use serde_json::{Value, json};

/// Port of `split_frontmatter` (`scripts/okf.py:221`).
pub fn split_frontmatter(content: String) -> Result<Value, String> {
    let (fm_prefix, yaml_text, body) = docs::split_frontmatter_raw(&content);
    Ok(json!({
        "$tuple": [
            fm_prefix,
            yaml_text.map(Value::String).unwrap_or(Value::Null),
            body
        ]
    }))
}

/// Port of `parse_frontmatter` (`scripts/okf.py:1878`).
///
/// `strict` defaults to `True` in the source.
///
/// `use_pyyaml` defaults to `True` in the source; the Rust port always uses
/// the OKF stdlib parser and accepts the keyword only for signature parity.
pub fn parse_frontmatter(
    yaml_text: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<Value, String> {
    docs::parse_frontmatter_public(yaml_text, strict, use_pyyaml)
}

/// Port of `parse_okf_document` (`scripts/okf.py:1977`).
///
/// `strict` defaults to `False` in the source.
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
pub fn parse_okf_document(
    content: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<Value, String> {
    docs::parse_okf_document_public(content, strict, use_pyyaml)
}

/// Port of `extract_string_list` (`scripts/okf.py:2545`).
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
pub fn extract_string_list(
    fm_text: String,
    key: String,
    use_pyyaml: bool,
) -> Result<Vec<String>, String> {
    fallback::extract_string_list(&fm_text, &key, use_pyyaml)
}

/// Port of `is_valid_actor` (`scripts/okf.py:2708`).
pub fn is_valid_actor(val: Value) -> Result<bool, String> {
    Ok(docs::is_valid_actor(&val))
}

/// Port of `normalize_verified_list` (`scripts/okf.py:2730`).
pub fn normalize_verified_list(verified_val: Value) -> Result<Vec<Value>, String> {
    Ok(docs::normalize_verified_list(&verified_val))
}

/// Port of `has_stale_verifications` (`scripts/okf.py:2755`).
pub fn has_stale_verifications(frontmatter: Value) -> Result<bool, String> {
    Ok(docs::has_stale_verifications(&frontmatter))
}

/// Port of `derive_trust_tier` (`scripts/okf.py:2774`).
pub fn derive_trust_tier(frontmatter: Value) -> Result<String, String> {
    Ok(docs::derive_trust_tier(&frontmatter))
}

/// Port of `parse_iso_datetime` (`scripts/okf.py:2810`).
///
/// `require_offset` defaults to `False` in the source.
pub fn parse_iso_datetime(val: Value, require_offset: bool) -> Result<Option<Value>, String> {
    Ok(docs::parse_iso_datetime_public(&val, require_offset))
}

/// Port of `is_stale` (`scripts/okf.py:2876`).
///
/// `now` defaults to `None` in the source.
pub fn is_stale(frontmatter: Value, now: Option<Value>) -> Result<bool, String> {
    docs::is_stale_value(&frontmatter, now)
}

/// Port of `is_current_status` (`scripts/okf.py:2899`).
pub fn is_current_status(frontmatter: Value) -> Result<bool, String> {
    Ok(docs::is_current_status(&frontmatter))
}

/// Port of `resolve_okf_path` (`scripts/okf.py:2914`).
///
/// `field` defaults to `True` in the source.
///
/// `okf_version` defaults to `None` in the source.
pub fn resolve_okf_path(
    bundle_root: Value,
    source_file: Value,
    target: String,
    field: bool,
    okf_version: Option<String>,
) -> Result<Value, String> {
    docs::resolve_okf_path_public(bundle_root, source_file, target, field, okf_version)
}

/// Port of `canonical_content_hash` (`scripts/okf.py:2998`).
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
pub fn canonical_content_hash(content: String, use_pyyaml: bool) -> Result<String, String> {
    Ok(docs::canonical_content_hash_public(content, use_pyyaml))
}

/// Port of `validate_okf_concept` (`scripts/okf.py:3158`).
///
/// `is_reserved` defaults to `False` in the source.
///
/// `now` defaults to `None` in the source.
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
///
/// `bundle_root` defaults to `None` in the source.
///
/// `file_path` defaults to `None` in the source.
///
/// `okf_version` defaults to `None` in the source.
pub fn validate_okf_concept(
    content: String,
    is_reserved: bool,
    now: Option<Value>,
    use_pyyaml: bool,
    bundle_root: Option<Value>,
    file_path: Option<Value>,
    okf_version: Option<String>,
) -> Result<Value, String> {
    docs::validate_okf_concept_public(
        content,
        is_reserved,
        now,
        use_pyyaml,
        bundle_root,
        file_path,
        okf_version,
    )
}

/// Port of `migrate_legacy_sources_in_frontmatter` (`scripts/okf.py:3833`).
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
pub fn migrate_legacy_sources_in_frontmatter(
    content: String,
    use_pyyaml: bool,
) -> Result<Value, String> {
    docs::migrate_legacy_sources_public(content, use_pyyaml)
}

/// Port of `stamp_human_verification` (`scripts/okf.py:3913`).
///
/// `at_iso` defaults to `None` in the source.
///
/// `use_pyyaml` defaults to `True` in the source (ignored; see the module docs).
pub fn stamp_human_verification(
    content: String,
    actor: String,
    at_iso: Option<String>,
    use_pyyaml: bool,
) -> Result<String, String> {
    docs::stamp_human_verification_public(content, actor, at_iso, use_pyyaml)
}
