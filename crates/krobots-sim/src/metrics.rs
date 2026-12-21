//! What a segment records for the box score (ruleset v10 §9.5 and ref-9
//! §9.6): collected by the engine, never shown to a controller or coach,
//! and covered by the state hash.
//!
//! Collecting is in scope here; presenting is the box-score sprint's.

use crate::catalogue::SizeClass;
use crate::hash::Fnv;
use crate::scoring::{hash_credit, Credit, Source};
use crate::segment::{Refusal, Weapon};
use num_traits::Zero;
use std::collections::BTreeMap;

/// How a beam ended, for statistics (ref-9 §9.6 [council]): "distinguish
/// obstacle or closed-pad termination, field-edge termination, an
/// unresolved footprint tie, friendly interception, enemy accuracy miss,
/// successful but grace-invalid contact, valid hit and expiry at maximum
/// range."
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BeamTally {
    /// Met an obstacle or a closed pad.
    pub obstacle: u64,
    /// Met the field edge.
    pub edge: u64,
    /// Footprints tied at the contact.
    pub tie: u64,
    /// Met a teammate: a beam foul.
    pub foul: u64,
    /// Met an enemy and missed the accuracy roll.
    pub miss: u64,
    /// Met an enemy, hit, and the hit was not valid (stun grace).
    pub invalid: u64,
    /// A valid hit.
    pub valid: u64,
    /// Met nothing within range.
    pub expired: u64,
}

impl BeamTally {
    /// "Report blocked beams as obstacle or closed-pad terminations,
    /// friendly interceptions and unresolved footprint ties."
    pub fn blocked(&self) -> u64 {
        self.obstacle + self.foul + self.tie
    }

    fn hash_into(&self, h: &mut Fnv) {
        for n in [
            self.obstacle,
            self.edge,
            self.tie,
            self.foul,
            self.miss,
            self.invalid,
            self.valid,
            self.expired,
        ] {
            h.word(n);
        }
    }
}

/// Where an accepted lob was aimed, against the team's ordinary picture on
/// the launch tick (ref-9 §9.6 [council]): a current observation of a
/// non-disabled enemy within one blast radius of the aim point, only a
/// stale one, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AimContact {
    /// A current observation of a non-disabled enemy within the blast.
    Current,
    /// No current one, but a stale observation within the blast.
    StaleOnly,
    /// No such observation: "no current contact at aim".
    None,
}

/// An accepted lob's optional targeting annotation, looked up in the
/// firing team's step-2 picture for the launch tick (ref-10 §9.6, T20
/// [council]): "Record whether the contact exists, whether its last
/// observation was this tick and whether its last observed velocity was
/// zero. An absent or unknown identity supplies no declared targeting
/// basis. Record an unknown supplied identity separately from an omitted
/// annotation." Instrumentation only: it changes nothing in play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Annotation {
    /// The request carried none.
    Omitted,
    /// It named a contact the team's picture does not hold.
    Unknown(krobots_api::sensing::ContactId),
    /// It named a contact in the team's picture.
    Known {
        /// The contact.
        contact: krobots_api::sensing::ContactId,
        /// Its last observation was on the launch tick.
        current: bool,
        /// Its last observed velocity was exactly zero.
        still: bool,
    },
}

/// What an accepted lob's aim neighbourhood held in the team's step-2
/// picture (ref-9 §9.6 [council]): "Independently record whether the same
/// neighbourhood contains at least one non-disabled enemy contact last
/// observed before the launch tick. A launch may have both a current
/// contact and a stale contact at aim."
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AimRecord {
    /// A current observation of a non-disabled enemy within one blast
    /// radius of the aim point.
    pub current: bool,
    /// A non-disabled enemy contact last observed before the launch tick,
    /// within the same radius.
    pub stale: bool,
}

impl AimRecord {
    /// The three-way class: "Count it as stale-only when the latter is
    /// present and the former is absent."
    pub fn class(&self) -> AimContact {
        match (self.current, self.stale) {
            (true, _) => AimContact::Current,
            (false, true) => AimContact::StaleOnly,
            (false, false) => AimContact::None,
        }
    }
}

/// The initial blind-fire statistic (ref-9 §9.6 [council]): lobs with no
/// current contact at aim, and what they earned.
#[derive(Clone, Debug, PartialEq)]
pub struct BlindTally {
    /// Accepted lobs with a current contact at aim.
    pub current: u64,
    /// Accepted lobs with only a stale contact at aim.
    pub stale_only: u64,
    /// Accepted lobs with no current contact at aim (stale-only included).
    pub launches: u64,
    /// Accepted lobs with a stale contact at aim, whether or not a current
    /// one was there too.
    pub with_stale: u64,
    /// Their valid hits on enemy units.
    pub valid_hostile_hits: u64,
    /// Their hostile credit.
    pub hostile_credit: Credit,
    /// Their friendly-lob deductions.
    pub friendly_deductions: Credit,
}

impl Default for BlindTally {
    fn default() -> Self {
        Self {
            current: 0,
            stale_only: 0,
            launches: 0,
            with_stale: 0,
            valid_hostile_hits: 0,
            hostile_credit: Credit::zero(),
            friendly_deductions: Credit::zero(),
        }
    }
}

impl BlindTally {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(self.current);
        h.word(self.stale_only);
        h.word(self.launches);
        h.word(self.with_stale);
        h.word(self.valid_hostile_hits);
        hash_credit(h, &self.hostile_credit);
        hash_credit(h, &self.friendly_deductions);
    }
}

/// Credit attributed to one firing unit, or to one weapon type of a team
/// (ruleset v10 §9.5 [council]).
#[derive(Clone, Debug, PartialEq)]
pub struct CreditTally {
    /// Hostile hit, stun and disable shares.
    pub hostile: Credit,
    /// Friendly-lob deductions.
    pub friendly: Credit,
    /// Beam-foul deductions.
    pub fouls: Credit,
}

impl Default for CreditTally {
    fn default() -> Self {
        Self {
            hostile: Credit::zero(),
            friendly: Credit::zero(),
            fouls: Credit::zero(),
        }
    }
}

impl CreditTally {
    fn hash_into(&self, h: &mut Fnv) {
        hash_credit(h, &self.hostile);
        hash_credit(h, &self.friendly);
        hash_credit(h, &self.fouls);
    }
}

/// One team's counts (ruleset v10 §9.5 [council]): "Count firing
/// requests, refusals by reason, accepted shots, blocked beams, accuracy
/// misses, beam fouls, grace-invalid hits, valid hits, effective IP
/// removed, hostile credit and deductions separately. Count shots by launch
/// and hits by target."
#[derive(Clone, Debug, PartialEq)]
pub struct TeamTally {
    /// Firing requests its controllers issued.
    pub requests: u64,
    /// Refusals, by reason.
    pub refusals: BTreeMap<Refusal, u64>,
    /// Beams fired, by how they ended.
    pub beams: BeamTally,
    /// Lobs launched.
    pub lobs_launched: u64,
    /// Lobs landed within the segment.
    pub lobs_landed: u64,
    /// Lobs that landed with at least one valid hit.
    pub lobs_with_valid_hit: u64,
    /// Valid lob hits it landed (victims; one lob may earn several).
    pub lob_valid_hits: u64,
    /// Lob hits it landed that were not valid: hits on stunned units inside
    /// grace. A protected unit inside a blast generates no hit record and
    /// contributes nothing here (ref-9 §4.6).
    pub lob_invalid_hits: u64,
    /// Valid hits it landed on enemy units (hostile tags).
    pub hostile_hits: u64,
    /// Valid lob hits it landed on its own units.
    pub friendly_hits: u64,
    /// Valid weapon hits its units received, by target.
    pub hits_received: u64,
    /// Effective IP its hits removed, friendly included.
    pub ip_removed: Credit,
    /// Credit by the weapon that earned it.
    pub by_weapon: BTreeMap<Weapon, CreditTally>,
    /// The tick of its first ordinary observation of an enemy unit.
    pub first_contact: Option<u32>,
    /// First and last ticks it tagged an enemy.
    pub tags_inflicted: Option<(u32, u32)>,
    /// First and last ticks an enemy tagged it.
    pub tags_received: Option<(u32, u32)>,
    /// The tick it left contention.
    pub eliminated_on: Option<u32>,
    /// Blind fire.
    pub blind: BlindTally,
}

impl Default for TeamTally {
    fn default() -> Self {
        Self {
            requests: 0,
            refusals: BTreeMap::new(),
            beams: BeamTally::default(),
            lobs_launched: 0,
            lobs_landed: 0,
            lobs_with_valid_hit: 0,
            lob_valid_hits: 0,
            lob_invalid_hits: 0,
            hostile_hits: 0,
            friendly_hits: 0,
            hits_received: 0,
            ip_removed: Credit::zero(),
            by_weapon: BTreeMap::new(),
            first_contact: None,
            tags_inflicted: None,
            tags_received: None,
            eliminated_on: None,
            blind: BlindTally::default(),
        }
    }
}

fn hash_opt(h: &mut Fnv, t: Option<u32>) {
    match t {
        None => h.word(0),
        Some(t) => {
            h.word(1);
            h.word(u64::from(t));
        }
    }
}

fn hash_span(h: &mut Fnv, s: Option<(u32, u32)>) {
    hash_opt(h, s.map(|x| x.0));
    hash_opt(h, s.map(|x| x.1));
}

/// Widens a first-and-last span to include `t`.
pub(crate) fn mark(span: &mut Option<(u32, u32)>, t: u32) {
    *span = Some(match *span {
        None => (t, t),
        Some((a, b)) => (a.min(t), b.max(t)),
    });
}

impl TeamTally {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(self.requests);
        h.len(self.refusals.len());
        for (r, n) in &self.refusals {
            h.word(*r as u64);
            h.word(*n);
        }
        self.beams.hash_into(h);
        for n in [
            self.lobs_launched,
            self.lobs_landed,
            self.lobs_with_valid_hit,
            self.lob_valid_hits,
            self.lob_invalid_hits,
            self.hostile_hits,
            self.friendly_hits,
            self.hits_received,
        ] {
            h.word(n);
        }
        hash_credit(h, &self.ip_removed);
        h.len(self.by_weapon.len());
        for (w, c) in &self.by_weapon {
            h.word(*w as u64);
            c.hash_into(h);
        }
        hash_opt(h, self.first_contact);
        hash_span(h, self.tags_inflicted);
        hash_span(h, self.tags_received);
        hash_opt(h, self.eliminated_on);
        self.blind.hash_into(h);
    }
}

/// One unit's line (ruleset §9.5: "per-unit and per-team lines"; korg
/// 5553: "collected per team and per unit"). Every roster position has one
/// from the start, whether or not it ever deploys or does anything. Each
/// count is the unit's share of the team count of the same name, so the
/// lines of a team add up to its [`TeamTally`].
#[derive(Clone, Debug, PartialEq)]
pub struct UnitTally {
    /// The tick it first observed an enemy unit itself.
    pub first_contact: Option<u32>,
    /// Firing requests its controller issued.
    pub requests: u64,
    /// Refusals, by reason.
    pub refusals: BTreeMap<Refusal, u64>,
    /// Beams it fired, by how they ended (fouls included).
    pub beams: BeamTally,
    /// Lobs it launched.
    pub lobs_launched: u64,
    /// Valid lob hits it landed.
    pub lob_valid_hits: u64,
    /// Its lob hits on stunned units inside grace.
    pub lob_invalid_hits: u64,
    /// Valid hits it landed, beam and lob.
    pub valid_hits: u64,
    /// Valid hits it landed on enemy units.
    pub hostile_hits: u64,
    /// Valid lob hits it landed on its own team's units.
    pub friendly_hits: u64,
    /// Valid hits it received.
    pub hits_received: u64,
    /// Effective IP its hits removed, friendly included.
    pub ip_removed: Credit,
    /// Credit attributed to its shots.
    pub credit: CreditTally,
    /// First and last ticks it tagged an enemy.
    pub tags_inflicted: Option<(u32, u32)>,
    /// First and last ticks an enemy tagged it.
    pub tags_received: Option<(u32, u32)>,
}

impl Default for UnitTally {
    fn default() -> Self {
        Self {
            first_contact: None,
            requests: 0,
            refusals: BTreeMap::new(),
            beams: BeamTally::default(),
            lobs_launched: 0,
            lob_valid_hits: 0,
            lob_invalid_hits: 0,
            valid_hits: 0,
            hostile_hits: 0,
            friendly_hits: 0,
            hits_received: 0,
            ip_removed: Credit::zero(),
            credit: CreditTally::default(),
            tags_inflicted: None,
            tags_received: None,
        }
    }
}

impl UnitTally {
    fn hash_into(&self, h: &mut Fnv) {
        hash_opt(h, self.first_contact);
        h.word(self.requests);
        h.len(self.refusals.len());
        for (r, n) in &self.refusals {
            h.word(*r as u64);
            h.word(*n);
        }
        self.beams.hash_into(h);
        for n in [
            self.lobs_launched,
            self.lob_valid_hits,
            self.lob_invalid_hits,
            self.valid_hits,
            self.hostile_hits,
            self.friendly_hits,
            self.hits_received,
        ] {
            h.word(n);
        }
        hash_credit(h, &self.ip_removed);
        self.credit.hash_into(h);
        hash_span(h, self.tags_inflicted);
        hash_span(h, self.tags_received);
    }
}

/// How a stun ended (ruleset v10 §9.5 [council]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StunEnd {
    /// The unit rebooted on this tick.
    Rebooted(u32),
    /// It was disabled while stunned on this tick.
    Disabled(u32),
}

/// One stun, recorded once (ruleset v10 §9.5 [council]): "with its starting
/// tick, target chassis, fitted recovery group, and the weapon types of the
/// valid hits on the stunning tick."
#[derive(Clone, Debug, PartialEq)]
pub struct StunRecord {
    /// The tick it began.
    pub tick: u32,
    /// The unit's gate.
    pub gate: u32,
    /// The unit's roster index.
    pub roster_index: usize,
    /// Its chassis size.
    pub size: SizeClass,
    /// R1 parts fitted (ref-9 §9.6: "Count any positive number of R1 as
    /// present. Also retain the actual R1 count").
    pub r1: u32,
    /// Whether an R2 fast boot is fitted.
    pub r2: bool,
    /// A valid beam hit on the stunning tick.
    pub beam: bool,
    /// A valid lob hit on the stunning tick.
    pub lob: bool,
    /// A valid hit from its own team on the stunning tick.
    pub friendly: bool,
    /// How it ended; `None` if the segment ended while it was stunned.
    pub end: Option<StunEnd>,
}

impl StunRecord {
    /// "Classify its cause as beam only, lob only or mixed." `None` for a
    /// stun from scripted hits alone.
    pub fn cause(&self) -> Option<&'static str> {
        match (self.beam, self.lob) {
            (true, false) => Some("beam"),
            (false, true) => Some("lob"),
            (true, true) => Some("mixed"),
            (false, false) => None,
        }
    }

    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        h.word(self.size as u64);
        h.word(u64::from(self.r1));
        for b in [self.r2, self.beam, self.lob, self.friendly] {
            h.word(u64::from(b));
        }
        match self.end {
            None => h.word(0),
            Some(StunEnd::Rebooted(t)) => {
                h.word(1);
                h.word(u64::from(t));
            }
            Some(StunEnd::Disabled(t)) => {
                h.word(2);
                h.word(u64::from(t));
            }
        }
    }
}

/// A team's unarmed units still worth something (ruleset v12 §9.5
/// [council]): "count unarmed units that are active, stunned or awaiting
/// deployment, including protected units. Exclude disabled units. Sum their
/// exact remaining unawarded values, including the full purchase price of
/// any waiting unit."
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unarmed {
    /// How many.
    pub units: u64,
    /// Their remaining unawarded value, exact.
    pub value: Credit,
}

impl Unarmed {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(self.units);
        hash_credit(h, &self.value);
    }
}

/// One team's elimination (ruleset v12 §9.5): the first tick it was out of
/// contention at step 7, its unarmed units after that tick's combat
/// resolution, and whether a friendly hit was involved.
#[derive(Clone, Debug, PartialEq)]
pub struct Elimination {
    /// The tick (also [`TeamTally::eliminated_on`]).
    pub tick: u32,
    /// Its unarmed units after the tick's combat resolution.
    pub unarmed: Unarmed,
    /// Ruleset v12 §9.5 [council]: "true when at least one valid friendly
    /// lob hit on the elimination tick struck an armed unit disabled on
    /// that tick. Include simultaneous hostile and friendly finishes. Beam
    /// fouls and invalid hits do not count. For a diagnostic entry that
    /// began without an armed unit, friendly involvement is false."
    pub friendly: bool,
}

impl Elimination {
    fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        self.unarmed.hash_into(h);
        h.word(u64::from(self.friendly));
    }
}

/// A rate as numerator and non-zero denominator.
pub type Rate = (u64, u64);

/// The segment's metrics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Metrics {
    /// Per team, by gate.
    pub teams: BTreeMap<u32, TeamTally>,
    /// Per unit, by gate and roster index.
    pub units: BTreeMap<(u32, usize), UnitTally>,
    /// Every stun, in tick order, then by gate and roster.
    pub stuns: Vec<StunRecord>,
    /// The segment's first ordinary observation of an enemy unit.
    pub first_contact: Option<u32>,
    /// The last tick any team's net score changed through combat.
    pub last_score_change: Option<u32>,
    /// The tick the first team left contention.
    pub first_elimination: Option<u32>,
    /// Each team's gross hostile credit through the tick before the first
    /// elimination, and what it earned on that tick (ruleset v10 §9.5).
    pub credit_at_first_elimination: BTreeMap<u32, (Credit, Credit)>,
    /// Each accepted lob's aim neighbourhood, by source.
    pub aim: BTreeMap<Source, AimRecord>,
    /// Each accepted lob's targeting annotation, by source (ref-10 §9.6,
    /// T20 [council]).
    pub annotations: BTreeMap<Source, Annotation>,
    /// Each eliminated team's elimination, by gate (ruleset v12 §9.5).
    pub eliminations: BTreeMap<u32, Elimination>,
    /// Every team's unarmed units at segment end, by gate, apart from its
    /// score (ruleset v12 §9.5 [council]: "after the final combat
    /// resolution and before remaining unawarded value is discarded").
    /// Empty until the segment ends.
    pub unarmed_at_end: BTreeMap<u32, Unarmed>,
}

impl Metrics {
    /// The tally for `gate`, created if new.
    pub(crate) fn team(&mut self, gate: u32) -> &mut TeamTally {
        self.teams.entry(gate).or_default()
    }

    /// The tally for a unit, created if new.
    pub(crate) fn unit(&mut self, gate: u32, roster_index: usize) -> &mut UnitTally {
        self.units.entry((gate, roster_index)).or_default()
    }

    /// Reboots divided by all stuns, and by stuns resolved before segment
    /// end; `None` for an empty denominator.
    pub fn reboot_rates(&self) -> (Option<Rate>, Option<Rate>) {
        let all = self.stuns.len() as u64;
        let resolved = self.stuns.iter().filter(|s| s.end.is_some()).count() as u64;
        let reboots = self
            .stuns
            .iter()
            .filter(|s| matches!(s.end, Some(StunEnd::Rebooted(_))))
            .count() as u64;
        (
            (all > 0).then_some((reboots, all)),
            (resolved > 0).then_some((reboots, resolved)),
        )
    }

    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.len(self.teams.len());
        for (g, t) in &self.teams {
            h.word(u64::from(*g));
            t.hash_into(h);
        }
        h.len(self.units.len());
        for ((g, k), u) in &self.units {
            h.word(u64::from(*g));
            h.len(*k);
            u.hash_into(h);
        }
        h.len(self.stuns.len());
        self.stuns.iter().for_each(|s| s.hash_into(h));
        hash_opt(h, self.first_contact);
        hash_opt(h, self.last_score_change);
        hash_opt(h, self.first_elimination);
        h.len(self.credit_at_first_elimination.len());
        for (g, (before, on)) in &self.credit_at_first_elimination {
            h.word(u64::from(*g));
            hash_credit(h, before);
            hash_credit(h, on);
        }
        h.len(self.aim.len());
        for (s, a) in &self.aim {
            s.hash_into(h);
            h.word(u64::from(a.current));
            h.word(u64::from(a.stale));
        }
        h.len(self.eliminations.len());
        for (g, e) in &self.eliminations {
            h.word(u64::from(*g));
            e.hash_into(h);
        }
        h.len(self.unarmed_at_end.len());
        for (g, u) in &self.unarmed_at_end {
            h.word(u64::from(*g));
            u.hash_into(h);
        }
        h.len(self.annotations.len());
        for (s, a) in &self.annotations {
            s.hash_into(h);
            match *a {
                Annotation::Omitted => h.word(0),
                Annotation::Unknown(c) => {
                    h.word(1);
                    h.word(u64::from(c.0));
                }
                Annotation::Known {
                    contact,
                    current,
                    still,
                } => {
                    h.word(2);
                    h.word(u64::from(contact.0));
                    h.word(u64::from(current));
                    h.word(u64::from(still));
                }
            }
        }
    }
}
