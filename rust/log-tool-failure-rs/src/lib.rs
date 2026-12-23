//! Python bindings for `scripts/hooks/log_tool_failure.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[cfg(feature = "extension")]
mod bindings {
    use super::*;
    use pyo3::prelude::*;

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

    fn detect_harness_inner(payload: Option<Bound<'_, PyAny>>) -> Result<String, String> {
        let payload: Option<serde_json::Value> = match &payload {
            None => None,
            Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
        };
        let out = port::detect_harness(payload)?;
        Ok(out)
    }

    /// `detect_harness`.
    #[pyfunction]
    #[pyo3(name = "detect_harness", signature = (payload=None))]
    fn detect_harness(payload: Option<Bound<'_, PyAny>>) -> PyResult<String> {
        detect_harness_inner(payload).map_err(error)
    }

    fn get_plugin_data_dir_inner() -> Result<serde_json::Value, String> {
        let out = port::get_plugin_data_dir()?;
        Ok(out)
    }

    /// `get_plugin_data_dir`.
    #[pyfunction]
    #[pyo3(name = "get_plugin_data_dir", signature = ())]
    fn get_plugin_data_dir(py: Python<'_>) -> PyResult<Py<PyAny>> {
        get_plugin_data_dir_inner()
            .map_err(error)
            .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
    }

    fn resolve_default_trace_file_inner(
        cwd: Option<Bound<'_, PyAny>>,
    ) -> Result<serde_json::Value, String> {
        let cwd: Option<serde_json::Value> = match &cwd {
            None => None,
            Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
        };
        let out = port::resolve_default_trace_file(cwd)?;
        Ok(out)
    }

    /// `resolve_default_trace_file`.
    #[pyfunction]
    #[pyo3(name = "resolve_default_trace_file", signature = (cwd=None))]
    fn resolve_default_trace_file(
        py: Python<'_>,
        cwd: Option<Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        resolve_default_trace_file_inner(cwd)
            .map_err(error)
            .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
    }

    fn redact_secrets_inner(text: String) -> Result<String, String> {
        let out = port::redact_secrets(text)?;
        Ok(out)
    }

    /// `redact_secrets`.
    #[pyfunction]
    #[pyo3(name = "redact_secrets", signature = (text))]
    fn redact_secrets(text: String) -> PyResult<String> {
        redact_secrets_inner(text).map_err(error)
    }

    fn process_hook_inner(
        input_data: Bound<'_, PyAny>,
        output_file: Bound<'_, PyAny>,
    ) -> Result<(), String> {
        let input_data: serde_json::Value = crate::pyconv::FromPy::from_py(&input_data)?;
        let output_file: serde_json::Value = crate::pyconv::FromPy::from_py(&output_file)?;
        port::process_hook(input_data, output_file)?;
        Ok(())
    }

    /// `process_hook`.
    #[pyfunction]
    #[pyo3(name = "process_hook", signature = (input_data, output_file))]
    fn process_hook(input_data: Bound<'_, PyAny>, output_file: Bound<'_, PyAny>) -> PyResult<()> {
        process_hook_inner(input_data, output_file).map_err(error)
    }

    #[pymodule]
    #[pyo3(name = "_native")]
    fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_function(wrap_pyfunction!(detect_harness, m)?)?;
        m.add_function(wrap_pyfunction!(get_plugin_data_dir, m)?)?;
        m.add_function(wrap_pyfunction!(resolve_default_trace_file, m)?)?;
        m.add_function(wrap_pyfunction!(redact_secrets, m)?)?;
        m.add_function(wrap_pyfunction!(process_hook, m)?)?;
        Ok(())
    }
}
