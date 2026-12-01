//! The Jungle Temple of Spec 3.14.2: a mossy stone pyramid with a main
//! chest and a hidden chest (R353).
//!
//! The spec gives no size, so the footprint of 13 by 15 and its height of
//! 7 are APPROX, as is the layout of the chamber, the passage and the
//! hidden niche. The block use of the temple is inferred or partial
//! [L1419]. The lever puzzle, its tripwires and tripwire hooks, and the two
//! arrow dispensers of [L1366] are built (R359), with APPROX places: the
//! spec names them without places. The dispensers hold fixed arrows, not
//! loot. The levers and the dispensers do not link to the tripwires, since
//! the spec does not say how they connect, so the puzzle's effect is a gap.
//! The loot of both chests is `ChestLoot::JungleTemple`.
//!
//! The temple is a planned footprint (R359): its grid is the same for every
//! seed, and its cells carry the block states of the puzzle.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;
use haiku_content::{BlockKind, PropertyKey, RockKind};
use haiku_world::{ArrowFill, ChestLoot};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the footprint along x, in blocks (R353).
///
/// APPROX: the spec gives no size for the temple.
const WIDTH: i32 = 13;

/// The depth of the footprint along z, in blocks (R353).
///
/// APPROX, as for `WIDTH`.
const DEPTH: i32 = 15;

/// The height of the footprint, in blocks (R353).
///
/// APPROX: one layer per block, each one block narrower on every side than
/// the one below, so the top layer is a strip of three blocks.
const HEIGHT: i32 = 7;

/// The column of the chamber's centre on x (R353).
const CENTRE_X: i32 = WIDTH / 2;

/// The column of the chamber's centre on z (R353).
const CENTRE_Z: i32 = DEPTH / 2;

/// The chamber's lowest air layer, above its floor (R353).
///
/// APPROX: the chamber is three air layers high, under a solid ceiling.
const CHAMBER_LOW: i32 = 1;

/// The chamber's highest air layer, below its ceiling (R353).
const CHAMBER_HIGH: i32 = 3;

/// The main chest: the centre of the chamber on its floor (R353).
///
/// APPROX: the spec names the main chest but gives no place for it.
const MAIN_CHEST: (i32, i32, i32) = (CENTRE_X, CHAMBER_LOW, CENTRE_Z);

/// The hidden niche: one air cell in the chamber's north wall, under the
/// main chest's floor level (R353).
const NICHE: (i32, i32, i32) = (CENTRE_X, CHAMBER_LOW, CENTRE_Z - 2);

/// The hidden chest, at the back of the niche (R353).
///
/// APPROX: the spec names the hidden chest but gives no place for it.
const HIDDEN_CHEST: (i32, i32, i32) = (CENTRE_X, CHAMBER_LOW, CENTRE_Z - 3);

/// The passage's column on x, in the chamber's west third (R353).
///
/// APPROX: the passage is ours, from the south face to the chamber.
const PASSAGE_X: i32 = CENTRE_X - 1;

/// The two levers of the puzzle, on the chamber's west column (R359).
///
/// APPROX: the spec names "a lever puzzle" [L1366] and gives no place. Each
/// lever stands on the air beside the west wall, on the north and the
/// middle row of that column. The south row is the passage's mouth, which
/// stays open so that the passage leads into the chamber (R353).
const LEVERS: [(i32, i32, i32); 2] = [
  (CENTRE_X - 1, CHAMBER_LOW, CENTRE_Z - 1),
  (CENTRE_X - 1, CHAMBER_LOW, CENTRE_Z),
];

/// The two arrow dispensers of the traps, on the chamber's east column
/// (R359).
///
/// STATED: "two arrow dispenser traps" [L1366]. APPROX: their places are
/// ours. Each faces west, along its row of the chamber.
const DISPENSERS: [(i32, i32, i32); 2] = [
  (CENTRE_X + 1, CHAMBER_LOW, CENTRE_Z - 1),
  (CENTRE_X + 1, CHAMBER_LOW, CENTRE_Z + 1),
];

/// The tripwire hook at the near end of the passage's string (R359).
///
/// APPROX: the spec names "tripwires" [L1366] and gives no place. The hook
/// stands on the passage floor and faces south, along its line.
const HOOK_NEAR: (i32, i32, i32) = (PASSAGE_X, CHAMBER_LOW, CENTRE_Z + 3);

/// The tripwire hook at the far end of the passage's string (R359).
///
/// APPROX, as for `HOOK_NEAR`. It faces north, back along the line.
const HOOK_FAR: (i32, i32, i32) = (PASSAGE_X, CHAMBER_LOW, DEPTH - 2);

/// The tripwire strings that run between the two hooks (R359).
///
/// APPROX, as for `HOOK_NEAR`. The string runs along the passage floor, so
/// an entity that walks down the passage touches it.
const STRINGS: [(i32, i32, i32); 2] = [
  (PASSAGE_X, CHAMBER_LOW, CENTRE_Z + 4),
  (PASSAGE_X, CHAMBER_LOW, CENTRE_Z + 5),
];

/// The fixed arrows of each dispenser: 2 stacks of 4 (R359).
///
/// APPROX: the spec gives 1 to 2 picks of 2 to 7 arrows [L1366]. A fixed
/// content takes one value, so the largest pick count and the middle of the
/// count range are used. The arrows are written as content, not rolled.
const ARROWS: ArrowFill = ArrowFill::new(2, 4);

/// The value of `AttachFace::Floor`, the face of a floor hook (R359).
const FLOOR: u8 = 0;

/// The value of `AttachFace::Wall`, the face of a wall lever (R359).
const WALL: u8 = 1;

/// The value of `HorizontalFacing` for north (R359).
const NORTH: u8 = 0;

/// The value of `HorizontalFacing` for east (R359).
const EAST: u8 = 1;

/// The value of `HorizontalFacing` for south (R359).
const SOUTH: u8 = 2;

/// The value of the six-way `Facing` for west (R359).
const FACING_WEST: u8 = 4;

/// The value of the `HorizontalAxis` for z, the axis of the string (R359).
const AXIS_Z: u8 = 1;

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
/// Local x and z run from the footprint's west and north edges, and y
/// from its floor. The two chests sit on their cells, the chamber and the
/// niche are air, and a passage of two air blocks high runs from the south
/// face into the chamber. The puzzle's levers, dispensers, hooks and
/// strings sit on their cells (R359). Other cells of a layer are mossy
/// stone bricks (STATED: "a mossy stone pyramid" [L1366]). Cells outside
/// the layers are `None`, so the terrain stays.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let pos = (x, y, z);
  if pos == MAIN_CHEST || pos == HIDDEN_CHEST {
    return Some(BlockKind::Chest);
  }
  if LEVERS.contains(&pos) {
    return Some(BlockKind::Lever);
  }
  if DISPENSERS.contains(&pos) {
    return Some(BlockKind::Dispenser);
  }
  if pos == HOOK_NEAR || pos == HOOK_FAR {
    return Some(BlockKind::TripwireHook);
  }
  if STRINGS.contains(&pos) {
    return Some(BlockKind::Tripwire);
  }
  if in_chamber(x, y, z) || pos == NICHE {
    return Some(BlockKind::Air);
  }
  if in_passage(x, y, z) {
    return Some(BlockKind::Air);
  }
  if in_layer(x, y, z) {
    return Some(BlockKind::Rock(RockKind::MossyStoneBricks));
  }
  None
}

/// The planned cell of a footprint cell, from its local x, y and z (R359).
///
/// It is `cell` with the content the blocks need: each chest names the
/// temple's loot, each lever faces east from the west wall, each hook faces
/// along its line and stands on the floor, each string runs along z, and
/// each dispenser faces west with its fixed arrows. A cell that `cell`
/// leaves `None` stays `None`, so the terrain stays.
pub(crate) fn planned(x: i32, y: i32, z: i32) -> Option<PlannedCell> {
  let kind = cell(x, y, z)?;
  let pos = (x, y, z);
  if kind == BlockKind::Chest {
    return Some(PlannedCell::chest(ChestLoot::JungleTemple));
  }
  let block = PlannedCell::block(kind);
  let set = if LEVERS.contains(&pos) {
    block
      .with_prop(PropertyKey::AttachFace, WALL)
      .with_prop(PropertyKey::HorizontalFacing, EAST)
  } else if DISPENSERS.contains(&pos) {
    block
      .with_prop(PropertyKey::Facing, FACING_WEST)
      .with_arrows(ARROWS)
  } else if pos == HOOK_NEAR {
    block
      .with_prop(PropertyKey::AttachFace, FLOOR)
      .with_prop(PropertyKey::HorizontalFacing, SOUTH)
  } else if pos == HOOK_FAR {
    block
      .with_prop(PropertyKey::AttachFace, FLOOR)
      .with_prop(PropertyKey::HorizontalFacing, NORTH)
  } else if STRINGS.contains(&pos) {
    block.with_prop(PropertyKey::HorizontalAxis, AXIS_Z)
  } else {
    block
  };
  Some(set)
}

/// The plan of the temple, the same for every seed (R359). The temple is one
/// fixed footprint, so the plan seed is not read, and each cell is
/// `planned`.
pub(crate) fn grid(_seed: u64) -> PlanGrid {
  let [w, h, d] = SIZE;
  let mut grid = PlanGrid::new(SIZE);
  for y in 0..h {
    for z in 0..d {
      for x in 0..w {
        if let Some(cell) = planned(x, y, z) {
          grid.set(x, y, z, cell);
        }
      }
    }
  }
  grid
}

/// Whether the cell lies in the chamber's air (R353).
fn in_chamber(x: i32, y: i32, z: i32) -> bool {
  (CHAMBER_LOW..=CHAMBER_HIGH).contains(&y)
    && (CENTRE_X - 1..=CENTRE_X + 1).contains(&x)
    && (CENTRE_Z - 1..=CENTRE_Z + 1).contains(&z)
}

/// Whether the cell lies in the passage from the south face to the
/// chamber's south wall (R353).
fn in_passage(x: i32, y: i32, z: i32) -> bool {
  x == PASSAGE_X
    && (CHAMBER_LOW..=CHAMBER_LOW + 1).contains(&y)
    && (CENTRE_Z + 2..DEPTH).contains(&z)
}

/// Whether the cell lies in the solid layer of its height (R353).
///
/// Layer `y` covers the columns from `y` to `WIDTH - 1 - y` on x, and from
/// `y` to `DEPTH - 1 - y` on z.
fn in_layer(x: i32, y: i32, z: i32) -> bool {
  let xs = y..=WIDTH - 1 - y;
  let zs = y..=DEPTH - 1 - y;
  (0..HEIGHT).contains(&y) && xs.contains(&x) && zs.contains(&z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    cell, grid, planned, ARROWS, AXIS_Z, CENTRE_Z, CHAMBER_LOW, DISPENSERS,
    EAST, FACING_WEST, FLOOR, HIDDEN_CHEST, HOOK_FAR, HOOK_NEAR, LEVERS,
    MAIN_CHEST, NORTH, PASSAGE_X, SIZE, SOUTH, STRINGS, WALL,
  };
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::planned_cell::PlannedCell;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_from, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{
    AttachFace, Biome, BlockKind, Content, PropertyKey, RockKind,
  };
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on: the footprint floor sits at Y 64.
  const GROUND: i32 = 64;

  /// The chest cells of the temple, in the footprint's local cells.
  const CHEST_CELLS: [(i32, i32, i32); 2] = [MAIN_CHEST, HIDDEN_CHEST];

  /// The mossy stone bricks of a layer.
  fn mossy() -> Option<BlockKind> {
    Some(BlockKind::Rock(RockKind::MossyStoneBricks))
  }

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

  /// Whether every one of `cells` lies in the chunk `k` for an origin at
  /// `origin`.
  fn cells_in_chunk(
    origin: BlockPos,
    k: ChunkPos,
    cells: &[(i32, i32, i32)],
  ) -> bool {
    let xs = k.min_block_x()..k.min_block_x() + CHUNK_WIDTH;
    let zs = k.min_block_z()..k.min_block_z() + CHUNK_WIDTH;
    cells.iter().all(|&(cx, _, cz)| {
      xs.contains(&(origin.x + cx)) && zs.contains(&(origin.z + cz))
    })
  }

  /// Whether the chests and the puzzle of the temple all lie in the chunk
  /// `k` for an origin at `origin`. The puzzle counts too, since R359: the
  /// centre chunk writes every cell of the temple it holds, so a seed is
  /// kept only when all of them are in the chunk.
  fn chests_in_chunk(origin: BlockPos, k: ChunkPos) -> bool {
    let hooks = [HOOK_NEAR, HOOK_FAR];
    cells_in_chunk(origin, k, &CHEST_CELLS)
      && cells_in_chunk(origin, k, &LEVERS)
      && cells_in_chunk(origin, k, &DISPENSERS)
      && cells_in_chunk(origin, k, &hooks)
      && cells_in_chunk(origin, k, &STRINGS)
  }

  /// The planned cell at the local cell `p` of the temple (R359).
  fn planned_at(p: (i32, i32, i32)) -> PlannedCell {
    planned(p.0, p.1, p.2).expect("a cell of the temple")
  }

  /// The value of key `key` that the cell `c` sets, if it sets one.
  fn prop(c: PlannedCell, key: PropertyKey) -> Option<u8> {
    c.props
      .iter()
      .flatten()
      .find(|(k, _)| *k == key)
      .map(|&(_, v)| v)
  }

  /// The first seed that puts a temple in chunk (0, 0) of `biome`, with
  /// both chests inside that chunk, and the origin it gives (R353).
  fn seed_with_temple_in_chunk(biome: Biome) -> (i64, BlockPos) {
    let Placement::Spread(spread) = SetKind::JungleTemples.placement()
    else {
      panic!("the jungle temple set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..100_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, biome);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      let found = starts.iter().find(|s| s.ty.name == "Jungle Temple");
      if let Some(start) = found {
        if chests_in_chunk(start.origin, k) {
          return (seed, start.origin);
        }
      }
    }
    panic!("no seed in 100000 gives a temple with its chests in (0, 0)");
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
  fn r359_the_puzzle_has_two_of_each_redstone_block() {
    assert_eq!(count_of(BlockKind::Lever), 2, "two levers (APPROX)");
    assert_eq!(count_of(BlockKind::Dispenser), 2, "two dispensers [L1366]");
    assert_eq!(count_of(BlockKind::TripwireHook), 2, "two hooks");
    assert_eq!(count_of(BlockKind::Tripwire), 2, "two strings");
  }

  #[test]
  fn r359_the_levers_and_dispensers_lie_in_the_chamber() {
    for (x, y, z) in LEVERS.into_iter().chain(DISPENSERS) {
      let at = (x, y, z);
      assert!(super::in_chamber(x, y, z), "{at:?} is in the chamber");
    }
  }

  #[test]
  fn r359_the_levers_leave_the_passage_mouth_open() {
    for y in CHAMBER_LOW..=CHAMBER_LOW + 1 {
      let mouth = (PASSAGE_X, y, CENTRE_Z + 1);
      assert!(!LEVERS.contains(&mouth), "{mouth:?} is the passage mouth");
      assert_eq!(cell(mouth.0, mouth.1, mouth.2), Some(BlockKind::Air));
    }
  }

  #[test]
  fn r359_each_lever_faces_east_from_the_west_wall() {
    for p in LEVERS {
      let c = planned_at(p);
      assert_eq!(c.kind, BlockKind::Lever, "{p:?}");
      assert_eq!(prop(c, PropertyKey::AttachFace), Some(WALL), "{p:?}");
      let facing = prop(c, PropertyKey::HorizontalFacing);
      assert_eq!(facing, Some(EAST), "{p:?}");
      let (x, y, z) = p;
      assert_eq!(cell(x - 1, y, z), mossy(), "the wall it is mounted on");
    }
  }

  #[test]
  fn r359_the_hooks_face_each_other_along_the_string() {
    let near = planned_at(HOOK_NEAR);
    let far = planned_at(HOOK_FAR);
    assert_eq!(near.kind, BlockKind::TripwireHook);
    assert_eq!(far.kind, BlockKind::TripwireHook);
    assert_eq!(prop(near, PropertyKey::HorizontalFacing), Some(SOUTH));
    assert_eq!(prop(far, PropertyKey::HorizontalFacing), Some(NORTH));
    assert_eq!(prop(near, PropertyKey::AttachFace), Some(FLOOR));
    assert_eq!(prop(far, PropertyKey::AttachFace), Some(FLOOR));
    for s in STRINGS {
      let c = planned_at(s);
      assert_eq!(c.kind, BlockKind::Tripwire, "{s:?}");
      assert_eq!(prop(c, PropertyKey::HorizontalAxis), Some(AXIS_Z));
      let (near_z, far_z) = (HOOK_NEAR.2, HOOK_FAR.2);
      assert!(near_z < s.2 && s.2 < far_z, "{s:?} lies between the hooks");
    }
  }

  #[test]
  fn r359_each_hook_stands_on_the_passage_floor() {
    for (x, y, z) in [HOOK_NEAR, HOOK_FAR] {
      assert_eq!(cell(x, y - 1, z), mossy(), "the floor under the hook");
      assert_eq!(cell(x, y, z), Some(BlockKind::TripwireHook));
    }
  }

  #[test]
  fn r359_the_dispensers_face_west_and_hold_two_stacks_of_four_arrows() {
    for p in DISPENSERS {
      let c = planned_at(p);
      assert_eq!(c.kind, BlockKind::Dispenser, "{p:?}");
      assert_eq!(prop(c, PropertyKey::Facing), Some(FACING_WEST), "{p:?}");
      assert_eq!(c.arrows, Some(ARROWS), "{p:?}");
      assert_eq!(c.loot, None, "fixed arrows are not loot");
    }
    assert_eq!(ARROWS.picks(), 2, "two stacks (APPROX)");
    assert_eq!(ARROWS.count(), 4, "four arrows each (APPROX)");
  }

  #[test]
  fn r359_the_temple_chests_name_the_temple_loot() {
    for p in [MAIN_CHEST, HIDDEN_CHEST] {
      assert_eq!(planned_at(p).loot, Some(ChestLoot::JungleTemple), "{p:?}");
    }
  }

  #[test]
  fn r359_the_state_numbers_name_their_values() {
    assert_eq!(AttachFace::Floor.index(), FLOOR);
    assert_eq!(AttachFace::Wall.index(), WALL);
    assert_eq!(PropertyKey::HorizontalFacing.value_text(NORTH), "north");
    assert_eq!(PropertyKey::HorizontalFacing.value_text(EAST), "east");
    assert_eq!(PropertyKey::HorizontalFacing.value_text(SOUTH), "south");
    assert_eq!(PropertyKey::Facing.value_text(FACING_WEST), "west");
    assert_eq!(PropertyKey::HorizontalAxis.value_text(AXIS_Z), "z");
  }

  #[test]
  fn r359_the_grid_holds_each_planned_cell_at_its_place() {
    let g = grid(7);
    assert_eq!(g.size(), SIZE);
    for y in 0..SIZE[1] {
      for z in 0..SIZE[2] {
        for x in 0..SIZE[0] {
          assert_eq!(g.get(x, y, z), planned(x, y, z), "({x}, {y}, {z})");
        }
      }
    }
    assert_eq!(grid(7), grid(8), "the temple ignores the plan seed");
  }

  #[test]
  fn r359_the_temple_writes_its_arrows_as_pending_fills() {
    let (seed, origin) = seed_with_temple_in_chunk(Biome::Jungle);
    let k = ChunkPos::new(0, 0);
    let mut region = biome_region(k, Biome::Jungle);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    write_step(
      &mut region,
      &starts,
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let pending = region.take_pending_arrows();
    assert_eq!(pending.len(), 2, "two dispensers are pending");
    for &(cx, cy, cz) in &DISPENSERS {
      let at = BlockPos::new(origin.x + cx, origin.y + cy, origin.z + cz);
      assert!(pending.contains(&(at, ARROWS)), "no arrows at {at:?}");
    }
  }

  #[test]
  fn r353_the_base_is_13_by_15_and_7_high() {
    assert_eq!(SIZE, [13, 7, 15], "the size is APPROX (R353)");
  }

  #[test]
  fn r353_the_temple_steps_in_one_block_per_layer() {
    assert_eq!(cell(0, 0, 0), mossy(), "the base is solid");
    assert_eq!(cell(0, 1, 1), None, "the layer above is inset");
    assert_eq!(cell(6, 6, 7), mossy(), "the top strip is solid");
    assert_eq!(cell(6, 6, 6), mossy(), "the top strip is three long");
  }

  #[test]
  fn r353_the_temple_has_a_main_chest_and_a_hidden_chest() {
    assert_eq!(count_of(BlockKind::Chest), 2, "two chests [L1366]");
    assert_eq!(cell(6, 1, 7), Some(BlockKind::Chest), "the main chest");
    assert_eq!(cell(6, 1, 4), Some(BlockKind::Chest), "the hidden chest");
    assert_eq!(cell(6, 1, 5), Some(BlockKind::Air), "the niche to it");
  }

  #[test]
  fn r353_the_passage_leads_into_the_chamber() {
    let air = Some(BlockKind::Air);
    assert_eq!(cell(5, 1, 14), air, "the passage from the south face");
    assert_eq!(cell(5, 2, 9), air, "the passage through the wall");
    assert_eq!(cell(5, 1, 8), air, "the chamber it leads to");
  }

  #[test]
  fn r353_the_chests_are_written_with_the_temple_loot() {
    let (seed, origin) = seed_with_temple_in_chunk(Biome::Jungle);
    let k = ChunkPos::new(0, 0);
    let mut region = biome_region(k, Biome::Jungle);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let start = starts
      .iter()
      .find(|s| s.ty.name == "Jungle Temple")
      .expect("the seed gives a temple");
    assert_eq!(start.origin, origin, "the origin of the seed");
    write_step(
      &mut region,
      &starts,
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let pending = region.take_pending_chests();
    assert_eq!(pending.len(), 2, "two chests are pending");
    for &(cx, cy, cz) in &CHEST_CELLS {
      let at = BlockPos::new(origin.x + cx, origin.y + cy, origin.z + cz);
      let entry = (at, ChestLoot::JungleTemple);
      assert!(pending.contains(&entry), "no chest at {at:?}");
    }
  }

  #[test]
  fn r353_a_temple_takes_bamboo_jungle() {
    let (seed, _) = seed_with_temple_in_chunk(Biome::BambooJungle);
    let region = biome_region(ChunkPos::new(0, 0), Biome::BambooJungle);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert!(starts.iter().any(|s| s.ty.name == "Jungle Temple"));
  }

  #[test]
  fn r353_a_temple_is_not_placed_outside_the_jungle() {
    let (seed, _) = seed_with_temple_in_chunk(Biome::Jungle);
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let temple = starts.iter().any(|s| s.ty.name == "Jungle Temple");
    assert!(!temple, "a temple was placed on plains");
  }

  #[test]
  fn r353_the_same_seed_places_the_same_temple() {
    let (seed, origin) = seed_with_temple_in_chunk(Biome::Jungle);
    let region = biome_region(ChunkPos::new(0, 0), Biome::Jungle);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == "Jungle Temple");
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }
}
