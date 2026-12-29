//! EndShip: an End ship moored at an outer island of the End, the place
//! where a survival player finds an Elytra (Spec 3.17.2, L1410; R567).
//!
//! The spec puts the ship in an End City: "the ship holds an Elytra in a
//! frame" [L1410]. The city is 20 templates that the spec does not give
//! block by block, so only the ship is built, with a pier to its island
//! (APPROX, see `end_ship_shape.rs`). The sites come from the End Cities
//! set of the spec: spacing 20, separation 11, triangular [L984].
//!
//! Gaps, stated and not faked: the towers, bridges and other pieces of
//! the city; the item frame, which this game does not have, so the Elytra
//! lies in the chest of the hold; the Shulkers that guard the city
//! [L1410], which are not a mob here; the End Highlands and End Midlands
//! [L1013], which are not biomes here (see `in_region`); and a chunk that
//! was saved before R567, which keeps its plain terrain, so a ship that
//! reaches into such a chunk is cut there.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::BlockKind;
use haiku_core::{BlockPos, ChunkPos, ChunkRect, CHUNK_WIDTH};
use haiku_world::{ChestLoot, ChunkRegion};

use crate::cell_box::CellBox;
use crate::end_island::{EndIsland, CELL_WIDTH, OUTER_MIN_DISTANCE};
use crate::end_ship_shape::{cell, CHEST, DECK, PIER_Z, SIZE};
use crate::placement::Placement;
use crate::set_kind::SetKind;
use crate::structure_set::StructureSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The smallest radius of an island that carries a ship, in blocks
/// (R567). APPROX: the spec allows a city in the End Highlands and the
/// End Midlands and in no other End biome [L1013]; those biomes are not
/// built, so the small islands stand for the biomes that are left out.
pub(crate) const MIN_RADIUS: i32 = 10;

/// The lowest flat top of an island that carries a ship (R567). APPROX:
/// "high enough to carry it" is read as no lower than the top of the
/// central island, layer 64 (R391). The spec gives no height.
pub(crate) const MIN_TOP: i32 = 64;

/// The regions searched on each side of the asker's own region for the
/// nearest ship (R567). APPROX: 16 regions of 20 chunks are 5,120 blocks.
const LOCATE_REACH: i32 = 16;

/// The chunks from a candidate to the farthest column of its box (see
/// `EndShip::meeting`).
const BOX_REACH: i32 = 13;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One End ship with its pier, placed in the world (R567).
///
/// A ship is a function of the seed and of its spread region alone, so
/// every chunk that its box meets derives the same ship and writes its
/// own columns of it, in any order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndShip {
  /// The west, low and north corner of the box of the pier and the ship.
  origin: BlockPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndShip {
  /// The ship of the spread region `region` in the world with `seed`, or
  /// `None` when the region holds none (R567).
  ///
  /// The region's candidate chunk is the one of the End Cities set
  /// [L984]. The spec then asks for an allowed biome at the candidate
  /// [L968]. APPROX, since the End biomes are not built: the candidate
  /// names the island cell that its middle column lies in, and the ship
  /// is moored at the island of that cell when the island is at least
  /// `MIN_RADIUS` wide and `MIN_TOP` high. The deck lies level with the
  /// island's top, and the pier starts at the island's centre column. A
  /// box that reaches into the zone the outer islands keep clear round
  /// the central island is refused (see `clear_of_centre`).
  ///
  /// The spec gives no chance that a city has a ship, so every site has
  /// one. Two candidates never name the same island cell: candidates of
  /// two regions lie at least 12 chunks apart on one axis (20 less the
  /// largest offset of 8), which is the 192 blocks of a cell (the test
  /// `r567_no_island_carries_two_ships` checks it).
  pub(crate) fn in_region(seed: i64, region: ChunkPos) -> Option<EndShip> {
    let island = island_of(seed, region)?;
    if island.radius < MIN_RADIUS || island.top < MIN_TOP {
      return None;
    }
    let ship = EndShip {
      origin: BlockPos::new(
        island.centre_x,
        island.top - DECK,
        island.centre_z - PIER_Z,
      ),
    };
    ship.clear_of_centre().then_some(ship)
  }

  /// The ships whose boxes have a column in `chunk` (R567).
  ///
  /// A box lies within 13 chunks of its candidate: the island centre is
  /// at most 168 blocks from the candidate's middle column and the box
  /// reaches 38 blocks past the centre. A region is 20 chunks wide, so
  /// only the candidates of the chunk's own region and of the eight
  /// round it can reach the chunk (the test
  /// `r567_every_chunk_that_a_ship_meets_lists_it` checks it).
  pub(crate) fn meeting(seed: i64, chunk: ChunkPos) -> Vec<EndShip> {
    let here = end_cities().region_of(chunk);
    let mut out = Vec::new();
    for dz in -1..=1 {
      for dx in -1..=1 {
        let region = ChunkPos::new(here.x + dx, here.z + dz);
        let ship = EndShip::in_region(seed, region);
        out.extend(ship.filter(|s| s.meets(chunk)));
      }
    }
    out
  }

  /// The ships whose boxes share a cell with `area`, for the great ships,
  /// which keep clear of them (R600).
  pub(crate) fn touching(seed: i64, area: &CellBox) -> Vec<EndShip> {
    let set = end_cities();
    let round = |corner: [i32; 3], by: i32| {
      let chunk = BlockPos::new(corner[0], 0, corner[2]).chunk();
      set.region_of(ChunkPos::new(chunk.x + by, chunk.z + by))
    };
    ChunkRect {
      lo: round(area.lo, -BOX_REACH),
      hi: round(area.hi, BOX_REACH),
    }
    .positions()
    .filter_map(|region| EndShip::in_region(seed, region))
    .filter(|ship| ship.bounds().intersects(area))
    .collect()
  }

  /// The ship whose mooring lies nearest to column (`x`, `z`), among the
  /// regions within `LOCATE_REACH` of the column's own, or `None` when
  /// none of them holds a ship (R567). Of two ships at the same distance
  /// the one of the lower region wins, by z and then by x.
  pub(crate) fn nearest(seed: i64, x: i32, z: i32) -> Option<EndShip> {
    let here = end_cities().region_of(BlockPos::new(x, 0, z).chunk());
    let mut best: Option<(i64, EndShip)> = None;
    for dz in -LOCATE_REACH..=LOCATE_REACH {
      for dx in -LOCATE_REACH..=LOCATE_REACH {
        let region = ChunkPos::new(here.x + dx, here.z + dz);
        let Some(ship) = EndShip::in_region(seed, region) else {
          continue;
        };
        let away = ship.distance_sq(x, z);
        if best.is_none_or(|(least, _)| away < least) {
          best = Some((away, ship));
        }
      }
    }
    best.map(|(_, ship)| ship)
  }

  /// Writes the cells of every ship that reaches the centre chunk of
  /// `region` (R567). Each chunk writes its own columns of a ship, so a
  /// ship across chunk borders is whole once its chunks are decorated.
  ///
  /// The generator does not call it any more, so new land has none of these
  /// ships. Those of older worlds stand in their saved chunks (R605). It is
  /// here to build the land of such a world.
  ///
  /// # Panics
  ///
  /// As `write`.
  pub fn decorate(region: &mut ChunkRegion, seed: i64) {
    for ship in EndShip::meeting(seed, region.center()) {
      ship.write(region);
    }
  }

  /// The box of the pier and the ship, in world cells.
  pub fn bounds(&self) -> CellBox {
    let [w, h, d] = SIZE;
    let o = self.origin;
    CellBox::new([o.x, o.y, o.z], [o.x + w - 1, o.y + h - 1, o.z + d - 1])
  }

  /// The cell a walker stands in where the pier begins, above the centre
  /// column of the island.
  pub fn mooring(&self) -> BlockPos {
    let o = self.origin;
    BlockPos::new(o.x, o.y + DECK + 1, o.z + PIER_Z)
  }

  /// The cell of the chest in the hold, which holds the Elytra.
  pub fn chest(&self) -> BlockPos {
    let o = self.origin;
    BlockPos::new(o.x + CHEST.0, o.y + CHEST.1, o.z + CHEST.2)
  }

  /// Whether the whole box lies at least `OUTER_MIN_DISTANCE` blocks from
  /// the origin, outside the zone that the outer islands keep clear
  /// round the central island (R391). APPROX: the spec gives no distance
  /// at which the outer islands and the cities begin, so the zone is the
  /// one of R391.
  fn clear_of_centre(&self) -> bool {
    let b = self.bounds();
    // The column of the box that lies nearest to the origin.
    let x = i64::from(0_i32.clamp(b.lo[0], b.hi[0]));
    let z = i64::from(0_i32.clamp(b.lo[2], b.hi[2]));
    let zone = i64::from(OUTER_MIN_DISTANCE);
    x * x + z * z >= zone * zone
  }

  /// Whether the box has a column in `chunk`.
  fn meets(&self, chunk: ChunkPos) -> bool {
    let [w, _, d] = SIZE;
    let xs = span_in(self.origin.x, w, chunk.min_block_x());
    let zs = span_in(self.origin.z, d, chunk.min_block_z());
    !xs.is_empty() && !zs.is_empty()
  }

  /// The squared distance across from column (`x`, `z`) to the mooring.
  fn distance_sq(&self, x: i32, z: i32) -> i64 {
    let at = self.mooring();
    let dx = i64::from(at.x) - i64::from(x);
    let dz = i64::from(at.z) - i64::from(z);
    dx * dx + dz * dz
  }

  /// Writes the cells of this ship that lie in the centre chunk of
  /// `region`, and records its chest for the session to fill when the
  /// chest lies in that chunk.
  ///
  /// # Panics
  ///
  /// When a cell lies outside the height range of the region, which the
  /// island heights rule out: the box spans the layers 57 to 116.
  fn write(&self, region: &mut ChunkRegion) {
    let centre = region.center();
    let content = region.content();
    let [w, h, d] = SIZE;
    let o = self.origin;
    for y in 0..h {
      for z in span_in(o.z, d, centre.min_block_z()) {
        for x in span_in(o.x, w, centre.min_block_x()) {
          let Some(kind) = cell(x - o.x, y, z - o.z) else {
            continue;
          };
          let pos = BlockPos::new(x, o.y + y, z);
          region.set_block(pos, content.blocks.default_state(kind));
          if kind == BlockKind::Chest {
            region.push_pending_chest(pos, ChestLoot::EndShip);
          }
        }
      }
    }
  }
}

/// The End Cities set of the spec: spacing 20, separation 11, triangular
/// [L984].
///
/// # Panics
///
/// When the set is not a spread set, which `SetKind::placement` rules
/// out.
fn end_cities() -> StructureSet {
  match SetKind::EndCities.placement() {
    Placement::Spread(set) => set,
    Placement::Rings(_) => panic!("End Cities are a spread set [L984]"),
  }
}

/// The outer island of the cell that the candidate of `region` names
/// with its middle column, or `None` when the cell holds no island or
/// the candidate fails the frequency of its set (R567).
fn island_of(seed: i64, region: ChunkPos) -> Option<EndIsland> {
  let set = end_cities();
  let candidate = set.candidate(seed, region);
  if !set.passes_frequency(seed, candidate) {
    return None;
  }
  let x = candidate.min_block_x() + CHUNK_WIDTH / 2;
  let z = candidate.min_block_z() + CHUNK_WIDTH / 2;
  EndIsland::in_cell(
    seed,
    x.div_euclid(CELL_WIDTH),
    z.div_euclid(CELL_WIDTH),
  )
}

/// The columns of `lo..lo + len` that lie in the chunk starting at
/// `chunk_lo`. Empty when they do not meet.
fn span_in(lo: i32, len: i32, chunk_lo: i32) -> Range<i32> {
  lo.max(chunk_lo)..(lo + len).min(chunk_lo + CHUNK_WIDTH)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use haiku_content::{BlockStateId, Content, RockKind};
  use haiku_core::{DimensionId, Rng};
  use haiku_world::World;

  use super::*;
  use crate::end_ship_shape::PIER;
  use crate::generator::Generator;

  /// The seed of the worlds the tests build.
  const SEED: i64 = 7;

  /// The ships of the regions from -`half` to `half` on both axes.
  fn ships(seed: i64, half: i32) -> Vec<EndShip> {
    let mut out = Vec::new();
    for rz in -half..=half {
      for rx in -half..=half {
        out.extend(EndShip::in_region(seed, ChunkPos::new(rx, rz)));
      }
    }
    out
  }

  /// The first ship of `SEED` in the 17 by 17 regions round the origin.
  fn first_ship() -> EndShip {
    ships(SEED, 8)
      .into_iter()
      .next()
      .expect("a ship in 17 by 17 regions")
  }

  /// The chunks that the box of `ship` has columns in, from the north
  /// west one to the south east one.
  fn chunks_of(ship: &EndShip) -> Vec<ChunkPos> {
    let b = ship.bounds();
    let lo = BlockPos::new(b.lo[0], 0, b.lo[2]).chunk();
    let hi = BlockPos::new(b.hi[0], 0, b.hi[2]).chunk();
    let mut out = Vec::new();
    for cz in lo.z..=hi.z {
      for cx in lo.x..=hi.x {
        out.push(ChunkPos::new(cx, cz));
      }
    }
    out
  }

  /// A world of the End that holds the terrain of the chunks of `ship`
  /// and of one ring of chunks round them.
  fn terrain_round(g: &Generator, ship: &EndShip) -> World {
    let chunks = chunks_of(ship);
    let (first, last) = (chunks[0], chunks[chunks.len() - 1]);
    let mut world = World::new_in(
      DimensionId::End.dimension_type(),
      SEED,
      Rng::new(1),
      Content::get(),
    );
    for cz in first.z - 1..=last.z + 1 {
      for cx in first.x - 1..=last.x + 1 {
        world.insert_chunk(g.generate_terrain(ChunkPos::new(cx, cz)));
      }
    }
    world
  }

  /// Decorates `chunks` of `world` in the order given, as they were before
  /// R605, and returns the chests that the decoration left pending.
  fn decorate_in(
    g: &Generator,
    world: &mut World,
    chunks: &[ChunkPos],
  ) -> Vec<(BlockPos, ChestLoot)> {
    let mut chests = Vec::new();
    for &pos in chunks {
      let mut region = world.take_region(pos).expect("the ring is loaded");
      g.decorate(&mut region);
      EndShip::decorate(&mut region, SEED);
      chests.extend(region.take_pending_chests());
      world.put_region(region);
    }
    chests
  }

  /// The generator of the End of `SEED`.
  fn end_generator() -> Generator {
    Generator::for_dimension(DimensionId::End, SEED, Content::get())
  }

  #[test]
  fn r567_the_sites_are_a_pure_function_of_the_seed() {
    let first = ships(SEED, 8);
    assert!(!first.is_empty(), "no ship in 17 by 17 regions");
    assert_eq!(first, ships(SEED, 8), "the same seed, the same sites");
    assert_ne!(first, ships(SEED + 1, 8), "another seed, other sites");
  }

  #[test]
  fn r567_no_site_lies_inside_the_zone_of_the_central_island() {
    let zone = i64::from(OUTER_MIN_DISTANCE);
    for seed in [1_i64, SEED, 1234] {
      for ship in ships(seed, 6) {
        let b = ship.bounds();
        for z in b.lo[2]..=b.hi[2] {
          for x in b.lo[0]..=b.hi[0] {
            let (dx, dz) = (i64::from(x), i64::from(z));
            assert!(
              dx * dx + dz * dz >= zone * zone,
              "{ship:?} of seed {seed} reaches column {x} {z}"
            );
          }
        }
      }
    }
  }

  #[test]
  fn r567_a_box_that_reaches_into_the_central_zone_is_refused() {
    let at = |x: i32, z: i32| EndShip {
      origin: BlockPos::new(x, 60, z),
    };
    // The box is 39 by 29 columns from its origin.
    assert!(!at(130, -14).clear_of_centre(), "130 blocks east");
    assert!(at(160, -14).clear_of_centre(), "160 blocks east");
    assert!(!at(-190, 0).clear_of_centre(), "its east end is at -152");
    assert!(at(-200, 0).clear_of_centre(), "its east end is at -162");
    assert!(at(120, 120).clear_of_centre(), "170 blocks on the diagonal");
    assert!(!at(-10, -10).clear_of_centre(), "over the origin");
  }

  #[test]
  fn r567_a_ship_is_moored_at_an_island_that_can_carry_it() {
    let mut refused = 0;
    for rz in -8..=8 {
      for rx in -8..=8 {
        let region = ChunkPos::new(rx, rz);
        let ship = EndShip::in_region(SEED, region);
        let Some(island) = island_of(SEED, region) else {
          assert_eq!(ship, None, "a ship without an island in {region:?}");
          continue;
        };
        if island.radius < MIN_RADIUS || island.top < MIN_TOP {
          assert_eq!(ship, None, "a ship on {island:?}");
          refused += 1;
          continue;
        }
        let Some(ship) = ship else {
          continue;
        };
        let at = ship.mooring();
        assert_eq!((at.x, at.z), (island.centre_x, island.centre_z));
        assert_eq!(at.y, island.top + 1, "the pier lies on the top");
      }
    }
    assert!(refused > 0, "no island was too small or too low");
  }

  #[test]
  fn r567_no_island_carries_two_ships() {
    for seed in [SEED, 99] {
      let mut seen = HashSet::new();
      for ship in ships(seed, 10) {
        let at = ship.mooring();
        assert!(seen.insert((at.x, at.z)), "two ships at {at:?}");
      }
      assert!(seen.len() > 20, "only {} ships", seen.len());
    }
  }

  #[test]
  fn r567_every_chunk_that_a_ship_meets_lists_it() {
    let all = ships(SEED, 4);
    assert!(!all.is_empty(), "no ship in 9 by 9 regions");
    for ship in all {
      let chunks = chunks_of(&ship);
      assert!(chunks.len() >= 6, "39 by 29 columns cross chunk borders");
      for &chunk in &chunks {
        assert!(
          EndShip::meeting(SEED, chunk).contains(&ship),
          "{chunk:?} does not list {ship:?}"
        );
      }
      let west = ChunkPos::new(chunks[0].x - 1, chunks[0].z);
      assert!(!EndShip::meeting(SEED, west).contains(&ship));
    }
  }

  #[test]
  fn r600_a_box_that_touches_a_ship_lists_her_from_every_side() {
    for ship in ships(SEED, 3) {
      let b = ship.bounds();
      // One cell at each of two opposite corners, and one beyond.
      for corner in [b.lo, b.hi] {
        let cell = CellBox::new(corner, corner);
        assert!(EndShip::touching(SEED, &cell).contains(&ship));
      }
      let beyond = [b.lo[0] - 1, b.lo[1], b.lo[2]];
      let cell = CellBox::new(beyond, beyond);
      assert!(!EndShip::touching(SEED, &cell).contains(&ship));
      // A long box that only its middle brings near her.
      let wide = CellBox::new(
        [b.lo[0] - 900, b.lo[1], b.lo[2]],
        [b.hi[0] + 900, b.hi[1], b.hi[2]],
      );
      assert!(EndShip::touching(SEED, &wide).contains(&ship));
    }
  }

  #[test]
  fn r567_a_ship_across_chunk_borders_is_whole_in_any_order() {
    let c = Content::get();
    let g = end_generator();
    let ship = first_ship();
    let chunks = chunks_of(&ship);
    let mut forward = terrain_round(&g, &ship);
    decorate_in(&g, &mut forward, &chunks);
    let mut reversed = chunks.clone();
    reversed.reverse();
    let mut backward = terrain_round(&g, &ship);
    decorate_in(&g, &mut backward, &reversed);
    let o = ship.bounds().lo;
    let mut written = 0;
    for p in ship.bounds().cells() {
      let block = forward.block(p).expect("the chunk is loaded");
      assert_eq!(Some(block), backward.block(p), "the orders differ {p:?}");
      if let Some(kind) = cell(p.x - o[0], p.y - o[1], p.z - o[2]) {
        assert_eq!(block, c.blocks.default_state(kind), "{kind:?} {p:?}");
        written += 1;
      }
    }
    assert!(written > 3000, "only {written} cells of the ship");
  }

  #[test]
  fn r605_new_land_has_no_small_ship() {
    let g = end_generator();
    let ship = first_ship();
    let mut world = terrain_round(&g, &ship);
    let bare = world.clone();
    for pos in chunks_of(&ship) {
      let mut region = world.take_region(pos).expect("the ring is loaded");
      g.decorate(&mut region);
      assert!(region.take_pending_chests().is_empty(), "{pos:?}");
      world.put_region(region);
    }
    for at in ship.bounds().cells() {
      assert_eq!(world.block(at), bare.block(at), "at {at:?}");
    }
  }

  #[test]
  fn r567_a_generated_ship_holds_one_chest_for_the_elytra() {
    let c = Content::get();
    let g = end_generator();
    let ship = first_ship();
    let mut world = terrain_round(&g, &ship);
    let mut chests = decorate_in(&g, &mut world, &chunks_of(&ship));
    // Another ship may share a chunk with this one, never a cell.
    chests.retain(|(at, _)| ship.bounds().contains(*at));
    assert_eq!(chests, [(ship.chest(), ChestLoot::EndShip)]);
    let chest = c.blocks.default_state(BlockKind::Chest);
    let found: Vec<BlockPos> = ship
      .bounds()
      .cells()
      .filter(|&p| world.block(p) == Some(chest))
      .collect();
    assert_eq!(found, [ship.chest()], "one chest block in the box");
  }

  #[test]
  fn r567_the_pier_lies_flush_with_the_top_of_its_island() {
    let c = Content::get();
    let g = end_generator();
    let ship = first_ship();
    let mut world = terrain_round(&g, &ship);
    decorate_in(&g, &mut world, &chunks_of(&ship));
    let air = Some(BlockStateId::AIR);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let at = ship.mooring();
    // The island's own top beside the pier, two columns from its middle.
    let beside = at.add(0, -1, 2);
    assert_eq!(world.block(beside), Some(stone), "the top of the island");
    assert_eq!(world.block(beside.add(0, 1, 0)), air, "nothing on it");
    // The way from the middle of the island to the gap in the rail.
    for dx in 0..=PIER {
      let feet = at.add(dx, 0, 0);
      assert_ne!(world.block(feet.add(0, -1, 0)), air, "a gap {feet:?}");
      assert_eq!(world.block(feet), air, "the feet at {feet:?}");
      assert_eq!(world.block(feet.add(0, 1, 0)), air, "the head {feet:?}");
    }
  }

  #[test]
  fn r567_the_nearest_ship_is_no_farther_than_any_other() {
    for (x, z) in [(0, 0), (1000, -700), (-333, 4321)] {
      let near = EndShip::nearest(SEED, x, z).expect("a ship in reach");
      let least = near.distance_sq(x, z);
      let here = end_cities().region_of(BlockPos::new(x, 0, z).chunk());
      for rz in -6..=6 {
        for rx in -6..=6 {
          let region = ChunkPos::new(here.x + rx, here.z + rz);
          if let Some(other) = EndShip::in_region(SEED, region) {
            assert!(other.distance_sq(x, z) >= least, "{other:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r567_only_the_generator_of_the_end_finds_a_ship() {
    let c = Content::get();
    let end = end_generator();
    assert!(end.end_ship_nearest(0, 0).is_some());
    assert_eq!(end.end_ship_nearest(0, 0), EndShip::nearest(SEED, 0, 0));
    let ship = first_ship();
    let chunk = ship.chest().chunk();
    assert_eq!(end.end_ships_meeting(chunk), vec![ship]);
    for dimension in [DimensionId::Overworld, DimensionId::Nether] {
      let g = Generator::for_dimension(dimension, SEED, c);
      assert_eq!(g.end_ship_nearest(0, 0), None, "{dimension:?}");
      assert!(g.end_ships_meeting(chunk).is_empty(), "{dimension:?}");
    }
  }
}
