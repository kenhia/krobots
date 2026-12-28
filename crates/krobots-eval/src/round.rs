//! Rounds and placement points.
//!
//! Ruleset v12 §1 [council]: "**Round result**: sum each team's raw segment
//! scores across the league round. A team gets one placement point for each
//! opponent it outscored and half a point for each it tied. A tie between
//! two teams that both earned no hostile credit gives neither a point. This
//! applies to every team count, including two."
//!
//! **What a round is here** (council, sprint 011 checkpoint 1; ruleset §1,
//! "v12 [council]"): "For two-team evaluation, each selected pair of gates
//! may be treated as a separate experimental round of two segments. Report
//! the gate pairs separately. A pooled experimental figure gives each
//! selected pair equal weight and is labelled as such." Placement points are
//! worked out for each round, before any pooling.

use crate::record::{Score, SegmentRecord};
use crate::schedule::SIDES;
use krobots_run::Status;
use krobots_sim::scoring::{ratio, zero, Credit};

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

/// Why two segments make no round.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoRound {
    /// At least one failed. A failed run "supplies no competitive result or
    /// placement" (ruleset v11 §8), so its round has none either. Says what
    /// failed.
    Failed(String),
    /// They are not the two assignments of one round, or not official: a
    /// mistake in the harness, never a result.
    Malformed(String),
}

impl Round {
    /// The round two segments make: two official results of the same
    /// pairing, competition seed, gate pair and configured limit, one of
    /// each assignment.
    pub fn of(segments: [&SegmentRecord; 2]) -> Result<Self, NoRound> {
        let [a, b] = segments;
        let malformed =
            |why: &str| NoRound::Malformed(format!("{why}: {:?} and {:?}", a.job, b.job));
        if (a.job.pairing, a.job.seed, a.job.gates) != (b.job.pairing, b.job.seed, b.job.gates) {
            return Err(malformed("segments of different rounds"));
        }
        if a.job.assignment == b.job.assignment {
            return Err(malformed("the same assignment twice"));
        }
        if a.tick_limit != b.tick_limit {
            return Err(malformed("different tick limits"));
        }
        let failed: Vec<String> = segments.iter().filter_map(|s| s.failed()).collect();
        if !failed.is_empty() {
            return Err(NoRound::Failed(failed.join("; ")));
        }
        if segments.iter().any(|s| s.status != Status::Official) {
            return Err(malformed("a result that is not official"));
        }
        let score = |s: &SegmentRecord, side: usize| -> Result<Score, NoRound> {
            s.teams[side]
                .score
                .clone()
                .ok_or_else(|| malformed("an official result without a score"))
        };
        let mut raw = [zero(), zero()];
        let mut combat = [zero(), zero()];
        let mut hostile = [zero(), zero()];
        for s in segments {
            for side in SIDES {
                let score = score(s, side)?;
                raw[side] += score.raw();
                combat[side] += score.combat();
                hostile[side] += score.hostile();
            }
        }
        let points =
            placement_half_points(&SIDES.map(|side| (raw[side].clone(), hostile[side].clone())));
        Ok(Self {
            raw,
            combat,
            hostile,
            half_points: [points[0], points[1]],
        })
    }

    /// `side`'s raw score less its opponent's.
    pub fn margin(&self, side: usize) -> Credit {
        &self.raw[side] - &self.raw[1 - side]
    }

    /// `side`'s combat score less its opponent's: the margin without
    /// survivor bonuses.
    pub fn combat_margin(&self, side: usize) -> Credit {
        &self.combat[side] - &self.combat[1 - side]
    }

    /// `side`'s placement points.
    pub fn points(&self, side: usize) -> Credit {
        ratio(self.half_points[side] as i64, 2)
    }

    /// Whether no team earned hostile credit in it.
    pub fn scoreless(&self) -> bool {
        self.hostile.iter().all(|h| *h == zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::{Assignment, Entry, Schedule};
    use krobots_sim::scoring::{whole, Share};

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

    /// Both assignments of one short round, as played: scoreless.
    fn played() -> [SegmentRecord; 2] {
        let e = |s: &str| Entry::parse(s).unwrap();
        let s = Schedule::new(
            &[e("wanderer@Balanced")],
            &[e("wanderer@Scout net")],
            vec![(1, 2)],
            vec![4],
            Some(10),
        )
        .unwrap();
        let jobs = s.jobs();
        [&jobs[0], &jobs[1]].map(|j| crate::play::play_job(&s, j))
    }

    fn give(s: &mut SegmentRecord, side: usize, hostile: i64, friendly: i64, bonus: i64) {
        let score = &mut s.teams[side].score.as_mut().expect("a score").0;
        score.hostile.insert(Share::Hit, whole(hostile));
        score.friendly = whole(friendly);
        score.bonus = whole(bonus);
    }

    #[test]
    fn a_round_sums_both_assignments_before_it_places() {
        let [a, mut b] = played();
        let r = Round::of([&a, &b]).unwrap();
        assert!(r.scoreless());
        assert_eq!((r.margin(0), r.half_points), (zero(), [0, 0]));
        // The first assignment stays scoreless; the second earns credit, and
        // ties on raw score. One team has credit, so it is an ordinary tie.
        give(&mut b, 0, 30, 30, 0);
        let r = Round::of([&a, &b]).unwrap();
        assert!(!r.scoreless());
        assert_eq!((r.margin(0), r.half_points), (zero(), [1, 1]));
        // Different halves, one sum: 30 - 30 against 10 + 5.
        let mut a = a;
        give(&mut a, 1, 10, 0, 5);
        let r = Round::of([&a, &b]).unwrap();
        assert_eq!(r.raw, [zero(), whole(15)]);
        assert_eq!(r.hostile, [whole(30), whole(10)]);
        assert_eq!((r.margin(1), r.combat_margin(1)), (whole(15), whole(10)));
        assert_eq!((r.points(0), r.points(1)), (zero(), whole(1)));
        // Either order of the two.
        assert_eq!(Round::of([&b, &a]), Ok(r));
    }

    #[test]
    fn only_the_two_assignments_of_one_official_round_make_one() {
        let [a, b] = played();
        let malformed = |a: &SegmentRecord, b: &SegmentRecord| match Round::of([a, b]) {
            Err(NoRound::Malformed(why)) => why,
            other => panic!("{other:?}"),
        };
        assert!(malformed(&a, &a).contains("same assignment"));
        let change = |f: fn(&mut SegmentRecord)| {
            let mut x = b.clone();
            f(&mut x);
            x
        };
        for x in [
            change(|s| s.job.seed += 1),
            change(|s| s.job.pairing += 1),
            change(|s| s.job.gates = (1, 3)),
        ] {
            assert!(malformed(&a, &x).contains("different rounds"));
        }
        assert!(malformed(&a, &change(|s| s.tick_limit += 1)).contains("tick limits"));
        for status in [Status::Unfinished, Status::Diagnostic, Status::Unscored] {
            let mut x = b.clone();
            x.status = status;
            assert!(malformed(&a, &x).contains("not official"));
        }
        assert!(malformed(&a, &change(|s| s.teams[1].score = None)).contains("without a score"));
        assert_eq!(b.job.assignment, Assignment::Swapped);
    }

    #[test]
    fn a_failed_segment_leaves_its_round_without_a_result() {
        let [a, mut b] = played();
        b.status = Status::Failed;
        b.failure = Some(crate::record::FailureRecord {
            gate: 2,
            program: Some("wanderer".into()),
            operation: "Command".into(),
            roster_index: Some(3),
            tick: 7,
            league: false,
            message: "lost".into(),
        });
        assert_eq!(
            Round::of([&a, &b]),
            Err(NoRound::Failed(
                "swapped: wanderer at gate 2 failed in Command on tick 7: lost".into()
            ))
        );
        // A failure in the wrong place is still the wrong place.
        b.job.seed += 1;
        assert!(matches!(Round::of([&a, &b]), Err(NoRound::Malformed(_))));
    }
}
