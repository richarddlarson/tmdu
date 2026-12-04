//! Build script: records the target triple for `--version`, and embeds the third-party notices that
//! `--credits` prints (spec 15 §4).

use std::{env, fs, path::PathBuf};

const NO_NOTICES: &str = "This build of tmdu does not include its third-party license notices.\n\
Release builds include them; they are also attached to every release:\n\
https://github.com/richarddlarson/tmdu/releases\n";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=TMDU_NOTICES_FILE");

    let target = env::var("TARGET").unwrap_or_else(|_| "unknown-target".to_owned());
    println!("cargo::rustc-env=TMDU_TARGET={target}");

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let notices = match env::var_os("TMDU_NOTICES_FILE") {
        Some(path) => {
            println!("cargo::rerun-if-changed={}", PathBuf::from(&path).display());
            fs::read_to_string(&path).unwrap_or_else(|err| {
                panic!(
                    "TMDU_NOTICES_FILE={}: {err}",
                    PathBuf::from(&path).display()
                )
            })
        }
        None => NO_NOTICES.to_owned(),
    };
    fs::write(out.join("notices.md"), notices).expect("write notices into OUT_DIR");
}
