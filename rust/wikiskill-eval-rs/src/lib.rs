//! Python bindings for `scripts/wikiskill_eval.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // Added by the port after `rust-anything refresh`: the source raises
        // FileNotFoundError for missing/symlinked inputs.
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn detect_isolation_violations_inner(skill_text: String) -> Result<Vec<String>, String> {
    let out = port::detect_isolation_violations(skill_text)?;
    Ok(out)
}

/// `detect_isolation_violations`.
#[pyfunction]
#[pyo3(name = "detect_isolation_violations", signature = (skill_text))]
fn detect_isolation_violations(skill_text: String) -> PyResult<Vec<String>> {
    detect_isolation_violations_inner(skill_text).map_err(error)
}

fn evaluate_skill_update_inner(
    baseline_skill: Bound<'_, PyAny>,
    candidate_skill: Bound<'_, PyAny>,
    eval_suite_path: Bound<'_, PyAny>,
    max_bytes: i64,
    vault_path: Option<Bound<'_, PyAny>>,
    apply_impact: bool,
) -> Result<serde_json::Value, String> {
    let baseline_skill: serde_json::Value = crate::pyconv::FromPy::from_py(&baseline_skill)?;
    let candidate_skill: serde_json::Value = crate::pyconv::FromPy::from_py(&candidate_skill)?;
    let eval_suite_path: serde_json::Value = crate::pyconv::FromPy::from_py(&eval_suite_path)?;
    let vault_path: Option<serde_json::Value> = match &vault_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::evaluate_skill_update(
        baseline_skill,
        candidate_skill,
        eval_suite_path,
        max_bytes,
        vault_path,
        apply_impact,
    )?;
    Ok(out)
}

/// `evaluate_skill_update`.
#[pyfunction]
#[pyo3(name = "evaluate_skill_update", signature = (baseline_skill, candidate_skill, eval_suite_path, *, max_bytes=32768, vault_path=None, apply_impact=false))]
fn evaluate_skill_update(
    py: Python<'_>,
    baseline_skill: Bound<'_, PyAny>,
    candidate_skill: Bound<'_, PyAny>,
    eval_suite_path: Bound<'_, PyAny>,
    max_bytes: i64,
    vault_path: Option<Bound<'_, PyAny>>,
    apply_impact: bool,
) -> PyResult<Py<PyAny>> {
    evaluate_skill_update_inner(
        baseline_skill,
        candidate_skill,
        eval_suite_path,
        max_bytes,
        vault_path,
        apply_impact,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(detect_isolation_violations, m)?)?;
    m.add_function(wrap_pyfunction!(evaluate_skill_update, m)?)?;
    Ok(())
}
