//! Records the build's git hash in `KROBOTS_BUILD` (ruleset §10.3: each
//! result records the build hash). `-dirty` marks tracked changes not yet
//! committed; `unknown` means git was not available.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let build = match git(&["rev-parse", "--short=12", "HEAD"]) {
        Some(hash) => {
            let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
                .is_some_and(|s| !s.is_empty());
            if dirty {
                format!("{hash}-dirty")
            } else {
                hash
            }
        }
        None => "unknown".to_string(),
    };
    println!("cargo:rustc-env=KROBOTS_BUILD={build}");
    for path in [
        "../../.git/HEAD",
        "../../.git/refs/heads",
        "../../.git/index",
        "../krobots-api/src",
        "../krobots-api/Cargo.toml",
        "../krobots-scout/src",
        "../krobots-eval/src",
        "../krobots-sim/src",
        "../krobots-teams/src",
        "src",
        "../../Cargo.lock",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
}
