//! Rng: the deterministic generator and position hashing.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockPos, ChunkPos};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The splitmix64 increment, the odd 64-bit golden ratio.
///
/// Architecture section 4.9: `Rng` is seeded through splitmix64.
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// First multiplier of the splitmix64 finalizer (section 4.9).
const MIX_MUL_A: u64 = 0xBF58_476D_1CE4_E5B9;

/// Second multiplier of the splitmix64 finalizer (section 4.9).
const MIX_MUL_B: u64 = 0x94D0_49BB_1331_11EB;

/// Shifts of the splitmix64 finalizer, in order (section 4.9).
const MIX_SHIFTS: [u32; 3] = [30, 27, 31];

/// Multiplier applied to state word 1 before the rotation.
///
/// Part of the xoshiro256** output function (section 4.9).
const XOSHIRO_PRE_MUL: u64 = 5;

/// Rotation of the xoshiro256** output function (section 4.9).
const XOSHIRO_OUT_ROT: u32 = 7;

/// Multiplier applied after the rotation (xoshiro256**, section 4.9).
const XOSHIRO_POST_MUL: u64 = 9;

/// Left shift of the xoshiro256 state transition (section 4.9).
const XOSHIRO_SHIFT: u32 = 17;

/// Rotation of the xoshiro256 state transition (section 4.9).
const XOSHIRO_STATE_ROT: u32 = 45;

/// Domain tag of `hash_block`, the ASCII bytes of "block".
///
/// Keeps block hashes apart from chunk seeds (section 4.9).
const BLOCK_DOMAIN: u64 = 0x626C_6F63_6B00_0000;

/// Domain tag of `Rng::for_chunk`, the ASCII bytes of "chunk".
///
/// Keeps chunk seeds apart from block hashes (section 4.9).
const CHUNK_DOMAIN: u64 = 0x6368_756E_6B00_0000;

/// Words of xoshiro256 state: 256 bits as four `u64` (section 4.9).
const STATE_WORDS: usize = 4;

/// Bits of a `u64` dropped to keep the 53 a double can hold.
///
/// Architecture section 3.1: `next_f64` is uniform in [0, 1). The
/// value is 64 minus the `f64` mantissa width of 53.
const F64_DROP_BITS: u32 = u64::BITS - f64::MANTISSA_DIGITS;

/// Weight of one unit in the 53-bit fraction of `next_f64`.
///
/// Architecture section 3.1: the largest draw stays below 1.
const F64_UNIT: f64 = 1.0 / (1_u64 << f64::MANTISSA_DIGITS) as f64;

/// Bits of a `u32` dropped to keep the 24 a float can hold.
///
/// Architecture section 3.1: `next_f32` is uniform in [0, 1). The
/// value is 32 minus the `f32` mantissa width of 24.
const F32_DROP_BITS: u32 = u32::BITS - f32::MANTISSA_DIGITS;

/// Weight of one unit in the 24-bit fraction of `next_f32`.
///
/// Architecture section 3.1: the largest draw stays below 1.
const F32_UNIT: f32 = 1.0 / (1_u32 << f32::MANTISSA_DIGITS) as f32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A deterministic xoshiro256** random stream (architecture 4.9).
///
/// Seeded through splitmix64, so every `u64` seed gives a valid
/// state. Never `Copy`: a stream is duplicated only through `fork` or
/// an explicit `clone` (section 3.0, R55).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
  /// The four xoshiro256 state words; never all zero.
  s: [u64; STATE_WORDS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rng {
  /// A stream seeded from `seed` through splitmix64.
  pub fn new(seed: u64) -> Rng {
    let mut state = seed;
    let mut s = [0_u64; STATE_WORDS];
    for word in s.iter_mut() {
      state = state.wrapping_add(SPLITMIX_GAMMA);
      *word = mix64(state);
    }
    // mix64 is a bijection and the four inputs differ, so at most one
    // word is zero and the state is valid.
    Rng { s }
  }

  /// A new stream split off this one, distinct for each `salt`.
  ///
  /// Draws one value from `self`.
  pub fn fork(&mut self, salt: u64) -> Rng {
    Rng::new(self.next_u64() ^ mix64(salt))
  }

  /// The stream for one generation feature in one chunk.
  ///
  /// Depends only on its arguments, so results are independent of
  /// generation order and thread (architecture section 4.9).
  pub fn for_chunk(world_seed: i64, salt: u64, pos: ChunkPos) -> Rng {
    let h = absorb(absorb(CHUNK_DOMAIN, world_seed as u64), salt);
    let h = absorb(absorb(h, coordinate(pos.x)), coordinate(pos.z));
    Rng::new(h)
  }

  /// The stream for one choice at one block, from `hash_block`.
  pub fn for_block(world_seed: i64, salt: u64, pos: BlockPos) -> Rng {
    Rng::new(hash_block(world_seed, salt, pos))
  }

  /// The next 64 random bits.
  pub fn next_u64(&mut self) -> u64 {
    let s = &mut self.s;
    let result = s[1]
      .wrapping_mul(XOSHIRO_PRE_MUL)
      .rotate_left(XOSHIRO_OUT_ROT)
      .wrapping_mul(XOSHIRO_POST_MUL);
    let t = s[1] << XOSHIRO_SHIFT;
    s[2] ^= s[0];
    s[3] ^= s[1];
    s[1] ^= s[2];
    s[0] ^= s[3];
    s[2] ^= t;
    s[3] = s[3].rotate_left(XOSHIRO_STATE_ROT);
    result
  }

  /// The next 32 random bits (the high half of `next_u64`).
  pub fn next_u32(&mut self) -> u32 {
    (self.next_u64() >> u32::BITS) as u32
  }

  /// A uniform double in [0, 1) with 53 random bits.
  pub fn next_f64(&mut self) -> f64 {
    (self.next_u64() >> F64_DROP_BITS) as f64 * F64_UNIT
  }

  /// A uniform float in [0, 1) with 24 random bits.
  pub fn next_f32(&mut self) -> f32 {
    (self.next_u32() >> F32_DROP_BITS) as f32 * F32_UNIT
  }

  /// A uniform integer in [0, n), without modulo bias.
  ///
  /// # Panics
  ///
  /// When `n` is 0.
  pub fn below(&mut self, n: u32) -> u32 {
    assert!(n != 0, "Rng::below needs n > 0");
    // Lemire's multiply-and-shift with rejection of the biased low
    // products.
    let threshold = n.wrapping_neg() % n;
    loop {
      let m = u64::from(self.next_u32()) * u64::from(n);
      if (m as u32) >= threshold {
        return (m >> u32::BITS) as u32;
      }
    }
  }

  /// A uniform integer from `lo` to `hi`, both included.
  ///
  /// # Panics
  ///
  /// When `lo` exceeds `hi`.
  pub fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
    assert!(lo <= hi, "Rng::range_i32 needs lo {lo} <= hi {hi}");
    let span = i64::from(hi) - i64::from(lo) + 1;
    match u32::try_from(span) {
      Ok(n) => offset(lo, u64::from(self.below(n))),
      // Only the full i32 range has 2^32 values.
      Err(_) => self.next_u32() as i32,
    }
  }

  /// A triangular integer from `lo` to `hi`, both included.
  ///
  /// Spec 2.8.1 and spec line 417: most likely at the midpoint,
  /// unlikely at the ends. The value is `lo + a + b` with `a` uniform in
  /// 0..=d/2 and `b` uniform in 0..=d-d/2, where `d = hi - lo`.
  ///
  /// # Panics
  ///
  /// When `lo` exceeds `hi`.
  pub fn triangular(&mut self, lo: i32, hi: i32) -> i32 {
    assert!(lo <= hi, "Rng::triangular needs lo {lo} <= hi {hi}");
    let d = u64::try_from(i64::from(hi) - i64::from(lo))
      .expect("hi >= lo, so the span is not negative");
    let half = d / 2;
    let a = self.below(span_u32(half));
    let b = self.below(span_u32(d - half));
    offset(lo, u64::from(a) + u64::from(b))
  }

  /// True with probability `p`: `next_f64() < p`.
  ///
  /// Always draws one value, so the stream advances the same way for
  /// every `p`.
  ///
  /// # Panics
  ///
  /// When `p` is outside [0, 1] or NaN.
  pub fn chance(&mut self, p: f64) -> bool {
    assert!(
      (0.0..=1.0).contains(&p),
      "Rng::chance needs p in [0, 1], got {p}"
    );
    self.next_f64() < p
  }
}

/// The splitmix64 finalizer: a fast bijective 64-bit mix.
///
/// Architecture section 4.9; used to seed noise fields and streams.
pub fn mix64(x: u64) -> u64 {
  let mut z = x;
  z = (z ^ (z >> MIX_SHIFTS[0])).wrapping_mul(MIX_MUL_A);
  z = (z ^ (z >> MIX_SHIFTS[1])).wrapping_mul(MIX_MUL_B);
  z ^ (z >> MIX_SHIFTS[2])
}

/// A 64-bit hash of (seed, salt, x, y, z) for per-block choices.
///
/// Architecture section 4.9: render variants and per-block streams.
pub fn hash_block(seed: i64, salt: u64, pos: BlockPos) -> u64 {
  let h = absorb(absorb(BLOCK_DOMAIN, seed as u64), salt);
  let h = absorb(absorb(h, coordinate(pos.x)), coordinate(pos.y));
  absorb(h, coordinate(pos.z))
}

/// Fold one more word into a running hash.
fn absorb(h: u64, v: u64) -> u64 {
  mix64((h ^ v).wrapping_add(SPLITMIX_GAMMA))
}

/// The bits of a coordinate as a hash word.
fn coordinate(c: i32) -> u64 {
  u64::from(c as u32)
}

/// The count of values in 0..=max, as a `below` bound.
fn span_u32(max: u64) -> u32 {
  u32::try_from(max + 1).expect("a half span of i32 fits in u32")
}

/// `lo + k`, where the caller guarantees the result fits in `i32`.
fn offset(lo: i32, k: u64) -> i32 {
  let k = i64::try_from(k).expect("offset fits in i64");
  i32::try_from(i64::from(lo) + k).expect("offset stays inside lo..=hi")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Draws per statistical test.
  const DRAWS: usize = 120_000;

  #[test]
  fn xoshiro256_star_star_matches_the_reference_vector() {
    let mut r = Rng { s: [1, 2, 3, 4] };
    let got: Vec<u64> = (0..6).map(|_| r.next_u64()).collect();
    let want = [
      11_520,
      0,
      1_509_978_240,
      1_215_971_899_390_074_240,
      1_216_172_134_540_287_360,
      607_988_272_756_665_600,
    ];
    assert_eq!(got, want);
  }

  #[test]
  fn splitmix64_matches_the_reference_vector() {
    assert_eq!(mix64(SPLITMIX_GAMMA), 0xE220_A839_7B1D_CDAF);
    let mut r = Rng::new(0);
    let got: Vec<u64> = (0..3).map(|_| r.next_u64()).collect();
    let want = [
      11_091_344_671_253_066_420,
      13_793_997_310_169_335_082,
      1_900_383_378_846_508_768,
    ];
    assert_eq!(got, want);
  }

  #[test]
  fn same_seed_same_stream_other_seed_other_stream() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    let mut c = Rng::new(43);
    let xs: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
    let ys: Vec<u64> = (0..8).map(|_| b.next_u64()).collect();
    let zs: Vec<u64> = (0..8).map(|_| c.next_u64()).collect();
    assert_eq!(xs, ys);
    assert_ne!(xs, zs);
  }

  #[test]
  fn fork_is_deterministic_and_salted() {
    let mut a = Rng::new(7);
    let mut b = Rng::new(7);
    let fa = a.fork(1);
    let fb = b.fork(1);
    assert_eq!(fa, fb);
    assert_eq!(a, b);
    let mut c = Rng::new(7);
    assert_ne!(c.fork(2), fa);
    assert_ne!(Rng::new(7), a);
  }

  #[test]
  fn for_chunk_depends_only_on_its_arguments() {
    let p = ChunkPos::new(-3, 12);
    let a = Rng::for_chunk(99, 5, p);
    assert_eq!(a, Rng::for_chunk(99, 5, p));
    assert_ne!(a, Rng::for_chunk(98, 5, p));
    assert_ne!(a, Rng::for_chunk(99, 6, p));
    assert_ne!(a, Rng::for_chunk(99, 5, ChunkPos::new(12, -3)));
    assert_ne!(a, Rng::for_chunk(99, 5, ChunkPos::new(-3, 13)));
  }

  #[test]
  fn hash_block_and_for_block_are_deterministic_and_spread() {
    let p = BlockPos::new(1, 64, -1);
    let h = hash_block(-5, 3, p);
    assert_eq!(h, hash_block(-5, 3, p));
    assert_ne!(h, hash_block(-5, 3, BlockPos::new(1, 65, -1)));
    assert_ne!(h, hash_block(-5, 4, p));
    assert_ne!(h, hash_block(5, 3, p));
    assert_ne!(h, hash_block(-5, 3, BlockPos::new(-1, 64, 1)));
    assert_eq!(Rng::for_block(-5, 3, p), Rng::new(h));
    let column = BlockPos::new(-3, 0, 12);
    assert_ne!(
      Rng::for_block(99, 5, column),
      Rng::for_chunk(99, 5, ChunkPos::new(-3, 12))
    );
  }

  #[test]
  fn floats_are_in_the_unit_interval() {
    let mut r = Rng::new(1);
    for _ in 0..DRAWS {
      let d = r.next_f64();
      assert!((0.0..1.0).contains(&d));
      let f = r.next_f32();
      assert!((0.0..1.0).contains(&f));
    }
  }

  #[test]
  fn below_stays_in_range_and_is_even() {
    let mut r = Rng::new(2);
    let mut counts = [0_usize; 6];
    for _ in 0..DRAWS {
      counts[r.below(6) as usize] += 1;
    }
    let mean = DRAWS / 6;
    for c in counts {
      assert!(c.abs_diff(mean) < mean / 20, "{counts:?}");
    }
    assert_eq!(r.below(1), 0);
  }

  #[test]
  #[should_panic(expected = "n > 0")]
  fn below_panics_on_zero() {
    Rng::new(3).below(0);
  }

  #[test]
  fn range_i32_includes_both_ends() {
    let mut r = Rng::new(4);
    let mut seen = [false; 5];
    for _ in 0..1_000 {
      let v = r.range_i32(-2, 2);
      assert!((-2..=2).contains(&v));
      seen[(v + 2) as usize] = true;
    }
    assert!(seen.into_iter().all(|s| s));
    assert_eq!(r.range_i32(9, 9), 9);
    let full = r.range_i32(i32::MIN, i32::MAX);
    assert!((i32::MIN..=i32::MAX).contains(&full));
  }

  #[test]
  #[should_panic(expected = "lo 1 <= hi 0")]
  fn range_i32_panics_when_lo_exceeds_hi() {
    Rng::new(5).range_i32(1, 0);
  }

  #[test]
  fn spec_2_8_1_triangular_range_is_inclusive() {
    let mut r = Rng::new(6);
    let (mut low, mut high) = (false, false);
    for _ in 0..DRAWS {
      let v = r.triangular(-64, 32);
      assert!((-64..=32).contains(&v));
      low |= v == -64;
      high |= v == 32;
    }
    assert!(low && high);
    assert_eq!(r.triangular(5, 5), 5);
    let wide = r.triangular(i32::MIN, i32::MAX);
    assert!((i32::MIN..=i32::MAX).contains(&wide));
  }

  #[test]
  fn spec_2_8_1_triangular_heights_peak_at_the_midpoint() {
    let mut r = Rng::new(7);
    let mut counts = [0_usize; 11];
    for _ in 0..DRAWS {
      counts[r.triangular(0, 10) as usize] += 1;
    }
    let peak = (0..11).max_by_key(|&i| counts[i]).expect("11 bins");
    assert_eq!(peak, 5, "{counts:?}");
    // Exact odds: 6 in 36 at the midpoint, 1 in 36 at each end.
    let mid = counts[5] as f64 / DRAWS as f64;
    let end = (counts[0] + counts[10]) as f64 / (2 * DRAWS) as f64;
    assert!((mid - 6.0 / 36.0).abs() < 0.01, "{counts:?}");
    assert!((end - 1.0 / 36.0).abs() < 0.005, "{counts:?}");
  }

  #[test]
  fn chance_matches_its_probability() {
    let mut r = Rng::new(8);
    assert!(!(0..1_000).any(|_| r.chance(0.0)));
    assert!((0..1_000).all(|_| r.chance(1.0)));
    let hits = (0..DRAWS).filter(|_| r.chance(0.25)).count();
    let rate = hits as f64 / DRAWS as f64;
    assert!((rate - 0.25).abs() < 0.01, "rate {rate}");
  }

  #[test]
  #[should_panic(expected = "p in [0, 1]")]
  fn chance_panics_above_1() {
    Rng::new(9).chance(1.5);
  }
}
