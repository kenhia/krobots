//! The team boundary, checked against Cargo's own reading of the workspace
//! (sprint 006 checkpoint 1, H3). `krobots-api` must have no dependencies
//! of any kind, and `krobots-teams` and `krobots-scout` (sprint 007)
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
fn the_api_crate_has_no_dependencies_of_any_kind() {
    let meta = metadata();
    let deps = package(&meta, "krobots-api")["dependencies"]
        .as_array()
        .expect("dependencies");
    let names: Vec<&str> = deps.iter().filter_map(|d| d["name"].as_str()).collect();
    assert!(
        deps.is_empty(),
        "krobots-api must depend on nothing: {names:?}"
    );
}

#[test]
fn the_teams_crate_depends_on_the_workspace_api_alone() {
    depends_on_the_workspace_api_alone("krobots-teams");
}

/// The XS spec scout's fixed controller is ordinary controller code
/// "written against `krobots-api` alone" (scout controller specification
/// `scout-1` §1; §11: "A separate `krobots-scout` crate depending on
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
