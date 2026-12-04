//! tmdu: TreeMap Disk Usage. The entry point parses the command line and picks the mode (spec 11 §2).

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;
use tmdu::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.credits {
        // A closed pipe (`tmdu --credits | head`) ends quietly (spec 11 §3).
        let _ = io::stdout().write_all(tmdu::CREDITS.as_bytes());
        return ExitCode::SUCCESS;
    }

    // Scanning and drawing arrive with R-004 and R-005; until then the skeleton only answers
    // --help, --version, and --credits.
    eprintln!("tmdu: scanning is not built yet in this development version");
    ExitCode::FAILURE
}
