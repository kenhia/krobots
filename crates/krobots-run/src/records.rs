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
//! (build, versions, the result's status from [`Status`] and whether the
//! run is diagnostic, seeds, final-state hash). Then one `draw` object per
//! draw, in [`Segment::draws`]'s canonical order (tick, entrant, program,
//! draw number), then one `order` object per replacement in
//! [`Segment::order_records`]'s order (tick, gate, roster position), then
//! the armed-contention records of [`result_lines`]: `elimination`,
//! `ending` and `team_end`. Exact credits are fractions in lowest terms,
//! as strings.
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
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};

use crate::{Status, BUILD};
use krobots_sim::metrics::Unarmed;
use krobots_sim::scoring::Credit;

/// A JSON string literal.
pub fn text(s: &str) -> String {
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
        "{{\"record\":\"header\",\"build\":{},\"rules\":{},\"configuration\":{},\"scout_controller\":{},\"maths\":{},\"random_service\":{},\"result\":{},\"diagnostic\":{},\"segment_seed\":{},\"ticks_played\":{},\"final_state_hash\":{}}}\n",
        text(BUILD),
        text(RULES_VERSION),
        text(CONFIG_VERSION),
        text(SCOUT_CONTROLLER_VERSION),
        text(MATHS_VERSION),
        text(RANDOM_SERVICE_VERSION),
        text(Status::of(s).name()),
        s.is_diagnostic(),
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
    for line in result_lines(s) {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// An exact credit: its fraction in lowest terms (`"137/9"`, `"-3"`).
fn credit(c: &Credit) -> String {
    text(&c.to_string())
}

fn unarmed(u: &Unarmed) -> String {
    format!(
        "\"unarmed_units\":{},\"unarmed_value\":{}",
        u.units,
        credit(&u.value)
    )
}

/// The ending and the armed-contention statistics (ruleset v12 §9.5,
/// §9.6, §10.3): one `elimination` line per eliminated team, by gate; one
/// `ending` line once the segment has ended; one `team_end` line per team
/// with its unarmed units at segment end, by gate.
pub fn result_lines(s: &Segment) -> Vec<String> {
    let m = s.metrics();
    let mut out: Vec<String> = m
        .eliminations
        .iter()
        .map(|(gate, e)| {
            format!(
                "{{\"record\":\"elimination\",\"gate\":{gate},\"tick\":{},{},\"friendly\":{}}}",
                e.tick,
                unarmed(&e.unarmed),
                e.friendly
            )
        })
        .collect();
    if let Some(e) = s.ending() {
        let contenders: Vec<String> = e.contenders.iter().map(|g| g.to_string()).collect();
        let survivor = match &e.bonus {
            None => "null".to_string(),
            Some((gate, amount)) => {
                let (beaten, tied) = crate::survivor_standing(&s.scores(), *gate);
                let (before, on) = m
                    .credit_at_first_elimination
                    .get(gate)
                    .map_or(("null".to_string(), "null".to_string()), |(b, o)| {
                        (credit(b), credit(o))
                    });
                format!(
                    "{{\"gate\":{gate},\"bonus\":{},\"credit_before_first_elimination\":{before},\"credit_on_first_elimination\":{on},\"loses_on_points\":{beaten},\"tied\":{tied}}}",
                    credit(amount)
                )
            }
        };
        out.push(format!(
            "{{\"record\":\"ending\",\"reason\":{},\"last_tick\":{},\"tick_limit\":{},\"firing_closed\":{},\"contenders\":[{}],\"survivor\":{survivor}}}",
            text(&format!("{:?}", e.reason)),
            e.last_tick,
            e.tick_limit,
            s.firing_closed().map_or("null".to_string(), |t| t.to_string()),
            contenders.join(",")
        ));
    }
    for (gate, u) in &m.unarmed_at_end {
        let raw = s
            .scores()
            .into_iter()
            .find(|x| x.gate == *gate)
            .map_or("null".to_string(), |x| credit(&x.raw()));
        out.push(format!(
            "{{\"record\":\"team_end\",\"gate\":{gate},\"raw_score\":{raw},{}}}",
            unarmed(u)
        ));
    }
    out
}
