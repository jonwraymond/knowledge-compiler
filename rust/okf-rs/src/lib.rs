//! Python bindings for `scripts/okf.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

// The source raises `OKFParseError` (a `ValueError` subclass) for every YAML
// contract failure. Added by the port after `rust-anything refresh`.
pyo3::create_exception!(okf_rs, OKFParseError, pyo3::exceptions::PyValueError);

fn arg_value(obj: &Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let py = obj.py();
    if let Ok(dt_type) = py.import("datetime").and_then(|m| m.getattr("datetime"))
        && obj.is_instance(&dt_type).unwrap_or(false)
    {
        let iso = obj
            .call_method0("isoformat")
            .and_then(|v| v.extract::<String>())
            .map_err(|e| e.to_string())?;
        return Ok(serde_json::json!({"$py_datetime": iso}));
    }
    if let Ok(date_type) = py.import("datetime").and_then(|m| m.getattr("date"))
        && obj.is_instance(&date_type).unwrap_or(false)
    {
        let iso = obj
            .call_method0("isoformat")
            .and_then(|v| v.extract::<String>())
            .map_err(|e| e.to_string())?;
        return Ok(serde_json::json!({"$py_date": iso}));
    }
    crate::pyconv::FromPy::from_py(obj)
}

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
        "OKFParseError" => OKFParseError::new_err(text),
        _ => e::PyValueError::new_err(message),
    }
}

fn split_frontmatter_inner(content: String) -> Result<serde_json::Value, String> {
    let out = port::split_frontmatter(content)?;
    Ok(out)
}

/// `split_frontmatter`.
#[pyfunction]
#[pyo3(name = "split_frontmatter", signature = (content))]
fn split_frontmatter(py: Python<'_>, content: String) -> PyResult<Py<PyAny>> {
    split_frontmatter_inner(content)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn parse_frontmatter_inner(
    yaml_text: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<serde_json::Value, String> {
    let out = port::parse_frontmatter(yaml_text, strict, use_pyyaml)?;
    Ok(out)
}

/// `parse_frontmatter`.
#[pyfunction]
#[pyo3(name = "parse_frontmatter", signature = (yaml_text, *, strict=true, use_pyyaml=true))]
fn parse_frontmatter(
    py: Python<'_>,
    yaml_text: String,
    strict: bool,
    use_pyyaml: bool,
) -> PyResult<Py<PyAny>> {
    parse_frontmatter_inner(yaml_text, strict, use_pyyaml)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn parse_okf_document_inner(
    content: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<serde_json::Value, String> {
    let out = port::parse_okf_document(content, strict, use_pyyaml)?;
    Ok(out)
}

/// `parse_okf_document`.
#[pyfunction]
#[pyo3(name = "parse_okf_document", signature = (content, *, strict=false, use_pyyaml=true))]
fn parse_okf_document(
    py: Python<'_>,
    content: String,
    strict: bool,
    use_pyyaml: bool,
) -> PyResult<Py<PyAny>> {
    parse_okf_document_inner(content, strict, use_pyyaml)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn extract_string_list_inner(
    fm_text: String,
    key: String,
    use_pyyaml: bool,
) -> Result<Vec<String>, String> {
    let out = port::extract_string_list(fm_text, key, use_pyyaml)?;
    Ok(out)
}

/// `extract_string_list`.
#[pyfunction]
#[pyo3(name = "extract_string_list", signature = (fm_text, key, *, use_pyyaml=true))]
fn extract_string_list(fm_text: String, key: String, use_pyyaml: bool) -> PyResult<Vec<String>> {
    extract_string_list_inner(fm_text, key, use_pyyaml).map_err(error)
}

fn is_valid_actor_inner(val: Bound<'_, PyAny>) -> Result<bool, String> {
    let val: serde_json::Value = crate::pyconv::FromPy::from_py(&val)?;
    let out = port::is_valid_actor(val)?;
    Ok(out)
}

/// `is_valid_actor`.
#[pyfunction]
#[pyo3(name = "is_valid_actor", signature = (val))]
fn is_valid_actor(val: Bound<'_, PyAny>) -> PyResult<bool> {
    is_valid_actor_inner(val).map_err(error)
}

fn normalize_verified_list_inner(
    verified_val: Bound<'_, PyAny>,
) -> Result<Vec<serde_json::Value>, String> {
    let verified_val: serde_json::Value = crate::pyconv::FromPy::from_py(&verified_val)?;
    let out = port::normalize_verified_list(verified_val)?;
    Ok(out)
}

/// `normalize_verified_list`.
#[pyfunction]
#[pyo3(name = "normalize_verified_list", signature = (verified_val))]
fn normalize_verified_list(py: Python<'_>, verified_val: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    normalize_verified_list_inner(verified_val)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn has_stale_verifications_inner(frontmatter: Bound<'_, PyAny>) -> Result<bool, String> {
    let frontmatter: serde_json::Value = crate::pyconv::FromPy::from_py(&frontmatter)?;
    let out = port::has_stale_verifications(frontmatter)?;
    Ok(out)
}

/// `has_stale_verifications`.
#[pyfunction]
#[pyo3(name = "has_stale_verifications", signature = (frontmatter))]
fn has_stale_verifications(frontmatter: Bound<'_, PyAny>) -> PyResult<bool> {
    has_stale_verifications_inner(frontmatter).map_err(error)
}

fn derive_trust_tier_inner(frontmatter: Bound<'_, PyAny>) -> Result<String, String> {
    let frontmatter: serde_json::Value = crate::pyconv::FromPy::from_py(&frontmatter)?;
    let out = port::derive_trust_tier(frontmatter)?;
    Ok(out)
}

/// `derive_trust_tier`.
#[pyfunction]
#[pyo3(name = "derive_trust_tier", signature = (frontmatter))]
fn derive_trust_tier(frontmatter: Bound<'_, PyAny>) -> PyResult<String> {
    derive_trust_tier_inner(frontmatter).map_err(error)
}

fn parse_iso_datetime_inner(
    val: Bound<'_, PyAny>,
    require_offset: bool,
) -> Result<Option<serde_json::Value>, String> {
    let val: serde_json::Value = arg_value(&val)?;
    let out = port::parse_iso_datetime(val, require_offset)?;
    Ok(out)
}

/// `parse_iso_datetime`.
#[pyfunction]
#[pyo3(name = "parse_iso_datetime", signature = (val, *, require_offset=false))]
fn parse_iso_datetime(
    py: Python<'_>,
    val: Bound<'_, PyAny>,
    require_offset: bool,
) -> PyResult<Py<PyAny>> {
    match parse_iso_datetime_inner(val, require_offset) {
        Ok(Some(v)) => {
            if let Some(iso) = v.get("$datetime").and_then(serde_json::Value::as_str) {
                let dt = py
                    .import("datetime")?
                    .getattr("datetime")?
                    .call_method1("fromisoformat", (iso.to_string(),))?;
                return Ok(dt.unbind());
            }
            crate::pyconv::ToPy::to_py(&v, py)
        }
        Ok(None) => Ok(py.None()),
        Err(e) => Err(error(e)),
    }
}

fn is_stale_inner(
    frontmatter: Bound<'_, PyAny>,
    now: Option<Bound<'_, PyAny>>,
) -> Result<bool, String> {
    let frontmatter: serde_json::Value = arg_value(&frontmatter)?;
    let now: Option<serde_json::Value> = match &now {
        None => None,
        Some(v) => Some(arg_value(v)?),
    };
    let out = port::is_stale(frontmatter, now)?;
    Ok(out)
}

/// `is_stale`.
#[pyfunction]
#[pyo3(name = "is_stale", signature = (frontmatter, now=None))]
fn is_stale(frontmatter: Bound<'_, PyAny>, now: Option<Bound<'_, PyAny>>) -> PyResult<bool> {
    is_stale_inner(frontmatter, now).map_err(error)
}

fn is_current_status_inner(frontmatter: Bound<'_, PyAny>) -> Result<bool, String> {
    let frontmatter: serde_json::Value = crate::pyconv::FromPy::from_py(&frontmatter)?;
    let out = port::is_current_status(frontmatter)?;
    Ok(out)
}

/// `is_current_status`.
#[pyfunction]
#[pyo3(name = "is_current_status", signature = (frontmatter))]
fn is_current_status(frontmatter: Bound<'_, PyAny>) -> PyResult<bool> {
    is_current_status_inner(frontmatter).map_err(error)
}

fn resolve_okf_path_inner(
    bundle_root: Bound<'_, PyAny>,
    source_file: Bound<'_, PyAny>,
    target: String,
    field: bool,
    okf_version: Option<String>,
) -> Result<serde_json::Value, String> {
    let bundle_root: serde_json::Value = arg_value(&bundle_root)?;
    let source_file: serde_json::Value = arg_value(&source_file)?;
    let out = port::resolve_okf_path(bundle_root, source_file, target, field, okf_version)?;
    Ok(out)
}

/// `resolve_okf_path`.
#[pyfunction]
#[pyo3(name = "resolve_okf_path", signature = (bundle_root, source_file, target, *, field=true, okf_version=None))]
fn resolve_okf_path(
    py: Python<'_>,
    bundle_root: Bound<'_, PyAny>,
    source_file: Bound<'_, PyAny>,
    target: String,
    field: bool,
    okf_version: Option<String>,
) -> PyResult<Py<PyAny>> {
    resolve_okf_path_inner(bundle_root, source_file, target, field, okf_version)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn canonical_content_hash_inner(content: String, use_pyyaml: bool) -> Result<String, String> {
    let out = port::canonical_content_hash(content, use_pyyaml)?;
    Ok(out)
}

/// `canonical_content_hash`.
#[pyfunction]
#[pyo3(name = "canonical_content_hash", signature = (content, *, use_pyyaml=true))]
fn canonical_content_hash(content: String, use_pyyaml: bool) -> PyResult<String> {
    canonical_content_hash_inner(content, use_pyyaml).map_err(error)
}

fn validate_okf_concept_inner(
    content: String,
    is_reserved: bool,
    now: Option<Bound<'_, PyAny>>,
    use_pyyaml: bool,
    bundle_root: Option<Bound<'_, PyAny>>,
    file_path: Option<Bound<'_, PyAny>>,
    okf_version: Option<String>,
) -> Result<serde_json::Value, String> {
    let now: Option<serde_json::Value> = match &now {
        None => None,
        Some(v) => Some(arg_value(v)?),
    };
    let bundle_root: Option<serde_json::Value> = match &bundle_root {
        None => None,
        Some(v) => Some(arg_value(v)?),
    };
    let file_path: Option<serde_json::Value> = match &file_path {
        None => None,
        Some(v) => Some(arg_value(v)?),
    };
    let out = port::validate_okf_concept(
        content,
        is_reserved,
        now,
        use_pyyaml,
        bundle_root,
        file_path,
        okf_version,
    )?;
    Ok(out)
}

/// `validate_okf_concept`.
#[pyfunction]
#[pyo3(name = "validate_okf_concept", signature = (content, *, is_reserved=false, now=None, use_pyyaml=true, bundle_root=None, file_path=None, okf_version=None))]
fn validate_okf_concept(
    py: Python<'_>,
    content: String,
    is_reserved: bool,
    now: Option<Bound<'_, PyAny>>,
    use_pyyaml: bool,
    bundle_root: Option<Bound<'_, PyAny>>,
    file_path: Option<Bound<'_, PyAny>>,
    okf_version: Option<String>,
) -> PyResult<Py<PyAny>> {
    validate_okf_concept_inner(
        content,
        is_reserved,
        now,
        use_pyyaml,
        bundle_root,
        file_path,
        okf_version,
    )
    .map_err(error)
    .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn migrate_legacy_sources_in_frontmatter_inner(
    content: String,
    use_pyyaml: bool,
) -> Result<serde_json::Value, String> {
    let out = port::migrate_legacy_sources_in_frontmatter(content, use_pyyaml)?;
    Ok(out)
}

/// `migrate_legacy_sources_in_frontmatter`.
#[pyfunction]
#[pyo3(name = "migrate_legacy_sources_in_frontmatter", signature = (content, *, use_pyyaml=true))]
fn migrate_legacy_sources_in_frontmatter(
    py: Python<'_>,
    content: String,
    use_pyyaml: bool,
) -> PyResult<Py<PyAny>> {
    migrate_legacy_sources_in_frontmatter_inner(content, use_pyyaml)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn stamp_human_verification_inner(
    content: String,
    actor: String,
    at_iso: Option<String>,
    use_pyyaml: bool,
) -> Result<String, String> {
    let out = port::stamp_human_verification(content, actor, at_iso, use_pyyaml)?;
    Ok(out)
}

/// `stamp_human_verification`.
#[pyfunction]
#[pyo3(name = "stamp_human_verification", signature = (content, actor, at_iso=None, *, use_pyyaml=true))]
fn stamp_human_verification(
    content: String,
    actor: String,
    at_iso: Option<String>,
    use_pyyaml: bool,
) -> PyResult<String> {
    stamp_human_verification_inner(content, actor, at_iso, use_pyyaml).map_err(error)
}

#[pymodule]
#[pyo3(name = "_native")]
#[cfg(feature = "extension")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(split_frontmatter, m)?)?;
    m.add_function(wrap_pyfunction!(parse_frontmatter, m)?)?;
    m.add_function(wrap_pyfunction!(parse_okf_document, m)?)?;
    m.add_function(wrap_pyfunction!(extract_string_list, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_actor, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_verified_list, m)?)?;
    m.add_function(wrap_pyfunction!(has_stale_verifications, m)?)?;
    m.add_function(wrap_pyfunction!(derive_trust_tier, m)?)?;
    m.add_function(wrap_pyfunction!(parse_iso_datetime, m)?)?;
    m.add_function(wrap_pyfunction!(is_stale, m)?)?;
    m.add_function(wrap_pyfunction!(is_current_status, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_okf_path, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_content_hash, m)?)?;
    m.add_function(wrap_pyfunction!(validate_okf_concept, m)?)?;
    m.add_function(wrap_pyfunction!(migrate_legacy_sources_in_frontmatter, m)?)?;
    m.add_function(wrap_pyfunction!(stamp_human_verification, m)?)?;
    m.add("OKFParseError", m.py().get_type::<OKFParseError>())?;
    Ok(())
}
