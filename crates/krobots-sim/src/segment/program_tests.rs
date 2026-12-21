//! What a team's programs receive (sprint 006 checkpoint 1): ruleset v11
//! §6.2 T2 and T10 [agreed]. Every test quotes the rule it checks.

use super::*;
use crate::catalogue::ComponentId;
use crate::field::Field;
use crate::reference;
use std::cell::RefCell;
use std::rc::Rc;

/// Everything one call received, as text: the `Debug` of every input.
pub(super) type Log = Rc<RefCell<Vec<String>>>;

struct Recorder {
    log: Log,
}
impl Controller for Recorder {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        self.log.borrow_mut().push(format!("view {view:?}"));
        self.log
            .borrow_mut()
            .push(format!("draw {}", draws.next_u64()));
        MoveCommand::default()
    }
}

/// A coach that records its construction inputs, each view, and a draw.
struct RecordingCoach {
    log: Log,
}
impl Coach for RecordingCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        self.log
            .borrow_mut()
            .push(format!("coach {view:?} {}", slots.len()));
        self.log
            .borrow_mut()
            .push(format!("draw {}", draws.unit_f64()));
    }
}

/// Records its construction inputs, then each controller and its coach
/// record their views and draws.
struct Recorders {
    log: Log,
}
impl TeamProgram for Recorders {
    fn name(&self) -> &str {
        "recorders"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.log.borrow_mut().push(format!("setup {setup:?}"));
        Box::new(Recorder {
            log: self.log.clone(),
        })
    }
    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        self.log.borrow_mut().push(format!("coach setup {setup:?}"));
        Some(Box::new(RecordingCoach {
            log: self.log.clone(),
        }))
    }
}

pub(super) fn recording(entrant: u64, gate: u32, roster: Roster, log: &Log) -> TeamEntry {
    TeamEntry {
        entrant,
        gate,
        roster,
        program: Box::new(Recorders { log: log.clone() }),
    }
}

/// One construction call's inputs: roster place, design, roster, arena and
/// mechanics.
type SetupSeen = (usize, UnitSpec, Vec<RosterEntry>, Arena, Mechanics);
/// One controller call's inputs: tick, roster place, roster, mechanics and
/// friendly reports.
type ViewSeen = (u32, usize, Vec<RosterEntry>, Mechanics, Vec<FriendlyReport>);

/// Structured copies of what one team's programs received.
struct Seen {
    setups: Vec<SetupSeen>,
    views: Vec<ViewSeen>,
}

struct Capture {
    seen: Rc<RefCell<Seen>>,
}
struct CaptureUnit {
    seen: Rc<RefCell<Seen>>,
}
impl Controller for CaptureUnit {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        self.seen.borrow_mut().views.push((
            view.tick,
            view.me.roster_index,
            view.roster.to_vec(),
            view.mechanics.clone(),
            view.team.to_vec(),
        ));
        MoveCommand::default()
    }
}
impl TeamProgram for Capture {
    fn name(&self) -> &str {
        "capture"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.seen.borrow_mut().setups.push((
            setup.roster_index,
            setup.spec.clone(),
            setup.roster.to_vec(),
            *setup.arena,
            setup.mechanics.clone(),
        ));
        Box::new(CaptureUnit {
            seen: self.seen.clone(),
        })
    }
}

/// Ruleset v11 §6.2 T2 [agreed]: "The coach and every running controller
/// receive the current segment tick, the field information permitted by
/// §2, the team's complete roster in deployment order, each roster unit's
/// built design, pad and scheduled deployment tick, the friendly reports
/// specified in this section, and the same team picture." T10: "A
/// configured override of a public parameter is supplied at its effective
/// value." And "These restrictions apply to coaches and to program
/// construction as well as to controllers": construction gets the same
/// static inputs.
#[test]
fn programs_receive_the_roster_designs_pads_deployment_ticks_and_mechanics() {
    let mut rules = Rules::ref9();
    // A configured override, which programs must see at its effective value.
    rules.params.segment_ticks = 400;
    let field = Field::crossroads();
    let rosters = [reference::balanced(), reference::swarm()];
    let gates = [1, 3];
    let seen = [(); 2].map(|_| {
        Rc::new(RefCell::new(Seen {
            setups: Vec::new(),
            views: Vec::new(),
        }))
    });
    let mut s = Segment::new(
        rules.clone(),
        field.clone(),
        vec![
            TeamEntry {
                entrant: 41,
                gate: gates[0],
                roster: rosters[0].clone(),
                program: Box::new(Capture {
                    seen: seen[0].clone(),
                }),
            },
            TeamEntry {
                entrant: 9,
                gate: gates[1],
                roster: rosters[1].clone(),
                program: Box::new(Capture {
                    seen: seen[1].clone(),
                }),
            },
        ],
        5,
    )
    .expect("valid");
    let longest = rosters.iter().map(|r| r.units.len()).max().unwrap();
    let last_deploy = rules.params.deployment_tick(longest as u32 - 1);
    for _ in 0..=last_deploy + 2 {
        s.step();
    }
    let mechanics = published_mechanics(&rules);
    assert_eq!(mechanics.params.segment_ticks, 400);
    for team in 0..2 {
        let built = rules.build_roster(&rosters[team]).expect("legal");
        // The pads, independently: the field's own gate, in its pad order
        // (ref-10 §2.1: "A roster's units take pads in the gate's pad
        // order, in the deployment order the team set").
        let gate = field.gate(gates[team]).expect("gate");
        let seen = seen[team].borrow();
        // One construction per unit the team's code runs, in deployment
        // order, each with its own design and the whole roster. An XS spec
        // scout runs the league's fixed controller, which the simulator
        // builds itself (ruleset v11 §3.2, T17: "A team's factory is never
        // asked"), so it is never one of them.
        let team_units: Vec<usize> = (0..built.units.len())
            .filter(|&k| built.units[k].kind != crate::unit::UnitKind::Scout)
            .collect();
        assert!(
            team_units.len() < built.units.len(),
            "team {team} has scouts"
        );
        assert_eq!(seen.setups.len(), team_units.len(), "team {team}");
        assert!(!seen.views.is_empty(), "team {team}");
        let roster_seen = &seen.setups[0].2;
        assert_eq!(roster_seen.len(), built.units.len());
        for (k, entry) in roster_seen.iter().enumerate() {
            assert_eq!(entry.roster_index, k);
            assert_eq!(entry.spec, built.units[k], "design of roster unit {k}");
            assert_eq!(entry.deploys_on, rules.params.deployment_tick(k as u32));
            assert_eq!(entry.pad, gate.pads[k], "pad of roster unit {k}");
        }
        for (&k, (index, spec, roster, arena, m)) in team_units.iter().zip(seen.setups.iter()) {
            assert_eq!(*index, k);
            assert_eq!(*spec, built.units[k]);
            assert_eq!(roster, roster_seen);
            assert_eq!(arena.teams, 2);
            assert_eq!(arena.gate, gate.area);
            assert_eq!(arena.inward, gate.inward.heading());
            assert_eq!((arena.width, arena.height), (field.width, field.height));
            // "These inputs are identical for all teams in the segment."
            assert_eq!(*m, mechanics);
        }
        // Every view carries the same roster and mechanics, and the roster's
        // pads are the friendly reports' pads.
        for (tick, me, roster, m, reports) in &seen.views {
            assert_eq!(roster, roster_seen, "tick {tick}, unit {me}");
            assert_eq!(*m, mechanics);
            let pads: Vec<Vec2> = reports.iter().map(|r| r.pad).collect();
            assert_eq!(pads, gate.pads[..roster.len()]);
        }
    }
}

/// Plays `ticks` ticks and returns everything the first team's programs
/// received, as text.
fn inputs(
    rules: Rules,
    field: Field,
    entries: [(u64, u32); 2],
    opponent: Roster,
    seed: u64,
    ticks: u32,
) -> Vec<String> {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let unused: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = Segment::new(
        rules,
        field,
        vec![
            recording(entries[0].0, entries[0].1, reference::balanced(), &log),
            recording(entries[1].0, entries[1].1, opponent, &unused),
        ],
        seed,
    )
    .expect("valid");
    for _ in 0..ticks {
        s.step();
    }
    let out = log.borrow().clone();
    out
}

/// Every input line is the same, construction, coach and controller alike.
/// Random draws are compared apart (H6): they are keyed on the segment
/// seed and entrant, which the disclosure test changes on purpose, so
/// they may differ, but never show through an input.
fn assert_same(base: &[String], other: &[String]) {
    for kind in ["setup ", "view ", "coach setup ", "coach ", "draw "] {
        assert!(base.iter().any(|l| l.starts_with(kind)), "{kind}");
    }
    let inputs = |log: &[String]| -> Vec<String> {
        log.iter()
            .filter(|l| !l.starts_with("draw "))
            .cloned()
            .collect()
    };
    let (a, b) = (inputs(base), inputs(other));
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(&b) {
        assert_eq!(a, b);
    }
    let draws = |log: &[String]| log.iter().filter(|l| l.starts_with("draw ")).count();
    assert_eq!(draws(base), draws(other));
}

/// Ruleset v11 §6.2 T10 [agreed]: "Team code receives no field identifier,
/// field definition, gate number, entrant identifier, opposing program
/// identity, segment index, competition or segment seed, or precomputed
/// information about the undiscovered field. These restrictions apply to
/// coaches and to program construction as well as to controllers." And §2:
/// "It receives no field identifier, other gate locations or assignments,
/// obstacle list or opposing roster information."
///
/// The same team, given another field name, other gate numbers, other
/// entrant identities, another competition seed, another opposing roster
/// and a field without the obstacle farthest from its gate (which neither
/// its survey nor its units, standing protected on their pads, can see),
/// must receive exactly the same inputs, construction included, as text
/// (the `Debug` of every setup and view, so a newly added field would show).
#[test]
fn program_inputs_disclose_no_field_name_gate_number_entrant_seed_obstacle_or_opponent() {
    let ticks = 40;
    let base = inputs(
        Rules::ref9(),
        Field::crossroads(),
        [(1, 1), (2, 3)],
        reference::swarm(),
        7,
        ticks,
    );

    let mut renamed = Field::crossroads();
    renamed.name = "somewhere else".into();
    // Gate numbers are labels: renumber every gate, keeping its geometry.
    for g in &mut renamed.gates {
        g.number += 40;
    }
    let other = inputs(
        Rules::ref9(),
        renamed,
        [(9_000, 41), (17, 43)],
        reference::swarm(),
        20_261_219,
        ticks,
    );
    assert_same(&base, &other);

    // An undiscovered obstacle removed and a different opponent.
    let mut field = Field::crossroads();
    let home = field.gate(1).expect("gate 1").centre();
    let survey = Rules::ref9().params.survey_radius;
    let far = (0..field.obstacles.len())
        .max_by(|&a, &b| {
            let d = |i: usize| field.obstacles[i].shape.dist_to_point(home);
            d(a).total_cmp(&d(b))
        })
        .expect("obstacles");
    assert!(field.obstacles[far].shape.dist_to_point(home) > 2.0 * survey);
    field.obstacles.remove(far);
    let other = inputs(
        Rules::ref9(),
        field,
        [(1, 1), (2, 3)],
        reference::armed_wall(),
        7,
        ticks,
    );
    assert_same(&base, &other);
}

/// The sprint 006 checkpoint 1 clarification of T10 (H1) [council]:
/// "Publish catalogue chassis in chassis-identity order and catalogue
/// components in component-identity order, independently of their storage
/// order." Reversing both catalogue tables must change nothing a program
/// receives, nor the choice of a controller that takes the first beam the
/// catalogue lists.
#[test]
fn the_published_catalogue_does_not_depend_on_its_storage_order() {
    let mut reversed = Rules::ref9();
    reversed.catalogue.chassis.reverse();
    reversed.catalogue.components.reverse();
    assert_ne!(reversed.catalogue, Rules::ref9().catalogue);
    assert_eq!(
        published_mechanics(&reversed),
        published_mechanics(&Rules::ref9())
    );
    let run = |rules: Rules| {
        inputs(
            rules,
            Field::crossroads(),
            [(1, 1), (2, 3)],
            reference::swarm(),
            7,
            12,
        )
    };
    assert_same(&run(Rules::ref9()), &run(reversed.clone()));

    // A controller that turns toward its choice: the first beam listed.
    struct FirstBeam(Rc<RefCell<Vec<ComponentId>>>);
    impl Controller for FirstBeam {
        fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
            let (id, _) = view.mechanics.catalogue.beams().next().expect("a beam");
            self.0.borrow_mut().push(id);
            MoveCommand::default()
        }
    }
    struct FirstBeams(Rc<RefCell<Vec<ComponentId>>>);
    impl TeamProgram for FirstBeams {
        fn name(&self) -> &str {
            "first beams"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(FirstBeam(self.0.clone()))
        }
    }
    let choose = |rules: Rules| {
        let picks = Rc::new(RefCell::new(Vec::new()));
        let mut s = Segment::new(
            rules,
            Field::crossroads(),
            vec![
                TeamEntry {
                    entrant: 1,
                    gate: 1,
                    roster: reference::balanced(),
                    program: Box::new(FirstBeams(picks.clone())),
                },
                TeamEntry {
                    entrant: 2,
                    gate: 3,
                    roster: reference::swarm(),
                    program: Box::new(FirstBeams(Rc::new(RefCell::new(Vec::new())))),
                },
            ],
            7,
        )
        .expect("valid");
        for _ in 0..12 {
            s.step();
        }
        let out = picks.borrow().clone();
        out
    };
    let picks = choose(Rules::ref9());
    assert!(!picks.is_empty());
    assert_eq!(picks, choose(reversed));
}
