//! `summary.md`: the report for people. The same figures as
//! `summary.jsonl`, rounded.

use crate::output::{schedule_id, SeedSource};
use crate::report::{Event, Report};
use crate::schedule::{entrant, Against, Comparison};
use crate::stats::Estimate;
use krobots_run::BUILD;
use krobots_sim::config::CONFIG_VERSION;
use krobots_sim::scoring::{show, Credit};
use krobots_sim::unit::Rules;
use krobots_sim::{MATHS_VERSION, RULES_VERSION, SCOUT_CONTROLLER_VERSION};

/// A mean and its interval: `+12.3 [-4.5, 29.1]`.
fn interval(e: &Estimate, places: usize) -> String {
    let Some(mean) = &e.mean else {
        return "no estimate".to_string();
    };
    let shown = show(mean, places as u32);
    let sign = if shown.starts_with('-') { "" } else { "+" };
    match e.interval {
        Some([low, high]) => format!("{sign}{shown} [{low:.places$}, {high:.places$}]"),
        None => format!("{sign}{shown} (one seed, no interval)"),
    }
}

fn tally(e: &Estimate) -> String {
    format!("{} / {} / {}", e.above, e.equal, e.below)
}

fn event(e: &Event) -> String {
    let zero = if e.at_zero > 0 {
        format!(", {} on tick 0", e.at_zero)
    } else {
        String::new()
    };
    match e.mean() {
        Some(m) => format!("{} ({} of {}{zero})", show(&m, 0), e.seen, e.of),
        None => format!("never (0 of {})", e.of),
    }
}

/// `a of b (c%)`; the percentage is rounded down in whole numbers.
fn rate(a: u64, b: u64) -> String {
    match (100 * a).checked_div(b) {
        Some(percent) => format!("{a} of {b} ({percent}%)"),
        None => "0 of 0".to_string(),
    }
}

fn row(out: &mut String, cells: &[String]) {
    out.push_str(&format!("| {} |\n", cells.join(" | ")));
}

fn table(out: &mut String, head: &[&str]) {
    row(out, &head.iter().map(|h| h.to_string()).collect::<Vec<_>>());
    row(out, &vec!["---".to_string(); head.len()]);
}

/// The whole summary.
pub fn summary(report: &Report, seeds: &SeedSource) -> String {
    let s = report.schedule;
    let mut out = String::from("# Evaluation summary\n\n");
    let mut item = |k: &str, v: String| out.push_str(&format!("- **{k}:** {v}\n"));
    item("Build", format!("`{BUILD}`"));
    item(
        "Versions",
        format!(
            "rules {RULES_VERSION}, configuration {CONFIG_VERSION}, scout controller \
             {SCOUT_CONTROLLER_VERSION}, maths {MATHS_VERSION}; compute unmetered"
        ),
    );
    item("Schedule", format!("`{}`", schedule_id(s)));
    item(
        "Seeds",
        format!(
            "{} of the {} on the {} list `{}`{}",
            s.seeds.len(),
            seeds.of,
            seeds.kind.name(),
            seeds.list,
            seeds
                .frozen
                .as_ref()
                .map_or(String::new(), |c| format!(", programs frozen at `{c}`"))
        ),
    );
    let gates: Vec<String> = s.gates.iter().map(|(a, b)| format!("{a}-{b}")).collect();
    item(
        "Field",
        format!(
            "Crossroads, gate pairs {}, both assignments",
            gates.join(", ")
        ),
    );
    let named = Rules::ref9().params.segment_ticks;
    if let Some(t) = s.ticks.filter(|t| *t != named) {
        item(
            "Not full segments",
            format!("a limit of {t} ticks instead of {named}: a fixture"),
        );
    }
    let programs: Vec<String> = s
        .programs
        .iter()
        .map(|(label, (name, version))| format!("{label} (`{name}` version {version})"))
        .collect();
    item("Teams", programs.join("; "));
    item(
        "Openings checked",
        format!(
            "{} matched full and opening-only segments gave the same tick-0 orders and draws",
            report.openings_checked
        ),
    );

    out.push_str(
        "\n## What more coaching adds\n\n\
         Each row changes how one team is coached and nothing else. A figure is \
         the more coached result minus the less coached one: the mean over seeds \
         and its 95% interval. A round is both gate assignments of one gate pair. \
         *Pooled* averages the gate pairs within each seed, with equal weight. \
         *Better / same / worse* counts seeds by round margin. *Pairings* are \
         numbered as under \"Every pairing\", and *Entrant* is the changing \
         team's: entrant 1 is a pairing's first team.\n",
    );
    let comparisons = s.comparisons();
    for (against, title, note) in [
        (
            Against::CommonOpponent,
            "Against a common opponent",
            "The opponent is fielded one way only.",
        ),
        (
            Against::CrossTeam,
            "Across two teams' variants",
            "The opponent is itself fielded in several variants. The rows share \
             seeds and segments, so they are not independent of each other.",
        ),
        (
            Against::SelfPlay,
            "Against its own team",
            "The opponent is the same team, in the variant named.",
        ),
    ] {
        let these: Vec<&Comparison> = comparisons
            .iter()
            .filter(|c| c.against == against)
            .collect();
        if !these.is_empty() {
            out.push_str(&format!("\n### {title}\n\n{note}\n\n"));
            compared(&mut out, report, &these);
        }
    }
    if comparisons.is_empty() {
        out.push_str("\nNo team was fielded in two variants against the same opponent.\n");
    }

    described(&mut out, report);
    left_out(&mut out, report);
    out.push_str(
        "\n## How to read this\n\n\
         - **The interval** is Student's t over seeds: each seed is one \
         observation. It assumes the seeds are independent and their mean is \
         roughly normal, which fits placement points less well than margins.\n\
         - **Many rows, one set of seeds.** No correction is made for the number \
         of comparisons. At 95%, about one interval in twenty misses the truth.\n\
         - **Raw score** is H − F − Q + L: hostile credit, less friendly lob \
         damage and beam fouls, plus the last-team-standing bonus. **Combat** \
         leaves the bonus out.\n\
         - **A drawn round** is one with equal raw scores. It earns half a \
         placement point each, or none if neither team earned hostile credit.\n",
    );
    out
}

fn compared(out: &mut String, report: &Report, these: &[&Comparison]) {
    let label = |p: usize, side: usize| report.schedule.pairings[p].teams[side].label();
    let change = |c: &Comparison| {
        let v = |p: usize| report.schedule.pairings[p].teams[c.side].variant.name();
        format!("{} − {}", v(c.more), v(c.less))
    };
    // Two comparisons can share every label and differ only in which entrant
    // changes, so say that, and the pairings compared, on every row.
    let which = |c: &Comparison| {
        [
            format!("{} − {}", c.more, c.less),
            label(c.more, c.side),
            entrant(c.side).to_string(),
            label(c.more, 1 - c.side),
            change(c),
        ]
    };
    table(
        out,
        &[
            "Pairings",
            "Team, more coached",
            "Entrant",
            "Opponent",
            "Change",
            "Gates",
            "Seeds",
            "Round margin",
            "Placement points",
            "Combat margin",
            "Better / same / worse",
        ],
    );
    for c in these {
        for scope in report.scopes() {
            let x = report.compare(c, &scope);
            let mut cells = which(c).to_vec();
            cells.extend([
                report.scope_name(&scope),
                x.margin.n.to_string(),
                interval(&x.margin, 1),
                interval(&x.points, 3),
                interval(&x.combat, 1),
                tally(&x.margin),
            ]);
            row(out, &cells);
        }
    }
    out.push_str(
        "\nBy gate assignment, segment margin. *Listed* has entrant 1 at the lower gate.\n\n",
    );
    table(
        out,
        &[
            "Pairings",
            "Team, more coached",
            "Entrant",
            "Opponent",
            "Change",
            "Gates",
            "Listed",
            "Swapped",
        ],
    );
    for c in these {
        for scope in report.scopes() {
            let x = report.compare(c, &scope);
            let mut cells = which(c).to_vec();
            cells.extend([
                report.scope_name(&scope),
                interval(&x.by_assignment[0], 1),
                interval(&x.by_assignment[1], 1),
            ]);
            row(out, &cells);
        }
    }
}

fn described(out: &mut String, report: &Report) {
    let s = report.schedule;
    out.push_str(
        "\n## Every pairing\n\nMeans are per round. Won, drawn and lost are the first \
         team's rounds.\n\n",
    );
    table(
        out,
        &[
            "#",
            "Pairing",
            "Gates",
            "Rounds",
            "Won / drawn / lost",
            "Points",
            "Scoreless",
            "Margin",
        ],
    );
    let cells: Vec<_> = (0..s.pairings.len())
        .flat_map(|p| report.scopes().into_iter().map(move |scope| (p, scope)))
        .map(|(p, scope)| (p, report.describe(p, &scope)))
        .collect();
    for (p, x) in &cells {
        let [w, d, l] = x.sides[0].record;
        row(
            out,
            &[
                p.to_string(),
                s.pairings[*p].label(),
                report.scope_name(&x.scope),
                (x.rounds[1] - x.rounds[3]).to_string(),
                format!("{w} / {d} / {l}"),
                format!(
                    "{} to {}",
                    show(&x.sides[0].points, 1),
                    show(&x.sides[1].points, 1)
                ),
                x.scoreless.to_string(),
                interval(&x.margin, 1),
            ],
        );
    }

    // The rest is over every gate pair; the split is in summary.jsonl.
    let every = report.scopes().pop().expect("a schedule has gates");
    let sides = || {
        cells
            .iter()
            .filter(|(_, x)| x.scope == every)
            .flat_map(|(p, x)| {
                [0, 1].map(|k| {
                    let teams = &s.pairings[*p].teams;
                    let (me, them) = (teams[k].label(), teams[1 - k].label());
                    let which = format!("{p}, entrant {}", entrant(k));
                    ([which, me, them], x, &x.sides[k])
                })
            })
    };
    out.push_str(
        "\n### Scores\n\nMean per round, over every gate pair. *Bonuses* counts the \
         segments in which the team was the last standing.\n\n",
    );
    table(
        out,
        &[
            "Pairing", "Team", "Against", "Raw", "H", "F", "Q", "L", "Combat", "Bonuses",
        ],
    );
    for (names, _, side) in sides() {
        let mean = |k: usize| {
            let m: Option<&Credit> = side.means.as_ref().map(|m| &m[k]);
            m.map_or("none".to_string(), |m| show(m, 1))
        };
        let mut cells = names.to_vec();
        cells.extend((0..6).map(mean));
        cells.push(side.bonuses.to_string());
        row(out, &cells);
    }
    out.push_str(
        "\n### Timing\n\nThe mean tick over the segments in which it happened, and how \
         many those were.\n\n",
    );
    table(
        out,
        &[
            "Pairing",
            "Team",
            "Against",
            "First contact",
            "First hostile credit",
            "Eliminated",
            "Firing closed",
            "Segment length",
        ],
    );
    for (names, x, side) in sides() {
        let mut cells = names.to_vec();
        cells.extend(
            [
                &side.first_contact,
                &side.first_credit,
                &side.eliminated,
                &x.closed,
            ]
            .map(event),
        );
        cells.push(x.ticks.mean().map_or("none".into(), |m| show(&m, 0)));
        row(out, &cells);
    }
    out.push_str("\n### Combat\n\n");
    table(
        out,
        &[
            "Pairing",
            "Team",
            "Against",
            "Enemy stuns finished",
            "Enemies disabled outright",
            "Own stuns rebooted",
            "Beams hit",
            "Beam fouls",
            "Beams blocked",
            "Lobs on target",
            "Friendly lob hits",
        ],
    );
    for (names, _, side) in sides() {
        let c = &side.counts;
        let mut cells = names.to_vec();
        cells.extend([
            rate(c.enemy_finished, c.enemy_stunned),
            c.enemy_disabled_from_active.to_string(),
            rate(c.own_rebooted, c.own_stunned),
            rate(c.beams_valid, c.beams),
            rate(c.beams_fouled, c.beams),
            rate(c.beams_blocked, c.beams),
            rate(c.lobs_on_target, c.lobs),
            c.lob_friendly_hits.to_string(),
        ]);
        row(out, &cells);
    }
    out.push_str(
        "\n### Coaching\n\n*Calls* is how often the engine asked; *reached* is how often \
         the team's own coach answered.\n\n",
    );
    table(
        out,
        &[
            "Pairing",
            "Team",
            "Against",
            "Calls",
            "Reached",
            "Orders accepted",
            "After tick 0",
            "Orders refused",
            "Controller faults",
        ],
    );
    for (names, _, side) in sides() {
        let c = &side.counts;
        let mut cells = names.to_vec();
        cells.extend(
            [
                c.coach_calls,
                c.coach_reached,
                c.accepted,
                c.accepted_later,
                c.refused,
                c.controller_faults,
            ]
            .map(|n| n.to_string()),
        );
        row(out, &cells);
    }
}

fn left_out(out: &mut String, report: &Report) {
    let s = report.schedule;
    let every = report.scopes().pop().expect("a schedule has gates");
    let cells: Vec<_> = (0..s.pairings.len())
        .map(|p| (p, report.describe(p, &every)))
        .collect();
    let total = |k: usize| cells.iter().map(|(_, x)| x.segments[k]).sum::<u64>();
    out.push_str(&format!(
        "\n## Failed runs\n\nSegments: {} scheduled, {} completed, {} failed.\n",
        total(0),
        total(1),
        total(2)
    ));
    if total(2) == 0 {
        out.push_str("Nothing was left out of any figure.\n");
        return;
    }
    out.push_str(
        "A round with a failed segment has no result. Its seed is left out of that gate \
         pair's figures, and of the pooled ones.\n\n",
    );
    table(out, &["#", "Pairing", "Gates", "Seed", "What failed"]);
    for (p, x) in &cells {
        for m in &x.missing {
            row(
                out,
                &[
                    p.to_string(),
                    s.pairings[*p].label(),
                    format!("{}-{}", m.gates.0, m.gates.1),
                    m.seed.to_string(),
                    m.why.replace('|', "\\|").replace('\n', " "),
                ],
            );
        }
    }
}
