//! Direct Python/Rust path-value parity checks, including real pathlib arguments.
//!
//! The generated corpus compares encoded values, but a separately executed check
//! makes the expected absolute path explicit and catches type-name-only masking.
//! No files are created at the returned paths. Values are synthetic test paths.
//!
//! Ported from the former `rust/tools/kc_verify_paths.py` verification helper.

use std::env;
use std::path::Path;

use log_tool_failure_rs::port::{get_plugin_data_dir, resolve_default_trace_file};

const VARIABLES: [&str; 5] = [
    "XDG_STATE_HOME",
    "PLUGIN_DATA",
    "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
    "KC_DATA_DIR",
    "HOME",
];

struct Case {
    label: &'static str,
    environment: &'static [(&'static str, &'static str)],
    data_dir: &'static str,
    trace_file: &'static str,
}

const CASES: [Case; 7] = [
    Case {
        label: "plugin-data",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("PLUGIN_DATA", "/synthetic/kc-data"),
        ],
        data_dir: "/synthetic/kc-data",
        trace_file: "/synthetic/kc-data/logs/error_traces.jsonl",
    },
    Case {
        label: "antigravity",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("ANTIGRAVITY_EXECUTABLE_DATA_DIR", "/synthetic/kc-ag"),
        ],
        data_dir: "/synthetic/kc-ag",
        trace_file: "/synthetic/kc-ag/logs/error_traces.jsonl",
    },
    Case {
        label: "kc-data",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("KC_DATA_DIR", "/synthetic/kc-kc"),
        ],
        data_dir: "/synthetic/kc-kc",
        trace_file: "/synthetic/kc-kc/logs/error_traces.jsonl",
    },
    Case {
        label: "home",
        environment: &[("HOME", "/synthetic/kc-home")],
        data_dir: "/synthetic/kc-home/.local/share/knowledge-compiler",
        trace_file: "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl",
    },
    Case {
        label: "relative-plugin",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("PLUGIN_DATA", "relative-data"),
        ],
        data_dir: "/synthetic/kc-home/.local/share/knowledge-compiler",
        trace_file: "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl",
    },
    Case {
        label: "xdg-wins",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("XDG_STATE_HOME", "/synthetic/kc-xdg"),
            ("PLUGIN_DATA", "/synthetic/kc-data"),
        ],
        data_dir: "/synthetic/kc-data",
        trace_file: "/synthetic/kc-xdg/knowledge-compiler/logs/error_traces.jsonl",
    },
    Case {
        label: "relative-xdg",
        environment: &[
            ("HOME", "/synthetic/kc-home"),
            ("XDG_STATE_HOME", "relative-xdg"),
            ("PLUGIN_DATA", "/synthetic/kc-data"),
        ],
        data_dir: "/synthetic/kc-data",
        trace_file: "/synthetic/kc-data/logs/error_traces.jsonl",
    },
];

fn apply_environment(environment: &[(&str, &str)], remove: &[&str]) {
    for key in VARIABLES {
        env::remove_var(key);
    }
    for key in remove {
        env::remove_var(key);
    }
    for (key, value) in environment {
        env::set_var(key, value);
    }
}

fn path_value(value: &serde_json::Value) -> String {
    value
        .get("$path")
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("expected $path marker, got {value:?}"))
        .to_string()
}

#[test]
fn path_values_match_contract() {
    for case in CASES {
        apply_environment(case.environment, &[]);
        let data = path_value(&get_plugin_data_dir().expect("get_plugin_data_dir"));
        assert_eq!(data, case.data_dir, "{} data", case.label);
        let trace =
            path_value(&resolve_default_trace_file(None).expect("resolve_default_trace_file"));
        assert_eq!(trace, case.trace_file, "{} trace", case.label);
        println!("PASS {}: exact path values", case.label);
    }

    for value in [
        None,
        Some(serde_json::json!({"$path": "/synthetic/ignored-cwd"})),
    ] {
        apply_environment(&[("HOME", "/synthetic/kc-home")], &VARIABLES[..4]);
        let trace = path_value(
            &resolve_default_trace_file(value.clone()).expect("resolve_default_trace_file"),
        );
        assert_eq!(
            trace, "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl",
            "cwd={value:?} trace"
        );
        // A real Path marker must be accepted (the source signature takes Path | None).
        if let Some(marker) = &value {
            assert!(Path::new(marker["$path"].as_str().unwrap()).is_absolute());
        }
        println!("PASS cwd={value:?}: real Path accepted, exact trace value");
    }
    for key in VARIABLES {
        env::remove_var(key);
    }
}
