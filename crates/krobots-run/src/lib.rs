//! Headless segments (ruleset §10.3: "Runs headless, far faster than real
//! time").
//!
//! The teams themselves live in `krobots-teams`; a [`Match`] names each
//! team's program from that crate's registry ([`Program`]). The test teams
//! the replay tests play, Wanderer and Hunter, are described there, in
//! `crates/krobots-teams/src/internal/`.
//!
//! [`report`] is the result record ruleset §10.3 asks for: the score, how
//! the segment ended and the tallies. Every result says `compute:
//! unmetered` (ref-9 §6, the pre-league exception); a segment with scripted
//! hits also says `score: unscored` (S12).
//!
//! [`demo_hits`] is a fixed script of hits that exercises the unit life
//! cycle (stun, grace, reboot, disable) in a whole segment;
//! `krobots-run --scripted-hits` plays it, with every team holding fire.

// Results are the same on every machine: the standard library's sines and
// their relatives are not, so `krobots_api::maths` replaces them (clippy.toml
// has the list). `forbid`, so that no `#[allow]` further in can lift it.
#![forbid(clippy::disallowed_methods)]

pub mod league;
pub mod records;

use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::field::Field;
use krobots_sim::metrics::BeamTally;
use krobots_sim::orders::OrderOutcome;
use krobots_sim::random::RANDOM_SERVICE_VERSION;
use krobots_sim::roster::Roster;
use krobots_sim::scoring::{show, zero, Credit, Share, TeamScore};
use krobots_sim::segment::{ScriptedHit, Segment, SetupError, TeamEntry, Weapon};
use krobots_sim::unit::{Rules, UnitKind};
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};
use krobots_teams::Program;

/// The build this binary was compiled from (see `build.rs`).
pub const BUILD: &str = env!("KROBOTS_BUILD");

/// One headless segment's setup.
#[derive(Clone, Debug)]
pub struct Match {
    /// Competition seed.
    pub seed: u64,
    /// `(entrant identity, gate number, roster)` per team.
    pub teams: Vec<(u64, u32, Roster)>,
    /// Scripted hits (see [`ScriptedHit`]); empty for an ordinary segment.
    pub hits: Vec<ScriptedHit>,
    /// Every team holds fire (the scripted demonstration does; it plays
    /// every team as a Wanderer).
    pub hold_fire: bool,
    /// Each team's program, in the order of `teams`; a team without one
    /// plays Wanderer.
    pub programs: Vec<Program>,
    /// A shorter segment than the configuration's, for fixtures (see
    /// [`check_ticks`]). Recorded in the result as an override.
    pub ticks: Option<u32>,
    /// Play it as a diagnostic run ([`Segment::diagnostic`]): entirely
    /// unarmed rosters are admitted, and the result is never official
    /// (ruleset v12 §3.1). Otherwise every entry is admitted competitively
    /// and needs an armed unit.
    pub diagnostic: bool,
}

/// What a result is, derived from the segment alone, in order of
/// precedence (ruleset v11 §8, v12 §3.1, S12): a failed run supplies no
/// result; a diagnostic run and one with scripted hits are non-competitive;
/// a run that has not ended is provisional; otherwise it is official.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A program failed (ruleset v11 §8, T15).
    Failed,
    /// Set up through the diagnostic path.
    Diagnostic,
    /// Scripted hits were added (S12).
    Unscored,
    /// Not ended yet.
    Unfinished,
    /// A completed competitive segment.
    Official,
}

impl Status {
    /// The status of `s`.
    pub fn of(s: &Segment) -> Self {
        if s.failure().is_some() {
            Status::Failed
        } else if s.is_diagnostic() {
            Status::Diagnostic
        } else if !s.scored() {
            Status::Unscored
        } else if s.ending().is_none() {
            Status::Unfinished
        } else {
            Status::Official
        }
    }

    /// Its name in the result log.
    pub fn name(self) -> &'static str {
        match self {
            Status::Failed => "failed",
            Status::Diagnostic => "diagnostic",
            Status::Unscored => "unscored",
            Status::Unfinished => "unfinished",
            Status::Official => "official",
        }
    }

    /// The report's `score:` line.
    pub fn score_line(self) -> &'static str {
        match self {
            Status::Failed => "none (a failed run supplies no result)",
            Status::Diagnostic => "diagnostic (non-competitive: no official result)",
            Status::Unscored => "unscored (scripted hits: a non-competitive simulation)",
            Status::Unfinished => "unfinished (no result until the segment ends)",
            Status::Official => "official",
        }
    }
}

/// Whether `n` is an allowed `--ticks`: the override exists for shorter
/// fixtures, so it must be positive (ruleset v10 §10.3 [council]: "A
/// segment must have a positive configured tick limit") and no longer than
/// the reference configuration's segment.
pub fn check_ticks(n: u32) -> Result<(), String> {
    let max = Rules::ref9().params.segment_ticks;
    if n == 0 || n > max {
        return Err(format!(
            "--ticks: {n} is outside 1 to {max} (the override is for shorter fixtures)"
        ));
    }
    Ok(())
}

/// The scripted life-cycle demonstration for Balanced at gate 1 against
/// Scout net at gate 2 (every unit is out of protection by tick 106):
///
/// - gate 1's Heavy (roster 10, 9 IP) is stunned on tick 200, hit in grace
///   on 230 (nothing happens) and finished on 260, the first tick after
///   grace;
/// - gate 2's unit 12 (a minimum armed unit) is stunned on 300, reboots on
///   450 and, with no reboot left, is disabled straight from active on 500;
/// - gate 1's Trooper (roster 4) loses one IP on 300;
/// - on tick 1000 both teams lose a unit at once (gate 1's skirmisher 5,
///   gate 2's scout 0); both reboot on 1150; the skirmisher is disabled from
///   active on 1200.
///
/// The script names roster positions, so it only means anything for
/// [`DEMO_ROSTERS`]; [`demo_hits_for`] refuses any other pairing.
pub fn demo_hits() -> Vec<ScriptedHit> {
    let hit = |tick, gate, roster_index, power| ScriptedHit {
        tick,
        gate,
        roster_index,
        power,
    };
    vec![
        hit(200, 1, 10, 99),
        hit(230, 1, 10, 1),
        hit(260, 1, 10, 1),
        hit(300, 2, 12, 99),
        hit(500, 2, 12, 99),
        hit(300, 1, 4, 1),
        hit(1000, 1, 5, 99),
        hit(1000, 2, 0, 99),
        hit(1200, 1, 5, 99),
    ]
}

/// The reference rosters [`demo_hits`] is written for: gate 1, gate 2.
pub const DEMO_ROSTERS: (&str, &str) = ("Balanced", "Scout net");

/// [`demo_hits`], if gate 1 and gate 2 hold [`DEMO_ROSTERS`]; otherwise an
/// explanation (the engine's [`Segment::script_hits`] still takes any
/// script for any roster).
pub fn demo_hits_for(gate1: &str, gate2: &str) -> Result<Vec<ScriptedHit>, String> {
    let (want1, want2) = DEMO_ROSTERS;
    if (gate1, gate2) == DEMO_ROSTERS {
        Ok(demo_hits())
    } else {
        Err(format!(
            "--scripted-hits plays a script written for {want1} at gate 1 and {want2} at \
             gate 2 (it names their roster positions); got {gate1} and {gate2}"
        ))
    }
}

/// How a run is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shuffle {
    /// List the teams in reverse order.
    pub reverse_teams: bool,
    /// Reorder the engine's units by this key before every tick.
    pub unit_key: Option<u64>,
    /// Reverse the field's gate array (same gates, same numbers).
    pub reverse_gates: bool,
    /// Reverse the field's obstacle array (same obstacles, same numbers).
    pub reverse_obstacles: bool,
}

/// Sets a Crossroads segment up, each team playing its program.
pub fn setup(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    setup_on(m, shuffle, Field::crossroads())
}

fn setup_on(m: &Match, shuffle: Shuffle, field: Field) -> Result<Segment, SetupError> {
    let mut entries: Vec<TeamEntry> = m
        .teams
        .iter()
        .enumerate()
        .map(|(n, (entrant, gate, roster))| {
            let program = if m.hold_fire {
                Program::Wanderer
            } else {
                m.programs.get(n).copied().unwrap_or(Program::Wanderer)
            };
            TeamEntry {
                entrant: *entrant,
                gate: *gate,
                roster: roster.clone(),
                program: program.build(m.hold_fire),
            }
        })
        .collect();
    if shuffle.reverse_teams {
        entries.reverse();
    }
    let mut s = setup_entries_on(entries, m.seed, m.ticks, m.diagnostic, shuffle, field)?;
    s.script_hits(m.hits.iter().copied());
    Ok(s)
}

/// Sets a Crossroads segment up for entries already built: the path a
/// [`Match`] and the evaluation harness (`krobots-eval`, which fields
/// programs that are not in the registry) share. The entries are taken as
/// listed; of `shuffle` only the field's part applies here.
pub fn setup_entries(
    entries: Vec<TeamEntry>,
    seed: u64,
    ticks: Option<u32>,
    diagnostic: bool,
    shuffle: Shuffle,
) -> Result<Segment, SetupError> {
    setup_entries_on(
        entries,
        seed,
        ticks,
        diagnostic,
        shuffle,
        Field::crossroads(),
    )
}

fn setup_entries_on(
    entries: Vec<TeamEntry>,
    seed: u64,
    ticks: Option<u32>,
    diagnostic: bool,
    shuffle: Shuffle,
    mut field: Field,
) -> Result<Segment, SetupError> {
    if shuffle.reverse_gates {
        field.gates.reverse();
    }
    if shuffle.reverse_obstacles {
        field.obstacles.reverse();
    }
    let mut rules = Rules::ref9();
    if let Some(n) = ticks {
        rules.params.segment_ticks = n;
    }
    if diagnostic {
        Segment::diagnostic(rules, field, entries, seed)
    } else {
        Segment::new(rules, field, entries, seed)
    }
}

/// Plays a segment to the end.
pub fn play(m: &Match, shuffle: Shuffle) -> Result<Segment, SetupError> {
    play_on(m, shuffle, Field::crossroads())
}

fn play_on(m: &Match, shuffle: Shuffle, field: Field) -> Result<Segment, SetupError> {
    let mut s = setup_on(m, shuffle, field)?;
    while !s.finished() {
        if let Some(key) = shuffle.unit_key {
            s.permute_units(key ^ u64::from(s.tick()));
        }
        s.step();
    }
    Ok(s)
}

/// Each team summary, by gate, with its entry in the match.
fn sorted_teams<'a>(
    m: &'a Match,
    s: &Segment,
) -> Vec<(krobots_sim::segment::TeamSummary, &'a (u64, u32, Roster))> {
    s.teams()
        .into_iter()
        .filter_map(|t| m.teams.iter().find(|x| x.1 == t.gate).map(|x| (t, x)))
        .collect()
}

/// Whether the survivor at `gate` loses on points, and whether it ties for
/// the highest score; never both (ruleset v10 §9.5 [council]).
pub fn survivor_standing(scores: &[TeamScore], gate: u32) -> (bool, bool) {
    let Some(mine) = scores.iter().find(|x| x.gate == gate).map(|x| x.raw()) else {
        return (false, false);
    };
    let others = || scores.iter().filter(|x| x.gate != gate).map(|x| x.raw());
    let beaten = others().any(|r| r > mine);
    let tied = !beaten && others().any(|r| r == mine);
    (beaten, tied)
}

/// The result record for a played segment (ruleset §10.3, S20): build,
/// rules and configuration versions, field, seeds, the compute label, each
/// team's entrant, roster, prices and program, how the segment ended, the
/// score, the tallies and metrics, and the final-state hash.
pub fn report(m: &Match, shuffle: Shuffle, s: &Segment) -> String {
    report_with(m, shuffle, s, None)
}

/// [`report`], naming the file the result log ([`records::records`]) was
/// written to, if it was.
pub fn report_with(m: &Match, shuffle: Shuffle, s: &Segment, records: Option<&str>) -> String {
    let mut out = String::new();
    let mut line = |l: String| {
        out.push_str(&l);
        out.push('\n');
    };
    line(format!("build: {BUILD}"));
    line(format!(
        "rules: {RULES_VERSION}, configuration: {CONFIG_VERSION}"
    ));
    // ref-11 §8.1: the scout controller's "version is recorded with every
    // result".
    line(format!("scout controller: {SCOUT_CONTROLLER_VERSION}"));
    // Ruleset v12 §10.3 [council]: "Each result records the version of the
    // shared numerical implementation."
    line(format!("maths: {MATHS_VERSION}"));
    // Ruleset v10 §10.3 [council]: "Record the configured segment tick
    // limit separately from the number of ticks actually played. Record any
    // override of a named configuration needed to reproduce the segment."
    let named = Rules::ref9().params.segment_ticks;
    line(format!(
        "segment tick limit: {}{}",
        s.tick_limit(),
        if s.tick_limit() == named {
            format!(" ({CONFIG_VERSION})")
        } else {
            format!(" (override of {CONFIG_VERSION}'s {named})")
        }
    ));
    line("compute: unmetered".to_string());
    // Ruleset v11 §10.3 [agreed]: "Record the random-service version".
    line(format!("random service: {RANDOM_SERVICE_VERSION}"));
    line(format!("field: {}", s.field().name));
    line(format!("competition seed: {}", m.seed));
    line(format!("segment seed: {:#018x}", s.seed()));
    line(format!("shuffle: {shuffle:?}"));
    line(format!(
        "scripted hits: {}{}",
        m.hits.len(),
        if m.hold_fire { ", fire held" } else { "" }
    ));
    line(format!("score: {}", Status::of(s).score_line()));
    // Ruleset v11 §8, T15 [agreed]: "Record the failure and, where
    // available, the program, operation, roster position and tick".
    if let Some(f) = s.failure() {
        // Ruleset v12 §8 [council]: a fixed scout controller failure "is a
        // league failure and incurs no team fault or penalty".
        line(format!(
            "FAILED RUN{}: gate {} program {} failed in {:?}{} on tick {}: {}",
            if f.league {
                " (league failure: no team fault)"
            } else {
                ""
            },
            f.gate,
            f.program.as_deref().unwrap_or("(unidentified)"),
            f.operation,
            f.roster_index
                .map_or(String::new(), |k| format!(" (roster position {k})")),
            f.tick,
            f.message
        ));
    }
    let budget = Rules::ref9().params.team_budget;
    for (t, (_, _, roster)) in sorted_teams(m, s) {
        line(format!(
            "gate {}: entrant {}, roster {:?} ({} units, {} deployed), program {} v{}; picture: {} contacts, {} blocks, {} gates, {} pads, {} firing reveals, {} hit reports, {} broadcasts",
            t.gate, t.entrant, t.roster, t.roster_units, t.deployed,
            t.program.as_deref().unwrap_or("(unidentified)"),
            t.version.as_deref().unwrap_or("?"),
            t.contacts, t.blocks, t.gates, t.pads, t.reveals, t.hit_reports, t.broadcasts
        ));
        // Ruleset v11 §10.3: coach faults reported apart from controller
        // faults, by refusal reason, and the absence of a coach named.
        line(if t.coached {
            format!(
                "  coach: {} calls, {} replacements accepted, faults {:?}",
                t.coach_calls, t.orders_accepted, t.coach_faults
            )
        } else {
            "  coach: none".to_string()
        });
        let built = Rules::ref9().build_roster(roster);
        if let Ok(built) = built {
            let total: u32 = built.units.iter().map(|u| u.price).sum();
            let standard: u32 = built
                .units
                .iter()
                .filter(|u| matches!(u.kind, UnitKind::Scout | UnitKind::Trooper))
                .map(|u| u.price)
                .sum();
            let designs: Vec<String> = built
                .units
                .iter()
                .map(|u| format!("{} {}", u.name, u.price))
                .collect();
            line(format!(
                "  roster: {}; spent {total} of {budget} (unused {}), standard units {standard}",
                designs.join(", "),
                budget.saturating_sub(total)
            ));
        }
    }
    match s.ending() {
        Some(e) => line(format!(
            "ending: {:?} after tick {} ({} ticks played); firing closed: {}; contenders: {:?}; bonus: {}",
            e.reason,
            e.last_tick,
            s.tick(),
            s.firing_closed().map_or("no".to_string(), |t| format!("tick {t}")),
            e.contenders,
            e.bonus
                .as_ref()
                .map_or("none".to_string(), |(g, c)| format!("gate {g}, {}", show(c, 3)))
        )),
        None => line(format!("ending: not ended ({} ticks played)", s.tick())),
    }
    for sc in s.scores() {
        let h = |k: Share| show(&sc.hostile[&k], 3);
        line(format!(
            "score gate {}: raw {} = H {} (hit {}, stun {}, finish {}, cumulative {}) - F {} - Q {} + L {}",
            sc.gate,
            show(&sc.raw(), 3),
            show(&sc.gross(), 3),
            h(Share::Hit),
            h(Share::Stun),
            h(Share::Finish),
            h(Share::Cumulative),
            show(&sc.friendly, 3),
            show(&sc.fouls, 3),
            show(&sc.bonus, 3)
        ));
    }
    let metrics = s.metrics();
    let tick = |t: Option<u32>| t.map_or("-".to_string(), |t| t.to_string());
    let span = |t: Option<(u32, u32)>| t.map_or("-".to_string(), |(a, b)| format!("{a}..{b}"));
    for (gate, t) in &metrics.teams {
        let b: &BeamTally = &t.beams;
        let refusals: Vec<String> = t
            .refusals
            .iter()
            .map(|(r, n)| format!("{r:?} {n}"))
            .collect();
        line(format!(
            "tally gate {gate}: {} requests (refused: {}); beams: {} valid, {} grace-invalid, {} missed, {} blocked ({} obstacle, {} friendly, {} tie), {} edge, {} expired; lobs: {} launched, {} landed, {} with a valid hit, {} valid hits, {} invalid; {} hostile tags, {} friendly hits, {} hits received; IP removed {}",
            t.requests,
            if refusals.is_empty() { "none".to_string() } else { refusals.join(", ") },
            b.valid, b.invalid, b.miss, b.blocked(), b.obstacle, b.foul, b.tie, b.edge, b.expired,
            t.lobs_launched, t.lobs_landed, t.lobs_with_valid_hit, t.lob_valid_hits, t.lob_invalid_hits,
            t.hostile_hits, t.friendly_hits, t.hits_received, show(&t.ip_removed, 3)
        ));
        let weapon = |w: Weapon| {
            t.by_weapon.get(&w).map_or("0".to_string(), |c| {
                format!(
                    "{} hostile, {} friendly, {} fouls",
                    show(&c.hostile, 3),
                    show(&c.friendly, 3),
                    show(&c.fouls, 3)
                )
            })
        };
        line(format!(
            "  first contact {}, tags inflicted {}, received {}, eliminated {}; credit by beam: {}; by lob: {}; no current contact at aim: {} lobs ({} stale only, {} with a current contact), {} valid hostile hits, {} hostile credit, {} friendly deductions",
            tick(t.first_contact),
            span(t.tags_inflicted),
            span(t.tags_received),
            tick(t.eliminated_on),
            weapon(Weapon::Beam),
            weapon(Weapon::Lob),
            t.blind.launches,
            t.blind.stale_only,
            t.blind.current,
            t.blind.valid_hostile_hits,
            show(&t.blind.hostile_credit, 3),
            show(&t.blind.friendly_deductions, 3)
        ));
    }
    let (all, resolved) = metrics.reboot_rates();
    let rate = |r: Option<(u64, u64)>| r.map_or("-".to_string(), |(a, b)| format!("{a}/{b}"));
    let scoreless = s.scores().iter().all(|x| x.gross() == Credit::default());
    let all_zero = s.scores().iter().all(|x| x.raw() == Credit::default());
    let last = s.ending().map(|e| e.last_tick);
    line(format!(
        "metrics: first contact {}; last score change {} ({} ticks remaining after it); first elimination {}; stuns {} (reboots/all {}, reboots/resolved {}); scoreless {scoreless}, all raw zero {all_zero}",
        tick(metrics.first_contact),
        tick(metrics.last_score_change),
        match (last, metrics.last_score_change) {
            (Some(l), Some(c)) => (l - c).to_string(),
            _ => "-".to_string(),
        },
        tick(metrics.first_elimination),
        metrics.stuns.len(),
        rate(all),
        rate(resolved)
    ));
    // Ruleset v12 §9.5: each elimination with the team's unarmed units left
    // after that tick's combat and whether a friendly hit was involved, and
    // every team's unarmed units at segment end, apart from its score.
    for (gate, e) in &metrics.eliminations {
        line(format!(
            "elimination gate {gate}: tick {}; unarmed units left {} worth {}; friendly involvement {}",
            e.tick,
            e.unarmed.units,
            show(&e.unarmed.value, 3),
            e.friendly
        ));
    }
    for (gate, u) in &metrics.unarmed_at_end {
        line(format!(
            "unarmed at end gate {gate}: {} units worth {} (no award)",
            u.units,
            show(&u.value, 3)
        ));
    }
    if let Some((gate, _)) = s.ending().and_then(|e| e.bonus.clone()) {
        // Ruleset v10 §9.5 [council]: "record a tie for highest score when
        // no other team has a greater raw score and at least one other team
        // has an equal raw score. A survivor tied with another team below
        // the highest score records a loss."
        let (beaten, tied) = survivor_standing(&s.scores(), gate);
        let before = metrics
            .credit_at_first_elimination
            .get(&gate)
            .map_or("-".to_string(), |(b, on)| {
                format!("{} before, {} on that tick", show(b, 3), show(on, 3))
            });
        line(format!(
            "survivor gate {gate}: credit at the first elimination {before}; loses on points {beaten}, tied {tied}"
        ));
    }
    let units = s.units();
    let count =
        |f: fn(&krobots_sim::life::Life) -> bool| units.iter().filter(|u| f(&u.life)).count();
    line(format!(
        "life: {} active, {} stunned, {} disabled; {} life events",
        count(|l| matches!(l, krobots_sim::life::Life::Active)),
        count(|l| matches!(l, krobots_sim::life::Life::Stunned { .. })),
        count(|l| matches!(l, krobots_sim::life::Life::Disabled { .. })),
        s.events().len()
    ));
    let fouls = s
        .shots()
        .iter()
        .filter(|x| matches!(x.outcome, krobots_sim::segment::BeamOutcome::Foul { .. }))
        .count();
    let hits = |w: Weapon| s.hits().iter().filter(move |h| h.weapon == w);
    line(format!(
        "beams: {} fired, {} hits ({} valid), {fouls} fouls",
        s.shots().len(),
        hits(Weapon::Beam).count(),
        hits(Weapon::Beam).filter(|h| h.valid).count()
    ));
    line(format!(
        "lobs: {} launched, {} in flight, {} hits ({} valid)",
        s.lobs().len(),
        s.in_flight().len(),
        hits(Weapon::Lob).count(),
        hits(Weapon::Lob).filter(|h| h.valid).count()
    ));
    let record = s.scoring_record();
    let zero_fouls = record.fouls.values().filter(|c| **c == zero()).count();
    line(format!(
        "scoring record: {} contributions by shot and target, {} beam fouls ({zero_fouls} at no cost), unpaid {}",
        record.contributions.len(),
        record.fouls.len(),
        show(&record.unpaid, 3)
    ));
    let refused = s
        .order_records()
        .iter()
        .filter(|r| r.outcome != OrderOutcome::Accepted)
        .count();
    line(format!(
        "orders: {} replacements ({} refused)",
        s.order_records().len(),
        refused
    ));
    let draws = s.draws();
    let streams = s.stream_positions();
    line(format!(
        "random draws: {} by {} of {} programs",
        draws.len(),
        streams.iter().filter(|p| p.2 > 0).count(),
        streams.len()
    ));
    // Astra, sprint 006 checkpoint 2, J3: every draw and replacement in
    // full belongs in a machine-readable log, not the console.
    line(format!(
        "records: {} draws and {} order replacements, {}",
        draws.len(),
        s.order_records().len(),
        match records {
            Some(path) => format!("each written to {path} (JSON Lines)"),
            None => "not written (--records FILE writes each one, as JSON Lines)".to_string(),
        }
    ));
    let faults: u64 = units.iter().map(|u| u.command_faults).sum();
    let calls: u64 = units.iter().map(|u| u.controller_calls).sum();
    line(format!(
        "ticks: {}, controller calls: {calls}, controller faults: {faults}",
        s.tick()
    ));
    line(format!("final state hash: {:#018x}", s.state_hash()));
    out
}
