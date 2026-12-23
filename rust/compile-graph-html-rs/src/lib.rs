//! Python bindings for `scripts/compile_graph_html.py`: generated from the signatures in `port.rs` by rust-anything.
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

fn compile_and_verify_inner(
    vault_path: Bound<'_, PyAny>,
    output_html: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let vault_path: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_path)?;
    let output_html: Option<serde_json::Value> = match &output_html {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::compile_and_verify(vault_path, output_html)?;
    Ok(out)
}

/// `compile_and_verify`.
#[pyfunction]
#[pyo3(name = "compile_and_verify", signature = (vault_path, output_html=None))]
fn compile_and_verify(
    py: Python<'_>,
    vault_path: Bound<'_, PyAny>,
    output_html: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    compile_and_verify_inner(vault_path, output_html)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(compile_and_verify, m)?)?;
    Ok(())
}
