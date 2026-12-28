//! What a run writes, in three files. `segments.jsonl` is one `header`
//! object, one `entry` object per team fielded, then one `segment` object
//! per segment, in the schedule's order. `summary.jsonl` and `summary.md`
//! are the report ([`crate::report`]). None of them holds anything about how
//! the run was carried out (no clock, thread count, path or machine; that is
//! the ledger's), so two machines playing the same build and schedule write
//! the same bytes.

use crate::json::Json;
use crate::record::gates;
use crate::schedule::{Entry, Schedule, HOLD_FIRE, SIDES};
use crate::seeds::Kind;
use crate::variant::VARIANTS_VERSION;
use krobots_run::BUILD;
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::random::RANDOM_SERVICE_VERSION;
use krobots_sim::unit::{Rules, UnitChoice};
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};
use sha2::{Digest, Sha256};

/// Where the seeds came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedSource {
    /// The list's name.
    pub list: String,
    /// Development or held out.
    pub kind: Kind,
    /// How many seeds the whole list has; the run may use fewer.
    pub of: usize,
    /// The commit the programs were frozen at, for a held-out list.
    pub frozen: Option<String>,
}

/// SHA-256 in hex, as `sha256sum` prints it.
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// What is played, whatever build plays it: a digest of the complete
/// entries, the pairings, the gate pairs, the seeds and the tick limit. Two
/// runs with the same one can be compared segment by segment.
pub fn schedule_id(schedule: &Schedule) -> String {
    let mut text = String::new();
    for e in entries(schedule) {
        text.push_str(&format!("{}\n", entry_line(e)));
    }
    text.push_str(&format!("{}\n", plan(schedule)));
    sha256(text.as_bytes())[..16].to_string()
}

fn plan(schedule: &Schedule) -> Json {
    let named = Rules::ref9().params.segment_ticks;
    let pairing = |p: &crate::schedule::Pairing| {
        Json::List(p.teams.iter().map(|t| Json::text(t.label())).collect())
    };
    Json::object([
        ("field", Json::text("Crossroads")),
        (
            "tick_limit",
            Json::Int(schedule.ticks.unwrap_or(named).into()),
        ),
        (
            "tick_limit_is_an_override",
            Json::Bool(schedule.ticks.is_some_and(|t| t != named)),
        ),
        (
            "seeds",
            Json::List(
                schedule
                    .seeds
                    .iter()
                    .map(|s| Json::text(s.to_string()))
                    .collect(),
            ),
        ),
        (
            "gate_pairs",
            Json::List(schedule.gates.iter().map(|g| gates(*g)).collect()),
        ),
        (
            "pairings",
            Json::List(schedule.pairings.iter().map(pairing).collect()),
        ),
        ("segments", Json::Int(schedule.jobs().len() as u64)),
    ])
}

/// The run's first line.
pub fn header(schedule: &Schedule, seeds: &SeedSource) -> Json {
    Json::object([
        ("record", Json::text("header")),
        ("build", Json::text(BUILD)),
        ("rules", Json::text(RULES_VERSION)),
        ("configuration", Json::text(CONFIG_VERSION)),
        ("scout_controller", Json::text(SCOUT_CONTROLLER_VERSION)),
        ("maths", Json::text(MATHS_VERSION)),
        ("random_service", Json::text(RANDOM_SERVICE_VERSION)),
        ("variants", Json::text(VARIANTS_VERSION)),
        ("compute", Json::text("unmetered")),
        ("schedule", Json::text(schedule_id(schedule))),
        ("seed_list", Json::text(&seeds.list)),
        ("seed_kind", Json::text(seeds.kind.name())),
        ("seed_list_length", Json::Int(seeds.of as u64)),
        ("frozen", Json::option(seeds.frozen.clone(), Json::Text)),
        ("plan", plan(schedule)),
    ])
}

/// Every entry of the run once, in the order first listed.
pub fn entries(schedule: &Schedule) -> Vec<&Entry> {
    let mut out: Vec<&Entry> = Vec::new();
    for side in SIDES {
        for p in &schedule.pairings {
            if !out.contains(&&p.teams[side]) {
                out.push(&p.teams[side]);
            }
        }
    }
    out
}

/// One roster unit as the team chose it: a standard unit, or a custom
/// design's chassis and parts in declared order, with each sensor's mount.
fn unit(choice: &UnitChoice, price: u32) -> Json {
    let price = Json::Int(price.into());
    match choice {
        UnitChoice::Scout => {
            Json::object([("standard", Json::text("XS spec scout")), ("price", price)])
        }
        UnitChoice::Trooper => {
            Json::object([("standard", Json::text("Trooper")), ("price", price)])
        }
        UnitChoice::Custom(d) => Json::object([
            ("custom", Json::text(&d.name)),
            ("chassis", Json::text(format!("{:?}", d.chassis))),
            (
                "parts",
                Json::List(
                    d.parts
                        .iter()
                        .map(|p| {
                            Json::object([
                                ("component", Json::text(format!("{:?}", p.id))),
                                (
                                    "mount",
                                    Json::option(p.mount, |m| Json::text(format!("{m:?}"))),
                                ),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("price", price),
        ]),
    }
}

/// One line per entry: its program, its fixed parameters and its complete
/// roster, in deployment order, with prices (ruleset v10 §10.3).
pub fn entry_line(e: &Entry) -> Json {
    let rules = Rules::ref9();
    let built = rules
        .build_roster(&e.roster)
        .expect("checked when the schedule was made");
    Json::object([
        ("record", Json::text("entry")),
        ("entry", Json::text(e.label())),
        ("program", Json::text(e.program.name())),
        ("variant", Json::text(e.variant.name())),
        (
            "parameters",
            Json::object([("hold_fire", Json::Bool(HOLD_FIRE))]),
        ),
        ("roster", Json::text(&e.roster.name)),
        (
            "units",
            Json::List(
                e.roster
                    .units
                    .iter()
                    .zip(&built.units)
                    .map(|(choice, built)| unit(choice, built.price))
                    .collect(),
            ),
        ),
        ("spent", Json::Int(built.total.into())),
        ("spent_on_standard", Json::Int(built.standard_total.into())),
        (
            "unused",
            Json::Int(rules.params.team_budget.saturating_sub(built.total).into()),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_sim::catalogue::{ComponentId, Mount};

    #[test]
    fn a_custom_unit_is_written_part_by_part() {
        let mut e = Entry::parse("wanderer@Balanced").unwrap();
        let line = |e: &Entry| -> serde_json::Value {
            serde_json::from_str(&entry_line(e).to_string()).unwrap()
        };
        let before = line(&e);
        assert_eq!(before["parameters"]["hold_fire"], false);
        let units = before["units"].as_array().unwrap();
        assert_eq!(units.len(), e.roster.units.len());
        let prices: u64 = units.iter().map(|u| u["price"].as_u64().unwrap()).sum();
        assert_eq!(before["spent"], prices);
        // Turning one sensor changes the line, though not the name or price.
        let (at, turned) = e
            .roster
            .units
            .iter()
            .enumerate()
            .find_map(|(k, u)| match u {
                UnitChoice::Custom(d) => {
                    let mut d = d.clone();
                    let p = d.parts.iter_mut().find(|p| p.mount.is_some())?;
                    p.mount = Some(match p.mount {
                        Some(Mount::Rear) => Mount::Front,
                        _ => Mount::Rear,
                    });
                    Some((k, d))
                }
                _ => None,
            })
            .expect("a custom unit with a sensor");
        let parts: Vec<ComponentId> = turned.parts.iter().map(|p| p.id).collect();
        let written: Vec<String> = units[at]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["component"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(
            written,
            parts.iter().map(|p| format!("{p:?}")).collect::<Vec<_>>()
        );
        e.roster.units[at] = UnitChoice::Custom(turned);
        let after = line(&e);
        assert_eq!(after["units"][at]["price"], units[at]["price"]);
        assert_ne!(after["units"][at], units[at]);
    }

    #[test]
    fn a_digest_is_what_sha256sum_prints() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
