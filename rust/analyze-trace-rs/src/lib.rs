//! Python bindings for `skills/wikiskill/scripts/analyze_trace.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The analyzer exits with `sys.exit(1)` and raises from `open`/`os`:
        // these classes are part of the source's contract too (added by the port).
        "SystemExit" => match text.parse::<i64>() {
            Ok(code) => e::PySystemExit::new_err(code),
            Err(_) => e::PySystemExit::new_err(text.to_string()),
        },
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "FileExistsError" => e::PyFileExistsError::new_err(text),
        "PermissionError" => e::PyPermissionError::new_err(text),
        "NotADirectoryError" => e::PyNotADirectoryError::new_err(text),
        "IsADirectoryError" => e::PyIsADirectoryError::new_err(text),
        "OSError" => e::PyOSError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn analyze_transcript_inner(
    transcript_path: Option<Bound<'_, PyAny>>,
    error_log_path: Option<Bound<'_, PyAny>>,
    propose: bool,
    proposal_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let transcript_path: Option<serde_json::Value> = match &transcript_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let error_log_path: Option<serde_json::Value> = match &error_log_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let proposal_dir: Option<serde_json::Value> = match &proposal_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::analyze_transcript(transcript_path, error_log_path, propose, proposal_dir)?;
    Ok(out)
}

/// `analyze_transcript`.
#[pyfunction]
#[pyo3(name = "analyze_transcript", signature = (transcript_path=None, error_log_path=None, *, propose=false, proposal_dir=None))]
fn analyze_transcript(
    py: Python<'_>,
    transcript_path: Option<Bound<'_, PyAny>>,
    error_log_path: Option<Bound<'_, PyAny>>,
    propose: bool,
    proposal_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    analyze_transcript_inner(transcript_path, error_log_path, propose, proposal_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(analyze_transcript, m)?)?;
    Ok(())
}
