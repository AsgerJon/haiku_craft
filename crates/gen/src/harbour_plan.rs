//! HarbourPlan: the island of the harbour, its paths, its four piers and
//! its house (docs/end_ship_design.md, 7.10 and 17; R604).
//!
//! The owner asked for a place, "The End City (to be designed)", at which
//! every End ship arrives. This is its ground: a flat island of End Stone,
//! bare but for four paths, their lamps, a pier for each heading and the
//! house in the middle (APPROX, R604).
//!
//! It is a function of the site alone. New land has it from the generator;
//! the session writes the same cells once into land that was saved before,
//! so `cells_in` is public. No cell comes twice, and the cells come layer
//! by layer from below, so that what carries is there before what stands
//! on it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;

use haiku_content::{
  BlockKind, BlockStateId, Content, PropertyKey, RockKind,
};
use haiku_core::{BlockPos, ChunkPos, ChunkRect, Direction, CHUNK_WIDTH};
use haiku_world::{ChestLoot, Chunk, ChunkRegion, ShipStock};

use crate::cell_box::CellBox;
use crate::great_ship::pier_cells;
use crate::harbour::Harbour;
use crate::house_plan::HousePlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The layers of the island at its edge and at most (APPROX, R604). It
/// gains one for every two blocks from the edge.
const THICKNESS: (i32, i32) = (3, 24);

/// The paved square round the house, in blocks from the middle: the least
/// and the greatest x, then those of z (APPROX, R604).
const SQUARE: [i32; 4] = [-12, 14, -11, 13];

/// Half the width of a path without its middle row (APPROX, R604).
const PATH_HALF: i32 = 1;

/// The two End Rods of a path, on posts of purpur: the blocks from the
/// middle of the island, and those from the middle row of the path to the
/// right of one who walks out (APPROX, R604).
const POSTS: [(i32, i32); 2] = [(28, 2), (48, -2)];

/// The blocks that a pier reaches from its quay over the void, and half its
/// width without the middle row: section 7.3 of the design.
const PIER: (i32, i32) = (40, 3);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The harbour of one world, block by block (R604).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarbourPlan {
  /// Where it lies.
  harbour: Harbour,
}

/// A cell with its block, and with what a container in it holds at first.
type Laid = (BlockPos, BlockStateId, Option<ShipStock>);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the top layer is End Stone Bricks so many blocks east and south
/// of the middle: on the rim, on the square, and on the four paths.
fn is_paved(dx: i32, dz: i32) -> bool {
  let rim = dx.abs().max(dz.abs()) == Harbour::HALF;
  let [x0, x1, z0, z1] = SQUARE;
  let square = (x0..=x1).contains(&dx) && (z0..=z1).contains(&dz);
  rim || square || dx.abs() <= PATH_HALF || dz.abs() <= PATH_HALF
}

/// The box between two cells that lie in opposite corners of it.
fn between(a: BlockPos, b: BlockPos) -> CellBox {
  CellBox::new(
    [a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)],
    [a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)],
  )
}

impl HarbourPlan {
  /// The harbour that lies at `harbour`.
  pub(crate) fn of(harbour: Harbour) -> HarbourPlan {
    HarbourPlan { harbour }
  }

  /// Writes the part that lies in `chunk`, a chunk of new land.
  pub(crate) fn write(&self, chunk: &mut Chunk, c: &Content) {
    let pos: ChunkPos = chunk.pos;
    for (at, state, _) in self.cells_in(pos, c) {
      let lx = u8::try_from(at.x - pos.min_block_x())
        .expect("a cell of the chunk has a local x");
      let lz = u8::try_from(at.z - pos.min_block_z())
        .expect("a cell of the chunk has a local z");
      chunk.set_raw(lx, at.y, lz, state, c);
    }
  }

  /// Records what the chests and the lecterns in the centre chunk of
  /// `region` hold, for the session to fill.
  ///
  /// Only where the container stands: land that was generated before the
  /// house was built and is decorated now holds air there. That land gets
  /// its house and its stocks from the session.
  pub(crate) fn record_stocks(&self, region: &mut ChunkRegion) {
    let content = region.content();
    let house = HousePlan::new(content);
    for (stock, cell) in house.stocks() {
      let at = self.house_cell(cell);
      if at.chunk() != region.center() {
        continue;
      }
      let kind = |state: BlockStateId| content.blocks.kind_of(state);
      let want = house.state(cell).map(kind);
      if want == Some(kind(region.block(at))) {
        region.push_pending_chest(at, ChestLoot::Ship(stock));
      }
    }
  }

  /// The cells of the harbour in `chunk`, each once, with the stock of a
  /// chest or a lectern: island, paths, piers and house, and the air in the
  /// rooms and over the piers. Empty for a chunk that it does not reach.
  pub fn cells_in(
    &self,
    chunk: ChunkPos,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)> {
    if !self.chunks().contains(chunk) {
      return Vec::new();
    }
    let parts = [
      self.island_in(chunk, c),
      self.posts(c),
      self.piers_in(chunk, c),
      self.house_in(chunk, c),
    ];
    // What comes later takes the place of the bare island.
    let mut cells: BTreeMap<(i32, i32, i32), Laid> = BTreeMap::new();
    for laid in parts.into_iter().flatten() {
      let at = laid.0;
      if at.chunk() == chunk {
        cells.insert((at.y, at.z, at.x), laid);
      }
    }
    cells.into_values().collect()
  }

  /// The chunks that hold a part of it.
  pub fn chunks(&self) -> ChunkRect {
    let area = self.area();
    ChunkRect {
      lo: BlockPos::new(area.lo[0], 0, area.lo[2]).chunk(),
      hi: BlockPos::new(area.hi[0], 0, area.hi[2]).chunk(),
    }
  }

  /// The box round all of it, from the lowest stone to the chimney.
  pub fn area(&self) -> CellBox {
    let BlockPos { x, y, z } = self.harbour.centre();
    let reach = Harbour::HALF + PIER.0;
    CellBox::new(
      [x - reach, y + 1 - THICKNESS.1, z - reach],
      [x + reach, y + HousePlan::HIGH[1], z + reach],
    )
  }

  /// The boxes of the four piers: floor, posts and the room to walk.
  pub fn piers(&self) -> [CellBox; 4] {
    Direction::HORIZONTAL.map(|heading| {
      let (dx, _, dz) = heading.offset();
      let (sx, _, sz) = heading.rotate_cw().offset();
      let quay = self.harbour.quay(heading);
      let (far, half) = PIER;
      between(
        quay.add(-half * dx, -1, -half * dz),
        quay.add(half * dx + far * sx, 2, half * dz + far * sz),
      )
    })
  }

  /// The box that nobody breaks or builds in: the house and its porch, and
  /// one cell round them.
  pub fn house(&self) -> CellBox {
    between(
      self.house_cell(HousePlan::LOW),
      self.house_cell(HousePlan::HIGH),
    )
  }

  /// The head of the bed.
  pub fn bed(&self) -> BlockPos {
    self.house_cell(HousePlan::BED)
  }

  /// The cell beside the bed in which the player rises.
  pub fn bedside(&self) -> BlockPos {
    self.house_cell(HousePlan::BEDSIDE)
  }

  /// The fire of the house.
  pub fn fire(&self) -> BlockPos {
    self.house_cell(HousePlan::FIRE)
  }

  /// The cells of the water of the bath.
  pub fn bath(&self) -> CellBox {
    let [low, high] = HousePlan::BATH;
    between(self.house_cell(low), self.house_cell(high))
  }

  /// The food chest, which is filled again.
  pub fn food_chest(&self) -> BlockPos {
    self.house_cell(HousePlan::FOOD)
  }

  /// The bare lectern, which waits for the book of the ship.
  pub fn bare_lectern(&self) -> BlockPos {
    self.house_cell(HousePlan::BARE)
  }

  /// The world cell of a cell of the house.
  fn house_cell(&self, cell: [i32; 3]) -> BlockPos {
    let middle = HousePlan::MIDDLE;
    self.harbour.centre().add(
      cell[0] - middle[0],
      cell[1] - middle[1],
      cell[2] - middle[2],
    )
  }

  /// The island in `chunk`: flat on top, and thinner toward its edge.
  fn island_in(&self, chunk: ChunkPos, c: &Content) -> Vec<Laid> {
    let rock = |kind| c.blocks.default_state(BlockKind::Rock(kind));
    let stone = rock(RockKind::EndStone);
    let bricks = rock(RockKind::EndStoneBricks);
    let centre = self.harbour.centre();
    let mut out = Vec::new();
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        let top = chunk.block(lx, centre.y, lz);
        let (dx, dz) = (top.x - centre.x, top.z - centre.z);
        let edge = Harbour::HALF - dx.abs().max(dz.abs());
        if edge < 0 {
          continue;
        }
        let paved = is_paved(dx, dz);
        out.push((top, if paved { bricks } else { stone }, None));
        let layers = (THICKNESS.0 + edge / 2).min(THICKNESS.1);
        for down in 1..layers {
          out.push((top.add(0, -down, 0), stone, None));
        }
      }
    }
    out
  }

  /// The lamps beside the four paths.
  fn posts(&self, c: &Content) -> Vec<Laid> {
    let purpur = BlockKind::Rock(RockKind::PurpurBlock);
    let post = c.blocks.default_state(purpur);
    let up = Direction::Up.index() as u8;
    let rod = c.blocks.default_state(BlockKind::EndRod);
    let rod = c.blocks.with_value(rod, PropertyKey::Facing, up);
    let mut out = Vec::new();
    for side in Direction::HORIZONTAL {
      let (dx, _, dz) = side.offset();
      let (sx, _, sz) = side.rotate_cw().offset();
      for (away, aside) in POSTS {
        let foot = self.harbour.centre().add(
          dx * away + sx * aside,
          1,
          dz * away + sz * aside,
        );
        out.push((foot, post, None));
        out.push((foot.add(0, 1, 0), rod, None));
      }
    }
    out
  }

  /// The piers of the ships of the four headings, as far as they reach into
  /// `chunk`.
  fn piers_in(&self, chunk: ChunkPos, c: &Content) -> Vec<Laid> {
    let mut out = Vec::new();
    for heading in Direction::HORIZONTAL {
      let cells = pier_cells(heading, self.harbour.quay(heading), c);
      let inside = cells.into_iter().filter(|(at, _)| at.chunk() == chunk);
      out.extend(inside.map(|(at, state)| (at, state, None)));
    }
    out
  }

  /// The part of the house in `chunk`.
  fn house_in(&self, chunk: ChunkPos, c: &Content) -> Vec<Laid> {
    let house = HousePlan::new(c);
    let ([x0, y0, z0], [x1, y1, z1]) = (HousePlan::LOW, HousePlan::HIGH);
    let mut out = Vec::new();
    for z in z0..=z1 {
      for x in x0..=x1 {
        if self.house_cell([x, y0, z]).chunk() != chunk {
          continue;
        }
        for y in y0..=y1 {
          let cell = [x, y, z];
          if let Some(state) = house.state(cell) {
            let stock = house.stock(cell);
            out.push((self.house_cell(cell), state, stock));
          }
        }
      }
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashMap;

  use haiku_core::{DimensionHeights, DimensionId, Rng};
  use haiku_world::World;

  use super::*;
  use crate::end_ground::islands_within;
  use crate::end_ship::EndShip;
  use crate::generator::Generator;

  /// The seed of the worlds the tests build.
  const SEED: i64 = 7;

  /// The generator of the End of `SEED`.
  fn end_generator() -> Generator {
    Generator::for_dimension(DimensionId::End, SEED, Content::get())
  }

  /// An End without chunks.
  fn empty_end() -> World {
    World::new_in(
      DimensionId::End.dimension_type(),
      SEED,
      Rng::new(1),
      Content::get(),
    )
  }

  /// Decorates `chunks` of `world` in the order given and returns what the
  /// session has to fill.
  fn decorate_in(
    g: &Generator,
    world: &mut World,
    chunks: &[ChunkPos],
  ) -> Vec<(BlockPos, ChestLoot)> {
    let mut pending = Vec::new();
    for &pos in chunks {
      let mut region = world.take_region(pos).expect("the ring is loaded");
      g.decorate(&mut region);
      pending.extend(region.take_pending_chests());
      world.put_region(region);
    }
    pending
  }

  /// All cells of the harbour, asserted to come once and in their chunk.
  fn all_cells(plan: &HarbourPlan) -> HashMap<BlockPos, BlockStateId> {
    let c = Content::get();
    let mut out = HashMap::new();
    for chunk in plan.chunks().positions() {
      let mut layer = i32::MIN;
      for (at, state, _) in plan.cells_in(chunk, c) {
        assert_eq!(at.chunk(), chunk, "{at:?} belongs to another chunk");
        assert!(at.y >= layer, "{at:?} comes after a higher cell");
        layer = at.y;
        assert_eq!(out.insert(at, state), None, "{at:?} came twice");
      }
    }
    out
  }

  #[test]
  fn r604_the_harbour_is_whole_in_any_order_of_chunks() {
    let c = Content::get();
    let g = end_generator();
    let plan = g.harbour_plan();
    let chunks: Vec<ChunkPos> = plan.chunks().positions().collect();
    let mut reversed = chunks.clone();
    reversed.reverse();
    let mut worlds = Vec::new();
    for order in [&chunks, &reversed] {
      let mut world = empty_end();
      let ring = plan.chunks().grown(1);
      for pos in ring.positions().filter(|pos| !chunks.contains(pos)) {
        world.insert_chunk(g.generate_terrain(pos));
      }
      for &pos in order {
        world.insert_chunk(g.generate_terrain(pos));
      }
      let mut stocks = decorate_in(&g, &mut world, order);
      // The town round it has six of its own (R642).
      assert_eq!(stocks.len(), 5 + 6, "house and town");
      stocks.retain(|(at, _)| plan.house().contains(*at));
      assert_eq!(stocks.len(), 5, "two chests and three lecterns");
      for (at, loot) in stocks {
        let ChestLoot::Ship(stock) = loot else {
          panic!("{loot:?} is no stock of the house");
        };
        let there = HousePlan::new(c)
          .stocks()
          .into_iter()
          .find(|(_, cell)| plan.house_cell(*cell) == at)
          .map(|(stock, _)| stock);
        assert_eq!(there, Some(stock), "{at:?}");
      }
      worlds.push(world);
    }
    let cells = all_cells(&plan);
    // What the town draws takes the place of the bare ground (R642).
    let mut town: HashMap<BlockPos, BlockStateId> = HashMap::new();
    for chunk in g.harbour_town().chunks().positions() {
      let drawn = g.harbour_town().cells_in(chunk, c);
      town.extend(drawn.into_iter().map(|(at, state, _)| (at, state)));
    }
    for at in plan.area().expand(3).cells() {
      let state = worlds[0].block(at).expect("the ring is loaded");
      assert_eq!(worlds[1].block(at), Some(state), "another order {at:?}");
      let want = town.get(&at).or_else(|| cells.get(&at)).copied();
      let want = want.unwrap_or(BlockStateId::AIR);
      assert_eq!(state, want, "{at:?}: {:?}", c.blocks.kind_of(want));
    }
    for (at, state) in &cells {
      assert!(plan.area().contains(*at), "{at:?} is outside the area");
      // Nothing of it falls down as soon as its neighbour changes.
      let stands = worlds[0].can_survive(*state, *at);
      assert!(stands, "{:?} at {at:?}", c.blocks.kind_of(*state));
    }
  }

  #[test]
  fn r604_the_island_is_flat_and_thinner_toward_its_edge() {
    let c = Content::get();
    let plan = HarbourPlan::of(Harbour::of(SEED));
    let cells = all_cells(&plan);
    let centre = plan.harbour.centre();
    let kind = |dx: i32, dy: i32, dz: i32| {
      let state = cells.get(&centre.add(dx, dy, dz));
      state.map(|&state| c.blocks.kind_of(state))
    };
    let stone = Some(BlockKind::Rock(RockKind::EndStone));
    let bricks = Some(BlockKind::Rock(RockKind::EndStoneBricks));
    // The layers of a column, from the top down to the last one.
    for (dx, dz, layers) in [
      (64, 20, 3),
      (-63, 40, 3),
      (30, -62, 4),
      (-44, 30, 13),
      (20, 22, 24),
      (30, 30, 20),
    ] {
      assert_eq!(kind(dx, 1 - layers, dz), stone, "{dx} {dz}");
      assert_eq!(kind(dx, -layers, dz), None, "{dx} {dz}");
      assert_eq!(kind(dx, 1, dz), None, "nothing stands at {dx} {dz}");
    }
    // Rim, square and paths; the bare ground beside them.
    for (dx, dz) in [(64, 20), (-64, -64), (14, 13), (-12, -11), (-40, 1)] {
      assert_eq!(kind(dx, 0, dz), bricks, "{dx} {dz}");
    }
    for (dx, dz) in [(63, 20), (15, 13), (-13, -11), (-40, 2)] {
      assert_eq!(kind(dx, 0, dz), stone, "{dx} {dz}");
    }
    assert_eq!(kind(65, 0, 20), None, "the void begins");
    // The lamps beside the path to the east and that to the south.
    for (dx, dz) in [(28, 2), (48, -2), (-2, 28), (2, 48)] {
      let purpur = BlockKind::Rock(RockKind::PurpurBlock);
      assert_eq!(kind(dx, 1, dz), Some(purpur), "{dx} {dz}");
      assert_eq!(kind(dx, 2, dz), Some(BlockKind::EndRod), "{dx} {dz}");
    }
  }

  #[test]
  fn r604_a_ship_of_each_heading_finds_a_pier_at_her_quay() {
    let c = Content::get();
    let harbour = Harbour::of(SEED);
    let plan = HarbourPlan::of(harbour);
    let cells = all_cells(&plan);
    let piers = plan.piers();
    for (heading, area) in Direction::HORIZONTAL.into_iter().zip(piers) {
      let quay = harbour.quay(heading);
      let pier = pier_cells(heading, quay, c);
      let mut count = 0;
      for (at, state) in pier {
        assert!(area.contains(at), "{at:?} of the pier {heading:?}");
        assert_eq!(cells.get(&at), Some(&state), "{at:?} {heading:?}");
        count += 1;
      }
      assert_eq!(area.volume(), count, "the box holds nothing else");
      // From the door to the end of the pier one walks on the level.
      let (sx, _, sz) = heading.rotate_cw().offset();
      for away in 15..=104 {
        let floor = plan.harbour.centre().add(sx * away, 0, sz * away);
        let state = cells.get(&floor).copied();
        assert!(state.is_some_and(|s| s != BlockStateId::AIR), "{floor:?}");
        for up in [1, 2] {
          let room = cells.get(&floor.add(0, up, 0));
          assert!(
            room.is_none_or(|&s| s == BlockStateId::AIR),
            "something stands {up} over {floor:?}"
          );
        }
      }
    }
  }

  #[test]
  fn r604_the_named_places_lie_in_the_house_in_the_middle() {
    let c = Content::get();
    let plan = HarbourPlan::of(Harbour::of(SEED));
    let cells = all_cells(&plan);
    let kind = |at: BlockPos| c.blocks.kind_of(cells[&at]);
    let centre = plan.harbour.centre();
    assert_eq!(plan.bed(), centre.add(9, 1, 3), "the head of the bed");
    assert!(matches!(kind(plan.bed()), BlockKind::Bed(_)));
    assert_eq!(plan.bedside(), centre.add(8, 1, 2));
    assert_eq!(cells[&plan.bedside()], BlockStateId::AIR);
    assert_eq!(kind(plan.fire()), BlockKind::Brazier);
    assert_eq!(kind(plan.food_chest()), BlockKind::Chest);
    assert_eq!(kind(plan.bare_lectern()), BlockKind::Lectern);
    assert_eq!(plan.bath().volume(), 12);
    assert!(plan.bath().cells().all(|at| kind(at) == BlockKind::Water));
    let house = plan.house();
    assert_eq!(house.size(), [21, 11, 19]);
    for at in [plan.bed(), plan.food_chest(), plan.bare_lectern()] {
      assert!(house.contains(at));
    }
    // The path from the door goes on to the south quay.
    let door = kind(centre.add(0, 1, 6));
    assert!(matches!(door, BlockKind::WoodDoor(_)), "{door:?}");
  }

  #[test]
  fn r604_old_land_gets_no_stock_from_the_decoration() {
    // The chunks were generated before the house was built, saved as
    // terrain, and are decorated now: they hold air where a chest belongs.
    let g = end_generator();
    let plan = g.harbour_plan();
    let mut world = empty_end();
    let house: Vec<ChunkPos> = {
      let area = plan.house();
      let corner = |at: [i32; 3]| BlockPos::new(at[0], 0, at[2]).chunk();
      let rect = ChunkRect {
        lo: corner(area.lo),
        hi: corner(area.hi),
      };
      for pos in rect.grown(1).positions() {
        world.insert_chunk(Chunk::new(pos, DimensionHeights::END));
      }
      rect.positions().collect()
    };
    assert!(decorate_in(&g, &mut world, &house).is_empty());
    for at in plan.house().cells() {
      assert_eq!(world.block(at), Some(BlockStateId::AIR), "{at:?}");
    }
  }

  #[test]
  fn r604_the_harbour_of_1000_seeds_stands_free() {
    for seed in 0..1000 {
      let plan = HarbourPlan::of(Harbour::of(seed));
      let near = islands_within(seed, &plan.area(), 8);
      assert!(near.is_empty(), "seed {seed}: {near:?}");
      let ships = EndShip::touching(seed, &plan.area().expand(8));
      assert!(ships.is_empty(), "seed {seed}: {ships:?}");
    }
  }

  #[test]
  fn r604_a_chunk_beside_the_harbour_holds_nothing_of_it() {
    let c = Content::get();
    let plan = HarbourPlan::of(Harbour::of(SEED));
    let rect = plan.chunks();
    for pos in rect.grown(1).positions().filter(|p| !rect.contains(*p)) {
      assert!(plan.cells_in(pos, c).is_empty(), "{pos:?}");
      let plain = Chunk::new(pos, DimensionHeights::END);
      let mut chunk = Chunk::new(pos, DimensionHeights::END);
      plan.write(&mut chunk, c);
      assert_eq!(chunk, plain);
    }
  }
}
