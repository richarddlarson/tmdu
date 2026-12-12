//! Developer tasks for tmdu (D-031). Run as `cargo xtask <task>`.

mod bench;
mod dist;
mod manifests;
#[cfg(windows)]
mod peak;
mod site;

use std::env;
use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use tmdu::corpus::{Corpus, DEFAULT_SEED};
use tmdu::scan::{ScanOptions, count};

const USAGE: &str = "\
usage: cargo xtask <task>

tasks:
  gate                      run the commit gate (spec 04): fmt, clippy, test, deny, release build
  corpus <name> [options]   generate a benchmark corpus (spec 13 §3): realistic-1m, flat-200k,
                            deep-5k, hardlinks-50k, or any <shape>-<size>
      --seed <n>            seed of the generator [default: the fixed seed]
      --out <dir>           where to create it [default: target/corpus/<name>]
  floor <dir> [-j <n>]      walk and count entries without building a tree (the floor, spec 13 §3)
  bench [options] [corpus...]
                            build the release binaries, generate the corpora, and benchmark them
                            with hyperfine (spec 13 §3) [default corpora: realistic-1m, flat-200k,
                            deep-5k, hardlinks-50k]
      --quick               realistic-100k only, with fewer runs (the pull-request smoke run)
      --cold                drop the file cache before each run (Linux, macOS; needs sudo)
      --runs <n>            measured runs per command [default: 10; --quick: 5]
      --target <triple>     build and benchmark for this target
      --corpus-dir <dir>    where the corpora are [default: target/corpus]; use a filesystem that
                            keeps sparse files, or sizes are capped at 4 KiB (spec 13 §3)
      --baseline <tmdu>     also time this tmdu binary (a build of main), for comparison
      --variant <name>=<tmdu>    also time this tmdu binary under this name (a build with
                                 another setting); may be repeated
      --jobs <n,n,...>      also time tmdu with each of these thread counts
      --max-bytes-per-entry <n>  fail if realistic-1m (or larger) uses more memory
                                 per entry (P-3)
      --max-binary-size <n>      fail if the tmdu binary is larger, in bytes (P-8)
  dist --target <triple> [--out <dir>] [--no-packages]
                            build a release archive, and on Linux the .deb and .rpm (spec 16 §1);
                            `cargo xtask dist --help` lists the targets
  manifests --version <X.Y.Z> --sums <SHA256SUMS> [--out <dir>]
                            write the Homebrew, Scoop, and winget manifests of a release from its
                            checksums (spec 16 §4) [default out: target/manifests]
  site                      write site/demo.js, the website's terminal demo, with tmdu's renderer
                            (spec 19 §3)";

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
    let result = match args.first().map(String::as_str) {
        Some("gate") if args.len() == 1 => gate(),
        Some("corpus") => corpus_task(&args[1..]),
        Some("floor") => floor_task(&args[1..]),
        Some("bench") => bench::run(&args[1..]),
        Some("dist") => dist::run(&args[1..]),
        Some("manifests") => manifests::run(&args[1..]),
        Some("site") => site::run(&args[1..]),
        Some("help" | "--help" | "-h") | None => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(format!("unknown task: {}\n\n{USAGE}", args.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The program that runs cargo.
pub fn cargo() -> OsString {
    env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

/// The workspace root.
pub fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// The target folder of the workspace.
pub fn target_dir() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR").map_or_else(|| workspace().join("target"), PathBuf::from)
}

fn gate() -> Result<(), String> {
    for step in GATE {
        eprintln!("xtask gate: cargo {}", step.join(" "));
        match Command::new(cargo()).args(*step).status() {
            Ok(status) if status.success() => {}
            Ok(status) => {
                return Err(format!(
                    "gate FAILED at `cargo {}` ({status})",
                    step.join(" ")
                ));
            }
            Err(err) => return Err(format!("could not run cargo: {err}")),
        }
    }
    eprintln!("xtask gate: all checks passed");
    Ok(())
}

/// Takes the value after an option.
pub fn value<'a>(
    args: &mut impl Iterator<Item = &'a String>,
    option: &str,
) -> Result<&'a str, String> {
    args.next()
        .map(String::as_str)
        .ok_or_else(|| format!("{option} needs a value"))
}

/// Parses a number given to an option.
pub fn number<T: std::str::FromStr>(text: &str, option: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{option}: not a number: {text}"))
}

fn corpus_task(args: &[String]) -> Result<(), String> {
    let mut name = None;
    let mut seed = DEFAULT_SEED;
    let mut out = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => seed = number(value(&mut args, arg)?, arg)?,
            "--out" => out = Some(PathBuf::from(value(&mut args, arg)?)),
            _ if name.is_none() => name = Some(arg.as_str()),
            _ => return Err(format!("corpus: unexpected argument: {arg}")),
        }
    }
    let name = name.ok_or("corpus: which corpus? (for example realistic-1m)")?;
    let corpus = Corpus::parse(name).ok_or_else(|| format!("corpus: unknown corpus: {name}"))?;
    let out = out.unwrap_or_else(|| target_dir().join("corpus").join(corpus.to_string()));
    ensure_corpus(corpus, seed, &out)?;
    Ok(())
}

/// Creates the corpus at `dir` unless a finished copy with the same seed is already there.
/// Returns the plan's statistics. A stamp file next to the folder (not inside it, so scans don't
/// see it) records that it is complete.
pub fn ensure_corpus(corpus: Corpus, seed: u64, dir: &Path) -> Result<tmdu::corpus::Stats, String> {
    let plan = corpus.plan(seed);
    let stats = plan.stats();
    let mut stamp_name = dir.file_name().unwrap_or_default().to_os_string();
    stamp_name.push(".done");
    let stamp = dir.with_file_name(stamp_name);
    let expected = format!("{corpus} seed {seed}: {stats}\n");
    if std::fs::read_to_string(&stamp).is_ok_and(|text| text == expected) && dir.is_dir() {
        eprintln!("xtask: {corpus} is ready at {}", dir.display());
        return Ok(stats);
    }
    let _ = std::fs::remove_file(&stamp);
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| format!("can't remove {}: {e}", dir.display()))?;
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    eprintln!("xtask: creating {corpus} at {} ({stats})", dir.display());
    let clock = Instant::now();
    let threads = std::thread::available_parallelism().map_or(4, NonZeroUsize::get);
    plan.create(dir, threads)
        .map_err(|e| format!("creating {corpus} failed: {e}"))?;
    std::fs::write(&stamp, expected)
        .map_err(|e| format!("can't write {}: {e}", stamp.display()))?;
    eprintln!("xtask: created in {:.1} s", clock.elapsed().as_secs_f64());
    Ok(stats)
}

fn floor_task(args: &[String]) -> Result<(), String> {
    let mut dir = None;
    let mut options = ScanOptions::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-j" => options.threads = Some(number(value(&mut args, arg)?, arg)?),
            _ if dir.is_none() => dir = Some(PathBuf::from(arg)),
            _ => return Err(format!("floor: unexpected argument: {arg}")),
        }
    }
    let dir = dir.ok_or("floor: which folder?")?;
    let (entries, summary) = count(&dir, &options).map_err(|e| format!("floor: {e}"))?;
    println!(
        "{entries} entries in {:.3} s ({}, {} threads)",
        summary.elapsed.as_secs_f64(),
        summary.backend,
        summary.threads
    );
    Ok(())
}
