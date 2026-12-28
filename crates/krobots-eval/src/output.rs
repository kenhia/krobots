//! What a run writes. `segments.jsonl` is one `header` object, one `entry`
//! object per team fielded, then one `segment` object per segment, in the
//! schedule's order. It holds nothing about how the run was carried out (no
//! clock, thread count or machine), so two machines playing the same build
//! and schedule write the same bytes.

use crate::json::Json;
use crate::record::gates;
use crate::schedule::{Entry, Schedule, SIDES};
use crate::variant::VARIANTS_VERSION;
use krobots_run::BUILD;
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::random::RANDOM_SERVICE_VERSION;
use krobots_sim::unit::Rules;
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};

/// Where the seeds came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedSource {
    /// The list's name.
    pub list: String,
    /// `development` or `held-out`.
    pub kind: &'static str,
    /// How many seeds the whole list has; the run may use fewer.
    pub of: usize,
    /// The commit the programs were frozen at, for a held-out list.
    pub frozen: Option<String>,
}

/// The run's first line.
pub fn header(schedule: &Schedule, seeds: &SeedSource) -> Json {
    let named = Rules::ref9().params.segment_ticks;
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
        ("field", Json::text("Crossroads")),
        (
            "tick_limit",
            Json::Int(schedule.ticks.unwrap_or(named).into()),
        ),
        (
            "tick_limit_is_an_override",
            Json::Bool(schedule.ticks.is_some_and(|t| t != named)),
        ),
        ("seed_list", Json::text(&seeds.list)),
        ("seed_kind", Json::text(seeds.kind)),
        ("seed_list_length", Json::Int(seeds.of as u64)),
        ("frozen", Json::option(seeds.frozen.clone(), Json::Text)),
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
            Json::List(
                schedule
                    .pairings
                    .iter()
                    .map(|p| Json::List(p.teams.iter().map(|t| Json::text(t.label())).collect()))
                    .collect(),
            ),
        ),
        ("segments", Json::Int(schedule.jobs().len() as u64)),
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

/// One line per entry: its complete roster, in deployment order, with
/// prices (ruleset v10 §10.3).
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
        ("roster", Json::text(&e.roster.name)),
        (
            "units",
            Json::List(
                built
                    .units
                    .iter()
                    .map(|u| {
                        Json::object([
                            ("design", Json::text(&u.name)),
                            ("price", Json::Int(u.price.into())),
                        ])
                    })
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
