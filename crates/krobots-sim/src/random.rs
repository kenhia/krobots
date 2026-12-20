//! The team programs' private random streams (ref-10 §6, "Randomness for
//! team programs" [agreed]; ruleset v11 §10.3).
//!
//! **Construction (random service `krobots-team-random-v1`).** A keyed,
//! counter-based generator on HMAC-SHA-256 (RFC 2104 over FIPS 180-4, from
//! the RustCrypto `hmac` and `sha2` crates), as Astra recommended in the
//! T13 review:
//!
//! - **Stream key.** `HMAC-SHA-256(key = seed, msg = identity)`, where
//!   `seed` is the segment seed as 8 bytes, big-endian, and `identity` is
//!   the ASCII domain `krobots team-randomness v1`, a zero byte, the
//!   entrant identity as 8 bytes big-endian, and the role: the byte `1` for
//!   the coach, or the byte `2` followed by the zero-based deployment
//!   roster position as 8 bytes big-endian for a controller. Every field has
//!   a fixed length for its role and the role byte separates the two, so no
//!   two identities share an encoding.
//! - **Draw `n`.** `HMAC-SHA-256(key = stream key, msg = "draw" ‖ n)`,
//!   with `n` as 8 bytes big-endian and counting from zero; the draw is the
//!   first 8 bytes of the MAC, big-endian. A counter never wraps: asking for
//!   a draw past `u64::MAX - 1` panics, which ends the run as failed
//!   (ruleset v11 §8, T15).
//! - **`unit_f64`.** [`krobots_api::random::unit_interval`] of one draw:
//!   its upper 53 bits over `2^53`.
//!
//! The team-randomness domain string keeps these draws apart from combat,
//! scatter and observation tie-breaking, which derive from the same seed
//! through [`crate::segment::derive_seed`], a different construction.
//!
//! The segment seed serves as seed material for the pre-league build. As
//! Astra noted, it is 64 bits and is not a secret against an adversary that
//! can guess it; stronger seed material is for the league build.
//!
//! **Records.** Every draw is logged with its entrant, program, tick, draw
//! number, kind and value (ruleset v11 §10.3, Ken, 2026-12-19). Each stream
//! keeps its own log, so the records do not depend on the order programs
//! were called in; [`crate::segment::Segment::draws`] merges them into one
//! canonical order.

use crate::hash::Fnv;
use hmac::{Hmac, Mac};
use krobots_api::random::{unit_interval, Draws};
use sha2::Sha256;

/// The random service's version, recorded with every result (ruleset v11
/// §10.3 [agreed]: "Record the random-service version").
pub const RANDOM_SERVICE_VERSION: &str = "krobots-team-random-v1";

/// The team-randomness domain.
const DOMAIN: &[u8] = b"krobots team-randomness v1";

type HmacSha256 = Hmac<Sha256>;

/// Which of a team's programs a stream belongs to. Coach first, then
/// controllers by roster position: the stable program order streams are
/// compared and recorded in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// The team's coach.
    Coach,
    /// The controller of the unit at this zero-based roster position.
    Controller(usize),
}

/// Which kind of value a draw was returned as, so its exact value can be
/// recomputed from the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DrawKind {
    /// [`Draws::next_u64`]: the word itself.
    Word,
    /// [`Draws::unit_f64`]: [`unit_interval`] of the word.
    Unit,
}

/// One draw a team program made. For the result, viewer and replay tools;
/// never shown to a team during play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DrawRecord {
    /// The tick it was drawn on.
    pub tick: u32,
    /// The drawing team's entrant identity.
    pub entrant: u64,
    /// The drawing program.
    pub role: Role,
    /// Its position in that program's stream, from zero.
    pub number: u64,
    /// How it was returned.
    pub kind: DrawKind,
    /// The 64-bit draw.
    pub word: u64,
}

impl DrawRecord {
    /// The value the program received, as a float: the word for a
    /// [`DrawKind::Word`] draw (rounded, for display), or the exact unit
    /// interval value.
    pub fn value(&self) -> f64 {
        match self.kind {
            DrawKind::Word => self.word as f64,
            DrawKind::Unit => unit_interval(self.word),
        }
    }
}

/// One program's stream. Engine state: never handed to team code, and
/// deliberately neither `Clone` nor `Debug`.
pub(crate) struct Stream {
    entrant: u64,
    role: Role,
    key: HmacSha256,
    next: u64,
    log: Vec<DrawRecord>,
    /// A running digest of `log`, for the state hash: one word per draw
    /// would make hashing a long segment's state quadratic.
    digest: Fnv,
}

impl Stream {
    /// A fresh stream for `entrant`'s `role` in the segment with this seed.
    pub(crate) fn new(seed: u64, entrant: u64, role: Role) -> Self {
        let mut mac = HmacSha256::new_from_slice(&seed.to_be_bytes()).expect("any key length");
        mac.update(DOMAIN);
        mac.update(&[0]);
        mac.update(&entrant.to_be_bytes());
        match role {
            Role::Coach => mac.update(&[1]),
            Role::Controller(k) => {
                mac.update(&[2]);
                mac.update(&(k as u64).to_be_bytes());
            }
        }
        let key = mac.finalize().into_bytes();
        Self {
            entrant,
            role,
            key: HmacSha256::new_from_slice(&key).expect("any key length"),
            next: 0,
            log: Vec::new(),
            digest: Fnv::new(),
        }
    }

    /// Draw number `n` of this stream, without consuming anything.
    pub(crate) fn word(&self, n: u64) -> u64 {
        let mut mac = self.key.clone();
        mac.update(b"draw");
        mac.update(&n.to_be_bytes());
        let out = mac.finalize().into_bytes();
        u64::from_be_bytes(out[..8].try_into().expect("32 bytes"))
    }

    /// The next draw's number: how many have been made.
    pub(crate) fn position(&self) -> u64 {
        self.next
    }

    pub(crate) fn role(&self) -> Role {
        self.role
    }

    pub(crate) fn entrant(&self) -> u64 {
        self.entrant
    }

    /// Every draw made so far, in draw order.
    pub(crate) fn log(&self) -> &[DrawRecord] {
        &self.log
    }

    /// The digest of the whole draw history: the number, tick, kind and
    /// word of every draw, in draw order.
    pub(crate) fn history_digest(&self) -> u64 {
        self.digest.finish()
    }

    /// The stream as a program borrows it for one call on `tick`.
    pub(crate) fn lend(&mut self, tick: u32) -> Lent<'_> {
        Lent { stream: self, tick }
    }

    fn take(&mut self, tick: u32, kind: DrawKind) -> u64 {
        // "Never wrap a counter. Exhaustion is a failed run."
        assert!(self.next < u64::MAX, "random stream exhausted");
        let n = self.next;
        let word = self.word(n);
        self.next += 1;
        self.digest.word(n);
        self.digest.word(u64::from(tick));
        self.digest.word(kind as u64);
        self.digest.word(word);
        self.log.push(DrawRecord {
            tick,
            entrant: self.entrant,
            role: self.role,
            number: n,
            kind,
            word,
        });
        word
    }
}

/// A stream lent to a program for one call: the only handle team code
/// ever holds, as `&mut dyn Draws`.
pub(crate) struct Lent<'a> {
    stream: &'a mut Stream,
    tick: u32,
}

impl Draws for Lent<'_> {
    fn next_u64(&mut self) -> u64 {
        self.stream.take(self.tick, DrawKind::Word)
    }

    fn unit_f64(&mut self) -> f64 {
        unit_interval(self.stream.take(self.tick, DrawKind::Unit))
    }
}

/// What a controller that is not team code is lent: it has no stream
/// (ref-10 §6: "The current XS spec scout controller uses no random
/// stream"), so a draw is a failed run, never a value. Unused until sprint
/// 007's fixed scout controller: every controller is team code for now.
pub(crate) struct NoStream;

impl Draws for NoStream {
    fn next_u64(&mut self) -> u64 {
        panic!("no random stream")
    }
    fn unit_f64(&mut self) -> f64 {
        panic!("no random stream")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn mac(key: &[u8], data: &[u8]) -> Vec<u8> {
        let mut m = HmacSha256::new_from_slice(key).unwrap();
        m.update(data);
        m.finalize().into_bytes().to_vec()
    }

    /// RFC 4231 §4.2 and §4.3, test cases 1 and 2: the library is
    /// HMAC-SHA-256.
    #[test]
    fn hmac_sha256_matches_rfc_4231() {
        assert_eq!(
            mac(&[0x0b; 20], b"Hi There"),
            hex("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
        );
        assert_eq!(
            mac(b"Jefe", b"what do ya want for nothing?"),
            hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
        );
        // Test case 6: a key longer than the block size.
        assert_eq!(
            mac(
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            ),
            hex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54")
        );
    }

    /// Known answers for the stream construction, computed independently
    /// (Python's `hmac` and `hashlib`, sprint 006 checkpoint 2) from the
    /// encoding documented above.
    #[test]
    fn streams_give_their_pinned_words() {
        let cases: [(u64, u64, Role, [u64; 4]); 6] = [
            (
                7,
                1,
                Role::Coach,
                [
                    0x8cf9b4e64958811c,
                    0x671a9206b9fadd3c,
                    0xe02e1ae6d3b7068e,
                    0xb024a3265870514a,
                ],
            ),
            (
                7,
                1,
                Role::Controller(0),
                [
                    0x8abe8a184d43f18b,
                    0xf5cb3c1f51572bfb,
                    0xf0f7e07772922e25,
                    0x899ebc060a521ce6,
                ],
            ),
            (
                7,
                1,
                Role::Controller(1),
                [
                    0x8c6e76333a4cf90c,
                    0x88f248bf45a9fd38,
                    0x71dcd35225d7d987,
                    0x8a80462d849237a4,
                ],
            ),
            (
                7,
                2,
                Role::Controller(0),
                [
                    0xee9b9551a78e4a23,
                    0xa5a9d8044fac3efb,
                    0x5fa3c1e7d5688f6a,
                    0x89169eddd83092b4,
                ],
            ),
            (
                0x0123456789abcdef,
                9000,
                Role::Coach,
                [
                    0x2c9500f7e935c891,
                    0xd2deda3710e98036,
                    0xd75991f1e42d81a9,
                    0xfbb3630b4e1017d4,
                ],
            ),
            (
                0x0123456789abcdef,
                9000,
                Role::Controller(23),
                [
                    0x6e978198aaddf7e7,
                    0xd89881c982a806a7,
                    0xfd414e9dcbbe026c,
                    0x3db1bd44e1152d32,
                ],
            ),
        ];
        for (seed, entrant, role, words) in cases {
            let s = Stream::new(seed, entrant, role);
            let got = [s.word(0), s.word(1), s.word(2), s.word(1000)];
            assert_eq!(got, words, "{seed} {entrant} {role:?}");
        }
    }

    #[test]
    fn draws_advance_the_stream_and_are_logged_in_order() {
        let mut s = Stream::new(7, 1, Role::Controller(0));
        assert_eq!(s.position(), 0);
        let a = s.lend(3).next_u64();
        let b = s.lend(4).unit_f64();
        assert_eq!(a, 0x8abe8a184d43f18b);
        assert_eq!(b, unit_interval(0xf5cb3c1f51572bfb));
        assert!((0.0..1.0).contains(&b));
        assert_eq!(s.position(), 2);
        let log = s.log();
        assert_eq!(log.len(), 2);
        assert_eq!(
            (log[0].tick, log[0].number, log[0].kind, log[0].word),
            (3, 0, DrawKind::Word, a)
        );
        assert_eq!(
            (log[1].tick, log[1].number, log[1].kind),
            (4, 1, DrawKind::Unit)
        );
        assert_eq!(log[1].value(), b);
        assert!(log
            .iter()
            .all(|r| r.entrant == 1 && r.role == Role::Controller(0)));
    }

    #[test]
    #[should_panic(expected = "random stream exhausted")]
    fn an_exhausted_stream_panics_rather_than_wrapping() {
        let mut s = Stream::new(7, 1, Role::Coach);
        s.next = u64::MAX;
        s.lend(0).next_u64();
    }
}
