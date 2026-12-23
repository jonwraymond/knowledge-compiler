//! Python bindings for `scripts/init_vault.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.
//!
//! `init_vault` is also the canonical port other crates call: `session-sync-rs`
//! depends on this crate with `default-features = false`, which drops the
//! `#[pymodule]` entry point (the `extension` feature) so the two PyO3 crates
//! do not both export `PyInit__native`.

#![allow(clippy::too_many_arguments)]

#[cfg(feature = "extension")]
use pyo3::prelude::*;

pub mod init_templates;
pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

#[cfg(feature = "extension")]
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

#[cfg(feature = "extension")]
fn init_vault_inner(
    target_path: Bound<'_, PyAny>,
    force: bool,
    as_json: bool,
    quiet: bool,
    init_git: bool,
) -> Result<serde_json::Value, String> {
    let target_path: serde_json::Value = crate::pyconv::FromPy::from_py(&target_path)?;
    let out = port::init_vault(target_path, force, as_json, quiet, init_git)?;
    Ok(out)
}

/// `init_vault`.
#[cfg(feature = "extension")]
#[pyfunction]
#[pyo3(name = "init_vault", signature = (target_path, force=false, as_json=false, quiet=false, init_git=false))]
fn init_vault(
    py: Python<'_>,
    target_path: Bound<'_, PyAny>,
    force: bool,
    as_json: bool,
    quiet: bool,
    init_git: bool,
) -> PyResult<Py<PyAny>> {
    init_vault_inner(target_path, force, as_json, quiet, init_git)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
#[cfg(feature = "extension")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(init_vault, m)?)?;
    Ok(())
}
