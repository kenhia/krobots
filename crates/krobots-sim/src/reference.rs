//! The ref-6 example designs and rosters (ref-6 §9.2 to §9.5; ref-11 §9.5
//! adds Armed wall and makes Unarmed wall diagnostic).
//!
//! These are data, kept in the sim crate because the reference opponents
//! are permanent test fixtures (ruleset §9.5) and later sprints play them.

use crate::catalogue::{Chassis, ComponentId::*, Mount};
use crate::roster::Roster;
use crate::unit::{CustomDesign, Part, UnitChoice};

fn design(name: &str, chassis: Chassis, parts: Vec<Part>) -> UnitChoice {
    UnitChoice::Custom(CustomDesign::new(name, chassis, parts))
}

/// Skirmisher: S, D1, P1, B1, S1 front.
pub fn skirmisher() -> UnitChoice {
    design(
        "Skirmisher",
        Chassis::S,
        vec![
            Part::new(D1),
            Part::new(P1),
            Part::new(B1),
            Part::sensor(S1, Mount::Front),
        ],
    )
}

/// Mortar carrier: M, D1, P2, L1, Plate.
pub fn mortar_carrier() -> UnitChoice {
    design(
        "Mortar carrier",
        Chassis::M,
        vec![
            Part::new(D1),
            Part::new(P2),
            Part::new(L1),
            Part::new(Plate),
        ],
    )
}

/// Heavy: L, D3, P3, B3, S2 front, Plate.
pub fn heavy() -> UnitChoice {
    design(
        "Heavy",
        Chassis::L,
        vec![
            Part::new(D3),
            Part::new(P3),
            Part::new(B3),
            Part::sensor(S2, Mount::Front),
            Part::new(Plate),
        ],
    )
}

/// Twin-beam runner: S, D2, P1, B1, B1.
pub fn twin_beam_runner() -> UnitChoice {
    design(
        "Twin-beam runner",
        Chassis::S,
        vec![Part::new(D2), Part::new(P1), Part::new(B1), Part::new(B1)],
    )
}

/// Beam battery: M, D1, P1, B1 × 5.
pub fn beam_battery() -> UnitChoice {
    let mut parts = vec![Part::new(D1), Part::new(P1)];
    parts.extend(std::iter::repeat_n(Part::new(B1), 5));
    design("Beam battery", Chassis::M, parts)
}

/// Light mortar: M, D1, P1, L1.
pub fn light_mortar() -> UnitChoice {
    design(
        "Light mortar",
        Chassis::M,
        vec![Part::new(D1), Part::new(P1), Part::new(L1)],
    )
}

/// Minimum armed: S, D1, P1, B1.
pub fn minimum_armed() -> UnitChoice {
    design(
        "Minimum armed",
        Chassis::S,
        vec![Part::new(D1), Part::new(P1), Part::new(B1)],
    )
}

/// Minimum unit: S, D1, P1.
pub fn minimum_unit() -> UnitChoice {
    design(
        "Minimum unit",
        Chassis::S,
        vec![Part::new(D1), Part::new(P1)],
    )
}

/// Every §9.2 design, in the document's order.
pub fn designs() -> Vec<UnitChoice> {
    vec![
        skirmisher(),
        mortar_carrier(),
        heavy(),
        twin_beam_runner(),
        beam_battery(),
        light_mortar(),
        minimum_armed(),
        minimum_unit(),
    ]
}

/// "Balanced" (§9.3).
pub fn balanced() -> Roster {
    Roster::from_groups(
        "Balanced",
        vec![
            (4, UnitChoice::Scout),
            (1, UnitChoice::Trooper),
            (3, skirmisher()),
            (2, mortar_carrier()),
            (1, heavy()),
        ],
    )
}

/// "Swarm" (§9.4).
pub fn swarm() -> Roster {
    Roster::from_groups("Swarm", vec![(6, UnitChoice::Scout), (13, skirmisher())])
}

/// Twin-beam swarm (§9.5).
pub fn twin_beam_swarm() -> Roster {
    Roster::from_groups(
        "Twin-beam swarm",
        vec![(12, twin_beam_runner()), (1, UnitChoice::Scout)],
    )
}

/// Beam batteries (§9.5).
pub fn beam_batteries() -> Roster {
    Roster::from_groups(
        "Beam batteries",
        vec![(7, beam_battery()), (1, UnitChoice::Scout)],
    )
}

/// Mortar battery (§9.5).
pub fn mortar_battery() -> Roster {
    Roster::from_groups(
        "Mortar battery",
        vec![(8, light_mortar()), (4, UnitChoice::Scout)],
    )
}

/// Scout net (§9.5).
pub fn scout_net() -> Roster {
    Roster::from_groups(
        "Scout net",
        vec![(10, UnitChoice::Scout), (13, minimum_armed())],
    )
}

/// Full mixed (§9.5).
pub fn full_mixed() -> Roster {
    Roster::from_groups(
        "Full mixed",
        vec![
            (10, UnitChoice::Scout),
            (11, minimum_armed()),
            (3, minimum_unit()),
        ],
    )
}

/// Armed wall (ref-11 §9.5 [agreed]): 23 Minimum units then one Minimum
/// armed, in the table's order, which is its deployment order (ref-10 §9.5
/// T19: "A reference roster specifies hardware and deployment order").
pub fn armed_wall() -> Roster {
    Roster::from_groups(
        "Armed wall",
        vec![(23, minimum_unit()), (1, minimum_armed())],
    )
}

/// Unarmed wall, the diagnostic roster (ref-11 §9.5 [agreed]: "available
/// for non-competitive tests, including the case of a segment starting with
/// fewer than two contenders. It is excluded from competitive standings").
/// It has no armed unit, so only [`crate::segment::Segment::diagnostic`]
/// admits it.
pub fn unarmed_wall() -> Roster {
    Roster::from_groups("Unarmed wall", vec![(24, minimum_unit())])
}

/// Whether a reference roster is diagnostic only: not a competitive entry
/// (ref-11 §9.5 [agreed]).
pub fn is_diagnostic(name: &str) -> bool {
    name == "Unarmed wall"
}

/// Switchback's competition roster, in deployment order (sprint 013).
fn switchback() -> Roster {
    let lookout = design(
        "Lookout",
        Chassis::M,
        vec![
            Part::new(D2),
            Part::new(P2),
            Part::new(B2),
            Part::sensor(S2, Mount::Front),
        ],
    );
    Roster::from_groups(
        "Switchback",
        vec![
            (2, lookout.clone()),
            (2, twin_beam_runner()),
            (2, lookout),
            (3, twin_beam_runner()),
        ],
    )
}

/// The §9.3 to §9.5 rosters in document order, followed by named team rosters.
pub fn rosters() -> Vec<Roster> {
    vec![
        balanced(),
        swarm(),
        twin_beam_swarm(),
        beam_batteries(),
        mortar_battery(),
        scout_net(),
        full_mixed(),
        armed_wall(),
        unarmed_wall(),
        switchback(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::Rules;

    fn r2(x: f64) -> f64 {
        (x * 100.0).round() / 100.0
    }

    /// ref-6 §9.2, row by row: name, price, mass, slots used, slots total,
    /// IP, top speed.
    const TABLE_9_2: [(&str, u32, f64, u32, u32, u32, f64); 8] = [
        ("Skirmisher", 63, 72.0, 4, 4, 2, 1.67),
        ("Mortar carrier", 132, 161.0, 7, 7, 6, 0.75),
        ("Heavy", 262, 317.0, 11, 11, 9, 1.89),
        ("Twin-beam runner", 80, 84.0, 4, 4, 2, 3.33),
        ("Beam battery", 138, 148.0, 7, 7, 4, 0.81),
        ("Light mortar", 108, 138.0, 5, 7, 4, 0.87),
        ("Minimum armed", 53, 66.0, 3, 4, 2, 1.82),
        ("Minimum unit", 38, 58.0, 2, 4, 2, 2.07),
    ];

    #[test]
    fn every_design_matches_ref6_9_2() {
        let rules = Rules::ref9();
        assert_eq!(designs().len(), TABLE_9_2.len());
        for (choice, row) in designs().iter().zip(TABLE_9_2) {
            let (name, price, mass, used, total, ip, speed) = row;
            let u = rules.build(choice).unwrap();
            assert_eq!(u.name, name);
            assert_eq!(u.price, price, "{name} price");
            assert_eq!(u.mass, mass, "{name} mass");
            assert_eq!((u.slots_used, u.slots_total), (used, total), "{name} slots");
            assert_eq!(u.ip, ip, "{name} IP");
            assert_eq!(r2(u.top_speed), speed, "{name} top speed");
        }
    }

    /// ref-6 §9.3 to §9.5: name, units, total, standard-unit spend.
    const ROSTER_TABLE: [(&str, usize, u32, u32); 10] = [
        ("Balanced", 11, 972, 257),
        ("Swarm", 19, 999, 180),
        ("Twin-beam swarm", 13, 990, 30),
        ("Beam batteries", 8, 996, 30),
        ("Mortar battery", 12, 984, 120),
        ("Scout net", 23, 989, 300),
        ("Full mixed", 24, 997, 300),
        ("Armed wall", 24, 927, 0),
        ("Unarmed wall", 24, 912, 0),
        ("Switchback", 9, 988, 0),
    ];

    #[test]
    fn every_roster_is_legal_and_matches_ref6() {
        let rules = Rules::ref9();
        assert_eq!(rosters().len(), ROSTER_TABLE.len());
        for (roster, row) in rosters().iter().zip(ROSTER_TABLE) {
            let (name, units, total, standard) = row;
            let b = rules.build_roster(roster).unwrap();
            assert_eq!(b.name, name);
            assert_eq!(b.units.len(), units, "{name} units");
            assert_eq!(b.total, total, "{name} total");
            assert_eq!(b.standard_total, standard, "{name} standard units");
        }
    }

    /// K9: each roster's composition in deployment order, as runs of
    /// `(count, unit name)` typed from ref-6 §9.3 to §9.5, so a substitution
    /// with equal totals or a reordering is caught.
    #[test]
    fn every_roster_has_the_documented_composition_in_order() {
        let want: [&[(usize, &str)]; 10] = [
            &[
                (4, "XS scout"),
                (1, "Trooper"),
                (3, "Skirmisher"),
                (2, "Mortar carrier"),
                (1, "Heavy"),
            ],
            &[(6, "XS scout"), (13, "Skirmisher")],
            &[(12, "Twin-beam runner"), (1, "XS scout")],
            &[(7, "Beam battery"), (1, "XS scout")],
            &[(8, "Light mortar"), (4, "XS scout")],
            &[(10, "XS scout"), (13, "Minimum armed")],
            &[(10, "XS scout"), (11, "Minimum armed"), (3, "Minimum unit")],
            &[(23, "Minimum unit"), (1, "Minimum armed")],
            &[(24, "Minimum unit")],
            &[
                (2, "Lookout"),
                (2, "Twin-beam runner"),
                (2, "Lookout"),
                (3, "Twin-beam runner"),
            ],
        ];
        let rules = Rules::ref9();
        let all = rosters();
        assert_eq!(all.len(), want.len());
        for (roster, runs) in all.iter().zip(want) {
            let built = rules.build_roster(roster).unwrap();
            let mut got: Vec<(usize, &str)> = Vec::new();
            for u in &built.units {
                match got.last_mut() {
                    Some((n, name)) if *name == u.name => *n += 1,
                    _ => got.push((1, u.name.as_str())),
                }
            }
            assert_eq!(got, runs, "{}", roster.name);
        }
    }

    #[test]
    fn cheapest_figures_in_intent_8_hold() {
        // ref-6 §10 intent 8: cheapest armed 53, cheapest custom 38, and an
        // all-armed custom swarm is 18 units, not 24.
        let rules = Rules::ref9();
        assert_eq!(rules.build(&minimum_armed()).unwrap().price, 53);
        assert_eq!(rules.build(&minimum_unit()).unwrap().price, 38);
        assert_eq!(rules.params.team_budget / 53, 18);
    }
}
