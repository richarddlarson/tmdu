//! `cargo xtask bench` (spec 13 §3–4): builds the release binaries, generates the corpora, times
//! tmdu against the floor (and `du -s`) with hyperfine, and reports peak memory per entry from
//! hyperfine's own measurement (hyperfine 2.0 or later), or on Windows, where hyperfine doesn't
//! measure it, from the peak working set (D-066).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use tmdu::corpus::{Corpus, DEFAULT_SEED, Shape};

use crate::{cargo, ensure_corpus, number, target_dir, value};

const DEFAULT_CORPORA: &[&str] = &["realistic-1m", "flat-200k", "deep-5k", "hardlinks-50k"];
const QUICK_CORPUS: &str = "realistic-100k";

struct Options {
    corpora: Vec<Corpus>,
    quick: bool,
    cold: bool,
    runs: u32,
    target: Option<String>,
    corpus_dir: PathBuf,
    baseline: Option<PathBuf>,
    /// Other builds of tmdu to time, by name (D-066).
    variants: Vec<(String, PathBuf)>,
    /// Thread counts to time tmdu with, besides its default (D-066).
    jobs: Vec<u32>,
    max_bytes_per_entry: Option<f64>,
    max_binary_size: Option<u64>,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        corpora: Vec::new(),
        quick: false,
        cold: false,
        runs: 0,
        target: None,
        corpus_dir: target_dir().join("corpus"),
        baseline: None,
        variants: Vec::new(),
        jobs: Vec::new(),
        max_bytes_per_entry: None,
        max_binary_size: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => options.quick = true,
            "--cold" => options.cold = true,
            "--runs" => options.runs = number(value(&mut args, arg)?, arg)?,
            "--target" => options.target = Some(value(&mut args, arg)?.to_owned()),
            "--corpus-dir" => options.corpus_dir = PathBuf::from(value(&mut args, arg)?),
            "--baseline" => options.baseline = Some(PathBuf::from(value(&mut args, arg)?)),
            "--variant" => {
                let text = value(&mut args, arg)?;
                let (name, binary) = text
                    .split_once('=')
                    .filter(|(name, binary)| !name.is_empty() && !binary.is_empty())
                    .ok_or_else(|| format!("--variant: expected NAME=BINARY, got {text}"))?;
                options
                    .variants
                    .push((name.to_owned(), PathBuf::from(binary)));
            }
            "--jobs" => {
                for count in value(&mut args, arg)?.split(',') {
                    options.jobs.push(number(count, arg)?);
                }
            }
            "--max-bytes-per-entry" => {
                options.max_bytes_per_entry = Some(number(value(&mut args, arg)?, arg)?);
            }
            "--max-binary-size" => {
                options.max_binary_size = Some(number(value(&mut args, arg)?, arg)?);
            }
            name => options
                .corpora
                .push(Corpus::parse(name).ok_or_else(|| format!("bench: unknown corpus: {name}"))?),
        }
    }
    if options.corpora.is_empty() {
        let names = if options.quick {
            &[QUICK_CORPUS][..]
        } else {
            DEFAULT_CORPORA
        };
        options.corpora = names.iter().filter_map(|n| Corpus::parse(n)).collect();
    }
    if options.runs == 0 {
        options.runs = if options.quick { 5 } else { 10 };
    }
    Ok(options)
}

/// One corpus's results, in seconds and bytes.
struct Row {
    corpus: Corpus,
    entries: u64,
    floor: f64,
    tmdu: f64,
    baseline: Option<f64>,
    one_thread: Option<f64>,
    portable: Option<f64>,
    du: Option<f64>,
    peak: Option<f64>,
    /// The variants and thread counts, by name, in seconds.
    others: Vec<(String, f64)>,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = parse(args)?;
    let bin = build(options.target.as_deref())?;
    let exe = std::env::consts::EXE_SUFFIX;
    let tmdu = bin.join(format!("tmdu{exe}"));
    let xtask = bin.join(format!("xtask{exe}"));
    let out_dir = target_dir().join("bench");
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("can't create {}: {e}", out_dir.display()))?;

    let mut rows = Vec::new();
    for &corpus in &options.corpora {
        let dir = options.corpus_dir.join(corpus.to_string());
        let stats = ensure_corpus(corpus, DEFAULT_SEED, &dir)?;
        rows.push(measure(
            &options,
            corpus,
            stats.entries + 1,
            &dir,
            &tmdu,
            &xtask,
            &out_dir,
        )?);
    }

    let binary_size = std::fs::metadata(&tmdu).map_or(0, |m| m.len());
    let summary = summarize(&rows, binary_size, &options);
    print!("{summary}");
    let file = out_dir.join(format!("summary{}.md", suffix(&options)));
    std::fs::write(&file, &summary).map_err(|e| format!("can't write {}: {e}", file.display()))?;
    if let Some(step_summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        use std::io::Write as _;
        let appended = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(step_summary)
            .and_then(|mut f| f.write_all(summary.as_bytes()));
        appended.map_err(|e| format!("can't write the job summary: {e}"))?;
    }

    // Only memory and size are gated (spec 13 §4).
    let mut failures = Vec::new();
    // P-3 is defined on `realistic-1m`: smaller corpora are dominated by the process's fixed
    // memory, and the other shapes show worst cases.
    if let Some(limit) = options.max_bytes_per_entry {
        let gated = |r: &&Row| r.corpus.shape == Shape::Realistic && r.corpus.size >= 1_000_000;
        for row in rows.iter().filter(gated) {
            match row.peak {
                Some(peak) if per_entry(peak, row.entries) > limit => failures.push(format!(
                    "P-3: {} uses {:.1} bytes per entry (limit {limit})",
                    row.corpus,
                    per_entry(peak, row.entries)
                )),
                Some(_) => {}
                None => eprintln!("xtask bench: peak memory is not measured on this platform"),
            }
        }
    }
    if let Some(limit) = options.max_binary_size
        && binary_size > limit
    {
        failures.push(format!(
            "P-8: the binary is {binary_size} bytes (limit {limit})"
        ));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Builds tmdu and xtask in release mode and returns the folder holding them.
fn build(target: Option<&str>) -> Result<PathBuf, String> {
    let mut command = Command::new(cargo());
    command.args([
        "build",
        "--release",
        "--locked",
        "-p",
        "tmdu",
        "-p",
        "xtask",
    ]);
    if let Some(target) = target {
        command.args(["--target", target]);
    }
    eprintln!("xtask bench: building release binaries");
    let status = command
        .status()
        .map_err(|e| format!("could not run cargo: {e}"))?;
    if !status.success() {
        return Err("the release build failed".to_owned());
    }
    let mut dir = target_dir();
    if let Some(target) = target {
        dir.push(target);
    }
    dir.push("release");
    Ok(dir)
}

/// Cold runs keep their own result files, next to the warm ones.
fn suffix(options: &Options) -> &'static str {
    if options.cold { "-cold" } else { "" }
}

fn per_entry(peak: f64, entries: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let entries = entries.max(1) as f64;
    peak / entries
}

/// Quotes a path for hyperfine's command splitting.
fn quoted(path: &Path) -> String {
    format!("'{}'", path.display())
}

fn measure(
    options: &Options,
    corpus: Corpus,
    entries: u64,
    dir: &Path,
    tmdu: &Path,
    xtask: &Path,
    out_dir: &Path,
) -> Result<Row, String> {
    let print_with = |binary: &Path, extra: &str| {
        format!(
            "{} -p --color never -W 120 -H 40{extra} {}",
            quoted(binary),
            quoted(dir)
        )
    };
    let print = |extra: &str| print_with(tmdu, extra);
    let mut commands = vec![
        (
            "floor".to_owned(),
            format!("{} floor {}", quoted(xtask), quoted(dir)),
        ),
        ("tmdu".to_owned(), print("")),
    ];
    if let Some(baseline) = &options.baseline {
        commands.push(("baseline".to_owned(), print_with(baseline, "")));
    }
    if !options.quick {
        commands.push(("tmdu -j1".to_owned(), print(" -j 1")));
        commands.push(("portable".to_owned(), print(" --backend portable")));
    }
    let first_other = commands.len();
    for jobs in &options.jobs {
        commands.push((format!("tmdu -j{jobs}"), print(&format!(" -j {jobs}"))));
    }
    for (name, binary) in &options.variants {
        commands.push((name.clone(), print_with(binary, "")));
    }
    let others_end = commands.len();
    if cfg!(unix) {
        commands.push(("du -s".to_owned(), format!("du -s {}", quoted(dir))));
    }

    let json = out_dir.join(format!("{corpus}{}.json", suffix(options)));
    let mut hyperfine = Command::new("hyperfine");
    hyperfine
        .args(["-N", "--style", "basic", "--output", "null"])
        .args(["--warmup", if options.cold { "0" } else { "3" }])
        .args(["--runs", &options.runs.to_string()])
        .arg("--export-json")
        .arg(&json)
        .arg("--export-markdown")
        .arg(out_dir.join(format!("{corpus}{}.md", suffix(options))));
    if options.cold {
        let drop = if cfg!(target_os = "macos") {
            "sudo purge"
        } else {
            "sudo sh -c 'sync; echo 3 > /proc/sys/vm/drop_caches'"
        };
        hyperfine.args(["--prepare", drop]);
    }
    for (name, command) in &commands {
        hyperfine.args(["-n", name, command]);
    }
    eprintln!("xtask bench: {corpus} ({entries} entries)");
    let status = hyperfine
        .status()
        .map_err(|e| format!("could not run hyperfine (cargo install --locked hyperfine): {e}"))?;
    if !status.success() {
        return Err(format!("hyperfine failed on {corpus}"));
    }
    let text = std::fs::read_to_string(&json)
        .map_err(|e| format!("can't read {}: {e}", json.display()))?;
    let results = results(&text);
    if results.len() != commands.len() || results.iter().any(|r| r.0.is_none()) {
        return Err(format!(
            "unexpected hyperfine output in {} (hyperfine 2.0 or later is needed)",
            json.display()
        ));
    }
    let mean = |name: &str| {
        commands
            .iter()
            .position(|(n, _)| n == name)
            .and_then(|i| results[i].0)
    };
    let mut peak = results[1].1;
    if peak.is_none() && cfg!(windows) {
        peak = windows_peak(tmdu, dir)?;
    }
    let others = (first_other..others_end)
        .map(|i| (commands[i].0.clone(), results[i].0.unwrap_or(0.0)))
        .collect();
    Ok(Row {
        corpus,
        entries,
        floor: results[0].0.unwrap_or(0.0),
        tmdu: results[1].0.unwrap_or(0.0),
        baseline: mean("baseline"),
        one_thread: mean("tmdu -j1"),
        portable: mean("portable"),
        du: mean("du -s"),
        peak,
        others,
    })
}

/// The peak working set of tmdu's print mode on `dir`, the highest of three runs (D-066).
#[cfg(windows)]
#[allow(clippy::cast_precision_loss, clippy::unnecessary_wraps)]
fn windows_peak(tmdu: &Path, dir: &Path) -> Result<Option<f64>, String> {
    let dir = dir.to_str().ok_or("the corpus path isn't Unicode")?;
    let args = ["-p", "--color", "never", "-W", "120", "-H", "40", dir];
    let peak = crate::peak::peak_working_set(tmdu, &args, 3)?;
    Ok(Some(peak as f64))
}

#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)]
fn windows_peak(_tmdu: &Path, _dir: &Path) -> Result<Option<f64>, String> {
    Ok(None)
}

/// For each result in hyperfine's JSON export, in order: the mean wall-clock time in seconds and
/// the highest peak resident memory in bytes, from its `summary`.
fn results(json: &str) -> Vec<(Option<f64>, Option<f64>)> {
    json.split("\"summary\":")
        .skip(1)
        .map(|summary| {
            (
                field(summary, "time_wall_clock", "mean"),
                field(summary, "memory_peak_resident", "max"),
            )
        })
        .collect()
}

/// The number `"key": n` inside the object `"metric": {...}` of a hyperfine summary.
fn field(summary: &str, metric: &str, key: &str) -> Option<f64> {
    let start = summary.find(&format!("\"{metric}\":"))?;
    let object = &summary[start..];
    let object = &object[..object.find('}')?];
    let rest = &object[object.find(&format!("\"{key}\":"))? + key.len() + 3..];
    let number: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '-' | '+'))
        .collect();
    number.parse().ok()
}

fn summarize(rows: &[Row], binary_size: u64, options: &Options) -> String {
    let seconds = |s: Option<f64>| s.map_or_else(|| "–".to_owned(), |s| format!("{s:.3}"));
    let ratio =
        |a: f64, b: Option<f64>| b.map_or_else(|| "–".to_owned(), |b| format!("{:.2}×", b / a));
    let mut out = String::new();
    let _ = writeln!(
        out,
        "## tmdu benchmarks ({}, {}{})\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        if options.cold {
            ", cold cache"
        } else {
            ", warm cache"
        }
    );
    let _ = writeln!(
        out,
        "| Corpus | Entries | Floor (s) | tmdu (s) | P-1 tmdu/floor | baseline (s) \
         | tmdu -j1 (s) | portable (s) | du -s (s) | P-2 du/tmdu | P-3 bytes/entry |"
    );
    let _ = writeln!(
        out,
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    );
    for row in rows {
        let memory = row.peak.map_or_else(
            || "–".to_owned(),
            |p| format!("{:.1}", per_entry(p, row.entries)),
        );
        let _ = writeln!(
            out,
            "| {} | {} | {:.3} | {:.3} | {:.2}× | {} | {} | {} | {} | {} | {memory} |",
            row.corpus,
            row.entries,
            row.floor,
            row.tmdu,
            row.tmdu / row.floor,
            seconds(row.baseline),
            seconds(row.one_thread),
            seconds(row.portable),
            seconds(row.du),
            ratio(row.tmdu, row.du),
        );
    }
    let _ = writeln!(out, "\nP-8: the tmdu binary is {binary_size} bytes.");
    if rows.iter().any(|row| !row.others.is_empty()) {
        let _ = writeln!(
            out,
            "\nOther thread counts and builds (tmdu/other above 1.00× means the other is faster):\n"
        );
        let _ = writeln!(out, "| Corpus | Run | Time (s) | tmdu/other |");
        let _ = writeln!(out, "|---|---|---:|---:|");
        for row in rows {
            for (name, time) in &row.others {
                let _ = writeln!(
                    out,
                    "| {} | {name} | {time:.3} | {:.2}× |",
                    row.corpus,
                    row.tmdu / time
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::results;

    #[test]
    fn results_are_read_in_order() {
        let json = r#"{"results": [
            {"command": "a", "mean": 9.0, "summary": {
                "memory_peak_resident": {"unit": "byte", "mean": 10.0, "max": 12.0},
                "time_wall_clock": {"unit": "second", "mean": 1.5, "max": 2.0}}},
            {"command": "b", "summary": {
                "time_wall_clock": {"unit": "second", "count": 3, "mean": 2.25e-1}}}]}"#;
        assert_eq!(
            results(json),
            vec![(Some(1.5), Some(12.0)), (Some(0.225), None)]
        );
    }
}
