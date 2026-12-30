use super::*;
use krobots_sim::field::{Gate, Inward};
use krobots_sim::geom::{Rect, Vec2};
use krobots_sim::movement::MoveCommand;
use krobots_sim::scoring::{ratio, whole};
use krobots_sim::segment::{Controller, Draws, TeamEntry, TeamProgram, UnitSetup, View};
use krobots_sim::{council, reference};
use std::collections::BTreeSet;

fn entrants(n: usize) -> Vec<Entrant> {
    (1..=n)
        .map(|i| Entrant {
            id: 10 * i as u64,
            roster: reference::balanced(),
            program: Program::Hunter,
        })
        .collect()
}

fn fixture(n: usize, g: usize) -> Round {
    let mut field = Field::crossroads();
    field.name = "Corners and centre".into();
    field.obstacles.clear();
    field.width = 1600.0;
    field.height = 1100.0;
    let gates = [7, 9, 13, 18, 31];
    field.gates = gates
        .iter()
        .zip([
            (30., 30.),
            (1390., 30.),
            (30., 950.),
            (1390., 950.),
            (710., 490.),
        ])
        .map(|(&id, (x, y))| {
            Gate::with_cell_pads(
                id,
                Rect::from_corners(Vec2::new(x, y), Vec2::new(x + 180., y + 120.)),
                Inward::PlusX,
                30.,
            )
        })
        .collect();
    let mut round = Round::new(field, 1119, entrants(n), gates[..g].to_vec()).unwrap();
    round.ticks = Some(1);
    round
}

#[test]
fn all_ordered_selections_exactly_once() {
    for n in 2..=5 {
        for g in n..=5 {
            let round = fixture(n, g);
            let assignments = round.assignments();
            let expected = ((g - n + 1)..=g).product::<usize>();
            assert_eq!(assignments.len(), expected);
            assert_eq!(assignments.iter().collect::<BTreeSet<_>>().len(), expected);
            for a in assignments {
                assert_eq!(a.len(), n);
                assert_eq!(a.iter().collect::<BTreeSet<_>>().len(), n);
                assert!(a.iter().all(|gate| round.gates.contains(gate)));
            }
        }
    }
}

#[test]
fn play_two_to_five_teams_on_a_valid_field() {
    for n in 2..=5 {
        let round = fixture(n, n);
        let result = round.play(3).unwrap();
        assert_eq!(result.ticks, [2, 6, 24, 120][n - 2]);
        assert_eq!(result.standings.len(), n);
        assert!(result.standings.iter().all(|s| s.half_points == 0));
        assert!(!result.record.contains("Crossroads"));
    }
}

#[test]
fn sequential_parallel_and_standalone_agree() {
    let mut teams = vec![
        Entrant {
            id: 17,
            program: Program::Longwatch,
            roster: council::longwatch(),
        },
        Entrant {
            id: 42,
            program: Program::Switchback,
            roster: council::switchback(),
        },
    ];
    let mut a = Round::new(Field::crossroads(), 1119, teams.clone(), vec![1, 2, 3]).unwrap();
    teams.reverse();
    let mut field = Field::crossroads();
    field.gates.reverse();
    field.obstacles.reverse();
    let mut b = Round::new(field, 1119, teams, vec![3, 1, 2]).unwrap();
    a.ticks = Some(160);
    b.ticks = a.ticks;
    let sequential = a.play(1).unwrap();
    assert_eq!(sequential, b.play(4).unwrap());
    for gates in a.assignments() {
        let m = Match {
            seed: 1119,
            teams: vec![
                (17, gates[0], council::longwatch()),
                (42, gates[1], council::switchback()),
            ],
            programs: vec![Program::Longwatch, Program::Switchback],
            diagnostic: false,
            hits: vec![],
            hold_fire: false,
            ticks: a.ticks,
        };
        let s = crate::play(&m, Shuffle::default()).unwrap();
        let expected = crate::report(&m, Shuffle::default(), &s);
        assert!(sequential.record.contains(&expected));
        let path = Some("game.jsonl");
        let (one, log) = b.replay(&gates, path).unwrap();
        assert!(one.contains(&report_with(&m, Shuffle::default(), &s, path)));
        assert!(one.contains("each written to game.jsonl"));
        assert!(!one.contains("placement "));
        assert_eq!(log.unwrap(), crate::records::records(&s));
    }
}

fn blank_games(round: &Round) -> Vec<Game> {
    round
        .assignments()
        .into_iter()
        .map(|assignment| Game {
            assignment,
            record: String::new(),
            ticks: 1,
            scores: Some(vec![Score::default(); round.entrants.len()]),
        })
        .collect()
}

#[test]
fn winning_two_gate_pairs_can_lose_the_round() {
    let round = fixture(2, 3);
    let mut games = blank_games(&round);
    for game in &mut games {
        let scores = game.scores.as_mut().unwrap();
        // A wins both directions of 7/9 and 7/13. B wins 9/13 by
        // enough that its bonus flips the round by 1/50000 raw.
        if game.assignment.contains(&7) {
            scores[0].hostile = ratio(1, 3);
            scores[0].combat = ratio(1, 3);
        } else {
            scores[1].hostile = ratio(2, 3);
            scores[1].combat = ratio(2, 3);
            scores[1].bonus = ratio(1, 100000);
        }
    }
    // Score the very same games as three separate two-leg rounds.
    for (pair, expected) in [([7, 9], [2, 0]), ([7, 13], [2, 0]), ([9, 13], [0, 2])] {
        let mut totals = [(zero(), zero()), (zero(), zero())];
        let mut legs = 0;
        for game in &games {
            if game.assignment.iter().all(|g| pair.contains(g)) {
                legs += 1;
                for ((raw, hostile), score) in totals.iter_mut().zip(game.scores.as_ref().unwrap())
                {
                    *raw += score.raw();
                    *hostile += &score.hostile;
                }
            }
        }
        assert_eq!(legs, 2);
        assert_eq!(placement_half_points(&totals), expected);
    }
    let result = round.finish(&round.assignments(), games).unwrap();
    let a = &result.standings[0];
    let b = &result.standings[1];
    assert_eq!(a.total.combat, ratio(4, 3));
    assert_eq!(b.total.raw() - a.total.raw(), ratio(1, 50000));
    assert_eq!((a.half_points, b.half_points), (0, 2));
}

#[test]
fn tie_exception_uses_aggregate_hostile_credit_for_each_pair() {
    let round = fixture(3, 3);
    let mut games = blank_games(&round);
    let scores = games[0].scores.as_mut().unwrap();
    scores[2].hostile = whole(1);
    scores[2].combat = whole(1);
    let points = |games| {
        round
            .finish(&round.assignments(), games)
            .unwrap()
            .standings
            .into_iter()
            .map(|s| s.half_points)
            .collect::<Vec<_>>()
    };
    assert_eq!(points(games), [0, 0, 4]);
    let mut games = blank_games(&round);
    // All raw scores tie. One entrant earned and lost credit in just
    // one segment. Only the two silent opponents tie for zero points.
    games[0].scores.as_mut().unwrap()[1].hostile = whole(1);
    assert_eq!(points(games), [1, 2, 1]);
}

#[test]
fn missing_repeated_or_incomplete_games_cannot_place() {
    let round = fixture(2, 3);
    for i in 0..3 {
        let mut games = blank_games(&round);
        match i {
            0 => {
                games.pop();
            }
            1 => games[1].assignment = games[0].assignment.clone(),
            _ => {
                games[1].scores.as_mut().unwrap().pop();
            }
        }
        let err = round.finish(&round.assignments(), games).unwrap_err();
        assert!(err.contains("no placement"));
    }
}

struct Fault;
impl TeamProgram for Fault {
    fn name(&self) -> &str {
        "fault"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(Fault)
    }
}
impl Controller for Fault {
    fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
        panic!("intentional fault")
    }
}

#[test]
fn wrong_identity_names_the_missing_entrant_and_voids_placement() {
    let round = fixture(2, 2);
    let (mut m, s) = round.simulate(&[7, 9]).unwrap();
    m.teams[0].0 = 999;
    let mut games = blank_games(&round);
    games[0] = Game::from_segment(&m, &s, Some("unused.jsonl"));
    let err = round.finish(&round.assignments(), games).unwrap_err();
    assert!(err.contains("missing entrant 999 or score at gate 7"));
    assert!(!err.contains("written to unused.jsonl"));
    assert!(err.contains("no placement"));
}

#[test]
fn one_bad_segment_invalidates_the_whole_round() {
    let round = Round::new(Field::crossroads(), 1119, entrants(2), vec![1, 2, 3]).unwrap();
    let mut m = Match {
        seed: 1119,
        teams: vec![
            (10, 1, reference::balanced()),
            (20, 2, reference::balanced()),
        ],
        programs: vec![Program::Hunter; 2],
        diagnostic: false,
        ticks: Some(10),
        hits: vec![],
        hold_fire: false,
    };
    let mut failed = crate::setup_entries(
        m.teams
            .iter()
            .map(|(id, g, r)| TeamEntry {
                entrant: *id,
                gate: *g,
                roster: r.clone(),
                program: Box::new(Fault),
            })
            .collect(),
        m.seed,
        m.ticks,
        false,
        Shuffle::default(),
    )
    .unwrap();
    while !failed.finished() {
        failed.step();
    }
    let unfinished = crate::setup(&m, Shuffle::default()).unwrap();
    m.diagnostic = true;
    let diagnostic = crate::play(&m, Shuffle::default()).unwrap();
    m.diagnostic = false;
    m.hits = crate::demo_hits();
    let unscored = crate::play(&m, Shuffle::default()).unwrap();
    for (s, status) in [
        (failed, Status::Failed),
        (unfinished, Status::Unfinished),
        (diagnostic, Status::Diagnostic),
        (unscored, Status::Unscored),
    ] {
        assert_eq!(Status::of(&s), status);
        let mut games = blank_games(&round);
        games[0] = Game::from_segment(&m, &s, None);
        let err = round.finish(&round.assignments(), games).unwrap_err();
        assert!(err.contains("no placement"));
        if status == Status::Failed {
            assert!(
                err.contains("FAILED RUN")
                    && err.contains("program fault")
                    && err.contains("roster position")
                    && err.contains("on tick")
            );
        }
    }
}
