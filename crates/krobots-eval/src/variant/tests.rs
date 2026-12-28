use super::*;
use crate::schedule::{Entry, Schedule};
use krobots_sim::orders::{OrderOutcome, UnitOrder};
use krobots_sim::random::{DrawRecord, Role};
use krobots_sim::reference;
use krobots_sim::segment::{Segment, TeamEntry};
use krobots_teams::Program;
use std::cell::RefCell;
use std::rc::Rc;

/// Hunter at gate 1, as each variant, against Wanderer at gate 2: 400 ticks,
/// twenty coach calls and every unit deployed.
fn hunter(variant: Variant) -> Segment {
    let name = format!("hunter:{}@Balanced", variant.name());
    let s = Schedule::new(
        &[Entry::parse(&name).unwrap()],
        &[Entry::parse("wanderer@Balanced").unwrap()],
        vec![(1, 2)],
        vec![5],
        Some(400),
    )
    .unwrap();
    let mut segment = s.set_up(&s.jobs()[0]).unwrap();
    segment.run_to_end();
    assert!(segment.failure().is_none());
    segment
}

fn coach_draws(s: &Segment) -> Vec<DrawRecord> {
    s.draws()
        .into_iter()
        .filter(|d| d.role == Role::Coach && d.entrant == 1)
        .collect()
}

fn orders_on(s: &Segment, wanted: impl Fn(u32) -> bool) -> Vec<String> {
    s.order_records()
        .iter()
        .filter(|r| r.gate == 1 && wanted(r.tick))
        .map(krobots_run::records::order_line)
        .collect()
}

#[test]
fn hunter_autonomous_has_no_coach_at_all() {
    let s = hunter(Variant::Autonomous);
    let t = &s.teams()[0];
    assert_eq!(t.program.as_deref(), Some("hunter:autonomous"));
    assert_eq!(t.version.as_deref(), Some("2"));
    assert_eq!((t.coached, t.coach_calls, t.orders_accepted), (false, 0, 0));
    assert!(orders_on(&s, |_| true).is_empty());
    assert!(coach_draws(&s).is_empty());
    // No coach, so no coach stream either.
    assert!(s
        .stream_positions()
        .iter()
        .all(|(e, role, _)| (*e, *role) != (1, Role::Coach)));
}

#[test]
fn hunter_opening_only_opens_as_full_and_then_changes_nothing() {
    let (full, opening) = (hunter(Variant::Full), hunter(Variant::OpeningOnly));
    assert_eq!(full.seed(), opening.seed());
    let opened = orders_on(&opening, |t| t == 0);
    assert!(!opened.is_empty());
    assert_eq!(opened, orders_on(&full, |t| t == 0));
    // The same draw, and in this case Hunter's only one.
    let drawn = coach_draws(&opening);
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn, coach_draws(&full));
    assert!(orders_on(&opening, |t| t > 0).is_empty());
    assert!(!orders_on(&full, |t| t > 0).is_empty(), "full goes on");
    // The engine asks as often; the team's coach answered once.
    let t = &opening.teams()[0];
    assert_eq!(t.program.as_deref(), Some("hunter:opening-only"));
    assert_eq!((t.coached, t.coach_calls), (true, 20));
    assert_eq!(Variant::OpeningOnly.calls_reaching_the_team(20), 1);
}

#[test]
fn full_is_the_team_itself() {
    let s = hunter(Variant::Full);
    let mut plain = krobots_run::setup_entries(
        vec![
            TeamEntry {
                entrant: 1,
                gate: 1,
                roster: reference::balanced(),
                program: Program::Hunter.build(false),
            },
            TeamEntry {
                entrant: 2,
                gate: 2,
                roster: reference::balanced(),
                program: Program::Wanderer.build(false),
            },
        ],
        5,
        Some(400),
        false,
        krobots_run::Shuffle::default(),
    )
    .unwrap();
    plain.run_to_end();
    assert_eq!(s.state_hash(), plain.state_hash());
}

/// Hardware, pads and deployment order are the same in every variant.
#[test]
fn hardware_is_identical() {
    let variants = Variant::ALL.map(hunter);
    for s in &variants {
        let t = &s.teams()[0];
        assert_eq!(t.roster, "Balanced");
        assert_eq!((t.roster_units, t.deployed), (11, 11));
        assert_eq!(s.pads(), variants[0].pads());
    }
}

/// What a [`Probe`]'s programs were called with.
#[derive(Clone, Debug, Default, PartialEq)]
struct Log {
    controllers: Vec<String>,
    coach_built: usize,
    coach_calls: Vec<u32>,
    /// The coach's calls so far, each time its state was asked for.
    declared: Vec<u64>,
    named: usize,
}

/// A team that writes down everything it is given, whose coach draws on
/// every call and always replaces every order: a drawn mode, and for the
/// last unit a mode that is refused.
struct Probe(Rc<RefCell<Log>>);

struct ProbeUnit;

impl Controller for ProbeUnit {
    fn command(
        &mut self,
        _: &krobots_sim::segment::View,
        draws: &mut dyn Draws,
    ) -> krobots_sim::movement::MoveCommand {
        draws.next_u64();
        krobots_sim::movement::MoveCommand::default()
    }
}

struct ProbeCoach {
    log: Rc<RefCell<Log>>,
    calls: u64,
}

impl Coach for ProbeCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        self.calls += 1;
        self.log.borrow_mut().coach_calls.push(view.tick);
        let last = slots.len() - 1;
        for (k, slot) in slots.iter_mut().enumerate() {
            let m = (draws.next_u64() % 5) as u8;
            let m = if k == last { 200 } else { m };
            *slot = Some(Order::Unit(UnitOrder::new(m, view.roster[k].pad)));
        }
    }
    fn replay_state(&self) -> Vec<u64> {
        self.log.borrow_mut().declared.push(self.calls);
        vec![self.calls]
    }
}

impl TeamProgram for Probe {
    fn name(&self) -> &str {
        self.0.borrow_mut().named += 1;
        "probe"
    }
    fn version(&self) -> &str {
        "9"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        self.0.borrow_mut().controllers.push(format!("{setup:?}"));
        Box::new(ProbeUnit)
    }
    fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
        self.0.borrow_mut().coach_built += 1;
        Some(Box::new(ProbeCoach {
            log: self.0.clone(),
            calls: 0,
        }))
    }
}

fn probe(variant: Variant) -> (Log, Segment) {
    let log = Rc::new(RefCell::new(Log::default()));
    let program = variant.field(Box::new(Probe(log.clone())));
    assert_eq!(*log.borrow(), Log::default(), "fielding calls no team code");
    let armed = reference::twin_beam_runner();
    let roster = krobots_sim::roster::Roster::from_groups("Three", vec![(3, armed)]);
    let entry = |entrant, gate, program| TeamEntry {
        entrant,
        gate,
        roster: roster.clone(),
        program,
    };
    let mut s = krobots_run::setup_entries(
        vec![
            entry(1, 1, program),
            entry(2, 2, Program::Wanderer.build(false)),
        ],
        11,
        Some(100),
        false,
        krobots_run::Shuffle::default(),
    )
    .unwrap();
    s.run_to_end();
    assert!(s.failure().is_none());
    let log = log.borrow().clone();
    (log, s)
}

/// For any program, not just Hunter: controllers are the team's own, built
/// from the same setups, and nothing in a setup or a stream tells them
/// which variant they play in.
#[test]
fn every_variant_builds_the_same_controllers_from_the_same_setups() {
    let runs = Variant::ALL.map(probe);
    let controller_draws = |s: &Segment| -> Vec<DrawRecord> {
        s.draws()
            .into_iter()
            .filter(|d| d.entrant == 1 && d.role != Role::Coach)
            .collect()
    };
    let (first, s) = &runs[0];
    assert_eq!(first.controllers.len(), 3);
    assert!(!controller_draws(s).is_empty());
    for (log, other) in &runs[1..] {
        assert_eq!(log.controllers, first.controllers);
        assert_eq!(controller_draws(other), controller_draws(s));
    }
}

#[test]
fn a_coach_that_always_acts_is_silenced_after_the_opening() {
    let (full_log, full) = probe(Variant::Full);
    let (log, opening) = probe(Variant::OpeningOnly);
    let (none_log, _) = probe(Variant::Autonomous);
    assert_eq!(full_log.coach_calls, [0, 20, 40, 60, 80]);
    assert_eq!(log.coach_calls, [0]);
    assert_eq!((none_log.coach_built, none_log.coach_calls.len()), (0, 0));
    // Tick 0 is the same call by call: every order, the refused one, and
    // every draw.
    let at0 = |s: &Segment| orders_on(s, |t| t == 0);
    assert_eq!(at0(&opening).len(), 3);
    assert_eq!(at0(&opening), at0(&full));
    assert!(opening.order_records()[2].outcome != OrderOutcome::Accepted);
    let first: Vec<_> = coach_draws(&full).into_iter().take(3).collect();
    assert_eq!(coach_draws(&opening), first);
    // Nothing after it, whatever the team's coach would have said.
    assert!(orders_on(&opening, |t| t > 0).is_empty());
    assert_eq!(opening.teams()[0].coach_faults.values().sum::<u64>(), 1);
    // Its declared state is the opening's.
    assert_eq!(opening.coach_states()[0].1, Some(vec![1]));
    // It was asked for that state at construction and after the opening,
    // and never again; the full coach, after every call.
    assert_eq!(full_log.declared, [0, 1, 2, 3, 4, 5]);
    assert_eq!(log.declared, [0, 1]);
}

/// A panic in the declaration after the opening is still the
/// declaration's failure, as it is for the full coach.
#[test]
fn a_panic_in_the_opening_declaration_fails_the_run_there() {
    struct Tongueless;
    struct Mute(bool);
    impl Coach for Mute {
        fn orders(&mut self, _: &CoachView, _: &mut [Option<Order>], _: &mut dyn Draws) {
            self.0 = true;
        }
        fn replay_state(&self) -> Vec<u64> {
            assert!(!self.0, "cannot say");
            vec![]
        }
    }
    impl TeamProgram for Tongueless {
        fn name(&self) -> &str {
            "tongueless"
        }
        fn version(&self) -> &str {
            "1"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(ProbeUnit)
        }
        fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
            Some(Box::new(Mute(false)))
        }
    }
    for variant in [Variant::Full, Variant::OpeningOnly] {
        let entry = |entrant, gate, program| TeamEntry {
            entrant,
            gate,
            roster: reference::balanced(),
            program,
        };
        let mut s = krobots_run::setup_entries(
            vec![
                entry(1, 1, variant.field(Box::new(Tongueless))),
                entry(2, 2, Program::Wanderer.build(false)),
            ],
            1,
            Some(100),
            false,
            krobots_run::Shuffle::default(),
        )
        .unwrap();
        assert!(s.failure().is_none(), "construction's declaration is fine");
        s.run_to_end();
        let f = s.failure().expect("a failed run");
        assert_eq!(format!("{:?}", f.operation), "DeclareCoach");
        assert_eq!((f.gate, f.tick), (1, 0));
        assert!(f.message.contains("cannot say"), "{}", f.message);
    }
}

/// The team is asked its name only where the engine guards the call, so a
/// panic there is a failed run and not a crash of the harness.
#[test]
fn a_program_that_cannot_name_itself_fails_the_run() {
    struct Nameless;
    impl TeamProgram for Nameless {
        fn name(&self) -> &str {
            panic!("who am I?")
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
            Box::new(ProbeUnit)
        }
    }
    let roster = reference::balanced();
    let entry = |entrant, gate, program| TeamEntry {
        entrant,
        gate,
        roster: roster.clone(),
        program,
    };
    let s = krobots_run::setup_entries(
        vec![
            entry(1, 1, Variant::Autonomous.field(Box::new(Nameless))),
            entry(2, 2, Program::Wanderer.build(false)),
        ],
        1,
        None,
        false,
        krobots_run::Shuffle::default(),
    )
    .unwrap();
    assert_eq!(s.failure().map(|f| f.message.as_str()), Some("who am I?"));
}
