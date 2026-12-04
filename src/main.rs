//! tmdu: TreeMap Disk Usage. The entry point parses the command line and picks the mode (spec 11 §2).

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use tmdu::cli::Cli;
use tmdu::print::PrintError;
use tmdu::scan::tree::SizeMode;
use tmdu::scan::{self, ScanOptions, display_path};

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.credits {
        return finish_output(io::stdout().write_all(tmdu::CREDITS.as_bytes()));
    }

    let root = cli.path.clone().unwrap_or_else(|| PathBuf::from("."));
    let options = ScanOptions {
        one_file_system: cli.one_file_system,
        network: cli.network,
        all_mounts: cli.all_mounts,
        size_mode: if cli.apparent {
            SizeMode::Apparent
        } else {
            SizeMode::Disk
        },
    };

    if let Some(target) = &cli.json {
        return json_mode(&root, options, target, cli.json_depth);
    }

    // Until the explorer exists (R-010), a terminal gets print mode too (D-046).
    match tmdu::print::run(&cli, &root, options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(PrintError::Start(err)) => {
            eprintln!("tmdu: {err}");
            ExitCode::from(2)
        }
        Err(PrintError::Output(err)) => finish_output(Err(err)),
    }
}

/// JSON mode (spec 11 §6): scan to completion, then write the tree to a file or standard output.
fn json_mode(root: &Path, options: ScanOptions, target: &Path, depth: Option<u32>) -> ExitCode {
    let (tree, summary) = match scan::scan(root, &options) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("tmdu: {err}");
            return ExitCode::from(2);
        }
    };
    if target == Path::new("-") {
        let mut out = BufWriter::new(io::stdout().lock());
        finish_output(
            tmdu::json::write(&mut out, &tree, &summary, depth).and_then(|()| out.flush()),
        )
    } else {
        let written = File::create(target).and_then(|file| {
            let mut out = BufWriter::new(file);
            tmdu::json::write(&mut out, &tree, &summary, depth)?;
            out.flush()
        });
        match written {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("tmdu: can't write {}: {err}", display_path(target));
                ExitCode::FAILURE
            }
        }
    }
}

/// Ends a run that wrote to standard output. A closed pipe (`| head`) ends quietly with code 0
/// (spec 11 §3); any other write error is reported.
fn finish_output(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("tmdu: can't write the output: {err}");
            ExitCode::FAILURE
        }
    }
}
