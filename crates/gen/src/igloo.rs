//! The igloo of Spec 3.14.4, a surface structure of random spread.
//!
//! Each candidate chunk of `IGLOO` holds at most one igloo, and only the
//! decoration of that chunk builds it. The footprint lies inside the
//! chunk. The floor reads the live MotionBlocking height, which the
//! igloo's own walls raise, so a second build from a neighbour would
//! place the floor somewhere else.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{BlockPos, ChunkPos, Rng, CHUNK_WIDTH};
use haiku_world::{ChestLoot, ChunkRegion, HeightmapKind};

use crate::structure_set::{biome_allowed, IGLOO, IGLOO_BIOMES};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Footprint width along x, in blocks (Spec 3.14.4, L1371).
const WIDTH: i32 = 7;

/// Footprint depth along z, in blocks (Spec 3.14.4, L1371).
const DEPTH: i32 = 8;

/// Height from floor layer to roof layer, in blocks (Spec 3.14.4, L1371).
const HEIGHT: i32 = 5;

/// Salt of the footprint offset stream (architecture 4.9, own value).
const OFFSET_SALT: u64 = 50_100;

/// Local x of the doorway in the south wall (own art, APPROX, R row
/// pending: the spec gives no door position).
const DOOR_X: i32 = 3;

/// Local column of the crafting table on the floor (own art, APPROX,
/// R row pending: the spec names only the furniture).
const CRAFTING_TABLE_AT: (i32, i32) = (1, 1);

/// Local column of the furnace on the floor (own art, APPROX, R row
/// pending: the spec names only the furniture).
const FURNACE_AT: (i32, i32) = (5, 1);

/// Local column of the chest on the floor (own art, APPROX, R row
/// pending: the spec names only the furniture).
const CHEST_AT: (i32, i32) = (5, 5);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Builds the igloo of the centre chunk of `region`, if it has one.
///
/// The centre holds an igloo only when it is the candidate of its own
/// region (Spec 3.1.2, L964). A candidate in a neighbouring chunk is
/// built by that chunk's decoration, never by this one.
pub(crate) fn place(region: &mut ChunkRegion, seed: i64) {
  let centre = region.center();
  if IGLOO.candidate_at(seed, centre).is_some() {
    build(region, seed, centre);
  }
}

/// Writes the igloo of `candidate` into `region`, where it is allowed.
///
/// The candidate's centre must lie in an allowed biome (Spec 3.1.3,
/// L1014). The floor sits at the MotionBlocking height under the centre
/// of the footprint. Only blocks inside the region are written.
///
/// # Panics
///
/// When the candidate's centre column or the footprint centre lies
/// outside the region.
fn build(region: &mut ChunkRegion, seed: i64, candidate: ChunkPos) {
  let at = BlockPos::new(
    candidate.min_block_x() + CHUNK_WIDTH / 2,
    0,
    candidate.min_block_z() + CHUNK_WIDTH / 2,
  );
  if !biome_allowed(region, at, &IGLOO_BIOMES) {
    return;
  }
  let (x0, z0) = origin(seed, candidate);
  let floor = region.height(
    HeightmapKind::MotionBlocking,
    x0 + WIDTH / 2,
    z0 + DEPTH / 2,
  );
  let content = region.content();
  for ly in 0..HEIGHT {
    for lz in 0..DEPTH {
      for lx in 0..WIDTH {
        let pos = BlockPos::new(x0 + lx, floor + ly, z0 + lz);
        if region.contains(pos) {
          let kind = cell_kind(lx, ly, lz);
          region.set_block(pos, content.blocks.default_state(kind));
          // Only the candidate's own region builds its igloo, so a chest
          // in the centre chunk is the candidate's chest (Spec 3.14.4,
          // L1372). A neighbour's region writes it without recording it.
          if kind == BlockKind::Chest && pos.chunk() == region.center() {
            region.push_pending_chest(pos, ChestLoot::Igloo);
          }
        }
      }
    }
  }
}

/// The west and north corner of the footprint, drawn from the seed.
///
/// The offset is drawn inside the candidate chunk, so the footprint
/// never leaves it: x runs from 0 to 9 and z from 0 to 8 blocks.
fn origin(seed: i64, candidate: ChunkPos) -> (i32, i32) {
  let mut rng = Rng::for_chunk(seed, OFFSET_SALT, candidate);
  let dx = rng.range_i32(0, CHUNK_WIDTH - WIDTH);
  let dz = rng.range_i32(0, CHUNK_WIDTH - DEPTH);
  (candidate.min_block_x() + dx, candidate.min_block_z() + dz)
}

/// The block kind of the igloo cell (`lx`, `ly`, `lz`).
///
/// Local x runs from the west edge, local z from the north edge, and
/// local y from the floor layer up. The floor is Packed Ice, the walls
/// and roof are Snow Block, and the inside is air with the furniture on
/// the first layer above the floor (Spec 3.14.4, L1371).
fn cell_kind(lx: i32, ly: i32, lz: i32) -> BlockKind {
  if ly == 0 {
    BlockKind::PackedIce
  } else if ly == HEIGHT - 1 {
    BlockKind::SnowBlock
  } else if lx == 0 || lx == WIDTH - 1 || lz == 0 || lz == DEPTH - 1 {
    wall_kind(lx, ly, lz)
  } else {
    interior_kind(lx, ly, lz)
  }
}

/// The block kind of a wall cell: Snow Block, with the doorway open.
///
/// The doorway is in the south wall at `DOOR_X`, two cells high.
fn wall_kind(lx: i32, ly: i32, lz: i32) -> BlockKind {
  let door = lz == DEPTH - 1 && lx == DOOR_X && (ly == 1 || ly == 2);
  if door {
    BlockKind::Air
  } else {
    BlockKind::SnowBlock
  }
}

/// The block kind of an interior cell: air, or furniture on the floor.
fn interior_kind(lx: i32, ly: i32, lz: i32) -> BlockKind {
  match furniture(lx, lz) {
    Some(kind) if ly == 1 => kind,
    _ => BlockKind::Air,
  }
}

/// The furniture at local column (`lx`, `lz`), if any.
fn furniture(lx: i32, lz: i32) -> Option<BlockKind> {
  let cell = (lx, lz);
  if cell == CRAFTING_TABLE_AT {
    Some(BlockKind::CraftingTable)
  } else if cell == FURNACE_AT {
    Some(BlockKind::Furnace)
  } else if cell == CHEST_AT {
    Some(BlockKind::Chest)
  } else {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{build, origin, place, DEPTH, DOOR_X, HEIGHT, WIDTH};
  use crate::structure_set::IGLOO;
  use haiku_content::{Biome, BlockKind, BlockStateId, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, HeightmapKind, World};

  /// The seed of every test world.
  const SEED: i64 = 7;

  /// The floor layer of `flat_region`: its stone tops out at Y 63.
  const GROUND: i32 = 64;

  /// A region of stone to Y 63 in one biome, around `centre`.
  ///
  /// # Panics
  ///
  /// When the MotionBlocking top of the centre is not `GROUND`.
  fn flat_region(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(SEED, Rng::new(SEED as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for cz in 0..4 {
          for cx in 0..4 {
            chunk.set_biome(cx, cz, biome);
          }
        }
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..GROUND {
              chunk.set_raw(lx, y, lz, stone, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    let region = world
      .take_region(centre)
      .expect("the nine chunks were inserted");
    let top = region.height(
      HeightmapKind::MotionBlocking,
      centre.min_block_x(),
      centre.min_block_z(),
    );
    assert_eq!(top, GROUND, "flat ground tops out at Y 63");
    region
  }

  /// The candidate of region (0, 0) for the test seed.
  fn candidate() -> ChunkPos {
    IGLOO.candidate(SEED, ChunkPos::new(0, 0))
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// The number of cells of kind `want` in the footprint of `candidate`.
  fn count_in_footprint(
    region: &ChunkRegion,
    candidate: ChunkPos,
    want: BlockKind,
  ) -> u32 {
    let (x0, z0) = origin(SEED, candidate);
    let mut count = 0;
    for ly in 0..HEIGHT {
      for lz in 0..DEPTH {
        for lx in 0..WIDTH {
          let pos = BlockPos::new(x0 + lx, GROUND + ly, z0 + lz);
          if kind(region, pos) == want {
            count += 1;
          }
        }
      }
    }
    count
  }

  #[test]
  fn walls_are_snow_and_floor_is_packed_ice() {
    let c = candidate();
    let mut region = flat_region(c, Biome::SnowyPlains);
    place(&mut region, SEED);
    let (x0, z0) = origin(SEED, c);
    let floor = GROUND;
    let under = BlockPos::new(x0 + 3, floor, z0 + 4);
    assert_eq!(kind(&region, under), BlockKind::PackedIce);
    let corner = BlockPos::new(x0, floor, z0);
    assert_eq!(kind(&region, corner), BlockKind::PackedIce);
    let west = BlockPos::new(x0, floor + 1, z0 + 2);
    assert_eq!(kind(&region, west), BlockKind::SnowBlock);
    let east = BlockPos::new(x0 + WIDTH - 1, floor + 2, z0 + 4);
    assert_eq!(kind(&region, east), BlockKind::SnowBlock);
    let roof = BlockPos::new(x0 + 3, floor + HEIGHT - 1, z0 + 4);
    assert_eq!(kind(&region, roof), BlockKind::SnowBlock);
  }

  #[test]
  fn overlapping_regions_build_the_same_blocks() {
    let c = candidate();
    let east = ChunkPos::new(c.x + 1, c.z);
    let mut left = flat_region(c, Biome::SnowyPlains);
    let mut right = flat_region(east, Biome::SnowyPlains);
    build(&mut left, SEED, c);
    build(&mut right, SEED, c);
    let mut snow = 0;
    let (x_lo, z_lo) = (c.min_block_x(), c.min_block_z());
    for y in -64..=80 {
      for z in z_lo - 16..z_lo + 32 {
        for x in x_lo..x_lo + 2 * CHUNK_WIDTH {
          let pos = BlockPos::new(x, y, z);
          assert_eq!(left.block(pos), right.block(pos), "at {pos:?}");
          if kind(&left, pos) == BlockKind::SnowBlock {
            snow += 1;
          }
        }
      }
    }
    assert!(snow > 0, "the igloo left no snow in the overlap");
  }

  #[test]
  fn no_igloo_in_a_biome_it_may_not_take() {
    let c = candidate();
    let mut region = flat_region(c, Biome::Plains);
    place(&mut region, SEED);
    let snow = count_in_footprint(&region, c, BlockKind::SnowBlock);
    assert_eq!(snow, 0, "snow walls in a plains candidate");
    let ice = count_in_footprint(&region, c, BlockKind::PackedIce);
    assert_eq!(ice, 0, "packed ice floor in a plains candidate");
  }

  #[test]
  fn inside_has_crafting_table_furnace_and_chest() {
    let c = candidate();
    let mut region = flat_region(c, Biome::SnowyPlains);
    place(&mut region, SEED);
    let wanted = [
      BlockKind::CraftingTable,
      BlockKind::Furnace,
      BlockKind::Chest,
    ];
    for want in wanted {
      let count = count_in_footprint(&region, c, want);
      assert_eq!(count, 1, "{want:?} inside the igloo");
    }
  }

  #[test]
  fn doorway_is_two_high_in_the_south_wall() {
    let c = candidate();
    let mut region = flat_region(c, Biome::SnowyPlains);
    place(&mut region, SEED);
    let (x0, z0) = origin(SEED, c);
    let door_x = x0 + DOOR_X;
    let south = z0 + DEPTH - 1;
    let low = BlockPos::new(door_x, GROUND + 1, south);
    assert_eq!(region.block(low), BlockStateId::AIR);
    let high = BlockPos::new(door_x, GROUND + 2, south);
    assert_eq!(region.block(high), BlockStateId::AIR);
    let lintel = BlockPos::new(door_x, GROUND + 3, south);
    assert_eq!(kind(&region, lintel), BlockKind::SnowBlock);
    let left = BlockPos::new(door_x - 1, GROUND + 1, south);
    assert_eq!(kind(&region, left), BlockKind::SnowBlock);
    let right = BlockPos::new(door_x + 1, GROUND + 1, south);
    assert_eq!(kind(&region, right), BlockKind::SnowBlock);
  }

  #[test]
  fn only_the_candidate_chunk_builds_the_igloo() {
    let c = candidate();
    let neighbour = ChunkPos::new(c.x + 1, c.z);
    let mut region = flat_region(neighbour, Biome::SnowyPlains);
    place(&mut region, SEED);
    let snow = count_in_footprint(&region, c, BlockKind::SnowBlock);
    assert_eq!(snow, 0, "a neighbour built the igloo of {c:?}");
  }

  #[test]
  fn footprint_stays_inside_the_candidate_chunk() {
    for z in -4..4 {
      for x in -4..4 {
        let c = IGLOO.candidate(SEED, ChunkPos::new(x, z));
        let (x0, z0) = origin(SEED, c);
        let (west, north) = (c.min_block_x(), c.min_block_z());
        assert!(x0 >= west, "west edge of {c:?}");
        assert!(x0 + WIDTH <= west + CHUNK_WIDTH, "east edge of {c:?}");
        assert!(z0 >= north, "north edge of {c:?}");
        assert!(z0 + DEPTH <= north + CHUNK_WIDTH, "south of {c:?}");
      }
    }
  }

  #[test]
  fn a_centre_igloo_records_its_chest_inside_the_centre_chunk() {
    let c = candidate();
    let mut region = flat_region(c, Biome::SnowyPlains);
    place(&mut region, SEED);
    let chests = region.take_pending_chests();
    assert_eq!(chests.len(), 1, "pending chests of {c:?}");
    let (at, loot) = chests[0];
    assert_eq!(loot, ChestLoot::Igloo);
    assert_eq!(at.chunk(), c, "the chest lies outside the centre chunk");
    assert_eq!(kind(&region, at), BlockKind::Chest, "no chest at {at:?}");
  }

  #[test]
  fn a_neighbours_build_writes_its_chest_but_records_none() {
    let c = candidate();
    let east = ChunkPos::new(c.x + 1, c.z);
    let mut region = flat_region(east, Biome::SnowyPlains);
    build(&mut region, SEED, c);
    let chests = count_in_footprint(&region, c, BlockKind::Chest);
    assert_eq!(chests, 1, "the neighbour did not write the chest");
    assert!(
      region.take_pending_chests().is_empty(),
      "a neighbour region recorded the chest of {c:?}"
    );
  }
}
