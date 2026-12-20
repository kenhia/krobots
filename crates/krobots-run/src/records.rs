//! The result log: every team random draw and every coach order
//! replacement a segment recorded, one JSON object per line (JSON Lines),
//! for whoever needs the detail the concise report summarizes (ruleset
//! v11 §10.3: "Record every draw a team program makes", and "Record each
//! accepted order replacement [...] Record each refused replacement").
//!
//! `krobots-run --records FILE` writes it; the report's `records:` line
//! says where it went, or how to get it.
//!
//! **Format.** The first line is a `header` object identifying the run
//! (build, versions, seeds, final-state hash). Then one `draw` object per
//! draw, in [`Segment::draws`]'s canonical order (tick, entrant, program,
//! draw number), then one `order` object per replacement in
//! [`Segment::order_records`]'s order (tick, gate, roster position).
//!
//! Every 64-bit quantity is a string, because JSON readers commonly hold
//! numbers as doubles and would round them: a draw's `word` is
//! `0x`-prefixed hex, exact, and entrants, draw numbers and a friendly
//! target's roster position (which a refused order can set to any `usize`)
//! are decimal strings. Every coordinate of an order is given twice,
//! as `x_bits`/`y_bits` (the IEEE 754 bits in hex, exact, NaN payloads and
//! signed zero included) and as `x`/`y` (Rust's shortest round-trip
//! decimal, for reading; `NaN` and `inf` as words). A `unit` draw's value
//! is `unit_bits` and `value` in the same way.

use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::geom::Vec2;
use krobots_sim::orders::{Order, OrderOutcome, OrderRecord, ScoutOrder, Target};
use krobots_sim::random::{DrawKind, DrawRecord, Role, RANDOM_SERVICE_VERSION};
use krobots_sim::segment::Segment;
use krobots_sim::{RULES_VERSION, SCOUT_CONTROLLER_VERSION};

use crate::BUILD;

/// A JSON string literal.
fn text(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn hex(w: u64) -> String {
    text(&format!("{w:#018x}"))
}

/// An `f64` exactly (its bits) and readably.
fn float(name: &str, x: f64) -> String {
    format!(
        "{}:{},{}:{}",
        text(&format!("{name}_bits")),
        hex(x.to_bits()),
        text(name),
        text(&format!("{x:?}"))
    )
}

fn point(p: Vec2) -> String {
    format!("{{{},{}}}", float("x", p.x), float("y", p.y))
}

fn order(o: &Order) -> String {
    match o {
        Order::Unit(u) => {
            let target = match u.target {
                None => "null".to_string(),
                Some(Target::Enemy(c)) => format!("{{\"enemy\":{}}}", c.0),
                Some(Target::Friend(k)) => format!("{{\"friend\":\"{k}\"}}"),
                Some(Target::Point(p)) => format!("{{\"point\":{}}}", point(p)),
            };
            format!(
                "{{\"kind\":\"unit\",\"mode\":{},\"waypoint\":{},\"target\":{target},\"data\":[{},{},{},{}]}}",
                u.mode,
                point(u.waypoint),
                u.data[0],
                u.data[1],
                u.data[2],
                u.data[3]
            )
        }
        // ref-11 §6 [agreed]: "Every recorded `GoTo`, accepted or refused,
        // carries the flag (JSON `"keep_away":true` or `"keep_away":false`)."
        Order::Scout(ScoutOrder::GoTo {
            point: p,
            keep_away,
        }) => {
            format!(
                "{{\"kind\":\"scout\",\"go_to\":{},\"keep_away\":{keep_away}}}",
                point(*p)
            )
        }
        Order::Scout(ScoutOrder::Recall) => "{\"kind\":\"scout\",\"recall\":true}".to_string(),
    }
}

/// One draw as a line.
pub fn draw_line(d: &DrawRecord) -> String {
    let (program, position) = match d.role {
        Role::Coach => ("coach", "null".to_string()),
        Role::Controller(k) => ("controller", k.to_string()),
    };
    let value = match d.kind {
        DrawKind::Word => format!("\"kind\":\"word\",\"value\":{}", text(&d.word.to_string())),
        DrawKind::Unit => {
            let v = d.value();
            format!(
                "\"kind\":\"unit\",\"unit_bits\":{},\"value\":{}",
                hex(v.to_bits()),
                text(&format!("{v:?}"))
            )
        }
    };
    format!(
        "{{\"record\":\"draw\",\"tick\":{},\"entrant\":{},\"program\":\"{program}\",\"roster_position\":{position},\"number\":{},\"word\":{},{value}}}",
        d.tick,
        text(&d.entrant.to_string()),
        text(&d.number.to_string()),
        hex(d.word)
    )
}

/// One order replacement as a line.
pub fn order_line(r: &OrderRecord) -> String {
    let outcome = match &r.outcome {
        OrderOutcome::Accepted => "\"outcome\":\"accepted\"".to_string(),
        OrderOutcome::Refused {
            reason,
            invalid,
            retained,
        } => {
            let fields: Vec<String> = invalid.iter().map(|f| text(&format!("{f:?}"))).collect();
            format!(
                "\"outcome\":\"refused\",\"reason\":{},\"invalid\":[{}],\"retained\":{}",
                text(&format!("{reason:?}")),
                fields.join(","),
                order(retained)
            )
        }
    };
    format!(
        "{{\"record\":\"order\",\"tick\":{},\"gate\":{},\"roster_position\":{},\"order\":{},{outcome}}}",
        r.tick,
        r.gate,
        r.roster_index,
        order(&r.order)
    )
}

/// The whole result log, one line per record, each ending in a newline.
pub fn records(s: &Segment) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{{\"record\":\"header\",\"build\":{},\"rules\":{},\"configuration\":{},\"scout_controller\":{},\"random_service\":{},\"segment_seed\":{},\"ticks_played\":{},\"final_state_hash\":{}}}\n",
        text(BUILD),
        text(RULES_VERSION),
        text(CONFIG_VERSION),
        text(SCOUT_CONTROLLER_VERSION),
        text(RANDOM_SERVICE_VERSION),
        hex(s.seed()),
        s.tick(),
        hex(s.state_hash())
    ));
    for d in s.draws() {
        out.push_str(&draw_line(&d));
        out.push('\n');
    }
    for r in s.order_records() {
        out.push_str(&order_line(r));
        out.push('\n');
    }
    out
}
