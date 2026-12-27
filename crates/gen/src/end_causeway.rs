//! EndCauseway: the way on foot from the arrival platform of the End to
//! the central island, a fixed structure of Obsidian with half steps
//! (R549).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, RockKind};
use haiku_core::{BlockPos, ChunkPos};
use haiku_world::Chunk;

use crate::end_island::{CENTRAL_RADIUS, CENTRAL_TOP};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The x of the most easterly column, the one beside the west edge of
/// the arrival platform: the arrival x of 100 (Spec 1.3.6 (L164)), less
/// the platform's reach of 2, less 1. The platform is no part of the
/// causeway.
const EAST_X: i32 = 97;

/// The layer of the platform's floor, one under the arrival y of 50
/// (Spec 1.3.6 (L164)). The causeway starts level with it.
const START_FLOOR: i32 = 49;

/// Lanes on each side of the middle lane, which is the arrival z of 0
/// (Spec 1.3.6 (L164)): the causeway is 3 wide (APPROX, R549).
const HALF_WIDTH: i32 = 1;

/// Level columns beside the platform before the first rise (APPROX,
/// R549).
const LANDING: i32 = 3;

/// The most blocks the edge of the central island lies from its radius:
/// the edge wobble of `end_terrain.rs` is at most 4.5, rounded up (R391).
const EDGE_MARGIN: i32 = 5;

/// The x of the most easterly column of the ramp.
const RAMP_EAST_X: i32 = EAST_X - LANDING;

/// The x of the most westerly column of the ramp, the first whose floor
/// is the island's top layer. Every column of the ramp rises half a
/// block, so two columns rise one block (APPROX, R549).
const RAMP_WEST_X: i32 = RAMP_EAST_X + 1 - 2 * (CENTRAL_TOP - START_FLOOR);

/// The x of the most westerly column. The deck runs this far into the
/// island, to where its top layer is stone whatever the edge noise says
/// (APPROX, R549).
const WEST_X: i32 = CENTRAL_RADIUS - EDGE_MARGIN - 1;

// The ramp must be at the island's top east of the widest edge of the
// island, or stone would stand in the walker's way, and the deck must
// lie west of the ramp. Checked at build time, so an edit to the island
// or to the figures above fails the build instead.
const _: () = assert!(RAMP_WEST_X >= CENTRAL_RADIUS + EDGE_MARGIN);
const _: () = assert!(WEST_X < RAMP_WEST_X);

/// The block of the floor (APPROX, R549: Obsidian, as the platform).
const FLOOR: BlockKind = BlockKind::Obsidian;

/// The block of a half step. Its default state is the bottom slab
/// (APPROX, R549: the catalog has no Obsidian slab, and Purpur is a rock
/// of the End (L1583)).
const HALF_STEP: BlockKind = BlockKind::RockSlab(RockKind::PurpurBlock);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The causeway of the End (R549).
///
/// The game description fixes the arrival point at (100, 50, 0) (L164),
/// and the exit stands on the centre of the central island (R538), whose
/// edge lies about 37 cells west of the platform and 15 blocks higher.
/// No document names a way between them, so this is APPROX: 3 lanes
/// wide along z 0, a landing of 3 columns level with the platform, a
/// ramp of 30 columns that each rise half a block, and a deck on the
/// island's top layer that runs into the island as far as its stone is
/// certain. Every rise is under the step height of 0.6 (L1938), so a
/// walker needs no jump.
///
/// It is one block thick and has no parapet, as the platform and the
/// island have none. The deck replaces whatever the terrain holds in
/// its cells, End Stone or air, and nothing over the causeway is
/// cleared (APPROX, R549).
///
/// Every cell is a function of nothing but the structure, so every chunk
/// that the causeway meets writes its own columns. A chunk generated
/// before R549 has none of it. The game writes the same cells into such
/// a chunk when it is loaded in the End (see `haiku_game`,
/// `session/end_exit.rs`), once: each chunk holds one keystone that
/// cannot be broken, and a chunk whose keystone stands is not written
/// again, so what a player changes on the causeway stays changed.
pub struct EndCauseway;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndCauseway {
  /// The block of a keystone (APPROX, R549): Warded Obsidian, the one
  /// block that looks as Obsidian and cannot be broken, moved or blown
  /// up. Its presence says that its chunk holds the causeway.
  pub const KEYSTONE: BlockKind = BlockKind::WardedObsidian;

  /// The floor block of the middle lane beside the arrival platform, the
  /// first block of the causeway a walker steps on.
  pub fn head() -> BlockPos {
    BlockPos::new(EAST_X, START_FLOOR, 0)
  }

  /// The height of the walking surface of column `x` in half blocks
  /// above layer 0: level with the platform on the landing, one more
  /// with every column of the ramp, and the island's top from there on.
  fn surface_halves(x: i32) -> i32 {
    let low = 2 * (START_FLOOR + 1);
    let high = 2 * (CENTRAL_TOP + 1);
    (low + (RAMP_EAST_X + 1 - x)).clamp(low, high)
  }

  /// The layer of the floor block of column `x`.
  fn floor_layer(x: i32) -> i32 {
    EndCauseway::surface_halves(x) / 2 - 1
  }

  /// Whether column `x` holds a half step on its floor block.
  fn has_half_step(x: i32) -> bool {
    EndCauseway::surface_halves(x) % 2 == 1
  }

  /// The keystones, one for each chunk the causeway lies in: the floor
  /// block of the chunk's most easterly column, on its lane of least z
  /// (APPROX, R549).
  pub fn keystones() -> Vec<BlockPos> {
    let mut out: Vec<BlockPos> = Vec::new();
    for x in (WEST_X..=EAST_X).rev() {
      for z in -HALF_WIDTH..=HALF_WIDTH {
        let p = BlockPos::new(x, EndCauseway::floor_layer(x), z);
        if !out.iter().any(|k| k.chunk() == p.chunk()) {
          out.push(p);
        }
      }
    }
    out
  }

  /// Every cell of the causeway with the kind of block it holds, column
  /// by column from the platform to the island: the floor block, and
  /// the half step on it where the column has one.
  pub fn cells() -> Vec<(BlockPos, BlockKind)> {
    let keys = EndCauseway::keystones();
    let mut out = Vec::new();
    for x in (WEST_X..=EAST_X).rev() {
      let floor = EndCauseway::floor_layer(x);
      for z in -HALF_WIDTH..=HALF_WIDTH {
        let p = BlockPos::new(x, floor, z);
        let kind = if keys.contains(&p) {
          EndCauseway::KEYSTONE
        } else {
          FLOOR
        };
        out.push((p, kind));
        if EndCauseway::has_half_step(x) {
          out.push((BlockPos::new(x, floor + 1, z), HALF_STEP));
        }
      }
    }
    out
  }

  /// Writes the cells of the causeway that lie in `chunk`.
  ///
  /// # Panics
  ///
  /// When the catalog lacks one of the three blocks, which
  /// `Content::build` rules out.
  pub(crate) fn write(chunk: &mut Chunk, c: &Content) {
    let pos: ChunkPos = chunk.pos;
    for (p, kind) in EndCauseway::cells() {
      if p.chunk() != pos {
        continue;
      }
      let lx = u8::try_from(p.x - pos.min_block_x())
        .expect("a cell of the chunk has a local x");
      let lz = u8::try_from(p.z - pos.min_block_z())
        .expect("a cell of the chunk has a local z");
      chunk.set_raw(lx, p.y, lz, c.blocks.default_state(kind), c);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::BlockStateId;

  use super::*;
  use crate::end_island::EndIsland;
  use crate::end_terrain::EndTerrain;

  /// The most the edge noise moves the island's edge, in blocks: 3.0
  /// blocks for each unit of a noise of at most 1.5 (`end_terrain.rs`).
  const WOBBLE: f64 = 4.5;

  /// The chunks of the causeway in the generated End of `seed`.
  fn chunks(seed: i64) -> Vec<Chunk> {
    let c = Content::get();
    let terrain = EndTerrain::new(seed);
    EndCauseway::keystones()
      .into_iter()
      .map(|k| terrain.generate(k.chunk(), c))
      .collect()
  }

  /// The block at the world cell `p`, which lies in one of `chunks`.
  fn block_at(chunks: &[Chunk], p: BlockPos) -> BlockStateId {
    let pos = p.chunk();
    let chunk = chunks
      .iter()
      .find(|ch| ch.pos == pos)
      .unwrap_or_else(|| panic!("{p:?} lies in none of the chunks"));
    chunk.block(
      u8::try_from(p.x - pos.min_block_x()).expect("local x"),
      p.y,
      u8::try_from(p.z - pos.min_block_z()).expect("local z"),
    )
  }

  #[test]
  fn r549_the_causeway_is_3_wide_from_the_platform_to_the_island() {
    assert_eq!(EndCauseway::head(), BlockPos::new(97, 49, 0));
    let cells = EndCauseway::cells();
    let steps = cells.iter().filter(|(_, k)| *k == HALF_STEP).count();
    assert_eq!(cells.len(), 177);
    assert_eq!(steps, 45);
    for z in -1..=1 {
      for x in 54..=97 {
        let floors = cells
          .iter()
          .filter(|(p, k)| p.x == x && p.z == z && *k != HALF_STEP)
          .count();
        assert_eq!(floors, 1, "one floor block in column {x}, {z}");
      }
    }
    for (i, (p, _)) in cells.iter().enumerate() {
      assert!((54..=97).contains(&p.x), "{p:?}");
      assert!((-1..=1).contains(&p.z), "{p:?}");
      assert!(!cells[i + 1..].iter().any(|(q, _)| q == p), "{p:?} twice");
    }
  }

  #[test]
  fn r549_every_rise_is_half_a_block_and_none_goes_down() {
    // In half blocks: 100 is the platform's standing level of 50, and
    // 130 is the island's of 65.
    assert_eq!(EndCauseway::surface_halves(97), 100);
    assert_eq!(EndCauseway::surface_halves(95), 100);
    assert_eq!(EndCauseway::surface_halves(94), 101);
    assert_eq!(EndCauseway::surface_halves(66), 129);
    assert_eq!(EndCauseway::surface_halves(65), 130);
    assert_eq!(EndCauseway::surface_halves(54), 130);
    for x in 54..97 {
      let here = EndCauseway::surface_halves(x);
      let rise = here - EndCauseway::surface_halves(x + 1);
      assert!(rise == 0 || rise == 1, "{rise} half blocks up at {x}");
    }
    // The cells give that surface: the top of the half step where a
    // column has one, else the top of the floor block.
    for (p, kind) in EndCauseway::cells() {
      let surface = EndCauseway::surface_halves(p.x);
      if kind == HALF_STEP {
        assert_eq!(2 * p.y + 1, surface, "{p:?}");
      } else if EndCauseway::has_half_step(p.x) {
        assert_eq!(2 * (p.y + 1) + 1, surface, "{p:?}");
      } else {
        assert_eq!(2 * (p.y + 1), surface, "{p:?}");
      }
    }
  }

  #[test]
  fn r549_the_ramp_is_clear_of_the_island_and_the_deck_lands_on_it() {
    let island = EndIsland::CENTRAL;
    // At its widest the island meets no cell of the landing or the
    // ramp, and none of the 4 cells over each.
    for (p, _) in EndCauseway::cells() {
      if p.x < RAMP_WEST_X {
        continue;
      }
      for up in 0..=4 {
        let stone = island.is_solid(p.x, p.y + up, p.z, WOBBLE);
        assert!(!stone, "island stone at {p:?}, {up} up");
      }
    }
    // At its narrowest the island's top is stone on the three lanes from
    // the end of the deck to the base of the exit, and at its widest
    // nothing stands on that top.
    for z in -1..=1 {
      for x in 3..WEST_X {
        assert!(island.is_solid(x, CENTRAL_TOP, z, -WOBBLE), "{x}, {z}");
        assert!(!island.is_solid(x, CENTRAL_TOP + 1, z, WOBBLE));
      }
    }
  }

  #[test]
  fn r549_each_chunk_of_the_causeway_has_one_keystone() {
    let keys = EndCauseway::keystones();
    let expected = [
      BlockPos::new(97, 49, -1),
      BlockPos::new(97, 49, 0),
      BlockPos::new(95, 49, -1),
      BlockPos::new(95, 49, 0),
      BlockPos::new(79, 57, -1),
      BlockPos::new(79, 57, 0),
      BlockPos::new(63, 64, -1),
      BlockPos::new(63, 64, 0),
    ];
    assert_eq!(keys, expected);
    for (p, kind) in EndCauseway::cells() {
      let here = keys.iter().filter(|k| k.chunk() == p.chunk()).count();
      assert_eq!(here, 1, "the chunk of {p:?}");
      let is_key = keys.contains(&p);
      assert_eq!(kind == EndCauseway::KEYSTONE, is_key, "{p:?}");
      assert!(is_key || kind == FLOOR || kind == HALF_STEP, "{p:?}");
    }
  }

  #[test]
  fn r549_the_generator_writes_the_causeway_with_room_to_walk() {
    let c = Content::get();
    for seed in [1_i64, 1234] {
      let made = chunks(seed);
      for (p, kind) in EndCauseway::cells() {
        let state = c.blocks.default_state(kind);
        assert_eq!(block_at(&made, p), state, "{p:?} of seed {seed}");
      }
      // Three free cells over the surface of every column.
      for z in -1..=1 {
        for x in 54..=97 {
          let surface = EndCauseway::surface_halves(x);
          let first = surface / 2 + surface % 2;
          for y in first..first + 3 {
            let p = BlockPos::new(x, y, z);
            assert_eq!(block_at(&made, p), BlockStateId::AIR, "{p:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r549_a_chunk_away_from_the_causeway_holds_none_of_it() {
    let c = Content::get();
    let ours = [FLOOR, EndCauseway::KEYSTONE, HALF_STEP]
      .map(|k| c.blocks.default_state(k));
    let terrain = EndTerrain::new(3);
    let away = [
      ChunkPos::new(2, 0),
      ChunkPos::new(7, 0),
      ChunkPos::new(5, 1),
      ChunkPos::new(5, -2),
    ];
    for pos in away {
      let chunk = terrain.generate(pos, c);
      for y in 0..256 {
        for lz in 0..16 {
          for lx in 0..16 {
            let b = chunk.block(lx, y, lz);
            assert!(!ours.contains(&b), "{pos:?}: {lx}, {y}, {lz}");
          }
        }
      }
    }
  }
}
