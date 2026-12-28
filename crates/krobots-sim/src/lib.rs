//! The krobots rules.
//!
//! This crate holds the whole simulation: the field, units, sensing,
//! tagging, scoring and the tick. It must never depend on a window or a GPU,
//! so the same code runs in tests, in headless league rounds and behind the
//! viewer.
//!
//! The team-facing types (the program and controller contracts, the
//! picture, designs, the catalogue, match parameters and geometry) are
//! defined in `krobots-api` and re-exported here at their old paths, so the
//! simulator and the runner name them as before while team code reaches
//! them only through the api crate.
//!
//! The rules are `sprints/planning/ruleset/ruleset.md` (draft v12) and the
//! numbers are `sprints/planning/reference-config/reference-config.md`
//! (ref-12; the `ref9` constructors keep the name of the configuration
//! whose numbers they first carried, and no number has changed since). Where a rule had to be read
//! narrowly because the documents do not settle it, the code says so at a
//! named constant or function and the sprint record carries the question to
//! the council.

// Results are the same on every machine: the standard library's sines and
// their relatives are not, so `krobots_api::maths` replaces them (clippy.toml
// has the list). `forbid`, so that no `#[allow]` further in can lift it.
#![forbid(clippy::disallowed_methods)]

pub mod beam;
pub use krobots_api::{catalogue, config, geom};
pub mod contention;
pub mod council;
pub mod deployment;
pub mod field;
mod hash;
pub mod life;
pub mod lob;
pub mod metrics;
pub mod movement;
pub mod orders;
pub mod random;
pub mod reference;
pub mod roster;
pub mod scoring;
pub mod segment;
pub mod sensing;
pub mod unit;
pub mod validity;

pub use krobots_api::maths::MATHS_VERSION;
pub use krobots_api::{CONFIG_VERSION, RULES_VERSION};

/// The XS spec scout's fixed controller version, recorded with every
/// result (ref-12 §8.1: "A team buys that behaviour with the unit, so its
/// version is recorded with every result"). Every scout in every segment
/// this build plays runs it (ruleset v11 §3.2, T17: "All teams in a match
/// use the same version").
pub const SCOUT_CONTROLLER_VERSION: &str = krobots_scout::VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_and_config_versions_are_named() {
        // Sprint 009: draft v12 and ref-12, armed contention included
        // (WI 5600), with keep-away ignoring XS contacts (WI 5615).
        assert_eq!(RULES_VERSION, "draft-12");
        assert_eq!(CONFIG_VERSION, "ref-12");
        assert_eq!(SCOUT_CONTROLLER_VERSION, "scout-2");
    }
}
