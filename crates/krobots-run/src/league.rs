//! A league round (ruleset §1) scores the full schedule once. The
//! evaluator's two-game experimental rounds share just the placement rule.

use crate::{play_on, report_with, Match, Shuffle, Status};
use krobots_sim::field::Field;
use krobots_sim::roster::Roster;
use krobots_sim::scoring::{show, zero, Credit};
use krobots_sim::segment::{Segment, MAX_TEAMS, MIN_TEAMS};
use krobots_teams::Program;
use std::fmt::Write;
use std::thread;

#[cfg(test)]
mod tests;

/// A stable entrant, independent of gate number or input order.
#[derive(Clone, Debug)]
pub struct Entrant {
    pub id: u64,
    pub roster: Roster,
    pub program: Program,
}

/// Fixed inputs, including all physical gates even when only a subset is eligible.
pub struct Round {
    field: Field,
    seed: u64,
    entrants: Vec<Entrant>,
    gates: Vec<u32>,
    #[cfg(test)]
    ticks: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub hostile: Credit,
    pub combat: Credit,
    pub bonus: Credit,
}

impl Score {
    pub fn raw(&self) -> Credit {
        &self.combat + &self.bonus
    }
}

#[derive(Debug, PartialEq)]
pub struct Standing {
    pub entrant: u64,
    pub total: Score,
    pub half_points: u64,
}

/// Only a finished round supplies standings, in entrant ID order.
#[derive(Debug, PartialEq)]
pub struct ResultRecord {
    pub standings: Vec<Standing>,
    pub ticks: u64,
    pub record: String,
}

struct Game {
    assignment: Vec<u32>,
    record: String,
    ticks: u32,
    // Same order as the assignment. No provisional scores enter placement.
    scores: Option<Vec<Score>>,
}

fn numbers(values: &[u32]) -> String {
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

impl Round {
    /// Supply distinct eligible gate numbers. Field and competitive roster
    /// validation remain in the simulator, exactly as for one game.
    pub fn new(
        field: Field,
        seed: u64,
        mut entrants: Vec<Entrant>,
        mut gates: Vec<u32>,
    ) -> Result<Self, String> {
        if !(MIN_TEAMS..=MAX_TEAMS).contains(&entrants.len()) {
            return Err(format!("need {MIN_TEAMS} to {MAX_TEAMS} entrants"));
        }
        entrants.sort_by_key(|e| e.id);
        if entrants.windows(2).any(|w| w[0].id == w[1].id) {
            return Err("duplicate entrant ID".into());
        }
        gates.sort_unstable();
        if gates.windows(2).any(|w| w[0] == w[1]) {
            return Err("duplicate gate".into());
        }
        for &gate in &gates {
            if field.gate(gate).is_none() {
                return Err(format!("unknown gate {gate}"));
            }
        }
        if gates.len() < entrants.len() {
            return Err("too few eligible gates".into());
        }
        Ok(Self {
            field,
            seed,
            entrants,
            gates,
            #[cfg(test)]
            ticks: None,
        })
    }

    /// All ordered selections without replacement, lexicographically by
    /// gate number. Each assignment lists one gate per ascending entrant ID.
    pub fn assignments(&self) -> Vec<Vec<u32>> {
        fn extend(gates: &[u32], n: usize, prefix: &mut Vec<u32>, out: &mut Vec<Vec<u32>>) {
            if prefix.len() == n {
                out.push(prefix.clone());
                return;
            }
            for &gate in gates {
                if !prefix.contains(&gate) {
                    prefix.push(gate);
                    extend(gates, n, prefix, out);
                    prefix.pop();
                }
            }
        }
        let mut out = vec![];
        extend(&self.gates, self.entrants.len(), &mut vec![], &mut out);
        out
    }

    fn header(&self, kind: &str) -> String {
        let mut out = format!(
            "{kind} (development, unmetered)\nfield: {}\nseed: {}\neligible gates: {}\n",
            self.field.name,
            self.seed,
            numbers(&self.gates)
        );
        for e in &self.entrants {
            writeln!(out, "team: {}:{}@{}", e.id, e.program.name(), e.roster.name).unwrap();
        }
        out
    }

    fn simulate(&self, assignment: &[u32]) -> Result<(Match, Segment), String> {
        let m = Match {
            seed: self.seed,
            teams: self
                .entrants
                .iter()
                .zip(assignment)
                .map(|(e, &g)| (e.id, g, e.roster.clone()))
                .collect(),
            programs: self.entrants.iter().map(|e| e.program).collect(),
            hits: vec![],
            hold_fire: false,
            diagnostic: false,
            #[cfg(not(test))]
            ticks: None,
            #[cfg(test)]
            ticks: self.ticks,
        };
        let s = play_on(&m, Shuffle::default(), self.field.clone())
            .map_err(|e| format!("setup failed: {e:?}"))?;
        Ok((m, s))
    }

    /// Replay one assignment without producing any round placement.
    /// With a log path, return its contents for the caller to write
    /// before publishing the report, as in [`crate::report_with`].
    pub fn replay(
        &self,
        assignment: &[u32],
        log: Option<&str>,
    ) -> Result<(String, Option<String>), String> {
        if assignment.len() != self.entrants.len()
            || assignment
                .iter()
                .enumerate()
                .any(|(i, g)| !self.gates.contains(g) || assignment[..i].contains(g))
        {
            return Err(format!("invalid assignment {}", numbers(assignment)));
        }
        let mut out = self.header("assignment replay");
        let (m, s) = self
            .simulate(assignment)
            .map_err(|e| format!("{out}assignment: {}\n{e}", numbers(assignment)))?;
        let game = Game::from_segment(&m, &s, log);
        out.push_str(&game.record);
        if game.scores.is_none() {
            return Err(out);
        }
        Ok((out, log.map(|_| crate::records::records(&s))))
    }

    fn play_game(&self, gates: &[u32]) -> Game {
        // Program failures are already caught and reported by the simulator.
        // An unexpected runner panic must not lose the other games in a chunk.
        let result = std::panic::catch_unwind(|| {
            self.simulate(gates)
                .map(|(m, s)| Game::from_segment(&m, &s, None))
        });
        result
            .unwrap_or_else(|_| Err("worker panicked, ticks unknown".into()))
            .unwrap_or_else(|e| Game {
                assignment: gates.to_vec(),
                record: format!("\nassignment: {}\n{e}\n", numbers(gates)),
                ticks: 0,
                scores: None,
            })
    }

    /// Each worker fills its own contiguous slice of the schedule.
    /// Completion timing never affects the order of the record.
    pub fn play(&self, jobs: usize) -> Result<ResultRecord, String> {
        if jobs == 0 {
            return Err("--jobs must be positive".into());
        }
        let schedule = self.assignments();
        let jobs = jobs.min(thread::available_parallelism().map_or(1, usize::from));
        let chunk_size = schedule.len().div_ceil(jobs);
        let mut games: Vec<Option<Game>> = (0..schedule.len()).map(|_| None).collect();
        thread::scope(|scope| {
            for (chunk, assignments) in games
                .chunks_mut(chunk_size)
                .zip(schedule.chunks(chunk_size))
            {
                scope.spawn(move || {
                    for (slot, gates) in chunk.iter_mut().zip(assignments) {
                        *slot = Some(self.play_game(gates));
                    }
                });
            }
        });
        self.finish(&schedule, games.into_iter().flatten().collect())
    }

    fn finish(&self, schedule: &[Vec<u32>], games: Vec<Game>) -> Result<ResultRecord, String> {
        let mut out = self.header("league round");
        let mut ticks = 0u64;
        for game in &games {
            out.push_str(&game.record);
            ticks += u64::from(game.ticks);
        }
        writeln!(
            out,
            "\nassignments: {}/{}  ticks: {ticks}",
            games.len(),
            schedule.len()
        )
        .unwrap();
        if !games.iter().map(|g| &g.assignment).eq(schedule)
            || games
                .iter()
                .any(|g| g.scores.as_ref().map(Vec::len) != Some(self.entrants.len()))
        {
            return Err(out + "round failed or incomplete, no placement\n");
        }
        let mut totals = vec![Score::default(); self.entrants.len()];
        for game in games {
            for (total, score) in totals.iter_mut().zip(game.scores.unwrap()) {
                total.hostile += score.hostile;
                total.combat += score.combat;
                total.bonus += score.bonus;
            }
        }
        let points = placement_half_points(
            &totals
                .iter()
                .map(|t| (t.raw(), t.hostile.clone()))
                .collect::<Vec<_>>(),
        );
        let mut standings = vec![];
        for ((e, total), half_points) in self.entrants.iter().zip(totals).zip(points) {
            writeln!(
                out,
                "entrant {}: {} ({} raw), placement {}.{}",
                e.id,
                total,
                show(&total.raw(), 3),
                half_points / 2,
                (half_points % 2) * 5
            )
            .unwrap();
            standings.push(Standing {
                entrant: e.id,
                total,
                half_points,
            });
        }
        Ok(ResultRecord {
            standings,
            ticks,
            record: out,
        })
    }
}

impl Game {
    fn from_segment(m: &Match, s: &Segment, log: Option<&str>) -> Self {
        let assignment: Vec<_> = m.teams.iter().map(|t| t.1).collect();
        let mut details = String::new();
        let scores = if Status::of(s) == Status::Official {
            // Segment reports and scores are in gate order. Gate ownership
            // changes every game, so look up each entrant explicitly.
            let teams = s.teams();
            let by_gate = s.scores();
            m.teams
                .iter()
                .map(|(id, g, _)| {
                    let team = teams.iter().find(|t| t.entrant == *id && t.gate == *g);
                    let Some(t) = team.and_then(|_| by_gate.iter().find(|t| t.gate == *g)) else {
                        writeln!(details, "missing entrant {id} or score at gate {g}").unwrap();
                        return None;
                    };
                    let score = Score {
                        hostile: t.gross(),
                        combat: t.net_of_combat(),
                        bonus: t.bonus.clone(),
                    };
                    writeln!(details, "exact entrant {id}: {score}").unwrap();
                    Some(score)
                })
                .collect()
        } else {
            None
        };
        let record = format!(
            "\nassignment: {}\n{}{details}",
            numbers(&assignment),
            report_with(m, Shuffle::default(), s, scores.as_ref().and(log))
        );
        Self {
            assignment,
            record,
            ticks: s.tick(),
            scores,
        }
    }
}

impl std::fmt::Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "hostile {} combat {} bonus {} raw {}",
            self.hostile,
            self.combat,
            self.bonus,
            self.raw()
        )
    }
}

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
