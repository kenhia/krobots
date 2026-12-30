//! The council teams' own rosters. They are entries, not rule numbers, so
//! they stand apart from the reference configuration's rosters
//! ([`crate::reference`]), which its tables fix.

use crate::catalogue::{Chassis, ComponentId::*, Mount};
use crate::reference;
use crate::roster::Roster;
use crate::unit::{CustomDesign, Part, UnitChoice};

// Longwatch's Sentry and Switchback's Lookout use the same hardware.
fn front_sensor_beam(name: &str) -> UnitChoice {
    UnitChoice::Custom(CustomDesign::new(
        name,
        Chassis::M,
        vec![
            Part::new(D2),
            Part::new(P2),
            Part::new(B2),
            Part::sensor(S2, Mount::Front),
        ],
    ))
}

/// Longwatch's roster, 990 credits: four scouts to see with, five mortars to
/// shoot with, and two beam units to keep attackers off them.
pub fn longwatch() -> Roster {
    Roster::from_groups(
        "Longwatch",
        vec![
            (4, UnitChoice::Scout),
            (1, front_sensor_beam("Sentry")),
            (5, reference::mortar_carrier()),
            (1, reference::skirmisher()),
        ],
    )
}

/// Switchback's roster, 988 credits. The two wings deploy in sequence,
/// followed by the reserve runner.
pub fn switchback() -> Roster {
    let lookout = front_sensor_beam("Lookout");
    Roster::from_groups(
        "Switchback",
        vec![
            (2, lookout.clone()),
            (2, reference::twin_beam_runner()),
            (2, lookout),
            (3, reference::twin_beam_runner()),
        ],
    )
}

/// Firefly, 998 credits. Launch the slow mortar before the pack.
pub fn firefly() -> Roster {
    let runner = UnitChoice::Custom(CustomDesign::new(
        "Firefly runner",
        Chassis::S,
        vec![
            Part::new(D2),
            Part::new(P1),
            Part::new(B1),
            Part::sensor(S1, Mount::Front),
        ],
    ));
    Roster::from_groups(
        "Firefly",
        vec![
            (7, UnitChoice::Scout),
            (1, reference::light_mortar()),
            (10, reference::minimum_armed()),
            (2, runner),
        ],
    )
}

/// Pharos. Three heavy units, with a mast between two Lamps.
pub fn pharos() -> Roster {
    let lamp = UnitChoice::Custom(CustomDesign::new(
        "Lamp",
        Chassis::L,
        vec![
            Part::new(D3),
            Part::new(P3),
            Part::new(B3),
            Part::new(B1),
            Part::new(B1),
            Part::new(B1),
        ],
    ));
    let keeper = UnitChoice::Custom(CustomDesign::new(
        "Keeper",
        Chassis::L,
        vec![
            Part::new(D3),
            Part::new(P3),
            Part::new(B3),
            Part::sensor(S3, Mount::Front),
        ],
    ));
    Roster::from_groups(
        "Pharos",
        vec![
            (6, UnitChoice::Scout),
            (1, lamp.clone()),
            (1, keeper),
            (1, lamp),
        ],
    )
}

/// Every roster a command line may name: the reference rosters, then the
/// council teams'.
pub fn fieldable() -> Vec<Roster> {
    let mut v = reference::rosters();
    v.push(longwatch());
    v.push(switchback());
    v.push(firefly());
    v.push(pharos());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::Rules;

    // The dev-32 entries pin deployment order and hardware. A different
    // sensor mount or a reshuffled pair of wings costs the same.
    #[test]
    fn fieldable_preserves_the_reference_and_council_lineups() {
        let all = fieldable();
        let fixtures = reference::rosters();
        assert_eq!(fixtures.len(), 9);
        assert!(all.starts_with(&fixtures));
        let [lw, sb, ff, ph] = &all[fixtures.len()..] else {
            panic!("expected four council rosters after the reference rosters");
        };
        let rules = Rules::ref9();
        for (roster, name, expected) in [
            (lw, "Longwatch", (11, 990, 120)),
            (sb, "Switchback", (9, 988, 0)),
            (ff, "Firefly", (20, 998, 210)),
            (ph, "Pharos", (9, 990, 180)),
        ] {
            assert_eq!(roster.name, name);
            let b = rules.build_roster(roster).unwrap();
            assert_eq!((b.units.len(), b.total, b.standard_total), expected);
        }
        let guard = |name| {
            UnitChoice::Custom(CustomDesign::new(
                name,
                Chassis::M,
                vec![
                    Part::new(D2),
                    Part::new(P2),
                    Part::new(B2),
                    Part::sensor(S2, Mount::Front),
                ],
            ))
        };
        let mortar = reference::mortar_carrier();
        let runner = reference::twin_beam_runner();
        let scout = UnitChoice::Scout;
        assert_eq!(ph.units[..6], vec![scout.clone(); 6]);
        let lamp = UnitChoice::Custom(CustomDesign::new(
            "Lamp",
            Chassis::L,
            vec![
                Part::new(D3),
                Part::new(P3),
                Part::new(B3),
                Part::new(B1),
                Part::new(B1),
                Part::new(B1),
            ],
        ));
        let keeper = UnitChoice::Custom(CustomDesign::new(
            "Keeper",
            Chassis::L,
            vec![
                Part::new(D3),
                Part::new(P3),
                Part::new(B3),
                Part::sensor(S3, Mount::Front),
            ],
        ));
        assert_eq!(ph.units[6..], [lamp.clone(), keeper, lamp]);
        assert_eq!(ff.units[..7], vec![scout.clone(); 7]);
        assert_eq!(ff.units[7], reference::light_mortar());
        assert_eq!(ff.units[8..18], vec![reference::minimum_armed(); 10]);
        assert_eq!(
            ff.units[18..],
            vec![
                UnitChoice::Custom(CustomDesign::new(
                    "Firefly runner",
                    Chassis::S,
                    vec![
                        Part::new(D2),
                        Part::new(P1),
                        Part::new(B1),
                        Part::sensor(S1, Mount::Front)
                    ]
                ));
                2
            ]
        );
        assert_eq!(
            lw.units.iter().collect::<Vec<_>>(),
            [
                &scout,
                &scout,
                &scout,
                &scout,
                &guard("Sentry"),
                &mortar,
                &mortar,
                &mortar,
                &mortar,
                &mortar,
                &reference::skirmisher(),
            ]
        );
        let lookout = guard("Lookout");
        assert_eq!(
            sb.units.iter().collect::<Vec<_>>(),
            [
                &lookout, &lookout, &runner, &runner, &lookout, &lookout, &runner, &runner,
                &runner,
            ]
        );
    }

    #[test]
    fn fieldable_names_are_unique() {
        let mut names: Vec<String> = fieldable().into_iter().map(|r| r.name).collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all);
    }
}
