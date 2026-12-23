//! Python bindings for `scripts/vault_lint.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

fn error(message: String) -> PyErr {
    use pyo3::exceptions as e;
    let (kind, text) = message.split_once(": ").unwrap_or(("", message.as_str()));
    let text = text.to_string();
    match kind {
        "TypeError" => e::PyTypeError::new_err(text),
        "KeyError" => e::PyKeyError::new_err(text),
        "IndexError" => e::PyIndexError::new_err(text),
        "OverflowError" => e::PyOverflowError::new_err(text),
        "ZeroDivisionError" => e::PyZeroDivisionError::new_err(text),
        "AttributeError" => e::PyAttributeError::new_err(text),
        "RuntimeError" => e::PyRuntimeError::new_err(text),
        "NotImplementedError" => e::PyNotImplementedError::new_err(text),
        "LookupError" => e::PyLookupError::new_err(text),
        "ArithmeticError" => e::PyArithmeticError::new_err(text),
        "UnicodeError" => e::PyUnicodeError::new_err(text),
        "ValueError" => e::PyValueError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn check_upstream_okf_version_inner(timeout: f64) -> Result<serde_json::Value, String> {
    let out = port::check_upstream_okf_version(timeout)?;
    Ok(out)
}

/// `check_upstream_okf_version`.
#[pyfunction]
#[pyo3(name = "check_upstream_okf_version", signature = (timeout=5.0))]
fn check_upstream_okf_version(py: Python<'_>, timeout: f64) -> PyResult<Py<PyAny>> {
    check_upstream_okf_version_inner(timeout)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn find_vault_root_inner(start_path: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let start_path: serde_json::Value = crate::pyconv::FromPy::from_py(&start_path)?;
    let out = port::find_vault_root(start_path)?;
    Ok(out)
}

/// `find_vault_root`.
#[pyfunction]
#[pyo3(name = "find_vault_root", signature = (start_path))]
fn find_vault_root(py: Python<'_>, start_path: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    find_vault_root_inner(start_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn parse_simple_yaml_inner(text: String) -> Result<serde_json::Value, String> {
    let out = port::parse_simple_yaml(text)?;
    Ok(out)
}

/// `parse_simple_yaml`.
#[pyfunction]
#[pyo3(name = "parse_simple_yaml", signature = (text))]
fn parse_simple_yaml(py: Python<'_>, text: String) -> PyResult<Py<PyAny>> {
    parse_simple_yaml_inner(text)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn approve_human_note_inner(
    vault_root: Bound<'_, PyAny>,
    note_path: Bound<'_, PyAny>,
    actor: Option<String>,
    at_iso: Option<String>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let note_path: serde_json::Value = crate::pyconv::FromPy::from_py(&note_path)?;
    let out = port::approve_human_note(vault_root, note_path, actor, at_iso)?;
    Ok(out)
}

/// `approve_human_note`.
#[pyfunction]
#[pyo3(name = "approve_human_note", signature = (vault_root, note_path, actor=None, at_iso=None))]
fn approve_human_note(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    note_path: Bound<'_, PyAny>,
    actor: Option<String>,
    at_iso: Option<String>,
) -> PyResult<Py<PyAny>> {
    approve_human_note_inner(vault_root, note_path, actor, at_iso)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn generate_dedup_manifest_inner(
    vault_root: Bound<'_, PyAny>,
    out_path: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out_path: serde_json::Value = crate::pyconv::FromPy::from_py(&out_path)?;
    let out = port::generate_dedup_manifest(vault_root, out_path)?;
    Ok(out)
}

/// `generate_dedup_manifest`.
#[pyfunction]
#[pyo3(name = "generate_dedup_manifest", signature = (vault_root, out_path))]
fn generate_dedup_manifest(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    out_path: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    generate_dedup_manifest_inner(vault_root, out_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn apply_dedup_manifest_inner(
    vault_root: Bound<'_, PyAny>,
    manifest_path: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let manifest_path: serde_json::Value = crate::pyconv::FromPy::from_py(&manifest_path)?;
    let out = port::apply_dedup_manifest(vault_root, manifest_path)?;
    Ok(out)
}

/// `apply_dedup_manifest`.
#[pyfunction]
#[pyo3(name = "apply_dedup_manifest", signature = (vault_root, manifest_path))]
fn apply_dedup_manifest(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    manifest_path: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    apply_dedup_manifest_inner(vault_root, manifest_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn convert_wikilinks_to_markdown_links_inner(
    vault_root: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::convert_wikilinks_to_markdown_links(vault_root)?;
    Ok(out)
}

/// `convert_wikilinks_to_markdown_links`.
#[pyfunction]
#[pyo3(name = "convert_wikilinks_to_markdown_links", signature = (vault_root))]
fn convert_wikilinks_to_markdown_links(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    convert_wikilinks_to_markdown_links_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn migrate_vault_to_v03_inner(
    vault_root: Bound<'_, PyAny>,
    portable_links: bool,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::migrate_vault_to_v03(vault_root, portable_links)?;
    Ok(out)
}

/// `migrate_vault_to_v03`.
#[pyfunction]
#[pyo3(name = "migrate_vault_to_v03", signature = (vault_root, portable_links=false))]
fn migrate_vault_to_v03(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    portable_links: bool,
) -> PyResult<Py<PyAny>> {
    migrate_vault_to_v03_inner(vault_root, portable_links)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn run_vault_lint_inner(
    vault_root: Bound<'_, PyAny>,
    auto_fix: bool,
    as_json: bool,
    check_okf_upstream: bool,
    strict: bool,
    migrate_sources: bool,
    migrate_v03: bool,
    portable_links: bool,
    strict_drift: bool,
    include_mentions: bool,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::run_vault_lint(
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
    )?;
    Ok(out)
}

/// `run_vault_lint`.
#[pyfunction]
#[pyo3(name = "run_vault_lint", signature = (vault_root, auto_fix=false, as_json=false, check_okf_upstream=false, strict=false, migrate_sources=false, migrate_v03=false, portable_links=false, strict_drift=false, include_mentions=false))]
fn run_vault_lint(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    auto_fix: bool,
    as_json: bool,
    check_okf_upstream: bool,
    strict: bool,
    migrate_sources: bool,
    migrate_v03: bool,
    portable_links: bool,
    strict_drift: bool,
    include_mentions: bool,
) -> PyResult<Py<PyAny>> {
    run_vault_lint_inner(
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
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[cfg(feature = "extension")]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(check_upstream_okf_version, m)?)?;
    m.add_function(wrap_pyfunction!(find_vault_root, m)?)?;
    m.add_function(wrap_pyfunction!(parse_simple_yaml, m)?)?;
    m.add_function(wrap_pyfunction!(approve_human_note, m)?)?;
    m.add_function(wrap_pyfunction!(generate_dedup_manifest, m)?)?;
    m.add_function(wrap_pyfunction!(apply_dedup_manifest, m)?)?;
    m.add_function(wrap_pyfunction!(convert_wikilinks_to_markdown_links, m)?)?;
    m.add_function(wrap_pyfunction!(migrate_vault_to_v03, m)?)?;
    m.add_function(wrap_pyfunction!(run_vault_lint, m)?)?;
    Ok(())
}
