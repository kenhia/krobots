//! Read-only ground truth for the viewer and the result tools (WI 5575).
//!
//! A controller is handed a [`View`] and never the [`Segment`], so nothing
//! here can reach one: these are methods on the segment itself. None of
//! them changes any state, so a segment watched through them plays out
//! exactly as one that is not watched (the replay hashes do not move).

use super::*;

/// One launch pad a roster is scheduled to use (reference configuration,
/// "Launch pads"): closed by a force field until its unit appears on
/// `opens_on`. Pads a roster does not use are bare ground and not listed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadSummary {
    /// The gate whose team uses it.
    pub gate: u32,
    /// The roster position of the unit waiting behind it.
    pub roster_index: usize,
    /// Centre and launch-pad radius.
    pub disc: Circle,
    /// The tick its unit appears on, in step 1, when the field drops.
    pub opens_on: u32,
}

impl PadSummary {
    /// Whether the pad is still closed once `played` ticks have been played
    /// ([`Segment::tick`]): its unit has not yet appeared.
    pub fn closed_after(&self, played: u32) -> bool {
        self.opens_on >= played
    }
}

impl Segment {
    /// The field being played: gates, pads and obstacles as they are.
    pub fn field(&self) -> &Field {
        &self.field
    }

    /// The rules data the segment was set up with.
    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The built unit at a gate and roster position: its whole
    /// specification, footprint radius and emitters included.
    pub fn unit_spec(&self, gate: u32, roster_index: usize) -> Option<&UnitSpec> {
        self.teams
            .iter()
            .find(|t| t.id.0 == gate)
            .and_then(|t| t.roster.units.get(roster_index))
    }

    /// Every launch pad a roster is scheduled to use, ordered by gate and
    /// roster position, whether or not it is still closed.
    pub fn pads(&self) -> Vec<PadSummary> {
        let mut v: Vec<PadSummary> = self
            .teams
            .iter()
            .flat_map(|t| {
                t.schedule.slots.iter().map(move |s| PadSummary {
                    gate: t.id.0,
                    roster_index: s.index,
                    disc: s.pad,
                    opens_on: s.tick,
                })
            })
            .collect();
        v.sort_by_key(|p| (p.gate, p.roster_index));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{entry, Still};
    use super::*;

    fn still(gate: u32, units: usize) -> TeamEntry {
        entry(gate, units, || Box::new(Still))
    }

    #[test]
    fn pads_close_until_their_unit_appears_and_reading_changes_nothing() {
        let mut s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![still(1, 2), still(2, 2)],
            9,
        )
        .expect("valid segment");
        let pads = s.pads();
        assert_eq!(pads.len(), 4);
        assert!(pads
            .windows(2)
            .all(|w| (w[0].gate, w[0].roster_index) < (w[1].gate, w[1].roster_index)));
        let before = s.state_hash();
        let _ = (s.field(), s.rules(), s.unit_spec(1, 0), s.pads());
        assert_eq!(s.state_hash(), before, "reading is not state");
        // Position k deploys on tick 2k (ref-8 §2.1).
        let second = pads[1];
        assert_eq!(second.opens_on, 2);
        assert!(second.closed_after(0));
        s.step();
        s.step();
        assert_eq!(s.tick(), 2);
        assert!(second.closed_after(s.tick()), "appears in step 1 of tick 2");
        s.step();
        assert!(!second.closed_after(s.tick()));
        assert!(s.units().iter().any(|u| u.gate == 1 && u.roster_index == 1));
    }

    #[test]
    fn unit_specs_are_found_by_gate_and_roster_position() {
        let s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![still(1, 2), still(2, 1)],
            9,
        )
        .expect("valid segment");
        assert!(s.unit_spec(1, 1).is_some());
        assert!(s.unit_spec(2, 1).is_none());
        assert!(s.unit_spec(3, 0).is_none());
        assert!(s.unit_spec(1, 0).unwrap().radius > 0.0);
        assert_eq!(s.field().name, "Crossroads");
    }
}
