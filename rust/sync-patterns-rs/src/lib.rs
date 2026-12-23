//! Python bindings for `scripts/sync_patterns.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

// `SecurityException` is the source's `Exception` subclass raised for every
// share/egress boundary failure. Added by the port after `rust-anything refresh`.
pyo3::create_exception!(
    sync_patterns_rs,
    SecurityException,
    pyo3::exceptions::PyException
);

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
        "FileNotFoundError" => e::PyFileNotFoundError::new_err(text),
        "SecurityException" => SecurityException::new_err(text),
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

fn normalize_shadow_view_inner(text: String) -> Result<String, String> {
    let out = port::normalize_shadow_view(text)?;
    Ok(out)
}

/// `normalize_shadow_view`.
#[pyfunction]
#[pyo3(name = "normalize_shadow_view", signature = (text))]
fn normalize_shadow_view(text: String) -> PyResult<String> {
    normalize_shadow_view_inner(text).map_err(error)
}

fn lookup_sha256_archetype_inner(
    candidate: String,
    sha_map: Option<Bound<'_, PyAny>>,
) -> Result<Option<String>, String> {
    let sha_map: Option<serde_json::Value> = match &sha_map {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::lookup_sha256_archetype(candidate, sha_map)?;
    Ok(out)
}

/// `lookup_sha256_archetype`.
#[pyfunction]
#[pyo3(name = "lookup_sha256_archetype", signature = (candidate, sha_map=None))]
fn lookup_sha256_archetype(
    candidate: String,
    sha_map: Option<Bound<'_, PyAny>>,
) -> PyResult<Option<String>> {
    lookup_sha256_archetype_inner(candidate, sha_map).map_err(error)
}

fn scan_sha256_entities_in_text_inner(
    text: String,
    sha_map: Option<Bound<'_, PyAny>>,
    max_words: i64,
) -> Result<Vec<serde_json::Value>, String> {
    let sha_map: Option<serde_json::Value> = match &sha_map {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::scan_sha256_entities_in_text(text, sha_map, max_words)?;
    Ok(out)
}

/// `scan_sha256_entities_in_text`.
#[pyfunction]
#[pyo3(name = "scan_sha256_entities_in_text", signature = (text, sha_map=None, max_words=6))]
fn scan_sha256_entities_in_text(
    py: Python<'_>,
    text: String,
    sha_map: Option<Bound<'_, PyAny>>,
    max_words: i64,
) -> PyResult<Py<PyAny>> {
    scan_sha256_entities_in_text_inner(text, sha_map, max_words)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn load_custom_denylist_inner(
    vault_root: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::load_custom_denylist(vault_root)?;
    Ok(out)
}

/// `load_custom_denylist`.
#[pyfunction]
#[pyo3(name = "load_custom_denylist", signature = (vault_root=None))]
fn load_custom_denylist(
    py: Python<'_>,
    vault_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    load_custom_denylist_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn find_vault_root_inner(
    start_path: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let start_path: Option<serde_json::Value> = match &start_path {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::find_vault_root(start_path)?;
    Ok(out)
}

/// `find_vault_root`.
#[pyfunction]
#[pyo3(name = "find_vault_root", signature = (start_path=None))]
fn find_vault_root(py: Python<'_>, start_path: Option<Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
    find_vault_root_inner(start_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn build_entity_archetype_map_inner(
    vault_root: Option<Bound<'_, PyAny>>,
    custom_anonymizations: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let custom_anonymizations: Option<serde_json::Value> = match &custom_anonymizations {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::build_entity_archetype_map(vault_root, custom_anonymizations)?;
    Ok(out)
}

/// `build_entity_archetype_map`.
#[pyfunction]
#[pyo3(name = "build_entity_archetype_map", signature = (vault_root=None, custom_anonymizations=None))]
fn build_entity_archetype_map(
    py: Python<'_>,
    vault_root: Option<Bound<'_, PyAny>>,
    custom_anonymizations: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    build_entity_archetype_map_inner(vault_root, custom_anonymizations)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn discover_customer_entities_inner(
    vault_root: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::discover_customer_entities(vault_root)?;
    Ok(out)
}

/// `discover_customer_entities`.
#[pyfunction]
#[pyo3(name = "discover_customer_entities", signature = (vault_root))]
fn discover_customer_entities(py: Python<'_>, vault_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    discover_customer_entities_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn is_path_blocked_inner(rel_path: String) -> Result<serde_json::Value, String> {
    let out = port::is_path_blocked(rel_path)?;
    Ok(out)
}

/// `is_path_blocked`.
#[pyfunction]
#[pyo3(name = "is_path_blocked", signature = (rel_path))]
fn is_path_blocked(py: Python<'_>, rel_path: String) -> PyResult<Py<PyAny>> {
    is_path_blocked_inner(rel_path)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn check_content_security_inner(content: String) -> Result<Vec<String>, String> {
    let out = port::check_content_security(content)?;
    Ok(out)
}

/// `check_content_security`.
#[pyfunction]
#[pyo3(name = "check_content_security", signature = (content))]
fn check_content_security(content: String) -> PyResult<Vec<String>> {
    check_content_security_inner(content).map_err(error)
}

fn is_private_frontmatter_item_block_inner(
    item_lines: Vec<String>,
    archetypes: Bound<'_, PyAny>,
    lower_archetypes: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> Result<bool, String> {
    let archetypes: serde_json::Value = crate::pyconv::FromPy::from_py(&archetypes)?;
    let lower_archetypes: serde_json::Value = crate::pyconv::FromPy::from_py(&lower_archetypes)?;
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let valid_targets: Option<serde_json::Value> = match &valid_targets {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::is_private_frontmatter_item_block(
        item_lines,
        archetypes,
        lower_archetypes,
        vault_root,
        valid_targets,
    )?;
    Ok(out)
}

/// `is_private_frontmatter_item_block`.
#[pyfunction]
#[pyo3(name = "is_private_frontmatter_item_block", signature = (item_lines, *, archetypes, lower_archetypes, vault_root=None, valid_targets=None))]
fn is_private_frontmatter_item_block(
    item_lines: Vec<String>,
    archetypes: Bound<'_, PyAny>,
    lower_archetypes: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    valid_targets: Option<Bound<'_, PyAny>>,
) -> PyResult<bool> {
    is_private_frontmatter_item_block_inner(
        item_lines,
        archetypes,
        lower_archetypes,
        vault_root,
        valid_targets,
    )
    .map_err(error)
}

fn sanitize_markdown_inner(
    content: String,
    vault_root: Option<Bound<'_, PyAny>>,
    custom_anonymizations: Option<Bound<'_, PyAny>>,
    valid_shared_targets: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let custom_anonymizations: Option<serde_json::Value> = match &custom_anonymizations {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let valid_shared_targets: Option<serde_json::Value> = match &valid_shared_targets {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::sanitize_markdown(
        content,
        vault_root,
        custom_anonymizations,
        valid_shared_targets,
    )?;
    Ok(out)
}

/// `sanitize_markdown`.
#[pyfunction]
#[pyo3(name = "sanitize_markdown", signature = (content, vault_root=None, custom_anonymizations=None, valid_shared_targets=None))]
fn sanitize_markdown(
    py: Python<'_>,
    content: String,
    vault_root: Option<Bound<'_, PyAny>>,
    custom_anonymizations: Option<Bound<'_, PyAny>>,
    valid_shared_targets: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    sanitize_markdown_inner(
        content,
        vault_root,
        custom_anonymizations,
        valid_shared_targets,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn audit_vault_inner(vault_root: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let vault_root: serde_json::Value = crate::pyconv::FromPy::from_py(&vault_root)?;
    let out = port::audit_vault(vault_root)?;
    Ok(out)
}

/// `audit_vault`.
#[pyfunction]
#[pyo3(name = "audit_vault", signature = (vault_root))]
fn audit_vault(py: Python<'_>, vault_root: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    audit_vault_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn collect_egress_customer_names_inner(
    vault_root: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::collect_egress_customer_names(vault_root)?;
    Ok(out)
}

/// `collect_egress_customer_names`.
#[pyfunction]
#[pyo3(name = "collect_egress_customer_names", signature = (vault_root=None))]
fn collect_egress_customer_names(
    py: Python<'_>,
    vault_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    collect_egress_customer_names_inner(vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn verify_pattern_egress_security_inner(
    content: String,
    vault_root: Option<Bound<'_, PyAny>>,
    rel_path: String,
) -> Result<Vec<String>, String> {
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::verify_pattern_egress_security(content, vault_root, rel_path)?;
    Ok(out)
}

/// `verify_pattern_egress_security`.
#[pyfunction]
#[pyo3(name = "verify_pattern_egress_security", signature = (content, vault_root=None, rel_path=String::from("")))]
fn verify_pattern_egress_security(
    content: String,
    vault_root: Option<Bound<'_, PyAny>>,
    rel_path: String,
) -> PyResult<Vec<String>> {
    verify_pattern_egress_security_inner(content, vault_root, rel_path).map_err(error)
}

fn share_pattern_inner(
    pattern_file: Bound<'_, PyAny>,
    target_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let pattern_file: serde_json::Value = crate::pyconv::FromPy::from_py(&pattern_file)?;
    let target_repo_path: serde_json::Value = crate::pyconv::FromPy::from_py(&target_repo_path)?;
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::share_pattern(pattern_file, target_repo_path, vault_root, dry_run)?;
    Ok(out)
}

/// `share_pattern`.
#[pyfunction]
#[pyo3(name = "share_pattern", signature = (pattern_file, target_repo_path, vault_root=None, dry_run=false))]
fn share_pattern(
    py: Python<'_>,
    pattern_file: Bound<'_, PyAny>,
    target_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    dry_run: bool,
) -> PyResult<Py<PyAny>> {
    share_pattern_inner(pattern_file, target_repo_path, vault_root, dry_run)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn open_pattern_pr_inner(
    pattern_file: Bound<'_, PyAny>,
    target_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    branch_name: Option<String>,
    base_branch: String,
    pr_title: Option<String>,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let pattern_file: serde_json::Value = crate::pyconv::FromPy::from_py(&pattern_file)?;
    let target_repo_path: serde_json::Value = crate::pyconv::FromPy::from_py(&target_repo_path)?;
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::open_pattern_pr(
        pattern_file,
        target_repo_path,
        vault_root,
        branch_name,
        base_branch,
        pr_title,
        dry_run,
    )?;
    Ok(out)
}

/// `open_pattern_pr`.
#[pyfunction]
#[pyo3(name = "open_pattern_pr", signature = (pattern_file, target_repo_path, vault_root=None, branch_name=None, base_branch=String::from("main"), pr_title=None, dry_run=false))]
fn open_pattern_pr(
    py: Python<'_>,
    pattern_file: Bound<'_, PyAny>,
    target_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    branch_name: Option<String>,
    base_branch: String,
    pr_title: Option<String>,
    dry_run: bool,
) -> PyResult<Py<PyAny>> {
    open_pattern_pr_inner(
        pattern_file,
        target_repo_path,
        vault_root,
        branch_name,
        base_branch,
        pr_title,
        dry_run,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn resolve_patterns_repo_dir_inner(
    explicit_dir: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
) -> Result<Option<serde_json::Value>, String> {
    let explicit_dir: Option<serde_json::Value> = match &explicit_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::resolve_patterns_repo_dir(explicit_dir, vault_root)?;
    Ok(out)
}

/// `resolve_patterns_repo_dir`.
#[pyfunction]
#[pyo3(name = "resolve_patterns_repo_dir", signature = (explicit_dir=None, vault_root=None))]
fn resolve_patterns_repo_dir(
    py: Python<'_>,
    explicit_dir: Option<Bound<'_, PyAny>>,
    vault_root: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    resolve_patterns_repo_dir_inner(explicit_dir, vault_root)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn default_patterns_clone_target_inner(
    explicit_dir: Option<Bound<'_, PyAny>>,
) -> Result<serde_json::Value, String> {
    let explicit_dir: Option<serde_json::Value> = match &explicit_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::default_patterns_clone_target(explicit_dir)?;
    Ok(out)
}

/// `default_patterns_clone_target`.
#[pyfunction]
#[pyo3(name = "default_patterns_clone_target", signature = (explicit_dir=None))]
fn default_patterns_clone_target(
    py: Python<'_>,
    explicit_dir: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    default_patterns_clone_target_inner(explicit_dir)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn ensure_patterns_repo_inner(
    repo_dir: Option<Bound<'_, PyAny>>,
    repo_url: Option<String>,
    vault_root: Option<Bound<'_, PyAny>>,
    auto_clone: bool,
    pull_latest: bool,
    dry_run: bool,
    timeout_sec: i64,
) -> Result<serde_json::Value, String> {
    let repo_dir: Option<serde_json::Value> = match &repo_dir {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::ensure_patterns_repo(
        repo_dir,
        repo_url,
        vault_root,
        auto_clone,
        pull_latest,
        dry_run,
        timeout_sec,
    )?;
    Ok(out)
}

/// `ensure_patterns_repo`.
#[pyfunction]
#[pyo3(name = "ensure_patterns_repo", signature = (repo_dir=None, repo_url=None, vault_root=None, auto_clone=true, pull_latest=true, dry_run=false, timeout_sec=30))]
fn ensure_patterns_repo(
    py: Python<'_>,
    repo_dir: Option<Bound<'_, PyAny>>,
    repo_url: Option<String>,
    vault_root: Option<Bound<'_, PyAny>>,
    auto_clone: bool,
    pull_latest: bool,
    dry_run: bool,
    timeout_sec: i64,
) -> PyResult<Py<PyAny>> {
    ensure_patterns_repo_inner(
        repo_dir,
        repo_url,
        vault_root,
        auto_clone,
        pull_latest,
        dry_run,
        timeout_sec,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn pull_patterns_inner(
    source_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    dry_run: bool,
    overwrite: bool,
) -> Result<serde_json::Value, String> {
    let source_repo_path: serde_json::Value = crate::pyconv::FromPy::from_py(&source_repo_path)?;
    let vault_root: Option<serde_json::Value> = match &vault_root {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::pull_patterns(source_repo_path, vault_root, dry_run, overwrite)?;
    Ok(out)
}

/// `pull_patterns`.
#[pyfunction]
#[pyo3(name = "pull_patterns", signature = (source_repo_path, vault_root=None, dry_run=false, overwrite=false))]
fn pull_patterns(
    py: Python<'_>,
    source_repo_path: Bound<'_, PyAny>,
    vault_root: Option<Bound<'_, PyAny>>,
    dry_run: bool,
    overwrite: bool,
) -> PyResult<Py<PyAny>> {
    pull_patterns_inner(source_repo_path, vault_root, dry_run, overwrite)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn update_target_index_inner(
    repo_root: Bound<'_, PyAny>,
    rel_path: String,
    title: String,
) -> Result<serde_json::Value, String> {
    let repo_root: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_root)?;
    let out = port::update_target_index(repo_root, rel_path, title)?;
    Ok(out)
}

/// `update_target_index`.
#[pyfunction]
#[pyo3(name = "update_target_index", signature = (repo_root, rel_path, title))]
fn update_target_index(
    py: Python<'_>,
    repo_root: Bound<'_, PyAny>,
    rel_path: String,
    title: String,
) -> PyResult<Py<PyAny>> {
    update_target_index_inner(repo_root, rel_path, title)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn append_target_log_inner(
    repo_root: Bound<'_, PyAny>,
    title: String,
    source: String,
) -> Result<serde_json::Value, String> {
    let repo_root: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_root)?;
    let out = port::append_target_log(repo_root, title, source)?;
    Ok(out)
}

/// `append_target_log`.
#[pyfunction]
#[pyo3(name = "append_target_log", signature = (repo_root, title, source))]
fn append_target_log(
    py: Python<'_>,
    repo_root: Bound<'_, PyAny>,
    title: String,
    source: String,
) -> PyResult<Py<PyAny>> {
    append_target_log_inner(repo_root, title, source)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn append_pull_log_inner(
    repo_root: Bound<'_, PyAny>,
    pulled_files: Vec<String>,
) -> Result<serde_json::Value, String> {
    let repo_root: serde_json::Value = crate::pyconv::FromPy::from_py(&repo_root)?;
    let out = port::append_pull_log(repo_root, pulled_files)?;
    Ok(out)
}

/// `append_pull_log`.
#[pyfunction]
#[pyo3(name = "append_pull_log", signature = (repo_root, pulled_files))]
fn append_pull_log(
    py: Python<'_>,
    repo_root: Bound<'_, PyAny>,
    pulled_files: Vec<String>,
) -> PyResult<Py<PyAny>> {
    append_pull_log_inner(repo_root, pulled_files)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn init_patterns_repo_inner(
    target_dir: Bound<'_, PyAny>,
    init_git: bool,
) -> Result<serde_json::Value, String> {
    let target_dir: serde_json::Value = crate::pyconv::FromPy::from_py(&target_dir)?;
    let out = port::init_patterns_repo(target_dir, init_git)?;
    Ok(out)
}

/// `init_patterns_repo`.
#[pyfunction]
#[pyo3(name = "init_patterns_repo", signature = (target_dir, init_git=true))]
fn init_patterns_repo(
    py: Python<'_>,
    target_dir: Bound<'_, PyAny>,
    init_git: bool,
) -> PyResult<Py<PyAny>> {
    init_patterns_repo_inner(target_dir, init_git)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

#[pymodule]
#[pyo3(name = "_native")]
#[cfg(feature = "extension")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(get_plugin_data_dir, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_shadow_view, m)?)?;
    m.add_function(wrap_pyfunction!(lookup_sha256_archetype, m)?)?;
    m.add_function(wrap_pyfunction!(scan_sha256_entities_in_text, m)?)?;
    m.add_function(wrap_pyfunction!(load_custom_denylist, m)?)?;
    m.add_function(wrap_pyfunction!(find_vault_root, m)?)?;
    m.add_function(wrap_pyfunction!(build_entity_archetype_map, m)?)?;
    m.add_function(wrap_pyfunction!(discover_customer_entities, m)?)?;
    m.add_function(wrap_pyfunction!(is_path_blocked, m)?)?;
    m.add_function(wrap_pyfunction!(check_content_security, m)?)?;
    m.add_function(wrap_pyfunction!(is_private_frontmatter_item_block, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(audit_vault, m)?)?;
    m.add_function(wrap_pyfunction!(collect_egress_customer_names, m)?)?;
    m.add_function(wrap_pyfunction!(verify_pattern_egress_security, m)?)?;
    m.add_function(wrap_pyfunction!(share_pattern, m)?)?;
    m.add_function(wrap_pyfunction!(open_pattern_pr, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_patterns_repo_dir, m)?)?;
    m.add_function(wrap_pyfunction!(default_patterns_clone_target, m)?)?;
    m.add_function(wrap_pyfunction!(ensure_patterns_repo, m)?)?;
    m.add_function(wrap_pyfunction!(pull_patterns, m)?)?;
    m.add_function(wrap_pyfunction!(update_target_index, m)?)?;
    m.add_function(wrap_pyfunction!(append_target_log, m)?)?;
    m.add_function(wrap_pyfunction!(append_pull_log, m)?)?;
    m.add_function(wrap_pyfunction!(init_patterns_repo, m)?)?;
    m.add("SecurityException", m.py().get_type::<SecurityException>())?;
    Ok(())
}
