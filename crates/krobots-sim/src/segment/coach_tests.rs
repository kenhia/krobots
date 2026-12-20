//! The coach, orders, refusal notices, random streams, records and failed
//! runs (sprint 006 checkpoint 2; ruleset v11 §6.2, §8, §10.3; ref-10 §6).
//! The tests are Astra's acceptance tables: the pre-build review
//! (`coach-orders-pre-astra.md`), the refusal notice
//! (`coach-orders-t7-notify-astra.md`) and the random streams
//! (`coach-orders-t13-random-astra.md`), less the fixed scout's rows, which
//! wait for sprint 007.

use super::tests::{duel, duel_rules, hit};
use super::*;
use crate::field::Field;
use crate::orders::{OrderField, ScoutOrder, Target, UnitOrder};
use crate::random::DrawKind;
use crate::reference;
use crate::unit::UnitChoice;
use krobots_api::helpers::heading_to;
use std::cell::RefCell;
use std::rc::Rc;

/// One controller portion: `command` (fire false) or `fire`.
#[derive(Clone, Debug, PartialEq)]
struct Call {
    tick: u32,
    gate: u32,
    k: usize,
    fire: bool,
    order: Order,
    refused: Option<u32>,
    results: Vec<FireResult>,
    calls: u64,
}
type Calls = Rc<RefCell<Vec<Call>>>;

/// One coach call: what it was given.
#[derive(Clone, Debug, PartialEq)]
struct CoachCall {
    tick: u32,
    orders: Vec<Order>,
    team: Vec<FriendStatus>,
    picture: String,
}
type CoachCalls = Rc<RefCell<Vec<CoachCall>>>;

/// One value a program received from its stream, as the program saw it:
/// the word, or the unit-interval value's bits.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Got {
    tick: u32,
    role: Role,
    kind: DrawKind,
    bits: u64,
}
type Gots = Rc<RefCell<Vec<Got>>>;

/// The stream a program is lent, tapped: what the program receives is
/// logged against the program that actually received it.
struct Tap<'a> {
    inner: &'a mut dyn Draws,
    tick: u32,
    role: Role,
    got: &'a Gots,
}

impl Draws for Tap<'_> {
    fn next_u64(&mut self) -> u64 {
        let w = self.inner.next_u64();
        self.got.borrow_mut().push(Got {
            tick: self.tick,
            role: self.role,
            kind: DrawKind::Word,
            bits: w,
        });
        w
    }
    fn unit_f64(&mut self) -> f64 {
        let u = self.inner.unit_f64();
        self.got.borrow_mut().push(Got {
            tick: self.tick,
            role: self.role,
            kind: DrawKind::Unit,
            bits: u.to_bits(),
        });
        u
    }
}

/// A coach's decisions: the view, the slots, its stream and its memory.
type Script = fn(&CoachView, &mut [Option<Order>], &mut dyn Draws, &mut [u64]);

/// How a test team behaves.
#[derive(Clone)]
struct Plan {
    coach: Option<Script>,
    /// The coach's memory at construction.
    memory: Vec<u64>,
    /// A roster position whose controller makes this many extra draws in
    /// every `command`, after the one it uses.
    extra: Option<(usize, u64)>,
    /// Every `fire` also asks for emitter 99 (a fault, refused).
    bad_request: bool,
    /// Every `fire` aims emitter 0 at the first contact seen this tick.
    shoot: bool,
    /// Panic in this operation on this tick (and roster position).
    panic: Option<(Operation, u32, Option<usize>)>,
    /// Controllers turn by their first draw of each call.
    random_turn: bool,
    /// A replay declaration panics: the coach's (`None`) or a roster
    /// position's, after this many calls (0: straight after construction).
    declare_panic: Option<(Option<usize>, u64)>,
    /// Identification (`name`) panics.
    name_panics: bool,
    /// Instead of `bad_request`'s one request, this many requests for
    /// emitter 99 on each tick (K3: distinguishable submissions).
    requests: Option<fn(u32) -> usize>,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            coach: None,
            memory: vec![0],
            extra: None,
            bad_request: false,
            shoot: false,
            panic: None,
            random_turn: true,
            declare_panic: None,
            name_panics: false,
            requests: None,
        }
    }
}

impl Plan {
    fn coached(script: Script) -> Self {
        Self {
            coach: Some(script),
            ..Self::default()
        }
    }

    /// Whether `op` panics on `tick` for roster position `k`. A planned
    /// unit operation with no position panics for every unit.
    fn panics(&self, op: Operation, tick: u32, k: Option<usize>) -> bool {
        self.panic
            .is_some_and(|(o, t, pk)| o == op && t == tick && (pk.is_none() || pk == k))
    }
}

struct Seer {
    gate: u32,
    k: usize,
    plan: Plan,
    log: Calls,
    got: Gots,
    calls: u64,
    /// It has panicked once: any further invocation, of any operation,
    /// panics again (T15: the engine must never re-enter it).
    failed: bool,
}

impl Seer {
    fn note(&self, view: &View, fire: bool) {
        self.log.borrow_mut().push(Call {
            tick: view.tick,
            gate: self.gate,
            k: self.k,
            fire,
            order: *view.order,
            refused: view.refused,
            results: view.results.to_vec(),
            calls: self.calls,
        });
    }
}

impl Controller for Seer {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        assert!(!self.failed, "a failed controller was re-entered");
        let got = self.got.clone();
        let draws = &mut Tap {
            inner: draws,
            tick: view.tick,
            role: Role::Controller(self.k),
            got: &got,
        };
        self.calls += 1;
        let draw = draws.next_u64();
        let turn = if self.plan.random_turn && draw % 2 == 1 {
            -0.02
        } else {
            0.02
        };
        if let Some((k, n)) = self.plan.extra {
            if k == self.k {
                for _ in 0..n {
                    draws.next_u64();
                }
            }
        }
        self.note(view, false);
        let target_speed = match view.order {
            Order::Unit(o) => 0.05 * f64::from(o.mode),
            Order::Scout(ScoutOrder::GoTo { .. }) => 0.1,
            Order::Scout(ScoutOrder::Recall) => 0.0,
        };
        MoveCommand { target_speed, turn }
    }

    fn fire(&mut self, view: &View, draws: &mut dyn Draws) -> Vec<FireRequest> {
        assert!(!self.failed, "a failed controller was re-entered");
        let got = self.got.clone();
        let draws = &mut Tap {
            inner: draws,
            tick: view.tick,
            role: Role::Controller(self.k),
            got: &got,
        };
        let u = draws.unit_f64();
        assert!((0.0..1.0).contains(&u));
        self.note(view, true);
        if self
            .plan
            .panics(Operation::Controller, view.tick, Some(self.k))
        {
            self.failed = true;
            panic!("seer {} gives up", self.k);
        }
        let mut out = Vec::new();
        if let Some(n) = self.plan.requests {
            out.extend((0..n(view.tick)).map(|_| FireRequest::beam(99, 0.0)));
        } else if self.plan.bad_request {
            out.push(FireRequest::beam(99, 0.0));
        }
        if self.plan.shoot {
            if let Some(o) = view.picture.contacts.iter().find(|o| o.tick == view.tick) {
                if let Some(h) = heading_to(view.me.pos, o.pos) {
                    out.push(FireRequest::beam(0, h));
                }
            }
        }
        out
    }

    fn replay_state(&self) -> Vec<u64> {
        assert!(!self.failed, "a failed controller was inspected");
        if self.plan.declare_panic == Some((Some(self.k), self.calls)) {
            panic!("seer {} cannot say", self.k);
        }
        vec![self.calls]
    }
}

struct ScriptCoach {
    script: Script,
    memory: Vec<u64>,
    plan: Plan,
    log: CoachCalls,
    got: Gots,
    calls: u64,
    failed: bool,
}

impl Coach for ScriptCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        assert!(!self.failed, "a failed coach was re-entered");
        let got = self.got.clone();
        let draws = &mut Tap {
            inner: draws,
            tick: view.tick,
            role: Role::Coach,
            got: &got,
        };
        self.calls += 1;
        assert_eq!(slots.len(), view.roster.len());
        assert!(slots.iter().all(Option::is_none));
        self.log.borrow_mut().push(CoachCall {
            tick: view.tick,
            orders: view.orders.to_vec(),
            team: view.team.iter().map(|r| r.status.clone()).collect(),
            picture: format!("{:?}", view.picture),
        });
        if self.plan.panics(Operation::Coach, view.tick, None) {
            self.failed = true;
            panic!("the coach gives up");
        }
        (self.script)(view, slots, draws, &mut self.memory);
    }

    fn replay_state(&self) -> Vec<u64> {
        assert!(!self.failed, "a failed coach was inspected");
        if self.plan.declare_panic == Some((None, self.calls)) {
            panic!("the coach cannot say");
        }
        self.memory.clone()
    }
}

struct Team {
    gate: u32,
    plan: Plan,
    calls: Calls,
    coach_calls: CoachCalls,
    got: Gots,
}

impl TeamProgram for Team {
    fn name(&self) -> &str {
        assert!(!self.plan.name_panics, "no name");
        "coached"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        if self.plan.panics(
            Operation::BuildController,
            setup.roster[setup.roster_index].deploys_on,
            Some(setup.roster_index),
        ) {
            panic!("no controller for {}", setup.roster_index);
        }
        Box::new(Seer {
            gate: self.gate,
            k: setup.roster_index,
            plan: self.plan.clone(),
            log: self.calls.clone(),
            got: self.got.clone(),
            calls: 0,
            failed: false,
        })
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        if self.plan.panics(Operation::BuildCoach, 0, None) {
            panic!("no coach");
        }
        self.plan.coach.map(|script| {
            Box::new(ScriptCoach {
                script,
                memory: self.plan.memory.clone(),
                plan: self.plan.clone(),
                log: self.coach_calls.clone(),
                got: self.got.clone(),
                calls: 0,
                failed: false,
            }) as Box<dyn Coach>
        })
    }
}

/// One program shared by several segments' entries: a program holds no
/// state that carries from one segment to the next.
struct Shared(Rc<Team>);

impl TeamProgram for Shared {
    fn name(&self) -> &str {
        self.0.name()
    }
    fn version(&self) -> &str {
        self.0.version()
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.0.controller(setup)
    }
    fn coach(&self, setup: &CoachSetup) -> Option<Box<dyn Coach>> {
        self.0.coach(setup)
    }
}

struct Side {
    entry: TeamEntry,
    calls: Calls,
    coach: CoachCalls,
    got: Gots,
}

fn team(gate: u32, entrant: u64, roster: Roster, plan: Plan) -> Side {
    let calls = Calls::default();
    let coach = CoachCalls::default();
    let got = Gots::default();
    Side {
        entry: TeamEntry {
            entrant,
            gate,
            roster,
            program: Box::new(Team {
                gate,
                plan,
                calls: calls.clone(),
                coach_calls: coach.clone(),
                got: got.clone(),
            }),
        },
        calls,
        coach,
        got,
    }
}

/// What each of `entrant`'s programs actually received (`got`, tapped
/// inside the program) is what the records say that entrant's program drew,
/// and each is the word its stream gives, computed independently from the
/// segment seed, the entrant the test assigned and the program that
/// received it (Astra, sprint 006 checkpoint 2, J7 "Independent
/// programs").
fn received_as_recorded(s: &Segment, entrant: u64, got: &Gots) {
    let mut roles: Vec<Role> = got.borrow().iter().map(|g| g.role).collect();
    roles.sort();
    roles.dedup();
    assert!(!roles.is_empty(), "entrant {entrant} drew");
    for role in roles {
        let received: Vec<Got> = got
            .borrow()
            .iter()
            .filter(|g| g.role == role)
            .copied()
            .collect();
        let mut recorded: Vec<DrawRecord> = s
            .draws()
            .into_iter()
            .filter(|d| d.entrant == entrant && d.role == role)
            .collect();
        recorded.sort_by_key(|d| d.number);
        assert_eq!(received.len(), recorded.len(), "{entrant} {role:?}");
        let stream = Stream::new(s.seed(), entrant, role);
        for (n, (g, d)) in received.iter().zip(&recorded).enumerate() {
            let word = stream.word(n as u64);
            let bits = match g.kind {
                DrawKind::Word => word,
                DrawKind::Unit => krobots_api::random::unit_interval(word).to_bits(),
            };
            assert_eq!((g.tick, g.kind, g.bits), (d.tick, d.kind, bits), "{d:?}");
            assert_eq!(d.word, word);
        }
    }
}

fn troopers(n: usize) -> Roster {
    Roster::from_groups("troopers", vec![(n, UnitChoice::Trooper)])
}

/// What a test team's programs saw.
struct Logs {
    calls: Calls,
    coach: CoachCalls,
}

/// The duel: gate 1 with two idle Troopers, gate 2 with two Troopers
/// under `plan`. `interval` is the deployment interval: with 46, the
/// second unit waits until tick 46. `period` is the coach period.
fn duel_with(plan: Plan, interval: u32, period: u32) -> (Segment, Logs) {
    let mut rules = duel_rules();
    rules.params.deployment_interval = interval;
    rules.params.coach_period = period;
    let one = team(1, 101, troopers(2), Plan::default());
    let two = team(2, 102, troopers(2), plan);
    let s = Segment::new_unvalidated(rules, duel(), vec![one.entry, two.entry], 3).unwrap();
    (
        s,
        Logs {
            calls: two.calls,
            coach: two.coach,
        },
    )
}

fn play_to(s: &mut Segment, tick: u32) {
    while s.tick() < tick && !s.finished() {
        s.step();
    }
}

/// Unit `k`'s portion on `tick`.
fn call(calls: &Calls, k: usize, tick: u32, fire: bool) -> Call {
    calls
        .borrow()
        .iter()
        .find(|c| c.k == k && c.tick == tick && c.fire == fire)
        .cloned()
        .unwrap_or_else(|| panic!("unit {k} not called on tick {tick}"))
}

fn ticks_of(calls: &Calls, k: usize) -> Vec<u32> {
    calls
        .borrow()
        .iter()
        .filter(|c| c.k == k && !c.fire)
        .map(|c| c.tick)
        .collect()
}

fn order(mode: u8) -> Order {
    Order::Unit(UnitOrder::new(mode, Vec2::new(50.0, 50.0)))
}

/// The first roster position that is not an XS spec scout.
fn unscout(roster: &[RosterEntry]) -> usize {
    roster
        .iter()
        .position(|e| e.spec.kind != UnitKind::Scout)
        .expect("a unit that is not a scout")
}

fn mode_of(o: &Order) -> u8 {
    match o {
        Order::Unit(u) => u.mode,
        Order::Scout(_) => panic!("a scout order"),
    }
}

/// Every draw recorded is the word its stream gives at its number,
/// computed independently from the segment seed, the entrant and the
/// role, and each program's numbers run 0, 1, 2, ... without a gap.
fn draws_match_their_streams(s: &Segment) {
    let draws = s.draws();
    let mut next: BTreeMap<(u64, Role), u64> = BTreeMap::new();
    let mut by_program = draws.clone();
    by_program.sort_by_key(|d| (d.entrant, d.role, d.number));
    for d in &by_program {
        let n = next.entry((d.entrant, d.role)).or_insert(0);
        assert_eq!(d.number, *n, "{d:?}");
        *n += 1;
        let want = Stream::new(s.seed(), d.entrant, d.role).word(d.number);
        assert_eq!(d.word, want, "{d:?}");
    }
    for (entrant, role, position) in s.stream_positions() {
        assert_eq!(next.get(&(entrant, role)).copied().unwrap_or(0), position);
    }
}

// ------------------------------------------------------------ T1, T2 ----

/// Acceptance "Tick 0": "Coach sees survey and first deployment. First
/// controller sees the accepted tick-0 order." Ruleset v11 §10.1 step 3
/// (T1 [council]): "Run all coaches due this tick on the completed step-2
/// observations. Apply their accepted orders. Then run every active unit's
/// controller on those same observations and its resulting standing
/// order."
#[test]
fn the_tick_0_coach_sees_the_survey_and_first_deployment_and_its_order_is_used() {
    fn first(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            // Balanced deploys its scout first.
            slots[0] = Some(Order::Scout(ScoutOrder::go_to(Vec2::new(700.0, 450.0))));
            slots[unscout(v.roster)] = Some(Order::Unit(UnitOrder {
                mode: 2,
                waypoint: Vec2::new(700.0, 450.0),
                target: Some(Target::Friend(3)),
                data: [7, 0, 0, u32::MAX],
            }));
        }
    }
    let a = team(1, 1, reference::balanced(), Plan::coached(first));
    let b = team(3, 2, reference::swarm(), Plan::default());
    let mut s = Segment::new(
        Rules::ref9(),
        Field::crossroads(),
        vec![a.entry, b.entry],
        7,
    )
    .unwrap();
    s.step();
    let coach = a.coach.borrow()[0].clone();
    assert_eq!(coach.tick, 0);
    // The units due on tick 0 deployed in step 1; the next waits.
    assert!(matches!(coach.team[0], FriendStatus::Active { .. }));
    assert!(coach.team[1..]
        .iter()
        .any(|r| matches!(r, FriendStatus::Waiting { .. })));
    // The survey is in its picture, and it is the picture controllers had.
    assert!(coach.picture.contains("KnownObstacle"));
    assert_eq!(coach.picture, format!("{:?}", s.picture(1).unwrap()));
    // Before its call every unit held its default order: a scout goes to
    // its pad, any other unit holds there.
    let roster = &s.teams.iter().find(|t| t.id.0 == 1).unwrap().entries;
    assert!(roster.iter().any(|e| e.spec.kind == UnitKind::Scout));
    for (k, o) in coach.orders.iter().enumerate() {
        let want = match roster[k].spec.kind {
            UnitKind::Scout => Order::Scout(ScoutOrder::go_to(roster[k].pad)),
            _ => Order::Unit(UnitOrder::new(0, roster[k].pad)),
        };
        assert_eq!(*o, want);
    }
    // The scout's order is its standing order from tick 0. Since sprint 007
    // its controller is the league's fixed one (T17), so the team's own
    // controllers are never called for it.
    let team1 = s.teams.iter().find(|t| t.id.0 == 1).unwrap();
    assert_eq!(
        team1.orders[0],
        Order::Scout(ScoutOrder::go_to(Vec2::new(700.0, 450.0)))
    );
    assert_eq!(team1.notices[0], None);
    assert!(ticks_of(&a.calls, 0).is_empty());
    // And the fixed controller acted on it at once (A6, sprint 007
    // checkpoint 1 review): under its default order, its own pad, it would
    // hold still; on its tick-0 call it asked for a positive speed toward
    // (700, 450), and it is moving.
    let units = s.units();
    let at = units
        .iter()
        .position(|u| u.gate == 1 && u.roster_index == 0)
        .expect("deployed");
    assert_eq!(
        s.controller_states()[at][..3],
        [1, 0, 1],
        "tick 0, positive"
    );
    assert!(units[at].speed > 0.0);
    // And it has no random stream (A6): no scout roster position of either
    // team appears among the stream positions.
    for (entrant, role, _) in s.stream_positions() {
        let team = s.teams.iter().find(|t| t.entrant == entrant).unwrap();
        if let Role::Controller(k) = role {
            assert_ne!(team.entries[k].spec.kind, UnitKind::Scout, "{k}");
        }
    }
    // The other unit's order stands until it deploys.
    let k = unscout(roster);
    let deploys = roster[k].deploys_on;
    play_to(&mut s, deploys + 1);
    let first = call(&a.calls, k, deploys, false);
    assert_eq!(
        first.order,
        Order::Unit(UnitOrder {
            mode: 2,
            waypoint: Vec2::new(700.0, 450.0),
            target: Some(Target::Friend(3)),
            data: [7, 0, 0, u32::MAX],
        })
    );
    assert_eq!(first.refused, None);
    assert_eq!(b.coach.borrow().len(), 0, "no coach, no calls");
}

/// Acceptance "Coach period": "Calls on 0, 20, 40. A custom period works.
/// Zero is rejected at setup." T1: "irrespective of how many of its units
/// are active".
#[test]
fn the_coach_runs_on_tick_0_and_every_period_and_a_zero_period_is_refused() {
    fn quiet(_: &CoachView, _: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {}
    for (period, want) in [
        (20, vec![0, 20, 40]),
        (7, vec![0, 7, 14, 21, 28, 35, 42]),
        (1, (0..45).collect::<Vec<u32>>()),
    ] {
        // The second unit waits until 46: the coach runs anyway.
        let (mut s, side) = duel_with(Plan::coached(quiet), 46, period);
        play_to(&mut s, 45);
        let ticks: Vec<u32> = side.coach.borrow().iter().map(|c| c.tick).collect();
        assert_eq!(ticks, want, "period {period}");
        let teams = s.teams();
        assert_eq!(
            (teams[1].coached, teams[1].coach_calls),
            (true, want.len() as u64)
        );
        assert_eq!((teams[0].coached, teams[0].coach_calls), (false, 0));
    }
    let mut rules = duel_rules();
    rules.params.coach_period = 0;
    let r = Segment::new_unvalidated(
        rules,
        duel(),
        vec![
            team(1, 1, troopers(1), Plan::default()).entry,
            team(2, 2, troopers(1), Plan::default()).entry,
        ],
        3,
    );
    assert!(
        matches!(r, Err(SetupError::Rules(p)) if p == vec![RulesProblem::NotPositive("coach_period")])
    );
}

// ------------------------------------------------------------ T4 to T7 ---

/// Acceptance "Waiting unit": "Two replacements before deployment yield
/// only the latest order on its first call." T13 "Waiting and stun": "A
/// controller's first draw is draw zero regardless of deployment tick."
#[test]
fn a_waiting_unit_starts_with_the_latest_replacement_and_its_first_draw() {
    fn twice(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        match v.tick {
            0 => slots[1] = Some(order(3)),
            20 => slots[1] = Some(order(5)),
            _ => {}
        }
    }
    let (mut s, side) = duel_with(Plan::coached(twice), 46, 20);
    play_to(&mut s, 47);
    let seen: Vec<u8> = side
        .coach
        .borrow()
        .iter()
        .map(|c| mode_of(&c.orders[1]))
        .collect();
    assert_eq!(seen, vec![0, 3, 5], "the coach sees what stood before it");
    assert_eq!(ticks_of(&side.calls, 1), vec![46]);
    assert_eq!(mode_of(&call(&side.calls, 1, 46, false).order), 5);
    let mine: Vec<DrawRecord> = s
        .draws()
        .into_iter()
        .filter(|d| d.entrant == 102 && d.role == Role::Controller(1))
        .collect();
    assert_eq!(mine.len(), 2);
    assert_eq!((mine[0].tick, mine[0].number), (46, 0));
    draws_match_their_streams(&s);
}

/// Acceptance "Fault isolation": "One malformed replacement leaves that
/// slot unchanged and all other valid slots effective." T7: "Record one
/// coach fault for that roster position on that call". T14 counts.
#[test]
fn one_malformed_replacement_leaves_the_others_effective() {
    fn mixed(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[0] = Some(Order::Unit(UnitOrder {
                mode: 16,
                waypoint: Vec2::new(f64::NAN, 1.0),
                target: None,
                data: [0; 4],
            }));
            slots[1] = Some(order(4));
        }
    }
    let (mut s, side) = duel_with(Plan::coached(mixed), 0, 20);
    s.step();
    let pad0 = s.teams.iter().find(|t| t.id.0 == 2).unwrap().entries[0].pad;
    let default = Order::Unit(UnitOrder::new(0, pad0));
    assert_eq!(s.standing_orders(2).unwrap(), &[default, order(4)]);
    let records = s.order_records();
    assert_eq!(records.len(), 2);
    assert_eq!(
        (records[0].tick, records[0].gate, records[0].roster_index),
        (0, 2, 0)
    );
    let Order::Unit(attempted) = records[0].order else {
        panic!()
    };
    assert!(attempted.waypoint.x.is_nan(), "the attempted order as sent");
    assert_eq!(
        records[0].outcome,
        OrderOutcome::Refused {
            reason: OrderRefusal::UnsupportedMode,
            invalid: vec![OrderField::Mode, OrderField::Waypoint],
            retained: default,
        }
    );
    assert_eq!(
        (
            records[1].roster_index,
            &records[1].order,
            &records[1].outcome
        ),
        (1, &order(4), &OrderOutcome::Accepted)
    );
    let team = &s.teams()[1];
    assert_eq!((team.coach_calls, team.orders_accepted), (1, 1));
    assert_eq!(
        team.coach_faults,
        BTreeMap::from([(OrderRefusal::UnsupportedMode, 1)])
    );
    // Coach faults are not controller faults.
    let units = s.units();
    assert!(units.iter().all(|u| u.command_faults == 0));
    assert!(units.iter().all(|u| u.controller_calls == 1));
    assert_eq!(call(&side.calls, 0, 0, false).refused, Some(0));
    assert_eq!(call(&side.calls, 1, 0, false).refused, None);
}

/// T7 notify tests: "A refusal on tick 20 is visible to both controller
/// operations on tick 20 and absent on tick 21."
#[test]
fn a_refusal_notice_reaches_both_portions_once() {
    fn on_20(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 20 {
            slots[0] = Some(order(99));
        }
    }
    let (mut s, side) = duel_with(Plan::coached(on_20), 0, 20);
    play_to(&mut s, 22);
    for (tick, want) in [(19, None), (20, Some(20)), (21, None)] {
        assert_eq!(
            call(&side.calls, 0, tick, false).refused,
            want,
            "tick {tick}"
        );
        assert_eq!(
            call(&side.calls, 0, tick, true).refused,
            want,
            "tick {tick}"
        );
    }
    assert!(side
        .calls
        .borrow()
        .iter()
        .all(|c| c.k == 0 || c.refused.is_none()));
    assert_eq!(s.pending_notices(2).unwrap(), &[None, None]);
}

/// T7 notify tests: "A refusal on tick 0 for a unit deploying on tick 46
/// survives unchanged slots on ticks 20 and 40."
#[test]
fn a_waiting_units_notice_survives_unchanged_slots() {
    fn on_0(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[1] = Some(order(99));
        }
    }
    let (mut s, side) = duel_with(Plan::coached(on_0), 46, 20);
    play_to(&mut s, 46);
    assert_eq!(s.pending_notices(2).unwrap(), &[None, Some(0)]);
    play_to(&mut s, 48);
    assert_eq!(call(&side.calls, 1, 46, false).refused, Some(0));
    assert_eq!(call(&side.calls, 1, 46, true).refused, Some(0));
    assert_eq!(call(&side.calls, 1, 47, false).refused, None);
    assert_eq!(s.pending_notices(2).unwrap(), &[None, None]);
}

/// T7 notify tests: "A later accepted replacement clears an undelivered
/// notice, even when the accepted order is identical to the existing
/// standing order." T16: "The result must distinguish a deliberate
/// replacement with an identical order from an unchanged slot".
#[test]
fn an_accepted_replacement_clears_a_notice_even_when_identical() {
    fn again(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        match v.tick {
            0 => slots[1] = Some(order(99)),
            20 => slots[1] = Some(v.orders[1]),
            _ => {}
        }
    }
    let (mut s, side) = duel_with(Plan::coached(again), 46, 20);
    play_to(&mut s, 47);
    let pad1 = s.teams.iter().find(|t| t.id.0 == 2).unwrap().entries[1].pad;
    let default = Order::Unit(UnitOrder::new(0, pad1));
    let records: Vec<(u32, usize, bool)> = s
        .order_records()
        .iter()
        .map(|r| (r.tick, r.roster_index, r.outcome == OrderOutcome::Accepted))
        .collect();
    assert_eq!(records, vec![(0, 1, false), (20, 1, true)]);
    assert_eq!(s.order_records()[1].order, default);
    let first = call(&side.calls, 1, 46, false);
    assert_eq!((first.order, first.refused), (default, None));
}

/// Acceptance "Stun and reboot": "Orders change during stun. Reboot
/// preserves private state and pending firing results. A due coach can
/// replace the order on the reboot tick." T7 notify: "Refusal during stun
/// survives reboot alongside pending firing results, with each delivered
/// once." T13 "Waiting and stun": "After stun and reboot its next draw
/// continues the previous sequence." Both units are stunned on tick 5 and
/// reboot on 155 (as in the life-cycle test).
#[test]
fn orders_notices_results_state_and_streams_carry_through_stun_and_reboot() {
    fn through(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        match v.tick {
            50 => slots[1] = Some(order(4)),
            100 => slots[0] = Some(order(99)),
            155 => slots[1] = Some(order(9)),
            _ => {}
        }
    }
    // K3: distinguishable submissions. One request on the stun tick (5),
    // two on the reboot tick (155), none on the tick after (156): a stale
    // result list delivered again instead of the latest would show.
    fn requests(tick: u32) -> usize {
        match tick {
            155 => 2,
            156 => 0,
            _ => 1,
        }
    }
    let plan = Plan {
        requests: Some(requests),
        ..Plan::coached(through)
    };
    let (mut s, side) = duel_with(plan, 0, 5);
    s.script_hits([hit(5, 2, 0, 6), hit(5, 2, 1, 6)]);
    play_to(&mut s, 158);
    for k in 0..2 {
        assert_eq!(
            ticks_of(&side.calls, k),
            vec![0, 1, 2, 3, 4, 5, 155, 156, 157],
            "unit {k}"
        );
    }
    // The order changed on 50 while unit 1 was stunned, and the coach's
    // replacement on the reboot tick is what it starts with.
    let at_55 = side
        .coach
        .borrow()
        .iter()
        .find(|c| c.tick == 55)
        .cloned()
        .unwrap();
    assert_eq!(mode_of(&at_55.orders[1]), 4);
    assert_eq!(mode_of(&call(&side.calls, 1, 155, false).order), 9);
    // Unit 0: the notice from 100 and the result of its tick-5 request,
    // each delivered once, on the reboot tick, to both portions.
    let back = call(&side.calls, 0, 155, false);
    assert_eq!(back.refused, Some(100));
    assert_eq!(call(&side.calls, 0, 155, true).refused, Some(100));
    assert_eq!(
        back.results,
        vec![FireResult::Refused(Refusal::NoSuchEmitter)]
    );
    // The firing portion sees the same results; the next tick both
    // portions see the reboot tick's own two results, once; and the tick
    // after, the empty list from the tick with no request.
    assert_eq!(call(&side.calls, 0, 155, true).results, back.results);
    for fire in [false, true] {
        assert_eq!(
            call(&side.calls, 0, 156, fire).results,
            vec![FireResult::Refused(Refusal::NoSuchEmitter); 2],
            "{fire}"
        );
        assert_eq!(call(&side.calls, 0, 157, fire).results, vec![], "{fire}");
    }
    assert_eq!(call(&side.calls, 0, 156, false).refused, None);
    // Private state carried over: the seventh call.
    assert_eq!(back.calls, 7);
    // The stream continued: two draws a call, numbered without a gap.
    let mine: Vec<(u32, u64)> = s
        .draws()
        .into_iter()
        .filter(|d| d.entrant == 102 && d.role == Role::Controller(0))
        .map(|d| (d.tick, d.number))
        .collect();
    assert_eq!(mine[12], (155, 12));
    assert_eq!(mine.len(), 18);
    draws_match_their_streams(&s);
}

/// T7 notify tests: "Two otherwise identical states differing only in a
/// pending refusal notice have different hashes."
#[test]
fn the_hash_covers_pending_notices() {
    let (mut s, _) = duel_with(Plan::default(), 46, 20);
    play_to(&mut s, 3);
    let before = s.state_hash();
    let team = s.teams.iter_mut().find(|t| t.id.0 == 2).unwrap();
    team.notices[1] = Some(1);
    assert_ne!(s.state_hash(), before);
    let team = s.teams.iter_mut().find(|t| t.id.0 == 2).unwrap();
    team.notices[1] = None;
    assert_eq!(s.state_hash(), before);
}

/// Acceptance "Replay coverage": "Changing only coach memory, one waiting
/// unit's order or one order-data word changes the hash before movement
/// differs."
#[test]
fn coach_memory_a_waiting_units_order_and_one_data_word_are_in_the_hash() {
    fn base(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[1] = Some(order(2));
        }
    }
    fn word(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[1] = Some(Order::Unit(UnitOrder {
                data: [0, 0, 1, 0],
                ..UnitOrder::new(2, Vec2::new(50.0, 50.0))
            }));
        }
    }
    fn point(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[1] = Some(Order::Unit(UnitOrder::new(2, Vec2::new(50.0, 51.0))));
        }
    }
    let plans = [
        Plan::coached(base),
        Plan::coached(word),
        Plan::coached(point),
        Plan {
            memory: vec![1],
            ..Plan::coached(base)
        },
    ];
    let mut hashes = Vec::new();
    let mut units = Vec::new();
    for plan in plans {
        let (mut s, _) = duel_with(plan, 46, 20);
        s.step();
        hashes.push(s.state_hash());
        units.push(s.units());
    }
    assert!(
        units.iter().all(|u| *u == units[0]),
        "nothing moved differently"
    );
    let n = hashes.len();
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), n);
}

// ------------------------------------------------------------ fairness ---

/// A coach that draws for every slot and gives orders of every kind, some
/// malformed: unit orders to scouts, mode 16, a contact target where one
/// is known.
fn busy(v: &CoachView, slots: &mut [Option<Order>], d: &mut dyn Draws, memory: &mut [u64]) {
    memory[0] += 1;
    for (k, slot) in slots.iter_mut().enumerate() {
        let r = d.next_u64();
        if !r.is_multiple_of(3) {
            continue;
        }
        let seen = v.picture.contacts.first();
        let waypoint = seen.map_or(v.roster[k].pad, |o| o.pos);
        *slot = Some(
            if r.is_multiple_of(5) && v.roster[k].spec.kind == UnitKind::Scout {
                Order::Scout(ScoutOrder::go_to(waypoint))
            } else {
                Order::Unit(UnitOrder {
                    mode: ((r >> 8) % 17) as u8,
                    waypoint,
                    target: seen.map(|o| Target::Enemy(o.contact)),
                    data: [r as u32, 0, 0, (r >> 32) as u32],
                })
            },
        );
    }
}

/// Everything a run must reproduce.
type Outcome = (
    u64,
    Vec<OrderRecord>,
    Vec<DrawRecord>,
    Vec<TeamScore>,
    Vec<TeamSummary>,
    Vec<(u32, Option<Vec<u64>>)>,
    Vec<Vec<u64>>,
);

fn coached_crossroads(reverse_teams: bool, unit_key: Option<u64>, reverse_field: bool) -> Outcome {
    let mut field = Field::crossroads();
    if reverse_field {
        field.gates.reverse();
        field.obstacles.reverse();
    }
    let a = team(1, 9_000, reference::full_mixed(), Plan::coached(busy));
    let b = team(3, 17, reference::scout_net(), Plan::coached(busy));
    let (a_got, b_got) = (a.got.clone(), b.got.clone());
    let mut entries = vec![a.entry, b.entry];
    if reverse_teams {
        entries.reverse();
    }
    let mut s = Segment::new(Rules::ref9(), field, entries, 20_261_219).unwrap();
    for _ in 0..200 {
        if let Some(key) = unit_key {
            s.permute_units(key ^ u64::from(s.tick()));
        }
        s.step();
    }
    draws_match_their_streams(&s);
    received_as_recorded(&s, 9_000, &a_got);
    received_as_recorded(&s, 17, &b_got);
    (
        s.state_hash(),
        s.order_records().to_vec(),
        s.draws(),
        s.scores(),
        s.teams(),
        s.coach_states(),
        s.controller_states(),
    )
}

/// Acceptance "Fairness": "A coached mixed roster reproduces orders,
/// faults, pictures, private state, scores and hash under team and unit
/// shuffles and both field-array reversals." T13 "Call order" and "Gate
/// storage": streams, orders, commands, score and hash are the same
/// whichever team or unit runs first and however the field's arrays are
/// stored, with entrant identities unrelated to gate numbers.
#[test]
fn a_coached_segment_ignores_team_unit_and_field_array_order() {
    let first = coached_crossroads(false, None, false);
    // The scenario exercises what it should: accepted and refused orders,
    // scouts refusing unit orders, and draws by every kind of program.
    let records = &first.1;
    assert!(records.iter().any(|r| r.outcome == OrderOutcome::Accepted));
    assert!(records.iter().any(|r| matches!(
        r.outcome,
        OrderOutcome::Refused {
            reason: OrderRefusal::WrongKind,
            ..
        }
    )));
    assert!(records.iter().any(|r| matches!(
        r.outcome,
        OrderOutcome::Refused {
            reason: OrderRefusal::UnsupportedMode,
            ..
        }
    )));
    assert!(first.2.iter().any(|d| d.role == Role::Coach));
    assert!(first.2.iter().any(|d| d.kind == DrawKind::Unit));
    for (reverse_teams, key, reverse_field) in [
        (true, None, false),
        (false, Some(0x10b5), false),
        (false, None, true),
        (true, Some(7), true),
    ] {
        assert!(
            coached_crossroads(reverse_teams, key, reverse_field) == first,
            "{reverse_teams} {key:?} {reverse_field}"
        );
    }
}

// ------------------------------------------------------------- streams ---

/// T13 "Opening variation": "A coach can make different tick-0 decisions
/// across selected seeds with identical starting observations. Replaying
/// each seed reproduces its decision."
#[test]
fn a_coach_can_open_differently_by_seed_and_replays_its_choice() {
    fn opening(v: &CoachView, slots: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[unscout(v.roster)] = Some(order((d.next_u64() % 16) as u8));
        }
    }
    let open = |seed: u64| {
        let a = team(1, 1, reference::balanced(), Plan::coached(opening));
        let b = team(3, 2, reference::swarm(), Plan::default());
        let mut s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![a.entry, b.entry],
            seed,
        )
        .unwrap();
        s.step();
        let seen = a.coach.borrow()[0].clone();
        let k = unscout(&s.teams.iter().find(|t| t.id.0 == 1).unwrap().entries);
        (mode_of(&s.standing_orders(1).unwrap()[k]), seen)
    };
    let runs: Vec<(u8, CoachCall)> = (1..=8).map(open).collect();
    assert!(
        runs.iter().all(|r| r.1 == runs[0].1),
        "the same observations"
    );
    let mut modes: Vec<u8> = runs.iter().map(|r| r.0).collect();
    for (seed, run) in (1..=8).zip(&runs) {
        assert_eq!(open(seed).0, run.0, "seed {seed} replays");
    }
    modes.sort();
    modes.dedup();
    assert!(modes.len() >= 3, "{modes:?}");
}

/// T13 "Independent programs": "A coach and two controllers on the same
/// team receive distinct expected sequences. Two entrants running the
/// identical program also receive distinct sequences." "Controller
/// phases": "Draws in `command` and `fire` consume consecutive positions
/// in the same stream."
#[test]
fn every_program_has_its_own_stream_and_both_portions_share_one() {
    fn draw(_: &CoachView, _: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        d.next_u64();
    }
    let mut rules = duel_rules();
    rules.params.coach_period = 1;
    let a = team(1, 101, troopers(2), Plan::coached(draw));
    let b = team(2, 102, troopers(2), Plan::coached(draw));
    let a_got = a.got.clone();
    let b_got = b.got.clone();
    let mut s = Segment::new_unvalidated(rules, duel(), vec![a.entry, b.entry], 3).unwrap();
    play_to(&mut s, 3);
    let draws = s.draws();
    // Two coaches and four controllers, each on ticks 0 to 2.
    let mut words: Vec<u64> = draws.iter().map(|d| d.word).collect();
    assert_eq!(words.len(), 3 * (2 + 4 * 2));
    words.sort();
    words.dedup();
    assert_eq!(
        words.len(),
        3 * (2 + 4 * 2),
        "no two programs share a value"
    );
    for d in draws
        .iter()
        .filter(|d| matches!(d.role, Role::Controller(_)))
    {
        // command's draw then fire's, at consecutive positions.
        let want = if d.number % 2 == 0 {
            DrawKind::Word
        } else {
            DrawKind::Unit
        };
        assert_eq!(d.kind, want, "{d:?}");
        assert_eq!(u64::from(d.tick), d.number / 2, "{d:?}");
    }
    // The canonical order: tick, entrant, coach then roster position.
    let mut sorted = draws.clone();
    sorted.sort_by_key(|d| (d.tick, d.entrant, d.role, d.number));
    assert_eq!(sorted, draws);
    draws_match_their_streams(&s);
    // And each value went to the program the record names (J7).
    received_as_recorded(&s, 101, &a_got);
    received_as_recorded(&s, 102, &b_got);
}

/// T13 "Extra draws": "One controller consumes 1,000 additional draws and
/// returns identical commands." (Its decisions here do not use its draws,
/// so the extra ones cannot change them.) Every other program's draws and every
/// corresponding combat and scatter draw remain unchanged. Its own stream
/// position and the state hash change."
#[test]
fn extra_draws_move_only_their_own_stream() {
    let run = |extra: Option<(usize, u64)>| {
        let mut rules = duel_rules();
        rules.params.coach_period = 1;
        let a = team(
            1,
            101,
            troopers(2),
            Plan {
                shoot: true,
                random_turn: false,
                ..Plan::default()
            },
        );
        let b = team(
            2,
            102,
            troopers(2),
            Plan {
                shoot: true,
                extra,
                random_turn: false,
                ..Plan::default()
            },
        );
        let mut s = Segment::new_unvalidated(rules, duel(), vec![a.entry, b.entry], 3).unwrap();
        play_to(&mut s, 30);
        s
    };
    let plain = run(None);
    let busy = run(Some((0, 1000)));
    assert!(!plain.shots().is_empty(), "the duel fights");
    assert_eq!(plain.units(), busy.units());
    assert_eq!(plain.shots(), busy.shots());
    assert_eq!(plain.hits(), busy.hits());
    assert_eq!(plain.scores(), busy.scores());
    let others = |s: &Segment| -> Vec<DrawRecord> {
        s.draws()
            .into_iter()
            .filter(|d| !(d.entrant == 102 && d.role == Role::Controller(0)))
            .collect()
    };
    assert_eq!(others(&plain), others(&busy));
    let position = |s: &Segment| {
        s.stream_positions()
            .into_iter()
            .find(|p| p.0 == 102 && p.1 == Role::Controller(0))
            .unwrap()
            .2
    };
    assert_eq!(position(&busy), position(&plain) + 30 * 1000);
    assert_ne!(plain.state_hash(), busy.state_hash());
    draws_match_their_streams(&busy);
}

/// T13 "Replay inspection": "Calling `state_hash`, collecting results or
/// rendering repeatedly between ticks consumes no draws and changes no
/// outcome."
#[test]
fn inspecting_a_segment_draws_nothing() {
    fn draw(_: &CoachView, _: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        d.unit_f64();
    }
    let run = |inspect: bool| {
        let (mut s, _) = duel_with(Plan::coached(draw), 3, 4);
        for _ in 0..40 {
            if inspect {
                for _ in 0..3 {
                    let _ = (s.state_hash(), s.teams(), s.units(), s.draws());
                    let _ = (
                        s.coach_states(),
                        s.controller_states(),
                        s.stream_positions(),
                    );
                    let _ = (s.order_records().len(), s.picture(2), s.metrics());
                }
            }
            s.step();
        }
        (s.draws(), s.state_hash())
    };
    assert_eq!(run(false), run(true));
}

/// Acceptance "Reset": "Reusing the same entry in another segment starts
/// with fresh coach memory, controller memory and defaults." T13 "Reset":
/// "A fresh segment with identical inputs reproduces every stream from its
/// beginning, including after a previous segment consumed different
/// numbers of draws."
#[test]
fn a_reused_program_starts_every_segment_fresh() {
    let plan = Plan {
        memory: vec![0],
        ..Plan::coached(busy)
    };
    let program = Rc::new(Team {
        gate: 1,
        plan: plan.clone(),
        calls: Calls::default(),
        coach_calls: CoachCalls::default(),
        got: Gots::default(),
    });
    let play = |program: Box<dyn TeamProgram>, ticks: u32, seed: u64| {
        let entries = vec![
            TeamEntry {
                entrant: 9_000,
                gate: 1,
                roster: reference::full_mixed(),
                program,
            },
            team(3, 17, reference::scout_net(), Plan::coached(busy)).entry,
        ];
        let mut s = Segment::new(Rules::ref9(), Field::crossroads(), entries, seed).unwrap();
        play_to(&mut s, ticks);
        (
            s.draws(),
            s.state_hash(),
            s.order_records().to_vec(),
            s.coach_states(),
            s.controller_states(),
        )
    };
    // A first segment, longer and with another seed, uses the program.
    play(Box::new(Shared(program.clone())), 90, 5);
    let reused = play(Box::new(Shared(program.clone())), 60, 7);
    let fresh = play(
        Box::new(Team {
            gate: 1,
            plan,
            calls: Calls::default(),
            coach_calls: CoachCalls::default(),
            got: Gots::default(),
        }),
        60,
        7,
    );
    assert!(reused == fresh);
}

// ------------------------------------------------------- failed runs ----

/// Ruleset v11 §8, T15 [agreed]: "A failure to construct a program, a panic
/// during a program operation, or failure to return from an operation is a
/// failed simulation run. It supplies no competitive result or placement.
/// A failed invocation is not retried within the segment and its partially
/// produced commands are not played." "Record the failure and, where
/// available, the program, operation, roster position and tick at which it
/// occurred." These failures fall on ticks without a deployment, so nothing
/// at all changes on them; a failure on a deployment tick keeps the
/// deployment (step 1, an earlier phase) on record, as
/// `a_controller_failing_on_its_deployment_tick_leaves_its_deployment_on_record`
/// shows.
#[test]
fn a_panicking_program_fails_the_run_and_its_phase_is_not_played() {
    fn advance(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots.fill(Some(order(4)));
        }
    }
    let cases = [
        (Operation::BuildCoach, 0, None, 0),
        (Operation::Coach, 20, None, 20),
        (Operation::Controller, 3, Some(0), 3),
        (Operation::BuildController, 46, Some(1), 46),
    ];
    for (operation, tick, k, at) in cases {
        let plan = Plan {
            panic: Some((operation, tick, k)),
            ..Plan::coached(advance)
        };
        let (mut s, _) = duel_with(plan, 46, 20);
        let places = |s: &Segment| -> Vec<(u32, usize, Vec2, f64)> {
            s.units()
                .iter()
                .map(|u| (u.gate, u.roster_index, u.pos, u.heading))
                .collect()
        };
        let mut before = places(&s);
        while !s.finished() {
            before = places(&s);
            s.step();
        }
        let failure = s.failure().expect("failed").clone();
        assert_eq!(
            (
                failure.tick,
                failure.gate,
                failure.operation,
                failure.roster_index
            ),
            (at, 2, operation, k),
            "{operation:?}"
        );
        assert_eq!(failure.program.as_deref(), Some("coached"));
        assert!(!failure.message.is_empty());
        assert_eq!(s.tick(), at, "the failed tick is not completed");
        // Nothing moved, fired or deployed on the failed tick: none of these
        // is a deployment tick.
        assert_eq!(places(&s), before, "tick {at}");
        assert!(!s.scored());
        assert!(s.ending().is_none());
    }
}

// ------------------------------- checkpoint 2 review (Astra, J1 to J7) ---

/// Every read-only accessor a result, viewer or replay tool uses. None of
/// them may invoke team code (J1).
fn inspect_everything(s: &Segment) {
    let _ = (s.state_hash(), s.teams(), s.units(), s.draws());
    let _ = (
        s.coach_states(),
        s.controller_states(),
        s.stream_positions(),
    );
    let _ = (
        s.order_records().len(),
        s.picture(2),
        s.metrics(),
        s.failure(),
    );
    let _ = (s.scores(), s.events().len(), s.finished(), s.scored());
}

/// J1: identification is a program operation (ruleset v11 §8, T15 [council]
/// (sprint 006 checkpoint 2, J1): "Program operations include
/// identification, construction, ordinary execution and replay-state
/// declaration. A panic in any of these operations fails the run."). It
/// runs once, at setup; results read what it returned.
#[test]
fn a_panicking_identification_fails_the_run_at_setup() {
    let plan = Plan {
        name_panics: true,
        ..Plan::default()
    };
    let (s, side) = duel_with(plan, 0, 20);
    let failure = s.failure().expect("failed").clone();
    assert_eq!(
        (
            failure.tick,
            failure.gate,
            failure.operation,
            failure.roster_index,
            failure.program
        ),
        (0, 2, Operation::Identify, None, None)
    );
    assert_eq!(failure.message, "no name");
    assert!(s.finished());
    assert_eq!(s.tick(), 0);
    inspect_everything(&s);
    let teams = s.teams();
    assert_eq!(teams[0].program.as_deref(), Some("coached"));
    assert_eq!(teams[0].version.as_deref(), Some("0"));
    assert_eq!(
        (teams[1].program.as_ref(), teams[1].version.as_ref()),
        (None, None)
    );
    // Nothing else of gate 2's ran.
    assert!(side.calls.borrow().is_empty());
}

/// J1: a replay declaration is collected after construction and after
/// every call, guarded, and a panic in one fails the run at that point:
/// the coach's after construction and after a call, a controller's after
/// construction and after an execution.
#[test]
fn a_panicking_replay_declaration_fails_the_run_where_it_is_collected() {
    fn quiet(_: &CoachView, _: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {}
    let cases = [
        ((None, 0), 0, Operation::DeclareCoach, None),
        ((None, 2), 20, Operation::DeclareCoach, None),
        ((Some(0), 0), 0, Operation::DeclareController, Some(0)),
        ((Some(1), 0), 46, Operation::DeclareController, Some(1)),
        ((Some(1), 2), 47, Operation::DeclareController, Some(1)),
    ];
    for (declare, at, operation, k) in cases {
        let plan = Plan {
            declare_panic: Some(declare),
            ..Plan::coached(quiet)
        };
        let (mut s, _) = duel_with(plan, 46, 20);
        while !s.finished() {
            inspect_everything(&s);
            s.step();
        }
        let failure = s.failure().expect("failed").clone();
        assert_eq!(
            (
                failure.tick,
                failure.gate,
                failure.operation,
                failure.roster_index
            ),
            (at, 2, operation, k),
            "{declare:?}"
        );
        assert_eq!(failure.program.as_deref(), Some("coached"));
        assert_eq!(s.tick(), at);
        inspect_everything(&s);
    }
}

/// J1: "Inspection, rendering and result collection read recorded
/// declarations and do not invoke team programs. Failure reporting must
/// not require another invocation of the failed program." These programs
/// panic again if anything calls them after their failure, replay
/// declarations included.
#[test]
fn a_failed_program_is_never_re_entered() {
    fn quiet(_: &CoachView, _: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {}
    for (operation, tick, k) in [
        (Operation::Controller, 3, Some(0)),
        (Operation::Coach, 20, None),
    ] {
        let plan = Plan {
            panic: Some((operation, tick, k)),
            ..Plan::coached(quiet)
        };
        let (mut s, side) = duel_with(plan, 0, 20);
        s.run_to_end();
        let failure = s.failure().expect("failed");
        assert_eq!((failure.operation, failure.tick), (operation, tick));
        // The declarations are the last ones collected before the failure.
        let declared = s.controller_states();
        inspect_everything(&s);
        assert_eq!(s.controller_states(), declared);
        assert_eq!(s.coach_states(), vec![(1, None), (2, Some(vec![0]))]);
        if operation == Operation::Controller {
            // Council line 4: the attempted invocation counts once.
            let unit0 = &s.units()[2];
            assert_eq!((unit0.gate, unit0.roster_index), (2, 0));
            assert_eq!(unit0.controller_calls, 4);
            assert_eq!(declared[2], vec![3], "its declaration from tick 2");
        }
        let calls = side.calls.borrow().len();
        inspect_everything(&s);
        assert_eq!(side.calls.borrow().len(), calls);
    }
}

/// J2: the state hash covers each stream's complete draw history. A
/// stateless program that discards one draw ends with the same counter
/// whether it drew on tick 0 or tick 1, and whether it asked for a word or
/// a unit value; ruleset v11 §10.3 [council] (sprint 006 checkpoint 2,
/// J2): "Deterministic replay comparison includes the complete
/// team-program draw record, including the tick and the kind of value
/// returned."
#[test]
fn the_hash_covers_when_and_how_each_draw_was_made() {
    fn word_on_0(v: &CoachView, _: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            d.next_u64();
        }
    }
    fn word_on_1(v: &CoachView, _: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 1 {
            d.next_u64();
        }
    }
    fn unit_on_0(v: &CoachView, _: &mut [Option<Order>], d: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            d.unit_f64();
        }
    }
    let run = |script: Script| {
        let (mut s, _) = duel_with(Plan::coached(script), 0, 1);
        play_to(&mut s, 3);
        s
    };
    let runs = [run(word_on_0), run(word_on_1), run(unit_on_0)];
    let coach = |s: &Segment| {
        s.stream_positions()
            .into_iter()
            .find(|p| p.1 == Role::Coach)
            .unwrap()
            .2
    };
    for s in &runs {
        assert_eq!(coach(s), 1, "the same final counter");
        assert_eq!(s.units(), runs[0].units(), "the same play");
        assert_eq!(s.coach_states(), runs[0].coach_states());
    }
    assert_ne!(runs[0].state_hash(), runs[1].state_hash(), "tick");
    assert_ne!(runs[0].state_hash(), runs[2].state_hash(), "kind");
    assert_ne!(runs[1].state_hash(), runs[2].state_hash());
}

/// J5: a controller failure on a deployment tick. Deployment (step 1) is
/// an earlier phase and stays in the diagnostic state; nothing of the
/// controller phase is played (ruleset v11 §8, T15 [council] (sprint 006
/// checkpoint 2, J5): "Do not begin a later phase or apply the failed
/// phase's gameplay outputs. [...] Previously completed phases and
/// attempted calls may remain in the diagnostic record.").
#[test]
fn a_controller_failing_on_its_deployment_tick_leaves_its_deployment_on_record() {
    let plan = Plan {
        panic: Some((Operation::Controller, 46, Some(1))),
        ..Plan::default()
    };
    let (mut s, _) = duel_with(plan, 46, 20);
    play_to(&mut s, 46);
    let before = s.units();
    s.step();
    let failure = s.failure().expect("failed");
    assert_eq!(
        (failure.tick, failure.operation, failure.roster_index),
        (46, Operation::Controller, Some(1))
    );
    assert_eq!(s.tick(), 46, "the failed tick is not counted as completed");
    let after = s.units();
    // The units already there neither moved nor turned.
    for b in &before {
        let a = after
            .iter()
            .find(|a| (a.gate, a.roster_index) == (b.gate, b.roster_index))
            .unwrap();
        assert_eq!((a.pos, a.heading, a.speed), (b.pos, b.heading, b.speed));
    }
    // The deploying unit is on its pad, unmoved, its attempted call
    // counted once.
    let new = after
        .iter()
        .find(|a| (a.gate, a.roster_index) == (2, 1))
        .expect("deployed in step 1");
    let pad = s.teams.iter().find(|t| t.id.0 == 2).unwrap().entries[1].pad;
    assert_eq!((new.pos, new.speed, new.controller_calls), (pad, 0.0, 1));
    assert!(s.shots().is_empty());
    assert!(!s.scored());
}

/// J5: simultaneous failures in one phase are all collected, and the run
/// records the lowest gate and then the lowest roster position, however
/// the teams are listed and the units stored.
#[test]
fn simultaneous_failures_record_the_lowest_gate_and_position_in_any_order() {
    let run = |reverse: bool, key: Option<u64>| {
        let mut rules = duel_rules();
        rules.params.coach_period = 20;
        let fail_all = |gate: u32, entrant: u64| {
            team(
                gate,
                entrant,
                troopers(2),
                Plan {
                    panic: Some((Operation::Controller, 4, None)),
                    ..Plan::default()
                },
            )
        };
        let mut entries = vec![fail_all(1, 50).entry, fail_all(2, 7).entry];
        if reverse {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(rules, duel(), entries, 3).unwrap();
        while !s.finished() {
            if let Some(key) = key {
                s.permute_units(key ^ u64::from(s.tick()));
            }
            s.step();
        }
        let f = s.failure().unwrap().clone();
        (
            (f.tick, f.gate, f.operation, f.roster_index),
            s.state_hash(),
        )
    };
    let first = run(false, None);
    assert_eq!(first.0, (4, 1, Operation::Controller, Some(0)));
    for (reverse, key) in [(true, None), (false, Some(5)), (true, Some(0xbeef))] {
        assert_eq!(run(reverse, key), first, "{reverse} {key:?}");
    }
}

/// A factory that logs every construction attempt and, if `brittle`,
/// fails its first and refuses to be used again.
struct Fragile {
    inner: Team,
    brittle: bool,
    attempts: Rc<RefCell<Vec<usize>>>,
    failed: std::cell::Cell<bool>,
}

impl TeamProgram for Fragile {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn version(&self) -> &str {
        self.inner.version()
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.attempts.borrow_mut().push(setup.roster_index);
        assert!(!self.failed.get(), "a failed factory was re-entered");
        if self.brittle {
            self.failed.set(true);
            panic!("no controller for {}", setup.roster_index);
        }
        self.inner.controller(setup)
    }
}

/// K1 (Astra, sprint 006 final review): "Once a program instance has
/// failed, do not invoke it again, including for another construction
/// operation in that phase." With a deployment interval of zero every unit
/// is due on tick 0; gate 2's factory fails building position 0 and is
/// not called again for position 1, while gate 1's independent factory
/// still builds both of its units. Nothing deploys, and the failure and
/// hash are the same with the teams stored the other way round.
#[test]
fn a_failed_factory_is_not_re_entered_for_a_simultaneous_deployment() {
    let run = |reverse: bool| {
        let mut rules = duel_rules();
        rules.params.deployment_interval = 0;
        rules.params.coach_period = 20;
        let side = |gate: u32, entrant: u64, brittle: bool| {
            let attempts = Rc::new(RefCell::new(Vec::new()));
            let Side { entry, .. } = team(gate, entrant, troopers(2), Plan::default());
            let inner = Team {
                gate,
                plan: Plan::default(),
                calls: Calls::default(),
                coach_calls: CoachCalls::default(),
                got: Gots::default(),
            };
            let entry = TeamEntry {
                program: Box::new(Fragile {
                    inner,
                    brittle,
                    attempts: attempts.clone(),
                    failed: std::cell::Cell::new(false),
                }),
                ..entry
            };
            (entry, attempts)
        };
        let (one, sturdy) = side(1, 31, false);
        let (two, brittle) = side(2, 9, true);
        let mut entries = vec![one, two];
        if reverse {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(rules, duel(), entries, 3).unwrap();
        s.step();
        assert!(s.finished());
        assert_eq!(*brittle.borrow(), vec![0], "the failed factory, once");
        assert_eq!(*sturdy.borrow(), vec![0, 1], "the other factory, both");
        assert!(s.units().is_empty(), "no deployment is committed");
        assert_eq!(s.tick(), 0);
        let f = s.failure().unwrap().clone();
        (
            (f.tick, f.gate, f.operation, f.roster_index),
            s.state_hash(),
        )
    };
    let first = run(false);
    assert_eq!(first.0, (0, 2, Operation::BuildController, Some(0)));
    assert_eq!(run(true), first);
}

/// J6: "Disablement clears any undelivered order-refusal notice.
/// Subsequent refused replacements for that roster position are recorded
/// without creating a notice" (ref-10 §6 [council] (sprint 006 checkpoint
/// 2, J6)). Unit 0 is stunned on tick 5, refused on 50, finished after
/// grace on 100, and refused again on 110.
#[test]
fn disablement_clears_an_undelivered_notice() {
    fn twice(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 50 || v.tick == 110 {
            slots[0] = Some(order(99));
        }
    }
    let (mut s, side) = duel_with(Plan::coached(twice), 0, 5);
    s.script_hits([hit(5, 2, 0, 6), hit(100, 2, 0, 6)]);
    play_to(&mut s, 100);
    assert_eq!(s.pending_notices(2).unwrap(), &[Some(50), None]);
    s.step();
    assert!(matches!(s.units()[2].life, Life::Disabled { since: 100 }));
    assert_eq!(s.pending_notices(2).unwrap(), &[None, None]);
    play_to(&mut s, 120);
    assert_eq!(s.pending_notices(2).unwrap(), &[None, None]);
    // Both refusals stay on record, and count as coach faults.
    let refused: Vec<(u32, usize)> = s
        .order_records()
        .iter()
        .filter(|r| r.outcome != OrderOutcome::Accepted)
        .map(|r| (r.tick, r.roster_index))
        .collect();
    assert_eq!(refused, vec![(50, 0), (110, 0)]);
    assert_eq!(
        s.teams()[1].coach_faults,
        BTreeMap::from([(OrderRefusal::UnsupportedMode, 2)])
    );
    assert!(ticks_of(&side.calls, 0).iter().all(|&t| t <= 5));
}

/// J7 "Refusal notice": two refusals before delivery deliver the newer
/// tick.
#[test]
fn two_refusals_before_delivery_deliver_the_newer() {
    fn twice(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 || v.tick == 20 {
            slots[1] = Some(order(99));
        }
    }
    let (mut s, side) = duel_with(Plan::coached(twice), 46, 20);
    play_to(&mut s, 47);
    assert_eq!(call(&side.calls, 1, 46, false).refused, Some(20));
    assert_eq!(call(&side.calls, 1, 46, true).refused, Some(20));
}

/// J7 "Replay coverage": changing only the stored standing order of a
/// waiting unit changes the hash, and so does changing only its record.
#[test]
fn the_hash_covers_standing_orders_and_order_records_separately() {
    fn once(v: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws, _: &mut [u64]) {
        if v.tick == 0 {
            slots[1] = Some(order(2));
        }
    }
    let (mut s, _) = duel_with(Plan::coached(once), 46, 20);
    s.step();
    let base = s.state_hash();
    let team = s.teams.iter_mut().find(|t| t.id.0 == 2).unwrap();
    let kept = team.orders[1];
    team.orders[1] = order(3);
    assert_ne!(s.state_hash(), base, "the standing order alone");
    s.teams.iter_mut().find(|t| t.id.0 == 2).unwrap().orders[1] = kept;
    assert_eq!(s.state_hash(), base);
    let kept = s.order_records[0].order;
    s.order_records[0].order = order(3);
    assert_ne!(s.state_hash(), base, "the record alone");
    s.order_records[0].order = kept;
    assert_eq!(s.state_hash(), base);
}

/// J7 "Gate storage": entrants moved to other gates keep their own
/// streams. Each program's received values are the ones its entrant's
/// stream gives, from a segment seed computed independently for the
/// assignment.
#[test]
fn entrants_keep_their_streams_whatever_gate_they_play_from() {
    for (gate_a, gate_b) in [(1, 3), (3, 1)] {
        let a = team(gate_a, 9_000, reference::full_mixed(), Plan::coached(busy));
        let b = team(gate_b, 17, reference::scout_net(), Plan::coached(busy));
        let mut s = Segment::new(
            Rules::ref9(),
            Field::crossroads(),
            vec![a.entry, b.entry],
            20_261_219,
        )
        .unwrap();
        play_to(&mut s, 60);
        assert_eq!(
            s.seed(),
            segment_seed(20_261_219, "Crossroads", &[(gate_a, 9_000), (gate_b, 17)])
        );
        received_as_recorded(&s, 9_000, &a.got);
        received_as_recorded(&s, 17, &b.got);
    }
}
