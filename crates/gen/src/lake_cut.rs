//! LakeCut: one column of the bank of a surface lava lake, where higher
//! ground is cut away to meet the lava (R657).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, Content};
use haiku_core::{BlockPos, ChunkPos};
use haiku_world::{ChunkRegion, HeightmapKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Blocks of soil that come down with the ground: the top block and the
/// three under it (APPROX, R657: the surface depth of L688 is about 3).
const SOIL: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A column beside the rim of a surface lake whose ground is too high.
///
/// Both heights are pure functions of the seed, so every chunk knows the
/// same cuts, whichever of them is made first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LakeCut {
  /// The column, in block coordinates.
  pub(crate) x: i32,
  /// The column, in block coordinates.
  pub(crate) z: i32,
  /// The Y of the top block that the terrain has here.
  pub(crate) ground: i32,
  /// The Y of the top block that is left.
  pub(crate) limit: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LakeCut {
  /// The chunk that holds the column.
  pub(crate) fn chunk(&self) -> ChunkPos {
    BlockPos::new(self.x, 0, self.z).chunk()
  }

  /// Cuts the column down to its limit and lays its soil there, so grass
  /// is still grass and sand is still sand.
  ///
  /// No soil is laid in a hole that a cave has left.
  pub(crate) fn write(&self, region: &mut ChunkRegion) {
    let content = region.content();
    let at = |y: i32| BlockPos::new(self.x, y, self.z);
    let soil: Vec<BlockStateId> = (0..SOIL)
      .map(|down| region.block(at(self.ground - down)))
      .collect();
    open_to_sky(region, self.x, self.z, self.limit);
    for (down, state) in (0..SOIL).zip(soil) {
      let pos = at(self.limit - down);
      if is_open(content, state) || is_open(content, region.block(pos)) {
        return;
      }
      region.set_block(pos, state);
    }
  }
}

/// Clears the column (`x`, `z`) of `region` from over the block at `top` up
/// to the sky.
pub(crate) fn open_to_sky(
  region: &mut ChunkRegion,
  x: i32,
  z: i32,
  top: i32,
) {
  let over = region.height(HeightmapKind::WorldSurface, x, z);
  for y in (top + 1..over).rev() {
    region.set_block(BlockPos::new(x, y, z), BlockStateId::AIR);
  }
}

/// Whether `state` is no ground: air or a fluid.
fn is_open(content: &Content, state: BlockStateId) -> bool {
  matches!(
    content.blocks.kind_of(state),
    BlockKind::Air | BlockKind::Water | BlockKind::Lava
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::LakeCut;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// Nine chunks of stone up to Y 76 with dirt up to 79 and grass at 80,
  /// but for the cells of the column (5, 5) that `cave` names, which are
  /// air.
  fn hill(cave: &[i32]) -> ChunkRegion {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in 60..=80 {
              let kind = match y {
                80 => BlockKind::GrassBlock,
                77..=79 => BlockKind::Dirt,
                _ => BlockKind::Rock(RockKind::Stone),
              };
              let holed = (lx, lz) == (5, 5) && cave.contains(&y);
              if !holed {
                chunk.set_raw(lx, y, lz, c.blocks.default_state(kind), c);
              }
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  /// The blocks of the column (5, 5) of `region` at the heights `ys`.
  fn column(region: &ChunkRegion, ys: &[i32]) -> Vec<BlockKind> {
    let kinds = &region.content().blocks;
    ys.iter()
      .map(|&y| kinds.kind_of(region.block(BlockPos::new(5, y, 5))))
      .collect()
  }

  /// The cut of the column (5, 5) from Y 80 down to `limit`.
  fn cut_to(limit: i32) -> LakeCut {
    LakeCut {
      x: 5,
      z: 5,
      ground: 80,
      limit,
    }
  }

  #[test]
  fn r657_a_cut_column_keeps_its_soil() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let (grass, dirt) = (BlockKind::GrassBlock, BlockKind::Dirt);
    // A deep cut, and one that is lower by less than the soil is thick.
    for limit in [70, 78] {
      let mut region = hill(&[]);
      cut_to(limit).write(&mut region);
      let ys: Vec<i32> = (limit - 4..=80).rev().collect();
      let got = column(&region, &ys);
      let bare = (80 - limit) as usize;
      assert!(got[..bare].iter().all(|k| *k == BlockKind::Air), "{got:?}");
      let ground = [grass, dirt, dirt, dirt, stone];
      assert_eq!(got[bare..], ground, "down to {limit}");
    }
  }

  #[test]
  fn r657_no_soil_hangs_over_a_cave() {
    // A cave under the hill comes to light: its floor stays as it is.
    let mut region = hill(&[69, 70]);
    cut_to(70).write(&mut region);
    let stone = BlockKind::Rock(RockKind::Stone);
    let got = column(&region, &[71, 70, 69, 68]);
    let air = BlockKind::Air;
    assert_eq!(got, [air, air, air, stone]);
  }
}
