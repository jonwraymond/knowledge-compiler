//! Python bindings for `scripts/vault_hooks.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The hooks manager raises from `Path.read_text`, `rename` and the
        // symlink guards: these OS classes are part of its contract too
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

fn resolve_plugin_dir_inner(
    plugin_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let plugin_dir: Option<serde_json::Value> = match &plugin_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::resolve_plugin_dir(plugin_dir)?;
    Ok(out)
}

/// `resolve_plugin_dir`.
#[pyfunction]
#[pyo3(name = "resolve_plugin_dir", signature = (plugin_dir=None))]
fn resolve_plugin_dir(py: Python<'_>, plugin_dir: Option<Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
    resolve_plugin_dir_inner(plugin_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_user_config_dir_inner(
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let config_dir: Option<serde_json::Value> = match &config_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let home_dir: Option<serde_json::Value> = match &home_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::resolve_user_config_dir(config_dir, home_dir)?;
    Ok(out)
}

/// `resolve_user_config_dir`.
#[pyfunction]
#[pyo3(name = "resolve_user_config_dir", signature = (config_dir=None, home_dir=None))]
fn resolve_user_config_dir(
    py: Python<'_>,
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    resolve_user_config_dir_inner(config_dir, home_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn get_hooks_status_inner(
    plugin_dir: Option<Bound<'_, PyAny>>,
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    vault_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let plugin_dir: Option<serde_json::Value> = match &plugin_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let config_dir: Option<serde_json::Value> = match &config_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let home_dir: Option<serde_json::Value> = match &home_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_dir: Option<serde_json::Value> = match &vault_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::get_hooks_status(plugin_dir, config_dir, home_dir, vault_dir)?;
    Ok(out)
}

/// `get_hooks_status`.
#[pyfunction]
#[pyo3(name = "get_hooks_status", signature = (*, plugin_dir=None, config_dir=None, home_dir=None, vault_dir=None))]
fn get_hooks_status(
    py: Python<'_>,
    plugin_dir: Option<Bound<'_, PyAny>>,
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    vault_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    get_hooks_status_inner(plugin_dir, config_dir, home_dir, vault_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn set_hooks_state_inner(
    action: String,
    hooks_group: String,
    scope: String,
    plugin_dir: Option<Bound<'_, PyAny>>,
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    vault_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let plugin_dir: Option<serde_json::Value> = match &plugin_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let config_dir: Option<serde_json::Value> = match &config_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let home_dir: Option<serde_json::Value> = match &home_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_dir: Option<serde_json::Value> = match &vault_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::set_hooks_state(
        action,
        hooks_group,
        scope,
        plugin_dir,
        config_dir,
        home_dir,
        vault_dir,
    )?;
    Ok(out)
}

/// `set_hooks_state`.
#[pyfunction]
#[pyo3(name = "set_hooks_state", signature = (action, *, hooks_group=String::from("all"), scope=String::from("auto"), plugin_dir=None, config_dir=None, home_dir=None, vault_dir=None))]
fn set_hooks_state(
    py: Python<'_>,
    action: String,
    hooks_group: String,
    scope: String,
    plugin_dir: Option<Bound<'_, PyAny>>,
    config_dir: Option<Bound<'_, PyAny>>,
    home_dir: Option<Bound<'_, PyAny>>,
    vault_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    set_hooks_state_inner(
        action,
        hooks_group,
        scope,
        plugin_dir,
        config_dir,
        home_dir,
        vault_dir,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(resolve_plugin_dir, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_user_config_dir, m)?)?;
    m.add_function(wrap_pyfunction!(get_hooks_status, m)?)?;
    m.add_function(wrap_pyfunction!(set_hooks_state, m)?)?;
    Ok(())
}
