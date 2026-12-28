//! The chassis and component catalogue (ref-6 §3, §4, §8).
//!
//! The catalogue is data: one table of chassis and one of components, each
//! row a price, a mass, a slot count and what the part does. Construction
//! (the simulator's unit builder) reads only these tables, so a new configuration is a new
//! [`Catalogue`], not new code.
//!
//! Weapons are catalogue entries only in sprint 001; nothing fires yet.

use crate::maths;
use std::f64::consts::{PI, TAU};

/// The custom-unit chassis sizes. XS is not one of them: the only XS unit is
/// the spec scout (ruleset §3.2), which is a standard unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Chassis {
    /// Small.
    S,
    /// Medium.
    M,
    /// Large.
    L,
}

/// A unit's size class as an observer sees it (ruleset §6.2 "chassis size").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SizeClass {
    /// The spec scout.
    XS,
    /// Small.
    S,
    /// Medium.
    M,
    /// Large.
    L,
}

impl From<Chassis> for SizeClass {
    fn from(c: Chassis) -> Self {
        match c {
            Chassis::S => SizeClass::S,
            Chassis::M => SizeClass::M,
            Chassis::L => SizeClass::L,
        }
    }
}

/// One chassis row (ref-6 §3).
#[derive(Clone, Debug, PartialEq)]
pub struct ChassisSpec {
    /// Which chassis.
    pub chassis: Chassis,
    /// Price in credits.
    pub price: u32,
    /// Footprint radius in metres.
    pub radius: f64,
    /// Mass.
    pub mass: f64,
    /// Integrity points before armour.
    pub base_ip: u32,
    /// Component slots.
    pub slots: u32,
}

/// Every component in the catalogue, by its ref-6 name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComponentId {
    /// Drive D1.
    D1,
    /// Drive D2.
    D2,
    /// Drive D3.
    D3,
    /// Armour plate.
    Plate,
    /// Power P1.
    P1,
    /// Power P2.
    P2,
    /// Power P3.
    P3,
    /// Sensor S1.
    S1,
    /// Sensor S2.
    S2,
    /// Sensor S3 mast.
    S3,
    /// Beam emitter B1.
    B1,
    /// Beam emitter B2.
    B2,
    /// Beam emitter B3.
    B3,
    /// Lob emitter L1 mortar.
    L1,
    /// Lob emitter L2 howitzer.
    L2,
    /// Recovery R1 spare boot.
    R1,
    /// Recovery R2 fast boot.
    R2,
}

/// A sensor's reach (ref-6 §4.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SensorSpec {
    /// Range in metres, inclusive.
    pub range: f64,
    /// Full arc width in radians, centred on the mount bearing. `TAU` is
    /// all-round.
    pub arc: f64,
}

/// A beam emitter (ref-6 §4.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamSpec {
    /// IP a hit removes.
    pub power: u32,
    /// Range in metres.
    pub range: f64,
    /// Ticks between shots.
    pub cooldown: u32,
    /// Energy per shot.
    pub energy: f64,
    /// Firing reveal radius in metres.
    pub reveal_radius: f64,
}

/// A lob emitter (ref-6 §4.6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LobSpec {
    /// IP a hit removes.
    pub power: u32,
    /// Minimum range in metres.
    pub min_range: f64,
    /// Maximum range in metres.
    pub max_range: f64,
    /// Ticks from launch to impact.
    pub flight: u32,
    /// Blast radius in metres.
    pub blast_radius: f64,
    /// Ticks between shots.
    pub cooldown: u32,
    /// Energy per shot.
    pub energy: f64,
    /// Firing reveal radius in metres.
    pub reveal_radius: f64,
}

/// What a recovery part does (ref-6 §4.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryEffect {
    /// One more reboot.
    SpareBoot,
    /// Every reboot takes the fast reboot time.
    FastBoot,
}

/// What a component does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComponentKind {
    /// Thrust.
    Drive {
        /// Thrust added.
        thrust: f64,
    },
    /// Integrity points.
    Armor {
        /// IP added.
        ip: u32,
    },
    /// Energy store and recharge.
    Power {
        /// Capacity added.
        capacity: f64,
        /// Recharge per tick added.
        recharge: f64,
    },
    /// A hull-fixed sensor; needs a mount bearing.
    Sensor(SensorSpec),
    /// A beam emitter.
    Beam(BeamSpec),
    /// A lob emitter.
    Lob(LobSpec),
    /// A recovery part.
    Recovery(RecoveryEffect),
}

/// One component row.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentSpec {
    /// Which component.
    pub id: ComponentId,
    /// Price in credits.
    pub price: u32,
    /// Mass.
    pub mass: f64,
    /// Slots taken.
    pub slots: u32,
    /// Most of this component one unit may fit, if limited beyond slots
    /// (ref-6 §4.8: R1 at most 2, R2 at most 1).
    pub max_per_unit: Option<u32>,
    /// What it does.
    pub kind: ComponentKind,
}

/// The fixed XS spec scout (ref-6 §8.1).
#[derive(Clone, Debug, PartialEq)]
pub struct ScoutSpec {
    /// Price in credits.
    pub price: u32,
    /// Footprint radius.
    pub radius: f64,
    /// Mass.
    pub mass: f64,
    /// Thrust.
    pub thrust: f64,
    /// Its one sensor.
    pub sensor: SensorSpec,
    /// Integrity points.
    pub ip: u32,
    /// Energy capacity.
    pub energy_capacity: f64,
    /// Recharge per tick.
    pub recharge: f64,
}

/// A standard design built from catalogue parts and sold at a fixed
/// catalogue price (ref-6 §7, §8.2).
#[derive(Clone, Debug, PartialEq)]
pub struct StandardDesign {
    /// Its name.
    pub name: &'static str,
    /// Chassis.
    pub chassis: Chassis,
    /// Parts, with sensor mounts.
    pub parts: Vec<(ComponentId, Option<Mount>)>,
    /// Fixed catalogue price.
    pub price: u32,
}

/// Where a sensor's arc is centred, as a heading offset (ref-6 §4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mount {
    /// Offset 0.
    Front,
    /// Offset +π/2 (anticlockwise on screen).
    Left,
    /// Offset −π/2.
    Right,
    /// Offset π.
    Rear,
}

impl Mount {
    /// The bearing offset from the unit's heading, radians.
    pub fn offset(self) -> f64 {
        match self {
            Mount::Front => 0.0,
            Mount::Left => PI / 2.0,
            Mount::Right => -PI / 2.0,
            Mount::Rear => PI,
        }
    }
}

/// The whole catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Catalogue {
    /// Chassis rows.
    pub chassis: Vec<ChassisSpec>,
    /// Component rows.
    pub components: Vec<ComponentSpec>,
    /// The free proximity sensor every unit has (ruleset §3.3).
    pub proximity: SensorSpec,
    /// The XS spec scout.
    pub scout: ScoutSpec,
    /// The standard beam unit.
    pub trooper: StandardDesign,
    /// Discount on a standard combat design's parts, percent (ruleset §3.2).
    pub standard_discount_percent: u32,
    /// Maximum lob scatter as a fraction of launch distance (ref-6 §4.6:
    /// `ρ = 0.03 × launch_distance × sqrt(u)`). Shared by field validity
    /// check 3 and, from sprint 002, by firing, so the two cannot drift.
    pub lob_scatter_fraction: f64,
    /// The beam hit chance (ref-8 §4.5).
    pub beam_accuracy: BeamAccuracy,
}

/// The beam hit chance (ref-8 §4.5):
///
/// ```text
/// p = scale × (r ÷ reference_radius) × (1 − range_falloff × d ÷ range)
///       ÷ (1 + vt ÷ crossing_divisor)
/// ```
///
/// held between `floor` and `ceiling`; in ref-8 `0.9 × (r ÷ 8) × (1 − 0.6 ×
/// d ÷ range) ÷ (1 + vt ÷ 2)`, held between 0.05 and 0.95.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamAccuracy {
    /// The leading factor, 0.9.
    pub scale: f64,
    /// The radius at which the size factor is 1, metres (8: the M chassis).
    pub reference_radius: f64,
    /// How much of the chance is lost at full range, 0.6.
    pub range_falloff: f64,
    /// The crossing speed, m/tick, that halves the chance, 2.
    pub crossing_divisor: f64,
    /// The least chance, 0.05.
    pub floor: f64,
    /// The greatest chance, 0.95.
    pub ceiling: f64,
}

impl BeamAccuracy {
    /// The ref-9 values (unchanged since ref-8).
    pub fn ref9() -> Self {
        Self {
            scale: 0.9,
            reference_radius: 8.0,
            range_falloff: 0.6,
            crossing_divisor: 2.0,
            floor: 0.05,
            ceiling: 0.95,
        }
    }

    /// The chance that a beam of `range` hits a target of radius `r` whose
    /// footprint it meets at distance `d`, crossing the beam at `vt`.
    pub fn chance(&self, r: f64, d: f64, range: f64, vt: f64) -> f64 {
        let p = self.scale * (r / self.reference_radius) * (1.0 - self.range_falloff * d / range)
            / (1.0 + vt / self.crossing_divisor);
        maths::clamp(p, self.floor, self.ceiling)
    }
}

/// A catalogue id that appears on more than one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplicateRow {
    /// A chassis listed twice.
    Chassis(Chassis),
    /// A component listed twice.
    Component(ComponentId),
}

/// Price of a discounted standard design: the parts total less the discount,
/// rounded to the nearest credit, halves up (ref-6 §7).
pub fn discounted_price(parts_total: u32, discount_percent: u32) -> u32 {
    (parts_total * (100 - discount_percent) + 50) / 100
}

fn deg(d: f64) -> f64 {
    maths::radians(d)
}

impl Catalogue {
    /// The ref-9 catalogue (its rows are unchanged since ref-6).
    pub fn ref9() -> Self {
        use ComponentId::*;
        use ComponentKind as K;
        let c = |id, price, mass, slots, max_per_unit, kind| ComponentSpec {
            id,
            price,
            mass,
            slots,
            max_per_unit,
            kind,
        };
        let sensor = |range, arc| K::Sensor(SensorSpec { range, arc });
        let beam = |power, range, cooldown, energy, reveal_radius| {
            K::Beam(BeamSpec {
                power,
                range,
                cooldown,
                energy,
                reveal_radius,
            })
        };
        Self {
            chassis: vec![
                ChassisSpec {
                    chassis: Chassis::S,
                    price: 20,
                    radius: 5.0,
                    mass: 40.0,
                    base_ip: 2,
                    slots: 4,
                },
                ChassisSpec {
                    chassis: Chassis::M,
                    price: 45,
                    radius: 8.0,
                    mass: 90.0,
                    base_ip: 4,
                    slots: 7,
                },
                ChassisSpec {
                    chassis: Chassis::L,
                    price: 80,
                    radius: 12.0,
                    mass: 180.0,
                    base_ip: 7,
                    slots: 11,
                },
            ],
            components: vec![
                c(D1, 10, 10.0, 1, None, K::Drive { thrust: 60.0 }),
                c(D2, 22, 20.0, 1, None, K::Drive { thrust: 140.0 }),
                c(D3, 40, 40.0, 2, None, K::Drive { thrust: 300.0 }),
                c(Plate, 12, 15.0, 1, None, K::Armor { ip: 2 }),
                c(
                    P1,
                    8,
                    8.0,
                    1,
                    None,
                    K::Power {
                        capacity: 100.0,
                        recharge: 0.5,
                    },
                ),
                c(
                    P2,
                    20,
                    16.0,
                    2,
                    None,
                    K::Power {
                        capacity: 250.0,
                        recharge: 1.2,
                    },
                ),
                c(
                    P3,
                    40,
                    30.0,
                    3,
                    None,
                    K::Power {
                        capacity: 600.0,
                        recharge: 2.5,
                    },
                ),
                c(S1, 10, 6.0, 1, None, sensor(160.0, deg(120.0))),
                c(S2, 25, 12.0, 2, None, sensor(260.0, deg(120.0))),
                c(S3, 45, 20.0, 3, None, sensor(220.0, TAU)),
                c(B1, 15, 8.0, 1, None, beam(1, 150.0, 20, 8.0, 200.0)),
                c(B2, 35, 20.0, 2, None, beam(2, 220.0, 30, 18.0, 250.0)),
                c(B3, 65, 40.0, 3, None, beam(3, 300.0, 45, 35.0, 300.0)),
                c(
                    L1,
                    45,
                    30.0,
                    3,
                    None,
                    K::Lob(LobSpec {
                        power: 2,
                        min_range: 120.0,
                        max_range: 400.0,
                        flight: 40,
                        blast_radius: 20.0,
                        cooldown: 80,
                        energy: 40.0,
                        reveal_radius: 500.0,
                    }),
                ),
                c(
                    L2,
                    85,
                    60.0,
                    5,
                    None,
                    K::Lob(LobSpec {
                        power: 3,
                        min_range: 200.0,
                        max_range: 600.0,
                        flight: 60,
                        blast_radius: 28.0,
                        cooldown: 120,
                        energy: 70.0,
                        reveal_radius: 700.0,
                    }),
                ),
                c(
                    R1,
                    15,
                    5.0,
                    1,
                    Some(2),
                    K::Recovery(RecoveryEffect::SpareBoot),
                ),
                c(
                    R2,
                    15,
                    5.0,
                    1,
                    Some(1),
                    K::Recovery(RecoveryEffect::FastBoot),
                ),
            ],
            proximity: SensorSpec {
                range: 40.0,
                arc: TAU,
            },
            scout: ScoutSpec {
                price: 30,
                radius: 3.0,
                mass: 30.0,
                thrust: 52.5,
                sensor: SensorSpec {
                    range: 200.0,
                    arc: TAU,
                },
                ip: 1,
                energy_capacity: 120.0,
                recharge: 0.8,
            },
            trooper: StandardDesign {
                name: "Trooper",
                chassis: Chassis::M,
                parts: vec![
                    (D2, None),
                    (P2, None),
                    (B2, None),
                    (S1, Some(Mount::Front)),
                    (Plate, None),
                ],
                price: 137,
            },
            standard_discount_percent: 5,
            lob_scatter_fraction: 0.03,
            beam_accuracy: BeamAccuracy::ref9(),
        }
    }

    /// Chassis and component ids that appear on more than one row. Lookups
    /// take the first matching row, so a catalogue with duplicates would
    /// depend on row order (K10, sprint 001 checkpoint 1). Reported in id
    /// order.
    pub fn duplicate_ids(&self) -> Vec<DuplicateRow> {
        let mut out = Vec::new();
        let mut chassis: Vec<Chassis> = self.chassis.iter().map(|c| c.chassis).collect();
        chassis.sort();
        for w in chassis.windows(2) {
            if w[0] == w[1] && out.last() != Some(&DuplicateRow::Chassis(w[0])) {
                out.push(DuplicateRow::Chassis(w[0]));
            }
        }
        let mut ids: Vec<ComponentId> = self.components.iter().map(|c| c.id).collect();
        ids.sort();
        for w in ids.windows(2) {
            if w[0] == w[1] && out.last() != Some(&DuplicateRow::Component(w[0])) {
                out.push(DuplicateRow::Component(w[0]));
            }
        }
        out
    }

    /// The row for a chassis.
    pub fn chassis(&self, c: Chassis) -> &ChassisSpec {
        self.chassis
            .iter()
            .find(|s| s.chassis == c)
            .expect("every chassis has a catalogue row")
    }

    /// The row for a component.
    pub fn component(&self, id: ComponentId) -> &ComponentSpec {
        self.components
            .iter()
            .find(|s| s.id == id)
            .expect("every component has a catalogue row")
    }

    /// Every beam emitter in the catalogue.
    pub fn beams(&self) -> impl Iterator<Item = (ComponentId, BeamSpec)> + '_ {
        self.components.iter().filter_map(|c| match c.kind {
            ComponentKind::Beam(b) => Some((c.id, b)),
            _ => None,
        })
    }

    /// Every lob emitter in the catalogue.
    pub fn lobs(&self) -> impl Iterator<Item = (ComponentId, LobSpec)> + '_ {
        self.components.iter().filter_map(|c| match c.kind {
            ComponentKind::Lob(l) => Some((c.id, l)),
            _ => None,
        })
    }

    /// The largest footprint radius any legal unit can have (12 m in ref-6:
    /// the L chassis).
    pub fn largest_radius(&self) -> f64 {
        self.chassis
            .iter()
            .map(|c| c.radius)
            .fold(self.scout.radius, maths::max)
    }

    /// The longest lob maximum range in the catalogue (600 m in ref-6).
    pub fn longest_lob_range(&self) -> f64 {
        self.lobs().map(|(_, l)| l.max_range).fold(0.0, maths::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trooper_price_follows_the_rounding_rule() {
        // 95% of 144 is 136.8, which rounds to 137 (ref-6 §7).
        let cat = Catalogue::ref9();
        assert_eq!(discounted_price(144, cat.standard_discount_percent), 137);
        assert_eq!(cat.trooper.price, 137);
        // Halves round up: 95% of 10 is 9.5.
        assert_eq!(discounted_price(10, 5), 10);
    }

    #[test]
    fn every_component_and_chassis_has_one_row() {
        let cat = Catalogue::ref9();
        let chassis: Vec<Chassis> = cat.chassis.iter().map(|c| c.chassis).collect();
        assert_eq!(chassis, [Chassis::S, Chassis::M, Chassis::L]);
        assert_eq!(cat.components.len(), 17);
        let mut ids: Vec<_> = cat.components.iter().map(|c| c.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 17);
        assert_eq!(cat.duplicate_ids(), vec![]);
    }

    #[test]
    fn k10_duplicate_rows_are_reported() {
        let mut cat = Catalogue::ref9();
        cat.chassis.push(cat.chassis[0].clone());
        cat.components.push(cat.components[3].clone());
        assert_eq!(
            cat.duplicate_ids(),
            vec![
                DuplicateRow::Chassis(Chassis::S),
                DuplicateRow::Component(ComponentId::Plate)
            ]
        );
    }

    /// ref-6 §3 typed out independently: price, radius, mass, base IP,
    /// slots.
    #[test]
    fn chassis_rows_match_ref6_3() {
        let cat = Catalogue::ref9();
        let rows = [
            (Chassis::S, 20, 5.0, 40.0, 2, 4),
            (Chassis::M, 45, 8.0, 90.0, 4, 7),
            (Chassis::L, 80, 12.0, 180.0, 7, 11),
        ];
        for (c, price, radius, mass, ip, slots) in rows {
            let s = cat.chassis(c);
            assert_eq!(
                (s.price, s.radius, s.mass, s.base_ip, s.slots),
                (price, radius, mass, ip, slots)
            );
        }
    }

    /// ref-6 §4.1 to §4.7 typed out independently: price, mass, slots,
    /// per-unit limit and the full effect record.
    #[test]
    fn component_rows_match_ref6_4() {
        use ComponentId::*;
        use ComponentKind as K;
        let cat = Catalogue::ref9();
        let a120 = maths::radians(120.0);
        let rows: [(ComponentId, u32, f64, u32, Option<u32>, ComponentKind); 17] = [
            (D1, 10, 10.0, 1, None, K::Drive { thrust: 60.0 }),
            (D2, 22, 20.0, 1, None, K::Drive { thrust: 140.0 }),
            (D3, 40, 40.0, 2, None, K::Drive { thrust: 300.0 }),
            (Plate, 12, 15.0, 1, None, K::Armor { ip: 2 }),
            (
                P1,
                8,
                8.0,
                1,
                None,
                K::Power {
                    capacity: 100.0,
                    recharge: 0.5,
                },
            ),
            (
                P2,
                20,
                16.0,
                2,
                None,
                K::Power {
                    capacity: 250.0,
                    recharge: 1.2,
                },
            ),
            (
                P3,
                40,
                30.0,
                3,
                None,
                K::Power {
                    capacity: 600.0,
                    recharge: 2.5,
                },
            ),
            (
                S1,
                10,
                6.0,
                1,
                None,
                K::Sensor(SensorSpec {
                    range: 160.0,
                    arc: a120,
                }),
            ),
            (
                S2,
                25,
                12.0,
                2,
                None,
                K::Sensor(SensorSpec {
                    range: 260.0,
                    arc: a120,
                }),
            ),
            (
                S3,
                45,
                20.0,
                3,
                None,
                K::Sensor(SensorSpec {
                    range: 220.0,
                    arc: TAU,
                }),
            ),
            (
                B1,
                15,
                8.0,
                1,
                None,
                K::Beam(BeamSpec {
                    power: 1,
                    range: 150.0,
                    cooldown: 20,
                    energy: 8.0,
                    reveal_radius: 200.0,
                }),
            ),
            (
                B2,
                35,
                20.0,
                2,
                None,
                K::Beam(BeamSpec {
                    power: 2,
                    range: 220.0,
                    cooldown: 30,
                    energy: 18.0,
                    reveal_radius: 250.0,
                }),
            ),
            (
                B3,
                65,
                40.0,
                3,
                None,
                K::Beam(BeamSpec {
                    power: 3,
                    range: 300.0,
                    cooldown: 45,
                    energy: 35.0,
                    reveal_radius: 300.0,
                }),
            ),
            (
                L1,
                45,
                30.0,
                3,
                None,
                K::Lob(LobSpec {
                    power: 2,
                    min_range: 120.0,
                    max_range: 400.0,
                    flight: 40,
                    blast_radius: 20.0,
                    cooldown: 80,
                    energy: 40.0,
                    reveal_radius: 500.0,
                }),
            ),
            (
                L2,
                85,
                60.0,
                5,
                None,
                K::Lob(LobSpec {
                    power: 3,
                    min_range: 200.0,
                    max_range: 600.0,
                    flight: 60,
                    blast_radius: 28.0,
                    cooldown: 120,
                    energy: 70.0,
                    reveal_radius: 700.0,
                }),
            ),
            (
                R1,
                15,
                5.0,
                1,
                Some(2),
                K::Recovery(RecoveryEffect::SpareBoot),
            ),
            (
                R2,
                15,
                5.0,
                1,
                Some(1),
                K::Recovery(RecoveryEffect::FastBoot),
            ),
        ];
        for (id, price, mass, slots, limit, kind) in rows {
            let c = cat.component(id);
            assert_eq!(
                (c.price, c.mass, c.slots, c.max_per_unit, c.kind),
                (price, mass, slots, limit, kind),
                "{id:?}"
            );
        }
        assert_eq!(
            cat.proximity,
            SensorSpec {
                range: 40.0,
                arc: TAU
            }
        );
        assert_eq!(
            cat.scout.sensor,
            SensorSpec {
                range: 200.0,
                arc: TAU
            }
        );
        assert_eq!(cat.lob_scatter_fraction, 0.03);
    }

    #[test]
    fn extremes_used_by_the_validity_checks() {
        let cat = Catalogue::ref9();
        assert_eq!(cat.largest_radius(), 12.0);
        assert_eq!(cat.longest_lob_range(), 600.0);
    }
}
