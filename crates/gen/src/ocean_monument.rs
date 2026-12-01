//! The Ocean Monument of Spec 3.15.4: a prismarine temple on the deep
//! ocean floor, built from a grid of rooms with a gold core (R354).
//!
//! The spec gives the materials, the placement and the room kinds
//! [L1386], but no size and no layout. APPROX: one procedural temple of
//! 39 by 23 by 39 blocks. It has a solid base, a roof, an outer wall with
//! one entry, a 3 by 3 grid of rooms separated by partitions with doors,
//! a central core room with a gold block, sea lanterns in the room
//! ceilings, wet sponges and blue ice on the room floors, and a penthouse
//! ring on the roof. The room kinds of the spec (simple, double, wing,
//! entry, penthouse) are not each reproduced; the grid is ours. The block
//! use is partly inferred [L1419]. Gaps: the Guardians and Elder Guardians
//! inside (mobs, absent), and the creature override of [L1387] (mobs);
//! the monument generates without them. The penthouse is sealed, since
//! no route to it is built (APPROX). The spec names no chest for the
//! monument, so it has none.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, MineralKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width and the depth of the footprint, in blocks (R354).
///
/// APPROX: the spec gives no size [L1386]. It is 39, and the footprint
/// must stay narrower than the 48 block band of an origin (R351), so it
/// fits the start stage.
const SPAN: i32 = 39;

/// The height of the footprint, in blocks (R354). APPROX.
const HEIGHT: i32 = 23;

/// The middle column of the footprint, on x and on z (R354).
const MID: i32 = SPAN / 2;

/// The top layer of the solid base (R354). APPROX.
const BASE_TOP: i32 = 2;

/// The lowest layer of the rooms, on the base (R354). APPROX.
const ROOM_LOW: i32 = 3;

/// The highest layer of the rooms, under the roof (R354). APPROX.
const ROOM_HIGH: i32 = 19;

/// The roof layer, which covers the whole footprint (R354). APPROX.
const ROOF: i32 = 20;

/// The lowest layer of the penthouse ring, above the roof (R354).
const PENT_LOW: i32 = 21;

/// The lowest and highest layers of the doors, in the walls (R354).
const DOOR_LOW: i32 = 3;

/// The highest layer of the doors (R354). APPROX.
const DOOR_HIGH: i32 = 5;

/// The half width of a door, in blocks, about the middle (R354). APPROX:
/// each door is three blocks wide.
const DOOR_HALF: i32 = 1;

/// The offset of the partition lines from the middle, on x and on z
/// (R354). APPROX: the rooms form a 3 by 3 grid.
const GRID_OFFSET: i32 = 7;

/// The offset of the core room's walls from the middle (R354). APPROX.
const CORE_OFFSET: i32 = 4;

/// The offset of the penthouse ring's walls from the middle (R354).
/// APPROX.
const PENT_OFFSET: i32 = 5;

/// The lowest and highest layers of the gold core (R354). APPROX.
const GOLD_LOW: i32 = 9;

/// The highest layer of the gold core (R354). APPROX.
const GOLD_HIGH: i32 = 11;

/// The inner and outer corners of the room ceilings that hold sea
/// lanterns (R354). APPROX.
const LANTERN_LO: i32 = 2;

/// The far corner of the room ceilings that hold sea lanterns (R354).
const LANTERN_HI: i32 = SPAN - 3;

/// The two columns of the wet sponges and blue ice, on the room floors
/// (R354). APPROX: they sit in the corner and edge rooms.
const SPONGE_LO: i32 = MID - 14;

/// The far column of the wet sponges and blue ice (R354). APPROX.
const SPONGE_HI: i32 = MID + 14;

/// The footprint's size as width, height and depth, in blocks (R354).
pub(crate) const SIZE: [i32; 3] = [SPAN, HEIGHT, SPAN];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block of a footprint cell from its local `x`, `y` and `z` (R354).
///
/// The base and roof are solid, and the penthouse is a ring of bricks
/// over the roof. The rooms between hold the walls, partitions, core and
/// fittings, and every other cell is `None`, so the rooms keep the water
/// of the ocean.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let in_range = (0..SPAN).contains(&x) && (0..SPAN).contains(&z);
  if !in_range || !(0..HEIGHT).contains(&y) {
    return None;
  }
  if y <= BASE_TOP {
    return Some(BlockKind::Rock(RockKind::Prismarine));
  }
  if y == ROOF {
    return Some(BlockKind::Rock(RockKind::DarkPrismarine));
  }
  if y >= PENT_LOW {
    return on_ring(x, z, PENT_OFFSET).then_some(bricks());
  }
  room(x, y, z)
}

/// The prismarine bricks of the partitions, core and penthouse (R354).
fn bricks() -> BlockKind {
  BlockKind::Rock(RockKind::PrismarineBricks)
}

/// Whether the cell lies on the square ring of half width `offset` about
/// the middle (R354).
fn on_ring(x: i32, z: i32, offset: i32) -> bool {
  let (lo, hi) = (MID - offset, MID + offset);
  let inside = (lo..=hi).contains(&x) && (lo..=hi).contains(&z);
  inside && (x == lo || x == hi || z == lo || z == hi)
}

/// Whether the cell lies in a door's rows, on the south or north side of
/// the core (R354).
fn core_door(x: i32, y: i32, z: i32) -> bool {
  let door_y = (DOOR_LOW..=DOOR_HIGH).contains(&y);
  let door_x = (MID - DOOR_HALF..=MID + DOOR_HALF).contains(&x);
  let door_z = (MID - DOOR_HALF..=MID + DOOR_HALF).contains(&z);
  let (lo, hi) = (MID - CORE_OFFSET, MID + CORE_OFFSET);
  let across = (z == lo || z == hi) && door_x;
  let along = (x == lo || x == hi) && door_z;
  door_y && (across || along)
}

/// The block of a cell in the rooms, between the base and the roof
/// (R354).
///
/// The outer wall has one entry on the south side, and the partitions of
/// the 3 by 3 grid have one door each. The core room has a door on each
/// side. The floors and ceilings hold the fittings.
fn room(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let door_x = (MID - DOOR_HALF..=MID + DOOR_HALF).contains(&x);
  let door_z = (MID - DOOR_HALF..=MID + DOOR_HALF).contains(&z);
  let door_y = (DOOR_LOW..=DOOR_HIGH).contains(&y);
  if z == 0 && door_x && door_y {
    return None;
  }
  if x == 0 || x == SPAN - 1 || z == 0 || z == SPAN - 1 {
    return Some(BlockKind::Rock(RockKind::Prismarine));
  }
  let gold = (GOLD_LOW..=GOLD_HIGH).contains(&y);
  if gold && door_x && door_z {
    return Some(BlockKind::MineralBlock(MineralKind::Gold));
  }
  if let Some(kind) = fitting(x, y, z) {
    return Some(kind);
  }
  let grid_x = [MID - GRID_OFFSET, MID + GRID_OFFSET];
  let on_x_line = grid_x.contains(&x) && !(door_z && door_y);
  let on_z_line = grid_x.contains(&z) && !(door_x && door_y);
  if on_x_line || on_z_line {
    return Some(bricks());
  }
  if on_ring(x, z, CORE_OFFSET) && !core_door(x, y, z) {
    return Some(bricks());
  }
  None
}

/// The fittings of the rooms: sea lanterns in the ceilings, wet sponges
/// and blue ice on the floors (R354). APPROX: their places are ours.
fn fitting(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let corner = |v: i32| v == LANTERN_LO || v == LANTERN_HI;
  if y == ROOM_HIGH && corner(x) && corner(z) {
    return Some(BlockKind::SeaLantern);
  }
  let sponge = [SPONGE_LO, SPONGE_HI];
  if y == ROOM_LOW && sponge.contains(&x) && sponge.contains(&z) {
    return Some(BlockKind::WetSponge);
  }
  let ice_x = x == MID && sponge.contains(&z);
  let ice_z = z == MID && sponge.contains(&x);
  if y == ROOM_LOW && (ice_x || ice_z) {
    return Some(BlockKind::BlueIce);
  }
  None
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cell, SIZE};
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_starts::collect_from;
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content, MineralKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on: the base sits at Y 50.
  const GROUND: i32 = 50;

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

  /// The first seed that puts an Ocean Monument with a footprint at chunk
  /// (0, 0) in the deep ocean, and its origin (R354).
  fn seed_with_monument() -> (i64, BlockPos) {
    let Placement::Spread(spread) = SetKind::OceanMonuments.placement()
    else {
      panic!("the ocean monument set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, Biome::DeepOcean);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      if let Some(s) = starts.iter().find(|s| s.ty.name == "Ocean Monument")
      {
        return (seed, s.origin);
      }
    }
    panic!("no seed in 1000000 gives a monument at (0, 0)");
  }

  /// The number of cells of the footprint that hold `kind` (R354).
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

  /// The number of chunks a footprint of `len` blocks from `lo` spans.
  fn chunks_spanned(lo: i32, len: i32) -> i32 {
    let first = lo.div_euclid(CHUNK_WIDTH);
    let last = (lo + len - 1).div_euclid(CHUNK_WIDTH);
    last - first + 1
  }

  #[test]
  fn r354_the_monument_is_39_by_23_by_39() {
    assert_eq!(SIZE, [39, 23, 39], "the APPROX footprint");
  }

  #[test]
  fn r354_the_base_is_prismarine_and_the_roof_is_dark() {
    let prismarine = Some(BlockKind::Rock(RockKind::Prismarine));
    let dark = Some(BlockKind::Rock(RockKind::DarkPrismarine));
    assert_eq!(cell(10, 0, 10), prismarine, "the base");
    assert_eq!(cell(10, 20, 10), dark, "the roof");
  }

  #[test]
  fn r354_the_outer_wall_stands_to_the_roof() {
    let prismarine = Some(BlockKind::Rock(RockKind::Prismarine));
    assert_eq!(cell(0, 10, 10), prismarine, "the west wall");
    assert_eq!(cell(10, 19, 38), prismarine, "the north wall, high");
  }

  #[test]
  fn r354_the_entry_is_open_in_the_south_wall() {
    let prismarine = Some(BlockKind::Rock(RockKind::Prismarine));
    assert_eq!(cell(19, 4, 0), None, "the entry");
    assert_eq!(cell(17, 4, 0), prismarine, "the wall beside the entry");
  }

  #[test]
  fn r354_the_core_is_a_gold_block_in_a_hollow_room() {
    let gold = Some(BlockKind::MineralBlock(MineralKind::Gold));
    assert_eq!(cell(19, 10, 19), gold, "the gold core");
    assert_eq!(cell(17, 10, 19), None, "the room round the core");
  }

  #[test]
  fn r354_the_monument_uses_only_the_listed_blocks() {
    let [w, h, d] = SIZE;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          let Some(kind) = cell(x, y, z) else {
            continue;
          };
          let listed = matches!(
            kind,
            BlockKind::Rock(RockKind::Prismarine)
              | BlockKind::Rock(RockKind::PrismarineBricks)
              | BlockKind::Rock(RockKind::DarkPrismarine)
              | BlockKind::SeaLantern
              | BlockKind::BlueIce
              | BlockKind::WetSponge
              | BlockKind::MineralBlock(MineralKind::Gold)
          );
          assert!(listed, "{x} {y} {z} holds {kind:?}");
        }
      }
    }
  }

  #[test]
  fn r354_the_fittings_are_four_of_each() {
    assert_eq!(count_of(BlockKind::SeaLantern), 4, "one per corner room");
    assert_eq!(count_of(BlockKind::WetSponge), 4, "one per corner room");
    assert_eq!(count_of(BlockKind::BlueIce), 4, "one per edge room");
  }

  #[test]
  fn r354_the_footprint_crosses_two_chunks_at_a_seed() {
    let (_, origin) = seed_with_monument();
    assert!(chunks_spanned(origin.x, SIZE[0]) >= 2, "x crosses a border");
    assert!(chunks_spanned(origin.z, SIZE[2]) >= 2, "z crosses a border");
  }

  #[test]
  fn r354_the_same_seed_places_the_same_monument() {
    let (seed, origin) = seed_with_monument();
    let region = biome_region(ChunkPos::new(0, 0), Biome::DeepOcean);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == "Ocean Monument");
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }

  #[test]
  fn r354_a_monument_is_not_placed_in_shallow_ocean() {
    let (seed, _) = seed_with_monument();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Ocean);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let monument = starts.iter().any(|s| s.ty.name == "Ocean Monument");
    assert!(!monument, "a monument was placed in a shallow ocean");
  }
}
