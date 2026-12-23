//! Python bindings for `scripts/vault_correct.py`: generated from the signatures in `port.rs` by rust-anything.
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

fn find_vault_root_inner(start_path: Option<Bound<'_, PyAny>>) -> Result<Value, String> {
    let start_path: Option<Value> = match &start_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::find_vault_root(start_path)?;
    Ok(out)
}

/// `find_vault_root`.
#[pyfunction]
#[pyo3(name = "find_vault_root", signature = (start_path=None))]
fn find_vault_root(py: Python<'_>, start_path: Option<Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
    find_vault_root_inner(start_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn parse_frontmatter_inner(content: Bound<'_, PyAny>) -> Result<Value, String> {
    let content: Value = crate::pyconv::FromPy::from_py(&content)?;
    let out = port::parse_frontmatter(content)?;
    Ok(out)
}

/// `parse_frontmatter`.
#[pyfunction]
#[pyo3(name = "parse_frontmatter", signature = (content))]
fn parse_frontmatter(py: Python<'_>, content: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    parse_frontmatter_inner(content)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn update_frontmatter_date_inner(
    content: Bound<'_, PyAny>,
    new_date: Option<String>,
) -> Result<String, String> {
    let content: Value = crate::pyconv::FromPy::from_py(&content)?;
    let out = port::update_frontmatter_date(content, new_date)?;
    Ok(out)
}

/// `update_frontmatter_date`.
#[pyfunction]
#[pyo3(name = "update_frontmatter_date", signature = (content, new_date=None))]
fn update_frontmatter_date(
    content: Bound<'_, PyAny>,
    new_date: Option<String>,
) -> PyResult<String> {
    update_frontmatter_date_inner(content, new_date).map_err(error)
}

fn is_reserved_or_instruction_path_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
) -> Result<Value, String> {
    let file_path: Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::is_reserved_or_instruction_path(file_path, vault_root)?;
    Ok(out)
}

/// `is_reserved_or_instruction_path`.
#[pyfunction]
#[pyo3(name = "is_reserved_or_instruction_path", signature = (file_path, vault_root))]
fn is_reserved_or_instruction_path(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    is_reserved_or_instruction_path_inner(file_path, vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn is_historical_note_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    frontmatter: Bound<'_, PyAny>,
) -> Result<Value, String> {
    let file_path: Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let frontmatter: Value = crate::pyconv::FromPy::from_py(&frontmatter)?;
    let out = port::is_historical_note(file_path, vault_root, frontmatter)?;
    Ok(out)
}

/// `is_historical_note`.
#[pyfunction]
#[pyo3(name = "is_historical_note", signature = (file_path, vault_root, frontmatter))]
fn is_historical_note(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    frontmatter: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    is_historical_note_inner(file_path, vault_root, frontmatter)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn find_candidate_notes_inner(
    vault_root: Bound<'_, PyAny>,
    terms: Bound<'_, PyAny>,
    exclude_patterns: Option<Bound<'_, PyAny>>,
) -> Result<Vec<Value>, String> {
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let terms: Value = crate::pyconv::FromPy::from_py(&terms)?;
    let exclude_patterns: Option<Value> = match &exclude_patterns {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::find_candidate_notes(vault_root, terms, exclude_patterns)?;
    Ok(out)
}

/// `find_candidate_notes`.
#[pyfunction]
#[pyo3(name = "find_candidate_notes", signature = (vault_root, terms, exclude_patterns=None))]
fn find_candidate_notes(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    terms: Bound<'_, PyAny>,
    exclude_patterns: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    find_candidate_notes_inner(vault_root, terms, exclude_patterns)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn classify_notes_inner(
    matched_files: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    target_authoritative: Option<String>,
    fact: String,
) -> Result<Value, String> {
    let matched_files: Vec<Value> = crate::pyconv::FromPy::from_py(&matched_files)?;
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::classify_notes(matched_files, vault_root, target_authoritative, fact)?;
    Ok(out)
}

/// `classify_notes`.
#[pyfunction]
#[pyo3(name = "classify_notes", signature = (matched_files, vault_root, target_authoritative=None, fact=String::from("")))]
fn classify_notes(
    py: Python<'_>,
    matched_files: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    target_authoritative: Option<String>,
    fact: String,
) -> PyResult<Py<PyAny>> {
    classify_notes_inner(matched_files, vault_root, target_authoritative, fact)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn replace_restatements_with_link_inner(
    content: Bound<'_, PyAny>,
    stale_patterns: Bound<'_, PyAny>,
    authoritative_title: Bound<'_, PyAny>,
    warnings_out: Option<Bound<'_, PyAny>>,
) -> Result<Value, String> {
    let content: Value = crate::pyconv::FromPy::from_py(&content)?;
    let stale_patterns: Value = crate::pyconv::FromPy::from_py(&stale_patterns)?;
    let authoritative_title: Value = crate::pyconv::FromPy::from_py(&authoritative_title)?;
    let warnings_out: Option<Value> = match &warnings_out {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::replace_restatements_with_link(
        content,
        stale_patterns,
        authoritative_title,
        warnings_out,
    )?;
    Ok(out)
}

/// `replace_restatements_with_link`.
#[pyfunction]
#[pyo3(name = "replace_restatements_with_link", signature = (content, stale_patterns, authoritative_title, warnings_out=None))]
fn replace_restatements_with_link(
    py: Python<'_>,
    content: Bound<'_, PyAny>,
    stale_patterns: Bound<'_, PyAny>,
    authoritative_title: Bound<'_, PyAny>,
    warnings_out: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    replace_restatements_with_link_inner(content, stale_patterns, authoritative_title, warnings_out)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn execute_vault_correction_inner(
    vault_root: Bound<'_, PyAny>,
    fact: Bound<'_, PyAny>,
    stale_claim: Option<String>,
    target_authoritative: Option<String>,
    dry_run: Option<bool>,
    auto: Option<bool>,
    replacement: Option<String>,
    apply: Option<bool>,
) -> Result<Value, String> {
    let vault_root: Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let fact: Value = crate::pyconv::FromPy::from_py(&fact)?;
    let out = port::execute_vault_correction(
        vault_root,
        fact,
        stale_claim,
        target_authoritative,
        dry_run,
        auto,
        replacement,
        apply,
    )?;
    Ok(out)
}

/// `execute_vault_correction`.
#[pyfunction]
#[pyo3(name = "execute_vault_correction", signature = (vault_root, fact, stale_claim=None, target_authoritative=None, dry_run=false, auto=false, replacement=None, apply=None))]
fn execute_vault_correction(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    fact: Bound<'_, PyAny>,
    stale_claim: Option<String>,
    target_authoritative: Option<String>,
    dry_run: Option<bool>,
    auto: Option<bool>,
    replacement: Option<String>,
    apply: Option<bool>,
) -> PyResult<Py<PyAny>> {
    execute_vault_correction_inner(
        vault_root,
        fact,
        stale_claim,
        target_authoritative,
        dry_run,
        auto,
        replacement,
        apply,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(find_vault_root, m)?)?;
    m.add_function(wrap_pyfunction!(parse_frontmatter, m)?)?;
    m.add_function(wrap_pyfunction!(update_frontmatter_date, m)?)?;
    m.add_function(wrap_pyfunction!(is_reserved_or_instruction_path, m)?)?;
    m.add_function(wrap_pyfunction!(is_historical_note, m)?)?;
    m.add_function(wrap_pyfunction!(find_candidate_notes, m)?)?;
    m.add_function(wrap_pyfunction!(classify_notes, m)?)?;
    m.add_function(wrap_pyfunction!(replace_restatements_with_link, m)?)?;
    m.add_function(wrap_pyfunction!(execute_vault_correction, m)?)?;
    Ok(())
}
