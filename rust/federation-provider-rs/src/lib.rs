//! Python bindings for `scripts/federation_provider.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

// `SecurityException` is the source's `Exception` subclass raised by the
// shared-pattern isolation boundary. Added by the port after `rust-anything refresh`.
pyo3::create_exception!(
    federation_provider_rs,
    SecurityException,
    pyo3::exceptions::PyException
);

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
        "SecurityException" => SecurityException::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn detect_canonical_products_inner(text: String) -> Result<Vec<String>, String> {
    let out = port::detect_canonical_products(text)?;
    Ok(out)
}

/// `detect_canonical_products`.
#[pyfunction]
#[pyo3(name = "detect_canonical_products", signature = (text))]
fn detect_canonical_products(text: String) -> PyResult<Vec<String>> {
    detect_canonical_products_inner(text).map_err(error)
}

fn resolve_ce_patterns_root_inner(
    explicit_path: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let explicit_path: Option<serde_json::Value> = match &explicit_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::resolve_ce_patterns_root(explicit_path)?;
    Ok(out)
}

/// `resolve_ce_patterns_root`.
#[pyfunction]
#[pyo3(name = "resolve_ce_patterns_root", signature = (explicit_path=None))]
fn resolve_ce_patterns_root(
    py: Python<'_>,
    explicit_path: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    resolve_ce_patterns_root_inner(explicit_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn list_ce_patterns_catalog_inner(
    ce_patterns_root: Option<Bound<'_, PyAny>>,
) -> Result<Vec<serde_json::Value>, String> {
    let ce_patterns_root: Option<serde_json::Value> = match &ce_patterns_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::list_ce_patterns_catalog(ce_patterns_root)?;
    Ok(out)
}

/// `list_ce_patterns_catalog`.
#[pyfunction]
#[pyo3(name = "list_ce_patterns_catalog", signature = (ce_patterns_root=None))]
fn list_ce_patterns_catalog(
    py: Python<'_>,
    ce_patterns_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    list_ce_patterns_catalog_inner(ce_patterns_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn normalize_okf_concept_id_inner(title_or_stem: String) -> Result<String, String> {
    let out = port::normalize_okf_concept_id(title_or_stem)?;
    Ok(out)
}

/// `normalize_okf_concept_id`.
#[pyfunction]
#[pyo3(name = "normalize_okf_concept_id", signature = (title_or_stem))]
fn normalize_okf_concept_id(title_or_stem: String) -> PyResult<String> {
    normalize_okf_concept_id_inner(title_or_stem).map_err(error)
}

fn defang_non_allowlisted_links_inner(
    markdown_text: String,
    allowlisted_domains: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let allowlisted_domains: Option<serde_json::Value> = match &allowlisted_domains {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::defang_non_allowlisted_links(markdown_text, allowlisted_domains)?;
    Ok(out)
}

/// `defang_non_allowlisted_links`.
#[pyfunction]
#[pyo3(name = "defang_non_allowlisted_links", signature = (markdown_text, allowlisted_domains=None))]
fn defang_non_allowlisted_links(
    py: Python<'_>,
    markdown_text: String,
    allowlisted_domains: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    defang_non_allowlisted_links_inner(markdown_text, allowlisted_domains)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn polish_markdown_for_okf_export_inner(
    markdown_body: String,
) -> Result<serde_json::Value, String> {
    let out = port::polish_markdown_for_okf_export(markdown_body)?;
    Ok(out)
}

/// `polish_markdown_for_okf_export`.
#[pyfunction]
#[pyo3(name = "polish_markdown_for_okf_export", signature = (markdown_body))]
fn polish_markdown_for_okf_export(py: Python<'_>, markdown_body: String) -> PyResult<Py<PyAny>> {
    polish_markdown_for_okf_export_inner(markdown_body)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_caller_ldap_inner() -> Result<String, String> {
    let out = port::resolve_caller_ldap()?;
    Ok(out)
}

/// `resolve_caller_ldap`.
#[pyfunction]
#[pyo3(name = "resolve_caller_ldap", signature = ())]
fn resolve_caller_ldap() -> PyResult<String> {
    resolve_caller_ldap_inner().map_err(error)
}

fn sanitize_query_for_federation_inner(
    query: String,
    obsidian_vault_root: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let obsidian_vault_root: Option<serde_json::Value> = match &obsidian_vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::sanitize_query_for_federation(query, obsidian_vault_root)?;
    Ok(out)
}

/// `sanitize_query_for_federation`.
#[pyfunction]
#[pyo3(name = "sanitize_query_for_federation", signature = (query, obsidian_vault_root=None))]
fn sanitize_query_for_federation(
    py: Python<'_>,
    query: String,
    obsidian_vault_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    sanitize_query_for_federation_inner(query, obsidian_vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn verify_ce_patterns_isolation_inner(
    note_path: Bound<'_, PyAny>,
    ce_patterns_root: Option<Bound<'_, PyAny>>,
    obsidian_vault_root: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let note_path: serde_json::Value = crate::pyconv::FromPy::from_py(&note_path)?;
    let ce_patterns_root: Option<serde_json::Value> = match &ce_patterns_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let obsidian_vault_root: Option<serde_json::Value> = match &obsidian_vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::verify_ce_patterns_isolation(note_path, ce_patterns_root, obsidian_vault_root)?;
    Ok(out)
}

/// `verify_ce_patterns_isolation`.
#[pyfunction]
#[pyo3(name = "verify_ce_patterns_isolation", signature = (note_path, ce_patterns_root=None, obsidian_vault_root=None))]
fn verify_ce_patterns_isolation(
    py: Python<'_>,
    note_path: Bound<'_, PyAny>,
    ce_patterns_root: Option<Bound<'_, PyAny>>,
    obsidian_vault_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    verify_ce_patterns_isolation_inner(note_path, ce_patterns_root, obsidian_vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
#[cfg(feature = "extension")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(detect_canonical_products, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_ce_patterns_root, m)?)?;
    m.add_function(wrap_pyfunction!(list_ce_patterns_catalog, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_okf_concept_id, m)?)?;
    m.add_function(wrap_pyfunction!(defang_non_allowlisted_links, m)?)?;
    m.add_function(wrap_pyfunction!(polish_markdown_for_okf_export, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_caller_ldap, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_query_for_federation, m)?)?;
    m.add_function(wrap_pyfunction!(verify_ce_patterns_isolation, m)?)?;
    m.add("SecurityException", m.py().get_type::<SecurityException>())?;
    Ok(())
}
