//! The team boundary, checked against Cargo's own reading of the workspace
//! (sprint 006 checkpoint 1, H3). `krobots-api` has exactly one dependency,
//! the pinned `libm` behind its `maths` module (sprint 010), and `krobots-teams` and `krobots-scout` (sprint 007)
//! exactly one: the workspace's own `krobots-api`, as an ordinary,
//! non-optional, unrenamed dependency for every target. Cargo's parsed metadata sees every way a manifest can
//! declare a dependency (ordinary, optional, renamed, development, build,
//! target-specific), so this is the authoritative check; the doc tests in
//! `krobots-teams/src/boundary.rs` stay as independent regression checks.
//! It lives here, outside the protected crates, so that none needs a
//! dependency to test itself.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn metadata() -> Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("cargo metadata is JSON")
}

fn package<'a>(meta: &'a Value, name: &str) -> &'a Value {
    meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("{name} is a workspace member"))
}

fn workspace_root(meta: &Value) -> PathBuf {
    PathBuf::from(meta["workspace_root"].as_str().expect("workspace_root"))
}

#[test]
fn the_api_crate_depends_on_the_pinned_libm_alone() {
    let meta = metadata();
    let deps = package(&meta, "krobots-api")["dependencies"]
        .as_array()
        .expect("dependencies");
    let names: Vec<&str> = deps.iter().filter_map(|d| d["name"].as_str()).collect();
    assert_eq!(names, ["libm"], "krobots-api may depend on libm only");
    let d = &deps[0];
    // One exact version: another may move last bits, and with them every
    // recorded result.
    assert_eq!(d["req"], "=0.2.16", "the pin");
    // Its features are named, not inherited (crates/krobots-api/Cargo.toml).
    assert_eq!(d["uses_default_features"], false);
    assert_eq!(d["features"], serde_json::json!(["arch"]));
    // An ordinary dependency from crates.io, for every target.
    assert!(d["kind"].is_null(), "kind {}", d["kind"]);
    assert!(d["target"].is_null(), "target {}", d["target"]);
    assert_eq!(d["optional"], false);
    assert!(d["rename"].is_null(), "rename {}", d["rename"]);
    assert_eq!(
        d["source"],
        "registry+https://github.com/rust-lang/crates.io-index"
    );
}

/// The pin and the declared features are not the whole story: Cargo adds up
/// the features every crate in a build asks for, so another dependency could
/// change how the same `libm` is compiled (sprint 010 checkpoint 1 review,
/// A6). In both builds that play segments, the headless runner's and the
/// whole workspace's, it must have `arch`, may have `default`, and may have
/// nothing else: not `force-soft-floats`, not the unstable features.
#[test]
fn libm_is_built_with_the_reviewed_features_in_every_build() {
    for build in [&["--package", "krobots-run"][..], &["--workspace"][..]] {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let out = Command::new(cargo)
            .args(["tree", "--offline", "--locked", "--invert", "libm"])
            .args(["--prefix", "none", "--depth", "0", "--format", "{p}|{f}"])
            .args(build)
            .current_dir(workspace_root(&metadata()))
            .output()
            .expect("cargo tree runs");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "cargo tree failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        assert!(!lines.is_empty(), "{build:?}: libm is in the build");
        for line in lines {
            let (package, features) = line.split_once('|').expect("package|features");
            assert_eq!(package, "libm v0.2.16", "{build:?}");
            let features: Vec<&str> = features.split(',').collect();
            assert!(features.contains(&"arch"), "{build:?}: {line}");
            assert!(
                features.iter().all(|f| ["arch", "default"].contains(f)),
                "{build:?}: {line}"
            );
        }
    }
}

#[test]
fn the_teams_crate_depends_on_the_workspace_api_alone() {
    depends_on_the_workspace_api_alone("krobots-teams");
}

/// The XS spec scout's fixed controller is ordinary controller code
/// "written against `krobots-api` alone" (scout controller specification
/// `scout-2` §1; §11: "A separate `krobots-scout` crate depending on
/// `krobots-api` alone, constructed by `krobots-sim`"), held to the same
/// boundary as a team.
#[test]
fn the_scout_crate_depends_on_the_workspace_api_alone() {
    depends_on_the_workspace_api_alone("krobots-scout");
}

fn depends_on_the_workspace_api_alone(krate: &str) {
    let meta = metadata();
    let deps = package(&meta, krate)["dependencies"]
        .as_array()
        .expect("dependencies");
    let names: Vec<&str> = deps.iter().filter_map(|d| d["name"].as_str()).collect();
    assert_eq!(
        names,
        ["krobots-api"],
        "{krate} may depend on krobots-api only"
    );
    let d = &deps[0];
    // An ordinary dependency (`kind` null; not dev or build), for every
    // target, not optional, not renamed, and not from a registry or git.
    assert!(d["kind"].is_null(), "kind {}", d["kind"]);
    assert!(d["target"].is_null(), "target {}", d["target"]);
    assert_eq!(d["optional"], false);
    assert!(d["rename"].is_null(), "rename {}", d["rename"]);
    assert!(d["source"].is_null(), "source {}", d["source"]);
    // The workspace's own crate, by path.
    let path = PathBuf::from(d["path"].as_str().expect("a path dependency"));
    let expected = workspace_root(&meta).join("crates").join("krobots-api");
    assert_eq!(
        canonical(&path),
        canonical(&expected),
        "{krate} must use the workspace's krobots-api"
    );
}

fn canonical(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}
