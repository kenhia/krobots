//! The krobots rules.
//!
//! This crate holds the whole simulation: the field, units, sensing,
//! tagging, scoring and the tick. It must never depend on a window or a GPU,
//! so the same code runs in tests, in headless league rounds and behind the
//! viewer.
//!
//! The rules are `sprints/planning/ruleset/ruleset.md` (draft v9) and the
//! numbers are `sprints/planning/reference-config/reference-config.md`
//! (ref-8, hence the `ref8` constructors). Where a rule had to be read
//! narrowly because the documents do not settle it, the code says so at a
//! named constant or function and the sprint record carries the question to
//! the council.

pub mod beam;
pub mod catalogue;
pub mod config;
pub mod deployment;
pub mod field;
pub mod geom;
mod hash;
pub mod life;
pub mod lob;
pub mod movement;
pub mod reference;
pub mod roster;
pub mod segment;
pub mod sensing;
pub mod unit;
pub mod validity;

/// The ruleset draft this build follows. Every recorded result carries it,
/// because results are only comparable within one rules version.
pub const RULES_VERSION: &str = "draft-9";

pub use config::CONFIG_VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_and_config_versions_are_named() {
        assert_eq!(RULES_VERSION, "draft-9");
        assert_eq!(CONFIG_VERSION, "ref-8");
    }
}
