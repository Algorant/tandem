//! Process-boundary parsing helpers for the clap command model.
#![allow(dead_code)]
use clap::{error::ErrorKind, Parser};

use super::model::Cli;

/// Extract the globally reserved JSON switch before clap sees prose values.
/// Exact tokens are reserved; callers can still pass literal `--json` with
/// clap's `--body=--json` form.
pub(crate) fn json_requested(argv: &[String]) -> bool {
    argv.iter()
        .any(|arg| matches!(arg.as_str(), "-j" | "--json"))
}

pub(crate) fn parse(argv: &[String]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("tandem".to_string()).chain(argv.iter().cloned()))
}

pub(crate) fn is_help(error: &clap::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
    )
}
