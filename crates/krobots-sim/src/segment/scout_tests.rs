//! The XS spec scout's fixed controller in the simulator (sprint 007):
//! who builds it, and a league failure (ruleset v12 §8 [council], sprint
//! 007 checkpoint 1 ruling 3): "The fixed scout controller is a league
//! program. Its construction, execution and replay-state declaration are
//! subject to the same failed-run rules as team programs. Record a failure
//! of that controller against its released controller version, with the
//! gate, roster position, operation and tick. It is a league failure and
//! incurs no team fault or penalty. The run supplies no competitive result
//! or placement."

use super::*;
use crate::field::Field;
use crate::reference;
use std::cell::Cell;

/// A team whose controllers stand still, one of which may panic.
struct Still {
    /// A team controller panics in `command` on this tick, at this roster
    /// position.
    panic: Option<(u32, usize)>,
}

struct StillUnit {
    k: usize,
    panic: Option<(u32, usize)>,
}

impl Controller for StillUnit {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        if self.panic == Some((view.tick, self.k)) {
            panic!("team controller");
        }
        MoveCommand::default()
    }
}

impl TeamProgram for Still {
    fn name(&self) -> &str {
        "still"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        assert_ne!(
            setup.spec.kind,
            UnitKind::Scout,
            "a team's factory is never asked for an XS controller"
        );
        Box::new(StillUnit {
            k: setup.roster_index,
            panic: self.panic,
        })
    }
}

thread_local! {
    /// Where the test scout factory fails: an operation, a tick and a roster
    /// position (every team's scout at that position).
    static SCOUT_PANIC: Cell<Option<(Operation, u32, usize)>> = const { Cell::new(None) };
}

/// The fixed controller, failing where [`SCOUT_PANIC`] says.
fn faulty_scout(setup: &UnitSetup) -> Box<dyn Controller> {
    let plan = SCOUT_PANIC.with(Cell::get);
    let k = setup.roster_index;
    let deploys = setup.roster[k].deploys_on;
    if plan == Some((Operation::BuildController, deploys, k)) {
        panic!("scout construction");
    }
    Box::new(Faulty {
        k,
        plan,
        tick: deploys,
        inner: krobots_scout::ScoutController::new(setup),
    })
}

struct Faulty {
    k: usize,
    plan: Option<(Operation, u32, usize)>,
    /// The current tick: the deployment tick, then each call's.
    tick: u32,
    inner: krobots_scout::ScoutController,
}

impl Controller for Faulty {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        self.tick = view.tick;
        if self.plan == Some((Operation::Controller, view.tick, self.k)) {
            panic!("scout execution");
        }
        self.inner.command(view, draws)
    }
    fn replay_state(&self) -> Vec<u64> {
        if self.plan == Some((Operation::DeclareController, self.tick, self.k)) {
            panic!("scout declaration");
        }
        self.inner.replay_state()
    }
}

/// Balanced at gate 1 (scouts at roster positions 0 to 3, deploying on
/// ticks 0, 2, 4, 6; its Trooper at 4 on tick 8) against Swarm at gate 3
/// (scouts at 0 to 5), both standing still.
fn segment(
    scout_panic: Option<(Operation, u32, usize)>,
    team_panic: Option<(u32, usize)>,
) -> Segment {
    SCOUT_PANIC.with(|c| c.set(scout_panic));
    let entry = |gate, entrant, roster| TeamEntry {
        entrant,
        gate,
        roster,
        program: Box::new(Still { panic: team_panic }),
    };
    let mut s = Segment::new(
        Rules::ref9(),
        Field::crossroads(),
        vec![
            entry(1, 11, reference::balanced()),
            entry(3, 33, reference::swarm()),
        ],
        5,
    )
    .expect("valid");
    s.scout_factory = faulty_scout;
    s
}

fn play_out(s: &mut Segment) {
    while !s.finished() && s.tick() < 100 {
        s.step();
    }
}

/// Every scout runs the fixed controller and none has a random stream (A6):
/// only the team-written controllers of each roster have one.
#[test]
fn scouts_run_the_fixed_controller_without_a_stream() {
    let mut s = segment(None, None);
    play_out(&mut s);
    assert!(s.failure().is_none());
    for team in &s.teams {
        for (k, e) in team.entries.iter().enumerate() {
            let has_stream = team.streams[k].is_some();
            assert_eq!(has_stream, e.spec.kind != UnitKind::Scout, "{k}");
        }
    }
    let scouts: Vec<(u64, usize)> = s
        .teams
        .iter()
        .flat_map(|t| {
            t.entries
                .iter()
                .filter(|e| e.spec.kind == UnitKind::Scout)
                .map(move |e| (t.entrant, e.roster_index))
        })
        .collect();
    assert!(!scouts.is_empty());
    for (entrant, role, _) in s.stream_positions() {
        if let Role::Controller(k) = role {
            assert!(!scouts.contains(&(entrant, k)), "scout {k} has a stream");
        }
    }
    // Every scout's declared state is the fixed controller's: after its
    // calls, the previous call is declared.
    for u in s
        .units
        .iter()
        .filter(|u| s.team(u.team).roster.units[u.roster_index].kind == UnitKind::Scout)
    {
        assert_eq!(u.declared[0], 1, "a scout declares its last call");
    }
}

/// Each league failure operation, at the gate, roster position and tick it
/// happened, recorded against `scout-1`; the lowest gate is reported when
/// both teams' scouts fail in the same phase.
#[test]
fn a_fixed_controller_failure_is_a_league_failure() {
    for (operation, tick, k) in [
        // Roster position 2 deploys on tick 4 in both teams.
        (Operation::BuildController, 4, 2),
        // Its declaration straight after construction.
        (Operation::DeclareController, 2, 1),
        (Operation::Controller, 30, 0),
        // Its declaration after an execution.
        (Operation::DeclareController, 31, 3),
    ] {
        let mut s = segment(Some((operation, tick, k)), None);
        play_out(&mut s);
        let f = s.failure().expect("failed").clone();
        assert_eq!(
            (f.tick, f.gate, f.operation, f.roster_index),
            (tick, 1, operation, Some(k)),
            "{operation:?}"
        );
        assert_eq!(f.program.as_deref(), Some("scout-1"));
        assert!(f.league);
        assert!(!f.message.is_empty());
        assert_eq!(s.tick(), tick, "the failed tick is not completed");
        assert!(!s.scored());
        assert!(s.ending().is_none());
    }
}

/// A league failure and a team failure in the same phase: the lowest gate
/// and then roster position is reported, whichever program failed, and a
/// team failure stays the team's.
#[test]
fn league_and_team_failures_are_selected_canonically() {
    // Balanced's Trooper (4) and its scout at 0 both fail on tick 30: the
    // scout's is reported.
    let mut s = segment(Some((Operation::Controller, 30, 0)), Some((30, 4)));
    play_out(&mut s);
    let f = s.failure().unwrap().clone();
    assert_eq!((f.gate, f.roster_index, f.league), (1, Some(0), true));
    assert_eq!(f.program.as_deref(), Some("scout-1"));
    // The Trooper alone: the team's program.
    let mut s = segment(None, Some((30, 4)));
    play_out(&mut s);
    let f = s.failure().unwrap().clone();
    assert_eq!((f.gate, f.roster_index, f.league), (1, Some(4), false));
    assert_eq!(f.program.as_deref(), Some("still"));
    // A team failure at a lower gate than a league failure in the same
    // phase: Balanced's Trooper (gate 1, position 4) and Swarm's scout at
    // position 5 (gate 3). Gate 1 is reported, and it is the team's.
    let mut s = segment(Some((Operation::Controller, 30, 5)), Some((30, 4)));
    play_out(&mut s);
    let f = s.failure().unwrap().clone();
    assert_eq!((f.gate, f.roster_index, f.league), (1, Some(4), false));
}

/// A scout's construction failing does not stop its team's other
/// constructions in that phase, nor another team's: every attempt is made,
/// and the run fails on the lowest.
#[test]
fn a_scout_construction_failure_leaves_other_attempts_independent() {
    let mut s = segment(Some((Operation::BuildController, 0, 0)), None);
    s.step();
    let f = s.failure().unwrap().clone();
    assert_eq!(
        (f.tick, f.gate, f.operation, f.roster_index, f.league),
        (0, 1, Operation::BuildController, Some(0), true)
    );
    // Nothing from the failed phase was placed.
    assert!(s.units.is_empty());
}
