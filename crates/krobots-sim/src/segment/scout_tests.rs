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
use crate::orders::ScoutOrder;
use crate::reference;
use crate::unit::UnitChoice;
use krobots_api::catalogue::SizeClass;
use krobots_api::maths;
use krobots_api::sensing::UnitState;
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
    /// For a declaration fault: whether it is the declaration after an
    /// execution (true) or the one straight after construction (false).
    static DECLARE_AFTER_CALL: Cell<bool> = const { Cell::new(false) };
    /// Construction attempts: by the test scout factory, and by the
    /// [`Counted`] team factories.
    static SCOUT_BUILDS: Cell<u32> = const { Cell::new(0) };
    static TEAM_BUILDS: Cell<u32> = const { Cell::new(0) };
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
        called: false,
        after_call: DECLARE_AFTER_CALL.with(Cell::get),
        inner: krobots_scout::ScoutController::new(setup),
    })
}

struct Faulty {
    k: usize,
    plan: Option<(Operation, u32, usize)>,
    /// The current tick: the deployment tick, then each call's.
    tick: u32,
    /// Whether the controller has been called.
    called: bool,
    /// Which declaration on the planned tick fails.
    after_call: bool,
    inner: krobots_scout::ScoutController,
}

impl Controller for Faulty {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        self.tick = view.tick;
        self.called = true;
        if self.plan == Some((Operation::Controller, view.tick, self.k)) {
            panic!("scout execution");
        }
        self.inner.command(view, draws)
    }
    fn replay_state(&self) -> Vec<u64> {
        if self.plan == Some((Operation::DeclareController, self.tick, self.k))
            && self.called == self.after_call
        {
            if self.called {
                panic!("scout declaration after execution");
            }
            panic!("scout declaration after construction");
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
    DECLARE_AFTER_CALL.with(|c| c.set(false));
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
/// happened, recorded against `scout-2`; the lowest gate is reported when
/// both teams' scouts fail in the same phase.
#[test]
fn a_fixed_controller_failure_is_a_league_failure() {
    for (operation, tick, k, after_call, message) in [
        // Roster position 2 deploys on tick 4 in both teams.
        (
            Operation::BuildController,
            4,
            2,
            false,
            "scout construction",
        ),
        // Position 1 deploys on tick 2 and is first called on tick 2: its
        // declaration straight after construction, and the one after
        // that first execution, on the same tick.
        (
            Operation::DeclareController,
            2,
            1,
            false,
            "scout declaration after construction",
        ),
        (
            Operation::DeclareController,
            2,
            1,
            true,
            "scout declaration after execution",
        ),
        (Operation::Controller, 30, 0, false, "scout execution"),
        (
            Operation::DeclareController,
            31,
            3,
            true,
            "scout declaration after execution",
        ),
    ] {
        let mut s = segment(Some((operation, tick, k)), None);
        DECLARE_AFTER_CALL.with(|c| c.set(after_call));
        play_out(&mut s);
        let f = s.failure().expect("failed").clone();
        assert_eq!(
            (f.tick, f.gate, f.operation, f.roster_index),
            (tick, 1, operation, Some(k)),
            "{operation:?} {after_call}"
        );
        assert_eq!(f.program.as_deref(), Some("scout-2"));
        assert!(f.league);
        assert!(f.message.contains(message), "{}", f.message);
        // A construction-time declaration fault places nothing from that
        // phase; an execution-time one fails after the unit was placed.
        if (operation, after_call) == (Operation::DeclareController, false) {
            assert!(!s.units.iter().any(|u| u.roster_index == k && u.team.0 == 1));
        }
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
    assert_eq!(f.program.as_deref(), Some("scout-2"));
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

/// A team whose factory panics at roster position `fail` (if any), counting
/// every call made to it.
struct Counted {
    fail: Option<usize>,
}

impl TeamProgram for Counted {
    fn name(&self) -> &str {
        "counted"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        TEAM_BUILDS.with(|c| c.set(c.get() + 1));
        if self.fail == Some(setup.roster_index) {
            panic!("team factory");
        }
        Box::new(StillUnit {
            k: setup.roster_index,
            panic: None,
        })
    }
}

fn counting_scout(setup: &UnitSetup) -> Box<dyn Controller> {
    SCOUT_BUILDS.with(|c| c.set(c.get() + 1));
    Box::new(krobots_scout::ScoutController::new(setup))
}

/// B1 (ruleset 8, K1): with every unit deploying on tick 0, a team factory
/// failing at roster position 0 is never invoked again for that team's
/// position 2, but the fixed controller is still built for its scout at
/// position 1, and the other team's factory still runs for both of its
/// units. The same attempts are made, and the same failure reported, with
/// the teams stored in either order.
#[test]
fn a_team_factory_failure_does_not_skip_a_later_scout_at_its_gate() {
    let roster = || {
        Roster::from_groups(
            "Factory order",
            vec![
                (1, reference::skirmisher()),
                (1, UnitChoice::Scout),
                (1, reference::skirmisher()),
            ],
        )
    };
    for reversed in [false, true] {
        SCOUT_BUILDS.with(|c| c.set(0));
        TEAM_BUILDS.with(|c| c.set(0));
        let mut rules = Rules::ref9();
        rules.params.deployment_interval = 0;
        let mut entries = vec![
            TeamEntry {
                entrant: 11,
                gate: 1,
                roster: roster(),
                program: Box::new(Counted { fail: Some(0) }),
            },
            TeamEntry {
                entrant: 22,
                gate: 2,
                roster: roster(),
                program: Box::new(Counted { fail: None }),
            },
        ];
        if reversed {
            entries.reverse();
        }
        let mut s = Segment::new(rules, Field::crossroads(), entries, 5).expect("valid");
        s.scout_factory = counting_scout;
        s.step();
        let f = s.failure().expect("failed").clone();
        assert_eq!(
            (f.tick, f.gate, f.operation, f.roster_index, f.league),
            (0, 1, Operation::BuildController, Some(0), false),
            "reversed {reversed}"
        );
        assert_eq!(f.program.as_deref(), Some("counted"));
        // Gate 1: position 0 only (position 2 is never asked); gate 2:
        // positions 0 and 2. Both scouts are built.
        assert_eq!(TEAM_BUILDS.with(Cell::get), 3, "reversed {reversed}");
        assert_eq!(SCOUT_BUILDS.with(Cell::get), 2, "reversed {reversed}");
        assert!(s.units.is_empty());
    }
}

// ------------------------------- the fixed controller in play (§12) ---

/// The fixed controller and its uncached reference, run side by side: every
/// call must give the same command and the same declared state (scout-2
/// §9: "The build compares the cached implementation against an uncached
/// one, declared state included").
struct Twin {
    cached: krobots_scout::ScoutController,
    uncached: krobots_scout::ScoutController,
}

fn twin(setup: &UnitSetup) -> Box<dyn Controller> {
    Box::new(Twin {
        cached: krobots_scout::ScoutController::new(setup),
        uncached: krobots_scout::ScoutController::uncached(setup),
    })
}

impl Controller for Twin {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let a = self.cached.command(view, draws);
        let b = self.uncached.command(view, draws);
        assert_eq!(
            (a.target_speed.to_bits(), a.turn.to_bits()),
            (b.target_speed.to_bits(), b.turn.to_bits()),
            "tick {} scout {}",
            view.tick,
            view.me.roster_index
        );
        assert_eq!(self.cached.replay_state(), self.uncached.replay_state());
        a
    }
    fn replay_state(&self) -> Vec<u64> {
        self.cached.replay_state()
    }
}

/// A team whose own units hold still (and, with `draws`, draw a word on
/// every call) and whose coach gives scripted orders.
struct Scripted {
    name: &'static str,
    draws: bool,
    script: Vec<(u32, usize, Order)>,
}

struct Drawing {
    draws: bool,
}

impl Controller for Drawing {
    fn command(&mut self, _: &View, d: &mut dyn Draws) -> MoveCommand {
        if self.draws {
            d.next_u64();
        }
        MoveCommand::default()
    }
}

struct ScriptCoach {
    script: Vec<(u32, usize, Order)>,
}

impl Coach for ScriptCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws) {
        for (t, k, o) in &self.script {
            if *t == view.tick {
                slots[*k] = Some(*o);
            }
        }
    }
}

impl TeamProgram for Scripted {
    fn name(&self) -> &str {
        self.name
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        assert_ne!(setup.spec.kind, UnitKind::Scout);
        Box::new(Drawing { draws: self.draws })
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(ScriptCoach {
            script: self.script.clone(),
        }))
    }
}

fn go(x: f64, y: f64, keep_away: bool) -> Order {
    Order::Scout(ScoutOrder::GoTo {
        point: Vec2::new(x, y),
        keep_away,
    })
}

/// Swarm at gate 1 with `script`, against Swarm at gate 2 with
/// `opponent`, every scout running the twin.
fn scripted(
    script: Vec<(u32, usize, Order)>,
    opponent: Vec<(u32, usize, Order)>,
    name: &'static str,
    draws: bool,
) -> Segment {
    let entry = |gate, entrant, script| TeamEntry {
        entrant,
        gate,
        roster: reference::swarm(),
        program: Box::new(Scripted {
            name,
            draws,
            script,
        }),
    };
    let mut s = Segment::new(
        Rules::ref9(),
        Field::crossroads(),
        vec![entry(1, 1, script), entry(2, 2, opponent)],
        9,
    )
    .expect("valid");
    s.scout_factory = twin;
    s
}

fn unit(s: &Segment, gate: u32, k: usize) -> UnitSummary {
    s.units()
        .into_iter()
        .find(|u| u.gate == gate && u.roster_index == k)
        .expect("deployed")
}

/// Deployment on a previously observed closed friendly pad, in play (B2):
/// Scout net at gate 1, its scout 0 sent east from its pad at (195, 405),
/// leaves protection on tick 10 and on tick 11 sees scout 6's pad at
/// (165, 465) closed (it opens on tick 12). Scout 6 deploys on that pad on
/// tick 12 while pads 7 and later remain closed, and leaves it for its
/// destination.
#[test]
fn a_scout_deploys_off_a_pad_an_earlier_scout_saw_closed() {
    let pad6 = Vec2::new(165.0, 465.0);
    let d6 = Vec2::new(300.0, 560.0);
    let program = |script| -> Box<dyn TeamProgram> {
        Box::new(Scripted {
            name: "net",
            draws: false,
            script,
        })
    };
    let mut s = Segment::new(
        Rules::ref9(),
        Field::crossroads(),
        vec![
            TeamEntry {
                entrant: 1,
                gate: 1,
                roster: reference::scout_net(),
                program: program(vec![
                    (0, 0, go(400.0, 405.0, false)),
                    (0, 6, go(d6.x, d6.y, false)),
                ]),
            },
            TeamEntry {
                entrant: 3,
                gate: 3,
                roster: reference::swarm(),
                program: program(Vec::new()),
            },
        ],
        9,
    )
    .expect("valid");
    s.scout_factory = twin;
    let gate1 = |s: &Segment| s.teams.iter().position(|t| t.id.0 == 1).unwrap();
    {
        let team = &s.teams[gate1(&s)];
        assert_eq!(team.entries[0].pad, Vec2::new(195.0, 405.0));
        assert_eq!(team.entries[6].pad, pad6);
        assert_eq!(team.entries[6].deploys_on, 12);
    }
    while s.tick() < 12 {
        s.step();
    }
    // After tick 11: the team picture records pad 6 seen closed, never open.
    let team = &s.teams[gate1(&s)];
    let seen = team
        .view
        .pads
        .iter()
        .find(|p| p.disc.centre == pad6)
        .expect("pad 6 observed");
    assert_eq!((seen.seen_closed, seen.seen_open), (11, None));
    // Tick 12: scout 6 deploys there, later pads still closed.
    s.step();
    assert!(team_entries_later_closed(&s, 12));
    assert!(s.units.iter().any(|u| u.team.0 == 1 && u.roster_index == 6));
    while s.tick() < 400 {
        s.step();
    }
    assert!(s.failure().is_none());
    let u = unit(&s, 1, 6);
    assert!(u.pos.dist(d6) <= 0.5 && u.speed == 0.0, "{:?}", u.pos);
}

/// Whether gate 1's pads deploying after `t` remain to be opened.
fn team_entries_later_closed(s: &Segment, t: u32) -> bool {
    let team = s.teams.iter().find(|t| t.id.0 == 1).unwrap();
    team.entries.iter().filter(|e| e.deploys_on > t).count() >= 10
}

thread_local! {
    /// Gate 1 scout 0's calls under [`recording`]: tick, the order in its
    /// view, its command, and the command the same controller state would
    /// give under the original order.
    static CALLS: std::cell::RefCell<Vec<(u32, Order, MoveCommand, MoveCommand)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The twin, recording gate 1's scout 0 (its gate rectangle starts at
/// x = 30).
struct Recording {
    inner: Twin,
    gate1_scout0: bool,
    original: Order,
}

fn recording(setup: &UnitSetup) -> Box<dyn Controller> {
    Box::new(Recording {
        inner: Twin {
            cached: krobots_scout::ScoutController::new(setup),
            uncached: krobots_scout::ScoutController::uncached(setup),
        },
        gate1_scout0: setup.roster_index == 0 && setup.arena.gate.min.x == 30.0,
        original: go(600.0, 600.0, false),
    })
}

impl Controller for Recording {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let mut other = self.inner.uncached.clone();
        let c = self.inner.command(view, draws);
        if self.gate1_scout0 {
            let original = self.original;
            let alt = other.command(
                &View {
                    order: &original,
                    ..*view
                },
                draws,
            );
            CALLS.with(|l| l.borrow_mut().push((view.tick, *view.order, c, alt)));
        }
        c
    }
    fn replay_state(&self) -> Vec<u64> {
        self.inner.replay_state()
    }
}

/// A replacement accepted during a stun is acted on at reboot (B5, §12):
/// gate 1's scout 0, travelling to (600, 600), is stunned on tick 30; the
/// coach replaces its order on tick 40; it is not called while stunned,
/// and its first call, on the reboot tick, acts on the replacement.
#[test]
fn a_replacement_during_a_stun_is_acted_on_at_reboot() {
    CALLS.with(|l| l.borrow_mut().clear());
    let back = go(250.0, 470.0, false);
    let mut s = scripted(
        vec![(0, 0, go(600.0, 600.0, false)), (40, 0, back)],
        Vec::new(),
        "a",
        false,
    );
    s.scout_factory = recording;
    s.script_hits([ScriptedHit {
        tick: 30,
        gate: 1,
        roster_index: 0,
        power: 99,
    }]);
    while s.tick() < 400 {
        s.step();
    }
    assert!(s.failure().is_none());
    let life: Vec<(u32, Change)> = s
        .events()
        .iter()
        .filter(|e| e.gate == 1 && e.roster_index == 0)
        .map(|e| (e.tick, e.change))
        .collect();
    let reboot = life
        .iter()
        .find(|e| e.1 == Change::Rebooted)
        .expect("rebooted")
        .0;
    assert_eq!(life[0], (30, Change::Stunned));
    assert!(s.order_records().iter().any(|r| r.tick == 40
        && r.gate == 1
        && r.roster_index == 0
        && r.order == back
        && r.outcome == crate::orders::OrderOutcome::Accepted));
    let calls = CALLS.with(|l| l.borrow().clone());
    // Called up to and on the stun's tick (hits land after the call), then
    // not until the reboot tick.
    assert!(
        calls.iter().all(|c| c.0 <= 30 || c.0 >= reboot),
        "{:?}",
        calls.iter().map(|c| c.0).collect::<Vec<_>>()
    );
    let first = calls.iter().find(|c| c.0 >= reboot).expect("called again");
    assert_eq!(first.0, reboot);
    assert_eq!(first.1, back, "the replacement is in its view");
    assert_ne!(first.2, first.3, "and its command follows it");
    let u = unit(&s, 1, 0);
    assert!(u.pos.dist(Vec2::new(250.0, 470.0)) <= 0.5, "{:?}", u.pos);
}

/// Head-on friendly traffic: two scouts sent through each other's places
/// along one line meet, sort it out by right of way and contact blocks,
/// and both arrive.
#[test]
fn head_on_scouts_both_arrive() {
    let (west, east) = (Vec2::new(260.0, 500.0), Vec2::new(540.0, 500.0));
    let mut s = scripted(
        vec![
            (0, 0, go(west.x, west.y, false)),
            (0, 1, go(east.x, east.y, false)),
            (400, 0, go(east.x, east.y, false)),
            (400, 1, go(west.x, west.y, false)),
        ],
        Vec::new(),
        "a",
        false,
    );
    let mut closest = f64::INFINITY;
    while s.tick() < 1400 {
        s.step();
        if s.tick() > 400 {
            closest = maths::min(closest, unit(&s, 1, 0).pos.dist(unit(&s, 1, 1).pos));
        }
    }
    assert!(closest <= 7.0, "they met: {closest}");
    let (a, b) = (unit(&s, 1, 0), unit(&s, 1, 1));
    assert!(a.pos.dist(east) <= 0.5 && a.speed == 0.0, "{:?}", a.pos);
    assert!(b.pos.dist(west) <= 0.5 && b.speed == 0.0, "{:?}", b.pos);
}

/// The scouts of both teams roam with keep-away on and off near each
/// other's.
fn roaming() -> Vec<(u32, usize, Order)> {
    vec![
        (0, 0, go(600.0, 600.0, true)),
        (0, 1, go(600.0, 300.0, false)),
        (0, 2, go(450.0, 470.0, true)),
        (100, 3, go(700.0, 820.0, false)),
        (200, 0, Order::Scout(ScoutOrder::Recall)),
        (200, 2, go(450.0, 470.0, false)),
    ]
}

/// Cached and uncached agree on every call (the twin) under reordered
/// storage; the scouts draw nothing; and the result is independent of the
/// order units are stored in. A segment-prefix comparison: the first 400
/// ticks.
#[test]
fn cached_and_uncached_agree_under_reordered_storage() {
    let run = |key: Option<u64>| {
        let mut s = scripted(roaming(), roaming(), "a", false);
        while s.tick() < 400 {
            if let Some(k) = key {
                s.permute_units(k ^ u64::from(s.tick()));
            }
            s.step();
        }
        assert!(s.failure().is_none());
        // No scout has a stream; nothing was drawn for one.
        assert!(s.draws().is_empty(), "nobody drew");
        s
    };
    let plain = run(None);
    let shuffled = run(Some(0x5eed));
    assert_eq!(plain.state_hash(), shuffled.state_hash());
    assert_eq!(plain.controller_states(), shuffled.controller_states());
    // Every ordered scout (positions 0 to 3 of both teams) went somewhere:
    // more than 50 m from its launch pad by tick 400.
    let mut moved = 0;
    for team in &plain.teams {
        for u in plain.units.iter().filter(|u| u.team == team.id) {
            if u.roster_index < 4 {
                let pad = team.entries[u.roster_index].pad;
                assert!(
                    u.body.pos.dist(pad) > 50.0,
                    "gate {} scout {} stayed near its pad",
                    team.id.0,
                    u.roster_index
                );
                moved += 1;
            }
        }
    }
    assert_eq!(moved, 8);
}

/// Identical behaviour across team programs: two programs that differ in
/// name and in their own controllers' draws, giving the same orders, field
/// scouts that do exactly the same. A segment-prefix comparison: the first
/// 300 ticks.
#[test]
fn the_fixed_controller_is_the_same_under_any_team_program() {
    let run = |name, draws| {
        let mut s = scripted(roaming(), roaming(), name, draws);
        let mut trace = Vec::new();
        while s.tick() < 300 {
            s.step();
            trace.push(
                s.units()
                    .iter()
                    .filter(|u| u.roster_index < 6)
                    .map(|u| (u.gate, u.roster_index, u.pos.x.to_bits(), u.pos.y.to_bits()))
                    .collect::<Vec<_>>(),
            );
        }
        (trace, s.controller_states(), s.draws().len())
    };
    let (a, states_a, draws_a) = run("alpha", false);
    let (b, states_b, draws_b) = run("beta", true);
    assert_eq!(draws_a, 0);
    assert!(draws_b > 0, "beta's own controllers drew");
    assert_eq!(a, b);
    // The scouts' declared states agree (the others declare nothing).
    assert_eq!(states_a, states_b);
}

// ------------------------------------------- the benchmark (§12) ---

/// Which team a timed scout belongs to: its own gate rectangle's corner.
type TeamKey = (u64, u64);

thread_local! {
    /// Every timed scout call's duration, in nanoseconds.
    static TIMINGS: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Per team, the keep-away-enabled scout calls whose picture held a
    /// moving non-XS enemy observed on that call's own tick.
    static FRESH_MOVING: std::cell::RefCell<BTreeMap<TeamKey, u64>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// A scout controller, cached or not, with every call timed.
struct Timed {
    scout: krobots_scout::ScoutController,
    team: TeamKey,
}

impl Controller for Timed {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let start = std::time::Instant::now();
        let c = self.scout.command(view, draws);
        let ns = start.elapsed().as_nanos() as u64;
        TIMINGS.with(|t| t.borrow_mut().push(ns));
        // Counted outside the timed call.
        let keep_away = matches!(
            view.order,
            Order::Scout(ScoutOrder::GoTo {
                keep_away: true,
                ..
            })
        );
        let fresh_moving = view.picture.contacts.iter().any(|o| {
            o.size != SizeClass::XS
                && matches!(o.state, UnitState::Active { .. })
                && o.tick == view.tick
                && o.velocity != Vec2::default()
        });
        FRESH_MOVING.with(|m| {
            let mut m = m.borrow_mut();
            let n = m.entry(self.team).or_insert(0);
            if keep_away && fresh_moving {
                *n += 1;
            }
        });
        c
    }
    fn replay_state(&self) -> Vec<u64> {
        self.scout.replay_state()
    }
}

fn team_key(setup: &UnitSetup) -> TeamKey {
    let g = setup.arena.gate.min;
    (g.x.to_bits(), g.y.to_bits())
}

fn timed_cached(setup: &UnitSetup) -> Box<dyn Controller> {
    Box::new(Timed {
        scout: krobots_scout::ScoutController::new(setup),
        team: team_key(setup),
    })
}

fn timed_uncached(setup: &UnitSetup) -> Box<dyn Controller> {
    Box::new(Timed {
        scout: krobots_scout::ScoutController::uncached(setup),
        team: team_key(setup),
    })
}

/// Every scout of a Scout net team sent to a fresh pseudo-random point of
/// the field every 200 ticks, keep-away on for the even roster positions.
fn waypoints(seed: u64, ticks: u32) -> Vec<(u32, usize, Order)> {
    let mut x = seed;
    let mut next = move || {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut script = Vec::new();
    for t in (0..ticks).step_by(200) {
        for k in 0..10 {
            let p = (50.0 + 1300.0 * next(), 50.0 + 800.0 * next());
            script.push((t, k, go(p.0, p.1, k % 2 == 0)));
        }
    }
    script
}

/// Scout net's roster positions that patrol in the moving-threat run: six
/// of its thirteen Minimum armed units (Astra's sprint 009 review, ruling
/// 1). The other seven hold.
const PATROLS: std::ops::Range<usize> = 10..16;

/// A Minimum armed unit patrolling between opposite quarters of the field,
/// deterministically and without firing or drawing: patrol `i` (0 to 5)
/// crosses horizontally (even `i`) or vertically (odd `i`) on its own line,
/// the lines staggered across the field and the starting end alternating
/// with the patrol and the gate. On arrival it reverses; after 100 ticks
/// without coming 1 m closer to its waypoint it moves to another line, 60 m
/// on, and keeps crossing.
struct Patrol {
    i: usize,
    gate: u64,
    width: f64,
    height: f64,
    /// Lines moved on after a stall.
    shift: u32,
    /// Which end it is heading for.
    outbound: bool,
    /// The nearest it has come to the current waypoint, and when.
    best: f64,
    since: u32,
}

impl Patrol {
    fn new(i: usize, gate: u64, arena: &Arena) -> Self {
        Self {
            i,
            gate,
            width: arena.width,
            height: arena.height,
            shift: 0,
            outbound: (i as u64 + gate).is_multiple_of(2),
            best: f64::INFINITY,
            since: 0,
        }
    }

    /// The current waypoint: a quarter of the field in from one edge, on
    /// the patrol's line.
    fn waypoint(&self) -> Vec2 {
        let j = (self.i / 2) as f64;
        let shift = 60.0 * f64::from(self.shift);
        if self.i.is_multiple_of(2) {
            let span = self.height - 200.0;
            let y = 100.0 + (self.height * (j + 1.0) / 4.0 - 100.0 + shift).rem_euclid(span);
            let x = if self.outbound {
                self.width * 0.875
            } else {
                self.width * 0.125
            };
            Vec2::new(x, y)
        } else {
            let span = self.width - 200.0;
            let x = 100.0 + (self.width * (j + 1.0) / 4.0 - 100.0 + shift).rem_euclid(span);
            let y = if self.outbound {
                self.height * 0.875
            } else {
                self.height * 0.125
            };
            Vec2::new(x, y)
        }
    }

    fn restart(&mut self, tick: u32) {
        self.best = f64::INFINITY;
        self.since = tick;
    }
}

impl Controller for Patrol {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        let me = view.me;
        if self.best.is_infinite() {
            self.since = view.tick;
        }
        let mut w = self.waypoint();
        if me.pos.dist(w) <= 10.0 {
            self.outbound = !self.outbound;
            self.restart(view.tick);
            w = self.waypoint();
        }
        let d = me.pos.dist(w);
        if d < self.best - 1.0 {
            self.best = d;
            self.since = view.tick;
        } else if view.tick - self.since >= 100 {
            self.shift += 1;
            self.restart(view.tick);
            w = self.waypoint();
        }
        let Some(h) = krobots_api::helpers::heading_to(me.pos, w) else {
            return MoveCommand::default();
        };
        let delta = krobots_api::helpers::signed_turn(me.heading, h);
        let omega = view.spec.turn_rate;
        MoveCommand {
            target_speed: if delta.abs() > omega {
                0.0
            } else {
                view.spec.top_speed
            },
            turn: maths::clamp(delta, -omega, omega),
        }
    }
    fn replay_state(&self) -> Vec<u64> {
        vec![
            u64::from(self.shift),
            u64::from(self.outbound),
            self.best.to_bits(),
            u64::from(self.since),
            self.gate,
        ]
    }
}

/// Scout net with the benchmark's scout orders, and either every Minimum
/// armed unit holding or six of them patrolling.
struct Net {
    gate: u64,
    script: Vec<(u32, usize, Order)>,
    patrols: bool,
}

impl TeamProgram for Net {
    fn name(&self) -> &str {
        "net"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        assert_ne!(setup.spec.kind, UnitKind::Scout);
        if self.patrols && PATROLS.contains(&setup.roster_index) {
            Box::new(Patrol::new(
                setup.roster_index - PATROLS.start,
                self.gate,
                setup.arena,
            ))
        } else {
            Box::new(Drawing { draws: false })
        }
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(ScriptCoach {
            script: self.script.clone(),
        }))
    }
}

/// The benchmark with ten scouts a team (scout-2 §12): three Scout net
/// teams on Crossroads, thirty scouts roaming the field under orders
/// renewed every 200 ticks, half of them with keep-away. It prints the
/// cost of the scouts' calls, cached for the whole segment and cached and
/// uncached for its first 1000 ticks, twice: first the baseline, in which
/// every other unit holds still; then with moving threats, in which six of
/// each team's Minimum armed units patrol ([`Patrol`]; sprint 009, Astra's
/// ruling 1: under `scout-2` the scouts are no threat to each other, so the
/// baseline exercises keep-away only against stationary units). For each
/// run it counts, per team, the keep-away-enabled scout calls whose
/// picture held a moving non-XS enemy observed on that tick, and requires
/// that count positive for every team in the moving-threat runs. Nobody
/// fires and no program draws. Release build only:
/// `cargo test --release -p krobots-sim ten_scouts -- --ignored --nocapture`.
#[test]
#[ignore = "a benchmark: run it in release, by name"]
fn ten_scouts_a_team_benchmark() {
    let run = |factory: crate::segment::ScoutFactory, ticks: u32, patrols: bool| {
        TIMINGS.with(|t| t.borrow_mut().clear());
        FRESH_MOVING.with(|m| m.borrow_mut().clear());
        let team = |gate: u32| TeamEntry {
            entrant: u64::from(gate),
            gate,
            roster: reference::scout_net(),
            program: Box::new(Net {
                gate: u64::from(gate),
                script: waypoints(u64::from(gate), ticks),
                patrols,
            }),
        };
        let mut s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![team(1), team(2), team(3)],
            1,
        )
        .expect("valid");
        s.scout_factory = factory;
        let start = std::time::Instant::now();
        while !s.finished() && s.tick() < ticks {
            s.step();
        }
        let wall = start.elapsed();
        assert!(s.failure().is_none());
        assert!(s.shots().is_empty(), "nobody fires");
        assert!(s.draws().is_empty(), "nobody draws");
        let mut ns = TIMINGS.with(|t| t.borrow().clone());
        ns.sort_unstable();
        let total: u64 = ns.iter().sum();
        let pick = |q: f64| ns[((ns.len() - 1) as f64 * q) as usize] as f64 / 1000.0;
        let fresh: Vec<u64> = FRESH_MOVING.with(|m| m.borrow().values().copied().collect());
        println!(
            "{} ticks: wall {:.2} s, scout calls {}, in scout calls {:.2} s \
             ({:.0}% of wall), per call mean {:.1} us, median {:.1} us, \
             p99 {:.1} us, max {:.1} us; keep-away calls with a fresh moving \
             non-XS enemy, by team: {fresh:?}; final state hash {:#018x}",
            s.tick(),
            wall.as_secs_f64(),
            ns.len(),
            total as f64 / 1e9,
            100.0 * total as f64 / 1e9 / wall.as_secs_f64(),
            total as f64 / ns.len() as f64 / 1000.0,
            pick(0.5),
            pick(0.99),
            pick(1.0),
            s.state_hash(),
        );
        if patrols {
            assert_eq!(fresh.len(), 3, "every team's scouts were called");
            assert!(
                fresh.iter().all(|&n| n > 0),
                "every team met a moving threat: {fresh:?}"
            );
        }
    };
    for (patrols, label) in [(false, "baseline"), (true, "moving threats")] {
        println!("{label}, cached:");
        run(timed_cached, 6000, patrols);
        println!("{label}, cached, first 1000 ticks:");
        run(timed_cached, 1000, patrols);
        println!("{label}, uncached, first 1000 ticks:");
        run(timed_uncached, 1000, patrols);
    }
}
