//! The krobots team interface: everything a team's code may use.
//!
//! A manager's team depends on this crate and nothing else (ruleset v11
//! §6.2, §9.4; the sprint 006 boundary, review T9). It holds the team
//! program and controller contracts, what they are given and what they give
//! back, the public design and mechanics data, plain geometry, and a few
//! helpers. The simulator, the field, competition setup, random machinery,
//! hidden identities, scoring records and the viewer are in other crates,
//! and nothing here is a handle, conversion or callback that reaches them:
//! this crate has no dependencies, so no type reachable from it can be
//! anything but its own or the standard library's.
//!
//! - [`program`]: [`program::TeamProgram`], [`program::Controller`], the
//!   [`program::View`] a controller reads each tick and what it returns.
//! - [`sensing`]: the team picture and the records in it.
//! - [`unit`] and [`catalogue`]: built designs and the component catalogue.
//! - [`config`]: the match parameters and movement constants.
//! - [`geom`], [`movement`] and [`helpers`]: geometry, the heading
//!   convention, headings and turns, broadcast cells.
//!
//! The rules are `sprints/planning/ruleset/ruleset.md` (draft v11) and the
//! numbers `sprints/planning/reference-config/reference-config.md` (ref-10).

pub mod catalogue;
pub mod config;
pub mod geom;
pub mod helpers;
pub mod movement;
pub mod program;
pub mod sensing;
pub mod unit;

/// The ruleset draft this build follows. Every recorded result carries it,
/// because results are only comparable within one rules version.
pub const RULES_VERSION: &str = "draft-10";

pub use config::CONFIG_VERSION;

#[cfg(test)]
mod tests {
    /// The boundary is a dependency-free crate. A dependency here would put
    /// its whole public surface inside what team code can reach.
    #[test]
    fn the_api_crate_has_no_dependencies() {
        let manifest = include_str!("../Cargo.toml");
        let deps = manifest
            .split("[dependencies]")
            .nth(1)
            .expect("a [dependencies] table");
        let lines: Vec<&str> = deps
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        assert!(
            lines.is_empty(),
            "krobots-api must not depend on anything: {lines:?}"
        );
        for table in ["[dev-dependencies]", "[build-dependencies]", "[target."] {
            assert!(
                !manifest.contains(table),
                "krobots-api must not have {table}"
            );
        }
    }
}
