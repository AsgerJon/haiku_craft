//! EndExit: the way out of the End, a small fixed structure of bedrock
//! with End Portal cells on the central island (R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content};
use haiku_core::{BlockPos, ChunkPos};
use haiku_world::Chunk;

use crate::end_island::CENTRAL_TOP;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the side of the bedrock base: 5 by 5 cells (APPROX, R538).
const BASE_REACH: i32 = 2;

/// Half the side of the portal: 3 by 3 cells (APPROX, R538).
const PORTAL_REACH: i32 = 1;

/// The height of the four corner pillars above the base, in cells
/// (APPROX, R538).
const PILLAR_HEIGHT: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The exit portal of the End (R538).
///
/// The End had no way out. The design (13.5) speaks of "the final
/// dimension's exit" and gives no shape and no place, so this is APPROX:
/// on the centre of the central island, whose flat top is layer
/// `CENTRAL_TOP`, a 5 by 5 frame of bedrock replaces the top layer, four
/// bedrock pillars of 4 cells stand on its corners, and 3 by 3 End Portal
/// cells lie in its middle, so that a walker steps down into them from any
/// side. Every cell is a function of nothing but the structure, so every
/// chunk that the structure meets writes its own columns.
///
/// The portal is sunk into the floor, with bedrock under it (R673). Until
/// then it lay on the base, and since it is a thin sheet (R662) one looked
/// under it from the side. The owner: "the sides of the portal blocks
/// should never be exposed like that. It should be submerged".
///
/// A chunk generated before R538 has none of it, and one from before R673
/// has the portal one layer higher. The game writes the same cells into such
/// a chunk when it is loaded in the End (see `haiku_game`,
/// `session/end_exit.rs`), so the lists of cells are public.
pub struct EndExit;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndExit {
  /// The cell in the middle of the portal, in the top layer of the island.
  pub fn centre() -> BlockPos {
    BlockPos::new(0, CENTRAL_TOP, 0)
  }

  /// The nine End Portal cells.
  pub fn portal_cells() -> Vec<BlockPos> {
    let mut out = Vec::with_capacity(9);
    for z in -PORTAL_REACH..=PORTAL_REACH {
      for x in -PORTAL_REACH..=PORTAL_REACH {
        out.push(BlockPos::new(x, CENTRAL_TOP, z));
      }
    }
    out
  }

  /// The nine cells over the portal, in which it lay until R673.
  pub fn cells_over() -> Vec<BlockPos> {
    let cells = EndExit::portal_cells().into_iter();
    cells.map(|p| p.add(0, 1, 0)).collect()
  }

  /// The bedrock cells: the frame, the floor under the portal, and the four
  /// pillars.
  pub fn bedrock_cells() -> Vec<BlockPos> {
    let mut out = Vec::new();
    for z in -BASE_REACH..=BASE_REACH {
      for x in -BASE_REACH..=BASE_REACH {
        let under = x.abs().max(z.abs()) <= PORTAL_REACH;
        out.push(BlockPos::new(x, CENTRAL_TOP - i32::from(under), z));
      }
    }
    for (x, z) in [
      (-BASE_REACH, -BASE_REACH),
      (BASE_REACH, -BASE_REACH),
      (-BASE_REACH, BASE_REACH),
      (BASE_REACH, BASE_REACH),
    ] {
      for up in 1..=PILLAR_HEIGHT {
        out.push(BlockPos::new(x, CENTRAL_TOP + up, z));
      }
    }
    out
  }

  /// Writes the cells of the exit that lie in `chunk`.
  ///
  /// # Panics
  ///
  /// When the catalog lacks Bedrock or the End Portal, which
  /// `Content::build` rules out.
  pub(crate) fn write(chunk: &mut Chunk, c: &Content) {
    let pos: ChunkPos = chunk.pos;
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    let cells = EndExit::bedrock_cells()
      .into_iter()
      .map(|p| (p, bedrock))
      .chain(EndExit::portal_cells().into_iter().map(|p| (p, portal)));
    for (p, state) in cells {
      if p.chunk() != pos {
        continue;
      }
      let lx = u8::try_from(p.x - pos.min_block_x())
        .expect("a cell of the chunk has a local x");
      let lz = u8::try_from(p.z - pos.min_block_z())
        .expect("a cell of the chunk has a local z");
      chunk.set_raw(lx, p.y, lz, state, c);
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
  use crate::end_terrain::EndTerrain;

  /// The four chunks around the origin.
  fn chunks() -> [ChunkPos; 4] {
    [
      ChunkPos::new(-1, -1),
      ChunkPos::new(0, -1),
      ChunkPos::new(-1, 0),
      ChunkPos::new(0, 0),
    ]
  }

  /// The block at the world cell `p` of the generated End.
  fn block_at(seed: i64, p: BlockPos) -> BlockStateId {
    let c = Content::get();
    let chunk = EndTerrain::new(seed).generate(p.chunk(), c);
    let pos = p.chunk();
    chunk.block(
      u8::try_from(p.x - pos.min_block_x()).expect("local x"),
      p.y,
      u8::try_from(p.z - pos.min_block_z()).expect("local z"),
    )
  }

  #[test]
  fn r538_the_exit_has_nine_portal_cells_on_a_base_of_bedrock() {
    let c = Content::get();
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    assert_eq!(EndExit::portal_cells().len(), 9);
    for seed in [1_i64, 1234] {
      for p in EndExit::portal_cells() {
        assert_eq!(block_at(seed, p), portal, "{p:?} of seed {seed}");
        let under = BlockPos::new(p.x, p.y - 1, p.z);
        assert_eq!(block_at(seed, under), bedrock, "{under:?}");
      }
      for p in EndExit::bedrock_cells() {
        assert_eq!(block_at(seed, p), bedrock, "{p:?} of seed {seed}");
      }
    }
  }

  #[test]
  fn r673_the_portal_lies_in_the_floor_and_its_sides_are_covered() {
    let c = Content::get();
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    for p in EndExit::portal_cells() {
      let above = p.add(0, 1, 0);
      assert_eq!(block_at(7, above), BlockStateId::AIR, "{above:?}");
      for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let beside = block_at(7, p.add(x, 0, z));
        let info = c.blocks.info(beside);
        let whole =
          info.flags.contains(haiku_content::StateFlags::FULL_CUBE);
        assert!(beside == portal || whole, "an open side at {p:?}");
      }
    }
    // The cells between the pillars on the frame are open to walk in from
    // every side.
    for (x, z) in [(0, 2), (0, -2), (2, 0), (-2, 0)] {
      let step = BlockPos::new(x, CENTRAL_TOP + 1, z);
      assert_eq!(block_at(7, step), BlockStateId::AIR, "{step:?}");
    }
  }

  #[test]
  fn r538_every_chunk_that_the_exit_meets_writes_its_own_columns() {
    let c = Content::get();
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    let mut found = 0;
    for pos in chunks() {
      let mut chunk = EndTerrain::new(3).generate(pos, c);
      EndExit::write(&mut chunk, c);
      for p in EndExit::bedrock_cells() {
        if p.chunk() == pos {
          found += 1;
          let lx = u8::try_from(p.x - pos.min_block_x()).expect("x");
          let lz = u8::try_from(p.z - pos.min_block_z()).expect("z");
          assert_eq!(chunk.block(lx, p.y, lz), bedrock);
        }
      }
    }
    assert_eq!(found, EndExit::bedrock_cells().len(), "no cell is lost");
  }

  #[test]
  fn r538_a_chunk_away_from_the_exit_is_untouched() {
    let c = Content::get();
    let pos = ChunkPos::new(3, 3);
    let plain = EndTerrain::new(3).generate(pos, c);
    let mut again = EndTerrain::new(3).generate(pos, c);
    EndExit::write(&mut again, c);
    assert_eq!(plain, again);
  }
}
