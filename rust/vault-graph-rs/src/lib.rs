//! Python bindings for `scripts/vault_graph.py`: generated from the signatures in `port.rs` by rust-anything.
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

fn discover_remote_tier_nodes_inner() -> Result<Vec<serde_json::Value>, String> {
    let out = port::discover_remote_tier_nodes()?;
    Ok(out)
}

/// `discover_remote_tier_nodes`.
#[pyfunction]
#[pyo3(name = "discover_remote_tier_nodes", signature = ())]
fn discover_remote_tier_nodes(py: Python<'_>) -> PyResult<Py<PyAny>> {
    discover_remote_tier_nodes_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn infer_epistemic_edge_type_inner(
    context_line: String,
    explicit_type: Option<String>,
) -> Result<String, String> {
    let out = port::infer_epistemic_edge_type(context_line, explicit_type)?;
    Ok(out)
}

/// `infer_epistemic_edge_type`.
#[pyfunction]
#[pyo3(name = "infer_epistemic_edge_type", signature = (context_line, explicit_type=None))]
fn infer_epistemic_edge_type(
    context_line: String,
    explicit_type: Option<String>,
) -> PyResult<String> {
    infer_epistemic_edge_type_inner(context_line, explicit_type).map_err(error)
}

fn classify_note_inner(rel_path: String, fm: Option<Bound<'_, PyAny>>) -> Result<String, String> {
    let fm: Option<serde_json::Value> = match &fm {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::classify_note(rel_path, fm)?;
    Ok(out)
}

/// `classify_note`.
#[pyfunction]
#[pyo3(name = "classify_note", signature = (rel_path, fm))]
fn classify_note(rel_path: String, fm: Option<Bound<'_, PyAny>>) -> PyResult<String> {
    classify_note_inner(rel_path, fm).map_err(error)
}

fn extract_clean_body_and_excerpt_inner(
    content: String,
    max_body_chars: i64,
) -> Result<serde_json::Value, String> {
    let out = port::extract_clean_body_and_excerpt(content, max_body_chars)?;
    Ok(out)
}

/// `extract_clean_body_and_excerpt`.
#[pyfunction]
#[pyo3(name = "extract_clean_body_and_excerpt", signature = (content, max_body_chars=18000))]
fn extract_clean_body_and_excerpt(
    py: Python<'_>,
    content: String,
    max_body_chars: i64,
) -> PyResult<Py<PyAny>> {
    extract_clean_body_and_excerpt_inner(content, max_body_chars)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn compute_pagerank_inner(
    node_ids: Vec<String>,
    edges: Bound<'_, PyAny>,
    damping: f64,
    iterations: i64,
) -> Result<serde_json::Value, String> {
    let edges: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&edges)?;
    let out = port::compute_pagerank(node_ids, edges, damping, iterations)?;
    Ok(out)
}

/// `compute_pagerank`.
#[pyfunction]
#[pyo3(name = "compute_pagerank", signature = (node_ids, edges, damping=0.85, iterations=24))]
fn compute_pagerank(
    py: Python<'_>,
    node_ids: Vec<String>,
    edges: Bound<'_, PyAny>,
    damping: f64,
    iterations: i64,
) -> PyResult<Py<PyAny>> {
    compute_pagerank_inner(node_ids, edges, damping, iterations)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn deterministic_initial_coords_inner(
    rel_path: String,
    group: String,
    index: i64,
    total: i64,
) -> Result<serde_json::Value, String> {
    let out = port::deterministic_initial_coords(rel_path, group, index, total)?;
    Ok(out)
}

/// `deterministic_initial_coords`.
#[pyfunction]
#[pyo3(name = "deterministic_initial_coords", signature = (rel_path, group, index, total))]
fn deterministic_initial_coords(
    py: Python<'_>,
    rel_path: String,
    group: String,
    index: i64,
    total: i64,
) -> PyResult<Py<PyAny>> {
    deterministic_initial_coords_inner(rel_path, group, index, total)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_sample_vault_root_inner() -> Result<Option<serde_json::Value>, String> {
    let out = port::resolve_sample_vault_root()?;
    Ok(out)
}

/// `resolve_sample_vault_root`.
#[pyfunction]
#[pyo3(name = "resolve_sample_vault_root", signature = ())]
fn resolve_sample_vault_root(py: Python<'_>) -> PyResult<Py<PyAny>> {
    resolve_sample_vault_root_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_sample_vault_bundle_inner() -> Result<Option<serde_json::Value>, String> {
    let out = port::resolve_sample_vault_bundle()?;
    Ok(out)
}

/// `resolve_sample_vault_bundle`.
#[pyfunction]
#[pyo3(name = "resolve_sample_vault_bundle", signature = ())]
fn resolve_sample_vault_bundle(py: Python<'_>) -> PyResult<Py<PyAny>> {
    resolve_sample_vault_bundle_inner()
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn render_graph_html_inner(
    graph_data: Bound<'_, PyAny>,
    sidecar_mode: bool,
    csp_nonce: Option<String>,
) -> Result<String, String> {
    let graph_data: serde_json::Value = crate::pyconv::FromPy::from_py(&graph_data)?;
    let out = port::render_graph_html(graph_data, sidecar_mode, csp_nonce)?;
    Ok(out)
}

/// `render_graph_html`.
#[pyfunction]
#[pyo3(name = "render_graph_html", signature = (graph_data, sidecar_mode=false, csp_nonce=None))]
fn render_graph_html(
    graph_data: Bound<'_, PyAny>,
    sidecar_mode: bool,
    csp_nonce: Option<String>,
) -> PyResult<String> {
    render_graph_html_inner(graph_data, sidecar_mode, csp_nonce).map_err(error)
}

fn resolve_default_export_html_path_inner(filename: String) -> Result<serde_json::Value, String> {
    let out = port::resolve_default_export_html_path(filename)?;
    Ok(out)
}

/// `resolve_default_export_html_path`.
#[pyfunction]
#[pyo3(name = "resolve_default_export_html_path", signature = (filename=String::from("Obsidian_Vault_WebGL_Graph.html")))]
fn resolve_default_export_html_path(py: Python<'_>, filename: String) -> PyResult<Py<PyAny>> {
    resolve_default_export_html_path_inner(filename)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn validate_export_output_path_inner(
    vault_root: Bound<'_, PyAny>,
    output_path: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let output_path: serde_json::Value = crate::pyconv::FromPy::from_py(&output_path)?;
    let out = port::validate_export_output_path(vault_root, output_path)?;
    Ok(out)
}

/// `validate_export_output_path`.
#[pyfunction]
#[pyo3(name = "validate_export_output_path", signature = (vault_root, output_path))]
fn validate_export_output_path(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    output_path: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    validate_export_output_path_inner(vault_root, output_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_allowed_origin_inner(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<Option<String>, String> {
    let out = port::resolve_allowed_origin(origin, allowed_port, allow_any_local_port)?;
    Ok(out)
}

/// `resolve_allowed_origin`.
#[pyfunction]
#[pyo3(name = "resolve_allowed_origin", signature = (origin, allowed_port=None, *, allow_any_local_port=false))]
fn resolve_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> PyResult<Option<String>> {
    resolve_allowed_origin_inner(origin, allowed_port, allow_any_local_port).map_err(error)
}

fn is_allowed_origin_inner(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<bool, String> {
    let out = port::is_allowed_origin(origin, allowed_port, allow_any_local_port)?;
    Ok(out)
}

/// `is_allowed_origin`.
#[pyfunction]
#[pyo3(name = "is_allowed_origin", signature = (origin, allowed_port=None, *, allow_any_local_port=false))]
fn is_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> PyResult<bool> {
    is_allowed_origin_inner(origin, allowed_port, allow_any_local_port).map_err(error)
}

fn is_valid_conversation_id_inner(conv_id: Option<String>) -> Result<bool, String> {
    let out = port::is_valid_conversation_id(conv_id)?;
    Ok(out)
}

/// `is_valid_conversation_id`.
#[pyfunction]
#[pyo3(name = "is_valid_conversation_id", signature = (conv_id))]
fn is_valid_conversation_id(conv_id: Option<String>) -> PyResult<bool> {
    is_valid_conversation_id_inner(conv_id).map_err(error)
}

fn redact_token_in_log_inner(text: String) -> Result<String, String> {
    let out = port::redact_token_in_log(text)?;
    Ok(out)
}

/// `redact_token_in_log`.
#[pyfunction]
#[pyo3(name = "redact_token_in_log", signature = (text))]
fn redact_token_in_log(text: String) -> PyResult<String> {
    redact_token_in_log_inner(text).map_err(error)
}

fn is_valid_host_header_inner(
    host_header: Option<String>,
    allowed_port: Option<i64>,
) -> Result<bool, String> {
    let out = port::is_valid_host_header(host_header, allowed_port)?;
    Ok(out)
}

/// `is_valid_host_header`.
#[pyfunction]
#[pyo3(name = "is_valid_host_header", signature = (host_header, allowed_port=None))]
fn is_valid_host_header(host_header: Option<String>, allowed_port: Option<i64>) -> PyResult<bool> {
    is_valid_host_header_inner(host_header, allowed_port).map_err(error)
}

fn get_or_create_owner_token_inner(port: Option<i64>) -> Result<String, String> {
    let out = port::get_or_create_owner_token(port)?;
    Ok(out)
}

/// `get_or_create_owner_token`.
#[pyfunction]
#[pyo3(name = "get_or_create_owner_token", signature = (port=None))]
fn get_or_create_owner_token(port: Option<i64>) -> PyResult<String> {
    get_or_create_owner_token_inner(port).map_err(error)
}

fn build_vault_graph_inner(
    vault_root: Bound<'_, PyAny>,
    ce_patterns_root: Option<Bound<'_, PyAny>>,
    include_remote_tier: bool,
    has_sample_vault: bool,
    is_sample_mode: bool,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let ce_patterns_root: Option<serde_json::Value> = match &ce_patterns_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::build_vault_graph(
        vault_root,
        ce_patterns_root,
        include_remote_tier,
        has_sample_vault,
        is_sample_mode,
    )?;
    Ok(out)
}

/// `build_vault_graph`.
#[pyfunction]
#[pyo3(name = "build_vault_graph", signature = (vault_root, ce_patterns_root=None, *, include_remote_tier=false, has_sample_vault=false, is_sample_mode=false))]
fn build_vault_graph(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    ce_patterns_root: Option<Bound<'_, PyAny>>,
    include_remote_tier: bool,
    has_sample_vault: bool,
    is_sample_mode: bool,
) -> PyResult<Py<PyAny>> {
    build_vault_graph_inner(
        vault_root,
        ce_patterns_root,
        include_remote_tier,
        has_sample_vault,
        is_sample_mode,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn export_graph_html_inner(
    vault_root: Bound<'_, PyAny>,
    output_path: Option<Bound<'_, PyAny>>,
    sidecar_mode: bool,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let output_path: Option<serde_json::Value> = match &output_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::export_graph_html(vault_root, output_path, sidecar_mode)?;
    Ok(out)
}

/// `export_graph_html`.
#[pyfunction]
#[pyo3(name = "export_graph_html", signature = (vault_root, output_path=None, sidecar_mode=false))]
fn export_graph_html(
    py: Python<'_>,
    vault_root: Bound<'_, PyAny>,
    output_path: Option<Bound<'_, PyAny>>,
    sidecar_mode: bool,
) -> PyResult<Py<PyAny>> {
    export_graph_html_inner(vault_root, output_path, sidecar_mode)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
#[cfg(feature = "extension")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(discover_remote_tier_nodes, m)?)?;
    m.add_function(wrap_pyfunction!(infer_epistemic_edge_type, m)?)?;
    m.add_function(wrap_pyfunction!(classify_note, m)?)?;
    m.add_function(wrap_pyfunction!(extract_clean_body_and_excerpt, m)?)?;
    m.add_function(wrap_pyfunction!(compute_pagerank, m)?)?;
    m.add_function(wrap_pyfunction!(deterministic_initial_coords, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_sample_vault_root, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_sample_vault_bundle, m)?)?;
    m.add_function(wrap_pyfunction!(render_graph_html, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_default_export_html_path, m)?)?;
    m.add_function(wrap_pyfunction!(validate_export_output_path, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_allowed_origin, m)?)?;
    m.add_function(wrap_pyfunction!(is_allowed_origin, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_conversation_id, m)?)?;
    m.add_function(wrap_pyfunction!(redact_token_in_log, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_host_header, m)?)?;
    m.add_function(wrap_pyfunction!(get_or_create_owner_token, m)?)?;
    m.add_function(wrap_pyfunction!(build_vault_graph, m)?)?;
    m.add_function(wrap_pyfunction!(export_graph_html, m)?)?;
    Ok(())
}
