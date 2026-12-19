//! Roster legality (ref-6 §2, ruleset §3).
//!
//! A roster is the units a team buys, in its deployment order. It is legal
//! when every unit builds, there are at most 24 of them, the total is within
//! the budget and standard units total at most 30% of it.

use crate::unit::{DesignError, Rules, UnitChoice, UnitSpec};

/// A team's roster, in deployment order.
#[derive(Clone, Debug, PartialEq)]
pub struct Roster {
    /// The roster's name.
    pub name: String,
    /// Units in deployment order: position `k` deploys on tick `2k`.
    pub units: Vec<UnitChoice>,
}

impl Roster {
    /// A roster from units in deployment order.
    pub fn new(name: impl Into<String>, units: Vec<UnitChoice>) -> Self {
        Self {
            name: name.into(),
            units,
        }
    }

    /// A roster from `(count, choice)` groups, expanded in the order given.
    pub fn from_groups(name: impl Into<String>, groups: Vec<(usize, UnitChoice)>) -> Self {
        let units = groups
            .into_iter()
            .flat_map(|(n, c)| std::iter::repeat_n(c, n))
            .collect();
        Self::new(name, units)
    }
}

/// Why a roster was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RosterError {
    /// A unit's design is illegal.
    Design {
        /// Its position in the roster.
        index: usize,
        /// Every reason.
        errors: Vec<DesignError>,
    },
    /// More than the maximum number of units.
    TooManyUnits {
        /// Units in the roster.
        count: usize,
        /// The maximum.
        max: u32,
    },
    /// Fewer than [`MIN_ROSTER_UNITS`] units.
    TooFewUnits {
        /// Units in the roster.
        count: usize,
        /// The minimum.
        min: usize,
    },
    /// The roster costs more than the team budget.
    OverBudget {
        /// Total price.
        total: u32,
        /// Team budget.
        budget: u32,
    },
    /// Standard units cost more than the cap.
    StandardCapExceeded {
        /// Total price of standard units.
        standard: u32,
        /// The cap.
        cap: u32,
    },
}

/// A legal roster, built.
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltRoster {
    /// The roster's name.
    pub name: String,
    /// Every unit built, in deployment order.
    pub units: Vec<UnitSpec>,
    /// Total price.
    pub total: u32,
    /// Total price of standard units.
    pub standard_total: u32,
}

impl Rules {
    /// Builds a roster, or returns every reason it is illegal.
    ///
    /// A roster holds between [`MIN_ROSTER_UNITS`] and the maximum.
    pub fn build_roster(&self, roster: &Roster) -> Result<BuiltRoster, Vec<RosterError>> {
        let mut errors = Vec::new();
        let mut units = Vec::with_capacity(roster.units.len());
        for (index, choice) in roster.units.iter().enumerate() {
            match self.build(choice) {
                Ok(u) => units.push(u),
                Err(errors_for_unit) => errors.push(RosterError::Design {
                    index,
                    errors: errors_for_unit,
                }),
            }
        }
        let p = &self.params;
        if roster.units.len() > p.max_roster_units as usize {
            errors.push(RosterError::TooManyUnits {
                count: roster.units.len(),
                max: p.max_roster_units,
            });
        }
        if roster.units.len() < MIN_ROSTER_UNITS {
            errors.push(RosterError::TooFewUnits {
                count: roster.units.len(),
                min: MIN_ROSTER_UNITS,
            });
        }
        let total: u32 = units.iter().map(|u| u.price).sum();
        let standard_total: u32 = units
            .iter()
            .filter(|u| u.kind.is_standard())
            .map(|u| u.price)
            .sum();
        // Totals only mean something when every unit built.
        if errors
            .iter()
            .all(|e| !matches!(e, RosterError::Design { .. }))
        {
            if total > p.team_budget {
                errors.push(RosterError::OverBudget {
                    total,
                    budget: p.team_budget,
                });
            }
            if standard_total > p.standard_unit_cap {
                errors.push(RosterError::StandardCapExceeded {
                    standard: standard_total,
                    cap: p.standard_unit_cap,
                });
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(BuiltRoster {
            name: roster.name.clone(),
            units,
            total,
            standard_total,
        })
    }
}

/// The fewest units a roster may hold. Ruleset v7 §3.1 [council]: "A roster
/// contains at least one unit and at most 24 units. It need not contain an
/// armed unit."
pub const MIN_ROSTER_UNITS: usize = 1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{Chassis, ComponentId::*};
    use crate::unit::{CustomDesign, Part};

    fn minimum_unit() -> UnitChoice {
        UnitChoice::Custom(CustomDesign::new(
            "Minimum unit",
            Chassis::S,
            vec![Part::new(D1), Part::new(P1)],
        ))
    }

    #[test]
    fn a1_an_empty_roster_is_refused_and_one_scout_is_enough() {
        let empty = Roster::new("nobody", vec![]);
        assert_eq!(
            Rules::ref8().build_roster(&empty).unwrap_err(),
            vec![RosterError::TooFewUnits { count: 0, min: 1 }]
        );
        let one = Roster::new("lonely", vec![UnitChoice::Scout]);
        assert_eq!(Rules::ref8().build_roster(&one).unwrap().total, 30);
    }

    #[test]
    fn exactly_the_budget_is_legal() {
        // K9: three Heavies, a Beam battery and two Minimum units: 1000.
        let r = Roster::from_groups(
            "full spend",
            vec![
                (3, crate::reference::heavy()),
                (1, crate::reference::beam_battery()),
                (2, minimum_unit()),
            ],
        );
        assert_eq!(Rules::ref8().build_roster(&r).unwrap().total, 1000);
    }

    #[test]
    fn twenty_five_units_is_too_many() {
        let r = Roster::from_groups("crowd", vec![(25, UnitChoice::Scout)]);
        let e = Rules::ref8().build_roster(&r).unwrap_err();
        assert!(e.contains(&RosterError::TooManyUnits { count: 25, max: 24 }));
    }

    #[test]
    fn over_budget_is_refused() {
        // Four Heavies at 262 is 1048.
        let heavy = UnitChoice::Custom(CustomDesign::new(
            "Heavy",
            Chassis::L,
            vec![
                Part::new(D3),
                Part::new(P3),
                Part::new(B3),
                Part::sensor(S2, crate::catalogue::Mount::Front),
                Part::new(Plate),
            ],
        ));
        let r = Roster::from_groups("heavies", vec![(4, heavy)]);
        assert_eq!(
            Rules::ref8().build_roster(&r).unwrap_err(),
            vec![RosterError::OverBudget {
                total: 1048,
                budget: 1000
            }]
        );
    }

    #[test]
    fn standard_cap_is_inclusive() {
        // Ten scouts is exactly 300 (ref-6 §10 intent 7); eleven is over.
        let ok = Roster::from_groups("ten", vec![(10, UnitChoice::Scout)]);
        let built = Rules::ref8().build_roster(&ok).unwrap();
        assert_eq!(built.standard_total, 300);
        let over = Roster::from_groups("eleven", vec![(11, UnitChoice::Scout)]);
        assert_eq!(
            Rules::ref8().build_roster(&over).unwrap_err(),
            vec![RosterError::StandardCapExceeded {
                standard: 330,
                cap: 300
            }]
        );
        // Two Troopers (274) fit; two Troopers and a scout (304) do not.
        let tt = Roster::from_groups("tt", vec![(2, UnitChoice::Trooper)]);
        assert_eq!(Rules::ref8().build_roster(&tt).unwrap().standard_total, 274);
        let tts = Roster::from_groups(
            "tts",
            vec![(2, UnitChoice::Trooper), (1, UnitChoice::Scout)],
        );
        assert!(Rules::ref8().build_roster(&tts).is_err());
    }

    #[test]
    fn a_bad_unit_is_named_by_its_position() {
        let bad = UnitChoice::Custom(CustomDesign::new(
            "no power",
            Chassis::S,
            vec![Part::new(D1)],
        ));
        let r = Roster::new("r", vec![minimum_unit(), bad]);
        let e = Rules::ref8().build_roster(&r).unwrap_err();
        assert_eq!(
            e,
            vec![RosterError::Design {
                index: 1,
                errors: vec![DesignError::NoPower]
            }]
        );
    }

    #[test]
    fn units_keep_deployment_order() {
        let r = Roster::new(
            "order",
            vec![UnitChoice::Trooper, UnitChoice::Scout, minimum_unit()],
        );
        let b = Rules::ref8().build_roster(&r).unwrap();
        let names: Vec<_> = b.units.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["Trooper", "XS scout", "Minimum unit"]);
    }
}
