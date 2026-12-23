//! Python bindings for `scripts/hooks/session_sync.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The hook raises from `subprocess.run` and `os` calls: these classes
        // are part of the source's contract too (added by the port).
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "PermissionError" => e::PyPermissionError::new_err(text),
        "NotADirectoryError" => e::PyNotADirectoryError::new_err(text),
        "IsADirectoryError" => e::PyIsADirectoryError::new_err(text),
        "OSError" => e::PyOSError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn get_default_ce_patterns_path_inner() -> Result<serde_json::Value, String> {
    let out = port::get_default_ce_patterns_path()?;
    Ok(out)
}

/// `get_default_ce_patterns_path`.
#[pyfunction]
#[pyo3(name = "get_default_ce_patterns_path", signature = ())]
fn get_default_ce_patterns_path(py: Python<'_>) -> PyResult<Py<PyAny>> {
    get_default_ce_patterns_path_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn get_default_compiler_repo_path_inner() -> Result<serde_json::Value, String> {
    let out = port::get_default_compiler_repo_path()?;
    Ok(out)
}

/// `get_default_compiler_repo_path`.
#[pyfunction]
#[pyo3(name = "get_default_compiler_repo_path", signature = ())]
fn get_default_compiler_repo_path(py: Python<'_>) -> PyResult<Py<PyAny>> {
    get_default_compiler_repo_path_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn sync_session_start_inner(
    vault_path: Option<Bound<'_, PyAny>>,
    ce_patterns_path: Option<Bound<'_, PyAny>>,
    compiler_repo_path: Option<Bound<'_, PyAny>>,
    debounce_seconds: f64,
    auto_reinstall_plugin: bool,
) -> Result<serde_json::Value, String> {
    let vault_path: Option<serde_json::Value> = match &vault_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let ce_patterns_path: Option<serde_json::Value> = match &ce_patterns_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let compiler_repo_path: Option<serde_json::Value> = match &compiler_repo_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::sync_session_start(
        vault_path,
        ce_patterns_path,
        compiler_repo_path,
        debounce_seconds,
        auto_reinstall_plugin,
    )?;
    Ok(out)
}

/// `sync_session_start`.
#[pyfunction]
#[pyo3(name = "sync_session_start", signature = (vault_path=None, ce_patterns_path=None, compiler_repo_path=None, debounce_seconds=0.0, auto_reinstall_plugin=false))]
fn sync_session_start(
    py: Python<'_>,
    vault_path: Option<Bound<'_, PyAny>>,
    ce_patterns_path: Option<Bound<'_, PyAny>>,
    compiler_repo_path: Option<Bound<'_, PyAny>>,
    debounce_seconds: f64,
    auto_reinstall_plugin: bool,
) -> PyResult<Py<PyAny>> {
    sync_session_start_inner(
        vault_path,
        ce_patterns_path,
        compiler_repo_path,
        debounce_seconds,
        auto_reinstall_plugin,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn format_session_start_output_inner(
    result: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let result: serde_json::Value = crate::pyconv::FromPy::from_py(&result)?;
    let out = port::format_session_start_output(result)?;
    Ok(out)
}

/// `format_session_start_output`.
#[pyfunction]
#[pyo3(name = "format_session_start_output", signature = (result))]
fn format_session_start_output(py: Python<'_>, result: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    format_session_start_output_inner(result)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn check_startup_sync_gate_inner(
    payload: Option<Bound<'_, PyAny>>,
    target_path: Bound<'_, PyAny>,
    session_dedup_seconds: f64,
    preinvocation_cooldown_seconds: Option<f64>,
    stamp_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let payload: Option<serde_json::Value> = match &payload {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let target_path: serde_json::Value = crate::pyconv::FromPy::from_py(&target_path)?;
    let stamp_dir: Option<serde_json::Value> = match &stamp_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::check_startup_sync_gate(
        payload,
        target_path,
        session_dedup_seconds,
        preinvocation_cooldown_seconds,
        stamp_dir,
    )?;
    Ok(out)
}

/// `check_startup_sync_gate`.
#[pyfunction]
#[pyo3(name = "check_startup_sync_gate", signature = (payload, target_path, session_dedup_seconds=5.0, preinvocation_cooldown_seconds=None, stamp_dir=None))]
fn check_startup_sync_gate(
    py: Python<'_>,
    payload: Option<Bound<'_, PyAny>>,
    target_path: Bound<'_, PyAny>,
    session_dedup_seconds: f64,
    preinvocation_cooldown_seconds: Option<f64>,
    stamp_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    check_startup_sync_gate_inner(
        payload,
        target_path,
        session_dedup_seconds,
        preinvocation_cooldown_seconds,
        stamp_dir,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(get_default_ce_patterns_path, m)?)?;
    m.add_function(wrap_pyfunction!(get_default_compiler_repo_path, m)?)?;
    m.add_function(wrap_pyfunction!(sync_session_start, m)?)?;
    m.add_function(wrap_pyfunction!(format_session_start_output, m)?)?;
    m.add_function(wrap_pyfunction!(check_startup_sync_gate, m)?)?;
    Ok(())
}
