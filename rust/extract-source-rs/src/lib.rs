//! Python bindings for `skills/ingest/scripts/extract_source.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The extractor raises from `open`, `mkdir`, `Path.stat` and
        // `save_cache`'s rename: these OS classes are part of its contract
        // too (added by the port after `rust-anything refresh`).
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "FileExistsError" => e::PyFileExistsError::new_err(text),
        "PermissionError" => e::PyPermissionError::new_err(text),
        "NotADirectoryError" => e::PyNotADirectoryError::new_err(text),
        "IsADirectoryError" => e::PyIsADirectoryError::new_err(text),
        "OSError" => e::PyOSError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn validate_safe_ooxml_zip_inner(file_path: Bound<'_, PyAny>) -> Result<bool, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let out = port::validate_safe_ooxml_zip(file_path)?;
    Ok(out)
}

/// `validate_safe_ooxml_zip`.
#[pyfunction]
#[pyo3(name = "validate_safe_ooxml_zip", signature = (file_path))]
fn validate_safe_ooxml_zip(file_path: Bound<'_, PyAny>) -> PyResult<bool> {
    validate_safe_ooxml_zip_inner(file_path).map_err(error)
}

fn validate_public_https_url_inner(url: String) -> Result<Vec<String>, String> {
    let out = port::validate_public_https_url(url)?;
    Ok(out)
}

/// `validate_public_https_url`.
#[pyfunction]
#[pyo3(name = "validate_public_https_url", signature = (url))]
fn validate_public_https_url(url: String) -> PyResult<Vec<String>> {
    validate_public_https_url_inner(url).map_err(error)
}

fn compute_sha256_inner(file_path: Bound<'_, PyAny>) -> Result<String, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let out = port::compute_sha256(file_path)?;
    Ok(out)
}

/// `compute_sha256`.
#[pyfunction]
#[pyo3(name = "compute_sha256", signature = (file_path))]
fn compute_sha256(file_path: Bound<'_, PyAny>) -> PyResult<String> {
    compute_sha256_inner(file_path).map_err(error)
}

fn compute_string_sha256_inner(content: String) -> Result<String, String> {
    let out = port::compute_string_sha256(content)?;
    Ok(out)
}

/// `compute_string_sha256`.
#[pyfunction]
#[pyo3(name = "compute_string_sha256", signature = (content))]
fn compute_string_sha256(content: String) -> PyResult<String> {
    compute_string_sha256_inner(content).map_err(error)
}

fn find_vault_root_inner(
    start_path: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let start_path: Option<serde_json::Value> = match &start_path {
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

fn get_cache_path_inner(vault_root: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::get_cache_path(vault_root)?;
    Ok(out)
}

/// `get_cache_path`.
#[pyfunction]
#[pyo3(name = "get_cache_path", signature = (vault_root))]
fn get_cache_path(py: Python<'_>, vault_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    get_cache_path_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn load_cache_inner(vault_root: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::load_cache(vault_root)?;
    Ok(out)
}

/// `load_cache`.
#[pyfunction]
#[pyo3(name = "load_cache", signature = (vault_root))]
fn load_cache(py: Python<'_>, vault_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    load_cache_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn save_cache_inner(
    vault_root: Bound<'_, PyAny>,
    cache: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let cache: serde_json::Value = crate::pyconv::FromPy::from_py(&cache)?;
    let out = port::save_cache(vault_root, cache)?;
    Ok(out)
}

/// `save_cache`.
#[pyfunction]
#[pyo3(name = "save_cache", signature = (vault_root, cache))]
fn save_cache(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    cache: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    save_cache_inner(vault_root, cache)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn sanitize_filename_inner(name: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let name: serde_json::Value = crate::pyconv::FromPy::from_py(&name)?;
    let out = port::sanitize_filename(name)?;
    Ok(out)
}

/// `sanitize_filename`.
#[pyfunction]
#[pyo3(name = "sanitize_filename", signature = (name))]
fn sanitize_filename(py: Python<'_>, name: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    sanitize_filename_inner(name)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn record_cache_entry_inner(
    vault_root: Bound<'_, PyAny>,
    file_path: Bound<'_, PyAny>,
    sha256_hash: String,
    output_md: Bound<'_, PyAny>,
    asset_count: i64,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let output_md: serde_json::Value = crate::pyconv::FromPy::from_py(&output_md)?;
    let out = port::record_cache_entry(vault_root, file_path, sha256_hash, output_md, asset_count)?;
    Ok(out)
}

/// `record_cache_entry`.
#[pyfunction]
#[pyo3(name = "record_cache_entry", signature = (vault_root, file_path, sha256_hash, output_md, asset_count=0))]
fn record_cache_entry(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    file_path: Bound<'_, PyAny>,
    sha256_hash: String,
    output_md: Bound<'_, PyAny>,
    asset_count: i64,
) -> PyResult<Py<PyAny>> {
    record_cache_entry_inner(vault_root, file_path, sha256_hash, output_md, asset_count)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn is_source_cached_inner(
    vault_root: Bound<'_, PyAny>,
    file_path: Bound<'_, PyAny>,
    sha256_hash: String,
    target_md: Bound<'_, PyAny>,
    force: bool,
) -> Result<bool, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let target_md: serde_json::Value = crate::pyconv::FromPy::from_py(&target_md)?;
    let out = port::is_source_cached(vault_root, file_path, sha256_hash, target_md, force)?;
    Ok(out)
}

/// `is_source_cached`.
#[pyfunction]
#[pyo3(name = "is_source_cached", signature = (vault_root, file_path, sha256_hash, target_md, force=false))]
fn is_source_cached(
    vault_root: Bound<'_, PyAny>,
    file_path: Bound<'_, PyAny>,
    sha256_hash: String,
    target_md: Bound<'_, PyAny>,
    force: bool,
) -> PyResult<bool> {
    is_source_cached_inner(vault_root, file_path, sha256_hash, target_md, force).map_err(error)
}

fn extract_pptx_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> Result<serde_json::Value, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_pptx(file_path, vault_root, force)?;
    Ok(out)
}

/// `extract_pptx`.
#[pyfunction]
#[pyo3(name = "extract_pptx", signature = (file_path, vault_root, force=false))]
fn extract_pptx(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> PyResult<Py<PyAny>> {
    extract_pptx_inner(file_path, vault_root, force)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_pdf_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> Result<serde_json::Value, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_pdf(file_path, vault_root, force)?;
    Ok(out)
}

/// `extract_pdf`.
#[pyfunction]
#[pyo3(name = "extract_pdf", signature = (file_path, vault_root, force=false))]
fn extract_pdf(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> PyResult<Py<PyAny>> {
    extract_pdf_inner(file_path, vault_root, force)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_docx_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> Result<serde_json::Value, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_docx(file_path, vault_root, force)?;
    Ok(out)
}

/// `extract_docx`.
#[pyfunction]
#[pyo3(name = "extract_docx", signature = (file_path, vault_root, force=false))]
fn extract_docx(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> PyResult<Py<PyAny>> {
    extract_docx_inner(file_path, vault_root, force)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_xlsx_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<serde_json::Value, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_xlsx(file_path, vault_root, force, max_rows)?;
    Ok(out)
}

/// `extract_xlsx`.
#[pyfunction]
#[pyo3(name = "extract_xlsx", signature = (file_path, vault_root, force=false, max_rows=None))]
fn extract_xlsx(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> PyResult<Py<PyAny>> {
    extract_xlsx_inner(file_path, vault_root, force, max_rows)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_csv_inner(
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<serde_json::Value, String> {
    let file_path: serde_json::Value = crate::pyconv::FromPy::from_py(&file_path)?;
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_csv(file_path, vault_root, force, max_rows)?;
    Ok(out)
}

/// `extract_csv`.
#[pyfunction]
#[pyo3(name = "extract_csv", signature = (file_path, vault_root, force=false, max_rows=None))]
fn extract_csv(
    py: Python<'_>,
    file_path: Bound<'_, PyAny>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> PyResult<Py<PyAny>> {
    extract_csv_inner(file_path, vault_root, force, max_rows)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_html_text_and_title_inner(html_doc: String) -> Result<serde_json::Value, String> {
    let out = port::extract_html_text_and_title(html_doc)?;
    Ok(out)
}

/// `extract_html_text_and_title`.
#[pyfunction]
#[pyo3(name = "extract_html_text_and_title", signature = (html_doc))]
fn extract_html_text_and_title(py: Python<'_>, html_doc: String) -> PyResult<Py<PyAny>> {
    extract_html_text_and_title_inner(html_doc)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_url_inner(
    url: String,
    vault_root: Bound<'_, PyAny>,
    force: bool,
) -> Result<bool, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::extract_url(url, vault_root, force)?;
    Ok(out)
}

/// `extract_url`.
#[pyfunction]
#[pyo3(name = "extract_url", signature = (url, vault_root, force=false))]
fn extract_url(url: String, vault_root: Bound<'_, PyAny>, force: bool) -> PyResult<bool> {
    extract_url_inner(url, vault_root, force).map_err(error)
}

fn scan_raw_directory_inner(
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::scan_raw_directory(vault_root, force, max_rows)?;
    Ok(out)
}

/// `scan_raw_directory`.
#[pyfunction]
#[pyo3(name = "scan_raw_directory", signature = (vault_root, force=false, max_rows=None))]
fn scan_raw_directory(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    force: bool,
    max_rows: Option<i64>,
) -> PyResult<Py<PyAny>> {
    scan_raw_directory_inner(vault_root, force, max_rows)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn rebuild_cache_inner(vault_root: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::rebuild_cache(vault_root)?;
    Ok(out)
}

/// `rebuild_cache`.
#[pyfunction]
#[pyo3(name = "rebuild_cache", signature = (vault_root))]
fn rebuild_cache(py: Python<'_>, vault_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    rebuild_cache_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn process_target_inner(
    target: String,
    vault_root: Option<Bound<'_, PyAny>>,
    force: bool,
    max_rows: Option<i64>,
) -> Result<Vec<serde_json::Value>, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::process_target(target, vault_root, force, max_rows)?;
    Ok(out)
}

/// `process_target`.
#[pyfunction]
#[pyo3(name = "process_target", signature = (target, vault_root=None, force=false, max_rows=None))]
fn process_target(
    py: Python<'_>,
    target: String,
    vault_root: Option<Bound<'_, PyAny>>,
    force: bool,
    max_rows: Option<i64>,
) -> PyResult<Py<PyAny>> {
    process_target_inner(target, vault_root, force, max_rows)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(validate_safe_ooxml_zip, m)?)?;
    m.add_function(wrap_pyfunction!(validate_public_https_url, m)?)?;
    m.add_function(wrap_pyfunction!(compute_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(compute_string_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(find_vault_root, m)?)?;
    m.add_function(wrap_pyfunction!(get_cache_path, m)?)?;
    m.add_function(wrap_pyfunction!(load_cache, m)?)?;
    m.add_function(wrap_pyfunction!(save_cache, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_filename, m)?)?;
    m.add_function(wrap_pyfunction!(record_cache_entry, m)?)?;
    m.add_function(wrap_pyfunction!(is_source_cached, m)?)?;
    m.add_function(wrap_pyfunction!(extract_pptx, m)?)?;
    m.add_function(wrap_pyfunction!(extract_pdf, m)?)?;
    m.add_function(wrap_pyfunction!(extract_docx, m)?)?;
    m.add_function(wrap_pyfunction!(extract_xlsx, m)?)?;
    m.add_function(wrap_pyfunction!(extract_csv, m)?)?;
    m.add_function(wrap_pyfunction!(extract_html_text_and_title, m)?)?;
    m.add_function(wrap_pyfunction!(extract_url, m)?)?;
    m.add_function(wrap_pyfunction!(scan_raw_directory, m)?)?;
    m.add_function(wrap_pyfunction!(rebuild_cache, m)?)?;
    m.add_function(wrap_pyfunction!(process_target, m)?)?;
    Ok(())
}
