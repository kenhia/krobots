//! What is played: entries, pairings, gate pairs, and every segment of a
//! run in one canonical order.
//!
//! **Identities move with their teams.** A segment's seed is derived from
//! the competition seed, the field and the gate assignment, `(gate,
//! entrant)` pairs (ruleset §10.3). In a [`Pairing`] the first team is
//! always entrant 1 and the second always entrant 2, whatever gates they
//! stand at and whatever variants they are. So:
//!
//! - swapping the gates of a pairing moves each identity to the other gate
//!   and gives the other assignment's segment seed;
//! - replacing a team by another variant of itself, on the same side of the
//!   same opponent, changes no input of the segment seed, so both runs have
//!   the same combat, scatter and tie-breaking draws wherever their events
//!   coincide, and the same private streams.
//!
//! Two pairings are therefore a matched comparison only if they differ in
//! one team on one side ([`crate::schedule::Schedule::comparisons`]).

use crate::variant::Variant;
use krobots_sim::reference;
use krobots_sim::roster::Roster;
use krobots_sim::segment::{TeamEntry, TeamProgram};
use krobots_teams::Program;
use std::collections::{BTreeMap, BTreeSet};

/// A team program made for a test, which the registry does not hold.
#[derive(Debug)]
pub struct Fixture {
    /// The name its entries are labelled with.
    pub name: &'static str,
    /// Builds it.
    pub build: fn() -> Box<dyn TeamProgram>,
}

/// Where a team's program comes from.
#[derive(Clone, Copy, Debug)]
pub enum Team {
    /// The registry: every team a command line can name.
    Registered(Program),
    /// A test's own program.
    Fixture(&'static Fixture),
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Team::Registered(a), Team::Registered(b)) => a == b,
            (Team::Fixture(a), Team::Fixture(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// Whether the harness's teams hold fire: never. It is the one parameter a
/// registered program takes that its version does not determine (ruleset
/// v11 §10.3, J8), so it is recorded with every entry.
pub const HOLD_FIRE: bool = false;

impl Team {
    /// Its name in labels.
    pub fn name(self) -> &'static str {
        match self {
            Team::Registered(p) => p.name(),
            Team::Fixture(f) => f.name,
        }
    }

    fn build(self) -> Box<dyn TeamProgram> {
        match self {
            Team::Registered(p) => p.build(HOLD_FIRE),
            Team::Fixture(f) => (f.build)(),
        }
    }
}

/// A team as the matrix names it: a program, how it is coached, and its
/// hardware.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The team's program.
    pub program: Team,
    /// How it is coached.
    pub variant: Variant,
    /// Its hardware, in deployment order.
    pub roster: Roster,
}

impl Entry {
    /// From `PROGRAM[:VARIANT]@ROSTER`, for example
    /// `hunter:opening-only@Balanced`. The variant is `full` if left out;
    /// the roster is a reference roster's name.
    pub fn parse(s: &str) -> Result<Self, String> {
        let (team, roster) = s
            .split_once('@')
            .ok_or(format!("{s:?}: an entry is PROGRAM[:VARIANT]@ROSTER"))?;
        let (program, variant) = team.split_once(':').unwrap_or((team, "full"));
        Ok(Self {
            program: Team::Registered(Program::named(program).ok_or(format!(
                "{s:?}: no program named {program:?} ({})",
                Program::names()
            ))?),
            variant: Variant::named(variant).ok_or(format!(
                "{s:?}: no variant named {variant:?} ({})",
                Variant::ALL.map(Variant::name).join(", ")
            ))?,
            roster: reference::rosters()
                .into_iter()
                .find(|r| r.name == roster)
                .ok_or(format!("{s:?}: no reference roster named {roster:?}"))?,
        })
    }

    /// Its name in every record, as [`Entry::parse`] reads it.
    pub fn label(&self) -> String {
        format!(
            "{}:{}@{}",
            self.program.name(),
            self.variant.name(),
            self.roster.name
        )
    }

    /// Whether `other` is the same team and hardware, perhaps coached
    /// differently.
    pub fn same_team(&self, other: &Entry) -> bool {
        self.program == other.program && self.roster == other.roster
    }

    /// The simulator's entry for one segment, freshly built.
    pub fn field(&self, entrant: u64, gate: u32) -> TeamEntry {
        TeamEntry {
            entrant,
            gate,
            roster: self.roster.clone(),
            program: self.variant.field(self.program.build()),
        }
    }
}

/// The two sides of a pairing, by index: the first team and the second.
pub const SIDES: [usize; 2] = [0, 1];

/// A side's entrant identity: 1 for the first team, 2 for the second.
pub fn entrant(side: usize) -> u64 {
    side as u64 + 1
}

/// Two teams that play each other. The first is entrant 1 and the second
/// entrant 2, in every segment.
#[derive(Clone, Debug, PartialEq)]
pub struct Pairing {
    /// The first team and the second.
    pub teams: [Entry; 2],
}

impl Pairing {
    /// `first against second`.
    pub fn label(&self) -> String {
        format!("{} v {}", self.teams[0].label(), self.teams[1].label())
    }
}

/// Which team stands at which gate of a gate pair `(a, b)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Assignment {
    /// The first team at `a`, the second at `b`.
    Listed,
    /// The first team at `b`, the second at `a`.
    Swapped,
}

impl Assignment {
    /// Both, in the order they are played.
    pub const BOTH: [Assignment; 2] = [Assignment::Listed, Assignment::Swapped];

    /// Its name in every record.
    pub fn name(self) -> &'static str {
        match self {
            Assignment::Listed => "listed",
            Assignment::Swapped => "swapped",
        }
    }

    /// The first team's gate and the second's.
    pub fn gates(self, pair: (u32, u32)) -> [u32; 2] {
        match self {
            Assignment::Listed => [pair.0, pair.1],
            Assignment::Swapped => [pair.1, pair.0],
        }
    }
}

/// One segment to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    /// The pairing's place in the schedule.
    pub pairing: usize,
    /// The gate pair.
    pub gates: (u32, u32),
    /// The competition seed.
    pub seed: u64,
    /// Which team stands where.
    pub assignment: Assignment,
}

/// What a comparison's fixed opponent is. The three are reported apart: they
/// answer different questions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Against {
    /// A team fielded one way only: the question the harness is for.
    CommonOpponent,
    /// A team that is itself fielded in several variants in this run: one
    /// cell of a cross-team matrix.
    CrossTeam,
    /// The changing team itself, in some variant.
    SelfPlay,
}

impl Against {
    /// Its name in every record.
    pub fn name(self) -> &'static str {
        match self {
            Against::CommonOpponent => "common-opponent",
            Against::CrossTeam => "cross-team",
            Against::SelfPlay => "self-play",
        }
    }
}

/// Two pairings that differ in how one team is coached and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// What the opponent is.
    pub against: Against,
    /// The side whose variant differs.
    pub side: usize,
    /// The pairing with more coaching.
    pub more: usize,
    /// The pairing with less.
    pub less: usize,
}

/// Everything a run plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    /// The pairings.
    pub pairings: Vec<Pairing>,
    /// The gate pairs, each lower gate first.
    pub gates: Vec<(u32, u32)>,
    /// The competition seeds.
    pub seeds: Vec<u64>,
    /// A shorter segment than the configuration's, for fixtures.
    pub ticks: Option<u32>,
    /// Each entry's program name and version, by its label, as the engine
    /// identified it; absent if it could not be identified.
    pub programs: BTreeMap<String, (String, String)>,
}

/// Refuses a repeated value: it would be counted twice as if it were new
/// evidence.
fn distinct<T: Ord>(what: &str, items: impl IntoIterator<Item = T>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut n = 0;
    for x in items {
        n += 1;
        if !seen.insert(x) {
            return Err(format!("a {what} is listed twice"));
        }
    }
    if n == 0 {
        return Err(format!("no {what} given"));
    }
    Ok(())
}

impl Schedule {
    /// Every team of `first` against every team of `second`. Refuses an
    /// empty or repeated list, and any entry the rules would refuse at its
    /// gate, before anything is played.
    pub fn new(
        first: &[Entry],
        second: &[Entry],
        gates: Vec<(u32, u32)>,
        seeds: Vec<u64>,
        ticks: Option<u32>,
    ) -> Result<Self, String> {
        distinct("first team", first.iter().map(Entry::label))?;
        distinct("second team", second.iter().map(Entry::label))?;
        distinct("gate pair", gates.iter().copied())?;
        distinct("seed", seeds.iter().copied())?;
        if let Some(n) = ticks {
            krobots_run::check_ticks(n)?;
        }
        let pairings = first
            .iter()
            .flat_map(|a| {
                second.iter().map(|b| Pairing {
                    teams: [a.clone(), b.clone()],
                })
            })
            .collect();
        let mut s = Self {
            pairings,
            gates,
            seeds,
            ticks,
            programs: BTreeMap::new(),
        };
        // Every record names a team by its label alone.
        let mut named: BTreeMap<String, &Entry> = BTreeMap::new();
        for e in first.iter().chain(second) {
            if *named.entry(e.label()).or_insert(e) != e {
                return Err(format!("{} names two different entries", e.label()));
            }
        }
        let mut programs = BTreeMap::new();
        for (n, p) in s.pairings.iter().enumerate() {
            for &gates in &s.gates {
                if gates.0 >= gates.1 {
                    return Err(format!(
                        "gate pair {}-{}: give two different gates, the lower first",
                        gates.0, gates.1
                    ));
                }
                for assignment in Assignment::BOTH {
                    let job = Job {
                        pairing: n,
                        gates,
                        seed: s.seeds[0],
                        assignment,
                    };
                    let segment = s
                        .set_up(&job)
                        .map_err(|e| format!("{} refused: {e}", p.label()))?;
                    for t in segment.teams() {
                        let side = SIDES[usize::from(t.entrant == entrant(1))];
                        if let (Some(name), Some(version)) = (t.program, t.version) {
                            programs.insert(p.teams[side].label(), (name, version));
                        }
                    }
                }
            }
        }
        s.programs = programs;
        Ok(s)
    }

    /// Every segment in the canonical order: by pairing, gate pair, seed,
    /// then assignment. Results are reported in this order however they were
    /// played.
    pub fn jobs(&self) -> Vec<Job> {
        let mut out = Vec::new();
        for pairing in 0..self.pairings.len() {
            for &gates in &self.gates {
                for &seed in &self.seeds {
                    for assignment in Assignment::BOTH {
                        out.push(Job {
                            pairing,
                            gates,
                            seed,
                            assignment,
                        });
                    }
                }
            }
        }
        out
    }

    /// The segment for one job, ready to play.
    ///
    /// This low-level interface performs no seed admission or ledger accounting.
    /// Its results are ineligible for held-out evaluation claims. Development work
    /// performed through it must be imported into the ledger. Use `run` or `replay`
    /// for accounted evaluation.
    pub fn set_up(&self, job: &Job) -> Result<krobots_sim::segment::Segment, String> {
        let at = job.assignment.gates(job.gates);
        let teams = &self.pairings[job.pairing].teams;
        krobots_run::setup_entries(
            SIDES
                .map(|side| teams[side].field(entrant(side), at[side]))
                .into(),
            job.seed,
            self.ticks,
            false,
            krobots_run::Shuffle::default(),
        )
        .map_err(|e| format!("{e:?}"))
    }

    fn against(&self, side: usize, changing: &Entry, opponent: &Entry) -> Against {
        let fielded = |p: &Pairing| {
            let other = &p.teams[1 - side];
            other.same_team(opponent) && other.variant != opponent.variant
        };
        if changing.same_team(opponent) {
            Against::SelfPlay
        } else if self.pairings.iter().any(fielded) {
            Against::CrossTeam
        } else {
            Against::CommonOpponent
        }
    }

    /// Every matched comparison of two variants of one team: the same
    /// opponent on the same side, so the same entrant identities. In order
    /// of interest: full against opening only (the primary comparison), full
    /// against autonomous (the headline), opening only against autonomous.
    pub fn comparisons(&self) -> Vec<Comparison> {
        let mut out = Vec::new();
        for (more, less) in [
            (Variant::Full, Variant::OpeningOnly),
            (Variant::Full, Variant::Autonomous),
            (Variant::OpeningOnly, Variant::Autonomous),
        ] {
            for side in SIDES {
                for (m, a) in self.pairings.iter().enumerate() {
                    for (l, b) in self.pairings.iter().enumerate() {
                        let (x, y) = (&a.teams[side], &b.teams[side]);
                        if x.variant == more
                            && y.variant == less
                            && x.same_team(y)
                            && a.teams[1 - side] == b.teams[1 - side]
                        {
                            out.push(Comparison {
                                against: self.against(side, x, &a.teams[1 - side]),
                                side,
                                more: m,
                                less: l,
                            });
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
