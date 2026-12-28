//! The council teams' own rosters. They are entries, not rule numbers, so
//! they stand apart from the reference configuration's rosters
//! ([`crate::reference`]), which its tables fix.

use crate::catalogue::{Chassis, ComponentId::*, Mount};
use crate::reference;
use crate::roster::Roster;
use crate::unit::{CustomDesign, Part, UnitChoice};

/// Longwatch's roster, 990 credits: four scouts to see with, five mortars to
/// shoot with, and two beam units to keep attackers off them.
pub fn longwatch() -> Roster {
    let sentry = CustomDesign::new(
        "Sentry",
        Chassis::M,
        vec![
            Part::new(D2),
            Part::new(P2),
            Part::new(B2),
            Part::sensor(S2, Mount::Front),
        ],
    );
    Roster::from_groups(
        "Longwatch",
        vec![
            (4, UnitChoice::Scout),
            (1, UnitChoice::Custom(sentry)),
            (5, reference::mortar_carrier()),
            (1, reference::skirmisher()),
        ],
    )
}

/// Every roster a command line may name: the reference rosters, then the
/// council teams'.
pub fn fieldable() -> Vec<Roster> {
    let mut v = reference::rosters();
    v.push(longwatch());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::Rules;

    #[test]
    fn council_rosters_are_legal_and_their_names_are_their_own() {
        let b = Rules::ref9().build_roster(&longwatch()).unwrap();
        assert_eq!((b.units.len(), b.total, b.standard_total), (11, 990, 120));
        let mut names: Vec<String> = fieldable().into_iter().map(|r| r.name).collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all);
    }
}
