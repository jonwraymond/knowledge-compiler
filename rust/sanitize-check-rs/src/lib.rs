//! Python bindings for `scripts/sanitize_check.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

use serde_json::Value;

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

fn normalize_shadow_view_inner(text: String) -> Result<String, String> {
    let out = port::normalize_shadow_view(text)?;
    Ok(out)
}

/// `normalize_shadow_view`.
#[pyfunction]
#[pyo3(name = "normalize_shadow_view", signature = (text))]
fn normalize_shadow_view(text: String) -> PyResult<String> {
    normalize_shadow_view_inner(text).map_err(error)
}

fn collect_repo_link_targets_inner(repo_root: Bound<'_, PyAny>) -> Result<Value, String> {
    let repo_root: Value = crate::pyconv::FromPy::from_py(&repo_root)?;
    let out = port::collect_repo_link_targets(repo_root)?;
    Ok(out)
}

/// `collect_repo_link_targets`.
#[pyfunction]
#[pyo3(name = "collect_repo_link_targets", signature = (repo_root))]
fn collect_repo_link_targets(py: Python<'_>, repo_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    collect_repo_link_targets_inner(repo_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn detect_private_entity_wikilinks_inner(
    content: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> Result<Vec<Value>, String> {
    let content: Value = crate::pyconv::FromPy::from_py(&content)?;
    let vault_root: Option<Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let valid_targets: Option<Value> = match &valid_targets {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::detect_private_entity_wikilinks(content, vault_root, valid_targets)?;
    Ok(out)
}

/// `detect_private_entity_wikilinks`.
#[pyfunction]
#[pyo3(name = "detect_private_entity_wikilinks", signature = (content, vault_root=None, valid_targets=None))]
fn detect_private_entity_wikilinks(
    py: Python<'_>,
    content: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    detect_private_entity_wikilinks_inner(content, vault_root, valid_targets)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn rewrite_private_entity_wikilinks_inner(
    content: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> Result<Value, String> {
    let content: Value = crate::pyconv::FromPy::from_py(&content)?;
    let vault_root: Option<Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let valid_targets: Option<Value> = match &valid_targets {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::rewrite_private_entity_wikilinks(content, vault_root, valid_targets)?;
    Ok(out)
}

/// `rewrite_private_entity_wikilinks`.
#[pyfunction]
#[pyo3(name = "rewrite_private_entity_wikilinks", signature = (content, vault_root=None, valid_targets=None))]
fn rewrite_private_entity_wikilinks(
    py: Python<'_>,
    content: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    rewrite_private_entity_wikilinks_inner(content, vault_root, valid_targets)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn scan_markdown_file_inner(
    file_path: Bound<'_, PyAny>,
    repo_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
    dynamic_customers: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
    strict: bool,
) -> Result<Vec<Value>, String> {
    let file_path: Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let repo_root: Option<Value> = match &repo_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let valid_targets: Option<Value> = match &valid_targets {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let dynamic_customers: Option<Value> = match &dynamic_customers {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_root: Option<Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::scan_markdown_file(
        file_path,
        repo_root,
        valid_targets,
        dynamic_customers,
        vault_root,
        strict,
    )?;
    Ok(out)
}

/// `scan_markdown_file`.
#[pyfunction]
#[pyo3(name = "scan_markdown_file", signature = (file_path, repo_root=None, valid_targets=None, dynamic_customers=None, vault_root=None, strict=true))]
fn scan_markdown_file(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    repo_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
    dynamic_customers: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
    strict: bool,
) -> PyResult<Py<PyAny>> {
    scan_markdown_file_inner(
        file_path,
        repo_root,
        valid_targets,
        dynamic_customers,
        vault_root,
        strict,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn run_sanitize_check_inner(
    targets: Bound<'_, PyAny>,
    repo_root: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
    strict: bool,
    fix: bool,
) -> Result<Value, String> {
    let targets: Value = crate::pyconv::FromPy::from_py(&targets)?;
    let repo_root: Option<Value> = match &repo_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_root: Option<Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::run_sanitize_check(targets, repo_root, vault_root, strict, fix)?;
    Ok(out)
}

/// `run_sanitize_check`.
#[pyfunction]
#[pyo3(name = "run_sanitize_check", signature = (targets, repo_root=None, vault_root=None, strict=true, fix=false))]
fn run_sanitize_check(
    py: Python<'_>,
    targets: Bound<'_, PyAny>,
    repo_root: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
    strict: bool,
    fix: bool,
) -> PyResult<Py<PyAny>> {
    run_sanitize_check_inner(targets, repo_root, vault_root, strict, fix)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(normalize_shadow_view, m)?)?;
    m.add_function(wrap_pyfunction!(collect_repo_link_targets, m)?)?;
    m.add_function(wrap_pyfunction!(detect_private_entity_wikilinks, m)?)?;
    m.add_function(wrap_pyfunction!(rewrite_private_entity_wikilinks, m)?)?;
    m.add_function(wrap_pyfunction!(scan_markdown_file, m)?)?;
    m.add_function(wrap_pyfunction!(run_sanitize_check, m)?)?;
    Ok(())
}
