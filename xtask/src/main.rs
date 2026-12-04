//! Developer tasks for tmdu (D-031). Run as `cargo xtask <task>`.

use std::env;
use std::ffi::OsString;
use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: cargo xtask <task>

tasks:
  gate    run the commit gate (spec 04): fmt, clippy, test, deny, release build";

/// The commit gate, in the order CI runs it (spec 04). Each step must pass before the next runs.
const GATE: &[&[&str]] = &[
    &["fmt", "--all", "--check"],
    &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ],
    &["test", "--workspace", "--locked"],
    &["deny", "check"],
    &["build", "--release", "--locked"],
];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["gate"] => gate(),
        ["help" | "--help" | "-h"] | [] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("xtask: unknown task: {}\n\n{USAGE}", args.join(" "));
            ExitCode::from(2)
        }
    }
}

fn gate() -> ExitCode {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    for step in GATE {
        eprintln!("xtask gate: cargo {}", step.join(" "));
        match Command::new(&cargo).args(*step).status() {
            Ok(status) if status.success() => {}
            Ok(status) => {
                eprintln!(
                    "xtask gate: FAILED at `cargo {}` ({status})",
                    step.join(" ")
                );
                return ExitCode::FAILURE;
            }
            Err(err) => {
                eprintln!("xtask gate: could not run cargo: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    eprintln!("xtask gate: all checks passed");
    ExitCode::SUCCESS
}
