//! The Rust port of `scripts/vault_graph.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

mod fsops;
mod graphbuild;
mod graphmath;
mod markdown;
mod origin;
mod pyjson;
mod pypath;
mod pytext;

/// Port of `discover_remote_tier_nodes` (`scripts/vault_graph.py:82`).
pub fn discover_remote_tier_nodes() -> Result<Vec<serde_json::Value>, String> {
    graphmath::discover_remote_tier_nodes()
}

/// Port of `infer_epistemic_edge_type` (`scripts/vault_graph.py:209`).
///
/// `explicit_type` defaults to `None` in the source.
pub fn infer_epistemic_edge_type(
    context_line: String,
    explicit_type: Option<String>,
) -> Result<String, String> {
    graphmath::infer_epistemic_edge_type(context_line, explicit_type)
}

/// Port of `classify_note` (`scripts/vault_graph.py:419`).
pub fn classify_note(rel_path: String, fm: Option<serde_json::Value>) -> Result<String, String> {
    graphmath::classify_note(rel_path, fm)
}

/// Port of `extract_clean_body_and_excerpt` (`scripts/vault_graph.py:446`).
///
/// `max_body_chars` defaults to `18000` in the source.
pub fn extract_clean_body_and_excerpt(
    content: String,
    max_body_chars: i64,
) -> Result<serde_json::Value, String> {
    let (clipped_body, excerpt) =
        markdown::extract_clean_body_and_excerpt(&content, max_body_chars);
    Ok(serde_json::json!({"$tuple": [clipped_body, excerpt]}))
}

/// Port of `compute_pagerank` (`scripts/vault_graph.py:467`).
///
/// `damping` defaults to `0.85` in the source.
///
/// `iterations` defaults to `24` in the source.
pub fn compute_pagerank(
    node_ids: Vec<String>,
    edges: Vec<serde_json::Value>,
    damping: f64,
    iterations: i64,
) -> Result<serde_json::Value, String> {
    graphmath::compute_pagerank(node_ids, edges, damping, iterations)
}

/// Port of `deterministic_initial_coords` (`scripts/vault_graph.py:503`).
pub fn deterministic_initial_coords(
    rel_path: String,
    group: String,
    index: i64,
    total: i64,
) -> Result<serde_json::Value, String> {
    graphmath::deterministic_initial_coords(rel_path, group, index, total)
}

/// Port of `resolve_sample_vault_root` (`scripts/vault_graph.py:689`).
pub fn resolve_sample_vault_root() -> Result<Option<serde_json::Value>, String> {
    fsops::resolve_sample_vault_root()
}

/// Port of `resolve_sample_vault_bundle` (`scripts/vault_graph.py:703`).
pub fn resolve_sample_vault_bundle() -> Result<Option<serde_json::Value>, String> {
    fsops::resolve_sample_vault_bundle()
}

/// Port of `render_graph_html` (`scripts/vault_graph.py:8198`).
///
/// `sidecar_mode` defaults to `False` in the source.
///
/// `csp_nonce` defaults to `None` in the source.
pub fn render_graph_html(
    graph_data: serde_json::Value,
    sidecar_mode: bool,
    csp_nonce: Option<String>,
) -> Result<String, String> {
    Ok(pyjson::render_graph_html(
        &graph_data,
        sidecar_mode,
        csp_nonce.as_deref(),
    ))
}

/// Port of `resolve_default_export_html_path` (`scripts/vault_graph.py:8210`).
///
/// `filename` defaults to `"Obsidian_Vault_WebGL_Graph.html"` in the source.
pub fn resolve_default_export_html_path(filename: String) -> Result<serde_json::Value, String> {
    fsops::resolve_default_export_html_path(filename)
}

/// Port of `validate_export_output_path` (`scripts/vault_graph.py:8261`).
pub fn validate_export_output_path(
    vault_root: serde_json::Value,
    output_path: serde_json::Value,
) -> Result<serde_json::Value, String> {
    fsops::validate_export_output_path(vault_root, output_path)
}

/// Port of `resolve_allowed_origin` (`scripts/vault_graph.py:8379`).
///
/// `allowed_port` defaults to `None` in the source.
///
/// `allow_any_local_port` defaults to `False` in the source.
pub fn resolve_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<Option<String>, String> {
    origin::resolve_allowed_origin(origin, allowed_port, allow_any_local_port)
}

/// Port of `is_allowed_origin` (`scripts/vault_graph.py:8424`).
///
/// `allowed_port` defaults to `None` in the source.
///
/// `allow_any_local_port` defaults to `False` in the source.
pub fn is_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<bool, String> {
    origin::is_allowed_origin(origin, allowed_port, allow_any_local_port)
}

/// Port of `is_valid_conversation_id` (`scripts/vault_graph.py:8445`).
pub fn is_valid_conversation_id(conv_id: Option<String>) -> Result<bool, String> {
    origin::is_valid_conversation_id(conv_id)
}

/// Port of `redact_token_in_log` (`scripts/vault_graph.py:8452`).
pub fn redact_token_in_log(text: String) -> Result<String, String> {
    origin::redact_token_in_log(text)
}

/// Port of `is_valid_host_header` (`scripts/vault_graph.py:8457`).
///
/// `allowed_port` defaults to `None` in the source.
pub fn is_valid_host_header(
    host_header: Option<String>,
    allowed_port: Option<i64>,
) -> Result<bool, String> {
    origin::is_valid_host_header(host_header, allowed_port)
}

/// Port of `get_or_create_owner_token` (`scripts/vault_graph.py:8499`).
///
/// `port` defaults to `None` in the source.
pub fn get_or_create_owner_token(port: Option<i64>) -> Result<String, String> {
    fsops::get_or_create_owner_token(port)
}

/// Port of `build_vault_graph` (`scripts/vault_graph.py:872`).
///
/// `include_remote_tier`, `has_sample_vault` and `is_sample_mode` default to
/// `False` in the source; the `**_extra_kwargs` escape hatch is only used by
/// the cache layer and is not part of the exported contract.
pub fn build_vault_graph(
    vault_root: serde_json::Value,
    ce_patterns_root: Option<serde_json::Value>,
    include_remote_tier: bool,
    has_sample_vault: bool,
    is_sample_mode: bool,
) -> Result<serde_json::Value, String> {
    graphbuild::build_vault_graph(
        vault_root,
        ce_patterns_root,
        include_remote_tier,
        has_sample_vault,
        is_sample_mode,
    )
}

/// Port of `export_graph_html` (`scripts/vault_graph.py:8298`).
///
/// `output_path` and `sidecar_mode` default to `None` and `False` in the source.
pub fn export_graph_html(
    vault_root: serde_json::Value,
    output_path: Option<serde_json::Value>,
    sidecar_mode: bool,
) -> Result<serde_json::Value, String> {
    graphbuild::export_graph_html(vault_root, output_path, sidecar_mode)
}

/// `vault_lint.find_vault_root`: walks up from `start` to a directory holding
/// `GEMINI.md` or `wiki/`. Exposed for the CLI/sidecar glue.
pub fn find_vault_root(start: &std::path::Path) -> std::path::PathBuf {
    fsops::find_vault_root(start)
}

/// `Path.exists()` for glue that resolves the default vault.
pub fn path_exists(path: &std::path::Path) -> bool {
    pypath::exists(path)
}

/// `Path(raw).expanduser()` for glue that resolves the default vault.
pub fn expanduser(raw: &str) -> std::path::PathBuf {
    pypath::py_expanduser(std::path::Path::new(raw))
}

/// `PurePosixPath(path)` string normalization for glue that materializes CLI paths.
pub fn pure_path_string(path: &str) -> String {
    pypath::pure_path_string(path)
}

/// `json.dumps(value, ensure_ascii=False)` with CPython's layout.
pub fn json_dumps(value: &serde_json::Value) -> String {
    let mut out = String::new();
    pyjson::py_json_dumps(value, &mut out);
    out
}

/// `_serialize_graph_html_payload` for the server's lazy Markdown payload.
pub fn serialize_graph_html_payload(graph_data: &serde_json::Value) -> String {
    pyjson::serialize_graph_html_payload(graph_data)
}

/// `_render_graph_html_from_payload` for the server's cached payload path.
pub fn render_graph_html_from_payload(
    payload_json: &str,
    sidecar_mode: bool,
    csp_nonce: Option<&str>,
) -> String {
    pyjson::render_graph_html_from_payload(payload_json, sidecar_mode, csp_nonce)
}

/// `SCRIPT_DIR.parent` (the repository root the module resolves at import).
pub fn script_dir_parent() -> std::path::PathBuf {
    fsops::script_dir_parent()
}

/// `secrets.token_urlsafe(nbytes)` for CSP nonces and sidecar UI tokens.
pub fn token_urlsafe(nbytes: usize) -> Result<String, String> {
    fsops::token_urlsafe(nbytes)
}
