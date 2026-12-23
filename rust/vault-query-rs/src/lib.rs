//! Python bindings for `scripts/vault_query.py`: generated from the signatures in `port.rs` by rust-anything.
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

fn tokenize_for_bm25_inner(text: Bound<'_, PyAny>) -> Result<Vec<String>, String> {
    let text: Value = crate::pyconv::FromPy::from_py(&text)?;
    let out = port::tokenize_for_bm25(text)?;
    Ok(out)
}

/// `tokenize_for_bm25`.
#[pyfunction]
#[pyo3(name = "tokenize_for_bm25", signature = (text))]
fn tokenize_for_bm25(text: Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    tokenize_for_bm25_inner(text).map_err(error)
}

fn expand_customer_anonymization_variants_inner(
    anonymizations: Bound<'_, PyAny>,
) -> Result<Value, String> {
    let anonymizations: Value = crate::pyconv::FromPy::from_py(&anonymizations)?;
    let out = port::expand_customer_anonymization_variants(anonymizations)?;
    Ok(out)
}

/// `expand_customer_anonymization_variants`.
#[pyfunction]
#[pyo3(name = "expand_customer_anonymization_variants", signature = (anonymizations))]
fn expand_customer_anonymization_variants(
    py: Python<'_>,
    anonymizations: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    expand_customer_anonymization_variants_inner(anonymizations)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn normalize_query_for_dlp_inner(query: Bound<'_, PyAny>) -> Result<String, String> {
    let query: Value = crate::pyconv::FromPy::from_py(&query)?;
    let out = port::normalize_query_for_dlp(query)?;
    Ok(out)
}

/// `normalize_query_for_dlp`.
#[pyfunction]
#[pyo3(name = "normalize_query_for_dlp", signature = (query))]
fn normalize_query_for_dlp(query: Bound<'_, PyAny>) -> PyResult<String> {
    normalize_query_for_dlp_inner(query).map_err(error)
}

fn compute_bm25_idf_inner(n_docs: Bound<'_, PyAny>, df: Bound<'_, PyAny>) -> Result<f64, String> {
    let n_docs: Value = crate::pyconv::FromPy::from_py(&n_docs)?;
    let df: Value = crate::pyconv::FromPy::from_py(&df)?;
    let out = port::compute_bm25_idf(n_docs, df)?;
    Ok(out)
}

/// `compute_bm25_idf`.
#[pyfunction]
#[pyo3(name = "compute_bm25_idf", signature = (n_docs, df))]
fn compute_bm25_idf(n_docs: Bound<'_, PyAny>, df: Bound<'_, PyAny>) -> PyResult<f64> {
    compute_bm25_idf_inner(n_docs, df).map_err(error)
}

fn format_untrusted_raw_snippet_inner(
    rel_path: Bound<'_, PyAny>,
    snippet_text: Bound<'_, PyAny>,
) -> Result<String, String> {
    let rel_path: Value = crate::pyconv::FromPy::from_py(&rel_path)?;
    let snippet_text: Value = crate::pyconv::FromPy::from_py(&snippet_text)?;
    let out = port::format_untrusted_raw_snippet(rel_path, snippet_text)?;
    Ok(out)
}

/// `format_untrusted_raw_snippet`.
#[pyfunction]
#[pyo3(name = "format_untrusted_raw_snippet", signature = (rel_path, snippet_text))]
fn format_untrusted_raw_snippet(
    rel_path: Bound<'_, PyAny>,
    snippet_text: Bound<'_, PyAny>,
) -> PyResult<String> {
    format_untrusted_raw_snippet_inner(rel_path, snippet_text).map_err(error)
}

fn extract_note_fields_inner(
    content_or_path: Bound<'_, PyAny>,
    stem: String,
) -> Result<Value, String> {
    let content_or_path: Value = crate::pyconv::FromPy::from_py(&content_or_path)?;
    let out = port::extract_note_fields(content_or_path, stem)?;
    Ok(out)
}

/// `extract_note_fields`.
#[pyfunction]
#[pyo3(name = "extract_note_fields", signature = (content_or_path, stem=String::from("")))]
fn extract_note_fields(
    py: Python<'_>,
    content_or_path: Bound<'_, PyAny>,
    stem: String,
) -> PyResult<Py<PyAny>> {
    extract_note_fields_inner(content_or_path, stem)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn iter_vault_markdown_files_inner(
    root_dir: Bound<'_, PyAny>,
    subdirs: Option<Bound<'_, PyAny>>,
    include_raw: bool,
) -> Result<Vec<Value>, String> {
    let root_dir: Value = crate::pyconv::FromPy::from_py(&root_dir)?;
    let subdirs: Option<Value> = match &subdirs {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::iter_vault_markdown_files(root_dir, subdirs, include_raw)?;
    Ok(out)
}

/// `iter_vault_markdown_files`.
#[pyfunction]
#[pyo3(name = "iter_vault_markdown_files", signature = (root_dir, *, subdirs=None, include_raw=false))]
fn iter_vault_markdown_files(
    py: Python<'_>,
    root_dir: Bound<'_, PyAny>,
    subdirs: Option<Bound<'_, PyAny>>,
    include_raw: bool,
) -> PyResult<Py<PyAny>> {
    iter_vault_markdown_files_inner(root_dir, subdirs, include_raw)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn score_notes_bm25_inner(
    root_dir: Bound<'_, PyAny>,
    query: Bound<'_, PyAny>,
    subdirs: Option<Bound<'_, PyAny>>,
    include_raw: bool,
    limit: i64,
    k1: Option<Bound<'_, PyAny>>,
    b: Option<Bound<'_, PyAny>>,
) -> Result<Vec<Value>, String> {
    let root_dir: Value = crate::pyconv::FromPy::from_py(&root_dir)?;
    let query: Value = crate::pyconv::FromPy::from_py(&query)?;
    let subdirs: Option<Value> = match &subdirs {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let k1: Option<Value> = match &k1 {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let b: Option<Value> = match &b {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::score_notes_bm25(root_dir, query, subdirs, include_raw, limit, k1, b)?;
    Ok(out)
}

/// `score_notes_bm25`.
#[pyfunction]
#[pyo3(name = "score_notes_bm25", signature = (root_dir, query, *, subdirs=None, include_raw=false, limit=10, k1=None, b=None))]
fn score_notes_bm25(
    py: Python<'_>,
    root_dir: Bound<'_, PyAny>,
    query: Bound<'_, PyAny>,
    subdirs: Option<Bound<'_, PyAny>>,
    include_raw: bool,
    limit: i64,
    k1: Option<Bound<'_, PyAny>>,
    b: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    score_notes_bm25_inner(root_dir, query, subdirs, include_raw, limit, k1, b)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn search_vault_inner(
    vault_root: Bound<'_, PyAny>,
    query: Bound<'_, PyAny>,
    limit: i64,
    include_raw: bool,
    subdirs: Option<Bound<'_, PyAny>>,
) -> Result<Value, String> {
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let query: Value = crate::pyconv::FromPy::from_py(&query)?;
    let subdirs: Option<Value> = match &subdirs {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::search_vault(vault_root, query, limit, include_raw, subdirs)?;
    Ok(out)
}

/// `search_vault`.
#[pyfunction]
#[pyo3(name = "search_vault", signature = (vault_root, query, *, limit=10, include_raw=false, subdirs=None))]
fn search_vault(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    query: Bound<'_, PyAny>,
    limit: i64,
    include_raw: bool,
    subdirs: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    search_vault_inner(vault_root, query, limit, include_raw, subdirs)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn check_duplicate_inner(
    vault_root: Bound<'_, PyAny>,
    candidate_text: Bound<'_, PyAny>,
    limit: i64,
) -> Result<Value, String> {
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let candidate_text: Value = crate::pyconv::FromPy::from_py(&candidate_text)?;
    let out = port::check_duplicate(vault_root, candidate_text, limit)?;
    Ok(out)
}

/// `check_duplicate`.
#[pyfunction]
#[pyo3(name = "check_duplicate", signature = (vault_root, candidate_text, *, limit=5))]
fn check_duplicate(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    candidate_text: Bound<'_, PyAny>,
    limit: i64,
) -> PyResult<Py<PyAny>> {
    check_duplicate_inner(vault_root, candidate_text, limit)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[cfg(feature = "extension")]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tokenize_for_bm25, m)?)?;
    m.add_function(wrap_pyfunction!(expand_customer_anonymization_variants, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_query_for_dlp, m)?)?;
    m.add_function(wrap_pyfunction!(compute_bm25_idf, m)?)?;
    m.add_function(wrap_pyfunction!(format_untrusted_raw_snippet, m)?)?;
    m.add_function(wrap_pyfunction!(extract_note_fields, m)?)?;
    m.add_function(wrap_pyfunction!(iter_vault_markdown_files, m)?)?;
    m.add_function(wrap_pyfunction!(score_notes_bm25, m)?)?;
    m.add_function(wrap_pyfunction!(search_vault, m)?)?;
    m.add_function(wrap_pyfunction!(check_duplicate, m)?)?;
    Ok(())
}
