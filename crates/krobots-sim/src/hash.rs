//! A stable hasher for seeds and replay comparison.
//!
//! FNV-1a over little-endian bytes, finished with the SplitMix64 mixer so
//! nearby inputs give unrelated outputs. It gives the same answer on every
//! run, build and machine, which `std`'s hashers do not promise.
//! Variable-length data is always preceded by its length, so two
//! different structures cannot feed the same words.

use crate::geom::{Rect, Vec2};

/// The hasher.
pub(crate) struct Fnv(u64);

impl Fnv {
    pub(crate) fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub(crate) fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= u64::from(x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub(crate) fn word(&mut self, w: u64) {
        self.bytes(&w.to_le_bytes());
    }

    /// A collection's length, before its items.
    pub(crate) fn len(&mut self, n: usize) {
        self.word(n as u64);
    }

    pub(crate) fn int(&mut self, x: i64) {
        self.word(x as u64);
    }

    pub(crate) fn f(&mut self, x: f64) {
        self.word(x.to_bits());
    }

    pub(crate) fn vec(&mut self, v: Vec2) {
        self.f(v.x);
        self.f(v.y);
    }

    pub(crate) fn rect(&mut self, r: Rect) {
        self.vec(r.min);
        self.vec(r.max);
    }

    pub(crate) fn text(&mut self, s: &str) {
        self.len(s.len());
        self.bytes(s.as_bytes());
    }

    pub(crate) fn finish(&self) -> u64 {
        let mut z = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}
