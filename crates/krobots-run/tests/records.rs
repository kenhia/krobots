//! The result log (Astra, sprint 006 checkpoint 2, J3): every team random
//! draw and every coach order replacement, refusal diagnostics included,
//! machine-readable, exact words and submitted float bits preserved.

use krobots_run::records::records;
use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::movement::MoveCommand;
use krobots_sim::orders::{Order, OrderOutcome, ScoutOrder, UnitOrder};
use krobots_sim::random::{DrawKind, Role};
use krobots_sim::reference;
use krobots_sim::segment::{
    Coach, CoachView, Controller, Draws, Segment, TeamEntry, TeamProgram, UnitSetup, View,
};
use krobots_sim::unit::{Rules, UnitKind};
use serde_json::Value;

/// A NaN with a payload a float round trip through decimal would lose.
const NAN: u64 = 0x7ff8_0000_dead_beef;

struct Drawing;
impl Controller for Drawing {
    fn command(&mut self, _: &View, d: &mut dyn Draws) -> MoveCommand {
        d.next_u64();
        d.unit_f64();
        MoveCommand::default()
    }
}

/// On tick 0, a scout order for the scout at roster position 0, a refused
/// order with a NaN payload and a negative zero for the first other unit,
/// and an accepted one for the next; one draw every call.
struct Ordering;
impl Coach for Ordering {
    fn orders(&mut self, v: &CoachView, slots: &mut [Option<Order>], d: &mut dyn Draws) {
        d.next_u64();
        if v.tick == 0 {
            let mut units =
                (0..v.roster.len()).filter(|&k| v.roster[k].spec.kind != UnitKind::Scout);
            let (one, two) = (units.next().unwrap(), units.next().unwrap());
            slots[0] = Some(Order::Scout(ScoutOrder::Recall));
            slots[one] = Some(Order::Unit(UnitOrder {
                mode: 16,
                waypoint: Vec2::new(f64::from_bits(NAN), -0.0),
                target: None,
                data: [1, 2, 3, u32::MAX],
            }));
            slots[two] = Some(Order::Unit(UnitOrder::new(4, Vec2::new(500.0, 300.0))));
        }
    }
}

struct Team;
impl TeamProgram for Team {
    fn name(&self) -> &str {
        "records test"
    }
    fn version(&self) -> &str {
        "1"
    }
    fn controller(&self, _: &UnitSetup) -> Box<dyn Controller> {
        Box::new(Drawing)
    }
    fn coach(&self, _: &krobots_sim::segment::CoachSetup) -> Option<Box<dyn Coach>> {
        Some(Box::new(Ordering))
    }
}

fn played() -> Segment {
    let entries = vec![
        TeamEntry {
            entrant: 1,
            gate: 1,
            roster: reference::balanced(),
            program: Box::new(Team),
        },
        TeamEntry {
            entrant: 2,
            gate: 3,
            roster: reference::swarm(),
            program: Box::new(Team),
        },
    ];
    let mut s = Segment::new(Rules::ref9(), Field::crossroads(), entries, 7).unwrap();
    for _ in 0..30 {
        s.step();
    }
    s
}

fn hex(v: &Value) -> u64 {
    let s = v.as_str().expect("a hex string");
    u64::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
}

#[test]
fn the_result_log_holds_every_draw_and_order_exactly() {
    let s = played();
    let text = records(&s);
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    let header = &lines[0];
    assert_eq!(header["record"], "header");
    assert_eq!(hex(&header["final_state_hash"]), s.state_hash());
    assert_eq!(hex(&header["segment_seed"]), s.seed());
    assert_eq!(header["random_service"], "krobots-team-random-v1");

    // Every draw, in the canonical order, word exact.
    let draws = s.draws();
    let logged: Vec<&Value> = lines.iter().filter(|l| l["record"] == "draw").collect();
    assert_eq!(logged.len(), draws.len());
    assert!(draws.iter().any(|d| d.role == Role::Coach));
    assert!(draws.iter().any(|d| d.kind == DrawKind::Unit));
    for (l, d) in logged.iter().zip(&draws) {
        assert_eq!(l["tick"].as_u64(), Some(u64::from(d.tick)));
        assert_eq!(l["entrant"].as_str(), Some(d.entrant.to_string().as_str()));
        assert_eq!(l["number"].as_str(), Some(d.number.to_string().as_str()));
        assert_eq!(hex(&l["word"]), d.word);
        match d.role {
            Role::Coach => {
                assert_eq!(l["program"], "coach");
                assert!(l["roster_position"].is_null());
            }
            Role::Controller(k) => {
                assert_eq!(l["program"], "controller");
                assert_eq!(l["roster_position"].as_u64(), Some(k as u64));
            }
        }
        match d.kind {
            DrawKind::Word => {
                assert_eq!(l["kind"], "word");
                assert_eq!(l["value"].as_str(), Some(d.word.to_string().as_str()));
            }
            DrawKind::Unit => {
                assert_eq!(l["kind"], "unit");
                assert_eq!(hex(&l["unit_bits"]), d.value().to_bits());
            }
        }
    }

    // Every replacement, with its refusal diagnostics and submitted bits.
    let orders: Vec<&Value> = lines.iter().filter(|l| l["record"] == "order").collect();
    assert_eq!(orders.len(), s.order_records().len());
    assert_eq!(lines.len(), 1 + draws.len() + orders.len());
    let refused = orders
        .iter()
        .find(|o| o["reason"] == "UnsupportedMode")
        .expect("the malformed order");
    assert_eq!(refused["outcome"], "refused");
    assert_eq!(
        refused["invalid"],
        serde_json::json!(["Mode", "Waypoint"]),
        "every invalid field"
    );
    let waypoint = &refused["order"]["waypoint"];
    assert_eq!(hex(&waypoint["x_bits"]), NAN, "the NaN payload, exactly");
    assert_eq!(hex(&waypoint["y_bits"]), (-0.0f64).to_bits(), "signed zero");
    assert_eq!(
        refused["order"]["data"],
        serde_json::json!([1, 2, 3, u32::MAX])
    );
    assert_eq!(refused["retained"]["kind"], "unit");
    assert_eq!(refused["retained"]["mode"], 0);
    assert!(orders
        .iter()
        .any(|o| o["outcome"] == "accepted" && o["order"]["mode"] == 4));
    assert!(orders.iter().any(|o| o["order"]["recall"] == true));
    // Each record matches the simulator's, in order.
    for (o, r) in orders.iter().zip(s.order_records()) {
        assert_eq!(o["tick"].as_u64(), Some(u64::from(r.tick)));
        assert_eq!(o["gate"].as_u64(), Some(u64::from(r.gate)));
        assert_eq!(o["roster_position"].as_u64(), Some(r.roster_index as u64));
        assert_eq!(
            o["outcome"] == "accepted",
            r.outcome == OrderOutcome::Accepted
        );
    }
}

/// The concise report says where the detail is, or how to get it.
#[test]
fn the_report_points_at_the_result_log() {
    let m = krobots_run::Match {
        seed: 7,
        teams: vec![
            (1, 1, reference::balanced()),
            (2, 2, reference::scout_net()),
        ],
        hits: Vec::new(),
        hold_fire: false,
        programs: vec![
            krobots_teams::Program::Wanderer,
            krobots_teams::Program::Hunter,
        ],
        ticks: Some(5),
    };
    let s = krobots_run::play(&m, Default::default()).unwrap();
    let plain = krobots_run::report(&m, Default::default(), &s);
    assert!(plain.contains("not written (--records FILE writes each one, as JSON Lines)"));
    let named = krobots_run::report_with(&m, Default::default(), &s, Some("out.jsonl"));
    assert!(named.contains("each written to out.jsonl (JSON Lines)"));
}
