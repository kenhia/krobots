//! Armed contention (ruleset v12 §3.1, §9.6 [agreed]; ref-11 §2.1, §9.5
//! [agreed]; korg work item 5600).
//!
//! - **Armed.** "A unit is armed if its built design contains at least one
//!   beam or lob emitter. Whether it is ready, has sufficient energy, has a
//!   legal target or intends to fire does not affect this classification."
//!   [`armed`] reads the built [`UnitSpec`] and nothing else.
//! - **Contention.** "A team is in contention when it has at least one armed
//!   unit that is active, including protected, stunned with a scheduled
//!   reboot, or awaiting automatic deployment. [...] An unarmed unit in any
//!   state, a disabled unit, a coach and a lob in flight do not count."
//!   [`crate::segment::Segment::contenders`] applies it, reading the emitter
//!   lists of roster positions not yet deployed.
//! - **Admission.** "A competitive skirmish entry must contain at least one
//!   armed unit [...]. Entirely unarmed rosters remain available for
//!   non-competitive tests and demonstrations. The condition is enforced
//!   when an entry is admitted to a competitive segment, not when a roster
//!   is built." [`Admission`] names the two ways into a segment:
//!   [`crate::segment::Segment::new`] admits competitively and refuses a
//!   roster with no armed unit; [`crate::segment::Segment::diagnostic`] is
//!   the explicit diagnostic path, which keeps every other field and roster
//!   check and never produces an official result.

use crate::unit::UnitSpec;

/// Whether a built unit is armed (ruleset v12 §9.6 [agreed]): it has at
/// least one emitter, whatever its energy, readiness or intent.
pub fn armed(spec: &UnitSpec) -> bool {
    !spec.emitters.is_empty()
}

/// Whether a built roster contains an armed unit: the competitive entry
/// requirement of ruleset v12 §3.1 [agreed].
pub fn has_armed_unit<'a>(units: impl IntoIterator<Item = &'a UnitSpec>) -> bool {
    units.into_iter().any(armed)
}

/// How a segment admits its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// A competitive segment: every entry must contain an armed unit
    /// (ruleset v12 §3.1 [agreed]).
    Competitive,
    /// A diagnostic run: entirely unarmed rosters are admitted, every other
    /// check stands, and the result is never official (ruleset v12 §3.1,
    /// §9.6; ref-11 §9.5 "Diagnostic roster").
    Diagnostic,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference;
    use crate::unit::{Rules, UnitChoice};

    /// The classification is the built design's emitter list and nothing
    /// else: every ref-11 §9.2 design with an emitter is armed, the
    /// Trooper is armed, and the Minimum unit and the XS spec scout are not.
    /// A unit with an emitter and nothing ready, or no energy, is still
    /// armed: the predicate takes no state at all, only a spec.
    #[test]
    fn armed_is_having_an_emitter() {
        let rules = Rules::ref9();
        let build = |c: &UnitChoice| rules.build(c).unwrap();
        for design in reference::designs() {
            let spec = build(&design);
            let want = spec.name != "Minimum unit";
            assert_eq!(armed(&spec), want, "{}", spec.name);
        }
        assert!(armed(&build(&UnitChoice::Trooper)));
        assert!(!armed(&build(&UnitChoice::Scout)));
        // The two-emitter twin-beam runner and the five-beam battery are
        // armed; a lob-only design is armed.
        assert!(armed(&build(&reference::twin_beam_runner())));
        assert!(armed(&build(&reference::light_mortar())));
    }

    /// Every reference roster but Unarmed wall is a competitive entry, and
    /// Unarmed wall is not (ref-11 §9.5 [agreed]).
    #[test]
    fn only_unarmed_wall_fails_the_competitive_entry_requirement() {
        let rules = Rules::ref9();
        for roster in reference::rosters() {
            let built = rules.build_roster(&roster).unwrap();
            assert_eq!(
                has_armed_unit(&built.units),
                roster.name != "Unarmed wall",
                "{}",
                roster.name
            );
        }
        let scouts = crate::roster::Roster::from_groups("scouts", vec![(10, UnitChoice::Scout)]);
        assert!(!has_armed_unit(&rules.build_roster(&scouts).unwrap().units));
    }
}
