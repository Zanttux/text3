//! 64-bit FNV-1a (constants from the authors' description, RFC 9923),
//! computed in several places of the input at once.
//!
//! One step is `h = (h ^ byte) * PRIME`, so each byte waits for the one
//! before it. Two properties, worked out for Text³ (#312), get around that
//! without changing the value:
//!
//! 1. `h ^ byte` changes only the low 8 bits of `h`. With `l` the low byte
//!    of `h`, `h - l` is only multiplied: hashing `n` bytes from `h` gives
//!    `(h - l) * PRIME^n` plus the hash of the same bytes from `l`. A part
//!    of the input can be hashed knowing only the low byte it starts with.
//! 2. That low byte follows a chain of its own, `l = (l ^ byte) * 0xb3`
//!    mod 256, whose bit `k` is the exclusive or of its old value and of
//!    something that depends on lower bits only. Taken bit by bit, each is
//!    a running exclusive or, found for 64 bytes in six shifts. Several
//!    64-byte groups go together, in loops the compiler turns into vector
//!    instructions (one group at a time gains little on a slow core).
//!
//! So [`low_byte`] runs ahead to find where each lane starts, and the
//! lanes are then hashed side by side.

pub(crate) const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;

/// Parts of a block hashed side by side.
const LANES: usize = 8;
/// Bytes per lane: a block of [`LANES`] stays in the fast caches, as it is
/// read twice. A multiple of [`WIDE`], for [`low_byte`].
const LANE: usize = 16 << 10;
/// 64-byte groups taken together by [`low_byte`].
const GROUPS: usize = 8;
const WIDE: usize = 64 * GROUPS;
/// One bit of each of [`WIDE`] bytes: bit n of word g is byte n of group g.
type Plane = [u64; GROUPS];

/// FNV-1a of `bytes`.
pub(crate) fn hash(bytes: &[u8]) -> u64 {
    update(OFFSET, bytes)
}

/// Continue a hash over more bytes.
pub(crate) fn update(hash: u64, bytes: &[u8]) -> u64 {
    let (blocks, rest) = bytes.as_chunks();
    serial(blocks.iter().fold(hash, block), rest)
}

/// The definition, byte by byte.
fn serial(hash: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(hash, |h, b| (h ^ u64::from(*b)).wrapping_mul(PRIME))
}

/// [`serial`] over `LANES * LANE` bytes.
fn block(hash: u64, bytes: &[u8; LANES * LANE]) -> u64 {
    let part: [&[u8]; LANES] = std::array::from_fn(|i| &bytes[i * LANE..(i + 1) * LANE]);
    let mut start = [hash & 0xff; LANES];
    for i in 1..LANES {
        start[i] = low_byte(start[i - 1], part[i - 1]);
    }
    let mut lane = start;
    for at in 0..LANE {
        for (h, part) in lane.iter_mut().zip(&part) {
            *h = (*h ^ u64::from(part[at])).wrapping_mul(PRIME);
        }
    }
    let shift = PRIME.wrapping_pow(LANE as u32);
    start.iter().zip(&lane).fold(hash, |h, (start, lane)| {
        h.wrapping_sub(*start)
            .wrapping_mul(shift)
            .wrapping_add(*lane)
    })
}

/// The low byte of the hash after `bytes` (a multiple of [`WIDE`] of them),
/// from the low byte before them.
fn low_byte(low: u64, bytes: &[u8]) -> u64 {
    debug_assert!(bytes.len().is_multiple_of(WIDE));
    // Bit k of the low byte before the next group, in all 64 bits.
    let mut before: [u64; 7] = std::array::from_fn(|k| 0u64.wrapping_sub(low >> k & 1));
    // Bit 7 decides no other bit, so only its total is needed.
    let mut top = [0; GROUPS];
    for wide in bytes.as_chunks::<WIDE>().0 {
        let byte = bit_planes(wide);
        // `x[k]`: bit k of `low ^ byte` at each byte. Times 0xb3 =
        // 3 + 3 * 16 + 128 this is the next low byte; its bit k is `x[k]`
        // exclusive-or `lower`, which only `x[..k]` decide.
        let mut x = [[0; GROUPS]; 7];
        // Bits 0..=3 of 3x, added again four bits up.
        let mut triple = [[0; GROUPS]; 4];
        let (mut carry3, mut carry16) = ([0; GROUPS], [0; GROUPS]);
        for k in 0..7 {
            let below = if k > 0 { x[k - 1] } else { [0; GROUPS] };
            let in3 = plane(|g| below[g] ^ carry3[g]);
            let lower = if k < 4 {
                in3
            } else {
                plane(|g| in3[g] ^ triple[k - 4][g] ^ carry16[g])
            };
            // Running exclusive or: first within each group …
            let mut after = plane(|g| byte[k][g] ^ lower[g]);
            for shift in [1, 2, 4, 8, 16, 32] {
                after = plane(|g| after[g] ^ after[g] << shift);
            }
            // … then what came before the group, from its last byte's bit.
            let mut carried = [0; GROUPS];
            for (carried, after) in carried.iter_mut().zip(&after) {
                *carried = before[k];
                before[k] ^= 0u64.wrapping_sub(after >> 63);
            }
            x[k] = plane(|g| after[g] ^ carried[g] ^ lower[g]);
            let tripled = plane(|g| x[k][g] ^ in3[g]);
            carry3 = plane(|g| majority(x[k][g], below[g], carry3[g]));
            if k < 4 {
                triple[k] = tripled;
            } else {
                carry16 = plane(|g| majority(tripled[g], triple[k - 4][g], carry16[g]));
            }
        }
        // `lower` of bit 7, where 128 adds bit 0.
        top = plane(|g| {
            top[g] ^ byte[7][g] ^ x[6][g] ^ carry3[g] ^ triple[3][g] ^ carry16[g] ^ x[0][g]
        });
    }
    let top = u64::from(top.iter().fold(0, |a, b| a ^ b).count_ones() & 1);
    let top = (low >> 7 ^ top) << 7;
    (0..7).fold(top, |low, k| low | (before[k] & 1) << k)
}

/// A plane made word by word.
#[inline(always)]
fn plane(word: impl Fn(usize) -> u64) -> Plane {
    let mut plane = [0; GROUPS];
    for (g, w) in plane.iter_mut().enumerate() {
        *w = word(g);
    }
    plane
}

/// The carry of adding three bits.
#[inline(always)]
fn majority(a: u64, b: u64, c: u64) -> u64 {
    (a & b) | (c & (a ^ b))
}

/// Plane k: bit k of each of the [`WIDE`] bytes in `wide`.
#[inline(always)]
fn bit_planes(wide: &[u8; WIDE]) -> [Plane; 8] {
    // `w[row][g]`: eight bytes of group g.
    let mut w = [[0; GROUPS]; 8];
    for (g, group) in wide.as_chunks::<64>().0.iter().enumerate() {
        for (w, eight) in w.iter_mut().zip(group.as_chunks::<8>().0) {
            w[g] = u64::from_le_bytes(*eight);
        }
    }
    // Each word as an 8 x 8 square of bits, turned over its diagonal: byte
    // k then holds bit k of the word's eight bytes.
    for (shift, mask) in [
        (7, 0x00aa_00aa_00aa_00aa),
        (14, 0x0000_cccc_0000_cccc),
        (28, 0xf0f0_f0f0),
    ] {
        for w in &mut w {
            *w = plane(|g| {
                let swap = (w[g] ^ w[g] >> shift) & mask;
                w[g] ^ swap ^ swap << shift
            });
        }
    }
    // The same for the 8 x 8 bytes of each group's words.
    for (apart, low) in [
        (1, 0x00ff_00ff_00ff_00ff),
        (2, 0x0000_ffff_0000_ffff),
        (4, 0xffff_ffff),
    ] {
        let shift = 8 * apart;
        for row in (0..8).filter(|row| row & apart == 0) {
            let (a, b) = (w[row], w[row + apart]);
            w[row] = plane(|g| a[g] & low | (b[g] & low) << shift);
            w[row + apart] = plane(|g| a[g] >> shift & low | b[g] & !low);
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Repeatable bytes of every value (xorshift).
    fn noise(len: usize, mut seed: u64) -> Vec<u8> {
        (0..len)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            })
            .collect()
    }

    /// Published FNV-1a values: fingerprints stored by earlier versions
    /// (recovery, history) must stay valid.
    #[test]
    fn known_values() {
        assert_eq!(hash(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(hash(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn low_byte_follows_the_hash_from_every_start() {
        let bytes = noise(WIDE * 3, 7);
        for start in 0..=255 {
            for len in (0..=bytes.len()).step_by(WIDE) {
                let want = serial(start, &bytes[..len]) & 0xff;
                assert_eq!(low_byte(start, &bytes[..len]), want, "{start} {len}");
            }
        }
    }

    #[test]
    fn blocks_equal_byte_by_byte() {
        const BLOCK: usize = LANES * LANE;
        let line = "2026-12-22 ä€🙂 log line\r\n".as_bytes();
        for bytes in [
            noise(2 * BLOCK + 77, 3),
            line.repeat(2 * BLOCK / line.len() + 9),
            vec![0; BLOCK],
            vec![0xff; BLOCK + 1],
        ] {
            for len in [BLOCK - 1, BLOCK, BLOCK + 1, bytes.len()] {
                let bytes = &bytes[..len.min(bytes.len())];
                assert_eq!(hash(bytes), serial(OFFSET, bytes), "{len} bytes");
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]
        #[test]
        fn any_split_equals_byte_by_byte(
            seed in 1u64..,
            start in any::<u64>(),
            len in 0..3 * LANES * LANE,
            cut in 0.0..1.0f64,
        ) {
            let bytes = noise(len, seed);
            let (a, b) = bytes.split_at((len as f64 * cut) as usize);
            prop_assert_eq!(update(update(start, a), b), serial(start, &bytes));
        }
    }

    /// `cargo test -p text3-io --release --lib probe_hash_time --
    /// --ignored --nocapture`
    #[test]
    #[ignore = "measurement; run with --release --ignored --nocapture"]
    fn probe_hash_time() {
        let bytes = noise(100 << 20, 1);
        for _ in 0..5 {
            for (name, f) in [
                ("byte by byte", serial as fn(u64, &[u8]) -> u64),
                ("lanes", update),
            ] {
                let t = std::time::Instant::now();
                let h = std::hint::black_box(&bytes).chunks(1 << 20).fold(OFFSET, f);
                println!("{name}: {:.1} ms ({h:x})", t.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
}
