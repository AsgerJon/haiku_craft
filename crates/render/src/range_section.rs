//! RangeSection: one section of a finished chunk inside the render
//! distance, as the terrain grid reads it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::Chunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the terrain grid needs to know of one section of a `Full` chunk
/// inside the render distance (lag stage 25, R583).
///
/// It is read from the chunk only when the change number of the chunk or
/// the level of detail of its column is another one, and never looked up
/// in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RangeSection {
  /// The section's change counter.
  pub(crate) revision: u32,
  /// Whether the section holds only air, so that it has nothing to draw.
  pub(crate) empty: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RangeSection {
  /// The facts of section `layer` of `chunk`, 0 at the bottom.
  ///
  /// # Panics
  ///
  /// When the chunk has no such section.
  pub(crate) fn of(chunk: &Chunk, layer: usize) -> RangeSection {
    RangeSection {
      revision: chunk.revision(layer),
      empty: chunk.section(layer).is_empty(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{SetBlockFlags, World};

  #[test]
  fn lag25_a_section_reports_its_revision_and_whether_it_is_air() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let at = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(at, DimensionHeights::OVERWORLD));
    let cell = BlockPos::new(8, -60, 8);
    let dirt = content.blocks.default_state(BlockKind::Dirt);
    world
      .set_block(cell, dirt, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let chunk = world.chunk(at).expect("the chunk was just put in");
    for layer in 0..chunk.section_count() {
      let found = RangeSection::of(chunk, layer);
      assert_eq!(found.revision, chunk.revision(layer));
      // Only the lowest section holds a block, and only it was raised.
      assert_eq!(found.empty, layer != 0, "layer {layer}");
      assert_eq!(found.revision, u32::from(layer == 0), "layer {layer}");
    }
  }
}
