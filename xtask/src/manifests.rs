//! `cargo xtask manifests`: the package-manager manifests of a release (spec 16 §4, D-070).
//!
//! Written from the release's `SHA256SUMS` alone, so they can be made for any published release
//! and checked before anything is sent: the Homebrew formula, the Scoop manifest, and the three
//! winget manifests. The publish workflow commits or submits them; nothing here talks to a
//! network.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::value;

const REPO: &str = "https://github.com/richarddlarson/tmdu";
/// One line for Homebrew, Scoop, and winget (Homebrew's audit wants under 80 characters, not
/// starting with the name or an article).
const SUMMARY: &str = "Fast terminal disk-usage visualizer with cushion treemaps";
/// The longer description, for winget.
const DESCRIPTION: &str = "tmdu shows where your disk space went as a WinDirStat-style \
cushion treemap, right in the terminal: an interactive explorer, a printed map, or JSON. \
Read-only, offline, and fast on large disks.";
const WINGET_ID: &str = "richarddlarson.tmdu";
/// The winget manifest schema the manifests follow.
const WINGET_SCHEMA: &str = "1.28.0";
/// Windows 10 1809, the oldest Windows tmdu supports (spec 16 §1).
const WINDOWS_MIN: &str = "10.0.17763.0";

const USAGE: &str = "\
usage: cargo xtask manifests --version <X.Y.Z> --sums <SHA256SUMS> [--out <dir>]

Writes the package-manager manifests of release vX.Y.Z (spec 16 §4) from its SHA256SUMS:
  <out>/homebrew/Formula/tmdu.rb
  <out>/scoop/bucket/tmdu.json
  <out>/winget/manifests/r/richarddlarson/tmdu/<X.Y.Z>/richarddlarson.tmdu*.yaml
[default out: target/manifests]";

/// The archives the manifests point at, by the name each has in `SHA256SUMS`.
struct Archives {
    version: String,
    macos: String,
    linux_x64: String,
    linux_arm64: String,
    windows_x64: String,
    windows_arm64: String,
}

impl Archives {
    fn from_sums(version: &str, sums: &str) -> Result<Self, String> {
        let hash = |kind: &str, extension: &str| -> Result<String, String> {
            let name = format!("tmdu-{version}-{kind}.{extension}");
            let mut found = sums.lines().filter_map(|line| {
                let (hash, file) = line.split_once(char::is_whitespace)?;
                (file.trim_start().trim_start_matches('*') == name).then_some(hash)
            });
            let hash = found
                .next()
                .ok_or_else(|| format!("SHA256SUMS has no line for {name}"))?;
            if found.next().is_some() {
                return Err(format!("SHA256SUMS has more than one line for {name}"));
            }
            if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("SHA256SUMS: not a SHA-256 for {name}: {hash}"));
            }
            Ok(hash.to_ascii_lowercase())
        };
        Ok(Self {
            version: version.to_owned(),
            macos: hash("universal-macos", "tar.gz")?,
            linux_x64: hash("x86_64-linux", "tar.gz")?,
            linux_arm64: hash("aarch64-linux", "tar.gz")?,
            windows_x64: hash("x86_64-windows", "zip")?,
            windows_arm64: hash("aarch64-windows", "zip")?,
        })
    }

    /// The download address of one archive.
    fn url(&self, kind: &str, extension: &str) -> String {
        let v = &self.version;
        format!("{REPO}/releases/download/v{v}/tmdu-{v}-{kind}.{extension}")
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut version = None;
    let mut sums = None;
    let mut out = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" => version = Some(value(&mut args, arg)?),
            "--sums" => sums = Some(PathBuf::from(value(&mut args, arg)?)),
            "--out" => out = Some(PathBuf::from(value(&mut args, arg)?)),
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("manifests: unexpected argument: {arg}\n\n{USAGE}")),
        }
    }
    let version = version.ok_or_else(|| format!("manifests: --version is required\n\n{USAGE}"))?;
    check_version(version)?;
    let sums = sums.ok_or_else(|| format!("manifests: --sums is required\n\n{USAGE}"))?;
    let text =
        fs::read_to_string(&sums).map_err(|e| format!("can't read {}: {e}", sums.display()))?;
    let archives = Archives::from_sums(version, &text)?;
    let out = out.unwrap_or_else(|| crate::target_dir().join("manifests"));
    for (path, contents) in files(&archives) {
        write(&out.join(path), &contents)?;
    }
    eprintln!(
        "xtask: manifests for {version} written to {}",
        out.display()
    );
    Ok(())
}

/// A release version: three numbers, as the release tags have (spec 16 §8).
fn check_version(version: &str) -> Result<(), String> {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    {
        Ok(())
    } else {
        Err(format!(
            "manifests: not a release version (X.Y.Z): {version}"
        ))
    }
}

fn write(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("can't create {}: {e}", parent.display()))?;
    }
    fs::write(path, contents).map_err(|e| format!("can't write {}: {e}", path.display()))
}

/// Every manifest, by its path under the output folder.
fn files(a: &Archives) -> Vec<(PathBuf, String)> {
    let winget = PathBuf::from("winget/manifests/r/richarddlarson/tmdu").join(&a.version);
    vec![
        (PathBuf::from("homebrew/Formula/tmdu.rb"), homebrew(a)),
        (PathBuf::from("scoop/bucket/tmdu.json"), scoop(a)),
        (winget.join(format!("{WINGET_ID}.yaml")), winget_version(a)),
        (
            winget.join(format!("{WINGET_ID}.installer.yaml")),
            winget_installer(a),
        ),
        (
            winget.join(format!("{WINGET_ID}.locale.en-US.yaml")),
            winget_locale(a),
        ),
    ]
}

/// The Homebrew formula: the prebuilt binaries (the universal one on macOS, musl on Linux), the
/// man page, and the completions. Homebrew wants each `url` inside `on_arm` or `on_intel`, so the
/// universal archive is named under both.
fn homebrew(a: &Archives) -> String {
    let macos = a.url("universal-macos", "tar.gz");
    let linux_x64 = a.url("x86_64-linux", "tar.gz");
    let linux_arm64 = a.url("aarch64-linux", "tar.gz");
    let (h_macos, h_x64, h_arm64) = (&a.macos, &a.linux_x64, &a.linux_arm64);
    format!(
        r##"# Written by tmdu's publish workflow for each release (spec 16 §4); changes made here are
# replaced by the next release. Source: {REPO}
class Tmdu < Formula
  desc "{SUMMARY}"
  homepage "{REPO}"
  license "MIT"

  on_macos do
    on_arm do
      url "{macos}"
      sha256 "{h_macos}"
    end
    on_intel do
      url "{macos}"
      sha256 "{h_macos}"
    end
  end

  on_linux do
    on_intel do
      url "{linux_x64}"
      sha256 "{h_x64}"
    end
    on_arm do
      url "{linux_arm64}"
      sha256 "{h_arm64}"
    end
  end

  def install
    bin.install "tmdu"
    man1.install "tmdu.1"
    bash_completion.install "completions/tmdu.bash" => "tmdu"
    zsh_completion.install "completions/_tmdu"
    fish_completion.install "completions/tmdu.fish"
  end

  test do
    assert_match "tmdu #{{version}}", shell_output("#{{bin}}/tmdu --version")
    (testpath/"tree/hello.txt").write "hello"
    assert_match "\"name\":\"hello.txt\"", shell_output("#{{bin}}/tmdu --json #{{testpath}}/tree")
  end
end
"##
    )
}

/// The Scoop manifest, with `checkver` and `autoupdate` so Scoop's own tools can follow releases.
fn scoop(a: &Archives) -> String {
    let v = &a.version;
    let (x64, arm64) = (
        a.url("x86_64-windows", "zip"),
        a.url("aarch64-windows", "zip"),
    );
    let (h_x64, h_arm64) = (&a.windows_x64, &a.windows_arm64);
    let auto = |kind: &str| format!("{REPO}/releases/download/v$version/tmdu-$version-{kind}.zip");
    let (auto_x64, auto_arm64) = (auto("x86_64-windows"), auto("aarch64-windows"));
    format!(
        r###"{{
    "version": "{v}",
    "description": "{SUMMARY}",
    "homepage": "{REPO}",
    "license": "MIT",
    "##": "Written by tmdu's publish workflow for each release (spec 16 §4).",
    "architecture": {{
        "64bit": {{
            "url": "{x64}",
            "hash": "{h_x64}",
            "extract_dir": "tmdu-{v}-x86_64-windows"
        }},
        "arm64": {{
            "url": "{arm64}",
            "hash": "{h_arm64}",
            "extract_dir": "tmdu-{v}-aarch64-windows"
        }}
    }},
    "bin": "tmdu.exe",
    "checkver": "github",
    "autoupdate": {{
        "architecture": {{
            "64bit": {{
                "url": "{auto_x64}",
                "extract_dir": "tmdu-$version-x86_64-windows"
            }},
            "arm64": {{
                "url": "{auto_arm64}",
                "extract_dir": "tmdu-$version-aarch64-windows"
            }}
        }},
        "hash": {{
            "url": "$baseurl/SHA256SUMS"
        }}
    }}
}}
"###
    )
}

/// The first lines of a winget manifest of the given type.
fn winget_header(kind: &str, a: &Archives) -> String {
    format!(
        "# Written by tmdu's publish workflow (spec 16 §4): {REPO}\n\
         # yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{WINGET_SCHEMA}.schema.json\n\
         \n\
         PackageIdentifier: {WINGET_ID}\n\
         PackageVersion: {}\n",
        a.version
    )
}

fn winget_version(a: &Archives) -> String {
    format!(
        "{}DefaultLocale: en-US\nManifestType: version\nManifestVersion: {WINGET_SCHEMA}\n",
        winget_header("version", a)
    )
}

/// The installer manifest: each zip holds one folder with `tmdu.exe`, installed as a portable
/// command (no installer, no administrator rights).
fn winget_installer(a: &Archives) -> String {
    let v = &a.version;
    let mut text = winget_header("installer", a);
    _ = write!(
        text,
        "InstallerType: zip\nNestedInstallerType: portable\nMinimumOSVersion: {WINDOWS_MIN}\n\
         Commands:\n- tmdu\nInstallers:\n"
    );
    for (architecture, kind, hash) in [
        ("x64", "x86_64-windows", &a.windows_x64),
        ("arm64", "aarch64-windows", &a.windows_arm64),
    ] {
        _ = write!(
            text,
            "- Architecture: {architecture}\n  NestedInstallerFiles:\n  \
             - RelativeFilePath: tmdu-{v}-{kind}\\tmdu.exe\n    PortableCommandAlias: tmdu\n  \
             InstallerUrl: {}\n  InstallerSha256: {}\n",
            a.url(kind, "zip"),
            hash.to_ascii_uppercase()
        );
    }
    _ = write!(
        text,
        "ManifestType: installer\nManifestVersion: {WINGET_SCHEMA}\n"
    );
    text
}

fn winget_locale(a: &Archives) -> String {
    let v = &a.version;
    format!(
        "{}PackageLocale: en-US\n\
         Publisher: richarddlarson\n\
         PublisherUrl: https://github.com/richarddlarson\n\
         PublisherSupportUrl: {REPO}/issues\n\
         PackageName: tmdu\n\
         PackageUrl: {REPO}\n\
         License: MIT\n\
         LicenseUrl: {REPO}/blob/main/LICENSE\n\
         ShortDescription: {}\n\
         Description: {}\n\
         Moniker: tmdu\n\
         Tags:\n- cli\n- disk-space\n- disk-usage\n- du\n- treemap\n- tui\n\
         ReleaseNotesUrl: {REPO}/releases/tag/v{v}\n\
         ManifestType: defaultLocale\n\
         ManifestVersion: {WINGET_SCHEMA}\n",
        winget_header("defaultLocale", a),
        yaml_text(SUMMARY),
        yaml_text(DESCRIPTION)
    )
}

/// Free text as a YAML single-quoted string, so a colon or other YAML syntax in it is kept as
/// text (a colon followed by a space would otherwise start a mapping).
fn yaml_text(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sums(version: &str) -> String {
        [
            ("universal-macos", "tar.gz", 'a'),
            ("x86_64-linux", "tar.gz", 'b'),
            ("aarch64-linux", "tar.gz", 'c'),
            ("x86_64-windows", "zip", 'd'),
            ("aarch64-windows", "zip", 'E'),
        ]
        .iter()
        .map(|(kind, ext, c)| {
            format!(
                "{}  tmdu-{version}-{kind}.{ext}\n",
                c.to_string().repeat(64)
            )
        })
        .chain([format!("{}  tmdu_{version}-1_amd64.deb\n", "f".repeat(64))])
        .collect()
    }

    #[test]
    fn each_manifest_points_at_its_archive() {
        let a = Archives::from_sums("1.2.3", &sums("1.2.3")).unwrap();
        let files = files(&a);
        let text = |end: &str| {
            files
                .iter()
                .find(|(path, _)| path.to_string_lossy().ends_with(end))
                .map(|(_, text)| text.as_str())
                .unwrap()
        };
        let brew = text("tmdu.rb");
        assert!(brew.contains("download/v1.2.3/tmdu-1.2.3-universal-macos.tar.gz\""));
        assert!(brew.contains(&format!("sha256 \"{}\"", "c".repeat(64))));
        let scoop = text("tmdu.json");
        assert!(scoop.contains(&format!("\"hash\": \"{}\"", "e".repeat(64))));
        assert!(scoop.contains("\"extract_dir\": \"tmdu-1.2.3-aarch64-windows\""));
        let installer = text("richarddlarson.tmdu.installer.yaml");
        assert!(installer.contains("RelativeFilePath: tmdu-1.2.3-x86_64-windows\\tmdu.exe"));
        assert!(installer.contains(&format!("InstallerSha256: {}", "D".repeat(64))));
        assert!(text("richarddlarson.tmdu.yaml").contains("PackageVersion: 1.2.3\n"));
        assert!(
            files
                .iter()
                .any(|(path, _)| path.ends_with("tmdu/1.2.3/richarddlarson.tmdu.locale.en-US.yaml"))
        );
    }

    #[test]
    fn missing_or_bad_sums_are_refused() {
        assert!(Archives::from_sums("1.2.4", &sums("1.2.3")).is_err());
        let doubled =
            sums("1.2.3") + &format!("{}  tmdu-1.2.3-x86_64-linux.tar.gz\n", "0".repeat(64));
        assert!(Archives::from_sums("1.2.3", &doubled).is_err());
        let short = sums("1.2.3").replacen(&"a".repeat(64), "abc", 1);
        assert!(Archives::from_sums("1.2.3", &short).is_err());
        assert!(check_version("1.2").is_err());
        assert!(check_version("v1.2.3").is_err());
        assert!(check_version("1.2.3").is_ok());
    }

    #[test]
    fn winget_free_text_is_quoted() {
        let a = Archives::from_sums("1.2.3", &sums("1.2.3")).unwrap();
        let locale = winget_locale(&a);
        for line in locale.lines().filter(|l| !l.starts_with('#')) {
            let value = line.split_once(": ").map_or("", |(_, v)| v);
            assert!(
                value.starts_with('\'') || !value.contains(": "),
                "unquoted colon in: {line}"
            );
        }
        assert!(locale.contains(&format!("Description: {}\n", yaml_text(DESCRIPTION))));
        assert_eq!(yaml_text("it's: here"), "'it''s: here'");
    }

    #[test]
    fn homebrew_urls_are_inside_architecture_blocks() {
        let a = Archives::from_sums("1.2.3", &sums("1.2.3")).unwrap();
        let brew = homebrew(&a);
        let mut depth_ok = true;
        let mut inside_arch = 0;
        for line in brew.lines().map(str::trim) {
            if line == "on_arm do" || line == "on_intel do" {
                inside_arch += 1;
            } else if line == "end" && inside_arch > 0 {
                inside_arch -= 1;
            } else if line.starts_with("url ") || line.starts_with("sha256 ") {
                depth_ok &= inside_arch == 1;
            }
        }
        assert!(depth_ok, "{brew}");
        assert_eq!(brew.matches("url \"").count(), 4);
    }

    #[test]
    fn the_summary_suits_homebrew() {
        assert!(SUMMARY.len() < 80);
        assert!(!SUMMARY.to_lowercase().starts_with("tmdu"));
        assert!(!SUMMARY.ends_with('.'));
    }
}
