//! Python bindings for `scripts/install_plugin.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The installer raises from `Path.read_text`, `copy2`, `mkdir` and
        // the symlink guards: these OS classes are part of its contract too
        // (added by the port after `rust-anything refresh`).
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "FileExistsError" => e::PyFileExistsError::new_err(text),
        "PermissionError" => e::PyPermissionError::new_err(text),
        "NotADirectoryError" => e::PyNotADirectoryError::new_err(text),
        "IsADirectoryError" => e::PyIsADirectoryError::new_err(text),
        "OSError" => e::PyOSError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn detect_installed_harnesses_inner(
    home_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let home_dir: Option<serde_json::Value> = match &home_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::detect_installed_harnesses(home_dir)?;
    Ok(out)
}

/// `detect_installed_harnesses`.
#[pyfunction]
#[pyo3(name = "detect_installed_harnesses", signature = (home_dir=None))]
fn detect_installed_harnesses(
    py: Python<'_>,
    home_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    detect_installed_harnesses_inner(home_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn install_global_plugin_inner(
    repo_root: Option<Bound<'_, PyAny>>,
    target_plugin_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    preserve_existing_hooks: bool,
    enable_hooks: Option<Bound<'_, PyAny>>,
    disable_hooks: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let repo_root: Option<serde_json::Value> = match &repo_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let target_plugin_dir: Option<serde_json::Value> = match &target_plugin_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let home_dir: Option<serde_json::Value> = match &home_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let enable_hooks: Option<serde_json::Value> = match &enable_hooks {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let disable_hooks: Option<serde_json::Value> = match &disable_hooks {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::install_global_plugin(
        repo_root,
        target_plugin_dir,
        home_dir,
        preserve_existing_hooks,
        enable_hooks,
        disable_hooks,
    )?;
    Ok(out)
}

/// `install_global_plugin`.
#[pyfunction]
#[pyo3(name = "install_global_plugin", signature = (repo_root=None, target_plugin_dir=None, home_dir=None, preserve_existing_hooks=true, enable_hooks=None, disable_hooks=None))]
fn install_global_plugin(
    py: Python<'_>,
    repo_root: Option<Bound<'_, PyAny>>,
    target_plugin_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    preserve_existing_hooks: bool,
    enable_hooks: Option<Bound<'_, PyAny>>,
    disable_hooks: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    install_global_plugin_inner(
        repo_root,
        target_plugin_dir,
        home_dir,
        preserve_existing_hooks,
        enable_hooks,
        disable_hooks,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn sync_repo_marketplace_bundle_inner(
    repo_root: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let repo_root: Option<serde_json::Value> = match &repo_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::sync_repo_marketplace_bundle(repo_root)?;
    Ok(out)
}

/// `sync_repo_marketplace_bundle`.
#[pyfunction]
#[pyo3(name = "sync_repo_marketplace_bundle", signature = (repo_root=None))]
fn sync_repo_marketplace_bundle(
    py: Python<'_>,
    repo_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    sync_repo_marketplace_bundle_inner(repo_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(detect_installed_harnesses, m)?)?;
    m.add_function(wrap_pyfunction!(install_global_plugin, m)?)?;
    m.add_function(wrap_pyfunction!(sync_repo_marketplace_bundle, m)?)?;
    Ok(())
}
