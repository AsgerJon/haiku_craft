//! SectionSnapshot: the owned copy of one section and its border that a
//! mesh worker reads (architecture section 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockStateId};
use haiku_core::{ChunkPos, SectionPos, SECTION_SIZE};
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cells along one side of a snapshot: a 16 cube plus a border of one
/// cell on every side (architecture section 6).
pub const SIDE: usize = 18;

/// Border cells on each side of the section (architecture section 6).
const BORDER: i32 = 1;

/// Cells in one snapshot (structural, R123).
const CELLS: usize = SIDE * SIDE * SIDE;

/// Sky light of the air above the height range (Spec 13.1.3 (L5997)).
const MAX_SKY: u8 = 15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The states, light, and biomes of one section and its border.
///
/// Snapshot coordinates run from 0 to 17 on each axis. Coordinates 1 to
/// 16 are the section itself, and 0 and 17 are the border, which holds
/// the neighbouring cells that faces and smooth lighting read. A
/// snapshot is owned, so workers never touch the `World` (architecture
/// section 6).
#[derive(Clone, Debug, PartialEq)]
pub struct SectionSnapshot {
  pos: SectionPos,
  revision: u32,
  states: Vec<BlockStateId>,
  block_light: Vec<u8>,
  sky_light: Vec<u8>,
  biomes: Vec<Biome>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SectionSnapshot {
  /// Copies section `pos` and its border from `world` on the main thread.
  ///
  /// Returns `None` when any chunk the border touches, or the section
  /// itself, is not loaded. The renderer then waits for the neighbours.
  ///
  /// # Panics
  ///
  /// When the section's block coordinates leave the `i32` range, or a
  /// loaded height has no section in the chunk.
  pub fn capture(world: &World, pos: SectionPos) -> Option<SectionSnapshot> {
    let heights = world.dimension.heights;
    let origin = pos.min_block();
    let mut states = vec![BlockStateId::AIR; CELLS];
    let mut block_light = vec![0_u8; CELLS];
    let mut sky_light = vec![0_u8; CELLS];
    let mut biomes = vec![Biome::Plains; SIDE * SIDE];
    for z in 0..SIDE {
      for x in 0..SIDE {
        let gx = origin.x + x as i32 - BORDER;
        let gz = origin.z + z as i32 - BORDER;
        let chunk_pos = ChunkPos::new(
          gx.div_euclid(SECTION_SIZE),
          gz.div_euclid(SECTION_SIZE),
        );
        let chunk = world.chunk(chunk_pos)?;
        let lx = gx.rem_euclid(SECTION_SIZE) as u8;
        let lz = gz.rem_euclid(SECTION_SIZE) as u8;
        biomes[z * SIDE + x] = chunk.biome(lx, lz);
        for y in 0..SIDE {
          let gy = origin.y + y as i32 - BORDER;
          let i = (y * SIDE + z) * SIDE + x;
          if gy > heights.max_y() {
            sky_light[i] = MAX_SKY;
            continue;
          }
          if gy < heights.min_y {
            continue;
          }
          let dy = gy - heights.min_y;
          let si = usize::try_from(dy / SECTION_SIZE)
            .expect("section index of a loaded height is not negative");
          let width = SECTION_SIZE as usize;
          let ly = dy.rem_euclid(SECTION_SIZE) as usize;
          let cell = (ly * width + lz as usize) * width + lx as usize;
          let section = chunk.section(si);
          states[i] = section.get(cell);
          block_light[i] = section.block_light().get(cell);
          sky_light[i] = section.sky_light().get(cell);
        }
      }
    }
    let revision = world.section_revision(pos)?;
    Some(SectionSnapshot {
      pos,
      revision,
      states,
      block_light,
      sky_light,
      biomes,
    })
  }

  /// Builds a snapshot from its raw cells, for tests and tools.
  ///
  /// `states`, `block_light`, and `sky_light` hold `SIDE` cubed entries
  /// in the order `(y * SIDE + z) * SIDE + x`. `biomes` holds `SIDE`
  /// squared entries in the order `z * SIDE + x`.
  ///
  /// # Panics
  ///
  /// When any vector has the wrong length, or a light value is above 15.
  #[cfg(test)]
  pub fn from_parts(
    pos: SectionPos,
    revision: u32,
    states: Vec<BlockStateId>,
    block_light: Vec<u8>,
    sky_light: Vec<u8>,
    biomes: Vec<Biome>,
  ) -> SectionSnapshot {
    assert_eq!(states.len(), CELLS, "snapshot needs {CELLS} states");
    assert_eq!(block_light.len(), CELLS, "snapshot needs {CELLS} lights");
    assert_eq!(sky_light.len(), CELLS, "snapshot needs {CELLS} lights");
    assert_eq!(biomes.len(), SIDE * SIDE, "snapshot needs 324 biomes");
    assert!(
      block_light.iter().chain(&sky_light).all(|&v| v <= MAX_SKY),
      "a snapshot light value is above 15"
    );
    SectionSnapshot {
      pos,
      revision,
      states,
      block_light,
      sky_light,
      biomes,
    }
  }

  /// The section this snapshot copies.
  pub fn pos(&self) -> SectionPos {
    self.pos
  }

  /// The section revision at capture time (see `World::section_revision`).
  pub fn revision(&self) -> u32 {
    self.revision
  }

  /// The state of snapshot cell (`x`, `y`, `z`), each from 0 to 17.
  ///
  /// # Panics
  ///
  /// When a coordinate is 18 or more.
  pub fn state(&self, x: usize, y: usize, z: usize) -> BlockStateId {
    self.states[self.index(x, y, z)]
  }

  /// The block light of snapshot cell (`x`, `y`, `z`), 0 to 15.
  ///
  /// # Panics
  ///
  /// When a coordinate is 18 or more.
  pub fn block_light(&self, x: usize, y: usize, z: usize) -> u8 {
    self.block_light[self.index(x, y, z)]
  }

  /// The sky light of snapshot cell (`x`, `y`, `z`), 0 to 15.
  ///
  /// # Panics
  ///
  /// When a coordinate is 18 or more.
  pub fn sky_light(&self, x: usize, y: usize, z: usize) -> u8 {
    self.sky_light[self.index(x, y, z)]
  }

  /// The biome of the column at (`x`, `z`), each from 0 to 17.
  ///
  /// # Panics
  ///
  /// When a coordinate is 18 or more.
  pub fn biome(&self, x: usize, z: usize) -> Biome {
    assert!(x < SIDE && z < SIDE, "column {x}, {z} is outside 0..18");
    self.biomes[z * SIDE + x]
  }

  /// The position of cell (`x`, `y`, `z`) in the flat vectors.
  ///
  /// # Panics
  ///
  /// When a coordinate is 18 or more.
  fn index(&self, x: usize, y: usize, z: usize) -> usize {
    assert!(
      x < SIDE && y < SIDE && z < SIDE,
      "snapshot cell {x}, {y}, {z} is outside 0..18"
    );
    (y * SIDE + z) * SIDE + x
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::Rng;

  /// An all-air snapshot of section (0, 0, 0) with full sky light.
  fn open_air() -> SectionSnapshot {
    SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      7,
      vec![BlockStateId::AIR; CELLS],
      vec![0; CELLS],
      vec![MAX_SKY; CELLS],
      vec![Biome::Plains; SIDE * SIDE],
    )
  }

  #[test]
  fn from_parts_keeps_cells_and_revision() {
    let snap = open_air();
    assert_eq!(snap.revision(), 7);
    assert_eq!(snap.state(0, 0, 0), BlockStateId::AIR);
    assert_eq!(snap.sky_light(17, 17, 17), 15);
    assert_eq!(snap.biome(3, 4), Biome::Plains);
  }

  #[test]
  fn capture_without_loaded_chunks_is_none() {
    let world = World::new(0, Rng::new(1), Content::get());
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    assert!(SectionSnapshot::capture(&world, pos).is_none());
  }

  #[test]
  #[should_panic(expected = "outside 0..18")]
  fn cell_past_the_border_panics() {
    let snap = open_air();
    snap.state(18, 0, 0);
  }
}
