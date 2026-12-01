//! The Swamp Hut of Spec 3.14.3: a small stilted hut about 7 by 9, with a
//! crafting table and a cauldron inside (R353).
//!
//! The footprint of 7 by 9 is STATED [L1369]. The height of 7, the floor
//! and roof layers, the wood, the stilts, the door, and the place of the
//! furniture are APPROX: the spec names the pieces only, and the block use
//! of the hut is inferred or partial [L1419]. The roof is flat, since the
//! stair facings are not part of a shape. The potted red mushroom is a gap
//! (potted states are not built), so it is left out. The witch and the
//! black cat of [L1369] are gaps (mobs are not built). The hut has no
//! chest, so it names no loot.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the footprint along x, in blocks (R353).
///
/// STATED: "about 7 by 9" [L1369], read as exact.
const WIDTH: i32 = 7;

/// The depth of the footprint along z, in blocks (R353).
///
/// STATED: "about 7 by 9" [L1369], read as exact.
const DEPTH: i32 = 9;

/// The height of the footprint, in blocks (R353).
///
/// APPROX: the spec gives no height. Two layers of stilts, the floor, three
/// layers of walls and the roof make seven.
const HEIGHT: i32 = 7;

/// The layer of the floor (R353). APPROX, as for `HEIGHT`.
const FLOOR_Y: i32 = 2;

/// The lowest and the highest layers of the walls (R353). APPROX.
const WALL_LOW: i32 = 3;
const WALL_HIGH: i32 = 5;

/// The layer of the roof (R353). APPROX: a flat roof of planks.
const ROOF_Y: i32 = 6;

/// The wood of the walls, the floor and the roof (R353).
///
/// APPROX: the spec names planks but no wood.
const PLANKS: WoodType = WoodType::Spruce;

/// The wood of the stilts (R353). APPROX, as for `PLANKS`.
const STILTS: WoodType = WoodType::Oak;

/// The crafting table, on the floor at the back-left of the hut (R353).
///
/// APPROX: the spec names the crafting table but gives no place for it.
const CRAFTING_TABLE: (i32, i32, i32) = (1, WALL_LOW, DEPTH - 2);

/// The cauldron, on the floor at the back-right of the hut (R353).
///
/// APPROX, as for `CRAFTING_TABLE`.
const CAULDRON: (i32, i32, i32) = (WIDTH - 2, WALL_LOW, DEPTH - 2);

/// The two door cells, one above the other, in the middle of the north
/// wall (R353). APPROX: the spec names no door.
const DOOR: [(i32, i32, i32); 2] = [(3, WALL_LOW, 0), (3, WALL_LOW + 1, 0)];

/// The footprint's size as width, height and depth, in blocks (R353).
pub(crate) const SIZE: [i32; 3] = [WIDTH, HEIGHT, DEPTH];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block of a footprint cell, from its local x, y and z (R353).
///
/// Local x and z run from the footprint's west and north edges, and y from
/// its floor. Two layers of stilts stand at the corners under the floor.
/// The walls enclose air, with a doorway in the north wall and the crafting
/// table and the cauldron on the floor inside. Cells outside the hut are
/// `None`, so the terrain stays.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  match y {
    0 | 1 => {
      if is_corner(x, z) {
        Some(BlockKind::Fence(STILTS))
      } else {
        None
      }
    }
    FLOOR_Y | ROOF_Y => Some(BlockKind::Planks(PLANKS)),
    WALL_LOW..=WALL_HIGH => wall_cell(x, y, z),
    _ => None,
  }
}

/// Whether the column `(x, z)` is one of the four corners (R353).
fn is_corner(x: i32, z: i32) -> bool {
  (x == 0 || x == WIDTH - 1) && (z == 0 || z == DEPTH - 1)
}

/// The block of a cell in the walls' layers (R353).
///
/// The crafting table, the cauldron and the doorway come first. Then the
/// outer ring of the layer is planks, and the inside is air.
fn wall_cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let pos = (x, y, z);
  if pos == CRAFTING_TABLE {
    return Some(BlockKind::CraftingTable);
  }
  if pos == CAULDRON {
    return Some(BlockKind::Cauldron);
  }
  if DOOR.contains(&pos) {
    return Some(BlockKind::Air);
  }
  let edge = x == 0 || x == WIDTH - 1 || z == 0 || z == DEPTH - 1;
  if edge {
    Some(BlockKind::Planks(PLANKS))
  } else {
    Some(BlockKind::Air)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cell, CAULDRON, CRAFTING_TABLE, DEPTH, DOOR, SIZE, WIDTH};
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_from, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content, WoodType};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on: the footprint floor sits at Y 64.
  const GROUND: i32 = 64;

  /// A region of empty chunks, every cell of one biome, around `centre`.
  fn biome_region(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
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
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// The first seed that puts a swamp hut in chunk (0, 0), and the origin
  /// it gives (R353).
  fn seed_with_hut() -> (i64, BlockPos) {
    let Placement::Spread(spread) = SetKind::SwampHuts.placement() else {
      panic!("the swamp hut set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..100_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, Biome::Swamp);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      let found = starts.iter().find(|s| s.ty.name == "Swamp Hut");
      if let Some(start) = found {
        return (seed, start.origin);
      }
    }
    panic!("no seed in 100000 gives a swamp hut in chunk (0, 0)");
  }

  /// How many cells of the footprint hold `kind`.
  fn count_of(kind: BlockKind) -> usize {
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if cell(x, y, z) == Some(kind) {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r353_the_hut_is_7_by_9_and_7_high() {
    assert_eq!(SIZE, [7, 7, 9], "7 by 9 [L1369], 7 high (APPROX)");
  }

  #[test]
  fn r353_the_hut_stands_on_four_stilts() {
    let stilts = Some(BlockKind::Fence(WoodType::Oak));
    assert_eq!(cell(0, 0, 0), stilts, "a stilt at the north-west corner");
    assert_eq!(cell(6, 1, 8), stilts, "a stilt at the south-east corner");
    assert_eq!(cell(3, 0, 0), None, "no stilt on the north edge");
    assert_eq!(cell(0, 0, 4), None, "no stilt on the west edge");
  }

  #[test]
  fn r353_the_hut_has_a_floor_walls_and_a_roof() {
    let planks = Some(BlockKind::Planks(WoodType::Spruce));
    assert_eq!(cell(3, 2, 4), planks, "the floor");
    assert_eq!(cell(0, 4, 4), planks, "a wall");
    assert_eq!(cell(3, 4, 4), Some(BlockKind::Air), "the room inside");
    assert_eq!(cell(3, 6, 4), planks, "the roof");
  }

  #[test]
  fn r353_the_hut_has_a_crafting_table_and_a_cauldron() {
    assert_eq!(count_of(BlockKind::CraftingTable), 1, "one table");
    assert_eq!(count_of(BlockKind::Cauldron), 1, "one cauldron");
    let (tx, ty, tz) = CRAFTING_TABLE;
    assert_eq!(cell(tx, ty, tz), Some(BlockKind::CraftingTable));
    let (cx, cy, cz) = CAULDRON;
    assert_eq!(cell(cx, cy, cz), Some(BlockKind::Cauldron));
  }

  #[test]
  fn r353_the_hut_has_a_doorway_in_the_north_wall() {
    let air = Some(BlockKind::Air);
    for &(x, y, z) in &DOOR {
      assert_eq!(cell(x, y, z), air, "the doorway at {x} {y} {z}");
    }
    let planks = Some(BlockKind::Planks(WoodType::Spruce));
    assert_eq!(cell(3, 5, 0), planks, "the wall above the doorway");
  }

  #[test]
  fn r353_the_hut_has_no_chest() {
    assert_eq!(count_of(BlockKind::Chest), 0, "the spec names no chest");
  }

  #[test]
  fn r353_a_hut_is_not_placed_outside_the_swamp() {
    let (seed, _) = seed_with_hut();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let hut = starts.iter().any(|s| s.ty.name == "Swamp Hut");
    assert!(!hut, "a hut was placed on plains");
  }

  #[test]
  fn r353_the_same_seed_places_the_same_hut() {
    let (seed, origin) = seed_with_hut();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Swamp);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == "Swamp Hut");
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }

  #[test]
  fn r353_the_hut_writes_its_floor_in_the_surface_step() {
    let (seed, origin) = seed_with_hut();
    let k = ChunkPos::new(0, 0);
    let mut region = biome_region(k, Biome::Swamp);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    write_step(
      &mut region,
      &starts,
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let pending = region.take_pending_chests();
    assert!(pending.is_empty(), "a hut has no chest to fill");
    let mut floors = 0;
    for z in origin.z..origin.z + DEPTH {
      for x in origin.x..origin.x + WIDTH {
        let in_chunk =
          (0..CHUNK_WIDTH).contains(&x) && (0..CHUNK_WIDTH).contains(&z);
        if !in_chunk {
          continue;
        }
        let pos = BlockPos::new(x, origin.y + 2, z);
        let kind = region.content().blocks.kind_of(region.block(pos));
        assert_eq!(kind, BlockKind::Planks(WoodType::Spruce), "{pos:?}");
        floors += 1;
      }
    }
    assert!(floors > 0, "the hut's floor lies in the centre chunk");
  }
}
