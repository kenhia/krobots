//! Records the build's git hash in `KROBOTS_BUILD` (ruleset §10.3: each
//! result records the build hash). `-dirty` marks tracked changes not yet
//! committed; `unknown` means git was not available, or could not say whether
//! there are any: a build that cannot tell never passes for a clean one.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let hash = git(&["rev-parse", "--short=12", "HEAD"]);
    let changes = git(&["status", "--porcelain", "--untracked-files=no"]);
    let build = match (hash, changes) {
        (Some(hash), Some(changes)) if changes.is_empty() => hash,
        (Some(hash), Some(_)) => format!("{hash}-dirty"),
        _ => "unknown".to_string(),
    };
    println!("cargo:rustc-env=KROBOTS_BUILD={build}");
    for path in [
        "../../.git/HEAD",
        "../../.git/refs/heads",
        "../../.git/index",
        "../krobots-api/src",
        "../krobots-api/Cargo.toml",
        "../krobots-scout/src",
        "../krobots-scout/Cargo.toml",
        "../krobots-eval/src",
        "../krobots-eval/Cargo.toml",
        // Compiled into the evaluation harness.
        "../../eval/seeds/heldout-100.txt",
        "../krobots-sim/src",
        "../krobots-sim/Cargo.toml",
        "../krobots-teams/src",
        "../krobots-teams/Cargo.toml",
        "src",
        "Cargo.toml",
        "build.rs",
        "../../Cargo.lock",
        "../../Cargo.toml",
        "../../rust-toolchain.toml",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
}
