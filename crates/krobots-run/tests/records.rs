//! The result log (Astra, sprint 006 checkpoint 2, J3): every team random
//! draw and every coach order replacement, refusal diagnostics included,
//! machine-readable, exact words and submitted float bits preserved.

use krobots_run::records::records;
use krobots_sim::field::Field;
use krobots_sim::geom::Vec2;
use krobots_sim::movement::MoveCommand;
use krobots_sim::orders::{same_bits, Order, OrderOutcome, ScoutOrder, Target, UnitOrder};
use krobots_sim::random::{DrawKind, Role};
use krobots_sim::reference;
use krobots_sim::segment::{
    Coach, CoachView, Controller, Draws, Segment, TeamEntry, TeamProgram, UnitSetup, View,
};
use krobots_sim::sensing::ContactId;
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

/// A friendly roster position no double holds exactly (2^53 + 1), on a
/// 64-bit build (K2).
const HUGE: usize = (1usize << 53) + 1;

/// On tick 0, a scout order for the scout at roster position 0, a refused
/// order with a NaN payload and a negative zero for the first other unit,
/// and an accepted one for the next. On tick 20, every target kind and
/// both scout orders: an accepted `GoTo`, a refused one (off the field),
/// an enemy target (the first contact in sight, accepted, and one never
/// seen, refused), a friendly target (accepted, and one past 2^53,
/// refused) and a point target. One draw every call.
struct Ordering;
impl Coach for Ordering {
    fn orders(&mut self, v: &CoachView, slots: &mut [Option<Order>], d: &mut dyn Draws) {
        d.next_u64();
        let units: Vec<usize> = (0..v.roster.len())
            .filter(|&k| v.roster[k].spec.kind != UnitKind::Scout)
            .collect();
        let with = |mode: u8, target: Target| {
            Some(Order::Unit(UnitOrder {
                mode,
                waypoint: Vec2::new(400.0, 300.0),
                target: Some(target),
                data: [7, 0, 0, 9],
            }))
        };
        // Both rosters start with at least three scouts (A5): scout 1
        // keeps its default `GoTo` (keep-away on) and is sent an invalid
        // destination with keep-away off on tick 20; scout 2 is sent a point
        // with keep-away on at tick 0 and the same point with it off at
        // tick 20, a flag-only replacement.
        let flagged = |keep_away: bool| {
            Some(Order::Scout(ScoutOrder::GoTo {
                point: Vec2::new(321.0, 123.0),
                keep_away,
            }))
        };
        if v.tick == 0 {
            slots[2] = flagged(true);
            slots[0] = Some(Order::Scout(ScoutOrder::Recall));
            slots[units[0]] = Some(Order::Unit(UnitOrder {
                mode: 16,
                waypoint: Vec2::new(f64::from_bits(NAN), -0.0),
                target: None,
                data: [1, 2, 3, u32::MAX],
            }));
            slots[units[1]] = Some(Order::Unit(UnitOrder::new(4, Vec2::new(500.0, 300.0))));
        }
        if v.tick == 20 {
            slots[0] = Some(Order::Scout(ScoutOrder::GoTo {
                point: Vec2::new(100.0, 200.0),
                keep_away: false,
            }));
            slots[units[2]] = Some(Order::Scout(ScoutOrder::go_to(Vec2::new(-1.0, 5.0))));
            slots[1] = Some(Order::Scout(ScoutOrder::GoTo {
                point: Vec2::new(5.0, f64::INFINITY),
                keep_away: false,
            }));
            slots[2] = flagged(false);
            if let Some(seen) = v.picture.contacts.first() {
                slots[units[3]] = with(2, Target::Enemy(seen.contact));
            }
            slots[units[4]] = with(2, Target::Enemy(ContactId(u32::MAX)));
            slots[units[5]] = with(3, Target::Friend(units[0]));
            slots[units[6]] = with(3, Target::Friend(HUGE));
            slots[units[1]] = with(1, Target::Point(Vec2::new(250.5, 0.0)));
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
    played_as(false, None)
}

/// The same segment with the teams stored the other way round and, with
/// a key, the units permuted before every tick.
fn played_as(reverse: bool, key: Option<u64>) -> Segment {
    let mut entries = vec![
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
    if reverse {
        entries.reverse();
    }
    let mut s = Segment::new(Rules::ref9(), Field::crossroads(), entries, 7).unwrap();
    for _ in 0..30 {
        if let Some(key) = key {
            s.permute_units(key ^ u64::from(s.tick()));
        }
        s.step();
    }
    s
}

fn bits(v: &Value, name: &str) -> f64 {
    let x = f64::from_bits(hex(&v[format!("{name}_bits").as_str()]));
    // The readable decimal agrees wherever a decimal can.
    let shown = v[name].as_str().expect("a decimal string");
    if x.is_finite() {
        assert_eq!(shown.parse::<f64>().unwrap().to_bits(), x.to_bits(), "{v}");
    }
    x
}

fn point(v: &Value) -> Vec2 {
    Vec2::new(bits(v, "x"), bits(v, "y"))
}

/// An order rebuilt from its JSON alone, every field.
fn parse_order(v: &Value) -> Order {
    match v["kind"].as_str().unwrap() {
        "unit" => {
            let t = &v["target"];
            let target = if t.is_null() {
                None
            } else if let Some(c) = t.get("enemy") {
                Some(Target::Enemy(ContactId(c.as_u64().unwrap() as u32)))
            } else if let Some(k) = t.get("friend") {
                // A decimal string, so no reader's double rounds it (K2).
                Some(Target::Friend(
                    k.as_str().expect("a string").parse().unwrap(),
                ))
            } else {
                Some(Target::Point(point(&t["point"])))
            };
            let data: Vec<u32> = v["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| w.as_u64().unwrap() as u32)
                .collect();
            Order::Unit(UnitOrder {
                mode: v["mode"].as_u64().unwrap() as u8,
                waypoint: point(&v["waypoint"]),
                target,
                data: [data[0], data[1], data[2], data[3]],
            })
        }
        "scout" if v["recall"] == true => Order::Scout(ScoutOrder::Recall),
        "scout" => Order::Scout(ScoutOrder::GoTo {
            point: point(&v["go_to"]),
            keep_away: v["keep_away"]
                .as_bool()
                .expect("every GoTo carries keep_away"),
        }),
        other => panic!("unknown kind {other}"),
    }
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
    assert_eq!(header["rules"], "draft-12");
    assert_eq!(header["configuration"], "ref-12");
    assert_eq!(header["scout_controller"], "scout-2");
    assert_eq!(header["maths"], "krobots-maths-1");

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
    // ref-11 §6: every recorded `GoTo`, accepted, refused or retained,
    // carries `keep_away`; `Recall` is recorded as before, without it.
    let scout_orders: Vec<&Value> = orders
        .iter()
        .flat_map(|o| [&o["order"], &o["retained"]])
        .filter(|o| o["kind"] == "scout")
        .collect();
    for o in &scout_orders {
        if o["recall"] == true {
            assert!(o.get("keep_away").is_none(), "{o}");
        } else {
            assert!(o["keep_away"].is_boolean(), "{o}");
        }
    }
    for flag in [true, false] {
        assert!(
            scout_orders.iter().any(|o| o["keep_away"] == flag),
            "a GoTo with keep_away {flag}"
        );
    }
    // A5: a refused GoTo addressed to a scout records the attempted flag
    // and the retained GoTo's flag independently.
    let refused_go_to = orders
        .iter()
        .find(|o| {
            o["outcome"] == "refused"
                && o["order"]["kind"] == "scout"
                && o["retained"]["kind"] == "scout"
        })
        .expect("a refused GoTo for a scout");
    assert_eq!(refused_go_to["reason"], "InvalidPoint");
    assert_eq!(refused_go_to["order"]["keep_away"], false);
    assert_eq!(refused_go_to["retained"]["keep_away"], true);
    // And an accepted flag-only replacement: the same scout, the same
    // point, the flag on and then off.
    let at = |o: &Value| o["order"]["go_to"]["x"] == "321.0";
    let flag_only: Vec<&Value> = orders
        .iter()
        .filter(|o| o["outcome"] == "accepted" && at(o))
        .copied()
        .collect();
    assert_eq!(flag_only.len(), 4, "scout 2 of each team, twice");
    for gate in [1, 3] {
        let mine: Vec<&Value> = flag_only
            .iter()
            .filter(|o| o["gate"] == gate)
            .copied()
            .collect();
        assert_eq!(
            mine.iter()
                .map(|o| (o["tick"].as_u64(), o["order"]["keep_away"].as_bool()))
                .collect::<Vec<_>>(),
            vec![(Some(0), Some(true)), (Some(20), Some(false))]
        );
        assert_eq!(mine[0]["order"]["go_to"], mine[1]["order"]["go_to"]);
    }
    // Each record, rebuilt from its JSON alone, is the simulator's, field
    // for field and bit for bit (K3).
    for (o, r) in orders.iter().zip(s.order_records()) {
        assert_eq!(o["tick"].as_u64(), Some(u64::from(r.tick)));
        assert_eq!(o["gate"].as_u64(), Some(u64::from(r.gate)));
        assert_eq!(o["roster_position"].as_u64(), Some(r.roster_index as u64));
        assert!(same_bits(&parse_order(&o["order"]), &r.order), "{o}");
        match &r.outcome {
            OrderOutcome::Accepted => {
                assert_eq!(o["outcome"], "accepted");
                assert!(o.get("retained").is_none() && o.get("reason").is_none());
            }
            OrderOutcome::Refused {
                reason,
                invalid,
                retained,
            } => {
                assert_eq!(o["outcome"], "refused");
                assert_eq!(o["reason"].as_str(), Some(format!("{reason:?}").as_str()));
                let fields: Vec<String> = invalid.iter().map(|f| format!("{f:?}")).collect();
                assert_eq!(o["invalid"], serde_json::json!(fields));
                assert!(same_bits(&parse_order(&o["retained"]), retained), "{o}");
            }
        }
    }
    // Every target kind and both scout orders are there, accepted and
    // refused as intended.
    let find = |pred: &dyn Fn(&Order) -> bool, accepted: bool| {
        s.order_records()
            .iter()
            .any(|r| pred(&r.order) && (r.outcome == OrderOutcome::Accepted) == accepted)
    };
    let target = |o: &Order| match o {
        Order::Unit(u) => u.target,
        Order::Scout(_) => None,
    };
    let go_to = |o: &Order| matches!(o, Order::Scout(ScoutOrder::GoTo { .. }));
    assert!(find(&go_to, true) && find(&go_to, false));
    let enemy = |o: &Order| matches!(target(o), Some(Target::Enemy(_)));
    assert!(find(&enemy, false));
    let friend = |o: &Order| matches!(target(o), Some(Target::Friend(k)) if k < HUGE);
    assert!(find(&friend, true));
    let huge = |o: &Order| target(o) == Some(Target::Friend(HUGE));
    assert!(find(&huge, false));
    let at = |o: &Order| matches!(target(o), Some(Target::Point(_)));
    assert!(find(&at, true));
    // K2: the huge friendly position is a string in the log, exact.
    let huge_line = orders
        .iter()
        .find(|o| o["order"]["target"]["friend"].as_str() == Some(HUGE.to_string().as_str()))
        .expect("the huge friendly target");
    assert_eq!(huge_line["reason"], "InvalidTarget");
    assert!(text.contains(&format!("{{\"friend\":\"{HUGE}\"}}")));
}

/// K3: equivalent executions write the same log, byte for byte, however
/// the teams are stored and the units ordered.
#[test]
fn the_result_log_is_the_same_bytes_under_reordering() {
    let first = records(&played());
    for (reverse, key) in [(true, None), (false, Some(3)), (true, Some(0xfeed))] {
        assert_eq!(
            records(&played_as(reverse, key)),
            first,
            "{reverse} {key:?}"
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
        diagnostic: false,
    };
    let s = krobots_run::play(&m, Default::default()).unwrap();
    let plain = krobots_run::report(&m, Default::default(), &s);
    assert!(plain.contains("not written (--records FILE writes each one, as JSON Lines)"));
    let named = krobots_run::report_with(&m, Default::default(), &s, Some("out.jsonl"));
    assert!(named.contains("each written to out.jsonl (JSON Lines)"));
}
