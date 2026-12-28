//! The summary: what a run's segments say, by comparison and by pairing.
//!
//! - A **comparison** is one team in two variants against one fixed
//!   opponent. For each seed and gate pair, each variant's two-segment round
//!   margin is taken from the changing team's side, and the less coached is
//!   subtracted from the more coached. That difference, one a seed, is what
//!   the interval is over. Pooled figures average the gate pairs within the
//!   seed first, with equal weight.
//! - A **pairing** is two teams' rounds against each other, described.
//!
//! Nothing missing is ever counted as zero. A round with a failed segment
//! has no placement and no margin; a seed counts for a comparison only if
//! both rounds are complete, and for a pooled figure only if every selected
//! gate pair is. What was left out is listed with the reason.

use crate::json::Json;
use crate::output::{header, SeedSource};
use crate::record::{gates, Score, SegmentRecord, TeamRecord};
use crate::round::{NoRound, Round};
use crate::schedule::{Assignment, Comparison, Schedule, SIDES};
use crate::stats::{mean, Estimate};
use crate::variant::Variant;
use krobots_sim::scoring::{ratio, whole, zero, Credit};

/// Every round of a run, checked.
pub struct Report<'a> {
    /// What was played.
    pub schedule: &'a Schedule,
    records: &'a [SegmentRecord],
    /// By pairing, then gate pair, then seed: the round, or what failed.
    rounds: Vec<Result<Round, String>>,
    /// Matched full and opening-only segments whose openings were compared.
    pub openings_checked: usize,
}

/// The gate pairs a figure covers, by their places in the schedule: one, or
/// all of them pooled.
pub type Scope = Vec<usize>;

/// Something left out of a figure, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// The seed.
    pub seed: u64,
    /// The pairing it is missing from.
    pub pairing: usize,
    /// The gate pair.
    pub gates: (u32, u32),
    /// What failed.
    pub why: String,
}

/// One comparison over one scope.
pub struct Compared {
    /// The gate pairs.
    pub scope: Scope,
    /// The difference in round margin (raw score).
    pub margin: Estimate,
    /// The same without survivor bonuses.
    pub combat: Estimate,
    /// The difference in the changing team's placement points a round.
    pub points: Estimate,
    /// The difference in segment margin, one assignment at a time.
    pub by_assignment: [Estimate; 2],
    /// Seeds left out.
    pub missing: Vec<Missing>,
}

/// A tick something first happened, over many segments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event {
    /// Segments it happened in.
    pub seen: u64,
    /// Segments looked at.
    pub of: u64,
    /// Of those seen, how many on tick zero.
    pub at_zero: u64,
    /// The ticks it happened on, added up.
    pub sum: u64,
    /// The earliest.
    pub earliest: Option<u32>,
}

impl Event {
    fn of(ticks: impl Iterator<Item = Option<u32>>) -> Self {
        let mut e = Self::default();
        for t in ticks {
            e.of += 1;
            if let Some(t) = t {
                e.seen += 1;
                e.at_zero += u64::from(t == 0);
                e.sum += u64::from(t);
                e.earliest = Some(e.earliest.map_or(t, |x| x.min(t)));
            }
        }
        e
    }

    /// The mean tick over the segments it happened in.
    pub fn mean(&self) -> Option<Credit> {
        (self.seen > 0).then(|| ratio(self.sum as i64, self.seen as i64))
    }

    fn json(&self) -> Json {
        Json::object([
            ("happened_in", Json::Int(self.seen)),
            ("segments", Json::Int(self.of)),
            ("on_tick_zero", Json::Int(self.at_zero)),
            ("earliest", Json::tick(self.earliest)),
            ("mean_tick", Json::option(self.mean(), |m| Json::credit(&m))),
        ])
    }
}

/// One team's side of a pairing over one scope.
pub struct SideFigures {
    /// Means a round: raw, `H`, `F`, `Q`, `L` and combat score.
    pub means: Option<[Credit; 6]>,
    /// Rounds won, drawn and lost on raw score. A tie is a draw even if it
    /// earned neither team a placement point.
    pub record: [u64; 3],
    /// Placement points, added up.
    pub points: Credit,
    /// Survivor bonuses awarded.
    pub bonuses: u64,
    /// Timing.
    pub first_contact: Event,
    /// See `first_contact`.
    pub first_credit: Event,
    /// See `first_contact`.
    pub eliminated: Event,
    /// Counts by name, added up over the segments.
    pub counts: Counts,
}

/// Counts added up over segments. "Enemy" counts are the other team's own
/// losses, so they include any it inflicted on itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Enemy units stunned.
    pub enemy_stunned: u64,
    /// Those stuns finished: the unit was disabled while down.
    pub enemy_finished: u64,
    /// Enemy units disabled straight from active.
    pub enemy_disabled_from_active: u64,
    /// Its own units stunned.
    pub own_stunned: u64,
    /// Its own units that rebooted.
    pub own_rebooted: u64,
    /// Beams fired.
    pub beams: u64,
    /// Beams that made a valid hit.
    pub beams_valid: u64,
    /// Beams that stopped at a teammate.
    pub beams_fouled: u64,
    /// Beams blocked: an obstacle, a teammate or a tie.
    pub beams_blocked: u64,
    /// Lobs landed.
    pub lobs: u64,
    /// Lobs landed with a valid hit on an enemy.
    pub lobs_on_target: u64,
    /// Valid lob hits on its own units.
    pub lob_friendly_hits: u64,
    /// The engine's coach calls.
    pub coach_calls: u64,
    /// Those that reached the team's own coach.
    pub coach_reached: u64,
    /// Order replacements accepted.
    pub accepted: u64,
    /// Those accepted after tick 0.
    pub accepted_later: u64,
    /// Order replacements refused.
    pub refused: u64,
    /// Controller calls.
    pub controller_calls: u64,
    /// Controller faults.
    pub controller_faults: u64,
}

impl Counts {
    fn add(&mut self, me: &TeamRecord, them: &TeamRecord) {
        let b = &me.beams;
        self.enemy_stunned += them.losses.stunned;
        self.enemy_finished += them.losses.finished;
        self.enemy_disabled_from_active += them.losses.disabled_from_active;
        self.own_stunned += me.losses.stunned;
        self.own_rebooted += me.losses.rebooted;
        self.beams += b.valid + b.invalid + b.miss + b.blocked() + b.edge + b.expired;
        self.beams_valid += b.valid;
        self.beams_fouled += b.foul;
        self.beams_blocked += b.blocked();
        self.lobs += me.lobs_landed;
        self.lobs_on_target += me.lobs_on_target;
        self.lob_friendly_hits += me.lob_friendly_hits;
        self.coach_calls += me.coaching.calls;
        self.coach_reached += me.coaching.reached;
        self.accepted += me.coaching.accepted;
        self.accepted_later += me.coaching.accepted_later;
        self.refused += me.coaching.refused.values().sum::<u64>();
        self.controller_calls += me.controller_calls;
        self.controller_faults += me.controller_faults;
    }

    fn json(&self) -> Json {
        let n = Json::Int;
        let rate = |a, b| Json::object([("n", n(a)), ("of", n(b))]);
        Json::object([
            (
                "enemy_stuns_finished",
                rate(self.enemy_finished, self.enemy_stunned),
            ),
            (
                "enemy_disabled_from_active",
                n(self.enemy_disabled_from_active),
            ),
            (
                "own_stuns_rebooted",
                rate(self.own_rebooted, self.own_stunned),
            ),
            ("beams_with_a_valid_hit", rate(self.beams_valid, self.beams)),
            ("beam_fouls", rate(self.beams_fouled, self.beams)),
            ("beams_blocked", rate(self.beams_blocked, self.beams)),
            ("lobs_on_target", rate(self.lobs_on_target, self.lobs)),
            ("lob_friendly_hits", n(self.lob_friendly_hits)),
            ("coach_calls", n(self.coach_calls)),
            ("coach_calls_reaching_team_coach", n(self.coach_reached)),
            ("replacements_accepted", n(self.accepted)),
            ("replacements_accepted_after_tick_0", n(self.accepted_later)),
            ("replacements_refused", n(self.refused)),
            ("controller_calls", n(self.controller_calls)),
            ("controller_faults", n(self.controller_faults)),
        ])
    }
}

/// One pairing over one scope.
pub struct Described {
    /// The gate pairs.
    pub scope: Scope,
    /// Segments scheduled, played to an official end, and failed.
    pub segments: [u64; 3],
    /// Rounds scheduled, complete, failed, and complete but left out of this
    /// figure because another gate pair's round failed on the same seed.
    pub rounds: [u64; 4],
    /// Rounds counted here in which no team earned hostile credit.
    pub scoreless: u64,
    /// The first team's round margin, one value a seed.
    pub margin: Estimate,
    /// Segment lengths, in ticks.
    pub ticks: Event,
    /// When firing closed.
    pub closed: Event,
    /// The first team's figures and the second's.
    pub sides: [SideFigures; 2],
    /// Seeds left out.
    pub missing: Vec<Missing>,
}

impl<'a> Report<'a> {
    /// Checks and pairs up a run's segments, which must be the schedule's,
    /// in its order. Refuses a run whose experiment did not hold: matched
    /// full and opening-only segments that opened differently.
    pub fn new(schedule: &'a Schedule, records: &'a [SegmentRecord]) -> Result<Self, String> {
        if !records.iter().map(|r| r.job).eq(schedule.jobs()) {
            return Err("the segments are not the schedule's".into());
        }
        let rounds = records
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[a, b]| match Round::of([a, b]) {
                Ok(r) => Ok(Ok(r)),
                Err(NoRound::Failed(why)) => Ok(Err(why)),
                Err(NoRound::Malformed(why)) => Err(format!("not a round: {why}")),
            })
            .collect::<Result<_, _>>()?;
        let mut report = Self {
            schedule,
            records,
            rounds,
            openings_checked: 0,
        };
        report.openings_checked = report.check_openings()?;
        Ok(report)
    }

    /// Full and opening only must open alike, order for order and draw for
    /// draw: it is what makes their difference the later coaching's.
    fn check_openings(&self) -> Result<usize, String> {
        let mut checked = 0;
        let variant = |p: usize, side: usize| self.schedule.pairings[p].teams[side].variant;
        for c in self.schedule.comparisons() {
            if (variant(c.more, c.side), variant(c.less, c.side))
                != (Variant::Full, Variant::OpeningOnly)
            {
                continue;
            }
            for g in 0..self.schedule.gates.len() {
                for s in 0..self.schedule.seeds.len() {
                    for a in 0..2 {
                        let of = |p| &self.records[2 * self.round_at(p, g, s) + a];
                        let (full, opening): (&SegmentRecord, &SegmentRecord) =
                            (of(c.more), of(c.less));
                        // A failed run may have stopped before the opening.
                        if full.failure.is_some() || opening.failure.is_some() {
                            continue;
                        }
                        let coaching = |r: &'a SegmentRecord| &r.teams[c.side].coaching;
                        let (f, o) = (coaching(full), coaching(opening));
                        if full.segment_seed != opening.segment_seed
                            || f.opening() != o.opening()
                            || o.accepted_later + o.refused_later + o.later_draws > 0
                        {
                            return Err(format!(
                                "experiment error: full and opening only did not open alike, or \
                                 opening only went on coaching: {} against {}, {:?}",
                                self.schedule.pairings[c.more].label(),
                                self.schedule.pairings[c.less].label(),
                                full.job
                            ));
                        }
                        checked += 1;
                    }
                }
            }
        }
        Ok(checked)
    }

    fn round_at(&self, pairing: usize, gate_pair: usize, seed: usize) -> usize {
        (pairing * self.schedule.gates.len() + gate_pair) * self.schedule.seeds.len() + seed
    }

    fn round(&self, p: usize, g: usize, s: usize) -> &Result<Round, String> {
        &self.rounds[self.round_at(p, g, s)]
    }

    fn segment(&self, p: usize, g: usize, s: usize, a: Assignment) -> &SegmentRecord {
        &self.records[2 * self.round_at(p, g, s) + usize::from(a == Assignment::Swapped)]
    }

    /// Each gate pair alone, then all pooled if there is more than one.
    pub fn scopes(&self) -> Vec<Scope> {
        let all: Scope = (0..self.schedule.gates.len()).collect();
        let mut out: Vec<Scope> = all.iter().map(|g| vec![*g]).collect();
        if all.len() > 1 {
            out.push(all);
        }
        out
    }

    /// The seeds (by place) complete for all of `pairings` at every gate
    /// pair of `scope`, and what is missing for the others.
    fn complete(&self, pairings: &[usize], scope: &[usize]) -> (Vec<usize>, Vec<Missing>) {
        let mut missing = Vec::new();
        let seeds = (0..self.schedule.seeds.len())
            .filter(|&s| {
                let before = missing.len();
                for &pairing in pairings {
                    for &g in scope {
                        if let Err(why) = self.round(pairing, g, s) {
                            missing.push(Missing {
                                seed: self.schedule.seeds[s],
                                pairing,
                                gates: self.schedule.gates[g],
                                why: why.clone(),
                            });
                        }
                    }
                }
                missing.len() == before
            })
            .collect();
        (seeds, missing)
    }

    /// One comparison over one scope.
    pub fn compare(&self, c: &Comparison, scope: &[usize]) -> Compared {
        let (seeds, missing) = self.complete(&[c.more, c.less], scope);
        // One value a seed: the gate pairs' differences averaged within it.
        let estimate = |value: &dyn Fn(usize, usize, usize) -> Credit| {
            let of_seed = |s: &usize| {
                let differences: Vec<Credit> = scope
                    .iter()
                    .map(|&g| value(c.more, g, *s) - value(c.less, g, *s))
                    .collect();
                mean(&differences).expect("a scope holds a gate pair")
            };
            Estimate::of(&seeds.iter().map(of_seed).collect::<Vec<_>>())
        };
        let round = |p, g, s| self.round(p, g, s).as_ref().expect("a complete seed");
        Compared {
            scope: scope.to_vec(),
            margin: estimate(&|p, g, s| round(p, g, s).margin(c.side)),
            combat: estimate(&|p, g, s| round(p, g, s).combat_margin(c.side)),
            points: estimate(&|p, g, s| round(p, g, s).points(c.side)),
            by_assignment: Assignment::BOTH.map(|a| {
                estimate(&|p, g, s| {
                    let scores = self.segment(p, g, s, a).raw();
                    &scores[c.side] - &scores[1 - c.side]
                })
            }),
            missing,
        }
    }

    /// One pairing over one scope.
    pub fn describe(&self, pairing: usize, scope: &[usize]) -> Described {
        let (seeds, missing) = self.complete(&[pairing], scope);
        let all =
            || (0..self.schedule.seeds.len()).flat_map(|s| scope.iter().map(move |&g| (g, s)));
        let used: Vec<(usize, usize)> = seeds
            .iter()
            .flat_map(|&s| scope.iter().map(move |&g| (g, s)))
            .collect();
        let rounds: Vec<&Round> = used
            .iter()
            .filter_map(|&(g, s)| self.round(pairing, g, s).as_ref().ok())
            .collect();
        let both = |(g, s)| Assignment::BOTH.map(|a| self.segment(pairing, g, s, a));
        let segments: Vec<&SegmentRecord> = used.iter().flat_map(|&x| both(x)).collect();
        let scheduled = all().count() as u64;
        let complete = all()
            .filter(|&(g, s)| self.round(pairing, g, s).is_ok())
            .count() as u64;
        let failed = all()
            .flat_map(both)
            .filter(|r| r.failed().is_some())
            .count() as u64;
        let margin = |s: &usize| {
            let at = |g: &usize| {
                let r = self.round(pairing, *g, *s).as_ref();
                r.expect("a complete seed").margin(0)
            };
            mean(&scope.iter().map(at).collect::<Vec<_>>()).expect("a scope holds a gate pair")
        };
        Described {
            scope: scope.to_vec(),
            segments: [2 * scheduled, 2 * scheduled - failed, failed],
            rounds: [
                scheduled,
                complete,
                scheduled - complete,
                complete - rounds.len() as u64,
            ],
            scoreless: rounds.iter().filter(|r| r.scoreless()).count() as u64,
            margin: Estimate::of(&seeds.iter().map(margin).collect::<Vec<_>>()),
            ticks: Event::of(segments.iter().map(|s| Some(s.ticks))),
            closed: Event::of(segments.iter().map(|s| s.firing_closed)),
            sides: SIDES.map(|side| side_figures(side, &rounds, &segments)),
            missing,
        }
    }

    /// `summary.jsonl`: the run's header, one object a comparison, then one
    /// object a pairing.
    pub fn json_lines(&self, seeds: &SeedSource) -> String {
        let mut out = format!("{}\n", header(self.schedule, seeds));
        for c in self.schedule.comparisons() {
            out.push_str(&format!("{}\n", self.comparison_json(&c)));
        }
        for p in 0..self.schedule.pairings.len() {
            out.push_str(&format!("{}\n", self.pairing_json(p)));
        }
        out
    }

    /// `"1-2"` for one gate pair, `"pooled"` for all.
    pub fn scope_name(&self, scope: &[usize]) -> String {
        match scope {
            [g] => {
                let (a, b) = self.schedule.gates[*g];
                format!("{a}-{b}")
            }
            _ => "pooled".to_string(),
        }
    }

    fn missing_json(&self, missing: &[Missing]) -> Json {
        let line = |m: &Missing| {
            Json::object([
                ("seed", Json::text(m.seed.to_string())),
                ("pairing", Json::Int(m.pairing as u64)),
                ("gates", gates(m.gates)),
                ("why", Json::text(&m.why)),
            ])
        };
        Json::List(missing.iter().map(line).collect())
    }

    fn comparison_json(&self, c: &Comparison) -> Json {
        let entry =
            |p: usize, side: usize| Json::text(self.schedule.pairings[p].teams[side].label());
        let scope = |scope: Scope| {
            let x = self.compare(c, &scope);
            Json::object([
                ("gates", Json::text(self.scope_name(&scope))),
                (
                    "seeds_scheduled",
                    Json::Int(self.schedule.seeds.len() as u64),
                ),
                ("round_margin_difference", estimate_json(&x.margin)),
                ("placement_points_difference", estimate_json(&x.points)),
                ("combat_margin_difference", estimate_json(&x.combat)),
                (
                    "segment_margin_difference",
                    Json::object([
                        (
                            Assignment::Listed.name(),
                            estimate_json(&x.by_assignment[0]),
                        ),
                        (
                            Assignment::Swapped.name(),
                            estimate_json(&x.by_assignment[1]),
                        ),
                    ]),
                ),
                ("excluded", self.missing_json(&x.missing)),
            ])
        };
        Json::object([
            ("record", Json::text("comparison")),
            ("against", Json::text(c.against.name())),
            ("more_coached", entry(c.more, c.side)),
            ("less_coached", entry(c.less, c.side)),
            ("opponent", entry(c.more, 1 - c.side)),
            (
                "changing_entrant",
                Json::text(crate::schedule::entrant(c.side).to_string()),
            ),
            (
                "pairings",
                Json::List(vec![Json::Int(c.more as u64), Json::Int(c.less as u64)]),
            ),
            (
                "figures",
                Json::List(self.scopes().into_iter().map(scope).collect()),
            ),
        ])
    }

    fn pairing_json(&self, p: usize) -> Json {
        let scope = |scope: Scope| {
            let x = self.describe(p, &scope);
            let [scheduled, complete, failed, left_out] = x.rounds.map(Json::Int);
            let [segments, played, failures] = x.segments.map(Json::Int);
            Json::object([
                ("gates", Json::text(self.scope_name(&scope))),
                (
                    "segments",
                    Json::object([
                        ("scheduled", segments),
                        ("completed", played),
                        ("failed", failures),
                    ]),
                ),
                (
                    "rounds",
                    Json::object([
                        ("scheduled", scheduled),
                        ("completed", complete),
                        ("failed", failed),
                        ("completed_but_excluded", left_out),
                    ]),
                ),
                ("scoreless_rounds", Json::Int(x.scoreless)),
                ("round_margin", estimate_json(&x.margin)),
                ("ticks_played", x.ticks.json()),
                ("firing_closed", x.closed.json()),
                ("teams", Json::List(x.sides.iter().map(side_json).collect())),
                ("excluded", self.missing_json(&x.missing)),
            ])
        };
        let by_assignment = self
            .schedule
            .gates
            .iter()
            .enumerate()
            .flat_map(|(g, pair)| {
                Assignment::BOTH.map(|a| {
                    let raw: Vec<[Credit; 2]> = (0..self.schedule.seeds.len())
                        .map(|s| self.segment(p, g, s, a))
                        .filter(|r| r.failed().is_none())
                        .map(|r| r.raw())
                        .collect();
                    let side = |k: usize| raw.iter().map(|r| r[k].clone()).collect::<Vec<_>>();
                    let count = |f: fn(&[Credit; 2]) -> bool| {
                        Json::Int(raw.iter().filter(|r| f(r)).count() as u64)
                    };
                    Json::object([
                        ("gates", gates(*pair)),
                        ("assignment", Json::text(a.name())),
                        ("segments", Json::Int(raw.len() as u64)),
                        (
                            "mean_raw",
                            Json::List(
                                SIDES
                                    .map(|k| Json::option(mean(&side(k)), |m| Json::credit(&m)))
                                    .into(),
                            ),
                        ),
                        ("first_team_ahead", count(|r| r[0] > r[1])),
                        ("level", count(|r| r[0] == r[1])),
                        ("second_team_ahead", count(|r| r[0] < r[1])),
                    ])
                })
            });
        let by_assignment = Json::List(by_assignment.collect());
        Json::object([
            ("record", Json::text("pairing")),
            ("pairing", Json::Int(p as u64)),
            (
                "teams",
                Json::List(
                    self.schedule.pairings[p]
                        .teams
                        .iter()
                        .map(|t| Json::text(t.label()))
                        .collect(),
                ),
            ),
            (
                "figures",
                Json::List(self.scopes().into_iter().map(scope).collect()),
            ),
            ("by_assignment", by_assignment),
        ])
    }
}

fn side_figures(side: usize, rounds: &[&Round], segments: &[&SegmentRecord]) -> SideFigures {
    let mut counts = Counts::default();
    for s in segments {
        counts.add(&s.teams[side], &s.teams[1 - side]);
    }
    let scores: Vec<&Score> = segments
        .iter()
        .filter_map(|s| s.teams[side].score.as_ref())
        .collect();
    let a_round = |f: fn(&Score) -> Credit| {
        let sum = scores.iter().fold(zero(), |a, s| a + f(s));
        sum / whole(rounds.len() as i64)
    };
    let won = |f: fn(&Credit) -> bool| rounds.iter().filter(|r| f(&r.margin(side))).count() as u64;
    let event =
        |f: fn(&TeamRecord) -> Option<u32>| Event::of(segments.iter().map(|s| f(&s.teams[side])));
    SideFigures {
        means: (!rounds.is_empty()).then(|| {
            [
                a_round(|s| s.raw()),
                a_round(|s| s.hostile()),
                a_round(|s| s.0.friendly.clone()),
                a_round(|s| s.0.fouls.clone()),
                a_round(|s| s.0.bonus.clone()),
                a_round(|s| s.combat()),
            ]
        }),
        record: [
            won(|m| *m > zero()),
            won(|m| *m == zero()),
            won(|m| *m < zero()),
        ],
        points: rounds.iter().fold(zero(), |a, r| a + r.points(side)),
        bonuses: segments
            .iter()
            .filter(|s| s.bonus == Some(s.teams[side].gate))
            .count() as u64,
        first_contact: event(|t| t.first_contact),
        first_credit: event(|t| t.first_credit),
        eliminated: event(|t| t.eliminated),
        counts,
    }
}

fn side_json(s: &SideFigures) -> Json {
    let [won, drawn, lost] = s.record.map(Json::Int);
    Json::object([
        (
            "mean_a_round",
            Json::option(s.means.as_ref(), |m| {
                let [raw, h, f, q, l, combat] = [0, 1, 2, 3, 4, 5].map(|k| Json::credit(&m[k]));
                Json::object([
                    ("raw", raw),
                    ("H", h),
                    ("F", f),
                    ("Q", q),
                    ("L", l),
                    ("combat", combat),
                ])
            }),
        ),
        ("rounds_won", won),
        ("rounds_drawn", drawn),
        ("rounds_lost", lost),
        ("placement_points", Json::credit(&s.points)),
        ("survivor_bonuses", Json::Int(s.bonuses)),
        ("first_contact", s.first_contact.json()),
        ("first_hostile_credit", s.first_credit.json()),
        ("eliminated", s.eliminated.json()),
        ("counts", s.counts.json()),
    ])
}

fn estimate_json(e: &Estimate) -> Json {
    Json::object([
        ("seeds", Json::Int(e.n as u64)),
        ("mean", Json::option(e.mean.as_ref(), Json::credit)),
        (
            "interval_95",
            Json::option(e.interval, |ends| Json::List(ends.map(Json::float).into())),
        ),
        ("above_zero", Json::Int(e.above as u64)),
        ("zero", Json::Int(e.equal as u64)),
        ("below_zero", Json::Int(e.below as u64)),
    ])
}

impl SegmentRecord {
    /// Both teams' raw scores in a segment that has them.
    fn raw(&self) -> [Credit; 2] {
        SIDES.map(|side| {
            let score = self.teams[side].score.as_ref();
            score.expect("only complete rounds are asked").raw()
        })
    }
}
