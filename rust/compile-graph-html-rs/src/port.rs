//! The Rust port of `scripts/compile_graph_html.py`.
//!
//! `compile_and_verify` runs the gated `vault-lint-rs` linter in Rust and
//! delegates only the standalone HTML export to `vault_graph.export_graph_html`
//! (still in Python: it calls the unported `build_vault_graph`). The stdout
//! redirect in the source is unnecessary here because the Rust linter does not
//! print.

#![forbid(unsafe_code)]

use pyo3::prelude::*;
use serde_json::{Map, Value};

fn scripts_path() -> String {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let root = std::path::Path::new(manifest)
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("scripts"))
        .unwrap_or_else(|| std::path::PathBuf::from("scripts"));
    root.to_string_lossy().to_string()
}

fn export_graph_html_via_python(vault_path: &Value, target_html: &Value) -> Result<Value, String> {
    Python::attach(|py| -> Result<Value, String> {
        let sys = py.import("sys").map_err(|e| format!("ImportError: {e}"))?;
        let path_obj = sys
            .getattr("path")
            .map_err(|e| format!("ImportError: {e}"))?;
        let script_dir = scripts_path();
        let _ = path_obj.call_method1("insert", (0i32, script_dir));
        let module = py
            .import("vault_graph")
            .map_err(|e| format!("ModuleNotFoundError: {e}"))?;
        let func = module
            .getattr("export_graph_html")
            .map_err(|e| format!("AttributeError: {e}"))?;
        let vault_py =
            crate::pyconv::ToPy::to_py(vault_path, py).map_err(|e| py_err_string(py, &e))?;
        let target_py =
            crate::pyconv::ToPy::to_py(target_html, py).map_err(|e| py_err_string(py, &e))?;
        let out = func
            .call1((vault_py, target_py))
            .map_err(|e| py_err_string(py, &e))?;
        crate::pyconv::FromPy::from_py(&out)
    })
}

fn default_export_html_path() -> Result<Value, String> {
    Python::attach(|py| -> Result<Value, String> {
        let sys = py.import("sys").map_err(|e| format!("ImportError: {e}"))?;
        let path_obj = sys
            .getattr("path")
            .map_err(|e| format!("ImportError: {e}"))?;
        let _ = path_obj.call_method1("insert", (0i32, scripts_path()));
        let module = py
            .import("vault_graph")
            .map_err(|e| format!("ModuleNotFoundError: {e}"))?;
        let func = module
            .getattr("resolve_default_export_html_path")
            .map_err(|e| format!("AttributeError: {e}"))?;
        let out = func.call0().map_err(|e| py_err_string(py, &e))?;
        crate::pyconv::FromPy::from_py(&out)
    })
}

fn py_err_string(py: Python<'_>, err: &PyErr) -> String {
    let value = err.value(py);
    let type_name = value
        .get_type()
        .name()
        .map(|n| n.to_string())
        .unwrap_or_else(|_| "Exception".to_string());
    let text = value.str().map(|s| s.to_string()).unwrap_or_default();
    format!("{type_name}: {text}")
}

pub fn compile_and_verify(
    vault_path: serde_json::Value,
    output_html: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let target_html = match &output_html {
        Some(v) => v.clone(),
        None => default_export_html_path()?,
    };
    let export_res = export_graph_html_via_python(&vault_path, &target_html)?;
    let lint_res = vault_lint_rs::port::run_vault_lint(
        vault_path, false, true, false, false, false, false, false, false, false,
    )?;
    let mut map = Map::new();
    map.insert("export".to_string(), export_res);
    map.insert("lint".to_string(), lint_res);
    Ok(Value::Object(map))
}
