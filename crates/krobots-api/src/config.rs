//! Match parameters and movement constants (ref-9 §2 and §5).
//!
//! Every number here comes from the reference configuration. None is
//! balanced; they are what a first build runs on.

use crate::maths;

/// The reference configuration this build carries. Every recorded result
/// names it alongside [`crate::RULES_VERSION`].
///
/// `ref-12` (sprint 009): ref-11's scout order and fixed scout controller
/// (§6, §8.1, T18; sprint 007 built them as `ref-11-scout`) and its armed
/// contention (§2.1, §9.5; korg work item 5600, sprint 008), with ref-12's
/// keep-away that ignores active XS contacts (§8.1, T18; korg work item
/// 5615), which the scout controller `scout-2` implements.
pub const CONFIG_VERSION: &str = "ref-12";

/// Match parameters (ref-6 §2).
#[derive(Clone, Debug, PartialEq)]
pub struct MatchParams {
    /// Team budget in credits.
    pub team_budget: u32,
    /// Cap on the total price of standard units (scout and Trooper), in
    /// credits. Inclusive: a roster may spend exactly this much.
    pub standard_unit_cap: u32,
    /// Most units a roster may hold.
    pub max_roster_units: u32,
    /// Ticks in a segment.
    pub segment_ticks: u32,
    /// Ticks between coach runs; the first is on tick 0.
    pub coach_period: u32,
    /// Ticks between deployments: unit `k` (from 0) deploys on tick
    /// `k × deployment_interval`.
    pub deployment_interval: u32,
    /// Deployment protection length in ticks.
    pub protection_ticks: u32,
    /// Radius of a launch pad's disc (ref-6 §2.1). One number shared by
    /// field validation and deployment; it must be at least the largest
    /// legal unit's radius.
    pub launch_pad_radius: f64,
    /// Reboot time in ticks without a fast boot.
    pub reboot_ticks: u32,
    /// Reboot time in ticks with an R2 fast boot fitted (ref-6 §4.7).
    pub fast_reboot_ticks: u32,
    /// Stun grace as a percentage of the reboot time, rounded up (ref-6 §2:
    /// `ceil(0.4 × reboot time)`).
    pub stun_grace_percent: u32,
    /// Reboots every unit has from the standard package.
    pub base_reboots: u32,
    /// Field validity check 1's reachability margin, as a percentage added
    /// to the largest legal chassis radius (ref-8 §9.1 check 1 [Ken]: "The
    /// test disc's radius is `1.10 × the largest legal chassis radius`").
    /// Held as an integer percentage so the test disc is computed as
    /// `radius × 110 ÷ 100`, which is 13.2 exactly to the nearest double,
    /// where `radius × 1.10` would come out an ulp above it.
    pub reachability_margin_percent: u32,
    /// The starting survey's range, metres (ref-8 §2 and §2.2).
    pub survey_radius: f64,
    /// A hit's share of its life's starting value, percent (ref-9 §2: 40%).
    pub hit_share_percent: u32,
    /// The stun bonus's share of a life's starting value, percent (ref-9
    /// §2: 10%).
    pub stun_share_percent: u32,
    /// A beam foul's deduction as a percentage of the hypothetical friendly
    /// lob cost (ref-9 §2: "Beam foul multiplier 1.5").
    pub beam_foul_percent: u32,
    /// The last-team-standing bonus is `min(team_budget, this × H)` (ref-9
    /// §2: `min(1000, 2 × H)`).
    pub bonus_multiplier: u32,
    /// Arena broadcasts in the first three quarters: every this many ticks
    /// (ref-9 §2: 600).
    pub broadcast_early_period: u32,
    /// Arena broadcasts in the last quarter: every this many ticks (ref-9
    /// §2: 100).
    pub broadcast_late_period: u32,
}

impl MatchParams {
    /// The ref-9 values (ref-6's except where noted; ref-9 §2 adds the
    /// scoring shares, the foul multiplier, the bonus and the broadcast
    /// schedule, which the simulator first uses in sprint 003).
    pub fn ref9() -> Self {
        Self {
            team_budget: 1000,
            standard_unit_cap: 300,
            max_roster_units: 24,
            segment_ticks: 6000,
            coach_period: 20,
            deployment_interval: 2,
            protection_ticks: 60,
            launch_pad_radius: 12.0,
            reboot_ticks: 150,
            fast_reboot_ticks: 90,
            stun_grace_percent: 40,
            base_reboots: 1,
            reachability_margin_percent: 10,
            survey_radius: 200.0,
            hit_share_percent: 40,
            stun_share_percent: 10,
            beam_foul_percent: 150,
            bonus_multiplier: 2,
            broadcast_early_period: 600,
            broadcast_late_period: 100,
        }
    }

    /// Whether an arena broadcast is made on tick `t` (ref-9 §2 [council]):
    /// "For a segment of `N` ticks, let `Q = ceil(3N/4)`. Broadcast at
    /// positive multiples of 600 strictly before `Q`, then at `Q + 100k`
    /// for integers `k ≥ 0`, while the tick is less than `N`."
    pub fn broadcasts_on(&self, t: u32) -> bool {
        let n = u64::from(self.segment_ticks);
        let t64 = u64::from(t);
        if t64 >= n {
            return false;
        }
        // A zero period is refused by `Rules::check`; unchecked, it makes
        // no broadcast rather than being silently read as one tick.
        let q = (3 * n).div_ceil(4);
        if t64 < q {
            let early = u64::from(self.broadcast_early_period);
            t64 > 0 && t64.checked_rem(early) == Some(0)
        } else {
            (t64 - q).checked_rem(u64::from(self.broadcast_late_period)) == Some(0)
        }
    }

    /// The tick on which roster position `k` (counting from 0) deploys.
    pub fn deployment_tick(&self, k: u32) -> u32 {
        k * self.deployment_interval
    }

    /// The last tick on which a full roster can still be deploying: the
    /// deployment tick of position `max_roster_units − 1`. Tick 46 in ref-6.
    pub fn last_deployment_tick(&self) -> u32 {
        self.deployment_tick(self.max_roster_units - 1)
    }

    /// Stun grace for a reboot of `reboot_ticks`: `ceil(0.4 × reboot time)`,
    /// in integer arithmetic so no binary fraction can push it up a tick.
    /// The product is taken in `u64`; a grace too long for a tick saturates,
    /// and the simulator's rules check refuses rules that produce one.
    pub fn stun_grace(&self, reboot_ticks: u32) -> u32 {
        u32::try_from(self.stun_grace_wide(reboot_ticks)).unwrap_or(u32::MAX)
    }

    /// [`Self::stun_grace`] before it is fitted to a tick.
    pub fn stun_grace_wide(&self, reboot_ticks: u32) -> u64 {
        (u64::from(reboot_ticks) * u64::from(self.stun_grace_percent)).div_ceil(100)
    }

    /// IP a unit comes back with after a reboot: `max(1, ceil(full ÷ 2))`.
    pub fn ip_on_reboot(full_ip: u32) -> u32 {
        full_ip.div_ceil(2).max(1)
    }
}

/// The movement model's constants (ref-6 §5).
#[derive(Clone, Debug, PartialEq)]
pub struct MovementParams {
    /// Absolute top speed for any unit, m/tick.
    pub speed_cap: f64,
    /// `vmax = min(speed_cap, speed_factor × T ÷ M)`.
    pub speed_factor: f64,
    /// Acceleration and braking are `vmax ÷ accel_divisor` per tick.
    pub accel_divisor: f64,
    /// Reverse goes down to `−vmax × reverse_fraction`.
    pub reverse_fraction: f64,
    /// Absolute turn-rate cap, rad/tick.
    pub turn_cap: f64,
    /// `turn = min(turn_cap, turn_factor × T ÷ M)`.
    pub turn_factor: f64,
    /// Energy per metre travelled per unit of mass.
    pub energy_per_metre_per_mass: f64,
}

impl MovementParams {
    /// The ref-9 values (unchanged since ref-6).
    pub fn ref9() -> Self {
        Self {
            speed_cap: 4.0,
            speed_factor: 2.0,
            accel_divisor: 15.0,
            reverse_fraction: 0.5,
            turn_cap: 0.30,
            turn_factor: 0.25,
            energy_per_metre_per_mass: 0.004,
        }
    }

    /// Top speed for thrust `t` and mass `m`.
    pub fn top_speed(&self, t: f64, m: f64) -> f64 {
        maths::min(self.speed_cap, self.speed_factor * t / m)
    }

    /// Turn rate for thrust `t` and mass `m`.
    pub fn turn_rate(&self, t: f64, m: f64) -> f64 {
        maths::min(self.turn_cap, self.turn_factor * t / m)
    }

    /// The fastest acceleration any unit can have: `speed_cap ÷ accel_divisor`
    /// (4/15 m/tick per tick in ref-6, used by field validity check 3).
    pub fn max_acceleration(&self) -> f64 {
        self.speed_cap / self.accel_divisor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_broadcast_schedule_is_seven_early_and_fifteen_late() {
        let p = MatchParams::ref9();
        let ticks: Vec<u32> = (0..=p.segment_ticks)
            .filter(|&t| p.broadcasts_on(t))
            .collect();
        let early: Vec<u32> = (1..=7).map(|k| 600 * k).collect();
        let late: Vec<u32> = (0..15).map(|k| 4500 + 100 * k).collect();
        assert_eq!(ticks, [early, late].concat());
        // Q = ceil(3N/4) for an odd length; no broadcast at N.
        let mut odd = p.clone();
        odd.segment_ticks = 1001;
        let ticks: Vec<u32> = (0..=1001).filter(|&t| odd.broadcasts_on(t)).collect();
        assert_eq!(ticks, vec![600, 751, 851, 951]);
        // F10: an unchecked zero period is not read as one tick; it gives
        // no broadcast (and `Rules::check` refuses it).
        let mut zero = p.clone();
        zero.broadcast_early_period = 0;
        zero.broadcast_late_period = 0;
        assert!((0..=6000).all(|t| !zero.broadcasts_on(t)));
    }

    #[test]
    fn deployment_ends_on_tick_46() {
        let p = MatchParams::ref9();
        assert_eq!(p.deployment_tick(0), 0);
        assert_eq!(p.last_deployment_tick(), 46);
    }

    #[test]
    fn stun_grace_is_60_and_36() {
        let p = MatchParams::ref9();
        assert_eq!(p.stun_grace(p.reboot_ticks), 60);
        assert_eq!(p.stun_grace(p.fast_reboot_ticks), 36);
    }

    #[test]
    fn stun_grace_rounds_up_when_it_does_not_divide() {
        // K9: 0.4 × 151 = 60.4, which must become 61, not 60.
        assert_eq!(MatchParams::ref9().stun_grace(151), 61);
    }

    /// A7 (korg:5558): the percentage product is taken in `u64`. Astra's
    /// case: a reboot of 107,374,183 ticks at 40% has 42,949,674 ticks of
    /// grace; a `u32` product overflows (a panic in a debug build, one tick
    /// of grace in a wrapping release build).
    #[test]
    fn stun_grace_does_not_overflow_for_long_reboots() {
        let p = MatchParams::ref9();
        assert_eq!(p.stun_grace(107_374_183), 42_949_674);
        assert_eq!(p.stun_grace(u32::MAX), 1_717_986_918);
    }

    #[test]
    fn reboot_ip_rounds_up_and_is_at_least_one() {
        assert_eq!(MatchParams::ip_on_reboot(1), 1);
        assert_eq!(MatchParams::ip_on_reboot(2), 1);
        assert_eq!(MatchParams::ip_on_reboot(6), 3);
        assert_eq!(MatchParams::ip_on_reboot(9), 5);
    }
}
