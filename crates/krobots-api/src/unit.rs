//! A built unit as its team knows it: its kind, fitted sensors and
//! emitters, and the figures the simulation runs on (ref-6 §3 to §5, §8).
//!
//! The simulator builds a [`UnitSpec`] from a design and the catalogue; a
//! team receives one for every unit on its roster (ruleset v11 §6.2, T2).

use crate::catalogue::{BeamSpec, ComponentId, LobSpec, SensorSpec, SizeClass};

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
