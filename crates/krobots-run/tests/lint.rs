//! The bans in `clippy.toml` work (sprint 010 checkpoint 1 review, A1 and
//! A5): clippy runs on `lint-fixture`, code that breaks them on purpose,
//! under this workspace's `clippy.toml`. A ban whose path no longer names
//! anything would otherwise pass unnoticed.

use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lint-fixture")
}

/// Clippy's errors on one fixture program: `(lint or error code, line)`.
fn errors(bin: &str, release: bool) -> BTreeSet<(String, u64)> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut run = Command::new(cargo);
    run.args(["clippy", "--offline", "--message-format=json", "--bin", bin]);
    if release {
        run.arg("--release");
    }
    let out = run
        .current_dir(fixture())
        .env("CLIPPY_CONF_DIR", root())
        // Its own directory: the outer cargo holds the workspace's.
        .env("CARGO_TARGET_DIR", root().join("target/lint-fixture"))
        .output()
        .expect("cargo clippy runs");
    assert!(!out.status.success(), "clippy accepted {bin}");
    let found: BTreeSet<_> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|m| m["reason"] == "compiler-message" && m["message"]["level"] == "error")
        .filter_map(|m| {
            let code = m["message"]["code"]["code"].as_str()?.to_string();
            let span = m["message"]["spans"].as_array()?.first()?.clone();
            Some((code, span["line_start"].as_u64()?))
        })
        .collect();
    assert!(
        !found.is_empty(),
        "no errors read: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    found
}

fn marked(release: bool) -> BTreeSet<u64> {
    let source = std::fs::read_to_string(fixture().join("src/bin/banned.rs")).expect("fixture");
    (1..)
        .zip(source.lines())
        .filter(|(_, l)| {
            l.ends_with("// BANNED") || (release && l.ends_with("// BANNED IN RELEASE"))
        })
        .map(|(n, _)| n)
        .collect()
}

#[test]
fn every_banned_use_is_refused_and_nothing_else() {
    for release in [false, true] {
        let found = errors("banned", release);
        assert!(
            found
                .iter()
                .all(|(c, _)| c == "clippy::disallowed_methods" || c == "clippy::disallowed_types"),
            "{found:?}"
        );
        let lines: BTreeSet<u64> = found.into_iter().map(|(_, l)| l).collect();
        assert_eq!(lines, marked(release), "release: {release}");
    }
}

#[test]
fn an_allow_cannot_lift_the_ban() {
    // E0453: "allow(...) incompatible with previous forbid".
    let found = errors("lifted", false);
    assert!(found.iter().any(|(c, _)| c == "E0453"), "{found:?}");
}

/// The window builds the match and steps the segment, so it may exempt only
/// what draws: two modules, and functions one at a time (sprint 010
/// checkpoint 2 review, B1).
#[test]
fn the_window_exempts_only_what_draws() {
    let dir = root().join("crates/krobots-shell/src");
    let lifts = |l: &str| l.contains("clippy::disallowed") && !l.trim_start().starts_with("//");
    for entry in std::fs::read_dir(dir).expect("krobots-shell") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(&path).expect(&name);
        let whole = source.lines().any(|l| lifts(l) && l.contains("#!["));
        assert_eq!(
            whole,
            name == "palette.rs" || name == "viewport.rs",
            "{name}"
        );
        if name == "options.rs" || name == "playback.rs" {
            assert!(!source.lines().any(lifts), "{name}");
        }
    }
}

/// The crates that decide or record a result all forbid the ban's lint. The
/// two that hold controllers and the evaluation harness forbid the hash
/// collections and `unsafe` too.
#[test]
fn every_crate_that_decides_a_result_forbids_the_lint() {
    for file in [
        "krobots-api/src/lib.rs",
        "krobots-sim/src/lib.rs",
        "krobots-scout/src/lib.rs",
        "krobots-teams/src/lib.rs",
        "krobots-run/src/lib.rs",
        "krobots-run/src/main.rs",
        "krobots-eval/src/lib.rs",
        "krobots-eval/src/main.rs",
    ] {
        let source = std::fs::read_to_string(root().join("crates").join(file)).expect(file);
        let forbids = |what: &str| {
            source
                .lines()
                .any(|l| l.starts_with("#![forbid(") && l.contains(what))
        };
        assert!(forbids("clippy::disallowed_methods"), "{file}");
        if ["teams", "scout", "eval"].iter().any(|c| file.contains(c)) {
            assert!(forbids("clippy::disallowed_types"), "{file}");
            assert!(forbids("unsafe_code"), "{file}");
        }
    }
}
