//! Saving a frame as a PNG with no image library: eight-bit RGB, rows
//! unfiltered, compressed with a small deflate (RFC 1951) of its own.
//!
//! The compressor is deliberately simple: fixed Huffman codes, and back
//! references only to the pixel before and the pixel above. A frame of the
//! field is mostly flat colour, so that alone takes a 1600×900 screenshot
//! from 4.3 MB to a few hundred kilobytes, small enough to keep in the repo.

use std::io::{self, Write};

/// The PNG CRC-32 (ISO 3309) over several byte runs as one.
fn crc(parts: &[&[u8]]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for part in parts {
        for &b in *part {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 == 1 {
                    (c >> 1) ^ 0xEDB8_8320
                } else {
                    c >> 1
                };
            }
        }
    }
    c ^ 0xFFFF_FFFF
}

/// The zlib Adler-32 checksum.
fn adler(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let (mut lo, mut hi) = (1u32, 0u32);
    for &b in data {
        lo = (lo + u32::from(b)) % MOD;
        hi = (hi + lo) % MOD;
    }
    (hi << 16) | lo
}

fn write_chunk(out: &mut impl Write, tag: &[u8; 4], body: &[u8]) -> io::Result<()> {
    let len = u32::try_from(body.len()).map_err(|_| io::Error::other("chunk too large"))?;
    out.write_all(&len.to_be_bytes())?;
    out.write_all(tag)?;
    out.write_all(body)?;
    out.write_all(&crc(&[tag, body]).to_be_bytes())
}

/// Deflate's bit order: values least significant bit first, Huffman codes
/// most significant bit first.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}

impl Bits {
    /// `count` low bits of `value`, least significant first.
    fn put(&mut self, value: u32, count: u32) {
        self.acc |= u64::from(value) << self.n;
        self.n += count;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }

    /// A Huffman code of `len` bits, most significant first.
    fn code(&mut self, code: u32, len: u32) {
        self.put(code.reverse_bits() >> (32 - len), len);
    }

    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

/// A literal byte or the end-of-block symbol (256) in the fixed code.
fn literal(bits: &mut Bits, sym: u32) {
    match sym {
        0..=143 => bits.code(0x30 + sym, 8),
        144..=255 => bits.code(0x190 + sym - 144, 9),
        256..=279 => bits.code(sym - 256, 7),
        _ => bits.code(0xC0 + sym - 280, 8),
    }
}

/// Length codes 257 to 285: base lengths and extra bits.
const LENGTH_BASE: [u32; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
/// Distance codes 0 to 29: base distances and extra bits.
const DIST_BASE: [u32; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
const MAX_DIST: usize = 32_768;

fn back_reference(bits: &mut Bits, len: usize, dist: usize) {
    let (len, dist) = (len as u32, dist as u32);
    let l = LENGTH_BASE.partition_point(|b| *b <= len) - 1;
    literal(bits, 257 + l as u32);
    bits.put(len - LENGTH_BASE[l], LENGTH_EXTRA[l]);
    let d = DIST_BASE.partition_point(|b| *b <= dist) - 1;
    bits.code(d as u32, 5);
    bits.put(dist - DIST_BASE[d], DIST_EXTRA[d]);
}

/// `data` deflated in one fixed-Huffman block, trying back references at
/// the given distances only.
fn deflate(data: &[u8], distances: &[usize]) -> Vec<u8> {
    let mut bits = Bits::default();
    bits.put(1, 1); // final block
    bits.put(1, 2); // fixed Huffman codes
    let mut i = 0;
    while i < data.len() {
        let limit = (data.len() - i).min(MAX_MATCH);
        let best = distances
            .iter()
            .filter(|d| **d >= 1 && **d <= i && **d <= MAX_DIST)
            .map(|&d| {
                let n = (0..limit)
                    .take_while(|k| data[i + k] == data[i + k - d])
                    .count();
                (n, d)
            })
            .max_by_key(|(n, d)| (*n, std::cmp::Reverse(*d)));
        match best {
            Some((n, d)) if n >= MIN_MATCH => {
                back_reference(&mut bits, n, d);
                i += n;
            }
            _ => {
                literal(&mut bits, u32::from(data[i]));
                i += 1;
            }
        }
    }
    literal(&mut bits, 256);
    bits.finish()
}

/// `data` as a zlib stream.
fn zlib(data: &[u8], distances: &[usize]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    z.extend(deflate(data, distances));
    z.extend_from_slice(&adler(data).to_be_bytes());
    z
}

/// Writes `rgb` (three bytes a pixel, top row first) as a PNG.
pub fn write_rgb(out: &mut impl Write, width: u32, height: u32, rgb: &[u8]) -> io::Result<()> {
    let row = width as usize * 3;
    if rgb.len() != row * height as usize {
        return Err(io::Error::other("pixel data does not match the size"));
    }
    out.write_all(&[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'])?;
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    // Bit depth 8, colour type 2 (RGB), deflate, adaptive filtering, no interlace.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &header)?;
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    for y in 0..height as usize {
        raw.push(0); // filter: none
        raw.extend_from_slice(&rgb[y * row..(y + 1) * row]);
    }
    // The pixel before, and the same pixel a row up (rows carry a filter byte).
    write_chunk(out, b"IDAT", &zlib(&raw, &[3, row + 1]))?;
    write_chunk(out, b"IEND", &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Just enough inflate to read a fixed-Huffman block back.
    fn inflate_fixed(z: &[u8]) -> Vec<u8> {
        assert_eq!(&z[..2], &[0x78, 0x01]);
        let data = &z[2..z.len() - 4];
        let mut pos = 0usize;
        let mut bit = |n: u32| -> u32 {
            let mut v = 0;
            for k in 0..n {
                let b = (data[pos / 8] >> (pos % 8)) & 1;
                v |= u32::from(b) << k;
                pos += 1;
            }
            v
        };
        assert_eq!(bit(1), 1, "final block");
        assert_eq!(bit(2), 1, "fixed codes");
        let mut out: Vec<u8> = Vec::new();
        loop {
            // Read a code MSB first, deciding the length by its value.
            let mut code = 0u32;
            for _ in 0..7 {
                code = (code << 1) | bit(1);
            }
            let sym = if code <= 0b0010111 {
                256 + code
            } else {
                code = (code << 1) | bit(1);
                if (0x30..=0xBF).contains(&code) {
                    code - 0x30
                } else if (0xC0..=0xC7).contains(&code) {
                    280 + code - 0xC0
                } else {
                    code = (code << 1) | bit(1);
                    144 + code - 0x190
                }
            };
            match sym {
                0..=255 => out.push(sym as u8),
                256 => break,
                _ => {
                    let l = (sym - 257) as usize;
                    let len = LENGTH_BASE[l] + bit(LENGTH_EXTRA[l]);
                    let mut d = 0u32;
                    for _ in 0..5 {
                        d = (d << 1) | bit(1);
                    }
                    let d = d as usize;
                    let dist = (DIST_BASE[d] + bit(DIST_EXTRA[d])) as usize;
                    for _ in 0..len {
                        out.push(out[out.len() - dist]);
                    }
                }
            }
        }
        let check = u32::from_be_bytes(z[z.len() - 4..].try_into().unwrap());
        assert_eq!(check, adler(&out));
        out
    }

    #[test]
    fn checksums_agree_with_published_check_values() {
        assert_eq!(crc(&[b"123456789"]), 0xCBF4_3926);
        assert_eq!(crc(&[b"12345", b"6789"]), 0xCBF4_3926);
        assert_eq!(adler(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(adler(b""), 1);
    }

    #[test]
    fn deflate_round_trips() {
        let mut varied: Vec<u8> = (0..5000u32).map(|i| (i * 7 % 251) as u8).collect();
        varied.extend(std::iter::repeat_n(9u8, 700));
        varied.extend((0..300u32).map(|i| (i % 3) as u8 * 100));
        for (data, dists) in [
            (Vec::new(), vec![3]),
            (b"a".to_vec(), vec![1]),
            (vec![200; 1000], vec![1, 3]),
            (varied.clone(), vec![3, 1201]),
            (varied, vec![1, 2, 3, 40_000]),
        ] {
            assert_eq!(inflate_fixed(&zlib(&data, &dists)), data);
        }
    }

    #[test]
    fn a_flat_frame_is_small_and_reads_back() {
        let (w, h) = (400u32, 300u32);
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let on = (x / 40 + y / 40) % 2 == 0;
                rgb.extend_from_slice(if on { &[7, 10, 16] } else { &[255, 180, 84] });
            }
        }
        let mut png = Vec::new();
        write_rgb(&mut png, w, h, &rgb).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[16..24], &[0, 0, 1, 144, 0, 0, 1, 44]);
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
        assert!(png.len() < rgb.len() / 20, "{} bytes", png.len());
        let len = u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
        assert_eq!(&png[37..41], b"IDAT");
        let raw = inflate_fixed(&png[41..41 + len]);
        let row = w as usize * 3;
        for y in 0..h as usize {
            assert_eq!(raw[y * (row + 1)], 0);
            assert_eq!(
                &raw[y * (row + 1) + 1..(y + 1) * (row + 1)],
                &rgb[y * row..(y + 1) * row]
            );
        }
        assert!(write_rgb(&mut Vec::new(), 2, 2, &[0; 11]).is_err());
    }
}
