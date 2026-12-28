//! What is kept of a played segment, and its JSON line.
//!
//! Everything here comes from the simulator's own result, metrics and
//! records after the segment is over; nothing is measured by changing play.

use crate::json::Json;
use crate::schedule::{entrant, Job, Schedule, SIDES};
use krobots_run::Status;
use krobots_sim::life::Change;
use krobots_sim::metrics::{BeamTally, StunEnd};
use krobots_sim::orders::OrderOutcome;
use krobots_sim::random::Role;
use krobots_sim::scoring::{zero, Credit, Share, Source, TeamScore};
use krobots_sim::segment::{Segment, Weapon};
use std::collections::{BTreeMap, BTreeSet};

/// A team's score in one segment (ruleset §9.2), exact.
#[derive(Clone, Debug, PartialEq)]
pub struct Score(pub TeamScore);

impl Score {
    /// `H − F − Q + L`.
    pub fn raw(&self) -> Credit {
        self.0.raw()
    }

    /// `H`, gross hostile credit.
    pub fn hostile(&self) -> Credit {
        self.0.gross()
    }

    /// `H − F − Q`: what combat earned, without the survivor bonus.
    pub fn combat(&self) -> Credit {
        self.0.net_of_combat()
    }

    fn json(&self) -> Json {
        let share = |s| Json::credit(&self.0.hostile[&s]);
        Json::object([
            ("raw", Json::credit(&self.raw())),
            ("H", Json::credit(&self.hostile())),
            ("F", Json::credit(&self.0.friendly)),
            ("Q", Json::credit(&self.0.fouls)),
            ("L", Json::credit(&self.0.bonus)),
            ("combat", Json::credit(&self.combat())),
            ("H_hit", share(Share::Hit)),
            ("H_stun", share(Share::Stun)),
            ("H_finish", share(Share::Finish)),
            ("H_cumulative", share(Share::Cumulative)),
        ])
    }
}

/// What happened to a team's own units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    /// Stuns suffered.
    pub stunned: u64,
    /// Stuns that ended in a reboot.
    pub rebooted: u64,
    /// Stuns converted to a disable: the unit was finished while down.
    pub finished: u64,
    /// Units disabled straight from active, never stunned that life.
    pub disabled_from_active: u64,
}

/// A team's coaching in one segment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coaching {
    /// Whether the entry supplied a coach.
    pub coached: bool,
    /// The engine's calls to it.
    pub calls: u64,
    /// Those that reached the team's own coach
    /// ([`crate::variant::Variant::calls_reaching_the_team`]).
    pub reached: u64,
    /// Replacements accepted, all told.
    pub accepted: u64,
    /// Replacements accepted after tick 0.
    pub accepted_later: u64,
    /// Replacements refused after tick 0.
    pub refused_later: u64,
    /// Replacements refused, by reason: the coach's faults.
    pub refused: BTreeMap<String, u64>,
    /// Every tick-0 draw in full (its number, kind and word), as
    /// `krobots-run --records` writes it.
    pub opening_draws: Vec<String>,
    /// Draws after tick 0.
    pub later_draws: u64,
    /// Every tick-0 replacement in full, accepted or refused, as
    /// `krobots-run --records` writes it.
    pub opening_orders: Vec<String>,
}

impl Coaching {
    /// Every tick-0 order and draw: what opening only and full must share.
    pub fn opening(&self) -> (&[String], &[String]) {
        (&self.opening_draws, &self.opening_orders)
    }
}

/// One team in one segment.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamRecord {
    /// Its gate.
    pub gate: u32,
    /// The program's own recorded name and version.
    pub program: Option<String>,
    /// See `program`.
    pub version: Option<String>,
    /// Its score, or `None` for a failed run, which supplies no result.
    pub score: Option<Score>,
    /// The tick it first saw an enemy.
    pub first_contact: Option<u32>,
    /// The tick it first earned hostile credit. Every valid hit on an enemy
    /// earns some (ruleset §9.2: a hit on an active unit pays at once, and a
    /// finishing hit pays the disable bonus), so this is its first hostile
    /// tag.
    pub first_credit: Option<u32>,
    /// The tick it was eliminated.
    pub eliminated: Option<u32>,
    /// Its own units' fates.
    pub losses: Losses,
    /// Its beams, by how each ended.
    pub beams: BeamTally,
    /// Lobs launched.
    pub lobs_launched: u64,
    /// Lobs landed before the end.
    pub lobs_landed: u64,
    /// Landed lobs with at least one valid hit on an enemy.
    pub lobs_on_target: u64,
    /// Valid lob hits on enemies; one lob can make several.
    pub lob_hits: u64,
    /// Valid lob hits on its own units.
    pub lob_friendly_hits: u64,
    /// Its coaching.
    pub coaching: Coaching,
    /// Controller calls, and controller faults.
    pub controller_calls: u64,
    /// See `controller_calls`.
    pub controller_faults: u64,
}

/// How a failed run failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailureRecord {
    /// The gate, program, operation, roster position and tick.
    pub gate: u32,
    /// See `gate`.
    pub program: Option<String>,
    /// See `gate`.
    pub operation: String,
    /// See `gate`.
    pub roster_index: Option<usize>,
    /// See `gate`.
    pub tick: u32,
    /// Whether it was the league's own controller.
    pub league: bool,
    /// The panic message.
    pub message: String,
}

/// One played segment.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentRecord {
    /// What was played.
    pub job: Job,
    /// The seed the competition seed, field and assignment gave.
    pub segment_seed: u64,
    /// What the result is.
    pub status: Status,
    /// The configured limit and the ticks actually played.
    pub tick_limit: u32,
    /// See `tick_limit`.
    pub ticks: u32,
    /// Why it ended, if it did.
    pub ending: Option<String>,
    /// The gates still in contention at the end.
    pub contenders: Vec<u32>,
    /// The gate that took the last-team-standing bonus, if one was awarded.
    /// The award can be worth zero, so `L` alone does not say.
    pub bonus: Option<u32>,
    /// The tick firing closed.
    pub firing_closed: Option<u32>,
    /// The failure, if it failed.
    pub failure: Option<FailureRecord>,
    /// The first team's record and the second's.
    pub teams: [TeamRecord; 2],
    /// The final state hash.
    pub hash: u64,
}

impl SegmentRecord {
    /// The record of `s`, which played `job`.
    pub fn of(schedule: &Schedule, job: &Job, s: &Segment) -> Self {
        let status = Status::of(s);
        Self {
            job: *job,
            segment_seed: s.seed(),
            status,
            tick_limit: s.tick_limit(),
            ticks: s.tick(),
            ending: s.ending().map(|e| format!("{:?}", e.reason)),
            contenders: s.ending().map_or(Vec::new(), |e| e.contenders.clone()),
            bonus: s
                .ending()
                .and_then(|e| e.bonus.as_ref().map(|(gate, _)| *gate)),
            firing_closed: s.firing_closed(),
            failure: s.failure().map(|f| FailureRecord {
                gate: f.gate,
                program: f.program.clone(),
                operation: format!("{:?}", f.operation),
                roster_index: f.roster_index,
                tick: f.tick,
                league: f.league,
                message: f.message.clone(),
            }),
            teams: SIDES.map(|side| team(schedule, job, s, status, side)),
            hash: s.state_hash(),
        }
    }

    /// What failed, if it failed.
    pub fn failed(&self) -> Option<String> {
        let what = match (&self.failure, self.status) {
            (Some(f), _) => format!(
                "{} at gate {} failed in {} on tick {}: {}",
                f.program.as_deref().unwrap_or("a program"),
                f.gate,
                f.operation,
                f.tick,
                f.message
            ),
            (None, Status::Failed) => "failed".to_string(),
            (None, _) => return None,
        };
        Some(format!("{}: {what}", self.job.assignment.name()))
    }

    /// The team at `gate`, by gate and entrant.
    fn at(&self, gate: u32) -> Json {
        let side = SIDES[usize::from(self.teams[1].gate == gate)];
        Json::object([
            ("gate", Json::Int(gate.into())),
            ("entrant", Json::text(entrant(side).to_string())),
        ])
    }

    /// The segment's line. `entries` names the two teams.
    pub fn json(&self, schedule: &Schedule) -> Json {
        let first = |f: fn(&TeamRecord) -> Option<u32>| self.teams.iter().filter_map(f).min();
        let entries = &schedule.pairings[self.job.pairing].teams;
        Json::object([
            ("record", Json::text("segment")),
            ("pairing", Json::Int(self.job.pairing as u64)),
            ("gates", gates(self.job.gates)),
            ("seed", Json::text(self.job.seed.to_string())),
            ("assignment", Json::text(self.job.assignment.name())),
            ("segment_seed", Json::hex(self.segment_seed)),
            ("status", Json::text(self.status.name())),
            ("tick_limit", Json::Int(self.tick_limit.into())),
            ("ticks_played", Json::Int(self.ticks.into())),
            ("ending", Json::option(self.ending.clone(), Json::Text)),
            (
                "contenders",
                Json::option(self.ending.as_ref(), |_| {
                    Json::List(self.contenders.iter().map(|g| self.at(*g)).collect())
                }),
            ),
            ("bonus", Json::option(self.bonus, |g| self.at(g))),
            ("firing_closed", Json::tick(self.firing_closed)),
            ("first_contact", Json::tick(first(|t| t.first_contact))),
            (
                "first_hostile_credit",
                Json::tick(first(|t| t.first_credit)),
            ),
            ("first_elimination", Json::tick(first(|t| t.eliminated))),
            (
                "failure",
                Json::option(self.failure.as_ref(), |f| {
                    Json::object([
                        ("gate", Json::Int(f.gate.into())),
                        ("program", Json::option(f.program.clone(), Json::Text)),
                        ("operation", Json::text(&f.operation)),
                        (
                            "roster_position",
                            Json::option(f.roster_index, |k| Json::Int(k as u64)),
                        ),
                        ("tick", Json::Int(f.tick.into())),
                        ("league", Json::Bool(f.league)),
                        ("message", Json::text(&f.message)),
                    ])
                }),
            ),
            (
                "teams",
                Json::List(
                    SIDES
                        .map(|side| self.teams[side].json(side, &entries[side].label()))
                        .into(),
                ),
            ),
            ("final_state_hash", Json::hex(self.hash)),
        ])
    }
}

/// A gate pair as `"1-2"`.
pub fn gates(pair: (u32, u32)) -> Json {
    Json::text(format!("{}-{}", pair.0, pair.1))
}

fn team(schedule: &Schedule, job: &Job, s: &Segment, status: Status, side: usize) -> TeamRecord {
    let gate = job.assignment.gates(job.gates)[side];
    let summary = s
        .teams()
        .into_iter()
        .find(|t| t.gate == gate)
        .expect("both teams are in the segment");
    let variant = schedule.pairings[job.pairing].teams[side].variant;
    let tally = &s.metrics().teams[&gate];
    let stuns: Vec<_> = s
        .metrics()
        .stuns
        .iter()
        .filter(|x| x.gate == gate)
        .collect();
    let ended =
        |f: fn(StunEnd) -> bool| stuns.iter().filter(|x| x.end.is_some_and(f)).count() as u64;
    let from_active = Change::Disabled { from_active: true };
    let lob_hits = |friendly: bool| {
        s.hits().iter().filter(move |h| {
            h.weapon == Weapon::Lob
                && h.valid
                && h.firer_gate == gate
                && (h.target_gate == gate) == friendly
        })
    };
    let on_target: BTreeSet<Source> = lob_hits(false).map(|h| h.source()).collect();
    let orders = || s.order_records().iter().filter(|r| r.gate == gate);
    let later = |accepted: bool| {
        orders()
            .filter(|r| r.tick > 0 && (r.outcome == OrderOutcome::Accepted) == accepted)
            .count() as u64
    };
    let draws: Vec<_> = s
        .draws()
        .into_iter()
        .filter(|d| d.entrant == entrant(side) && d.role == Role::Coach)
        .collect();
    let units: Vec<_> = s.units().into_iter().filter(|u| u.gate == gate).collect();
    TeamRecord {
        gate,
        program: summary.program,
        version: summary.version,
        score: (status != Status::Failed)
            .then(|| s.scores().into_iter().find(|x| x.gate == gate).map(Score))
            .flatten(),
        first_contact: tally.first_contact,
        first_credit: tally.tags_inflicted.map(|(first, _)| first),
        eliminated: tally.eliminated_on,
        losses: Losses {
            stunned: stuns.len() as u64,
            rebooted: ended(|e| matches!(e, StunEnd::Rebooted(_))),
            finished: ended(|e| matches!(e, StunEnd::Disabled(_))),
            disabled_from_active: s
                .events()
                .iter()
                .filter(|e| e.gate == gate && e.change == from_active)
                .count() as u64,
        },
        beams: tally.beams.clone(),
        lobs_launched: tally.lobs_launched,
        lobs_landed: tally.lobs_landed,
        lobs_on_target: on_target.len() as u64,
        lob_hits: lob_hits(false).count() as u64,
        lob_friendly_hits: lob_hits(true).count() as u64,
        coaching: Coaching {
            coached: summary.coached,
            calls: summary.coach_calls,
            reached: variant.calls_reaching_the_team(summary.coach_calls),
            accepted: summary.orders_accepted,
            accepted_later: later(true),
            refused_later: later(false),
            refused: summary
                .coach_faults
                .iter()
                .map(|(why, n)| (format!("{why:?}"), *n))
                .collect(),
            opening_draws: draws
                .iter()
                .filter(|d| d.tick == 0)
                .map(krobots_run::records::draw_line)
                .collect(),
            later_draws: draws.iter().filter(|d| d.tick > 0).count() as u64,
            opening_orders: orders()
                .filter(|r| r.tick == 0)
                .map(krobots_run::records::order_line)
                .collect(),
        },
        controller_calls: units.iter().map(|u| u.controller_calls).sum(),
        controller_faults: units.iter().map(|u| u.command_faults).sum(),
    }
}

impl TeamRecord {
    fn json(&self, side: usize, entry: &str) -> Json {
        let c = &self.coaching;
        let b = &self.beams;
        let n = Json::Int;
        let raw = |v: &[String]| Json::List(v.iter().cloned().map(Json::Raw).collect());
        Json::object([
            ("entry", Json::text(entry)),
            ("entrant", Json::text(entrant(side).to_string())),
            ("gate", n(self.gate.into())),
            ("program", Json::option(self.program.clone(), Json::Text)),
            ("version", Json::option(self.version.clone(), Json::Text)),
            ("score", Json::option(self.score.as_ref(), |s| s.json())),
            (
                "scoreless",
                Json::option(self.score.as_ref(), |s| Json::Bool(s.hostile() == zero())),
            ),
            ("first_contact", Json::tick(self.first_contact)),
            ("first_hostile_credit", Json::tick(self.first_credit)),
            ("eliminated", Json::tick(self.eliminated)),
            (
                "own_units",
                Json::object([
                    ("stunned", n(self.losses.stunned)),
                    ("rebooted", n(self.losses.rebooted)),
                    ("disabled_while_stunned", n(self.losses.finished)),
                    ("disabled_from_active", n(self.losses.disabled_from_active)),
                ]),
            ),
            (
                "beams",
                Json::object([
                    ("valid", n(b.valid)),
                    ("grace_invalid", n(b.invalid)),
                    ("missed", n(b.miss)),
                    ("blocked", n(b.blocked())),
                    ("blocked_by_obstacle", n(b.obstacle)),
                    ("fouls", n(b.foul)),
                    ("ties", n(b.tie)),
                    ("edge", n(b.edge)),
                    ("expired", n(b.expired)),
                ]),
            ),
            (
                "lobs",
                Json::object([
                    ("launched", n(self.lobs_launched)),
                    ("landed", n(self.lobs_landed)),
                    ("on_target", n(self.lobs_on_target)),
                    ("hostile_hits", n(self.lob_hits)),
                    ("friendly_hits", n(self.lob_friendly_hits)),
                ]),
            ),
            (
                "coach",
                Json::object([
                    ("present", Json::Bool(c.coached)),
                    ("calls", n(c.calls)),
                    ("calls_reaching_team_coach", n(c.reached)),
                    ("replacements_accepted", n(c.accepted)),
                    ("replacements_accepted_after_tick_0", n(c.accepted_later)),
                    ("replacements_refused_after_tick_0", n(c.refused_later)),
                    (
                        "refused",
                        Json::Object(c.refused.iter().map(|(k, v)| (k.clone(), n(*v))).collect()),
                    ),
                    ("opening_draws", raw(&c.opening_draws)),
                    ("draws_after_tick_0", n(c.later_draws)),
                    ("opening_orders", raw(&c.opening_orders)),
                ]),
            ),
            ("controller_calls", n(self.controller_calls)),
            ("controller_faults", n(self.controller_faults)),
        ])
    }
}
