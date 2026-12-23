//! Python bindings for `scripts/hooks/auto_sync_vault.py`: generated from the signatures in `port.rs` by rust-anything.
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
        // The vault sync raises from `subprocess.run` and `os` calls: these
        // classes are part of the source's contract too (added by the port).
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "PermissionError" => e::PyPermissionError::new_err(text),
        "NotADirectoryError" => e::PyNotADirectoryError::new_err(text),
        "IsADirectoryError" => e::PyIsADirectoryError::new_err(text),
        "TimeoutExpired" => Python::attach(|py| {
            // `subprocess.TimeoutExpired` is not a builtin PyO3 exception;
            // build `TimeoutExpired(cmd, timeout)` from the port's report.
            let built = (|| -> PyResult<Bound<'_, PyAny>> {
                let (args_json, timeout_text) = text.split_once('\u{1f}').unwrap_or(("", "0"));
                let list: Vec<String> = serde_json::from_str(args_json).unwrap_or_default();
                let cmd = pyo3::types::PyList::new(py, list)?;
                let timeout_value: i64 = timeout_text.parse().unwrap_or(0);
                let cls = py.import("subprocess")?.getattr("TimeoutExpired")?;
                cls.call1((cmd, timeout_value))
            })();
            match built {
                Ok(inst) => PyErr::from_value(inst),
                Err(_) => e::PyValueError::new_err(format!("TimeoutExpired: {text}")),
            }
        }),
        "OSError" => e::PyOSError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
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

fn get_default_vault_path_inner() -> Result<serde_json::Value, String> {
    let out = port::get_default_vault_path()?;
    Ok(out)
}

/// `get_default_vault_path`.
#[pyfunction]
#[pyo3(name = "get_default_vault_path", signature = ())]
fn get_default_vault_path(py: Python<'_>) -> PyResult<Py<PyAny>> {
    get_default_vault_path_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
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

fn find_lint_script_inner() -> Result<Option<serde_json::Value>, String> {
    let out = port::find_lint_script()?;
    Ok(out)
}

/// `find_lint_script`.
#[pyfunction]
#[pyo3(name = "find_lint_script", signature = ())]
fn find_lint_script(py: Python<'_>) -> PyResult<Py<PyAny>> {
    find_lint_script_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn run_cmd_inner(
    args: Vec<String>,
    cwd: Bound<'_, PyAny>,
    timeout: i64,
    extra_env: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let cwd: serde_json::Value = crate::pyconv::FromPy::from_py(&cwd)?;
    let extra_env: Option<serde_json::Value> = match &extra_env {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::run_cmd(args, cwd, timeout, extra_env)?;
    Ok(out)
}

/// `run_cmd`.
#[pyfunction]
#[pyo3(name = "run_cmd", signature = (args, cwd, timeout=15, extra_env=None))]
fn run_cmd(
    py: Python<'_>,
    args: Vec<String>,
    cwd: Bound<'_, PyAny>,
    timeout: i64,
    extra_env: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    run_cmd_inner(args, cwd, timeout, extra_env)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn has_origin_remote_inner(repo_dir: Bound<'_, PyAny>) -> Result<bool, String> {
    let repo_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_dir)?;
    let out = port::has_origin_remote(repo_dir)?;
    Ok(out)
}

/// `has_origin_remote`.
#[pyfunction]
#[pyo3(name = "has_origin_remote", signature = (repo_dir))]
fn has_origin_remote(repo_dir: Bound<'_, PyAny>) -> PyResult<bool> {
    has_origin_remote_inner(repo_dir).map_err(error)
}

fn get_active_branch_inner(repo_dir: Bound<'_, PyAny>) -> Result<String, String> {
    let repo_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_dir)?;
    let out = port::get_active_branch(repo_dir)?;
    Ok(out)
}

/// `get_active_branch`.
#[pyfunction]
#[pyo3(name = "get_active_branch", signature = (repo_dir))]
fn get_active_branch(repo_dir: Bound<'_, PyAny>) -> PyResult<String> {
    get_active_branch_inner(repo_dir).map_err(error)
}

fn is_rebase_in_progress_inner(repo_dir: Bound<'_, PyAny>) -> Result<bool, String> {
    let repo_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_dir)?;
    let out = port::is_rebase_in_progress(repo_dir)?;
    Ok(out)
}

/// `is_rebase_in_progress`.
#[pyfunction]
#[pyo3(name = "is_rebase_in_progress", signature = (repo_dir))]
fn is_rebase_in_progress(repo_dir: Bound<'_, PyAny>) -> PyResult<bool> {
    is_rebase_in_progress_inner(repo_dir).map_err(error)
}

fn has_in_progress_git_operation_inner(
    repo_dir: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let repo_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_dir)?;
    let out = port::has_in_progress_git_operation(repo_dir)?;
    Ok(out)
}

/// `has_in_progress_git_operation`.
#[pyfunction]
#[pyo3(name = "has_in_progress_git_operation", signature = (repo_dir))]
fn has_in_progress_git_operation(repo_dir: Bound<'_, PyAny>) -> PyResult<Option<String>> {
    has_in_progress_git_operation_inner(repo_dir).map_err(error)
}

fn merge_log_markdown_inner(remote_text: String, local_text: String) -> Result<String, String> {
    let out = port::merge_log_markdown(remote_text, local_text)?;
    Ok(out)
}

/// `merge_log_markdown`.
#[pyfunction]
#[pyo3(name = "merge_log_markdown", signature = (remote_text, local_text))]
fn merge_log_markdown(remote_text: String, local_text: String) -> PyResult<String> {
    merge_log_markdown_inner(remote_text, local_text).map_err(error)
}

fn merge_index_markdown_inner(remote_text: String, local_text: String) -> Result<String, String> {
    let out = port::merge_index_markdown(remote_text, local_text)?;
    Ok(out)
}

/// `merge_index_markdown`.
#[pyfunction]
#[pyo3(name = "merge_index_markdown", signature = (remote_text, local_text))]
fn merge_index_markdown(remote_text: String, local_text: String) -> PyResult<String> {
    merge_index_markdown_inner(remote_text, local_text).map_err(error)
}

fn merge_living_note_three_way_inner(
    base_text: String,
    remote_text: String,
    local_text: String,
    repo_dir: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let repo_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_dir)?;
    let out = port::merge_living_note_three_way(base_text, remote_text, local_text, repo_dir)?;
    Ok(out)
}

/// `merge_living_note_three_way`.
#[pyfunction]
#[pyo3(name = "merge_living_note_three_way", signature = (base_text, remote_text, local_text, repo_dir))]
fn merge_living_note_three_way(
    base_text: String,
    remote_text: String,
    local_text: String,
    repo_dir: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    merge_living_note_three_way_inner(base_text, remote_text, local_text, repo_dir).map_err(error)
}

fn resolve_unmerged_index_files_inner(
    vault_path: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_path: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_path)?;
    let out = port::resolve_unmerged_index_files(vault_path)?;
    Ok(out)
}

/// `resolve_unmerged_index_files`.
#[pyfunction]
#[pyo3(name = "resolve_unmerged_index_files", signature = (vault_path))]
fn resolve_unmerged_index_files(
    py: Python<'_>,
    vault_path: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    resolve_unmerged_index_files_inner(vault_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn rebase_onto_origin_inner(
    vault_path: Bound<'_, PyAny>,
    branch: String,
) -> Result<serde_json::Value, String> {
    let vault_path: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_path)?;
    let out = port::rebase_onto_origin(vault_path, branch)?;
    Ok(out)
}

/// `rebase_onto_origin`.
#[pyfunction]
#[pyo3(name = "rebase_onto_origin", signature = (vault_path, branch=String::from("main")))]
fn rebase_onto_origin(
    py: Python<'_>,
    vault_path: Bound<'_, PyAny>,
    branch: String,
) -> PyResult<Py<PyAny>> {
    rebase_onto_origin_inner(vault_path, branch)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn sync_vault_inner(
    vault_path: Bound<'_, PyAny>,
    conversation_id: String,
    harness: String,
    debounce_seconds: f64,
) -> Result<serde_json::Value, String> {
    let vault_path: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_path)?;
    let out = port::sync_vault(vault_path, conversation_id, harness, debounce_seconds)?;
    Ok(out)
}

/// `sync_vault`.
#[pyfunction]
#[pyo3(name = "sync_vault", signature = (vault_path, conversation_id=String::from(""), harness=String::from("Antigravity"), debounce_seconds=0.0))]
fn sync_vault(
    py: Python<'_>,
    vault_path: Bound<'_, PyAny>,
    conversation_id: String,
    harness: String,
    debounce_seconds: f64,
) -> PyResult<Py<PyAny>> {
    sync_vault_inner(vault_path, conversation_id, harness, debounce_seconds)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(get_plugin_data_dir, m)?)?;
    m.add_function(wrap_pyfunction!(get_default_vault_path, m)?)?;
    m.add_function(wrap_pyfunction!(detect_harness, m)?)?;
    m.add_function(wrap_pyfunction!(find_lint_script, m)?)?;
    m.add_function(wrap_pyfunction!(run_cmd, m)?)?;
    m.add_function(wrap_pyfunction!(has_origin_remote, m)?)?;
    m.add_function(wrap_pyfunction!(get_active_branch, m)?)?;
    m.add_function(wrap_pyfunction!(is_rebase_in_progress, m)?)?;
    m.add_function(wrap_pyfunction!(has_in_progress_git_operation, m)?)?;
    m.add_function(wrap_pyfunction!(merge_log_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(merge_index_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(merge_living_note_three_way, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_unmerged_index_files, m)?)?;
    m.add_function(wrap_pyfunction!(rebase_onto_origin, m)?)?;
    m.add_function(wrap_pyfunction!(sync_vault, m)?)?;
    Ok(())
}
