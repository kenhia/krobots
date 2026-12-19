//! The krobots rules.
//!
//! This crate will hold the whole simulation: the field, units, sensing,
//! tagging, scoring and the tick. It must never depend on a window or a GPU,
//! so the same code runs in tests, in headless league rounds and behind the
//! viewer.
//!
//! Nothing is implemented yet. The rules are in
//! `sprints/planning/ruleset/ruleset.md`.

/// The ruleset draft this build follows. Every recorded result carries it,
/// because results are only comparable within one rules version.
pub const RULES_VERSION: &str = "draft-6";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_version_is_named() {
        assert!(!RULES_VERSION.is_empty());
    }
}
