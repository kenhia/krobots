//! Skirmish scoring (ruleset v10 §9.2): each unit's unawarded value, its
//! contribution histories and the shares one tick's hits pay out.
//!
//! Everything here is exact. Ruleset v10 §9.2 [council]: "Scoring uses
//! exact fractional quantities. Do not round effective IP removals,
//! contributions, awards, deductions, bonuses or raw totals." A [`Credit`]
//! is a reduced fraction of arbitrary-precision integers, so no legal
//! sequence of contributions can overflow it and equal amounts are equal
//! however they were assembled.
//!
//! A [`Ledger`] belongs to one deployed unit. [`Ledger::resolve`] takes the
//! unit's valid hits on one tick, its IP and life state at the start of the
//! combat phase, and the state change the hits caused, and returns every
//! share it pays, unsigned and attributed to the hit ([`Source`]) that
//! earned it. Whether a share is hostile credit or a deduction is decided by
//! the caller, by comparing the source's team with the target's ("Calculate
//! every share before applying its sign").

use crate::hash::Fnv;
use crate::life::{Change, Life};
use crate::segment::Weapon;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};
use std::collections::{BTreeMap, BTreeSet};

/// An exact amount of score.
pub type Credit = BigRational;

/// A whole number of credits.
pub fn whole(n: i64) -> Credit {
    Credit::from_integer(BigInt::from(n))
}

/// `n / d` credits.
pub fn ratio(n: i64, d: i64) -> Credit {
    Credit::new(BigInt::from(n), BigInt::from(d))
}

/// An amount for display only: rounded to `places` decimal places
/// ("A displayed score may be rounded for presentation only").
pub fn show(c: &Credit, places: u32) -> String {
    let scale = BigInt::from(10u32).pow(places);
    let scaled = (c * Credit::from_integer(scale.clone()))
        .round()
        .to_integer();
    let negative = scaled.is_negative();
    let digits = scaled.abs().to_string();
    let places = places as usize;
    let digits = if digits.len() <= places {
        format!("{}{digits}", "0".repeat(places + 1 - digits.len()))
    } else {
        digits
    };
    let (int, frac) = digits.split_at(digits.len() - places);
    let sign = if negative { "-" } else { "" };
    if places == 0 {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int}.{frac}")
    }
}

/// Hashes an amount canonically: the reduced numerator and denominator.
pub(crate) fn hash_credit(h: &mut Fnv, c: &Credit) {
    for n in [c.numer(), c.denom()] {
        let bytes = n.to_signed_bytes_le();
        h.len(bytes.len());
        h.bytes(&bytes);
    }
}

/// The hit that earned a contribution (ruleset v10 §9.5 [council]: "Retain
/// each scoring contribution's originating shot, firing unit, team, emitter
/// and weapon type"). A shot hits a given unit at most once, so a source is
/// unique among one target's hits on one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Source {
    /// The firing unit's gate, which is its team.
    pub gate: u32,
    /// The firing unit's roster index.
    pub roster_index: usize,
    /// The emitter's number.
    pub emitter: usize,
    /// The tick the shot was launched on.
    pub launch_tick: u32,
    /// Beam or lob.
    pub weapon: Weapon,
}

impl Source {
    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        h.len(self.emitter);
        h.word(u64::from(self.launch_tick));
        h.word(self.weapon as u64);
    }
}

/// What a share pays for (ruleset §9.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Share {
    /// `0.4 × R₀ × q / I₀` for a hit on an active unit.
    Hit,
    /// The `0.1 × R₀` stun bonus, by IP removed in the life.
    Stun,
    /// The finishing half of the disable bonus.
    Finish,
    /// The cumulative half of the disable bonus, by IP removed in every
    /// life.
    Cumulative,
}

impl Share {
    /// Every kind, in order.
    pub const ALL: [Share; 4] = [Share::Hit, Share::Stun, Share::Finish, Share::Cumulative];
}

/// One unsigned share one tick's resolution pays.
#[derive(Clone, Debug, PartialEq)]
pub struct Payout {
    /// The hit it is attributed to.
    pub source: Source,
    /// What it pays for.
    pub share: Share,
    /// How much, never negative.
    pub amount: Credit,
}

/// One tick's resolution against one unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolution {
    /// Each valid hit's effective IP removal `q` (zero for a finishing hit
    /// on a stunned unit), in source order.
    pub removed: Vec<(Source, Credit)>,
    /// Every share paid, in a fixed order: hit shares by source, then stun,
    /// finishing and cumulative shares by source.
    pub payouts: Vec<Payout>,
    /// Value used up with nobody to pay it to: a non-zero pot whose weights
    /// were all zero. Only scripted hits can cause it (they change IP
    /// without a source); in a competitive segment it is always zero, and
    /// a non-zero amount would be an engine inconsistency.
    pub unpaid: Credit,
}

impl Default for Resolution {
    fn default() -> Self {
        Self {
            removed: Vec::new(),
            payouts: Vec::new(),
            unpaid: Credit::zero(),
        }
    }
}

/// The fractions of a life's value hits and stun pay (ref-9 §2: "Hit / stun
/// share of a life's value: 40% / 10%").
#[derive(Clone, Debug, PartialEq)]
pub struct Shares {
    /// Hit share: 2/5.
    pub hit: Credit,
    /// Stun share: 1/10.
    pub stun: Credit,
}

impl Shares {
    /// From whole percentages.
    pub fn percent(hit: u32, stun: u32) -> Self {
        Self {
            hit: ratio(i64::from(hit), 100),
            stun: ratio(i64::from(stun), 100),
        }
    }
}

/// One unit's scoring state (ruleset v10 §9.2 [council]).
#[derive(Clone, Debug, PartialEq)]
pub struct Ledger {
    /// The unawarded value `R` still to be paid out.
    value: Credit,
    /// `R₀`: the value the current active life started with.
    start_value: Credit,
    /// `I₀`: the IP the current active life started with.
    start_ip: u32,
    /// Effective IP removed in the current active life, by source.
    life: BTreeMap<Source, Credit>,
    /// Effective IP removed in every life of the segment, by source.
    total: BTreeMap<Source, Credit>,
}

impl Ledger {
    /// A deployed unit: "Every unit starts each segment with an unawarded
    /// value R equal to its price V", its purchase price (a Trooper's 137,
    /// not its parts' 144).
    pub fn new(price: u32, ip: u32) -> Self {
        let v = whole(i64::from(price));
        Self {
            value: v.clone(),
            start_value: v,
            start_ip: ip,
            life: BTreeMap::new(),
            total: BTreeMap::new(),
        }
    }

    /// The unawarded value left.
    pub fn unawarded(&self) -> &Credit {
        &self.value
    }

    /// Effective IP removed over every life, by source.
    pub fn contributions(&self) -> &BTreeMap<Source, Credit> {
        &self.total
    }

    /// "Reboot begins a new life with the remaining unawarded value and the
    /// actual reboot IP. Clear the current-life contributions and retain
    /// the cumulative contributions."
    pub fn reboot(&mut self, ip: u32) {
        self.start_value = self.value.clone();
        self.start_ip = ip;
        self.life.clear();
    }

    /// Resolves one tick's valid weapon hits on this unit. `ip` and `life`
    /// are the unit's at the start of the combat phase; `hits` are its valid
    /// hits, each with its power; `change` is what they did. Scripted hits
    /// are not passed: they change IP without a source, and a segment with
    /// any is unscored (S12). A share whose weights are all zero (only
    /// possible after scripted hits) is not paid; the value is still used
    /// up.
    pub fn resolve(
        &mut self,
        ip: u32,
        life: Life,
        hits: &[(Source, u32)],
        change: Option<Change>,
        shares: &Shares,
    ) -> Resolution {
        let mut out = Resolution::default();
        let mut hits: Vec<(Source, u32)> = hits.to_vec();
        hits.sort();
        match life {
            Life::Active => {
                if hits.is_empty() {
                    return out;
                }
                // q = p × min(I, P) / P: simultaneous overkill apportioned
                // by power before any credit is worked out.
                let total: u64 = hits.iter().map(|&(_, p)| u64::from(p)).sum();
                let used = u64::from(ip).min(total);
                let r0 = self.start_value.clone();
                let i0 = whole(i64::from(self.start_ip.max(1)));
                let mut tick_weights: BTreeMap<Source, Credit> = BTreeMap::new();
                for &(source, p) in &hits {
                    let q = Credit::new(
                        BigInt::from(u64::from(p) * used),
                        BigInt::from(total.max(1)),
                    );
                    *self.life.entry(source).or_insert_with(Credit::zero) += &q;
                    *self.total.entry(source).or_insert_with(Credit::zero) += &q;
                    *tick_weights.entry(source).or_insert_with(Credit::zero) += &q;
                    let amount = &shares.hit * &r0 * &q / &i0;
                    self.value -= &amount;
                    out.removed.push((source, q));
                    out.payouts.push(Payout {
                        source,
                        share: Share::Hit,
                        amount,
                    });
                }
                match change {
                    Some(Change::Stunned) => {
                        let pot = &shares.stun * &r0;
                        self.value -= &pot;
                        out.unpaid += distribute(&mut out.payouts, &pot, &self.life, Share::Stun);
                    }
                    Some(Change::Disabled { .. }) => {
                        out.unpaid += self.disable(&mut out.payouts, &tick_weights);
                    }
                    _ => {}
                }
            }
            Life::Stunned { .. } => {
                if !matches!(change, Some(Change::Disabled { .. })) || hits.is_empty() {
                    return out;
                }
                // "each distinct team with at least one valid finishing hit
                // receives an equal finishing share"; for statistics only, a
                // team's share is divided equally among its finishing hits.
                let teams: BTreeSet<u32> = hits.iter().map(|(s, _)| s.gate).collect();
                let mut weights: BTreeMap<Source, Credit> = BTreeMap::new();
                for &team in &teams {
                    let mine: Vec<Source> = hits
                        .iter()
                        .filter(|(s, _)| s.gate == team)
                        .map(|(s, _)| *s)
                        .collect();
                    let n = mine.len() as i64;
                    for s in mine {
                        *weights.entry(s).or_insert_with(Credit::zero) += ratio(1, n);
                    }
                }
                for &(source, _) in &hits {
                    out.removed.push((source, Credit::zero()));
                }
                out.unpaid += self.disable(&mut out.payouts, &weights);
            }
            Life::Disabled { .. } => {}
        }
        out
    }

    /// "Let D be all unawarded value then remaining. Distribute D/2 as
    /// finishing credit and D/2 as cumulative contribution credit, then set
    /// the unit's unawarded value to zero."
    /// Returns what could not be paid.
    fn disable(
        &mut self,
        payouts: &mut Vec<Payout>,
        finishing: &BTreeMap<Source, Credit>,
    ) -> Credit {
        let half = &self.value / whole(2);
        let unpaid = distribute(payouts, &half, finishing, Share::Finish)
            + distribute(payouts, &half, &self.total, Share::Cumulative);
        self.value = Credit::zero();
        unpaid
    }

    /// For the hash-coverage tests: the current-life and segment
    /// contribution maps.
    #[cfg(test)]
    pub(crate) fn maps_mut(
        &mut self,
    ) -> (&mut BTreeMap<Source, Credit>, &mut BTreeMap<Source, Credit>) {
        (&mut self.life, &mut self.total)
    }

    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        hash_credit(h, &self.value);
        hash_credit(h, &self.start_value);
        h.word(u64::from(self.start_ip));
        for map in [&self.life, &self.total] {
            h.len(map.len());
            for (s, q) in map {
                s.hash_into(h);
                hash_credit(h, q);
            }
        }
    }
}

/// Pays `pot` out in proportion to `weights`, in source order. Nothing is
/// paid if every weight is zero; then the whole pot is returned as unpaid.
fn distribute(
    payouts: &mut Vec<Payout>,
    pot: &Credit,
    weights: &BTreeMap<Source, Credit>,
    share: Share,
) -> Credit {
    let sum: Credit = weights.values().fold(Credit::zero(), |a, w| a + w);
    if pot.is_zero() {
        return Credit::zero();
    }
    if sum.is_zero() {
        return pot.clone();
    }
    for (source, w) in weights {
        if w.is_zero() {
            continue;
        }
        payouts.push(Payout {
            source: *source,
            share,
            amount: pot * w / &sum,
        });
    }
    Credit::zero()
}

/// The sum of a resolution's payouts to `gate`.
pub fn paid_to(r: &Resolution, gate: u32) -> Credit {
    r.payouts
        .iter()
        .filter(|p| p.source.gate == gate)
        .fold(Credit::zero(), |a, p| a + &p.amount)
}

/// A target unit: its gate and roster index.
pub type Target = (u32, usize);

/// What one shot did to one target over the segment (ruleset v10 §9.5
/// [council]: "Retain each scoring contribution's originating shot, firing
/// unit, team, emitter and weapon type"; checkpoint 2 review F1).
#[derive(Clone, Debug, PartialEq)]
pub struct Contribution {
    /// Effective IP removed, `q` (zero for a finishing hit on a stunned
    /// unit).
    pub removed: Credit,
    /// The exact amount attributed under each share kind, unsigned. Every
    /// kind is present.
    pub shares: BTreeMap<Share, Credit>,
}

impl Default for Contribution {
    fn default() -> Self {
        Self {
            removed: Credit::zero(),
            shares: Share::ALL.iter().map(|&s| (s, Credit::zero())).collect(),
        }
    }
}

impl Contribution {
    /// The sum of its shares.
    pub fn total(&self) -> Credit {
        self.shares.values().fold(Credit::zero(), |a, c| a + c)
    }
}

/// The segment's engine-only scoring record (checkpoint 2 review F1):
/// every valid weapon hit's contribution and every beam foul's deduction,
/// by source and target. Its signed totals reproduce each team's `H`, `F`
/// and `Q` exactly; the bonus `L` is team-only. Available to the result
/// and replay tools, never to a controller or coach (ruleset §6.2).
#[derive(Clone, Debug, PartialEq)]
pub struct ScoringRecord {
    /// Valid weapon hits, by source and target.
    pub contributions: BTreeMap<(Source, Target), Contribution>,
    /// Each offending beam's deduction (the foul multiplier applied), zero
    /// included, by source and the teammate it met.
    pub fouls: BTreeMap<(Source, Target), Credit>,
    /// Value used up with nobody to pay it to (see [`Resolution::unpaid`]).
    pub unpaid: Credit,
}

impl Default for ScoringRecord {
    fn default() -> Self {
        Self {
            contributions: BTreeMap::new(),
            fouls: BTreeMap::new(),
            unpaid: Credit::zero(),
        }
    }
}

impl ScoringRecord {
    /// Adds one target's resolution.
    pub(crate) fn add(&mut self, target: Target, r: &Resolution) {
        for (source, q) in &r.removed {
            self.contributions
                .entry((*source, target))
                .or_default()
                .removed += q;
        }
        for p in &r.payouts {
            *self
                .contributions
                .entry((p.source, target))
                .or_default()
                .shares
                .get_mut(&p.share)
                .expect("every share") += &p.amount;
        }
        self.unpaid += &r.unpaid;
    }

    /// `(H, F, Q)` for `gate` from the record alone: shares to another
    /// team's unit are hostile, shares to its own are friendly deductions,
    /// and fouls are its beams' deductions.
    pub fn totals(&self, gate: u32) -> (Credit, Credit, Credit) {
        let mut h = Credit::zero();
        let mut f = Credit::zero();
        for ((source, target), c) in &self.contributions {
            if source.gate != gate {
                continue;
            }
            if target.0 == gate {
                f += c.total();
            } else {
                h += c.total();
            }
        }
        let q = self
            .fouls
            .iter()
            .filter(|((s, _), _)| s.gate == gate)
            .fold(Credit::zero(), |a, (_, c)| a + c);
        (h, f, q)
    }

    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.len(self.contributions.len());
        for ((source, target), c) in &self.contributions {
            source.hash_into(h);
            h.word(u64::from(target.0));
            h.len(target.1);
            hash_credit(h, &c.removed);
            h.len(c.shares.len());
            for (s, a) in &c.shares {
                h.word(*s as u64);
                hash_credit(h, a);
            }
        }
        h.len(self.fouls.len());
        for ((source, target), c) in &self.fouls {
            source.hash_into(h);
            h.word(u64::from(target.0));
            h.len(target.1);
            hash_credit(h, c);
        }
        hash_credit(h, &self.unpaid);
    }
}

/// One team's score so far (ruleset v10 §9.2 [council]): gross hostile
/// credit `H` by kind, friendly-lob deductions `F`, beam-foul deductions
/// `Q` and the last-team-standing bonus `L`, deductions held as
/// non-negative amounts.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamScore {
    /// The team's gate.
    pub gate: u32,
    /// Hostile credit by kind; `H` is their sum.
    pub hostile: BTreeMap<Share, Credit>,
    /// `F`.
    pub friendly: Credit,
    /// `Q`.
    pub fouls: Credit,
    /// `L`.
    pub bonus: Credit,
}

impl TeamScore {
    /// A team with nothing yet.
    pub fn new(gate: u32) -> Self {
        Self {
            gate,
            hostile: Share::ALL.iter().map(|&s| (s, Credit::zero())).collect(),
            friendly: Credit::zero(),
            fouls: Credit::zero(),
            bonus: Credit::zero(),
        }
    }

    /// `H`, gross hostile credit.
    pub fn gross(&self) -> Credit {
        self.hostile.values().fold(Credit::zero(), |a, c| a + c)
    }

    /// `H − F − Q + L`. Never floored at zero.
    pub fn raw(&self) -> Credit {
        self.gross() - &self.friendly - &self.fouls + &self.bonus
    }

    /// The net score without the bonus: what combat changes.
    pub fn net_of_combat(&self) -> Credit {
        self.gross() - &self.friendly - &self.fouls
    }

    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.gate));
        h.len(self.hostile.len());
        for (s, c) in &self.hostile {
            h.word(*s as u64);
            hash_credit(h, c);
        }
        hash_credit(h, &self.friendly);
        hash_credit(h, &self.fouls);
        hash_credit(h, &self.bonus);
    }
}

/// `min(B, 2 × H)` (ruleset §9.6): the last-team-standing bonus for gross
/// hostile credit `h` and team budget `budget`.
pub fn survivor_bonus(budget: u32, multiplier: u32, h: &Credit) -> Credit {
    let cap = whole(i64::from(budget));
    let earned = h * whole(i64::from(multiplier));
    if earned < cap {
        earned
    } else {
        cap
    }
}

/// `1` as a credit, for callers that need it.
pub fn one() -> Credit {
    Credit::one()
}

/// `0` as a credit, for callers that need it.
pub fn zero() -> Credit {
    Credit::zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(gate: u32, k: usize) -> Source {
        Source {
            gate,
            roster_index: k,
            emitter: 0,
            launch_tick: 0,
            weapon: Weapon::Beam,
        }
    }

    fn sum_to(r: &[Resolution], gate: u32) -> Credit {
        r.iter().fold(Credit::zero(), |a, x| a + paid_to(x, gate))
    }

    fn std_shares() -> Shares {
        Shares::percent(40, 10)
    }

    const ACTIVE: Life = Life::Active;
    const STUNNED: Life = Life::Stunned { since: 0 };

    /// Ruleset §9.2: "A disabled unit always pays out exactly V in total,
    /// however many times it rebooted. Example, V = 100: the first stun has
    /// paid 50; finishing it while down pays the other 50. If it reboots
    /// and later runs out of IP with no reboot left, that life pays 20 for
    /// hits and 30 for the disable."
    #[test]
    fn the_worked_example_in_9_2() {
        let sh = std_shares();
        let a = src(1, 0);
        // A stun and a finish while down: 50 then 50.
        let mut l = Ledger::new(100, 10);
        let stun = l.resolve(10, ACTIVE, &[(a, 10)], Some(Change::Stunned), &sh);
        assert_eq!(paid_to(&stun, 1), whole(50));
        let fin = l.resolve(
            0,
            STUNNED,
            &[(a, 1)],
            Some(Change::Disabled { from_active: false }),
            &sh,
        );
        assert_eq!(paid_to(&fin, 1), whole(50));
        assert!(l.unawarded().is_zero());
        // A stun, a reboot, and a disable from active: 20 for hits, 30 for
        // the disable.
        let mut l = Ledger::new(100, 10);
        l.resolve(10, ACTIVE, &[(a, 10)], Some(Change::Stunned), &sh);
        l.reboot(5);
        let last = l.resolve(
            5,
            ACTIVE,
            &[(a, 5)],
            Some(Change::Disabled { from_active: true }),
            &sh,
        );
        let by = |share| {
            last.payouts
                .iter()
                .filter(|p| p.share == share)
                .fold(Credit::zero(), |acc, p| acc + &p.amount)
        };
        assert_eq!(by(Share::Hit), whole(20));
        assert_eq!(by(Share::Finish) + by(Share::Cumulative), whole(30));
    }

    /// S5's regression: a 100-point unit with 10 IP; A removes 8 on an
    /// earlier tick; B (3) and C (1) hit together. A 8 / 32 / 8, B 1.5 / 6
    /// / 1.5, C 0.5 / 2 / 0.5.
    #[test]
    fn s5_simultaneous_overkill_is_apportioned_by_power() {
        let sh = std_shares();
        let (a, b, c) = (src(1, 0), src(2, 0), src(3, 0));
        let mut l = Ledger::new(100, 10);
        let first = l.resolve(10, ACTIVE, &[(a, 8)], None, &sh);
        let second = l.resolve(2, ACTIVE, &[(b, 3), (c, 1)], Some(Change::Stunned), &sh);
        let removed = |g: u32| {
            [&first, &second]
                .iter()
                .flat_map(|r| r.removed.iter())
                .filter(|(s, _)| s.gate == g)
                .fold(Credit::zero(), |acc, (_, q)| acc + q)
        };
        assert_eq!(removed(1), whole(8));
        assert_eq!(removed(2), ratio(3, 2));
        assert_eq!(removed(3), ratio(1, 2));
        let share = |g: u32, k: Share| {
            [&first, &second]
                .iter()
                .flat_map(|r| r.payouts.iter())
                .filter(|p| p.source.gate == g && p.share == k)
                .fold(Credit::zero(), |acc, p| acc + &p.amount)
        };
        assert_eq!(share(1, Share::Hit), whole(32));
        assert_eq!(share(2, Share::Hit), whole(6));
        assert_eq!(share(3, Share::Hit), whole(2));
        assert_eq!(share(1, Share::Stun), whole(8));
        assert_eq!(share(2, Share::Stun), ratio(3, 2));
        assert_eq!(share(3, Share::Stun), ratio(1, 2));
        assert_eq!(*l.unawarded(), whole(50));
    }

    /// S6's regression: A removes all 10 IP of a 100-point unit; it reboots
    /// with 5; B removes all five, disabling it. A 60, B 40.
    #[test]
    fn s6_the_three_denominators() {
        let sh = std_shares();
        let (a, b) = (src(1, 0), src(2, 0));
        let mut l = Ledger::new(100, 10);
        let r1 = l.resolve(10, ACTIVE, &[(a, 10)], Some(Change::Stunned), &sh);
        l.reboot(5);
        let r2 = l.resolve(
            5,
            ACTIVE,
            &[(b, 5)],
            Some(Change::Disabled { from_active: true }),
            &sh,
        );
        let all = [r1, r2];
        assert_eq!(sum_to(&all, 1), whole(60));
        assert_eq!(sum_to(&all, 2), whole(40));
        let b_parts: Vec<(Share, Credit)> = all[1]
            .payouts
            .iter()
            .filter(|p| p.source.gate == 2)
            .map(|p| (p.share, p.amount.clone()))
            .collect();
        assert_eq!(
            b_parts,
            vec![
                (Share::Hit, whole(20)),
                (Share::Finish, whole(15)),
                (Share::Cumulative, whole(5))
            ]
        );
        assert!(l.unawarded().is_zero());
    }

    /// A stunned finish: each distinct finishing team an equal share, more
    /// shots buying nothing; finishing hits remove no IP.
    #[test]
    fn a_stunned_finish_is_shared_equally_by_team() {
        let sh = std_shares();
        let a = src(1, 0);
        let mut l = Ledger::new(100, 10);
        l.resolve(10, ACTIVE, &[(a, 10)], Some(Change::Stunned), &sh);
        let b1 = src(2, 0);
        let b2 = src(2, 1);
        let c = src(3, 0);
        let r = l.resolve(
            0,
            STUNNED,
            &[(b1, 4), (b2, 4), (c, 1)],
            Some(Change::Disabled { from_active: false }),
            &sh,
        );
        // D = 50: finishing 25, half each to teams 2 and 3; cumulative 25
        // all to A.
        assert_eq!(paid_to(&r, 2), ratio(25, 2));
        assert_eq!(paid_to(&r, 3), ratio(25, 2));
        assert_eq!(paid_to(&r, 1), whole(25));
        // Team 2's half is split between its two hits for statistics.
        let b1_amount: Credit = r
            .payouts
            .iter()
            .filter(|p| p.source == b1)
            .fold(Credit::zero(), |acc, p| acc + &p.amount);
        assert_eq!(b1_amount, ratio(25, 4));
        assert!(r.removed.iter().all(|(_, q)| q.is_zero()));
        assert_eq!(l.contributions().len(), 1);
    }

    /// S7's table, for V = 100 and 10 IP. A hypothetical friendly lob hit
    /// against a copy, the firing team's newly deducted shares, times 1.5.
    #[test]
    fn s7_beam_foul_costs() {
        let sh = std_shares();
        let own = src(1, 9);
        let hostile = src(2, 0);
        let cost = |l: &Ledger, ip: u32, life: Life, reboots: bool, power: u32| -> Credit {
            let mut copy = l.clone();
            let change = match life {
                Life::Active if power >= ip => Some(if reboots {
                    Change::Stunned
                } else {
                    Change::Disabled { from_active: true }
                }),
                Life::Active => None,
                Life::Stunned { .. } => Some(Change::Disabled { from_active: false }),
                Life::Disabled { .. } => None,
            };
            let r = copy.resolve(ip, life, &[(own, power)], change, &sh);
            paid_to(&r, 1) * ratio(3, 2)
        };
        let fresh = Ledger::new(100, 10);
        assert_eq!(cost(&fresh, 10, ACTIVE, true, 2), whole(12));
        let mut worn = Ledger::new(100, 10);
        worn.resolve(10, ACTIVE, &[(hostile, 8)], None, &sh);
        assert_eq!(cost(&worn, 2, ACTIVE, true, 2), whole(15));
        let mut down = Ledger::new(100, 10);
        down.resolve(10, ACTIVE, &[(hostile, 10)], Some(Change::Stunned), &sh);
        assert_eq!(cost(&down, 0, STUNNED, true, 3), ratio(75, 2));
        let mut shared = Ledger::new(100, 10);
        shared.resolve(10, ACTIVE, &[(src(1, 3), 4)], None, &sh);
        shared.resolve(6, ACTIVE, &[(hostile, 6)], Some(Change::Stunned), &sh);
        assert_eq!(cost(&shared, 0, STUNNED, true, 3), ratio(105, 2));
    }

    /// Exactness: thirds assembled in different orders are equal, and the
    /// unsigned shares of a disabled unit total its price.
    #[test]
    fn equal_scores_from_different_orders_are_equal() {
        let sh = std_shares();
        let (a, b, c) = (src(1, 0), src(2, 0), src(3, 0));
        let mut l = Ledger::new(137, 6);
        let r = l.resolve(
            6,
            ACTIVE,
            &[(a, 3), (b, 3), (c, 3)],
            Some(Change::Disabled { from_active: true }),
            &sh,
        );
        let total = r
            .payouts
            .iter()
            .fold(Credit::zero(), |acc, p| acc + &p.amount);
        assert_eq!(total, whole(137));
        assert_eq!(paid_to(&r, 1), paid_to(&r, 2));
        let mut reversed = Ledger::new(137, 6);
        let r2 = reversed.resolve(
            6,
            ACTIVE,
            &[(c, 3), (b, 3), (a, 3)],
            Some(Change::Disabled { from_active: true }),
            &sh,
        );
        assert_eq!(r, r2);
        assert_eq!(ratio(1, 3) + ratio(1, 3) + ratio(1, 3), whole(1));
    }

    #[test]
    fn the_bonus_is_capped_by_the_budget() {
        assert_eq!(survivor_bonus(1000, 2, &whole(300)), whole(600));
        assert_eq!(survivor_bonus(1000, 2, &whole(500)), whole(1000));
        assert_eq!(survivor_bonus(1000, 2, &whole(900)), whole(1000));
        assert_eq!(survivor_bonus(1000, 2, &Credit::zero()), Credit::zero());
    }

    #[test]
    fn display_rounds_only_for_presentation() {
        assert_eq!(show(&ratio(25, 2), 2), "12.50");
        assert_eq!(show(&ratio(-1, 3), 3), "-0.333");
        assert_eq!(show(&ratio(2, 3), 2), "0.67");
        assert_eq!(show(&whole(40), 0), "40");
    }
}
