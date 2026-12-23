//! Integration tests for the public port API (`src/port.rs`).

use serde_json::json;

#[test]
fn format_output_joins_notices() {
    let out = session_sync_rs::port::format_session_start_output(json!({
        "notices": ["one", "two"]
    }))
    .unwrap();
    assert_eq!(
        out,
        json!({"injectSteps": [{"systemMessage": {"systemMessage": "one\ntwo"}}]})
    );
    let empty = session_sync_rs::port::format_session_start_output(json!({})).unwrap();
    assert_eq!(empty, json!({}));
}

#[test]
fn gate_returns_ready_for_fresh_invocation() {
    let out = session_sync_rs::port::check_startup_sync_gate(
        Some(json!({"invocationNum": 1})),
        json!("/tmp/target"),
        0.0,
        None,
        None,
    )
    .unwrap();
    assert_eq!(out, json!({"$tuple": [false, "intra_turn_loopback"]}));
}

#[test]
fn default_paths_are_path_markers() {
    let value = session_sync_rs::port::get_default_ce_patterns_path().unwrap();
    assert!(value.get("$path").is_some());
    let value = session_sync_rs::port::get_default_compiler_repo_path().unwrap();
    assert!(value.get("$path").is_some());
}
