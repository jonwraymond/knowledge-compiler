//! Integration tests for the public port API (`src/port.rs`).

use serde_json::json;

#[test]
fn run_cmd_reports_completed_process_shape() {
    let value =
        auto_sync_vault_rs::port::run_cmd(vec!["true".to_string()], json!("/"), 15, None).unwrap();
    assert_eq!(value["$object"], "CompletedProcess");
    assert_eq!(value["attrs"]["returncode"], 0);
    assert_eq!(value["attrs"]["args"], json!(["true"]));
}

#[test]
fn run_cmd_errors_match_subprocess() {
    let err = auto_sync_vault_rs::port::run_cmd(
        vec!["true".to_string()],
        json!("/no/such/dir"),
        15,
        None,
    )
    .unwrap_err();
    assert_eq!(
        err,
        "FileNotFoundError: [Errno 2] No such file or directory: '/no/such/dir'"
    );
}

#[test]
fn log_union_keeps_local_and_remote_entries() {
    let remote = "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- remote bullet\n";
    let local = "---\nupdated: 2026-01-03\n---\n\n## 2026-01-02\n- local bullet\n\n## 2026-01-01\n- older\n";
    let merged =
        auto_sync_vault_rs::port::merge_log_markdown(remote.to_string(), local.to_string())
            .unwrap();
    assert!(merged.starts_with("---\nupdated: 2026-01-03\n---"));
    assert!(merged.contains("- local bullet"));
    assert!(merged.contains("- remote bullet"));
    assert!(merged.contains("## 2026-01-01\n- older"));
}

#[test]
fn index_union_dedupes_wikilinks() {
    let remote = "## Notes\n- [[alpha]]\n\n---\n";
    let local = "## Notes\n- [[alpha]]\n- [[beta|B]]\n";
    let merged =
        auto_sync_vault_rs::port::merge_index_markdown(remote.to_string(), local.to_string())
            .unwrap();
    assert_eq!(merged.matches("- [[alpha]]").count(), 1);
    assert!(merged.contains("- [[beta|B]]"));
}
