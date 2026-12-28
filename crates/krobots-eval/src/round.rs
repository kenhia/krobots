//! Rounds and placement points.
//!
//! Ruleset v12 §1 [council]: "**Round result**: sum each team's raw segment
//! scores across the league round. A team gets one placement point for each
//! opponent it outscored and half a point for each it tied. A tie between
//! two teams that both earned no hostile credit gives neither a point. This
//! applies to every team count, including two."
//!
//! **What a round is here, a choice for the council** ([`ROUND`]). §1 also
//! says a league round plays "every assignment of teams to gates", "all N!
//! assignments: 2, 6, 24, 120 segments for 2, 3, 4, 5 teams". That counts
//! as many gates as teams. Crossroads has three gates, so two teams have
//! three gate pairs and six ordered assignments, and §1 does not say which
//! two make the round. This harness takes each gate pair as a round of its
//! own, two segments, which matches §1's count and the design's "Report the
//! pairs separately".

use crate::record::SegmentRecord;
use crate::schedule::SIDES;
use krobots_sim::scoring::{zero, Credit};

/// What makes a two-team round on a field with more than two gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundOf {
    /// Both assignments of one gate pair: two segments.
    GatePair,
}

/// The choice in force.
pub const ROUND: RoundOf = RoundOf::GatePair;

/// Placement points, **in half points** so that they stay whole numbers,
/// for teams with these round totals: raw score and gross hostile credit
/// (`H`), each summed over the round's segments. Scores are compared
/// exactly (ruleset §9.2 v10: "Compare scores and test for zero hostile
/// credit using their exact values").
pub fn placement_half_points(teams: &[(Credit, Credit)]) -> Vec<u64> {
    teams
        .iter()
        .enumerate()
        .map(|(me, (raw, hostile))| {
            teams
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != me)
                .map(|(_, (their_raw, their_hostile))| {
                    if raw > their_raw {
                        2
                    } else if raw < their_raw || (*hostile == zero() && *their_hostile == zero()) {
                        0
                    } else {
                        1
                    }
                })
                .sum()
        })
        .collect()
}

/// One pairing's round on one seed and gate pair: both assignments.
#[derive(Clone, Debug, PartialEq)]
pub struct Round {
    /// Each side's raw score, summed (`H − F − Q + L`).
    pub raw: [Credit; 2],
    /// Each side's combat score, summed (`H − F − Q`).
    pub combat: [Credit; 2],
    /// Each side's gross hostile credit, summed (`H`).
    pub hostile: [Credit; 2],
    /// Each side's placement points, in half points.
    pub half_points: [u64; 2],
}

impl Round {
    /// The round two segments make, or `None` if either failed: a failed
    /// run "supplies no competitive result or placement" (ruleset v11 §8),
    /// so its round has none either.
    pub fn of(segments: [&SegmentRecord; 2]) -> Option<Self> {
        let sum = |f: fn(&crate::record::Score) -> Credit| -> Option<[Credit; 2]> {
            let mut out = [zero(), zero()];
            for s in segments {
                for side in SIDES {
                    out[side] += f(s.teams[side].score.as_ref()?);
                }
            }
            Some(out)
        };
        let raw = sum(|s| s.raw())?;
        let hostile = sum(|s| s.hostile())?;
        let points =
            placement_half_points(&SIDES.map(|side| (raw[side].clone(), hostile[side].clone())));
        Some(Self {
            combat: sum(|s| s.combat())?,
            half_points: [points[0], points[1]],
            raw,
            hostile,
        })
    }

    /// Whether no team earned hostile credit in it.
    pub fn scoreless(&self) -> bool {
        self.hostile.iter().all(|h| *h == zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_sim::scoring::{ratio, whole};

    fn points(teams: &[(Credit, Credit)]) -> Vec<u64> {
        placement_half_points(teams)
    }

    #[test]
    fn outscoring_earns_a_point_and_a_tie_half() {
        assert_eq!(
            points(&[(whole(5), whole(5)), (whole(4), whole(9))]),
            [2, 0]
        );
        assert_eq!(
            points(&[(whole(5), whole(5)), (whole(5), whole(9))]),
            [1, 1]
        );
        // Exact: a third is not 0.333.
        assert_eq!(
            points(&[(ratio(1, 3), whole(1)), (ratio(333, 1000), whole(1))]),
            [2, 0]
        );
    }

    #[test]
    fn a_tie_without_hostile_credit_earns_neither_a_point() {
        assert_eq!(points(&[(zero(), zero()), (zero(), zero())]), [0, 0]);
        // Both must have none: one team's credit cancelled by its own
        // deductions still ties.
        assert_eq!(points(&[(zero(), whole(3)), (zero(), zero())]), [1, 1]);
        // The exception is for ties: outscoring without credit still counts
        // (the other team lost points to its own fire).
        assert_eq!(points(&[(zero(), zero()), (whole(-2), zero())]), [2, 0]);
    }

    #[test]
    fn it_counts_every_opponent() {
        let t = |raw, h| (whole(raw), whole(h));
        assert_eq!(
            points(&[t(9, 9), t(4, 4), t(4, 4), t(0, 0), t(0, 0)]),
            [8, 5, 5, 0, 0]
        );
    }
}
