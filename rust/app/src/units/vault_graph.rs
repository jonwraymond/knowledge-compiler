//! Glue for `vault_graph.rs` (returns to the original until implemented).

use std::process::ExitCode;

use clap::ArgMatches;

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    crate::common::fallback()
}
