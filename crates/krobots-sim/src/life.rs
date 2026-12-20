//! A unit's life cycle: integrity, stun, grace, reboot and disable
//! (ruleset v9 §4; ref-8 §2 and §4.7).
//!
//! [`Vitals`] is the whole of it for one unit, as a small state machine the
//! tick drives at two points:
//!
//! - **step 1** ([`Vitals::start_of_tick`]): a stunned unit whose reboot is
//!   due becomes active again;
//! - **step 6** ([`Vitals::apply_hits`]): every hit that landed on the unit
//!   this tick is applied together, against its state at the start of the
//!   combat phase.
//!
//! What the rules say, and where this module puts it:
//!
//! - "A hit removes IP equal to the weapon's power. At 0 IP the unit is
//!   stunned" (§4) — [`Vitals::apply_hits`] on an active unit.
//! - "A hit on a stunned unit disables it for the rest of the segment. So
//!   does reaching 0 IP with no reboots left; that unit is never stunned, it
//!   goes straight to disabled" (§4 [Ken]) — the same, with
//!   [`Change::Disabled`] saying which.
//! - "If a unit is stunned on tick S with reboot duration D, no hit can
//!   disable it before tick `S + ceil(0.4 × D)`" and "It becomes active at
//!   the start of tick `S + D` with `max(1, ceil(full IP ÷ 2))` IP" (§4
//!   [council]) — [`Vitals::first_finishing_tick`],
//!   [`Vitals::returns_on`].
//! - "All hits on a unit that was active at the start of a tick's combat
//!   phase resolve against its active life. Excess hits in that same tick
//!   cannot finish it." (§4) — all of one tick's hits are applied in one
//!   call.
//! - "A successful roll or a lob blast during grace produces no valid hit,
//!   IP change, credit or hit report and does not restart either timer."
//!   (§4 v9 [council]) — such hits come back not valid and change nothing.
//! - A protected unit "cannot be tagged" (§2) — every hit on it is not
//!   valid.
//!
//! Movement's `halt` (speed zero on entering stun or disable) and the
//! controller and sensing consequences are applied by the segment.

use crate::config::MatchParams;
use crate::hash::Fnv;
use crate::sensing::UnitState;
use crate::unit::UnitSpec;

/// Where a deployed unit is in its life cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    /// Active, protected or not (protection is a flag kept beside this).
    Active,
    /// Stunned on tick `since`.
    Stunned {
        /// The tick it was stunned on (`S`).
        since: u32,
    },
    /// Disabled on tick `since`, for the rest of the segment.
    Disabled {
        /// The tick it was disabled on.
        since: u32,
    },
}

/// A change of state one step made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// An active unit reached 0 IP with a reboot left.
    Stunned,
    /// The unit was disabled. `from_active` is true when an active unit
    /// reached 0 IP with no reboot left (ruleset §4 [Ken]: "that unit is
    /// never stunned, it goes straight to disabled, and it pays the disable
    /// bonus"), false when a stunned unit took a valid hit after grace.
    Disabled {
        /// Straight from active, never stunned.
        from_active: bool,
    },
    /// A stunned unit completed its reboot.
    Rebooted,
}

/// What one tick's hits did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HitResult {
    /// One flag per hit, in the order given: whether it was a valid hit.
    /// Every hit on an active unprotected unit is valid, excess ones
    /// included; every hit after grace on a stunned unit is valid ("All
    /// simultaneous valid finishing hits are retained for scoring and
    /// reporting", §4 v9 [council]).
    pub valid: Vec<bool>,
    /// The change of state, if any.
    pub change: Option<Change>,
}

/// One unit's integrity, life state and remaining reboots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vitals {
    life: Life,
    ip: u32,
    reboots_left: u32,
}

impl Vitals {
    /// A freshly deployed unit: active, full IP, every reboot it was built
    /// with (one from the standard package plus one per R1, ref-8 §4.7).
    pub fn new(spec: &UnitSpec) -> Self {
        Self {
            life: Life::Active,
            ip: spec.ip,
            reboots_left: spec.reboots,
        }
    }

    /// The life state.
    pub fn life(&self) -> Life {
        self.life
    }

    /// Current IP (0 while stunned or disabled).
    pub fn ip(&self) -> u32 {
        self.ip
    }

    /// Reboots not yet used.
    pub fn reboots_left(&self) -> u32 {
        self.reboots_left
    }

    /// Whether the unit is active.
    pub fn is_active(&self) -> bool {
        self.life == Life::Active
    }

    /// Whether the unit is disabled.
    pub fn is_disabled(&self) -> bool {
        matches!(self.life, Life::Disabled { .. })
    }

    /// What an observer sees (ruleset §4 [Ken]: active, stunned or
    /// disabled, and whether an active unit is protected; never IP, reboots
    /// or the reboot timer).
    pub fn observed(&self, protected: bool) -> UnitState {
        match self.life {
            Life::Active => UnitState::Active { protected },
            Life::Stunned { .. } => UnitState::Stunned,
            Life::Disabled { .. } => UnitState::Disabled,
        }
    }

    /// For a stunned unit, the first tick a hit can disable it:
    /// `S + ceil(0.4 × D)` (ruleset §4 [council]).
    pub fn first_finishing_tick(&self, spec: &UnitSpec) -> Option<u32> {
        match self.life {
            Life::Stunned { since } => Some(since.saturating_add(spec.stun_grace_ticks)),
            _ => None,
        }
    }

    /// For a stunned unit, the tick it reboots on, in step 1: `S + D`.
    pub fn returns_on(&self, spec: &UnitSpec) -> Option<u32> {
        match self.life {
            Life::Stunned { since } => Some(since.saturating_add(spec.reboot_ticks)),
            _ => None,
        }
    }

    /// Step 1 of `tick`: completes a due reboot. Ruleset §4 v9 [council]: "A
    /// reboot consumes one remaining reboot and begins a new active life.
    /// [...] It returns with the specified reboot IP and zero speed. It
    /// receives no deployment protection." Everything else the unit keeps
    /// is kept by the segment, which owns it.
    pub fn start_of_tick(&mut self, tick: u32, spec: &UnitSpec) -> Option<Change> {
        if self.returns_on(spec).is_some_and(|t| tick >= t) {
            debug_assert!(self.reboots_left > 0, "stunned only with a reboot left");
            self.reboots_left -= 1;
            self.ip = MatchParams::ip_on_reboot(spec.ip);
            self.life = Life::Active;
            return Some(Change::Rebooted);
        }
        None
    }

    /// Step 6 of `tick`: applies every hit that landed on this unit this
    /// tick, each given by its power, together. `protected` is the unit's
    /// protection after this tick's movement.
    pub fn apply_hits(
        &mut self,
        tick: u32,
        powers: &[u32],
        protected: bool,
        spec: &UnitSpec,
    ) -> HitResult {
        let none = |n: usize| HitResult {
            valid: vec![false; n],
            change: None,
        };
        if powers.is_empty() {
            return none(0);
        }
        match self.life {
            Life::Active if protected => none(powers.len()),
            Life::Active => {
                let total = powers.iter().fold(0u32, |a, &p| a.saturating_add(p));
                self.ip = self.ip.saturating_sub(total);
                let change = if self.ip > 0 {
                    None
                } else if self.reboots_left > 0 {
                    self.life = Life::Stunned { since: tick };
                    Some(Change::Stunned)
                } else {
                    self.life = Life::Disabled { since: tick };
                    Some(Change::Disabled { from_active: true })
                };
                HitResult {
                    valid: vec![true; powers.len()],
                    change,
                }
            }
            Life::Stunned { since } => {
                if tick < since.saturating_add(spec.stun_grace_ticks) {
                    return none(powers.len());
                }
                self.life = Life::Disabled { since: tick };
                HitResult {
                    valid: vec![true; powers.len()],
                    change: Some(Change::Disabled { from_active: false }),
                }
            }
            Life::Disabled { .. } => none(powers.len()),
        }
    }

    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        match self.life {
            Life::Active => {
                h.word(0);
                h.word(0);
            }
            Life::Stunned { since } => {
                h.word(1);
                h.word(u64::from(since));
            }
            Life::Disabled { since } => {
                h.word(2);
                h.word(u64::from(since));
            }
        }
        h.word(u64::from(self.ip));
        h.word(u64::from(self.reboots_left));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{Chassis, ComponentId};
    use crate::reference;
    use crate::unit::{CustomDesign, Part, Rules};

    fn trooper() -> UnitSpec {
        Rules::ref9().build_trooper()
    }

    /// An M chassis with a plate (6 IP) and the given recovery parts.
    fn with_recovery(parts: &[ComponentId]) -> UnitSpec {
        let mut list = vec![
            Part::new(ComponentId::D1),
            Part::new(ComponentId::P1),
            Part::new(ComponentId::Plate),
        ];
        list.extend(parts.iter().map(|&id| Part::new(id)));
        Rules::ref9()
            .build_custom(&CustomDesign::new("test", Chassis::M, list))
            .unwrap()
    }

    /// Stuns an active unit on tick `s` with one hit of its full IP.
    fn stunned_on(spec: &UnitSpec, s: u32) -> Vitals {
        let mut v = Vitals::new(spec);
        let r = v.apply_hits(s, &[spec.ip], false, spec);
        assert_eq!(r.change, Some(Change::Stunned));
        v
    }

    /// Ruleset §4: "A unit has integrity points (IP): chassis base plus
    /// armor." and "A hit removes IP equal to the weapon's power."
    #[test]
    fn a_hit_removes_ip_equal_to_its_power() {
        let heavy = Rules::ref9().build(&reference::heavy()).unwrap();
        assert_eq!(heavy.ip, 9); // L 7 + plate 2 (ref-8 §9.2)
        let mut v = Vitals::new(&heavy);
        let r = v.apply_hits(70, &[3], false, &heavy);
        assert_eq!((v.ip(), r.valid, r.change), (6, vec![true], None));
        let r = v.apply_hits(71, &[2, 1], false, &heavy);
        assert_eq!((v.ip(), r.valid, r.change), (3, vec![true, true], None));
        assert!(v.is_active());
    }

    /// Ruleset §4 [Ken]: "At 0 IP the unit is stunned: it cannot move, fire
    /// or sense." A hit bigger than the remaining IP also stuns: IP does not
    /// go below zero.
    #[test]
    fn at_zero_ip_a_unit_with_a_reboot_is_stunned() {
        let t = trooper();
        assert_eq!((t.ip, t.reboots), (6, 1)); // M 4 + plate 2 (ref-8 §8.2)
        let mut v = Vitals::new(&t);
        let r = v.apply_hits(100, &[3, 3], false, &t);
        assert_eq!(r.change, Some(Change::Stunned));
        assert_eq!(r.valid, vec![true, true]);
        assert_eq!((v.life(), v.ip()), (Life::Stunned { since: 100 }, 0));
        assert_eq!(v.observed(false), UnitState::Stunned);
    }

    /// Ruleset §4: "All hits on a unit that was active at the start of a
    /// tick's combat phase resolve against its active life. Excess hits in
    /// that same tick cannot finish it." Ten hits of power 3 on a 6 IP
    /// Trooper on one tick stun it and no more, and every one is valid.
    #[test]
    fn excess_hits_in_the_stunning_tick_cannot_finish_it() {
        let t = trooper();
        let mut v = Vitals::new(&t);
        let r = v.apply_hits(100, &[3; 10], false, &t);
        assert_eq!(r.change, Some(Change::Stunned));
        assert_eq!(r.valid, vec![true; 10]);
        assert_eq!(v.life(), Life::Stunned { since: 100 });
    }

    /// Ruleset §4 [Ken]: "A hit on a stunned unit disables it for the rest
    /// of the segment. So does reaching 0 IP with no reboots left; that
    /// unit is never stunned, it goes straight to disabled, and it pays the
    /// disable bonus."
    #[test]
    fn zero_ip_with_no_reboot_left_goes_straight_to_disabled() {
        let t = trooper();
        let mut v = stunned_on(&t, 100);
        assert_eq!(v.start_of_tick(250, &t), Some(Change::Rebooted));
        assert_eq!(v.reboots_left(), 0);
        assert_eq!(v.ip(), 3);
        let r = v.apply_hits(300, &[3], false, &t);
        assert_eq!(r.change, Some(Change::Disabled { from_active: true }));
        assert_eq!(v.life(), Life::Disabled { since: 300 });
        assert_eq!(v.observed(false), UnitState::Disabled);
        // Disabled for the rest of the segment: nothing brings it back,
        // and nothing more is a valid hit.
        for tick in [301, 450, 5999] {
            assert_eq!(v.start_of_tick(tick, &t), None);
            let r = v.apply_hits(tick, &[1], false, &t);
            assert_eq!((r.valid, r.change), (vec![false], None));
        }
    }

    /// The grace table from korg:5549 (Astra, `ken-rulings-confirm-astra.md`
    /// R1): "For a stun on tick 100: ordinary recovery, first finishing
    /// tick 160, last 249, reboot 250; fast boot (R2), 136, 189, 190."
    #[test]
    fn the_grace_table_for_a_stun_on_tick_100() {
        let ordinary = trooper();
        let fast = with_recovery(&[ComponentId::R2]);
        assert_eq!((fast.reboot_ticks, fast.stun_grace_ticks), (90, 36));
        for (spec, first, last, reboot) in [(&ordinary, 160, 249, 250), (&fast, 136, 189, 190)] {
            let v = stunned_on(spec, 100);
            assert_eq!(v.first_finishing_tick(spec), Some(first));
            assert_eq!(v.returns_on(spec), Some(reboot));
            // A hit on the tick before the first finishing tick is no valid
            // hit and changes nothing.
            let mut a = v;
            let r = a.apply_hits(first - 1, &[1], false, spec);
            assert_eq!((r.valid, r.change, a), (vec![false], None, v));
            // On the first and on the last finishing tick it disables.
            for tick in [first, last] {
                let mut b = v;
                let r = b.apply_hits(tick, &[1], false, spec);
                assert_eq!(r.change, Some(Change::Disabled { from_active: false }));
                assert_eq!(b.life(), Life::Disabled { since: tick });
            }
            // Untouched, it reboots in step 1 of the reboot tick, not the
            // tick before.
            let mut c = v;
            assert_eq!(c.start_of_tick(reboot - 1, spec), None);
            assert_eq!(c.start_of_tick(reboot, spec), Some(Change::Rebooted));
            // "There is no post-reboot immunity": a hit on the reboot tick
            // is an ordinary hit on an active unit.
            let r = c.apply_hits(reboot, &[1], false, spec);
            assert_eq!((r.valid, r.change), (vec![true], None));
            assert_eq!(c.ip(), MatchParams::ip_on_reboot(spec.ip) - 1);
        }
    }

    /// Ruleset §4 v9 [council]: "A successful roll or a lob blast during
    /// grace produces no valid hit, IP change, credit or hit report and
    /// does not restart either timer." Hits on every tick of grace leave
    /// the stun, its grace and its return exactly as they were.
    #[test]
    fn hits_during_grace_change_nothing_and_restart_no_timer() {
        let t = trooper();
        let v = stunned_on(&t, 100);
        let mut w = v;
        for tick in 100..160 {
            let r = w.apply_hits(tick, &[3, 3], false, &t);
            assert_eq!((r.valid, r.change), (vec![false, false], None), "{tick}");
        }
        assert_eq!(w, v);
        assert_eq!(w.first_finishing_tick(&t), Some(160));
        assert_eq!(w.returns_on(&t), Some(250));
    }

    /// Ruleset §4 v9 [council]: "Once grace ends, any valid hit disables the
    /// still-stunned unit. All simultaneous valid finishing hits are
    /// retained for scoring and reporting."
    #[test]
    fn simultaneous_finishing_hits_are_all_valid() {
        let t = trooper();
        let mut v = stunned_on(&t, 100);
        let r = v.apply_hits(200, &[1, 2, 3], false, &t);
        assert_eq!(r.valid, vec![true, true, true]);
        assert_eq!(r.change, Some(Change::Disabled { from_active: false }));
    }

    /// Ruleset §4: "If it has a reboot left, a stunned unit comes back
    /// after its reboot time with half its IP." ref-8 §2: "IP on reboot |
    /// `max(1, ceil(full IP ÷ 2))`". Ruleset §4 v9 [council]: "A reboot
    /// consumes one remaining reboot".
    #[test]
    fn a_reboot_returns_half_the_full_ip_and_consumes_a_reboot() {
        for (spec, back) in [
            (Rules::ref9().build_scout(), 1), // 1 IP: max(1, 1)
            (trooper(), 3),                   // 6 IP
            (Rules::ref9().build(&reference::heavy()).unwrap(), 5), // 9 IP
        ] {
            let mut v = stunned_on(&spec, 10);
            assert_eq!(v.start_of_tick(160, &spec), Some(Change::Rebooted));
            assert_eq!(
                (v.life(), v.ip(), v.reboots_left()),
                (Life::Active, back, 0)
            );
        }
    }

    /// ref-8 §4.7: "Every unit has one reboot from the standard package.
    /// Two R1 make three, which is the most a unit can have." A unit with
    /// two R1 is stunned three times and disabled at the fourth zero.
    #[test]
    fn two_spare_boots_give_three_reboots() {
        let spec = with_recovery(&[ComponentId::R1, ComponentId::R1]);
        assert_eq!((spec.reboots, spec.ip), (3, 6));
        let mut v = Vitals::new(&spec);
        let mut tick = 100;
        for left in [2, 1, 0] {
            let r = v.apply_hits(tick, &[v.ip()], false, &spec);
            assert_eq!(r.change, Some(Change::Stunned));
            tick += spec.reboot_ticks;
            assert_eq!(v.start_of_tick(tick, &spec), Some(Change::Rebooted));
            assert_eq!((v.reboots_left(), v.ip()), (left, 3));
            tick += 1;
        }
        let r = v.apply_hits(tick, &[3], false, &spec);
        assert_eq!(r.change, Some(Change::Disabled { from_active: true }));
    }

    /// Ruleset §2: a protected unit "cannot be tagged". ref-8 §2.1 repeats
    /// it. No hit on a protected unit is valid, and its IP is untouched.
    #[test]
    fn a_protected_unit_cannot_be_tagged() {
        let t = trooper();
        let mut v = Vitals::new(&t);
        let r = v.apply_hits(5, &[3, 3], true, &t);
        assert_eq!((r.valid, r.change), (vec![false, false], None));
        assert_eq!(v, Vitals::new(&t));
        assert_eq!(v.observed(true), UnitState::Active { protected: true });
    }

    /// Ruleset §4 [Ken]: "Remaining IP, reboots and the reboot timer are not
    /// visible." What an observer is given depends on the life state and
    /// the protected flag alone.
    #[test]
    fn an_observation_shows_state_and_nothing_of_ip_or_timers() {
        let t = trooper();
        let fresh = Vitals::new(&t);
        let mut hurt = fresh;
        hurt.apply_hits(70, &[3], false, &t);
        assert_eq!(fresh.observed(false), hurt.observed(false));
        let early = stunned_on(&t, 100);
        let late = stunned_on(&t, 200);
        assert_eq!(early.observed(false), late.observed(false));
    }

    /// No hits, no change: an empty tick is not a tick of grace or of
    /// anything else.
    #[test]
    fn no_hits_change_nothing() {
        let t = trooper();
        let mut v = Vitals::new(&t);
        let r = v.apply_hits(5, &[], false, &t);
        assert_eq!((r.valid, r.change, v), (vec![], None, Vitals::new(&t)));
    }
}
