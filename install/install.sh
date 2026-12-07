#!/bin/sh
# Installs tmdu on Linux or macOS (spec 16 §3): downloads the release archive and SHA256SUMS over
# HTTPS, checks the archive's checksum, and copies the program to ~/.local/bin (or $XDG_BIN_HOME,
# or --to DIR) and the man page to ~/.local/share/man/man1. Never uses sudo.
#
#   curl --proto '=https' --tlsv1.2 -LsSf https://github.com/richarddlarson/tmdu/releases/latest/download/install.sh | sh
#   sh install.sh [--version X.Y.Z] [--to DIR]
set -eu

repo=richarddlarson/tmdu
version=""
to="${XDG_BIN_HOME:-$HOME/.local/bin}"
man_dir="$HOME/.local/share/man/man1"

say() { printf '%s\n' "$*"; }
die() { printf 'install.sh: %s\n' "$*" >&2; exit 1; }

usage() {
  say "usage: install.sh [--version X.Y.Z] [--to DIR]"
  say "  --version X.Y.Z  install this release [default: the latest]"
  say "  --to DIR         install the program here [default: \$XDG_BIN_HOME, else ~/.local/bin]"
}

while [ $# -gt 0 ]; do
  case "$1" in
    --version) [ $# -ge 2 ] || die "--version needs a value"; version=$2; shift 2 ;;
    --version=*) version=${1#*=}; shift ;;
    --to) [ $# -ge 2 ] || die "--to needs a value"; to=$2; shift 2 ;;
    --to=*) to=${1#*=}; shift ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; die "unknown option: $1" ;;
  esac
done
version=${version#v}

case "$(uname -s)" in
  Linux)
    case "$(uname -m)" in
      x86_64 | amd64) platform=x86_64-linux ;;
      aarch64 | arm64) platform=aarch64-linux ;;
      *) die "no tmdu build for $(uname -m) Linux; see https://github.com/$repo#install" ;;
    esac ;;
  Darwin) platform=universal-macos ;;
  *) die "this script is for Linux and macOS; see https://github.com/$repo#install" ;;
esac

# Downloads $1 to $2, over HTTPS only. TMDU_INSTALL_FROM (a folder holding the release files) is
# for testing the script against a release that isn't published yet.
fetch() {
  if [ -n "${TMDU_INSTALL_FROM:-}" ]; then
    cp "$TMDU_INSTALL_FROM/${1##*/}" "$2"
  elif command -v curl >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -fsSL -o "$2" "$1"
  elif command -v wget >/dev/null 2>&1; then
    wget --https-only -q -O "$2" "$1"
  else
    die "needs curl or wget"
  fi
}

# The latest release's version, from where /releases/latest redirects to (.../tag/vX.Y.Z).
latest() {
  url=https://github.com/$repo/releases/latest
  if command -v curl >/dev/null 2>&1; then
    tag=$(curl --proto '=https' --tlsv1.2 -fsSLI -o /dev/null -w '%{url_effective}' "$url")
  else
    tag=$(wget --https-only -q -S --spider --max-redirect=0 "$url" 2>&1 |
      sed -n 's/^ *[Ll]ocation: *//p' | tr -d '\r' | tail -n 1)
  fi
  tag=${tag##*/}
  case "$tag" in
    v[0-9]*) printf '%s\n' "${tag#v}" ;;
    *) die "could not find the latest release; try --version X.Y.Z" ;;
  esac
}

if [ -z "$version" ]; then
  [ -z "${TMDU_INSTALL_FROM:-}" ] || die "TMDU_INSTALL_FROM needs --version"
  version=$(latest)
fi

archive="tmdu-$version-$platform.tar.gz"
base="https://github.com/$repo/releases/download/v$version"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading tmdu $version for $platform..."
fetch "$base/$archive" "$tmp/$archive" || die "could not download $base/$archive"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || die "could not download $base/SHA256SUMS"

expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS")
[ -n "$expected" ] || die "SHA256SUMS has no entry for $archive"
if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/$archive" | cut -d' ' -f1)
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$tmp/$archive" | cut -d' ' -f1)
else
  die "needs sha256sum or shasum to check the download"
fi
[ "$actual" = "$expected" ] || die "checksum mismatch for $archive: expected $expected, got $actual"

tar -xzf "$tmp/$archive" -C "$tmp"
dir="$tmp/tmdu-$version-$platform"
mkdir -p "$to" "$man_dir"
cp "$dir/tmdu" "$to/tmdu.new"
chmod 755 "$to/tmdu.new"
mv -f "$to/tmdu.new" "$to/tmdu"
cp "$dir/tmdu.1" "$man_dir/tmdu.1"

say "Installed tmdu $version to $to/tmdu (checksum verified)."
say "Man page: $man_dir/tmdu.1"
case ":$PATH:" in
  *":$to:"*) ;;
  *) say ""
     say "$to is not on your PATH. Add this line to your shell's startup file"
     say "(~/.bashrc, ~/.zshrc, or ~/.profile), then open a new terminal:"
     say "  export PATH=\"$to:\$PATH\"" ;;
esac
say ""
say "To uninstall: rm \"$to/tmdu\" \"$man_dir/tmdu.1\""
