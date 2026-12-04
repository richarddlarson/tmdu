//! tmdu: TreeMap Disk Usage. The entry point parses the command line and picks the mode (spec 11 §2).

use std::fs::File;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use tmdu::app::state::{Settings, View};
use tmdu::app::{self, AppError};
use tmdu::cli::{BackendChoice, Cli, ColorBy, Style as CliStyle};
use tmdu::print::{MapStyle, PrintError};
use tmdu::render::scene::ColorMode;
use tmdu::scan::tree::SizeMode;
use tmdu::scan::{self, BackendKind, ScanOptions, display_path};
use tmdu::term::caps::{self, ColorEnv};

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
        backend: match cli.backend {
            BackendChoice::Auto => BackendKind::Auto,
            BackendChoice::Portable => BackendKind::Portable,
        },
        threads: cli.threads,
    };

    if let Some(target) = &cli.json {
        return json_mode(&root, options, target, cli.json_depth);
    }

    // The explorer needs a terminal on both ends, and on Windows a console that understands
    // escape sequences; otherwise print mode (spec 11 §2, 12 §5).
    let terminal = io::stdout().is_terminal() && io::stdin().is_terminal();
    if !cli.print && terminal && caps::windows_vt() != Some(false) {
        return explore(&cli, &root, options);
    }

    match tmdu::print::run(&cli, &root, options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(PrintError::Start(err)) => {
            eprintln!("tmdu: {err}");
            ExitCode::from(2)
        }
        Err(PrintError::Output(err)) => finish_output(Err(err)),
    }
}

/// The interactive explorer (spec 11 §4).
fn explore(cli: &Cli, root: &Path, options: ScanOptions) -> ExitCode {
    let depth = caps::color_depth(
        cli.color,
        cli.color_depth,
        true,
        &ColorEnv::from_env(),
        caps::windows_vt(),
    );
    let style = match tmdu::print::resolve_style(cli.style, depth) {
        MapStyle::Shaded => app::state::MapStyle::Shaded,
        MapStyle::Boxes | MapStyle::List => app::state::MapStyle::Boxes,
    };
    let settings = Settings {
        style,
        color_by: match cli.color_by {
            ColorBy::Top => ColorMode::Top,
            ColorBy::Ext => ColorMode::Ext,
        },
        // `--style list` starts with the list alone (D-050).
        view: if cli.style == CliStyle::List {
            View::List
        } else {
            View::MapAndList
        },
        box_depth: cli.box_depth,
        shaded_depth: cli.depth.map(std::num::NonZeroU32::get),
        si: cli.si,
        depth,
    };
    match app::run(root, options, settings) {
        Ok(()) => ExitCode::SUCCESS,
        Err(AppError::Start(err)) => {
            eprintln!("tmdu: {err}");
            ExitCode::from(2)
        }
        Err(AppError::Terminal(err)) => {
            eprintln!("tmdu: the terminal failed: {err}");
            ExitCode::FAILURE
        }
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
