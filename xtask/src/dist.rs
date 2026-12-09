//! `cargo xtask dist`: builds one release archive, and on Linux the `.deb` and `.rpm` (spec 16 §1,
//! D-064). The release workflow runs it once per platform; it also runs locally.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::CommandFactory;
use clap_complete::Shell;

use crate::{cargo, target_dir, value, workspace};

const USAGE: &str = "\
usage: cargo xtask dist --target <triple> [--out <dir>] [--no-packages]

Builds the release binary with the third-party notices embedded and build paths removed, and
writes tmdu-<version>-<platform>.tar.gz (.zip on Windows) to <dir> [default: target/dist].
On Linux it also writes the .deb and .rpm (needs cargo-deb and cargo-generate-rpm) unless
--no-packages is given. Needs cargo-about. Targets:
  x86_64-unknown-linux-musl, aarch64-unknown-linux-musl,
  universal-apple-darwin (both Mac architectures joined with lipo, then ad-hoc signed),
  x86_64-pc-windows-msvc, aarch64-pc-windows-msvc";

/// The platforms a release ships, by the target given to `--target`.
fn platform(target: &str) -> Option<&'static str> {
    Some(match target {
        "x86_64-unknown-linux-musl" => "x86_64-linux",
        "aarch64-unknown-linux-musl" => "aarch64-linux",
        "universal-apple-darwin" => "universal-macos",
        "x86_64-pc-windows-msvc" => "x86_64-windows",
        "aarch64-pc-windows-msvc" => "aarch64-windows",
        _ => return None,
    })
}

/// The shells completions are written for, and their file names (spec 16 §1).
const SHELLS: &[(Shell, &str)] = &[
    (Shell::Bash, "tmdu.bash"),
    (Shell::Zsh, "_tmdu"),
    (Shell::Fish, "tmdu.fish"),
    (Shell::PowerShell, "_tmdu.ps1"),
    (Shell::Elvish, "tmdu.elv"),
];

pub fn run(args: &[String]) -> Result<(), String> {
    let mut target = None;
    let mut out = target_dir().join("dist");
    let mut packages = true;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--target" => target = Some(value(&mut it, arg)?.to_owned()),
            "--out" => out = PathBuf::from(value(&mut it, arg)?),
            "--no-packages" => packages = false,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("dist: unknown option {arg}\n\n{USAGE}")),
        }
    }
    let target = target.ok_or_else(|| format!("dist: --target is required\n\n{USAGE}"))?;
    let platform = platform(&target).ok_or_else(|| format!("dist: unknown target {target}"))?;
    let windows = target.ends_with("windows-msvc");
    let version = version()?;
    let root = workspace();
    fs::create_dir_all(&out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let out = fs::canonicalize(&out).map_err(|e| format!("{}: {e}", out.display()))?;

    // The notices come first: the build embeds them (spec 15 §4).
    let assets = target_dir().join("dist-assets");
    fs::create_dir_all(assets.join("completions")).map_err(|e| e.to_string())?;
    let notices = assets.join("THIRD_PARTY_LICENSES.md");
    run_cargo(
        &root,
        &["about", "generate", "--fail", "--locked", "-o"],
        Some(&notices),
        &["about.hbs"],
        &[],
    )?;
    write_man_and_completions(&assets)?;

    let binary = if target == "universal-apple-darwin" {
        universal(&root, &notices)?
    } else {
        build(&root, &target, &notices)?
    };
    if windows {
        check_static_runtime(&binary)?;
    }

    archive(
        &root,
        &out,
        &assets,
        &binary,
        &format!("tmdu-{version}-{platform}"),
        windows,
    )?;

    if packages && target.ends_with("linux-musl") {
        // Both read their asset lists from Cargo.toml, with `target/release/` meaning this target.
        exec(
            Command::new(cargo())
                .current_dir(&root)
                .args([
                    "deb",
                    "--no-build",
                    "--no-strip",
                    "--target",
                    &target,
                    "--output",
                ])
                .arg(&out),
        )?;
        exec(
            Command::new(cargo())
                .current_dir(&root)
                .args(["generate-rpm", "--target", &target, "--output"])
                .arg(&out),
        )?;
    }
    Ok(())
}

/// Both Mac builds joined into one universal binary, ad-hoc signed (spec 16 §6), and checked.
fn universal(root: &Path, notices: &Path) -> Result<PathBuf, String> {
    let arm = build(root, "aarch64-apple-darwin", notices)?;
    let intel = build(root, "x86_64-apple-darwin", notices)?;
    let joined = target_dir().join("universal-apple-darwin/release/tmdu");
    fs::create_dir_all(joined.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
    tool("lipo", |c| {
        c.arg("-create")
            .arg("-output")
            .arg(&joined)
            .arg(&arm)
            .arg(&intel)
    })?;
    tool("codesign", |c| {
        c.args(["--force", "--sign", "-"]).arg(&joined)
    })?;
    tool("codesign", |c| c.arg("--verify").arg(&joined))?;
    let archs = output("lipo", |c| c.arg("-archs").arg(&joined))?;
    if !(archs.contains("x86_64") && archs.contains("arm64")) {
        return Err(format!("dist: universal binary has only {archs}"));
    }
    Ok(joined)
}

/// The archive: one folder holding the program, its documents, the completions, and on Unix the
/// man page, as `<name>.tar.gz`, or `<name>.zip` on Windows.
fn archive(
    root: &Path,
    out: &Path,
    assets: &Path,
    binary: &Path,
    name: &str,
    windows: bool,
) -> Result<(), String> {
    let stage = out.join(name);
    if stage.exists() {
        fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(stage.join("completions")).map_err(|e| e.to_string())?;
    let exe = if windows { "tmdu.exe" } else { "tmdu" };
    copy(binary, &stage.join(exe))?;
    copy(&root.join("LICENSE"), &stage.join("LICENSE"))?;
    copy(&root.join("README.md"), &stage.join("README.md"))?;
    copy(
        &assets.join("THIRD_PARTY_LICENSES.md"),
        &stage.join("THIRD_PARTY_LICENSES.md"),
    )?;
    if !windows {
        copy(&assets.join("tmdu.1"), &stage.join("tmdu.1"))?;
    }
    for (_, file) in SHELLS {
        copy(
            &assets.join("completions").join(file),
            &stage.join("completions").join(file),
        )?;
    }
    let archive = if windows {
        // Windows' own tar (bsdtar) writes zip files; Git's GNU tar, which may come first on PATH
        // in a bash step, can't.
        let system = std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let zip = format!("{name}.zip");
        let tar = system.join("System32").join("tar.exe");
        exec(
            Command::new(tar)
                .current_dir(out)
                .args(["-a", "-c", "-f", &zip, name]),
        )?;
        zip
    } else {
        let tgz = format!("{name}.tar.gz");
        exec(
            Command::new("tar")
                .current_dir(out)
                .args(["-czf", &tgz, name]),
        )?;
        tgz
    };
    fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
    eprintln!("xtask dist: wrote {}", out.join(&archive).display());
    Ok(())
}

/// tmdu's version, from its `Cargo.toml`.
fn version() -> Result<String, String> {
    let manifest = fs::read_to_string(workspace().join("Cargo.toml")).map_err(|e| e.to_string())?;
    let package = manifest
        .split("\n[package]\n")
        .nth(1)
        .ok_or("dist: no [package] in Cargo.toml")?;
    package
        .lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
        .map(str::to_owned)
        .ok_or_else(|| "dist: no version in Cargo.toml".to_owned())
}

/// The man page and shell completions, from the command line's own definition.
fn write_man_and_completions(assets: &Path) -> Result<(), String> {
    let mut command = tmdu::cli::Cli::command();
    command.build();
    let mut page = Vec::new();
    clap_mangen::Man::new(command.clone())
        .render(&mut page)
        .map_err(|e| e.to_string())?;
    fs::write(assets.join("tmdu.1"), page).map_err(|e| e.to_string())?;
    for (shell, file) in SHELLS {
        let mut script = Vec::new();
        clap_complete::generate(*shell, &mut command, "tmdu", &mut script);
        fs::write(assets.join("completions").join(file), script).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Builds the release binary for one target, with the notices embedded and the build paths
/// removed (D-037), and on Windows the C runtime linked in (D-007), and returns its path.
fn build(root: &Path, target: &str, notices: &Path) -> Result<PathBuf, String> {
    let cargo_home =
        std::env::var_os("CARGO_HOME").map_or_else(|| home().join(".cargo"), PathBuf::from);
    let registry = cargo_home.join("registry").join("src");
    let mut rustflags = format!(
        "--remap-path-prefix={}=/cargo --remap-path-prefix={}=/tmdu",
        registry.display(),
        root.display()
    );
    if target.ends_with("windows-msvc") {
        // `RUSTFLAGS` replaces any rustflags in Cargo's configuration, so it goes here.
        rustflags.push_str(" -C target-feature=+crt-static");
    }
    run_cargo(
        root,
        &["build", "--release", "--locked", "--target", target],
        None,
        &[],
        &[
            ("RUSTFLAGS", rustflags.as_str()),
            ("TMDU_NOTICES_FILE", &notices.display().to_string()),
        ],
    )?;
    let exe = if target.ends_with("windows-msvc") {
        "tmdu.exe"
    } else {
        "tmdu"
    };
    Ok(target_dir().join(target).join("release").join(exe))
}

/// Fails if a Windows binary needs the C runtime's DLLs, which machines without the Visual C++
/// Redistributable lack: such a build would not start there (D-007, D-073).
fn check_static_runtime(exe: &Path) -> Result<(), String> {
    let image = fs::read(exe).map_err(|e| format!("read {}: {e}", exe.display()))?;
    let dlls = imported_dlls(&image).map_err(|e| format!("dist: {}: {e}", exe.display()))?;
    let runtime: Vec<&String> = dlls.iter().filter(|d| is_c_runtime(d)).collect();
    if !runtime.is_empty() {
        return Err(format!(
            "dist: {} needs the C runtime's DLLs ({}); it must link the runtime statically",
            exe.display(),
            runtime
                .iter()
                .map(|d| d.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    eprintln!("xtask dist: imports only {}", dlls.join(", "));
    Ok(())
}

/// The Visual C++ runtime and the Universal C Runtime, by DLL name.
fn is_c_runtime(dll: &str) -> bool {
    let dll = dll.to_ascii_lowercase();
    dll.starts_with("vcruntime")
        || dll.starts_with("msvcp")
        || dll.starts_with("api-ms-win-crt-")
        || dll == "ucrtbase.dll"
}

/// The DLLs a PE image imports, from its import directory, in order.
fn imported_dlls(image: &[u8]) -> Result<Vec<String>, String> {
    let u16_at = |at: usize| -> Result<usize, String> {
        image
            .get(at..at + 2)
            .map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
            .ok_or_else(|| format!("truncated at {at:#x}"))
    };
    let u32_at = |at: usize| -> Result<usize, String> {
        image
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or_else(|| format!("truncated at {at:#x}"))
    };
    if image.get(..2) != Some(b"MZ") {
        return Err("not a PE image".to_owned());
    }
    let pe = u32_at(0x3c)?;
    if image.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Err("no PE signature".to_owned());
    }
    let sections = u16_at(pe + 6)?;
    let optional = pe + 24;
    let directories = match u16_at(optional)? {
        0x20b => optional + 112,
        0x10b => optional + 96,
        magic => return Err(format!("unknown optional-header magic {magic:#x}")),
    };
    // The import directory is the second data directory.
    let imports = u32_at(directories + 8)?;
    let table = optional + u16_at(pe + 20)?;
    let offset = |rva: usize| -> Result<usize, String> {
        for i in 0..sections {
            let header = table + i * 40;
            let size = u32_at(header + 8)?.max(u32_at(header + 16)?);
            let start = u32_at(header + 12)?;
            if (start..start + size).contains(&rva) {
                return Ok(u32_at(header + 20)? + (rva - start));
            }
        }
        Err(format!("address {rva:#x} is in no section"))
    };
    let mut dlls = Vec::new();
    if imports == 0 {
        return Ok(dlls);
    }
    let mut descriptor = offset(imports)?;
    loop {
        let name = u32_at(descriptor + 12)?;
        if name == 0 {
            return Ok(dlls);
        }
        let at = offset(name)?;
        let len = image
            .get(at..)
            .and_then(|rest| rest.iter().position(|&b| b == 0))
            .ok_or_else(|| format!("unterminated name at {at:#x}"))?;
        dlls.push(String::from_utf8_lossy(&image[at..at + len]).into_owned());
        descriptor += 20;
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

fn run_cargo(
    root: &Path,
    args: &[&str],
    path_arg: Option<&Path>,
    more: &[&str],
    env: &[(&str, &str)],
) -> Result<(), String> {
    let mut c = Command::new(cargo());
    c.current_dir(root).args(args);
    if let Some(p) = path_arg {
        c.arg(p);
    }
    c.args(more);
    for (k, v) in env {
        c.env(k, v);
    }
    exec(&mut c)
}

fn tool(name: &str, args: impl FnOnce(&mut Command) -> &mut Command) -> Result<(), String> {
    exec(args(&mut Command::new(name)))
}

fn output(name: &str, args: impl FnOnce(&mut Command) -> &mut Command) -> Result<String, String> {
    let out = args(&mut Command::new(name))
        .output()
        .map_err(|e| format!("could not run {name}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{name} failed ({})", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn exec(c: &mut Command) -> Result<(), String> {
    eprintln!("xtask dist: {c:?}");
    match c.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("dist: {c:?} failed ({status})")),
        Err(err) => Err(format!("dist: could not run {c:?}: {err}")),
    }
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("copy {} to {}: {e}", from.display(), to.display()))
}

#[cfg(test)]
mod tests {
    use super::{imported_dlls, is_c_runtime};

    /// A minimal PE32+ image with one section that imports `dlls`.
    fn image(dlls: &[&str]) -> Vec<u8> {
        let mut b = vec![0u8; 0x400];
        let put16 =
            |b: &mut Vec<u8>, at: usize, v: u16| b[at..at + 2].copy_from_slice(&v.to_le_bytes());
        let put32 =
            |b: &mut Vec<u8>, at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        b[..2].copy_from_slice(b"MZ");
        put32(&mut b, 0x3c, 0x40);
        b[0x40..0x44].copy_from_slice(b"PE\0\0");
        put16(&mut b, 0x40 + 4, 0x8664);
        put16(&mut b, 0x40 + 6, 1);
        put16(&mut b, 0x40 + 20, 240);
        let optional = 0x40 + 24;
        put16(&mut b, optional, 0x20b);
        put32(&mut b, optional + 112 + 8, 0x1000);
        // The section: virtual size, virtual address, raw size, raw offset.
        let section = optional + 240;
        put32(&mut b, section + 8, 0x200);
        put32(&mut b, section + 12, 0x1000);
        put32(&mut b, section + 16, 0x200);
        put32(&mut b, section + 20, 0x200);
        let mut name_rva = 0x1100;
        for (i, dll) in dlls.iter().enumerate() {
            put32(&mut b, 0x200 + i * 20 + 12, name_rva);
            let at = 0x200 + (name_rva as usize - 0x1000);
            b[at..at + dll.len()].copy_from_slice(dll.as_bytes());
            name_rva += 0x20;
        }
        b
    }

    #[test]
    fn imports_are_read_in_order() {
        let dlls = [
            "KERNEL32.dll",
            "VCRUNTIME140.dll",
            "api-ms-win-crt-heap-l1-1-0.dll",
        ];
        assert_eq!(
            imported_dlls(&image(&dlls)),
            Ok(dlls.map(String::from).to_vec())
        );
        assert_eq!(imported_dlls(&image(&[])), Ok(Vec::new()));
        assert!(imported_dlls(b"MZ").is_err());
        assert!(imported_dlls(b"\x7fELF").is_err());
    }

    #[test]
    fn the_c_runtime_is_recognized() {
        for dll in [
            "VCRUNTIME140.dll",
            "vcruntime140_1.dll",
            "MSVCP140.dll",
            "api-ms-win-crt-runtime-l1-1-0.dll",
            "ucrtbase.dll",
        ] {
            assert!(is_c_runtime(dll), "{dll}");
        }
        for dll in [
            "KERNEL32.dll",
            "ntdll.dll",
            "api-ms-win-core-synch-l1-2-0.dll",
            "bcryptprimitives.dll",
        ] {
            assert!(!is_c_runtime(dll), "{dll}");
        }
    }
}
