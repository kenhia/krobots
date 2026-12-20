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
//! The rules are `sprints/planning/ruleset/ruleset.md` (draft v10) and the
//! numbers are `sprints/planning/reference-config/reference-config.md`
//! (ref-9, hence the `ref9` constructors). Where a rule had to be read
//! narrowly because the documents do not settle it, the code says so at a
//! named constant or function and the sprint record carries the question to
//! the council.

pub mod beam;
pub use krobots_api::{catalogue, config, geom};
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

pub use krobots_api::{CONFIG_VERSION, RULES_VERSION};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_and_config_versions_are_named() {
        assert_eq!(RULES_VERSION, "draft-11");
        assert_eq!(CONFIG_VERSION, "ref-10");
    }
}
