//! The Rust port of `scripts/vault_lint.py`.
//!
//! OKF v0.3/v0.2 vault linter, conformance auditor, dedup manifest engine,
//! v0.3 migrator and portable-link converter. The OKF frontmatter/YAML
//! semantics and helpers come from `okf-rs::port`; path/text helpers come from
//! `kc-vault-shared`.

#![forbid(unsafe_code)]

pub mod approve;
pub mod dedup;
pub mod lint;
pub mod md;
pub mod migrate;
pub mod util;

use serde_json::Value;

pub fn check_upstream_okf_version(timeout: f64) -> Result<Value, String> {
    Ok(lint::check_upstream_okf_version(timeout))
}

pub fn find_vault_root(start_path: Value) -> Result<Value, String> {
    lint::find_vault_root(start_path)
}

pub fn parse_simple_yaml(text: String) -> Result<Value, String> {
    Ok(lint::parse_simple_yaml(text))
}

pub fn approve_human_note(
    vault_root: Value,
    note_path: Value,
    actor: Option<String>,
    at_iso: Option<String>,
) -> Result<Value, String> {
    Ok(approve::approve_human_note(
        vault_root, note_path, actor, at_iso,
    ))
}

pub fn generate_dedup_manifest(vault_root: Value, out_path: Value) -> Result<Value, String> {
    Ok(dedup::generate_dedup_manifest(vault_root, out_path))
}

pub fn apply_dedup_manifest(vault_root: Value, manifest_path: Value) -> Result<Value, String> {
    Ok(dedup::apply_dedup_manifest(vault_root, manifest_path))
}

pub fn convert_wikilinks_to_markdown_links(vault_root: Value) -> Result<Value, String> {
    let path = util::py_path(&vault_root)?;
    Ok(migrate::convert_wikilinks_to_markdown_links_path(&path))
}

pub fn migrate_vault_to_v03(vault_root: Value, portable_links: bool) -> Result<Value, String> {
    Ok(migrate::migrate_vault_to_v03_value(
        vault_root,
        portable_links,
    ))
}

pub fn run_vault_lint(
    vault_root: Value,
    auto_fix: bool,
    as_json: bool,
    check_okf_upstream: bool,
    strict: bool,
    migrate_sources: bool,
    migrate_v03: bool,
    portable_links: bool,
    strict_drift: bool,
    include_mentions: bool,
) -> Result<Value, String> {
    Ok(lint::run_vault_lint_full(
        vault_root,
        auto_fix,
        as_json,
        check_okf_upstream,
        strict,
        migrate_sources,
        migrate_v03,
        portable_links,
        strict_drift,
        include_mentions,
    ))
}
