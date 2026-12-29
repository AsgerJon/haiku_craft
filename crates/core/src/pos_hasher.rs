//! PosHasher: the fast hasher of the maps that are keyed by a position,
//! and the names of those maps (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The factor that spreads each word over the 64 bits of the state: the
/// odd 64-bit golden ratio, as in `rng.rs`. APPROX: our own choice, as
/// no document names a hash.
const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;

/// The rotation of the state before the next word goes in, so that equal
/// words at different places do not cancel out. APPROX: worked out over
/// squares of 69 by 69 chunks, sections and blocks near the origin and at
/// the world limit; it fills as many places of a table as a random draw.
const WORD_TURN: u32 = 23;

/// The rotation of the finished state. A product mixes its high bits
/// best, and a table picks the place of a key from the low bits, so the
/// high ones go there. APPROX: worked out with `WORD_TURN`.
const LAST_TURN: u32 = 26;

/// The bytes of one word of the state.
const WORD_BYTES: usize = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A hasher for `ChunkPos`, `SectionPos` and `BlockPos` keys: one
/// exclusive or, one multiplication and one rotation for each coordinate
/// (R584).
///
/// The hasher of the standard library withstands keys that an attacker
/// picks, and costs several times as much. The keys here are places in the
/// player's own world. The same key has the same hash in every run, but
/// the order in which a map lists its keys still follows from what was
/// put in and taken out before. So nothing may depend on that order: code
/// that lists a map sorts what it gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PosHasher {
  /// The words so far, mixed.
  state: u64,
}

/// A `HashMap` keyed by a position. `PosMap::default()` makes an empty one.
pub type PosMap<K, V> = HashMap<K, V, BuildHasherDefault<PosHasher>>;

/// A `HashSet` of positions. `PosSet::default()` makes an empty one.
pub type PosSet<K> = HashSet<K, BuildHasherDefault<PosHasher>>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PosHasher {
  /// Mixes one word into the state.
  fn mix(&mut self, word: u64) {
    self.state =
      (self.state.rotate_left(WORD_TURN) ^ word).wrapping_mul(SPREAD);
  }
}

impl Hasher for PosHasher {
  /// Mixes `bytes` in, eight at a time. The positions do not come this
  /// way; the block id beside a position in a key does.
  fn write(&mut self, bytes: &[u8]) {
    for part in bytes.chunks(WORD_BYTES) {
      let mut word = [0_u8; WORD_BYTES];
      word[..part.len()].copy_from_slice(part);
      self.mix(u64::from_le_bytes(word));
    }
  }

  fn write_i32(&mut self, coordinate: i32) {
    self.mix(u64::from(coordinate as u32));
  }

  fn finish(&self) -> u64 {
    self.state.rotate_left(LAST_TURN)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{BlockPos, ChunkPos, SectionPos};
  use std::hash::{BuildHasher, Hash};

  /// The chunks along a side of the land that is loaded at a render
  /// distance of 32: 32 and the margin of 2 on both sides of the player.
  const SIDE: i32 = 69;

  /// The places of the table that holds `SIDE` by `SIDE` chunks: the
  /// power of two above 4,761 keys and the eighth that stays free.
  const PLACES: u64 = 8_192;

  /// The places that the chunks of such a square must at least fill. A
  /// random draw fills about 3,625 of them.
  const FILLED: usize = 3_300;

  /// The hash of `key` in a map of positions.
  fn hash_of(key: impl Hash) -> u64 {
    BuildHasherDefault::<PosHasher>::default().hash_one(key)
  }

  #[test]
  fn r584_the_hash_of_a_position_is_the_same_in_every_run() {
    assert_eq!(hash_of(ChunkPos::new(0, 0)), 0);
    let at = ChunkPos::new(-3, 7);
    assert_eq!(hash_of(at), 0x6C13_E2E8_03AA_CB10);
    let block = BlockPos::new(1, -64, 30_000_000);
    assert_eq!(hash_of(block), 0xEC93_46AC_1223_A794);
    let section = SectionPos { x: 1, y: -64, z: 30_000_000 };
    assert_eq!(hash_of(section), hash_of(block), "the same numbers");
  }

  #[test]
  fn r584_a_square_of_loaded_chunks_is_spread_over_the_table() {
    // Round the origin, and at the edge of the world (L57).
    for corner in [ChunkPos::new(-34, -34), ChunkPos::new(1_874_931, -34)] {
      let mut hashes = HashSet::new();
      let mut places = HashSet::new();
      for x in 0..SIDE {
        for z in 0..SIDE {
          let hash = hash_of(ChunkPos::new(corner.x + x, corner.z + z));
          hashes.insert(hash);
          places.insert(hash % PLACES);
        }
      }
      assert_eq!(hashes.len(), 4_761, "two chunks share a hash");
      assert!(places.len() > FILLED, "only {} places", places.len());
    }
  }

  #[test]
  fn r584_the_order_and_the_length_of_a_key_count() {
    assert_ne!(hash_of(ChunkPos::new(1, 2)), hash_of(ChunkPos::new(2, 1)));
    let at = BlockPos::new(4, 5, 6);
    assert_ne!(hash_of((at, 1_u16)), hash_of((at, 2_u16)));
    assert_ne!(hash_of((at, 1_u16)), hash_of(at));
    let long = [1_u8, 2, 3, 4, 5, 6, 7, 8, 9];
    let mut whole = PosHasher::default();
    whole.write(&long);
    let mut cut = PosHasher::default();
    cut.write(&long[..8]);
    assert_ne!(whole.finish(), cut.finish(), "the ninth byte counts");
  }

  #[test]
  fn r584_a_map_of_positions_finds_what_was_put_in() {
    let mut map: PosMap<ChunkPos, i32> = PosMap::default();
    for x in -40..40 {
      for z in -40..40 {
        map.insert(ChunkPos::new(x, z), x * 100 + z);
      }
    }
    assert_eq!(map.len(), 6_400);
    assert_eq!(map.get(&ChunkPos::new(-40, 39)), Some(&-3_961));
    assert_eq!(map.remove(&ChunkPos::new(0, 0)), Some(0));
    assert!(!map.contains_key(&ChunkPos::new(0, 0)));
    assert!(!map.contains_key(&ChunkPos::new(40, 0)));
  }
}
