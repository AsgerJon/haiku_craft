//! ChunkRegion: the nine chunks around one, lent out for decoration.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArrowFill, ChestLoot, Chunk, HeightmapKind};
use haiku_content::{Biome, BlockStateId, Content};
use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks per region side: the centre and one ring (architecture 4.6).
const SIDE: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The 3 by 3 chunks around `center`, taken out of the world with
/// `World::take_region` and returned with `World::put_region`.
///
/// Writes are raw (`Chunk::set_raw`): no light or neighbour work, since
/// decoration writes only into chunks that are not yet `Full`
/// (architecture 4.6).
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkRegion {
  center: ChunkPos,
  chunks: Vec<Chunk>,
  content: &'static Content,
  pending_chests: Vec<(BlockPos, ChestLoot)>,
  pending_arrows: Vec<(BlockPos, ArrowFill)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkRegion {
  /// A region from nine chunks in `region_order` order.
  ///
  /// # Panics
  ///
  /// When a chunk is missing or out of place.
  pub(crate) fn new(
    center: ChunkPos,
    chunks: Vec<Chunk>,
    content: &'static Content,
  ) -> ChunkRegion {
    let order = region_order(center);
    assert_eq!(chunks.len(), order.len(), "a region holds 9 chunks");
    for (c, want) in chunks.iter().zip(order) {
      assert_eq!(c.pos, want, "region chunk out of place");
    }
    ChunkRegion {
      center,
      chunks,
      content,
      pending_chests: Vec::new(),
      pending_arrows: Vec::new(),
    }
  }

  /// The nine chunks, giving them back to the world.
  pub(crate) fn into_chunks(self) -> Vec<Chunk> {
    self.chunks
  }

  /// The centre chunk's position.
  pub fn center(&self) -> ChunkPos {
    self.center
  }

  /// Whether `pos` lies in the region's columns and height range.
  pub fn contains(&self, pos: BlockPos) -> bool {
    self.slot(pos.chunk()).is_some()
      && self.chunks[0].heights().contains_y(pos.y)
  }

  /// The state at `pos`; air outside the height range.
  ///
  /// # Panics
  ///
  /// When the column lies outside the region.
  pub fn block(&self, pos: BlockPos) -> BlockStateId {
    let chunk = self.chunk_of(pos);
    if !chunk.heights().contains_y(pos.y) {
      return BlockStateId::AIR;
    }
    let (lx, lz) = local(pos);
    chunk.block(lx, pos.y, lz)
  }

  /// Writes `s` at `pos` raw and returns the old state.
  ///
  /// # Panics
  ///
  /// When `pos` is not `contains`ed.
  pub fn set_block(
    &mut self,
    pos: BlockPos,
    s: BlockStateId,
  ) -> BlockStateId {
    assert!(self.contains(pos), "{pos:?} is outside the region");
    let i = self.slot(pos.chunk()).expect("contained");
    let (lx, lz) = local(pos);
    let content = self.content;
    self.chunks[i].set_raw(lx, pos.y, lz, s, content)
  }

  /// The heightmap top of column (`x`, `z`).
  ///
  /// # Panics
  ///
  /// When the column lies outside the region.
  pub fn height(&self, kind: HeightmapKind, x: i32, z: i32) -> i32 {
    let pos = BlockPos::new(x, 0, z);
    let (lx, lz) = local(pos);
    self.chunk_of(pos).height(kind, lx, lz)
  }

  /// The biome at `pos`.
  ///
  /// # Panics
  ///
  /// When the column lies outside the region.
  pub fn biome(&self, pos: BlockPos) -> Biome {
    let (lx, lz) = local(pos);
    self.chunk_of(pos).biome(lx, lz)
  }

  /// The centre chunk, writable (to set its status).
  ///
  /// # Panics
  ///
  /// Only when the centre has no slot in the region. `new` checks the
  /// nine chunks against the ones around the centre, so this never
  /// happens for a region made by `new`.
  pub fn center_chunk_mut(&mut self) -> &mut Chunk {
    let i = self.slot(self.center).expect("the centre is in the region");
    &mut self.chunks[i]
  }

  /// The catalog the region's states resolve against.
  pub fn content(&self) -> &'static Content {
    self.content
  }

  /// Records a chest at `pos` that `loot` fills once its chunk is
  /// decorated (Spec 3.14.4, L1372; R572). Generation records the chest
  /// here because the loot tables live outside the generator.
  pub fn push_pending_chest(&mut self, pos: BlockPos, loot: ChestLoot) {
    self.pending_chests.push((pos, loot));
  }

  /// Takes every pending chest, in the order they were recorded, and
  /// leaves the region with none.
  pub fn take_pending_chests(&mut self) -> Vec<(BlockPos, ChestLoot)> {
    std::mem::take(&mut self.pending_chests)
  }

  /// Records the fixed arrows of the dispenser at `pos`, which the session
  /// writes once its chunk is decorated (R359, R572). A fixed content is
  /// not loot: the fill names the arrows, and no table rolls them.
  pub fn push_pending_arrows(&mut self, pos: BlockPos, fill: ArrowFill) {
    self.pending_arrows.push((pos, fill));
  }

  /// Takes every pending arrow fill, in the order they were recorded, and
  /// leaves the region with none (R359).
  pub fn take_pending_arrows(&mut self) -> Vec<(BlockPos, ArrowFill)> {
    std::mem::take(&mut self.pending_arrows)
  }

  /// The slot of chunk `c`, or `None` outside the region.
  fn slot(&self, c: ChunkPos) -> Option<usize> {
    let dx = c.x - self.center.x + 1;
    let dz = c.z - self.center.z + 1;
    if (0..SIDE).contains(&dx) && (0..SIDE).contains(&dz) {
      Some((dz * SIDE + dx) as usize)
    } else {
      None
    }
  }

  /// The chunk holding column `pos`.
  ///
  /// # Panics
  ///
  /// When the column lies outside the region.
  fn chunk_of(&self, pos: BlockPos) -> &Chunk {
    let i = self
      .slot(pos.chunk())
      .unwrap_or_else(|| panic!("{pos:?} is outside the region"));
    &self.chunks[i]
  }
}

/// The nine chunk positions of the region around `center`, row by row
/// from the north-west corner.
pub(crate) fn region_order(center: ChunkPos) -> Vec<ChunkPos> {
  let mut out = Vec::with_capacity((SIDE * SIDE) as usize);
  for dz in -1..=1 {
    for dx in -1..=1 {
      out.push(ChunkPos::new(center.x + dx, center.z + dz));
    }
  }
  out
}

/// The local column of `pos` within its chunk.
fn local(pos: BlockPos) -> (u8, u8) {
  (
    pos.x.rem_euclid(CHUNK_WIDTH) as u8,
    pos.z.rem_euclid(CHUNK_WIDTH) as u8,
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::BlockKind;
  use haiku_core::DimensionHeights;

  fn region() -> ChunkRegion {
    let center = ChunkPos::new(2, -1);
    let chunks = region_order(center)
      .into_iter()
      .map(|p| Chunk::new(p, DimensionHeights::OVERWORLD))
      .collect();
    ChunkRegion::new(center, chunks, Content::get())
  }

  #[test]
  fn r359_pending_arrows_are_taken_once_in_order() {
    let mut r = region();
    let (a, b) = (BlockPos::new(1, 2, 3), BlockPos::new(4, 5, 6));
    r.push_pending_arrows(a, ArrowFill::new(2, 4));
    r.push_pending_arrows(b, ArrowFill::new(1, 7));
    let taken = r.take_pending_arrows();
    assert_eq!(
      taken,
      vec![(a, ArrowFill::new(2, 4)), (b, ArrowFill::new(1, 7))]
    );
    assert!(r.take_pending_arrows().is_empty(), "taken once");
  }

  #[test]
  fn contains_the_3_by_3_columns_and_heights() {
    let r = region();
    assert!(r.contains(BlockPos::new(16, 0, -32)));
    assert!(r.contains(BlockPos::new(63, 319, -1)));
    assert!(!r.contains(BlockPos::new(64, 0, -1)));
    assert!(!r.contains(BlockPos::new(16, 320, -16)));
  }

  #[test]
  fn writes_reach_the_right_chunk() {
    let mut r = region();
    let c = r.content();
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    let p = BlockPos::new(17, 70, -30);
    assert_eq!(r.set_block(p, dirt), BlockStateId::AIR);
    assert_eq!(r.block(p), dirt);
    assert_eq!(r.height(HeightmapKind::WorldSurface, 17, -30), 71);
    assert_eq!(r.block(BlockPos::new(17, 400, -30)), BlockStateId::AIR);
    let chunks = r.into_chunks();
    assert!(chunks[0].dirty);
  }

  #[test]
  #[should_panic(expected = "outside the region")]
  fn block_panics_outside() {
    region().block(BlockPos::new(100, 0, 0));
  }
}
