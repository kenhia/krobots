//! Unit construction (ref-6 §3 to §5, §7, §8).
//!
//! A design is a chassis plus parts. Building it against a [`Catalogue`]
//! either refuses it with every reason it is illegal or yields a
//! [`UnitSpec`]: the figures the simulation runs on. The spec scout and the
//! Trooper are built here too, so every unit reaches the simulation in the
//! same shape.

use crate::catalogue::{
    BeamSpec, Catalogue, Chassis, ComponentId, ComponentKind, LobSpec, Mount, RecoveryEffect,
    SensorSpec, SizeClass,
};
use crate::config::{MatchParams, MovementParams};

/// One fitted part. Sensors carry a mount bearing; nothing else does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Part {
    /// Which component.
    pub id: ComponentId,
    /// Mount bearing, for a sensor.
    pub mount: Option<Mount>,
}

impl Part {
    /// A part that is not a sensor.
    pub const fn new(id: ComponentId) -> Self {
        Self { id, mount: None }
    }

    /// A sensor on a mount bearing.
    pub const fn sensor(id: ComponentId, mount: Mount) -> Self {
        Self {
            id,
            mount: Some(mount),
        }
    }
}

/// A custom unit: a chassis and the parts fitted to it.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomDesign {
    /// A team's own name for it.
    pub name: String,
    /// Chassis, S or larger (ruleset §3.1).
    pub chassis: Chassis,
    /// Parts, in the order the team listed them. Emitter order is the order
    /// in which the unit's emitters are numbered.
    pub parts: Vec<Part>,
}

impl CustomDesign {
    /// A design from parts.
    pub fn new(name: impl Into<String>, chassis: Chassis, parts: Vec<Part>) -> Self {
        Self {
            name: name.into(),
            chassis,
            parts,
        }
    }
}

/// Which unit a roster slot buys.
#[derive(Clone, Debug, PartialEq)]
pub enum UnitChoice {
    /// The XS spec scout.
    Scout,
    /// The standard beam unit.
    Trooper,
    /// A team's own design.
    Custom(CustomDesign),
}

/// What kind of unit a spec describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    /// The XS spec scout: league controller, its own two orders.
    Scout,
    /// The standard beam unit: league hardware, team controller.
    Trooper,
    /// A custom unit.
    Custom,
}

impl UnitKind {
    /// Whether the unit counts toward the standard-unit cap (ruleset §3.2).
    pub fn is_standard(self) -> bool {
        matches!(self, UnitKind::Scout | UnitKind::Trooper)
    }
}

/// A sensor as fitted: its reach and the bearing its arc is centred on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FittedSensor {
    /// Range and arc.
    pub spec: SensorSpec,
    /// Heading offset of the arc's centre, radians.
    pub bearing: f64,
}

/// An emitter as fitted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Emitter {
    /// A beam emitter.
    Beam(ComponentId, BeamSpec),
    /// A lob emitter.
    Lob(ComponentId, LobSpec),
}

/// Why a design was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesignError {
    /// No drive fitted (ref-6 §3).
    NoDrive,
    /// No power component fitted (ref-6 §3).
    NoPower,
    /// The parts take more slots than the chassis has.
    TooManySlots {
        /// Slots the parts need.
        used: u32,
        /// Slots the chassis has.
        available: u32,
    },
    /// More of one component than the per-unit limit (ref-6 §4.8).
    OverLimit {
        /// Which component.
        id: ComponentId,
        /// How many were fitted.
        count: u32,
        /// The limit.
        limit: u32,
    },
    /// A sensor fitted with no mount bearing (ref-6 §4.4).
    SensorWithoutMount(ComponentId),
    /// A mount bearing given for a part that is not a sensor.
    MountOnNonSensor(ComponentId),
}

/// Everything the simulation needs to know about one built unit.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitSpec {
    /// Display name: the design's name, or "XS scout" / "Trooper".
    pub name: String,
    /// Scout, Trooper or custom.
    pub kind: UnitKind,
    /// Size class an observer sees.
    pub size: SizeClass,
    /// Price paid from the budget.
    pub price: u32,
    /// Sum of the parts' prices (equal to `price` except for a discounted
    /// standard design, and for the scout, which has no parts).
    pub parts_price: u32,
    /// Footprint radius.
    pub radius: f64,
    /// Total mass `M`.
    pub mass: f64,
    /// Total thrust `T`.
    pub thrust: f64,
    /// Slots used, and the chassis's slots (both 0 for the scout).
    pub slots_used: u32,
    /// Slots the chassis has.
    pub slots_total: u32,
    /// Full integrity points.
    pub ip: u32,
    /// Energy capacity; a unit starts the segment full.
    pub energy_capacity: f64,
    /// Energy recharged per tick.
    pub recharge: f64,
    /// Sensors, proximity first. Each is tested alone.
    pub sensors: Vec<FittedSensor>,
    /// Emitters in fitted order.
    pub emitters: Vec<Emitter>,
    /// Reboots the unit has (1 plus one per R1).
    pub reboots: u32,
    /// Ticks each reboot takes.
    pub reboot_ticks: u32,
    /// Stun grace for that reboot length.
    pub stun_grace_ticks: u32,
    /// Top speed `vmax`, m/tick.
    pub top_speed: f64,
    /// Acceleration and braking per tick.
    pub acceleration: f64,
    /// Fastest reverse, as a positive number: speed goes down to `−reverse`.
    pub reverse_speed: f64,
    /// Turn rate, rad/tick.
    pub turn_rate: f64,
    /// Energy per metre travelled: `0.004 × M`.
    pub energy_per_metre: f64,
}

/// Something wrong with the rules data, found by [`Rules::check`].
#[derive(Clone, Debug, PartialEq)]
pub enum RulesProblem {
    /// A catalogue id on more than one row.
    DuplicateRow(crate::catalogue::DuplicateRow),
    /// A parameter that must be finite and positive is not.
    NotPositive(&'static str),
    /// A parameter that must be finite and not negative is not.
    Negative(&'static str),
    /// A derived figure would not fit its type.
    TooLarge(&'static str),
    /// A beam or lob row with a figure out of its domain (B6, korg:5560):
    /// range, energy, power, reveal radius, blast radius, flight, or a
    /// cooldown or flight that would carry a tick past `u32::MAX`.
    BadEmitter {
        /// The row.
        id: ComponentId,
        /// The figure.
        field: &'static str,
    },
    /// The launch pad cannot hold the largest legal unit.
    PadTooSmall {
        /// Launch pad radius.
        pad: f64,
        /// Largest legal unit radius.
        largest_unit: f64,
    },
}

/// The rules a unit is built under.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    /// Parts and standard units.
    pub catalogue: Catalogue,
    /// Match parameters.
    pub params: MatchParams,
    /// Movement constants.
    pub movement: MovementParams,
}

impl Rules {
    /// The ref-9 configuration.
    pub fn ref9() -> Self {
        Self {
            catalogue: Catalogue::ref9(),
            params: MatchParams::ref9(),
            movement: MovementParams::ref9(),
        }
    }

    /// Problems with the rules data itself. A simulation or validator must
    /// refuse rules with any of these before computing with them (K3, K10,
    /// sprint 001 checkpoint 1). Empty for ref-6.
    pub fn check(&self) -> Vec<RulesProblem> {
        let mut out: Vec<RulesProblem> = self
            .catalogue
            .duplicate_ids()
            .into_iter()
            .map(RulesProblem::DuplicateRow)
            .collect();
        let mv = &self.movement;
        let positive = [
            ("speed_cap", mv.speed_cap),
            ("speed_factor", mv.speed_factor),
            ("accel_divisor", mv.accel_divisor),
            ("turn_cap", mv.turn_cap),
            ("turn_factor", mv.turn_factor),
            ("launch_pad_radius", self.params.launch_pad_radius),
            (
                "beam_accuracy.reference_radius",
                self.catalogue.beam_accuracy.reference_radius,
            ),
            (
                "beam_accuracy.crossing_divisor",
                self.catalogue.beam_accuracy.crossing_divisor,
            ),
        ];
        for (name, v) in positive {
            if !(v.is_finite() && v > 0.0) {
                out.push(RulesProblem::NotPositive(name));
            }
        }
        let non_negative = [
            ("reverse_fraction", mv.reverse_fraction),
            ("energy_per_metre_per_mass", mv.energy_per_metre_per_mass),
            ("lob_scatter_fraction", self.catalogue.lob_scatter_fraction),
            ("survey_radius", self.params.survey_radius),
            ("beam_accuracy.scale", self.catalogue.beam_accuracy.scale),
            (
                "beam_accuracy.range_falloff",
                self.catalogue.beam_accuracy.range_falloff,
            ),
            ("beam_accuracy.floor", self.catalogue.beam_accuracy.floor),
            (
                "beam_accuracy.ceiling",
                self.catalogue.beam_accuracy.ceiling,
            ),
        ];
        for (name, v) in non_negative {
            if !(v.is_finite() && v >= 0.0) {
                out.push(RulesProblem::Negative(name));
            }
        }
        // A chance is held between floor and ceiling; `f64::clamp` needs
        // `floor ≤ ceiling`, and no chance exceeds 1.
        let acc = &self.catalogue.beam_accuracy;
        if acc.floor > acc.ceiling {
            out.push(RulesProblem::TooLarge("beam_accuracy.floor"));
        }
        if acc.ceiling > 1.0 {
            out.push(RulesProblem::TooLarge("beam_accuracy.ceiling"));
        }
        if self.params.max_roster_units == 0 {
            out.push(RulesProblem::NotPositive("max_roster_units"));
        }
        // "A segment must have a positive configured tick limit" (ruleset
        // v10 §10.3 [council], checkpoint 2 review F3).
        if self.params.segment_ticks == 0 {
            out.push(RulesProblem::NotPositive("segment_ticks"));
        }
        // The broadcast schedule divides by both periods, and the hit and
        // stun shares together may not exceed a life's value, or unawarded
        // value could go negative (checkpoint 2 review F10).
        if self.params.broadcast_early_period == 0 {
            out.push(RulesProblem::NotPositive("broadcast_early_period"));
        }
        if self.params.broadcast_late_period == 0 {
            out.push(RulesProblem::NotPositive("broadcast_late_period"));
        }
        if u64::from(self.params.hit_share_percent) + u64::from(self.params.stun_share_percent)
            > 100
        {
            out.push(RulesProblem::TooLarge(
                "hit_share_percent + stun_share_percent",
            ));
        }
        // Derived figures the validator divides by or counts in ticks (M4).
        let accel = mv.max_acceleration();
        let inputs_ok = [mv.speed_cap, mv.accel_divisor]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0);
        if inputs_ok && !(accel.is_finite() && accel > 0.0) {
            out.push(RulesProblem::NotPositive("max_acceleration"));
        }
        let last = self.params.max_roster_units.saturating_sub(1);
        if last.checked_mul(self.params.deployment_interval).is_none() {
            out.push(RulesProblem::TooLarge("last deployment tick"));
        }
        // The life cycle's deadlines (A7, korg:5558): a stun can begin on
        // the segment's last tick, so that tick plus the grace and plus the
        // reboot time must still be ticks, for either reboot time.
        let p = &self.params;
        let last_tick = u64::from(p.segment_ticks.saturating_sub(1));
        let tick_max = u64::from(u32::MAX);
        let reboots = [p.reboot_ticks, p.fast_reboot_ticks];
        if reboots
            .iter()
            .any(|&d| last_tick + p.stun_grace_wide(d) > tick_max)
        {
            out.push(RulesProblem::TooLarge("stun grace"));
        }
        if reboots.iter().any(|&d| last_tick + u64::from(d) > tick_max) {
            out.push(RulesProblem::TooLarge("reboot return tick"));
        }
        out.extend(self.emitter_problems(last_tick));
        let largest = self.catalogue.largest_radius();
        if self.params.launch_pad_radius < largest {
            out.push(RulesProblem::PadTooSmall {
                pad: self.params.launch_pad_radius,
                largest_unit: largest,
            });
        }
        out
    }

    /// Each beam and lob row's figures (B6, korg:5560). A shot on the
    /// segment's last tick must leave a representable ready tick, and a lob
    /// launched then a representable landing tick.
    fn emitter_problems(&self, last_tick: u64) -> Vec<RulesProblem> {
        use crate::catalogue::ComponentKind;
        let tick_max = u64::from(u32::MAX);
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let non_negative = |v: f64| v.is_finite() && v >= 0.0;
        let mut out = Vec::new();
        for c in &self.catalogue.components {
            let mut bad = |ok: bool, field: &'static str| {
                if !ok {
                    out.push(RulesProblem::BadEmitter { id: c.id, field });
                }
            };
            match &c.kind {
                ComponentKind::Beam(b) => {
                    bad(b.power > 0, "power");
                    bad(positive(b.range), "range");
                    bad(non_negative(b.energy), "energy");
                    bad(non_negative(b.reveal_radius), "reveal_radius");
                    bad(last_tick + u64::from(b.cooldown) <= tick_max, "cooldown");
                }
                ComponentKind::Lob(l) => {
                    bad(l.power > 0, "power");
                    bad(
                        non_negative(l.min_range) && l.min_range <= l.max_range,
                        "min_range",
                    );
                    bad(positive(l.max_range), "max_range");
                    bad(non_negative(l.blast_radius), "blast_radius");
                    bad(non_negative(l.energy), "energy");
                    bad(non_negative(l.reveal_radius), "reveal_radius");
                    bad(l.flight > 0, "flight");
                    bad(last_tick + u64::from(l.flight) <= tick_max, "flight");
                    bad(last_tick + u64::from(l.cooldown) <= tick_max, "cooldown");
                }
                _ => {}
            }
        }
        out
    }

    /// The radius of field validity check 1's test disc: the largest legal
    /// chassis radius with the reachability margin added (ref-8 §9.1 check
    /// 1 [Ken]), 13.2 m in ref-8. It follows any change to the largest
    /// chassis. The 12 m launch-pad radius does not use it, and nor does
    /// movement, weapon geometry or check 3 ([council]).
    pub fn reachability_radius(&self) -> f64 {
        let percent = 100.0 + f64::from(self.params.reachability_margin_percent);
        self.catalogue.largest_radius() * percent / 100.0
    }

    /// Builds any roster choice.
    pub fn build(&self, choice: &UnitChoice) -> Result<UnitSpec, Vec<DesignError>> {
        match choice {
            UnitChoice::Scout => Ok(self.build_scout()),
            UnitChoice::Trooper => Ok(self.build_trooper()),
            UnitChoice::Custom(d) => self.build_custom(d),
        }
    }

    /// The XS spec scout (ref-6 §8.1). It follows the common movement model.
    pub fn build_scout(&self) -> UnitSpec {
        let s = &self.catalogue.scout;
        let reboot_ticks = self.params.reboot_ticks;
        let mut spec = UnitSpec {
            name: "XS scout".into(),
            kind: UnitKind::Scout,
            size: SizeClass::XS,
            price: s.price,
            parts_price: s.price,
            radius: s.radius,
            mass: s.mass,
            thrust: s.thrust,
            slots_used: 0,
            slots_total: 0,
            ip: s.ip,
            energy_capacity: s.energy_capacity,
            recharge: s.recharge,
            sensors: vec![
                self.proximity(),
                FittedSensor {
                    spec: s.sensor,
                    bearing: 0.0,
                },
            ],
            emitters: Vec::new(),
            reboots: self.params.base_reboots,
            reboot_ticks,
            stun_grace_ticks: self.params.stun_grace(reboot_ticks),
            top_speed: 0.0,
            acceleration: 0.0,
            reverse_speed: 0.0,
            turn_rate: 0.0,
            energy_per_metre: 0.0,
        };
        self.fill_movement(&mut spec);
        spec
    }

    /// The Trooper (ref-6 §8.2): its parts, at its fixed catalogue price.
    pub fn build_trooper(&self) -> UnitSpec {
        let t = &self.catalogue.trooper;
        let design = CustomDesign::new(
            t.name,
            t.chassis,
            t.parts
                .iter()
                .map(|&(id, mount)| Part { id, mount })
                .collect(),
        );
        let mut spec = self
            .build_custom(&design)
            .expect("the catalogue's Trooper is a legal design");
        spec.kind = UnitKind::Trooper;
        spec.price = t.price;
        spec
    }

    /// Builds a custom design, or returns every reason it is illegal.
    pub fn build_custom(&self, d: &CustomDesign) -> Result<UnitSpec, Vec<DesignError>> {
        let cat = &self.catalogue;
        let ch = cat.chassis(d.chassis);
        let mut errors = Vec::new();

        let mut price = ch.price;
        let mut mass = ch.mass;
        let mut slots = 0;
        let mut ip = ch.base_ip;
        let mut thrust = 0.0;
        let mut capacity = 0.0;
        let mut recharge = 0.0;
        let mut sensors = vec![self.proximity()];
        let mut emitters = Vec::new();
        let mut spare_boots = 0;
        let mut fast_boot = false;
        let mut drives = 0;
        let mut powers = 0;

        // Additive statistics are summed in a canonical order (by component
        // id), never in the team's list order: floating-point addition is
        // not associative, and two listings of the same parts must build the
        // same unit (ruleset §10.3; K5, sprint 001 checkpoint 1).
        let mut canonical: Vec<&Part> = d.parts.iter().collect();
        canonical.sort_by_key(|p| p.id);
        for part in canonical {
            let c = cat.component(part.id);
            price += c.price;
            mass += c.mass;
            slots += c.slots;
            match c.kind {
                ComponentKind::Drive { thrust: t } => {
                    drives += 1;
                    thrust += t;
                }
                ComponentKind::Armor { ip: add } => ip += add,
                ComponentKind::Power {
                    capacity: cap,
                    recharge: r,
                } => {
                    powers += 1;
                    capacity += cap;
                    recharge += r;
                }
                ComponentKind::Recovery(RecoveryEffect::SpareBoot) => spare_boots += 1,
                ComponentKind::Recovery(RecoveryEffect::FastBoot) => fast_boot = true,
                ComponentKind::Sensor(_) | ComponentKind::Beam(_) | ComponentKind::Lob(_) => {}
            }
        }
        // Sensors and emitters keep the declared order: emitter numbering is
        // a legitimate ordered input.
        for part in &d.parts {
            let c = cat.component(part.id);
            match c.kind {
                ComponentKind::Sensor(s) => match part.mount {
                    Some(m) => sensors.push(FittedSensor {
                        spec: s,
                        bearing: m.offset(),
                    }),
                    None => errors.push(DesignError::SensorWithoutMount(part.id)),
                },
                ComponentKind::Beam(b) => emitters.push(Emitter::Beam(part.id, b)),
                ComponentKind::Lob(l) => emitters.push(Emitter::Lob(part.id, l)),
                _ => {}
            }
            if part.mount.is_some() && !matches!(c.kind, ComponentKind::Sensor(_)) {
                errors.push(DesignError::MountOnNonSensor(part.id));
            }
        }

        if drives == 0 {
            errors.push(DesignError::NoDrive);
        }
        if powers == 0 {
            errors.push(DesignError::NoPower);
        }
        if slots > ch.slots {
            errors.push(DesignError::TooManySlots {
                used: slots,
                available: ch.slots,
            });
        }
        for c in &cat.components {
            if let Some(limit) = c.max_per_unit {
                let count = d.parts.iter().filter(|p| p.id == c.id).count() as u32;
                if count > limit {
                    errors.push(DesignError::OverLimit {
                        id: c.id,
                        count,
                        limit,
                    });
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }

        let reboot_ticks = if fast_boot {
            self.params.fast_reboot_ticks
        } else {
            self.params.reboot_ticks
        };
        let mut spec = UnitSpec {
            name: d.name.clone(),
            kind: UnitKind::Custom,
            size: d.chassis.into(),
            price,
            parts_price: price,
            radius: ch.radius,
            mass,
            thrust,
            slots_used: slots,
            slots_total: ch.slots,
            ip,
            energy_capacity: capacity,
            recharge,
            sensors,
            emitters,
            reboots: self.params.base_reboots + spare_boots,
            reboot_ticks,
            stun_grace_ticks: self.params.stun_grace(reboot_ticks),
            top_speed: 0.0,
            acceleration: 0.0,
            reverse_speed: 0.0,
            turn_rate: 0.0,
            energy_per_metre: 0.0,
        };
        self.fill_movement(&mut spec);
        Ok(spec)
    }

    fn proximity(&self) -> FittedSensor {
        FittedSensor {
            spec: self.catalogue.proximity,
            bearing: 0.0,
        }
    }

    fn fill_movement(&self, spec: &mut UnitSpec) {
        let mv = &self.movement;
        spec.top_speed = mv.top_speed(spec.thrust, spec.mass);
        spec.acceleration = spec.top_speed / mv.accel_divisor;
        spec.reverse_speed = spec.top_speed * mv.reverse_fraction;
        spec.turn_rate = mv.turn_rate(spec.thrust, spec.mass);
        spec.energy_per_metre = mv.energy_per_metre_per_mass * spec.mass;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ComponentId::*;

    fn r2(x: f64) -> f64 {
        (x * 100.0).round() / 100.0
    }

    #[test]
    fn scout_matches_ref6_8_1() {
        let s = Rules::ref9().build_scout();
        assert_eq!(s.price, 30);
        assert_eq!(s.radius, 3.0);
        assert_eq!((s.mass, s.thrust), (30.0, 52.5));
        assert_eq!(s.top_speed, 3.5);
        assert_eq!((s.acceleration * 1e4).round() / 1e4, 0.2333);
        assert_eq!(s.reverse_speed, 1.75);
        assert_eq!(s.turn_rate, 0.30);
        assert_eq!(s.ip, 1);
        assert_eq!(s.reboots, 1);
        assert_eq!((s.energy_capacity, s.recharge), (120.0, 0.8));
        assert!(s.emitters.is_empty());
        assert!(s.kind.is_standard());
        // "At a sprint it spends 0.42 energy a tick" (ref-6 §8.1).
        assert_eq!(r2(s.energy_per_metre * s.top_speed), 0.42);
        assert!(s.sensors.iter().any(|f| f.spec.range == 200.0));
    }

    #[test]
    fn trooper_matches_ref6_8_2() {
        let t = Rules::ref9().build_trooper();
        assert_eq!(t.kind, UnitKind::Trooper);
        assert_eq!(t.parts_price, 144);
        assert_eq!(t.price, 137);
        assert_eq!(t.mass, 167.0);
        assert_eq!((t.slots_used, t.slots_total), (7, 7));
        assert_eq!(t.ip, 6);
        assert_eq!(r2(t.top_speed), 1.68);
        assert_eq!(r2(t.turn_rate), 0.21);
        // Intent 6 (ref-6 §10): 1.12 to move flat out against 1.2 recharged.
        assert_eq!(r2(t.energy_per_metre * t.top_speed), 1.12);
        assert_eq!(t.recharge, 1.2);
    }

    #[test]
    fn sensors_carry_their_mount_bearing_and_proximity_comes_free() {
        let d = CustomDesign::new(
            "eyes",
            Chassis::M,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::sensor(S1, Mount::Left),
                Part::sensor(S2, Mount::Rear),
            ],
        );
        let u = Rules::ref9().build_custom(&d).unwrap();
        assert_eq!(u.sensors.len(), 3);
        assert_eq!(u.sensors[0].spec.range, 40.0);
        assert_eq!(u.sensors[1].bearing, std::f64::consts::FRAC_PI_2);
        assert_eq!(u.sensors[2].bearing, std::f64::consts::PI);
    }

    #[test]
    fn recovery_parts_add_reboots_and_shorten_them() {
        let rules = Rules::ref9();
        let d = CustomDesign::new(
            "tough",
            Chassis::M,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::new(R1),
                Part::new(R1),
                Part::new(R2),
            ],
        );
        let u = rules.build_custom(&d).unwrap();
        assert_eq!(u.reboots, 3);
        assert_eq!(u.reboot_ticks, 90);
        assert_eq!(u.stun_grace_ticks, 36);
        let plain = rules
            .build_custom(&CustomDesign::new(
                "plain",
                Chassis::S,
                vec![Part::new(D1), Part::new(P1)],
            ))
            .unwrap();
        assert_eq!((plain.reboots, plain.reboot_ticks), (1, 150));
        assert_eq!(plain.stun_grace_ticks, 60);
    }

    /// Every derived physical figure, for exact comparison.
    fn physics(u: &UnitSpec) -> Vec<f64> {
        vec![
            u.mass,
            u.thrust,
            u.energy_capacity,
            u.recharge,
            u.top_speed,
            u.acceleration,
            u.reverse_speed,
            u.turn_rate,
            u.energy_per_metre,
            f64::from(u.price),
            f64::from(u.ip),
            f64::from(u.slots_used),
            f64::from(u.reboots),
            f64::from(u.reboot_ticks),
        ]
    }

    #[test]
    fn k5_part_order_does_not_change_the_physics() {
        // ref-6 legal L: D1, three P1, two P2. Summed in list order, 0.5 ×
        // 3 + 1.2 × 2 is 3.9000000000000004 one way and 3.9 the other.
        let rules = Rules::ref9();
        let orders = [
            vec![P1, P1, P1, P2, P2, D1],
            vec![P2, P2, P1, P1, P1, D1],
            vec![D1, P2, P1, P2, P1, P1],
        ];
        let built: Vec<UnitSpec> = orders
            .iter()
            .map(|ids| {
                let parts = ids.iter().map(|&id| Part::new(id)).collect();
                rules
                    .build_custom(&CustomDesign::new("cells", Chassis::L, parts))
                    .unwrap()
            })
            .collect();
        for u in &built[1..] {
            assert_eq!(physics(u), physics(&built[0]));
        }
        assert!((built[0].recharge - 3.9).abs() < 1e-12);
    }

    #[test]
    fn ref6_rules_have_no_problems_and_bad_ones_are_reported() {
        assert_eq!(Rules::ref9().check(), vec![]);
        let mut r = Rules::ref9();
        r.movement.accel_divisor = 0.0;
        r.movement.speed_cap = f64::NAN;
        r.params.launch_pad_radius = 10.0;
        r.catalogue
            .components
            .push(r.catalogue.components[0].clone());
        let p = r.check();
        assert!(p.contains(&RulesProblem::NotPositive("accel_divisor")));
        assert!(p.contains(&RulesProblem::NotPositive("speed_cap")));
        assert!(p.contains(&RulesProblem::PadTooSmall {
            pad: 10.0,
            largest_unit: 12.0
        }));
        assert!(p.contains(&RulesProblem::DuplicateRow(
            crate::catalogue::DuplicateRow::Component(D1)
        )));
    }

    /// Checkpoint 2 review F3 and F10. Ruleset v10 §10.3 [council]: "A
    /// segment must have a positive configured tick limit." A zero
    /// broadcast period and hit and stun shares above a life's whole value
    /// are refused too, the sum taken without overflow.
    #[test]
    fn a_zero_segment_period_or_oversized_shares_are_refused() {
        let mut r = Rules::ref9();
        r.params.segment_ticks = 0;
        r.params.broadcast_early_period = 0;
        r.params.broadcast_late_period = 0;
        r.params.hit_share_percent = u32::MAX;
        r.params.stun_share_percent = u32::MAX;
        let p = r.check();
        for name in [
            "segment_ticks",
            "broadcast_early_period",
            "broadcast_late_period",
        ] {
            assert!(p.contains(&RulesProblem::NotPositive(name)), "{name}");
        }
        assert!(p.contains(&RulesProblem::TooLarge(
            "hit_share_percent + stun_share_percent"
        )));
        let mut r = Rules::ref9();
        r.params.hit_share_percent = 90;
        r.params.stun_share_percent = 10;
        assert_eq!(r.check(), vec![], "exactly 100 is allowed");
        r.params.stun_share_percent = 11;
        assert_eq!(
            r.check(),
            vec![RulesProblem::TooLarge(
                "hit_share_percent + stun_share_percent"
            )]
        );
    }

    /// B6 (korg:5560): a beam or lob row with a malformed figure is refused.
    /// A `NaN` energy cost would pass the affordability test (`e < NaN` is
    /// false) and then corrupt stored energy; a negative one would make
    /// energy.
    #[test]
    fn malformed_emitter_rows_are_refused() {
        use crate::catalogue::ComponentId::{B1, L1};
        use crate::catalogue::ComponentKind;
        let with = |id: ComponentId, change: fn(&mut ComponentKind)| {
            let mut r = Rules::ref9();
            let row = r
                .catalogue
                .components
                .iter_mut()
                .find(|c| c.id == id)
                .unwrap();
            change(&mut row.kind);
            r.check()
        };
        let bad = |id, field| vec![RulesProblem::BadEmitter { id, field }];
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.energy = f64::NAN
            }),
            bad(B1, "energy")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.energy = -8.0
            }),
            bad(B1, "energy")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.range = 0.0
            }),
            bad(B1, "range")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.range = f64::INFINITY
            }),
            bad(B1, "range")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.power = 0
            }),
            bad(B1, "power")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.reveal_radius = -1.0
            }),
            bad(B1, "reveal_radius")
        );
        assert_eq!(
            with(B1, |k| if let ComponentKind::Beam(b) = k {
                b.cooldown = u32::MAX
            }),
            bad(B1, "cooldown")
        );
        assert_eq!(
            with(L1, |k| if let ComponentKind::Lob(l) = k {
                l.energy = f64::NAN
            }),
            bad(L1, "energy")
        );
        assert_eq!(
            with(L1, |k| if let ComponentKind::Lob(l) = k {
                l.min_range = 500.0
            }),
            bad(L1, "min_range")
        );
        assert_eq!(
            with(L1, |k| if let ComponentKind::Lob(l) = k {
                l.blast_radius = f64::NAN
            }),
            bad(L1, "blast_radius")
        );
        assert_eq!(
            with(L1, |k| if let ComponentKind::Lob(l) = k {
                l.flight = 0
            }),
            bad(L1, "flight")
        );
        assert_eq!(
            with(L1, |k| if let ComponentKind::Lob(l) = k {
                l.flight = u32::MAX
            }),
            bad(L1, "flight")
        );
    }

    /// A7 (korg:5558): rules whose stun grace, or whose latest possible
    /// finishing or return tick (a stun on the segment's last tick plus the
    /// grace or the reboot time), cannot be held as a tick are refused. A
    /// long reboot that still fits is accepted.
    #[test]
    fn life_cycle_ticks_that_cannot_be_represented_are_refused() {
        let with = |reboot: u32, fast: u32, percent: u32| {
            let mut r = Rules::ref9();
            r.params.reboot_ticks = reboot;
            r.params.fast_reboot_ticks = fast;
            r.params.stun_grace_percent = percent;
            r.check()
        };
        assert_eq!(with(107_374_183, 90, 40), vec![]);
        let grace = RulesProblem::TooLarge("stun grace");
        let back = RulesProblem::TooLarge("reboot return tick");
        // A grace of 150 × 4,294,967,295% does not fit a tick.
        assert_eq!(with(150, 90, u32::MAX), vec![grace.clone()]);
        // A stun on tick 5,999 could not return.
        assert_eq!(with(u32::MAX - 100, 90, 40), vec![back.clone()]);
        assert_eq!(with(150, u32::MAX - 100, 40), vec![back.clone()]);
        // Grace above 100% can outrun the return.
        assert_eq!(with(u32::MAX / 2, 90, 200), vec![grace]);
    }

    #[test]
    fn stacking_adds_drives_power_and_keeps_every_emitter() {
        // K9: a builder that kept only the last drive, power or emitter
        // would fail this.
        let d = CustomDesign::new(
            "stack",
            Chassis::L,
            vec![
                Part::new(D1),
                Part::new(D2),
                Part::new(P1),
                Part::new(P2),
                Part::new(B1),
                Part::new(B1),
                Part::new(L1),
                Part::new(Plate),
            ],
        );
        let u = Rules::ref9().build_custom(&d).unwrap();
        assert_eq!(u.thrust, 200.0);
        assert_eq!(u.energy_capacity, 350.0);
        assert!((u.recharge - 1.7).abs() < 1e-12);
        assert_eq!(u.emitters.len(), 3);
        assert_eq!(u.ip, 9);
        assert_eq!(u.slots_used, 11);
        assert_eq!(
            u.mass,
            180.0 + 10.0 + 20.0 + 8.0 + 16.0 + 8.0 + 8.0 + 30.0 + 15.0
        );
    }

    #[test]
    fn every_legal_recovery_combination() {
        // K9: (R1 count, R2 count) → (reboots, reboot ticks, grace).
        let rules = Rules::ref9();
        let cases = [
            (0, 0, 1, 150, 60),
            (1, 0, 2, 150, 60),
            (2, 0, 3, 150, 60),
            (0, 1, 1, 90, 36),
            (1, 1, 2, 90, 36),
            (2, 1, 3, 90, 36),
        ];
        for (r1, r2, reboots, ticks, grace) in cases {
            let mut parts = vec![Part::new(D1), Part::new(P1)];
            parts.extend(std::iter::repeat_n(Part::new(R1), r1));
            parts.extend(std::iter::repeat_n(Part::new(R2), r2));
            let u = rules
                .build_custom(&CustomDesign::new("r", Chassis::M, parts))
                .unwrap();
            assert_eq!(
                (u.reboots, u.reboot_ticks, u.stun_grace_ticks),
                (reboots, ticks, grace),
                "R1 {r1} R2 {r2}"
            );
        }
    }

    #[test]
    fn complete_sensor_and_emitter_records() {
        // K9: the scout's sensor, and every fitted record carried through
        // whole, not just its range.
        let rules = Rules::ref9();
        let scout = rules.build_scout();
        assert_eq!(scout.sensors.len(), 2);
        assert_eq!(scout.sensors[1].spec, rules.catalogue.scout.sensor);
        assert_eq!(scout.sensors[1].spec.arc, std::f64::consts::TAU);
        let d = CustomDesign::new(
            "all",
            Chassis::L,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::sensor(S1, Mount::Right),
                Part::sensor(S2, Mount::Front),
                Part::sensor(S3, Mount::Rear),
                Part::new(B3),
            ],
        );
        let u = rules.build_custom(&d).unwrap();
        // Proximity first (every unit has it), then the three fitted ones:
        // a dropped sensor cannot hide behind the zip below.
        assert_eq!(u.sensors.len(), 4);
        assert_eq!(u.sensors[0], scout.sensors[0]);
        for (fitted, id) in u.sensors[1..].iter().zip([S1, S2, S3]) {
            match rules.catalogue.component(id).kind {
                ComponentKind::Sensor(s) => assert_eq!(fitted.spec, s),
                _ => unreachable!(),
            }
        }
        assert_eq!(u.sensors[1].bearing, -std::f64::consts::FRAC_PI_2);
        match (u.emitters[0], rules.catalogue.component(B3).kind) {
            (Emitter::Beam(B3, got), ComponentKind::Beam(want)) => assert_eq!(got, want),
            other => panic!("{other:?}"),
        }
        assert_eq!(u.emitters.len(), 1);
        // Every emitter kind carried through whole: two beams and two lobs.
        for ids in [[B1, L1], [B2, L2]] {
            let d = CustomDesign::new(
                "emitters",
                Chassis::L,
                vec![
                    Part::new(D1),
                    Part::new(P1),
                    Part::new(ids[0]),
                    Part::new(ids[1]),
                ],
            );
            let u = rules.build_custom(&d).unwrap();
            assert_eq!(u.emitters.len(), 2);
            check_emitters(&rules, &u, &ids);
        }
    }

    fn check_emitters(rules: &Rules, u: &UnitSpec, ids: &[ComponentId]) {
        for (e, &id) in u.emitters.iter().zip(ids) {
            match (e, rules.catalogue.component(id).kind) {
                (Emitter::Beam(got_id, got), ComponentKind::Beam(want)) => {
                    assert_eq!((*got_id, *got), (id, want))
                }
                (Emitter::Lob(got_id, got), ComponentKind::Lob(want)) => {
                    assert_eq!((*got_id, *got), (id, want))
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn emitters_keep_their_declared_order() {
        let d = CustomDesign::new(
            "mixed",
            Chassis::L,
            vec![
                Part::new(L1),
                Part::new(D1),
                Part::new(B2),
                Part::new(P1),
                Part::new(B1),
            ],
        );
        let u = Rules::ref9().build_custom(&d).unwrap();
        let ids: Vec<ComponentId> = u
            .emitters
            .iter()
            .map(|e| match e {
                Emitter::Beam(id, _) | Emitter::Lob(id, _) => *id,
            })
            .collect();
        assert_eq!(ids, [L1, B2, B1]);
    }

    #[test]
    fn illegal_designs_are_refused_with_every_reason() {
        let rules = Rules::ref9();
        let no_drive_no_power =
            CustomDesign::new("brick", Chassis::S, vec![Part::new(Plate), Part::new(B1)]);
        let e = rules.build_custom(&no_drive_no_power).unwrap_err();
        assert!(e.contains(&DesignError::NoDrive));
        assert!(e.contains(&DesignError::NoPower));

        let too_full = CustomDesign::new(
            "overfull",
            Chassis::S,
            vec![Part::new(D1), Part::new(P1), Part::new(B3)],
        );
        assert_eq!(
            rules.build_custom(&too_full).unwrap_err(),
            vec![DesignError::TooManySlots {
                used: 5,
                available: 4
            }]
        );

        let three_spares = CustomDesign::new(
            "immortal",
            Chassis::M,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::new(R1),
                Part::new(R1),
                Part::new(R1),
                Part::new(R2),
                Part::new(R2),
            ],
        );
        let e = rules.build_custom(&three_spares).unwrap_err();
        assert!(e.contains(&DesignError::OverLimit {
            id: R1,
            count: 3,
            limit: 2
        }));
        assert!(e.contains(&DesignError::OverLimit {
            id: R2,
            count: 2,
            limit: 1
        }));

        let blind_mount = CustomDesign::new(
            "odd",
            Chassis::S,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::new(S1),
                Part::sensor(B1, Mount::Front),
            ],
        );
        let e = rules.build_custom(&blind_mount).unwrap_err();
        assert!(e.contains(&DesignError::SensorWithoutMount(S1)));
        assert!(e.contains(&DesignError::MountOnNonSensor(B1)));
    }
}
