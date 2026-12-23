//! Native port of `create_graph_request_handler` / `serve_vault_graph` from
//! `scripts/vault_graph.py`, serving the same local HTTP API as the Python
//! sidecar: lock page, `/` graph visualizer, `/api/graph`, `/api/note`,
//! `/preload.js`, `/favicon.svg`, owner/sidecar token auth, Host/Origin checks
//! and `/api/federated-query`.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value, json};

use vault_graph_rs::port::{
    build_vault_graph, get_or_create_owner_token, is_allowed_origin, is_valid_host_header,
    json_dumps, path_exists, render_graph_html_from_payload, resolve_allowed_origin,
    resolve_sample_vault_bundle, resolve_sample_vault_root, script_dir_parent,
    serialize_graph_html_payload, token_urlsafe,
};

const LOCK_HTML: &str = include_str!("lock.html");
const MAX_POST_BODY_BYTES: i64 = 1_048_576;

#[derive(Clone)]
pub struct ServerState {
    pub vault_root: PathBuf,
    pub port: i64,
    pub sidecar_mode: bool,
    pub owner_token: Option<String>,
    pub ui_token: Option<String>,
    pub resolved_user_vault: PathBuf,
    pub script_parent: PathBuf,
}

fn path_marker(path: &Path) -> Value {
    json!({"$path": path.to_string_lossy()})
}

fn marker_to_path(value: &Value) -> Option<PathBuf> {
    if let Value::Object(obj) = value
        && obj.len() == 1
        && let Some(Value::String(s)) = obj.get("$path")
    {
        return Some(PathBuf::from(s));
    }
    None
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

fn const_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

struct Request {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        let lower = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == lower)
            .map(|(_, v)| v.as_str())
    }
    fn path(&self) -> String {
        let no_frag = self.target.split('#').next().unwrap_or("");
        no_frag.split('?').next().unwrap_or("").to_string()
    }
    fn query(&self) -> &str {
        let no_frag = self.target.split('#').next().unwrap_or("");
        no_frag.split_once('?').map(|(_, q)| q).unwrap_or("")
    }
}

fn percent_decode_plus(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_qs(query: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_k, raw_v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        if raw_v.is_empty() {
            continue;
        }
        let key = percent_decode_plus(raw_k);
        let value = percent_decode_plus(raw_v);
        out.entry(key).or_default().push(value);
    }
    out
}

fn q_get<'a>(qs: &'a HashMap<String, Vec<String>>, key: &str) -> Option<&'a str> {
    qs.get(key).and_then(|v| v.first()).map(|s| s.as_str())
}

fn parse_cookie(header: &str) -> Option<String> {
    for part in header.split(';') {
        let part = part.trim();
        let (name, value) = part.split_once('=')?;
        if name.trim() == "kc_owner_token" {
            let mut v = value.trim().to_string();
            if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
                v = v[1..v.len() - 1].to_string();
            }
            return Some(v);
        }
    }
    None
}

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Request Entity Too Large",
        415 => "Unsupported Media Type",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

fn send_response(stream: &mut TcpStream, status: u16, headers: &[(String, String)], body: &[u8]) {
    let mut out = String::new();
    out.push_str(&format!(
        "HTTP/1.0 {} {}\r\n",
        status,
        status_reason(status)
    ));
    let has_length = headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("Content-Length"));
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    if !has_length {
        out.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    out.push_str("\r\n");
    let _ = stream.write_all(out.as_bytes());
    if !body.is_empty() {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

fn send_error(stream: &mut TcpStream, status: u16, message: &str) {
    let explain = match status {
        404 => "Nothing matches the given URI",
        403 => "Request forbidden -- authorization will not help",
        501 => "Server does not support this operation",
        _ => "",
    };
    let body = format!(
        "<!DOCTYPE HTML>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"utf-8\">\n        <title>Error response</title>\n    </head>\n    <body>\n        <h1>Error response</h1>\n        <p>Error code: {status}</p>\n        <p>Message: {message}.</p>\n        <p>Error code explanation: {status} - {explain}.</p>\n    </body>\n</html>\n"
    );
    let headers = vec![(
        "Content-Type".to_string(),
        "text/html;charset=utf-8".to_string(),
    )];
    send_response(stream, status, &headers, body.as_bytes());
}

/// `json.dumps(value).encode("utf-8")`: Python's default separators and
/// `ensure_ascii=True` (non-ASCII escaped as `\uXXXX`/surrogate pairs).
fn json_dumps_default(value: &Value) -> String {
    let raw = json_dumps(value);
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let cp = ch as u32;
        if cp <= 0x7e {
            out.push(ch);
        } else if cp <= 0xffff {
            out.push_str(&format!("\\u{:04x}", cp));
        } else if cp <= 0x10ffff {
            let v = cp - 0x10000;
            out.push_str(&format!(
                "\\u{:04x}\\u{:04x}",
                0xd800 + (v >> 10),
                0xdc00 + (v & 0x3ff)
            ));
        } else {
            out.push(ch);
        }
    }
    out
}

fn json_error(
    stream: &mut TcpStream,
    status: u16,
    message: &str,
    nocache_type: bool,
    cors: bool,
    req: &Request,
    state: &ServerState,
) {
    let body = format!("{{\"error\": \"{message}\"}}");
    let mut headers: Vec<(String, String)> = Vec::new();
    headers.push((
        "Content-Type".to_string(),
        "application/json; charset=utf-8".to_string(),
    ));
    if nocache_type {
        headers.push(("X-Content-Type-Options".to_string(), "nosniff".to_string()));
    }
    if cors {
        append_cors(&mut headers, req, state);
    }
    send_response(stream, status, &headers, body.as_bytes());
}

fn append_cors(headers: &mut Vec<(String, String)>, req: &Request, state: &ServerState) {
    headers.push(("X-Content-Type-Options".to_string(), "nosniff".to_string()));
    headers.push(("Referrer-Policy".to_string(), "no-referrer".to_string()));
    let origin = req.header("Origin").map(str::to_string);
    if let Ok(Some(allowed)) = resolve_allowed_origin(origin, Some(state.port), state.sidecar_mode)
    {
        let safe = allowed.replace(['\r', '\n'], "");
        headers.push(("Access-Control-Allow-Origin".to_string(), safe));
        headers.push(("Vary".to_string(), "Origin".to_string()));
        headers.push((
            "Access-Control-Allow-Methods".to_string(),
            "GET, POST, OPTIONS, HEAD".to_string(),
        ));
        headers.push((
            "Access-Control-Allow-Headers".to_string(),
            "Content-Type, Authorization, X-Requested-With, X-Sidecar-Token, X-Owner-Token, X-KC-Request"
                .to_string(),
        ));
    }
}

fn csp_header(state: &ServerState, nonce: &str) -> (String, String) {
    let frame = if state.sidecar_mode {
        ""
    } else {
        "frame-ancestors 'self'; "
    };
    (
        "Content-Security-Policy".to_string(),
        format!(
            "default-src 'none'; script-src 'self' 'nonce-{nonce}'; style-src 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; {frame}base-uri 'none'"
        ),
    )
}

fn check_host(req: &Request, state: &ServerState) -> bool {
    let allowed_port = if state.sidecar_mode {
        None
    } else {
        Some(state.port)
    };
    is_valid_host_header(req.header("Host").map(str::to_string), allowed_port).unwrap_or(false)
}

fn check_auth(req: &Request, state: &ServerState, is_post: bool) -> (bool, bool) {
    if !check_host(req, state) {
        return (false, false);
    }
    let active_tok = if state.sidecar_mode {
        state.ui_token.clone().unwrap_or_default()
    } else {
        state.owner_token.clone().unwrap_or_default()
    };
    if active_tok.is_empty() {
        return (false, false);
    }
    let expected = active_tok.as_str();

    let auth_hdr = req.header("Authorization").unwrap_or("").trim().to_string();
    if auth_hdr.to_ascii_lowercase().starts_with("bearer ") {
        let bearer_val = auth_hdr[7..].trim();
        if !bearer_val.is_empty() && const_eq(bearer_val, expected) {
            return (true, false);
        }
    }
    for hdr_name in ["x-owner-token", "x-sidecar-token"] {
        if let Some(raw) = req.header(hdr_name) {
            let hdr_val = raw.trim();
            if !hdr_val.is_empty() && const_eq(hdr_val, expected) {
                return (true, false);
            }
        }
    }
    if !is_post {
        let qs = parse_qs(req.query());
        if let Some(tokens) = qs.get("token") {
            for candidate in tokens {
                if const_eq(candidate, expected) {
                    return (true, true);
                }
            }
        }
    }
    if let Some(cookie_hdr) = req.header("Cookie")
        && let Some(c_val) = parse_cookie(cookie_hdr)
        && const_eq(&c_val, expected)
    {
        if is_post {
            let csrf = req.header("X-KC-Request").unwrap_or("").trim();
            if csrf != "1" {
                return (false, false);
            }
        }
        return (true, false);
    }
    (false, false)
}

fn slim_graph(graph: &Value) -> Value {
    let mut out = graph.clone();
    if let Some(obj) = out.as_object_mut()
        && let Some(Value::Array(nodes)) = obj.get("nodes").cloned()
    {
        let slim_nodes: Vec<Value> = nodes
            .into_iter()
            .map(|nd| {
                let mut m = nd.as_object().cloned().unwrap_or_default();
                m.insert("markdown".to_string(), Value::String(String::new()));
                m.insert("lazyMarkdown".to_string(), Value::Bool(true));
                Value::Object(m)
            })
            .collect();
        obj.insert("nodes".to_string(), Value::Array(slim_nodes));
    }
    out
}

fn sample_vault_root(state: &ServerState) -> Option<PathBuf> {
    let marker = resolve_sample_vault_root().ok().flatten()?;
    let root = marker_to_path(&marker)?;
    if root == state.resolved_user_vault {
        return None;
    }
    Some(root)
}

fn has_sample_vault_source(state: &ServerState) -> bool {
    sample_vault_root(state).is_some() || resolve_sample_vault_bundle().ok().flatten().is_some()
}

fn load_sample_bundle_graph() -> Option<(Value, Vec<u8>, Vec<u8>)> {
    let marker = resolve_sample_vault_bundle().ok().flatten()?;
    let path = marker_to_path(&marker)?;
    let text = std::fs::read_to_string(&path).ok()?;
    let mut graph: Value = serde_json::from_str(&text).ok()?;
    {
        let obj = graph.as_object_mut()?;
        if !matches!(obj.get("nodes"), Some(Value::Array(_))) {
            return None;
        }
        obj.insert("hasRemoteTier".to_string(), Value::Bool(false));
        obj.insert("hasSampleVault".to_string(), Value::Bool(true));
        obj.insert("isSampleMode".to_string(), Value::Bool(true));
        obj.insert("isStarterVault".to_string(), Value::Bool(false));
        let name_ok = matches!(obj.get("vaultName"), Some(Value::String(s)) if !s.is_empty());
        if !name_ok {
            obj.insert(
                "vaultName".to_string(),
                Value::String("Sample Vault (21 Notes)".to_string()),
            );
        }
    }
    let full = json_dumps(&graph).into_bytes();
    let slim = json_dumps(&slim_graph(&graph)).into_bytes();
    Some((graph, full, slim))
}

fn build_graph_for(
    vault_root: &Path,
    ce_patterns_root: Option<&Path>,
    include_remote_tier: bool,
    has_sample_vault: bool,
    is_sample_mode: bool,
) -> Result<Value, String> {
    build_vault_graph(
        path_marker(vault_root),
        ce_patterns_root.map(path_marker),
        include_remote_tier,
        has_sample_vault,
        is_sample_mode,
    )
}

fn bundled_paths(state: &ServerState) -> (PathBuf, PathBuf) {
    let preload = state
        .script_parent
        .join("sidecars")
        .join("vault_graph")
        .join("preload.js");
    let logo = state.script_parent.join("assets").join("logo.svg");
    (preload, logo)
}

fn do_get(stream: &mut TcpStream, req: &Request, state: &ServerState) {
    if !check_host(req, state) {
        json_error(
            stream,
            403,
            "forbidden: invalid Host header",
            true,
            false,
            req,
            state,
        );
        return;
    }
    let path = req.path();
    let (preload_path, logo_path) = bundled_paths(state);

    if path == "/preload.js" {
        let body = if preload_path.is_file() {
            std::fs::read(&preload_path).unwrap_or_default()
        } else {
            b"window.sidecar = window.sidecar || {};\n".to_vec()
        };
        let mut headers = vec![(
            "Content-Type".to_string(),
            "application/javascript; charset=utf-8".to_string(),
        )];
        append_cors(&mut headers, req, state);
        send_response(stream, 200, &headers, &body);
        return;
    }
    if path == "/favicon.svg" || path == "/favicon.ico" {
        let body = if logo_path.is_file() {
            std::fs::read(&logo_path).unwrap_or_default()
        } else {
            b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"><circle cx=\"32\" cy=\"32\" r=\"28\" fill=\"#1A73E8\"/></svg>".to_vec()
        };
        let mut headers = vec![(
            "Content-Type".to_string(),
            "image/svg+xml; charset=utf-8".to_string(),
        )];
        append_cors(&mut headers, req, state);
        send_response(stream, 200, &headers, &body);
        return;
    }

    let (authorized, set_cookie) = check_auth(req, state, false);
    if !authorized {
        let lock_nonce = token_urlsafe(24).unwrap_or_default();
        let status = if state.sidecar_mode { 401 } else { 403 };
        let mut headers = vec![
            (
                "Content-Type".to_string(),
                "text/html; charset=utf-8".to_string(),
            ),
            csp_header(state, &lock_nonce),
            (
                "Cache-Control".to_string(),
                "no-store, no-cache, must-revalidate, max-age=0".to_string(),
            ),
        ];
        append_cors(&mut headers, req, state);
        send_response(stream, status, &headers, LOCK_HTML.as_bytes());
        return;
    }

    if path == "/" || path == "/index.html" {
        let csp_nonce = token_urlsafe(24).unwrap_or_default();
        let has_sample = has_sample_vault_source(state);
        let graph = match build_graph_for(&state.vault_root, None, false, has_sample, false) {
            Ok(g) => g,
            Err(e) => {
                json_error(stream, 500, &e.replace('"', "'"), false, false, req, state);
                return;
            }
        };
        let payload = serialize_graph_html_payload(&slim_graph(&graph));
        let mut html_str =
            render_graph_html_from_payload(&payload, state.sidecar_mode, Some(&csp_nonce));
        let tok_hdr = if state.sidecar_mode {
            "X-Sidecar-Token"
        } else {
            "X-Owner-Token"
        };
        let cleanup_script = format!(
            "<script nonce=\"{csp_nonce}\">(function(){{var p=new URLSearchParams(window.location.search),t=p.get('token')||'';if(window.location.search.includes('token=')){{window.history.replaceState({{}},document.title,window.location.pathname);}}if(t&&window.fetch){{var of=window.fetch.bind(window);window.fetch=function(u,o){{if(typeof u==='string'&&(u.indexOf('/api/')===0||u.indexOf('/_sidecar/')===0)){{o=Object.assign({{}},o);var h=new Headers(o.headers||{{}});if(!h.has('{tok_hdr}'))h.set('{tok_hdr}',t);if(!h.has('X-KC-Request'))h.set('X-KC-Request','1');o.headers=h;}}return of(u,o);}};}}}})();</script></head>"
        );
        html_str = html_str.replacen("</head>", &cleanup_script, 1);
        let body = html_str.into_bytes();
        let mut headers = vec![
            (
                "Content-Type".to_string(),
                "text/html; charset=utf-8".to_string(),
            ),
            ("Content-Length".to_string(), body.len().to_string()),
            csp_header(state, &csp_nonce),
            (
                "Cache-Control".to_string(),
                "no-store, no-cache, must-revalidate, max-age=0".to_string(),
            ),
        ];
        let active_cookie_tok = if state.sidecar_mode {
            state.ui_token.clone()
        } else {
            state.owner_token.clone()
        };
        if set_cookie
            && let Some(tok) = active_cookie_tok
            && !tok.is_empty()
        {
            headers.push((
                "Set-Cookie".to_string(),
                format!("kc_owner_token={tok}; Path=/; Max-Age=604800; HttpOnly; SameSite=Strict"),
            ));
        }
        append_cors(&mut headers, req, state);
        send_response(stream, 200, &headers, &body);
        return;
    }

    if path == "/api/graph" {
        let qs = parse_qs(req.query());
        let source_mode = q_get(&qs, "source")
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "vault".to_string());
        let include_ace = matches!(
            q_get(&qs, "include_ace")
                .map(|s| s.to_ascii_lowercase())
                .as_deref(),
            Some("1") | Some("true") | Some("yes")
        );
        let slim = matches!(
            q_get(&qs, "slim")
                .map(|s| s.to_ascii_lowercase())
                .as_deref(),
            Some("1") | Some("true") | Some("yes")
        );
        let body: Vec<u8>;
        if source_mode == "sample" {
            if let Some(sample_root) = sample_vault_root(state) {
                let ce = sample_root.join(".no_shared_patterns");
                let graph = match build_graph_for(&sample_root, Some(&ce), false, true, true) {
                    Ok(g) => g,
                    Err(e) => {
                        json_error(stream, 500, &e.replace('"', "'"), false, false, req, state);
                        return;
                    }
                };
                let chosen = if slim { slim_graph(&graph) } else { graph };
                body = json_dumps(&chosen).into_bytes();
            } else {
                let (_, full_b, slim_b) = match load_sample_bundle_graph() {
                    Some(v) => v,
                    None => {
                        json_error(
                            stream,
                            404,
                            "Sample vault is not bundled",
                            false,
                            true,
                            req,
                            state,
                        );
                        return;
                    }
                };
                body = if slim { slim_b } else { full_b };
            }
        } else {
            let graph = match build_graph_for(
                &state.vault_root,
                None,
                include_ace,
                has_sample_vault_source(state),
                false,
            ) {
                Ok(g) => g,
                Err(e) => {
                    json_error(stream, 500, &e.replace('"', "'"), false, false, req, state);
                    return;
                }
            };
            let chosen = if slim { slim_graph(&graph) } else { graph };
            body = json_dumps(&chosen).into_bytes();
        }
        let mut headers = vec![
            (
                "Content-Type".to_string(),
                "application/json; charset=utf-8".to_string(),
            ),
            ("Content-Length".to_string(), body.len().to_string()),
        ];
        append_cors(&mut headers, req, state);
        send_response(stream, 200, &headers, &body);
        return;
    }

    if path == "/api/note" {
        let qs = parse_qs(req.query());
        let note_id = q_get(&qs, "id").unwrap_or("").to_string();
        if note_id.is_empty() {
            json_error(
                stream,
                400,
                "Missing required id parameter",
                false,
                true,
                req,
                state,
            );
            return;
        }
        let source_mode = q_get(&qs, "source")
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "vault".to_string());
        let include_ace = matches!(
            q_get(&qs, "include_ace")
                .map(|s| s.to_ascii_lowercase())
                .as_deref(),
            Some("1") | Some("true") | Some("yes")
        );
        let graph: Value;
        if source_mode == "sample" {
            if let Some(sample_root) = sample_vault_root(state) {
                let ce = sample_root.join(".no_shared_patterns");
                graph = match build_graph_for(&sample_root, Some(&ce), false, true, true) {
                    Ok(g) => g,
                    Err(e) => {
                        json_error(stream, 500, &e.replace('"', "'"), false, false, req, state);
                        return;
                    }
                };
            } else {
                match load_sample_bundle_graph() {
                    Some((g, _, _)) => graph = g,
                    None => {
                        json_error(
                            stream,
                            404,
                            "Sample vault is not bundled",
                            false,
                            true,
                            req,
                            state,
                        );
                        return;
                    }
                }
            }
        } else {
            graph = match build_graph_for(
                &state.vault_root,
                None,
                include_ace,
                has_sample_vault_source(state),
                false,
            ) {
                Ok(g) => g,
                Err(e) => {
                    json_error(stream, 500, &e.replace('"', "'"), false, false, req, state);
                    return;
                }
            };
        }
        let matched = graph
            .get("nodes")
            .and_then(Value::as_array)
            .and_then(|nodes| {
                nodes
                    .iter()
                    .find(|nd| nd.get("id").and_then(Value::as_str) == Some(note_id.as_str()))
                    .cloned()
            });
        let Some(matched) = matched else {
            json_error(stream, 404, "Note not found", false, true, req, state);
            return;
        };
        let field = |k: &str| -> Value {
            matched
                .get(k)
                .cloned()
                .unwrap_or_else(|| Value::String(String::new()))
        };
        let mut payload = Map::new();
        payload.insert("id".to_string(), field("id"));
        payload.insert("label".to_string(), field("label"));
        payload.insert("markdown".to_string(), field("markdown"));
        payload.insert("excerpt".to_string(), field("excerpt"));
        payload.insert("updated".to_string(), field("updated"));
        payload.insert("sourcePlane".to_string(), field("sourcePlane"));
        let body = json_dumps(&Value::Object(payload)).into_bytes();
        let mut headers = vec![
            (
                "Content-Type".to_string(),
                "application/json; charset=utf-8".to_string(),
            ),
            ("Content-Length".to_string(), body.len().to_string()),
        ];
        append_cors(&mut headers, req, state);
        send_response(stream, 200, &headers, &body);
        return;
    }

    send_error(stream, 404, "Not Found");
}

fn do_options(stream: &mut TcpStream, req: &Request, state: &ServerState) {
    if !check_host(req, state) {
        send_error(stream, 403, "Invalid Host header");
        return;
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    append_cors(&mut headers, req, state);
    send_response(stream, 204, &headers, b"");
}

fn stem_of(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    match name.rfind('.') {
        Some(i) if i > 0 && name[..i].chars().any(|c| c != '.') => name[..i].to_string(),
        _ => name.to_string(),
    }
}

fn search_markdown_dir(
    root: &Path,
    subdirs: &[&str],
    query: &str,
    plane_label: &str,
    limit: i64,
) -> Result<Vec<Value>, String> {
    if !path_exists(root) {
        return Ok(Vec::new());
    }
    let tokens = vault_query_rs::port::tokenize_for_bm25(Value::String(query.to_string()))?;
    let mut results: Vec<Value> = Vec::new();
    let subdirs_val = Value::Array(
        subdirs
            .iter()
            .map(|s| Value::String(s.to_string()))
            .collect(),
    );
    if !tokens.is_empty() {
        let hits = vault_query_rs::port::score_notes_bm25(
            path_marker(root),
            Value::String(query.to_string()),
            Some(subdirs_val.clone()),
            false,
            limit,
            None,
            None,
        )?;
        for hit in hits {
            let excerpt: String = hit
                .get("excerpt")
                .and_then(Value::as_str)
                .unwrap_or("")
                .chars()
                .take(240)
                .collect();
            let tags = match hit.get("tags") {
                Some(Value::Array(a)) => Value::Array(a.clone()),
                _ => json!([]),
            };
            results.push(json!({
                "id": hit.get("id").cloned().unwrap_or(Value::Null),
                "title": hit.get("title").cloned().unwrap_or(Value::Null),
                "plane": plane_label,
                "score": hit.get("score").and_then(Value::as_f64).unwrap_or(0.0),
                "excerpt": excerpt,
                "tags": tags,
            }));
        }
        return Ok(results);
    }
    let files = vault_query_rs::port::iter_vault_markdown_files(
        path_marker(root),
        Some(subdirs_val),
        false,
    )?;
    for item in files {
        let tuple = item
            .get("$tuple")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if tuple.len() < 2 {
            continue;
        }
        let full = tuple[0].clone();
        let rel_id = tuple[1].as_str().unwrap_or("").to_string();
        let fields = match vault_query_rs::port::extract_note_fields(full, rel_id.clone()) {
            Ok(v) if !v.is_null() => v,
            _ => continue,
        };
        let body = fields.get("body").and_then(Value::as_str).unwrap_or("");
        let plain = vault_query_rs::port::build_plain_excerpt(body, 240).unwrap_or_default();
        let excerpt: String = plain.chars().take(240).collect();
        let tags = match fields.get("tags") {
            Some(Value::Array(a)) => Value::Array(a.clone()),
            _ => json!([]),
        };
        results.push(json!({
            "id": rel_id,
            "title": fields.get("title").cloned().unwrap_or(Value::Null),
            "plane": plane_label,
            "score": 1.0,
            "excerpt": excerpt,
            "tags": tags,
        }));
        if results.len() as i64 >= limit {
            break;
        }
    }
    results.truncate(limit.max(0) as usize);
    Ok(results)
}

fn run_portable_federated_query(
    query: &str,
    vault_root: &Path,
    ce_patterns_root: &Path,
    limit: i64,
    include_local_vault: bool,
    include_ce_patterns: bool,
) -> Result<Value, String> {
    let dlp_info = federation_provider_rs::port::sanitize_query_for_federation(
        query.to_string(),
        Some(path_marker(vault_root)),
    )?;
    let dlp_triggered = truthy(dlp_info.get("dlp_triggered"));
    let sanitized_q = dlp_info
        .get("sanitized_query")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut local_hits: Vec<Value> = Vec::new();
    if include_local_vault {
        local_hits = search_markdown_dir(
            vault_root,
            &[
                "wiki/concepts",
                "wiki/patterns",
                "wiki/entities",
                "wiki/synthesis",
                "wiki/sources",
            ],
            query,
            "local-vault",
            limit,
        )?;
    }
    let mut shared_hits: Vec<Value> = Vec::new();
    if include_ce_patterns && !(dlp_triggered && sanitized_q.is_empty()) {
        let shared_query = if dlp_triggered {
            sanitized_q.as_str()
        } else {
            query
        };
        shared_hits = search_markdown_dir(
            ce_patterns_root,
            &["wiki/concepts", "wiki/patterns"],
            shared_query,
            "shared-patterns",
            limit,
        )?;
    }

    let mut local_ui: Vec<Value> = Vec::new();
    for h in &local_hits {
        let tags = match h.get("tags") {
            Some(Value::Array(a)) => Value::Array(a.clone()),
            _ => json!([]),
        };
        local_ui.push(json!({
            "id": h.get("id").cloned().unwrap_or(Value::Null),
            "label": h.get("title").cloned().unwrap_or(Value::Null),
            "title": h.get("title").cloned().unwrap_or(Value::Null),
            "plane": h.get("plane").cloned().unwrap_or(Value::Null),
            "source_plane": "local_vault",
            "source_badge": "🔒 Local Vault (Air-Gapped)",
            "can_promote_to_ace": false,
            "score": h.get("score").and_then(Value::as_f64).unwrap_or(0.0),
            "excerpt": h.get("excerpt").cloned().unwrap_or(Value::Null),
            "tags": tags,
        }));
    }
    let mut shared_ui: Vec<Value> = Vec::new();
    for h in &shared_hits {
        let hid = h.get("id").and_then(Value::as_str).unwrap_or("");
        let full_id = if hid.starts_with("shared-patterns://") {
            hid.to_string()
        } else {
            format!("shared-patterns://{hid}")
        };
        let concept_id = federation_provider_rs::port::normalize_okf_concept_id(stem_of(hid))?;
        let tags = match h.get("tags") {
            Some(Value::Array(a)) => Value::Array(a.clone()),
            _ => json!([]),
        };
        shared_ui.push(json!({
            "id": full_id,
            "rel_path": hid,
            "concept_id": concept_id,
            "label": h.get("title").cloned().unwrap_or(Value::Null),
            "title": h.get("title").cloned().unwrap_or(Value::Null),
            "plane": h.get("plane").cloned().unwrap_or(Value::Null),
            "source_plane": "ce_patterns",
            "source_badge": "🛡️ Shared Patterns (Sanitized)",
            "can_promote_to_ace": false,
            "score": h.get("score").and_then(Value::as_f64).unwrap_or(0.0),
            "excerpt": h.get("excerpt").cloned().unwrap_or(Value::Null),
            "tags": tags,
        }));
    }
    let mut combined: Vec<Value> = local_ui.clone();
    combined.extend(shared_ui.clone());
    combined.sort_by(|a, b| {
        let sa = a.get("score").and_then(Value::as_f64).unwrap_or(0.0);
        let sb = b.get("score").and_then(Value::as_f64).unwrap_or(0.0);
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(json!({
        "query": query,
        "sanitized_query": sanitized_q,
        "dlp": dlp_info,
        "dlp_guard": dlp_info,
        "remote_tier_enabled": false,
        "total_results": combined.len(),
        "results": combined,
        "planes": {
            "obsidian_vault": {
                "path": vault_root.to_string_lossy(),
                "count": local_hits.len(),
                "results": local_hits,
            },
            "local_vault": {
                "path": vault_root.to_string_lossy(),
                "count": local_hits.len(),
                "results": local_ui,
            },
            "ce_patterns": {
                "path": ce_patterns_root.to_string_lossy(),
                "count": shared_hits.len(),
                "results": shared_hits,
            },
        }
    }))
}

fn do_post(stream: &mut TcpStream, req: &Request, state: &ServerState) {
    if !check_host(req, state) {
        json_error(
            stream,
            403,
            "forbidden: invalid Host header",
            true,
            false,
            req,
            state,
        );
        return;
    }
    if let Some(origin) = req.header("Origin")
        && !origin.is_empty()
        && !is_allowed_origin(
            Some(origin.to_string()),
            Some(state.port),
            state.sidecar_mode,
        )
        .unwrap_or(false)
    {
        json_error(
            stream,
            403,
            "forbidden: invalid Origin header",
            true,
            false,
            req,
            state,
        );
        return;
    }
    if req.header("Transfer-Encoding").is_some() {
        json_error(stream, 413, "Payload Too Large", false, true, req, state);
        return;
    }
    let raw_len = req
        .header("Content-Length")
        .unwrap_or("0")
        .trim()
        .to_string();
    let cleaned = raw_len.replace('_', "");
    let length: i64 = match cleaned.parse::<i64>() {
        Ok(n) => n,
        Err(_) => {
            json_error(
                stream,
                400,
                "Invalid Content-Length",
                false,
                true,
                req,
                state,
            );
            return;
        }
    };
    if !(0..=MAX_POST_BODY_BYTES).contains(&length) {
        json_error(
            stream,
            413,
            "Payload Too Large (max 1 MiB)",
            false,
            true,
            req,
            state,
        );
        return;
    }
    let (authorized, _) = check_auth(req, state, true);
    if !authorized {
        json_error(stream, 401, "unauthorized", false, true, req, state);
        return;
    }
    let content_type = req
        .header("Content-Type")
        .unwrap_or("")
        .to_ascii_lowercase();
    if !content_type.starts_with("application/json") {
        json_error(
            stream,
            415,
            "Content-Type must be application/json",
            false,
            true,
            req,
            state,
        );
        return;
    }
    let path = req.path();
    let data: Value = serde_json::from_slice(&req.body).unwrap_or_else(|_| json!({}));

    if path.starts_with("/_sidecar/") || path.starts_with("/api/ace-") {
        send_error(stream, 404, "Not Found");
        return;
    }

    let resp: Value = if path == "/api/federated-query" {
        let query = data
            .get("query")
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => json_dumps(other),
            })
            .unwrap_or_default();
        let ce_root = match federation_provider_rs::port::resolve_ce_patterns_root(None) {
            Ok(v) => marker_to_path(&v).unwrap_or_else(|| PathBuf::from("")),
            Err(_) => PathBuf::from(""),
        };
        let include_local = match data.get("includeLocal") {
            Some(v) => truthy(Some(v)),
            None => true,
        };
        let include_ce = match data.get("includeCePatterns") {
            Some(v) => truthy(Some(v)),
            None => true,
        };
        match run_portable_federated_query(
            &query,
            &state.vault_root,
            &ce_root,
            8,
            include_local,
            include_ce,
        ) {
            Ok(v) => v,
            Err(e) => json!({"error": e}),
        }
    } else {
        send_error(stream, 404, "Not Found");
        return;
    };

    let body = json_dumps_default(&resp).into_bytes();
    let mut headers = vec![(
        "Content-Type".to_string(),
        "application/json; charset=utf-8".to_string(),
    )];
    append_cors(&mut headers, req, state);
    send_response(stream, 200, &headers, &body);
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = pos;
                    break;
                }
                if buf.len() > 65536 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let mut body: Vec<u8> = buf[header_end + 4..].to_vec();
    if method == "POST" {
        let headers_req = Request {
            method: method.clone(),
            target: target.clone(),
            headers: headers.clone(),
            body: Vec::new(),
        };
        let length = headers_req
            .header("Content-Length")
            .unwrap_or("0")
            .trim()
            .replace('_', "")
            .parse::<i64>()
            .unwrap_or(0);
        if length > 0 && (length as usize) > body.len() {
            let mut remaining = length as usize - body.len();
            let mut tmp = [0u8; 4096];
            while remaining > 0 {
                let want = remaining.min(tmp.len());
                match stream.read(&mut tmp[..want]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        body.extend_from_slice(&tmp[..n]);
                        remaining -= n;
                    }
                }
            }
        }
        if length >= 0 && (length as usize) < body.len() {
            body.truncate(length as usize);
        }
        if length < 0 {
            body.clear();
        }
    }
    Some(Request {
        method,
        target,
        headers,
        body,
    })
}

fn handle_connection(mut stream: TcpStream, state: Arc<ServerState>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let Some(req) = read_request(&mut stream) else {
        return;
    };
    match req.method.as_str() {
        "GET" => do_get(&mut stream, &req, &state),
        "POST" => do_post(&mut stream, &req, &state),
        "OPTIONS" => do_options(&mut stream, &req, &state),
        _ => send_error(&mut stream, 501, "Unsupported method"),
    }
}

/// Port of `serve_vault_graph` (line 9354).
pub fn serve_vault_graph(
    vault_root: PathBuf,
    port: i64,
    sidecar_mode: bool,
    host: &str,
) -> Result<(), String> {
    let ui_token = if sidecar_mode {
        let env_tok = std::env::var("ANTIGRAVITY_SIDECAR_UI_TOKEN")
            .unwrap_or_default()
            .trim()
            .to_string();
        Some(if env_tok.is_empty() {
            token_urlsafe(32)?
        } else {
            env_tok
        })
    } else {
        None
    };
    let owner_token = get_or_create_owner_token(Some(port))?;
    let resolved_user_vault = vault_graph_rs::port::find_vault_root(&vault_root);
    let state = Arc::new(ServerState {
        vault_root: resolved_user_vault.clone(),
        port,
        sidecar_mode,
        owner_token: Some(owner_token),
        ui_token,
        resolved_user_vault,
        script_parent: script_dir_parent(),
    });
    let bind_host = if sidecar_mode { "127.0.0.1" } else { host };
    let listener =
        TcpListener::bind((bind_host, port as u16)).map_err(|e| format!("OSError: {e}"))?;
    eprintln!(
        "[vault-graph] Serving WebGL Vault Graph Visualizer ({}) on http://{}:{}",
        state.vault_root.display(),
        bind_host,
        port
    );
    for incoming in listener.incoming() {
        let Ok(stream) = incoming else { continue };
        let state = Arc::clone(&state);
        std::thread::spawn(move || handle_connection(stream, state));
    }
    Ok(())
}
