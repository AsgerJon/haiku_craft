//! SectionSnapshot: the owned copy of one section and its border that a
//! mesh worker reads (architecture section 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::{Biome, BlockStateId};
use haiku_core::{ChunkPos, SectionPos, SECTION_SIZE};
use haiku_world::{Chunk, Section, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cells along one side of a snapshot: a 16 cube plus a border of one
/// cell on every side (architecture section 6).
pub const SIDE: usize = 18;

/// The parts of a snapshot along one axis: the border on the low side,
/// the section itself, and the border on the high side, each of them in a
/// section of its own (structural, R583).
const AROUND: usize = 3;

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
  /// The nine chunks are looked up first, once each, so a wait costs no
  /// more than that (R583).
  ///
  /// # Panics
  ///
  /// When the section's block coordinates leave the `i32` range.
  pub fn capture(world: &World, pos: SectionPos) -> Option<SectionSnapshot> {
    let revision = world.section_revision(pos)?;
    let own = pos.chunk();
    let mut chunks: Vec<&Chunk> = Vec::with_capacity(AROUND * AROUND);
    for dz in -1..=1 {
      for dx in -1..=1 {
        chunks.push(world.chunk(ChunkPos::new(own.x + dx, own.z + dz))?);
      }
    }
    let mut out = SectionSnapshot {
      pos,
      revision,
      states: vec![BlockStateId::AIR; CELLS],
      block_light: vec![0; CELLS],
      sky_light: vec![0; CELLS],
      biomes: vec![Biome::Plains; SIDE * SIDE],
    };
    for z in 0..SIDE {
      for x in 0..SIDE {
        let ((cx, lx), (cz, lz)) = (part_of(x), part_of(z));
        out.biomes[z * SIDE + x] =
          chunks[cz * AROUND + cx].biome(lx as u8, lz as u8);
      }
    }
    let lowest = pos.y - world.dimension.heights.min_section() - 1;
    for (at, chunk) in chunks.into_iter().enumerate() {
      for cy in 0..AROUND {
        let part = [at % AROUND, cy, at / AROUND];
        // Below the lowest section there is no light and no block.
        let Ok(layer) = usize::try_from(lowest + cy as i32) else {
          continue;
        };
        if layer < chunk.section_count() {
          out.copy_part(chunk.section(layer), part);
        } else {
          out.open_part(part);
        }
      }
    }
    Some(out)
  }

  /// Copies the cells of `section` that lie in the part `part` of this
  /// snapshot (R583).
  fn copy_part(&mut self, section: &Section, part: [usize; 3]) {
    let [xs, ys, zs] = part.map(cells_of);
    let states = section.states();
    let (block, sky) = (section.block_light(), section.sky_light());
    let width = SECTION_SIZE as usize;
    for y in ys {
      for z in zs.clone() {
        for x in xs.clone() {
          let i = (y * SIDE + z) * SIDE + x;
          let [lx, ly, lz] = [x, y, z].map(|v| part_of(v).1);
          let cell = (ly * width + lz) * width + lx;
          if let Some(states) = states {
            self.states[i] = states[cell];
          }
          self.block_light[i] = block.get(cell);
          self.sky_light[i] = sky.get(cell);
        }
      }
    }
  }

  /// Gives the part `part` of this snapshot, which lies above the height
  /// range, the full light of the sky (Spec 13.1.3 (L5997)).
  fn open_part(&mut self, part: [usize; 3]) {
    let [xs, ys, zs] = part.map(cells_of);
    for y in ys {
      for z in zs.clone() {
        for x in xs.clone() {
          self.sky_light[(y * SIDE + z) * SIDE + x] = MAX_SKY;
        }
      }
    }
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

/// The part of a snapshot that the coordinate `v` lies in, and the
/// coordinate of the same cell inside the section it was copied from.
fn part_of(v: usize) -> (usize, usize) {
  // One border cell comes first: coordinate 1 is cell 0 of the section.
  let width = SECTION_SIZE as usize;
  let shifted = v + width - 1;
  (shifted / width, shifted % width)
}

/// The snapshot coordinates of the part `part` along one axis.
fn cells_of(part: usize) -> Range<usize> {
  match part {
    0 => 0..1,
    1 => 1..SIDE - 1,
    _ => SIDE - 1..SIDE,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{DimensionHeights, Rng};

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
  fn r583_every_coordinate_lies_in_one_part() {
    assert_eq!(part_of(0), (0, 15), "the last cell of the one before");
    assert_eq!(part_of(1), (1, 0));
    assert_eq!(part_of(16), (1, 15));
    assert_eq!(part_of(17), (2, 0), "the first cell of the one after");
    for v in 0..SIDE {
      let parts: Vec<usize> =
        (0..AROUND).filter(|&p| cells_of(p).contains(&v)).collect();
      assert_eq!(parts, vec![part_of(v).0], "coordinate {v}");
    }
  }

  #[test]
  fn r583_a_capture_holds_what_the_world_says_of_every_cell() {
    let content = Content::get();
    let mut world = World::new(5, Rng::new(5), content);
    let mut rng = Rng::new(583);
    let kinds = [
      BlockKind::Dirt,
      BlockKind::Torch,
      BlockKind::Rock(RockKind::Stone),
    ];
    let ring: Vec<ChunkPos> = (-1..=1)
      .flat_map(|x| (-1..=1).map(move |z| ChunkPos::new(x, z)))
      .collect();
    for &pos in &ring {
      let heights = DimensionHeights::OVERWORLD;
      let mut chunk = Chunk::new(pos, heights);
      chunk.set_biome(0, 3, Biome::Desert);
      // Blocks around the bottom, a border of sections, and the top.
      for floor in [-64, -8, 300] {
        for _ in 0..400 {
          let kind = kinds[rng.below(3) as usize];
          let state = content.blocks.default_state(kind);
          let y = floor + rng.below(20) as i32;
          let (x, z) = (rng.below(16) as u8, rng.below(16) as u8);
          chunk.set_raw(x, y, z, state, content);
        }
      }
      world.insert_chunk(chunk);
    }
    for &pos in &ring {
      world.finish_chunk(pos);
    }
    world.process_light(usize::MAX);
    for y in [-4, -1, 0, 7, 19] {
      let pos = SectionPos { x: 0, y, z: 0 };
      let snap = SectionSnapshot::capture(&world, pos)
        .expect("the chunk and its neighbours are loaded");
      assert_eq!(Some(snap.revision()), world.section_revision(pos));
      let origin = pos.min_block();
      for (sx, sz) in (0..SIDE).flat_map(|x| (0..SIDE).map(move |z| (x, z)))
      {
        for sy in 0..SIDE {
          let step = |v: usize| v as i32 - 1;
          let at = origin.add(step(sx), step(sy), step(sz));
          assert_eq!(Some(snap.state(sx, sy, sz)), world.block(at));
          let block = snap.block_light(sx, sy, sz);
          assert_eq!(Some(block), world.block_light(at), "{at:?}");
          let sky = snap.sky_light(sx, sy, sz);
          assert_eq!(Some(sky), world.sky_light(at), "{at:?}");
          assert_eq!(Some(snap.biome(sx, sz)), world.biome(at));
        }
      }
    }
  }

  #[test]
  fn r583_a_capture_waits_for_every_neighbour() {
    let content = Content::get();
    let mut world = World::new(5, Rng::new(5), content);
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    for x in -1..=1 {
      for z in -1..=1 {
        assert!(SectionSnapshot::capture(&world, pos).is_none());
        let at = ChunkPos::new(x, z);
        world.insert_chunk(Chunk::new(at, DimensionHeights::OVERWORLD));
      }
    }
    assert!(SectionSnapshot::capture(&world, pos).is_some());
    let above = SectionPos { x: 0, y: 20, z: 0 };
    assert!(SectionSnapshot::capture(&world, above).is_none());
  }

  #[test]
  #[should_panic(expected = "outside 0..18")]
  fn cell_past_the_border_panics() {
    let snap = open_air();
    snap.state(18, 0, 0);
  }
}
