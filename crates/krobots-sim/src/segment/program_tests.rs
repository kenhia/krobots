//! What a team's programs receive (sprint 006 checkpoint 1): ruleset v11
//! §6.2 T2 and T10 [agreed]. Every test quotes the rule it checks.

use super::*;
use crate::field::Field;
use crate::reference;
use std::cell::RefCell;
use std::rc::Rc;

/// Everything one call received, as text: the `Debug` of every input.
type Log = Rc<RefCell<Vec<String>>>;

struct Recorder {
    log: Log,
}
impl Controller for Recorder {
    fn command(&mut self, view: &View) -> MoveCommand {
        self.log.borrow_mut().push(format!("view {view:?}"));
        MoveCommand::default()
    }
}

/// Records its construction inputs, then each controller records its views.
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
}

fn recording(entrant: u64, gate: u32, roster: Roster, log: &Log) -> TeamEntry {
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
    fn command(&mut self, view: &View) -> MoveCommand {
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
    let roster = reference::balanced();
    let built = rules.build_roster(&roster).expect("legal");
    let seen = Rc::new(RefCell::new(Seen {
        setups: Vec::new(),
        views: Vec::new(),
    }));
    let other = Rc::new(RefCell::new(Seen {
        setups: Vec::new(),
        views: Vec::new(),
    }));
    let mut s = Segment::new(
        rules.clone(),
        Field::crossroads(),
        vec![
            TeamEntry {
                entrant: 41,
                gate: 1,
                roster: roster.clone(),
                program: Box::new(Capture { seen: seen.clone() }),
            },
            TeamEntry {
                entrant: 9,
                gate: 3,
                roster: reference::swarm(),
                program: Box::new(Capture {
                    seen: other.clone(),
                }),
            },
        ],
        5,
    )
    .expect("valid");
    let last_deploy = rules.params.deployment_tick(built.units.len() as u32 - 1);
    for _ in 0..=last_deploy + 2 {
        s.step();
    }
    let mechanics = Mechanics {
        catalogue: rules.catalogue.clone(),
        params: rules.params.clone(),
        movement: rules.movement.clone(),
    };
    assert_eq!(mechanics.params.segment_ticks, 400);
    let seen = seen.borrow();
    // One construction per unit, in deployment order, each with its own
    // design and the whole roster.
    assert_eq!(seen.setups.len(), built.units.len());
    let roster_seen = &seen.setups[0].2;
    assert_eq!(roster_seen.len(), built.units.len());
    for (k, entry) in roster_seen.iter().enumerate() {
        assert_eq!(entry.roster_index, k);
        assert_eq!(entry.spec, built.units[k], "design of roster unit {k}");
        assert_eq!(entry.deploys_on, rules.params.deployment_tick(k as u32));
    }
    for (k, (index, spec, roster, arena, m)) in seen.setups.iter().enumerate() {
        assert_eq!(*index, k);
        assert_eq!(*spec, built.units[k]);
        assert_eq!(roster, roster_seen);
        assert_eq!(arena.teams, 2);
        assert_eq!(*m, mechanics);
    }
    // Every view carries the same roster and mechanics, and the roster's
    // pads are the friendly reports' pads.
    assert!(!seen.views.is_empty());
    for (tick, me, roster, m, reports) in &seen.views {
        assert_eq!(roster, roster_seen, "tick {tick}, unit {me}");
        assert_eq!(*m, mechanics);
        let pads: Vec<Vec2> = reports.iter().map(|r| r.pad).collect();
        let roster_pads: Vec<Vec2> = roster.iter().map(|e| e.pad).collect();
        assert_eq!(pads, roster_pads);
    }
    // "These inputs are identical for all teams in the segment."
    let other = other.borrow();
    assert!(other.setups.iter().all(|s| s.4 == mechanics));
    assert!(other.views.iter().all(|v| v.3 == mechanics));
}

/// Plays `ticks` ticks and returns everything the first team's programs
/// received, as text.
fn inputs(field: Field, entries: [(u64, u32); 2], seed: u64, ticks: u32) -> Vec<String> {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let unused: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = Segment::new(
        Rules::ref9(),
        field,
        vec![
            recording(entries[0].0, entries[0].1, reference::balanced(), &log),
            recording(entries[1].0, entries[1].1, reference::swarm(), &unused),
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

/// Ruleset v11 §6.2 T10 [agreed]: "Team code receives no field identifier,
/// field definition, gate number, entrant identifier, opposing program
/// identity, segment index, competition or segment seed, or precomputed
/// information about the undiscovered field. These restrictions apply to
/// coaches and to program construction as well as to controllers."
///
/// The same geometry under another field name, other gate numbers, other
/// entrant identities and another competition seed must give a team's
/// programs exactly the same inputs, construction included. Units stand
/// still on their pads for the first 40 ticks, so nothing but those
/// identities differs between the runs.
#[test]
fn program_inputs_disclose_no_field_name_gate_number_entrant_or_seed() {
    let ticks = 40;
    let base = inputs(Field::crossroads(), [(1, 1), (2, 3)], 7, ticks);
    assert!(base.iter().any(|l| l.starts_with("setup ")));
    assert!(base.iter().any(|l| l.starts_with("view ")));

    let mut renamed = Field::crossroads();
    renamed.name = "somewhere else".into();
    // Gate numbers are labels: renumber every gate, keeping its geometry.
    for g in &mut renamed.gates {
        g.number += 40;
    }
    let other = inputs(renamed, [(9_000, 41), (17, 43)], 20_261_219, ticks);
    assert_eq!(base.len(), other.len());
    for (a, b) in base.iter().zip(&other) {
        assert_eq!(a, b);
    }
}
