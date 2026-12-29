//! GreatShip: one great End ship, moored at an outer island of the End
//! (docs/end_ship_design.md, 2, 7.3 and 7.4; R600).
//!
//! The owner asked for a ship much larger than that of R567, which can move.
//! Her blocks never do: they lie in the docks, `DOCKS_SHIFT` blocks east of
//! the place where she is seen, and one vector says where that is. So a
//! ship has two places for each cell of the plan: a land cell, where she is
//! seen at her pier, and a dock cell, where the block is.
//!
//! She is a function of the seed and of her group alone. A group is 960 by
//! 960 blocks and holds at most one ship, whole, so every dock chunk
//! belongs to one group and writes its own columns, in any order. All
//! distances and chances are our own (APPROX, R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_content::{BlockKind, BlockStateId, Content, DyeColor, RockKind};
use haiku_core::{
  Axis, BlockPos, ChunkPos, ChunkRect, Direction, Rng, CHUNK_WIDTH,
  DOCKS_FROM, DOCKS_SHIFT, HORIZONTAL_LIMIT,
};
use haiku_world::{ChestLoot, ChunkRegion, ShipStock};

use crate::cell_box::CellBox;
use crate::end_ground::{away_sq, islands_within};
use crate::end_island::{EndIsland, CELL_WIDTH, OUTER_MIN_DISTANCE};
use crate::end_ship::{EndShip, MIN_RADIUS, MIN_TOP};
use crate::great_ship_plan::ShipPlan;
use crate::harbour::Harbour;
use crate::ship_cells::pier_column;
use crate::ship_change::ShipChange;
use crate::ship_change_kind::ShipChangeKind;
use crate::ship_paint::ShipPaint;
use crate::ship_role::ShipRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the draws of a group, the ASCII bytes of "GSHIP" (R600).
const GREAT_SHIP_SALT: u64 = 0x47_5348_4950;

/// The cells of `EndIsland` along one side of a group (APPROX, R600).
const GROUP_CELLS: i32 = 5;

/// The width of a group in blocks: 960, a whole number of chunks.
const GROUP_WIDTH: i32 = GROUP_CELLS * CELL_WIDTH;

/// The groups searched to each side for the nearest ship (APPROX, R600).
const LOCATE_REACH: i32 = 6;

/// The cell of the plan in which a walker stands where the pier begins: the
/// mooring, above the middle of the island.
const MOORING: [i32; 3] = [36, 21, -44];

/// The lowest and the highest cell of the pier of the land. Its last three
/// rows exist in the gangway too.
const PIER: [[i32; 3]; 2] = [[33, 20, -44], [39, 23, -4]];

/// The lowest and the highest cell of the gangway, the plank that sails
/// with the ship.
const GANGWAY: [[i32; 3]; 2] = [[33, 20, -6], [39, 23, -1]];

/// The columns that the first part of her way needs free of islands: from
/// 36 blocks behind the mooring to 251 ahead of it, and from 44 to 86 to
/// starboard. That is the hull, the slide of 9 blocks from the pier, and
/// the first 128 blocks of the way.
const PATH: [[i32; 3]; 2] = [[0, 0, 0], [287, 0, 42]];

/// The box that she fills on that first part of her way, from her keel to
/// her masts. She has not risen yet there, so no small ship may lie in it
/// (R604).
const WAY: [[i32; 3]; 2] = [[0, 0, 0], [287, 74, 42]];

/// How near an island may come to the path and to the pier, in blocks, and
/// a small ship to the way.
const PATH_GAP: i32 = 8;

/// See `PATH_GAP`.
const PIER_GAP: i32 = 2;

/// How near the box of a small ship may come to hull and pier, in blocks.
const SMALL_SHIP_GAP: i32 = 2;

/// The least way from a mooring to the quay, along the heading, in blocks.
const LEAST_COURSE: i32 = 1_000;

/// The mooring of the ship of the dream, which has no pier (APPROX, R617;
/// docs/aether_design.md, 3.6).
///
/// Heading west from here her dock blocks lie `DOCKS_SHIFT` east of the
/// columns x 0 to 159 and z 130 to 168, in the layers 83 to 157. She is seen
/// 100 blocks higher, with her keel in the clouds. Moored that much higher
/// her masts would leave the 256 layers of the world, and the decoration
/// would panic.
const DREAM_MOORING: BlockPos = BlockPos::new(123, 104, 206);

/// The id of the ship that lies at the harbour from the start (APPROX, R642;
/// docs/dragon_design.md, 9.3). No group has it, since those with land lie
/// within 2,185 groups of the origin (`holds_land`).
pub const HARBOUR_SHIP: ChunkPos = ChunkPos { x: 1 << 20, z: 64 };

/// The colours of the ships (APPROX, R600).
const COLOURS: [DyeColor; 4] = [
  DyeColor::Purple,
  DyeColor::Magenta,
  DyeColor::LightBlue,
  DyeColor::White,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One great End ship at her pier (R600).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GreatShip {
  /// The group that holds her, by its place in the grid of groups.
  id: ChunkPos,
  /// The land cell in which a walker stands where her pier begins.
  mooring: BlockPos,
  /// The way her bow points, along the course to the harbour.
  heading: Direction,
  /// The colour of her runner, her blankets and her sails.
  colour: DyeColor,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cells of the pier of a ship with this heading at `mooring`: the rows
/// -44 to -4 of the plan, air included. The harbour uses it for its four
/// piers.
///
/// # Panics
///
/// When `heading` points up or down.
pub fn pier_cells(
  heading: Direction,
  mooring: BlockPos,
  c: &Content,
) -> Vec<(BlockPos, BlockStateId)> {
  // No block of a pier wears the colour of the ship.
  let paint = ShipPaint::new(heading, DyeColor::White, c);
  let [low, high] = PIER;
  let mut out = Vec::new();
  for z in low[2]..=high[2] {
    for x in low[0]..=high[0] {
      for (y, role) in (low[1]..).zip(pier_column(x, z)) {
        let state = paint
          .plain(role)
          .expect("the blocks of a pier are the same in all of its cells");
        out.push((land_place(heading, mooring, [x, y, z]), state));
      }
    }
  }
  out
}

/// The land cell of a cell of the plan, for a ship with this heading at
/// `mooring`: section 2 of the design.
fn land_place(
  heading: Direction,
  mooring: BlockPos,
  plan: [i32; 3],
) -> BlockPos {
  let (dx, _, dz) = heading.offset();
  let (sx, _, sz) = heading.rotate_cw().offset();
  let ahead = plan[0] - MOORING[0];
  let across = plan[2] - MOORING[2];
  mooring.add(
    dx * ahead + sx * across,
    plan[1] - MOORING[1],
    dz * ahead + sz * across,
  )
}

/// The box between two cells that lie in opposite corners of it.
fn between(a: BlockPos, b: BlockPos) -> CellBox {
  CellBox::new(
    [a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)],
    [a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)],
  )
}

/// The chunks that hold the columns of `area`.
fn chunks_of(area: &CellBox) -> ChunkRect {
  ChunkRect {
    lo: BlockPos::new(area.lo[0], 0, area.lo[2]).chunk(),
    hi: BlockPos::new(area.hi[0], 0, area.hi[2]).chunk(),
  }
}

/// The group that holds the land chunk `land`.
fn group_of(land: ChunkPos) -> ChunkPos {
  let width = GROUP_WIDTH / CHUNK_WIDTH;
  ChunkPos::new(land.x.div_euclid(width), land.z.div_euclid(width))
}

/// Whether the group `id` lies in the part of the End in which there is
/// land and whose docks are docks: at most `DOCKS_FROM` blocks east or west
/// of the origin, and inside the limit of the world.
fn holds_land(id: ChunkPos) -> bool {
  let inside = |i: i32, rim: i32| {
    let from = i64::from(i) * i64::from(GROUP_WIDTH);
    let rim = i64::from(rim);
    from >= -rim && from + i64::from(GROUP_WIDTH) <= rim
  };
  inside(id.x, DOCKS_FROM) && inside(id.z, HORIZONTAL_LIMIT)
}

/// The islands of the group `id` at which a ship may be moored, in the
/// order in which they are tried.
///
/// The inner 3 by 3 cells come in an order drawn from `rng`, and only the
/// islands that could carry a small ship too count. The four groups that
/// touch the origin try all their 25 cells, the nearest island to the
/// origin first, and take any size and height: the player has no wings yet
/// and comes to the first ship on foot, over a bridge that he builds.
fn islands_of(seed: i64, id: ChunkPos, rng: &mut Rng) -> Vec<EndIsland> {
  let island = |(a, b): (i32, i32)| {
    let (gx, gz) = (id.x * GROUP_CELLS + a, id.z * GROUP_CELLS + b);
    EndIsland::in_cell(seed, gx, gz)
  };
  let square = |from: i32, to: i32| -> Vec<(i32, i32)> {
    (from..to).flat_map(|b| (from..to).map(move |a| (a, b))).collect()
  };
  let at_origin = [-1, 0].contains(&id.x) && [-1, 0].contains(&id.z);
  if at_origin {
    let cells = square(0, GROUP_CELLS);
    let mut out: Vec<EndIsland> =
      cells.into_iter().filter_map(island).collect();
    out.sort_unstable_by_key(|i| {
      let (x, z) = (i64::from(i.centre_x), i64::from(i.centre_z));
      (x * x + z * z, x, z)
    });
    return out;
  }
  let mut cells = square(1, GROUP_CELLS - 1);
  for last in (1..cells.len()).rev() {
    let room = u32::try_from(last + 1).expect("nine cells are few");
    cells.swap(last, rng.below(room) as usize);
  }
  cells
    .into_iter()
    .filter_map(island)
    .filter(|i| i.radius >= MIN_RADIUS && i.top >= MIN_TOP)
    .collect()
}

/// The heading of a ship at column (`x`, `z`): along the axis on which the
/// middle of the harbour lies further away, x at a tie.
fn heading_to(harbour: &Harbour, x: i32, z: i32) -> Direction {
  let centre = harbour.centre();
  let (dx, dz) = (centre.x - x, centre.z - z);
  match (dx.abs() >= dz.abs(), dx > 0, dz > 0) {
    (true, true, _) => Direction::East,
    (true, false, _) => Direction::West,
    (false, _, true) => Direction::South,
    (false, _, false) => Direction::North,
  }
}

impl GreatShip {
  /// The ship of the group `id` in the world with `seed` and `harbour`, or
  /// `None` when no island of the group will do: section 7.4 of the design.
  ///
  /// Some 21 of 100 groups stay without one (1,440 groups of 40 seeds).
  pub(crate) fn in_group(
    seed: i64,
    harbour: &Harbour,
    id: ChunkPos,
  ) -> Option<GreatShip> {
    if !holds_land(id) {
      return None;
    }
    let at = BlockPos::new(id.x, 0, id.z);
    let mut rng = Rng::for_block(seed, GREAT_SHIP_SALT, at);
    let islands = islands_of(seed, id, &mut rng);
    let mut ship = islands.into_iter().find_map(|island| {
      let (x, z) = (island.centre_x, island.centre_z);
      let ship = GreatShip {
        id,
        mooring: BlockPos::new(x, island.top + 1, z),
        heading: heading_to(harbour, x, z),
        colour: COLOURS[0],
      };
      ship.lies_well(seed, harbour, &island).then_some(ship)
    })?;
    ship.colour = COLOURS[rng.below(COLOURS.len() as u32) as usize];
    Some(ship)
  }

  /// The ship of the harbour itself, white, at its south quay with her bow
  /// to the east (docs/dragon_design.md, 9.3; R642). She has the plan and
  /// the stocks of every other one, and sails out where they come in. Her
  /// pier is that of the quay.
  pub(crate) fn of_harbour(harbour: &Harbour) -> GreatShip {
    let heading = Direction::East;
    GreatShip {
      id: HARBOUR_SHIP,
      mooring: harbour.quay(heading),
      heading,
      colour: DyeColor::White,
    }
  }

  /// Whether she is the ship of the harbour itself (R642).
  pub fn is_of_harbour(&self) -> bool {
    self.id == HARBOUR_SHIP
  }

  /// The ships whose hull or pier, as seen at the pier, comes within
  /// `reach` chunks of the land chunk `land`, by id: those of the groups,
  /// and that of the harbour.
  pub(crate) fn near(
    seed: i64,
    harbour: &Harbour,
    land: ChunkPos,
    reach: i32,
  ) -> Vec<GreatShip> {
    // No part of a ship leaves her group.
    let round = ChunkRect::around(land, reach);
    let groups = ChunkRect {
      lo: group_of(round.lo),
      hi: group_of(round.hi),
    };
    let mut out: Vec<GreatShip> = groups
      .positions()
      .filter_map(|id| GreatShip::in_group(seed, harbour, id))
      .chain([GreatShip::of_harbour(harbour)])
      .filter(|ship| {
        [ship.hull_at_pier(), ship.pier()]
          .iter()
          .any(|part| chunks_of(part).distance(land) <= reach)
      })
      .collect();
    out.sort_unstable_by_key(|ship| ship.id);
    out
  }

  /// The ship whose mooring lies nearest to the column (`x`, `z`), among
  /// the groups within `LOCATE_REACH` of the column's own and that of the
  /// harbour, without those that `skip` names. Of two at the same distance
  /// the lower id wins.
  pub(crate) fn nearest(
    seed: i64,
    harbour: &Harbour,
    (x, z): (i32, i32),
    skip: &[ChunkPos],
  ) -> Option<GreatShip> {
    let here = group_of(BlockPos::new(x, 0, z).chunk());
    let own = (!skip.contains(&HARBOUR_SHIP))
      .then(|| GreatShip::of_harbour(harbour));
    ChunkRect::around(here, LOCATE_REACH)
      .positions()
      .filter(|id| !skip.contains(id))
      .filter_map(|id| GreatShip::in_group(seed, harbour, id))
      .chain(own)
      .min_by_key(|ship| {
        let dx = i64::from(ship.mooring.x) - i64::from(x);
        let dz = i64::from(ship.mooring.z) - i64::from(z);
        (dx * dx + dz * dz, ship.id)
      })
  }

  /// Writes the part of a ship that lies in the centre chunk of `region`, a
  /// chunk of the docks, and records the stocks of its containers for the
  /// session to fill. Nothing is written when no ship reaches the chunk.
  ///
  /// # Panics
  ///
  /// When a cell lies outside the height range of the region, which the
  /// heights of the islands rule out: a ship spans the layers 36 to 154.
  pub(crate) fn decorate(
    region: &mut ChunkRegion,
    seed: i64,
    harbour: &Harbour,
  ) {
    let dock = region.center();
    let content = region.content();
    let land = ChunkPos::new(dock.x - DOCKS_SHIFT / CHUNK_WIDTH, dock.z);
    // The harbour lies 1,000 blocks ahead of every other ship, so her docks
    // are nobody else's (R642).
    let own = GreatShip::of_harbour(harbour);
    let ship = if own.chunks().contains(dock) {
      Some(own)
    } else {
      GreatShip::in_group(seed, harbour, group_of(land))
    };
    let Some(ship) = ship else {
      return;
    };
    for (at, state, stock) in ship.cells_in(dock, content) {
      region.set_block(at, state);
      // The container was written just now, so the stock finds it.
      if let Some(stock) = stock {
        region.push_pending_chest(at, ChestLoot::Ship(stock));
      }
    }
  }

  /// The ship that passes far out in the dream, the same in every world
  /// (docs/aether_design.md, 3.6; APPROX, R617): white, under way to the
  /// glow in the west.
  ///
  /// She is no ship of the End, and no function of the generator finds her:
  /// nobody boards her, she has no island and no voyage, and her docks are
  /// those of the dream.
  pub fn dreamt() -> GreatShip {
    GreatShip {
      id: ChunkPos::new(0, 0),
      mooring: DREAM_MOORING,
      heading: Direction::West,
      colour: DyeColor::White,
    }
  }

  /// Writes the part of her that lies in the centre chunk of `region`, a
  /// chunk of the docks, as she is once she has woken: her lamps are lit,
  /// her sails are down, the doors of her castle stand open and her gate is
  /// shut (R617). Nothing is written when she does not reach the chunk.
  ///
  /// No container gets a stock, since nobody comes to them.
  ///
  /// # Panics
  ///
  /// When a cell of her lies outside the height range of the region.
  pub(crate) fn write_awake(&self, region: &mut ChunkRegion) {
    let (dock, content) = (region.center(), region.content());
    if !self.chunks().contains(dock) {
      return;
    }
    for (at, state, _) in self.cells_in(dock, content) {
      region.set_block(at, state);
    }
    for change in ShipPlan::get().changes() {
      let at = self.dock_cell(change.cell);
      if at.chunk() == dock {
        region.set_block(at, self.change_state(change, true, content));
      }
    }
  }

  /// Her id: the place of her group in the grid of groups, which is
  /// (floor(x / 960), floor(z / 960)) of her mooring, or `HARBOUR_SHIP`.
  pub fn id(&self) -> ChunkPos {
    self.id
  }

  /// The land cell in which a walker stands where her pier begins, above
  /// the middle of her island.
  pub fn mooring(&self) -> BlockPos {
    self.mooring
  }

  /// The way her bow points.
  pub fn heading(&self) -> Direction {
    self.heading
  }

  /// The cell of the land in which the cell `plan` is seen while she lies
  /// at her pier.
  pub fn land_cell(&self, plan: [i32; 3]) -> BlockPos {
    land_place(self.heading, self.mooring, plan)
  }

  /// The cell of the docks that holds the block of the cell `plan`.
  pub fn dock_cell(&self, plan: [i32; 3]) -> BlockPos {
    self.land_cell(plan).add(DOCKS_SHIFT, 0, 0)
  }

  /// The two wing gates of her castle, in its after and its forward wall:
  /// the dock cell in the middle of each, and the axis along which it runs,
  /// which is across the ship (R632; `haiku_core::gate_cells`).
  pub fn wing_gates(&self) -> [(BlockPos, Axis); 2] {
    let along = self.heading.rotate_cw().axis();
    ShipPlan::WING_GATES.map(|heart| (self.dock_cell(heart), along))
  }

  /// The cell of the plan whose block lies in the dock cell `dock`; `None`
  /// outside the box of the plan.
  pub fn plan_cell(&self, dock: BlockPos) -> Option<[i32; 3]> {
    let (dx, _, dz) = self.heading.offset();
    let (sx, _, sz) = self.heading.rotate_cw().offset();
    let x = dock.x - DOCKS_SHIFT - self.mooring.x;
    let z = dock.z - self.mooring.z;
    let plan = [
      dx * x + dz * z + MOORING[0],
      dock.y - self.mooring.y + MOORING[1],
      sx * x + sz * z + MOORING[2],
    ];
    let (low, size) = (ShipPlan::LOW, ShipPlan::SIZE);
    (0..3)
      .all(|a| (low[a]..low[a] + size[a]).contains(&plan[a]))
      .then_some(plan)
  }

  /// The box of her hull in the docks, plan (0, 0, 0) to (159, 74, 32).
  pub fn hull(&self) -> CellBox {
    self.hull_at_pier().shift(DOCKS_SHIFT, 0, 0)
  }

  /// The same box in the land, where she is seen at her pier.
  pub fn hull_at_pier(&self) -> CellBox {
    self.land_box([[0, 0, 0], ShipPlan::HULL])
  }

  /// The box of her gangway in the docks, plan (33, 20, -6) to
  /// (39, 23, -1).
  pub fn gangway(&self) -> CellBox {
    self.land_box(GANGWAY).shift(DOCKS_SHIFT, 0, 0)
  }

  /// The box of her pier in the land, plan (33, 20, -44) to (39, 23, -4).
  pub fn pier(&self) -> CellBox {
    self.land_box(PIER)
  }

  /// The chunks of the docks that hold her hull and her gangway.
  pub fn chunks(&self) -> ChunkRect {
    let both = [ShipPlan::LOW, ShipPlan::HULL];
    chunks_of(&self.land_box(both).shift(DOCKS_SHIFT, 0, 0))
  }

  /// The block that `change` gives its cell in this ship, asleep or awake,
  /// turned to her heading.
  pub fn change_state(
    &self,
    change: &ShipChange,
    awake: bool,
    c: &Content,
  ) -> BlockStateId {
    let paint = self.paint(c);
    match change.kind {
      ShipChangeKind::Lamp => paint.lamp(awake),
      ShipChangeKind::Door => {
        paint.iron_door(ShipPlan::get(), change.cell, awake)
      }
      ShipChangeKind::Sail if awake => paint.sail(change.cell),
      ShipChangeKind::Gate if awake => {
        c.blocks.default_state(BlockKind::Rock(RockKind::PurpurBlock))
      }
      ShipChangeKind::Sail | ShipChangeKind::Gate => BlockStateId::AIR,
    }
  }

  /// Every cell of the ship asleep that lies in the dock chunk `chunk`, air
  /// included, with its stock. The cells of the sails that fall in the
  /// awakening are among them, as air. Empty for a chunk that she does not
  /// reach.
  pub fn cells_in(
    &self,
    chunk: ChunkPos,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)> {
    if !self.chunks().contains(chunk) {
      return Vec::new();
    }
    let plan = ShipPlan::get();
    let paint = self.paint(c);
    let plain = ShipRole::ALL.map(|role| paint.plain(role));
    let keel = self.land_cell([0, 0, 0]).y;
    let mut out = Vec::new();
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        let foot = chunk.block(lx, keel, lz);
        let Some([x, _, z]) = self.plan_cell(foot) else {
          continue;
        };
        for y in 0..ShipPlan::SIZE[1] {
          let cell = [x, y, z];
          let Some(role) = plan.role(cell) else {
            continue;
          };
          let state = match plain[role as usize] {
            Some(state) => state,
            None => paint.state(plan, cell, role),
          };
          let stock = match role {
            ShipRole::Barrel | ShipRole::Chest | ShipRole::Lectern => {
              ShipPlan::stock(cell)
            }
            _ => None,
          };
          out.push((foot.add(0, y, 0), state, stock));
        }
      }
    }
    // The plan writes nothing where a sail will hang.
    for change in plan.changes() {
      let at = self.dock_cell(change.cell);
      if change.kind == ShipChangeKind::Sail && at.chunk() == chunk {
        out.push((at, BlockStateId::AIR, None));
      }
    }
    out
  }

  /// The cells of her box in the dock chunk `chunk` that `cells_in` leaves
  /// out, since the plan writes nothing there. All of them are empty in a
  /// ship of this plan. One that was written by an older plan may have a
  /// block in them (R630).
  pub fn cells_beside(&self, chunk: ChunkPos) -> Vec<BlockPos> {
    if !self.chunks().contains(chunk) {
      return Vec::new();
    }
    let plan = ShipPlan::get();
    let sails: HashSet<[i32; 3]> = plan
      .changes()
      .iter()
      .filter(|change| change.kind == ShipChangeKind::Sail)
      .map(|change| change.cell)
      .collect();
    let keel = self.land_cell([0, 0, 0]).y;
    let mut out = Vec::new();
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        let foot = chunk.block(lx, keel, lz);
        let Some([x, _, z]) = self.plan_cell(foot) else {
          continue;
        };
        for y in 0..ShipPlan::SIZE[1] {
          let cell = [x, y, z];
          if plan.role(cell).is_none() && !sails.contains(&cell) {
            out.push(foot.add(0, y, 0));
          }
        }
      }
    }
    out
  }

  /// Her paint: the blocks of the roles for her heading and her colour.
  fn paint<'a>(&self, c: &'a Content) -> ShipPaint<'a> {
    ShipPaint::new(self.heading, self.colour, c)
  }

  /// The box in the land between two cells of the plan.
  fn land_box(&self, [low, high]: [[i32; 3]; 2]) -> CellBox {
    between(self.land_cell(low), self.land_cell(high))
  }

  /// Whether a ship may lie here, at the island `own`: the rules 2 to 7 of
  /// section 7.4 of the design. Rule 1, on the size and the height of the
  /// island, is in `islands_of`.
  fn lies_well(
    &self,
    seed: i64,
    harbour: &Harbour,
    own: &EndIsland,
  ) -> bool {
    // 2: the harbour lies far enough ahead.
    let (dx, _, dz) = self.heading.offset();
    let quay = harbour.quay(self.heading);
    let course =
      dx * (quay.x - self.mooring.x) + dz * (quay.z - self.mooring.z);
    if course < LEAST_COURSE {
      return false;
    }
    // 7: hull, gangway and pier lie inside the group. The gangway lies
    // between the other two.
    let (hull, pier) = (self.hull_at_pier(), self.pier());
    let group = [self.id.x * GROUP_WIDTH, self.id.z * GROUP_WIDTH];
    let inside = |part: &CellBox| {
      group[0] <= part.lo[0]
        && group[1] <= part.lo[2]
        && part.hi[0] < group[0] + GROUP_WIDTH
        && part.hi[2] < group[1] + GROUP_WIDTH
    };
    // 5: they keep out of the zone round the central island, as the small
    // ships do.
    let zone = i64::from(OUTER_MIN_DISTANCE);
    let clear = |part: &CellBox| away_sq(part, 0, 0) >= zone * zone;
    // 6: they touch no small ship, and none lies in the way (R604).
    let alone = |part: &CellBox, gap: i32| {
      EndShip::touching(seed, &part.expand(gap)).is_empty()
    };
    // 3 and 4: no other island near the path and the pier.
    let free = |part: &CellBox, gap: i32| {
      islands_within(seed, part, gap).iter().all(|i| i == own)
    };
    [&hull, &pier]
      .into_iter()
      .all(|p| inside(p) && clear(p) && alone(p, SMALL_SHIP_GAP))
      && free(&self.land_box(PATH), PATH_GAP)
      && free(&pier, PIER_GAP)
      && alone(&self.land_box(WAY), PATH_GAP)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashMap;

  use haiku_content::PropertyKey;
  use haiku_core::{gate_cells, DimensionId, DOCKS_FROM_CHUNK};
  use haiku_world::World;

  use super::*;
  use crate::generator::Generator;

  /// The seed of the worlds the tests build.
  const SEED: i64 = 7;

  /// The ships of the groups from `lo` to `hi` on both axes.
  fn ships(seed: i64, lo: i32, hi: i32) -> Vec<GreatShip> {
    let harbour = Harbour::of(seed);
    let groups = ChunkRect {
      lo: ChunkPos::new(lo, lo),
      hi: ChunkPos::new(hi, hi),
    };
    groups
      .positions()
      .filter_map(|id| GreatShip::in_group(seed, &harbour, id))
      .collect()
  }

  /// The four headings, clockwise from the east.
  const HEADINGS: [Direction; 4] = [
    Direction::East,
    Direction::South,
    Direction::West,
    Direction::North,
  ];

  /// A ship at (1000, 80, -2000) with this heading.
  fn at_place(heading: Direction) -> GreatShip {
    GreatShip {
      id: ChunkPos::new(1, -3),
      mooring: BlockPos::new(1000, 80, -2000),
      heading,
      colour: DyeColor::Purple,
    }
  }

  /// The distance from the origin to the mooring of `ship`, in blocks.
  fn from_origin(ship: &GreatShip) -> f64 {
    f64::from(ship.mooring.x).hypot(f64::from(ship.mooring.z))
  }

  #[test]
  fn r600_a_site_is_a_pure_function_of_the_seed_and_the_group() {
    let first = ships(SEED, -3, 3);
    assert!(first.len() > 25, "only {} ships in 49 groups", first.len());
    // Asked again in the other order, with a new harbour.
    let harbour = Harbour::of(SEED);
    for ship in first.iter().rev() {
      let again = GreatShip::in_group(SEED, &harbour, ship.id);
      assert_eq!(again, Some(*ship));
    }
    assert_ne!(first, ships(SEED + 1, -3, 3), "another seed, other sites");
  }

  #[test]
  fn r600_every_site_of_200_seeds_keeps_the_seven_rules() {
    let mut count = 0;
    for seed in 0..200 {
      let harbour = Harbour::of(seed);
      for ship in ships(seed, -2, 1) {
        let at = ship.mooring;
        let cell = |v: i32| v.div_euclid(CELL_WIDTH);
        let (cx, cz) = (cell(at.x), cell(at.z));
        let own = EndIsland::in_cell(seed, cx, cz).expect("an island");
        assert_eq!((own.centre_x, own.centre_z), (at.x, at.z), "{ship:?}");
        assert_eq!(own.top + 1, at.y, "the pier lies on the top");
        // 1: but for the four groups round the origin.
        let near =
          [-1, 0].contains(&ship.id.x) && [-1, 0].contains(&ship.id.z);
        assert!(near || (own.radius >= 10 && own.top >= 64), "{ship:?}");
        // 2: the harbour lies ahead, and farther ahead than aside.
        let quay = harbour.quay(ship.heading);
        let (dx, _, dz) = ship.heading.offset();
        let ahead = dx * (quay.x - at.x) + dz * (quay.z - at.z);
        assert!(ahead >= 1_000, "{ship:?} has {ahead} blocks to sail");
        let centre = harbour.centre();
        let (hx, hz) = (centre.x - at.x, centre.z - at.z);
        let along = dx * hx + dz * hz;
        assert!(along >= hx.abs() && along >= hz.abs(), "{ship:?}");
        // 3 and 4: every other island of the cells round about.
        let path = ship.land_box([[0, 0, 0], [287, 0, 42]]);
        let (hull, pier) = (ship.hull_at_pier(), ship.pier());
        for gz in cz - 3..=cz + 3 {
          for gx in cx - 3..=cx + 3 {
            let island = EndIsland::in_cell(seed, gx, gz);
            let Some(other) = island.filter(|i| *i != own) else {
              continue;
            };
            let gap = |part: &CellBox| {
              let away = away_sq(part, other.centre_x, other.centre_z);
              (away as f64).sqrt() - f64::from(other.radius + 5)
            };
            assert!(gap(&path) > 8.0, "{other:?} before {ship:?}");
            assert!(gap(&pier) > 2.0, "{other:?} at the pier {ship:?}");
          }
        }
        // 5: out of the zone round the origin.
        assert!(away_sq(&hull, 0, 0) >= 160 * 160, "{ship:?}");
        assert!(away_sq(&pier, 0, 0) >= 160 * 160, "{ship:?}");
        // 6: no small ship within 2 blocks, whatever region she is of.
        let here = ChunkPos::new(at.x.div_euclid(320), at.z.div_euclid(320));
        for region in ChunkRect::around(here, 3).positions() {
          if let Some(small) = EndShip::in_region(seed, region) {
            let round = small.bounds().expand(2);
            assert!(!round.intersects(&hull), "{small:?} in {ship:?}");
            assert!(!round.intersects(&pier), "{small:?} at {ship:?}");
          }
        }
        // 7: inside the group.
        let gangway = ship.gangway().shift(-DOCKS_SHIFT, 0, 0);
        for part in [hull, pier, gangway] {
          for corner in [part.lo, part.hi] {
            let group = ChunkPos::new(
              corner[0].div_euclid(960),
              corner[2].div_euclid(960),
            );
            assert_eq!(group, ship.id, "{part:?} of {ship:?}");
          }
        }
        count += 1;
      }
    }
    assert!(count > 2_400, "only {count} ships in 3200 groups");
  }

  #[test]
  fn r600_the_first_ship_is_near_in_nine_of_ten_seeds() {
    let mut near = 0;
    for seed in 0..200 {
      let harbour = Harbour::of(seed);
      let ship = GreatShip::nearest(seed, &harbour, (0, 0), &[])
        .expect("a ship in 13 by 13 groups");
      let away = from_origin(&ship);
      let least = ships(seed, -1, 0)
        .iter()
        .map(from_origin)
        .fold(f64::INFINITY, f64::min);
      assert!(away <= least, "seed {seed}: {away} against {least}");
      near += i32::from(away <= 420.0);
    }
    assert!(near >= 180, "a near ship in only {near} of 200 seeds");
  }

  #[test]
  fn r600_the_nearest_ship_passes_over_the_ids_to_skip() {
    let harbour = Harbour::of(SEED);
    let near = |skip: &[ChunkPos]| {
      GreatShip::nearest(SEED, &harbour, (3_000, -500), skip)
        .expect("a ship in reach")
    };
    let first = near(&[]);
    let second = near(&[first.id]);
    let third = near(&[first.id, second.id]);
    assert_ne!(first.id, second.id);
    assert!(third.id != first.id && third.id != second.id);
    let away = |ship: &GreatShip| {
      let at = ship.mooring;
      f64::from(at.x - 3_000).hypot(f64::from(at.z + 500))
    };
    assert!(away(&first) <= away(&second), "the nearest comes first");
    assert!(away(&second) <= away(&third));
  }

  #[test]
  fn r600_groups_at_the_edge_of_the_docks_hold_no_ship() {
    assert!(holds_land(ChunkPos::new(0, 0)));
    // 2,097,152 blocks are 2,184 groups and a half.
    assert!(holds_land(ChunkPos::new(-2_184, 5)));
    assert!(!holds_land(ChunkPos::new(-2_185, 5)));
    assert!(holds_land(ChunkPos::new(2_183, -5)));
    assert!(!holds_land(ChunkPos::new(2_184, -5)));
    assert!(holds_land(ChunkPos::new(0, 31_249)));
    assert!(!holds_land(ChunkPos::new(0, 31_250)));
    assert!(!holds_land(ChunkPos::new(i32::MAX, i32::MIN)));
  }

  #[test]
  fn r600_the_places_of_a_ship_that_heads_east_are_those_of_the_design() {
    let ship = at_place(Direction::East);
    // The mooring, and a cell 10 ahead, 3 up and 20 to starboard.
    assert_eq!(ship.land_cell([36, 21, -44]), ship.mooring);
    let cell = ship.land_cell([46, 24, -24]);
    assert_eq!(cell, BlockPos::new(1010, 83, -1980));
    let dock = ship.dock_cell([46, 24, -24]);
    assert_eq!(dock, BlockPos::new(1010 + 4_194_304, 83, -1980));
    let hull = ship.hull_at_pier();
    assert_eq!((hull.lo, hull.hi), ([964, 59, -1956], [1123, 133, -1924]));
    let pier = ship.pier();
    assert_eq!((pier.lo, pier.hi), ([997, 79, -2000], [1003, 82, -1960]));
  }

  #[test]
  fn r600_a_turned_ship_is_the_same_ship() {
    for heading in HEADINGS {
      let ship = at_place(heading);
      let mut seen = 0;
      for x in (0..160).step_by(3) {
        for y in (0..75).step_by(7) {
          for z in -6..33 {
            let at = ship.dock_cell([x, y, z]);
            assert_eq!(ship.plan_cell(at), Some([x, y, z]), "{heading:?}");
            assert_eq!(ship.hull().contains(at), z >= 0, "{at:?}");
            assert!(ship.chunks().contains(at.chunk()), "{at:?}");
            seen += 1;
          }
        }
      }
      assert!(seen > 20_000);
      for beside in [[-1, 0, 0], [160, 0, 0], [0, 75, 0], [0, 0, -7]] {
        let at = ship.dock_cell(beside);
        assert_eq!(ship.plan_cell(at), None, "{beside:?} {heading:?}");
      }
      // The pier comes from port, so the bow lies to the left hand of one
      // who walks up to the hull: the ship is turned, never mirrored.
      let gate = ship.land_cell(ShipPlan::GATE);
      let bow = ship.land_cell([159, 21, 0]);
      let toward = (gate.x - ship.mooring.x, gate.z - ship.mooring.z);
      let along = (bow.x - gate.x, bow.z - gate.z);
      let cross = toward.0 * along.1 - toward.1 * along.0;
      assert!(cross < 0, "the bow lies to the right: {heading:?}");
    }
  }

  #[test]
  fn r600_the_gangway_repeats_the_last_three_rows_of_the_pier() {
    let c = Content::get();
    for heading in HEADINGS {
      let ship = at_place(heading);
      let land: HashMap<BlockPos, BlockStateId> =
        pier_cells(heading, ship.mooring, c).into_iter().collect();
      assert_eq!(land.len(), 41 * 7 * 4, "the rows -44 to -4");
      assert!(land.keys().all(|&at| ship.pier().contains(at)));
      let mut docks: HashMap<BlockPos, BlockStateId> = HashMap::new();
      for chunk in ship.chunks().positions() {
        for (at, state, _) in ship.cells_in(chunk, c) {
          docks.insert(at, state);
        }
      }
      let mut twice = 0;
      for z in -6..0 {
        for x in 33..=39 {
          for y in 20..24 {
            let plank = docks[&ship.dock_cell([x, y, z])];
            if let Some(&pier) = land.get(&ship.land_cell([x, y, z])) {
              assert_eq!(plank, pier, "{x} {y} {z}, {heading:?}");
              twice += 1;
            }
          }
          // A floor all the way, and room to walk.
          let floor = docks[&ship.dock_cell([x, 20, z])];
          assert_ne!(floor, BlockStateId::AIR);
        }
      }
      assert_eq!(twice, 3 * 7 * 4, "the rows -6 to -4, {heading:?}");
      // The first floor cell of the pier lies on the island.
      let first = land[&ship.mooring.add(0, -1, 0)];
      assert_ne!(first, BlockStateId::AIR);
      assert_eq!(land[&ship.mooring], BlockStateId::AIR);
    }
  }

  #[test]
  fn r630_every_cell_of_her_box_is_written_or_named_as_empty() {
    let c = Content::get();
    let [w, h, d] = ShipPlan::SIZE;
    for heading in HEADINGS {
      let ship = at_place(heading);
      let mut seen = HashSet::new();
      for chunk in ship.chunks().positions() {
        let hers = ship.cells_in(chunk, c).into_iter().map(|cell| cell.0);
        for at in hers.chain(ship.cells_beside(chunk)) {
          assert_eq!(at.chunk(), chunk, "{at:?} is in another chunk");
          assert!(seen.insert(at), "{at:?} came twice");
        }
      }
      assert_eq!(seen.len(), (w * h * d) as usize, "{heading:?}");
      // A rib of the plan before R630, on the outside of the hull.
      let rib = ship.dock_cell([52, 15, 0]);
      assert!(ship.cells_beside(rib.chunk()).contains(&rib));
    }
  }

  #[test]
  fn r600_a_change_knows_its_block_asleep_and_awake() {
    let c = Content::get();
    let ship = at_place(Direction::North);
    let mut docks: HashMap<BlockPos, BlockStateId> = HashMap::new();
    for chunk in ship.chunks().positions() {
      for (at, state, _) in ship.cells_in(chunk, c) {
        assert_eq!(docks.insert(at, state), None, "{at:?} came twice");
      }
    }
    for change in ShipPlan::get().changes() {
      let asleep = ship.change_state(change, false, c);
      let awake = ship.change_state(change, true, c);
      assert_ne!(asleep, awake, "{change:?}");
      let at = ship.dock_cell(change.cell);
      assert_eq!(docks.get(&at), Some(&asleep), "{change:?}");
      let kind = c.blocks.kind_of(awake);
      let fits = match change.kind {
        ShipChangeKind::Lamp => kind == BlockKind::ShipLamp,
        ShipChangeKind::Door => kind == BlockKind::IronDoor,
        ShipChangeKind::Sail => matches!(kind, BlockKind::Wool(_)),
        ShipChangeKind::Gate => {
          kind == BlockKind::Rock(RockKind::PurpurBlock)
        }
      };
      assert!(fits, "{change:?} makes {kind:?}");
    }
  }

  #[test]
  fn r632_the_nine_cells_of_a_gate_make_one_gate_on_every_heading() {
    let c = Content::get();
    let blocks = &c.blocks;
    let rock = BlockKind::Rock(RockKind::PurpurBlock);
    let purpur = blocks.default_state(rock);
    for heading in HEADINGS {
      let ship = at_place(heading);
      let mut docks: HashMap<BlockPos, BlockStateId> = HashMap::new();
      for chunk in ship.chunks().positions() {
        for (at, state, _) in ship.cells_in(chunk, c) {
          docks.insert(at, state);
        }
      }
      let is_gate = |state: &BlockStateId| {
        blocks.kind_of(*state) == BlockKind::WingGate
      };
      let all = docks.values().copied().filter(is_gate).count();
      assert_eq!(all, 18, "two gates, {heading:?}");
      for (heart, along) in ship.wing_gates() {
        for (number, at) in (0..9).zip(gate_cells(heart, along)) {
          let state = docks[&at];
          assert!(is_gate(&state), "{at:?}, {heading:?}");
          let axis = u8::from(along == Axis::Z);
          for (key, want) in [
            (PropertyKey::HorizontalAxis, axis),
            (PropertyKey::GateCell, number),
            (PropertyKey::Open, 0),
            (PropertyKey::Lit, 0),
          ] {
            assert_eq!(blocks.value(state, key), Some(want), "{key:?}");
          }
          // One walks up to it from both sides: nothing stands before it.
          let (dx, _, dz) = heading.offset();
          for side in [-1, 1] {
            let before = docks[&at.add(dx * side, 0, dz * side)];
            let shape = blocks.info(before).collision;
            let boxes = blocks.shape(shape);
            assert!(boxes.iter().all(|b| b.max.y <= 0.1), "{at:?}");
          }
        }
        // The leaves go into plain wall, and plain wall is over them.
        let step = if along == Axis::X { (1, 0) } else { (0, 1) };
        for up in -1..=2 {
          for beside in [-2, 2] {
            let at = heart.add(step.0 * beside, up, step.1 * beside);
            assert_eq!(docks[&at], purpur, "{at:?}, {heading:?}");
          }
        }
        for beside in -1..=1 {
          let over = heart.add(step.0 * beside, 2, step.1 * beside);
          assert_eq!(docks[&over], purpur, "{over:?}, {heading:?}");
        }
      }
    }
  }

  #[test]
  fn r600_the_ships_near_a_chunk_are_those_within_reach_by_id() {
    let harbour = Harbour::of(SEED);
    let all = ships(SEED, -3, 3);
    for (land, reach) in [((0, 0), 40), ((-70, 25), 12), ((33, -90), 0)] {
      let land = ChunkPos::new(land.0, land.1);
      let near = GreatShip::near(SEED, &harbour, land, reach);
      let want: Vec<GreatShip> = {
        let mut out: Vec<GreatShip> = all
          .iter()
          .copied()
          .filter(|ship| {
            [ship.hull_at_pier(), ship.pier()].iter().any(|part| {
              let lo = [part.lo[0] >> 4, part.lo[2] >> 4];
              let hi = [part.hi[0] >> 4, part.hi[2] >> 4];
              land.x + reach >= lo[0]
                && land.x - reach <= hi[0]
                && land.z + reach >= lo[1]
                && land.z - reach <= hi[1]
            })
          })
          .collect();
        out.sort_by_key(|ship| (ship.id.x, ship.id.z));
        out
      };
      assert_eq!(near, want, "{land:?} within {reach}");
    }
    let ship = all[0];
    let under = ship.land_cell([80, 0, 16]).chunk();
    assert_eq!(GreatShip::near(SEED, &harbour, under, 0), [ship]);
  }

  /// The empty docks round `ship`: her chunks and one ring of them.
  fn docks_round(g: &Generator, ship: &GreatShip) -> World {
    let mut world = World::new_in(
      g.dimension().dimension_type(),
      SEED,
      Rng::new(1),
      Content::get(),
    );
    for pos in ship.chunks().grown(1).positions() {
      world.insert_chunk(g.generate_terrain(pos));
    }
    world
  }

  /// Decorates `chunks` of `world` in the order given and returns the
  /// containers that the decoration left to be filled.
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

  #[test]
  fn r600_a_ship_is_whole_whatever_the_order_of_her_chunks() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, SEED, c);
    let ship = ships(SEED, -1, 0)[0];
    assert!(ship.chunks().lo.x >= DOCKS_FROM_CHUNK, "she lies in the docks");
    let chunks: Vec<ChunkPos> = ship.chunks().positions().collect();
    let mut reversed = chunks.clone();
    reversed.reverse();
    let mut forward = docks_round(&g, &ship);
    let mut backward = docks_round(&g, &ship);
    let stocks = decorate_in(&g, &mut forward, &chunks);
    let others = decorate_in(&g, &mut backward, &reversed);
    assert_eq!(stocks.len(), 15, "one for each container");
    assert_eq!(others.len(), 15);
    // Each stock lies in a cell that holds its container.
    let mut seen = Vec::new();
    for (at, loot) in stocks {
      let ChestLoot::Ship(stock) = loot else {
        panic!("{loot:?} is no stock of a ship");
      };
      let plan = ship.plan_cell(at).expect("a cell of the ship");
      assert_eq!(ShipPlan::stock(plan), Some(stock), "{plan:?}");
      let state = forward.block(at).expect("loaded");
      let kind = c.blocks.kind_of(state);
      let want = match stock {
        ShipStock::ShipBook => BlockKind::Lectern,
        ShipStock::Fruit
        | ShipStock::WornWings
        | ShipStock::Master
        | ShipStock::Chart
        | ShipStock::SailLocker
        | ShipStock::Letters
        | ShipStock::Cook => BlockKind::Chest,
        _ => BlockKind::Barrel,
      };
      assert_eq!(kind, want, "{stock:?}");
      assert!(!seen.contains(&stock), "{stock:?} twice");
      seen.push(stock);
    }
    // Every cell of the two worlds, and nothing beside the plan.
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let mut stones = 0;
    let box_of = ship.hull().expand(8);
    for at in box_of.cells() {
      let state = forward.block(at).expect("the ring is loaded");
      assert_eq!(backward.block(at), Some(state), "another order {at:?}");
      let role = ship.plan_cell(at).and_then(|p| ShipPlan::get().role(p));
      if role.is_none() {
        assert_eq!(state, BlockStateId::AIR, "beside the plan {at:?}");
      }
      stones += i32::from(state == stone);
    }
    assert_eq!(stones, 57, "no End Stone but that of the plan");
  }

  #[test]
  fn r617_the_ship_of_the_dream_lies_where_the_design_has_her() {
    let ship = GreatShip::dreamt();
    assert_eq!(ship.id(), group_of(ship.mooring().chunk()));
    // Worked out by hand: 159 less the column of the plan, 83 more than its
    // layer, and 162 less its row. The bow points west.
    let hull = ship.hull_at_pier();
    assert_eq!((hull.lo, hull.hi), ([0, 83, 130], [159, 157, 162]));
    let bow = ship.land_cell([159, 21, 16]);
    assert_eq!(bow, BlockPos::new(0, 104, 146));
    let gangway = ship.land_cell(ShipPlan::LOW);
    assert_eq!(gangway, BlockPos::new(159, 83, 168));
    let docks = ship.chunks();
    assert_eq!(docks.lo, ChunkPos::new(262_144, 8));
    assert_eq!(docks.hi, ChunkPos::new(262_153, 10));
    let heights = DimensionId::Aether.dimension_type().heights;
    for y in hull.lo[1]..=hull.hi[1] {
      assert!(heights.contains_y(y), "layer {y} is not in the world");
    }
  }

  #[test]
  fn r617_the_ship_of_the_dream_is_written_awake_and_without_a_stock() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::Aether, SEED, c);
    let ship = GreatShip::dreamt();
    let chunks: Vec<ChunkPos> = ship.chunks().positions().collect();
    let mut world = docks_round(&g, &ship);
    let stocks = decorate_in(&g, &mut world, &chunks);
    assert!(stocks.is_empty(), "nobody comes to her chests: {stocks:?}");
    let mut want: HashMap<BlockPos, BlockStateId> = HashMap::new();
    for &chunk in &chunks {
      for (at, state, _) in ship.cells_in(chunk, c) {
        want.insert(at, state);
      }
    }
    for change in ShipPlan::get().changes() {
      let awake = ship.change_state(change, true, c);
      want.insert(ship.dock_cell(change.cell), awake);
    }
    // Her hull with a rim of a block, and nothing beside the plan. The
    // gangway is one of the cells that the plan names.
    for at in ship.hull().expand(1).cells() {
      let state = want.remove(&at).unwrap_or(BlockStateId::AIR);
      assert_eq!(world.block(at), Some(state), "{at:?}");
    }
    assert!(!want.is_empty(), "the gangway is left");
    for (at, state) in want {
      assert!(ship.gangway().contains(at), "{at:?}");
      assert_eq!(world.block(at), Some(state), "{at:?}");
    }
  }

  #[test]
  fn r600_nothing_of_a_great_ship_is_written_into_the_land() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, SEED, c);
    let ship = ships(SEED, -1, 0)[0];
    let mut world = World::new_in(
      DimensionId::End.dimension_type(),
      SEED,
      Rng::new(1),
      c,
    );
    let land = chunks_of(&ship.hull_at_pier().expand(64));
    for pos in land.positions() {
      world.insert_chunk(g.generate_terrain(pos));
    }
    let inner = land.grown(-1);
    let chunks: Vec<ChunkPos> = inner.positions().collect();
    decorate_in(&g, &mut world, &chunks);
    for part in [ship.hull_at_pier(), ship.pier()] {
      for at in part.cells() {
        let state = world.block(at).expect("the land is loaded");
        let kind = c.blocks.kind_of(state);
        let plain = matches!(
          kind,
          BlockKind::Air | BlockKind::Rock(RockKind::EndStone)
        );
        assert!(plain, "{kind:?} at {at:?}");
      }
    }
  }

  #[test]
  fn r600_only_the_generator_of_the_end_finds_a_great_ship() {
    let c = Content::get();
    let end = Generator::for_dimension(DimensionId::End, SEED, c);
    let harbour = Harbour::of(SEED);
    assert_eq!(end.harbour(), harbour);
    let ship = end.great_ship_nearest(0, 0, &[]).expect("a ship");
    assert_eq!(end.great_ship(ship.id), Some(ship));
    let land = ship.mooring.chunk();
    assert!(end.great_ships_near(land, 4).contains(&ship));
    for dimension in [DimensionId::Overworld, DimensionId::Nether] {
      let g = Generator::for_dimension(dimension, SEED, c);
      assert_eq!(g.harbour(), harbour, "the same in every dimension");
      assert_eq!(g.great_ship(ship.id), None, "{dimension:?}");
      assert_eq!(g.great_ship_nearest(0, 0, &[]), None, "{dimension:?}");
      assert!(g.great_ships_near(land, 4).is_empty(), "{dimension:?}");
    }
  }

  #[test]
  fn r642_the_harbour_has_a_ship_of_its_own_at_its_south_quay() {
    let c = Content::get();
    let harbour = Harbour::of(SEED);
    let BlockPos { x, z, .. } = harbour.centre();
    let ship = GreatShip::of_harbour(&harbour);
    assert!(ship.is_of_harbour());
    assert_eq!(ship.mooring(), harbour.quay(Direction::East));
    // Her hull lies before the end of the pier, with her bow to the east.
    let hull = ship.hull_at_pier();
    assert_eq!(hull.lo, [x - 36, 52, z + 108]);
    assert_eq!(hull.hi, [x + 123, 126, z + 140]);
    // She is no ship of a group, and no other one is she.
    assert!(!holds_land(HARBOUR_SHIP));
    assert_eq!(GreatShip::in_group(SEED, &harbour, HARBOUR_SHIP), None);
    assert!(ships(SEED, -3, 3).iter().all(|ship| !ship.is_of_harbour()));
    // Whoever is near the harbour finds her, and nobody far from it.
    let here = harbour.centre().chunk();
    let near = GreatShip::near(SEED, &harbour, here, 8);
    assert_eq!(near.last(), Some(&ship), "her id is the last one");
    let far = GreatShip::near(SEED, &harbour, ChunkPos::new(0, 0), 8);
    assert!(!far.contains(&ship));
    let nearest = GreatShip::nearest(SEED, &harbour, (x, z), &[]);
    assert_eq!(nearest, Some(ship));
    let other = GreatShip::nearest(SEED, &harbour, (x, z), &[ship.id()]);
    assert!(other.is_some_and(|ship| !ship.is_of_harbour()));
    // The generator of the End knows her, and no other one.
    let end = Generator::for_dimension(DimensionId::End, SEED, c);
    assert_eq!(end.great_ship(HARBOUR_SHIP), Some(ship));
    let over = Generator::for_dimension(DimensionId::Overworld, SEED, c);
    assert_eq!(over.great_ship(HARBOUR_SHIP), None);
  }

  #[test]
  fn r642_the_docks_of_the_harbours_ship_hold_her_and_her_stocks() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, SEED, c);
    let ship = GreatShip::of_harbour(&g.harbour());
    let mut world = docks_round(&g, &ship);
    let chunks: Vec<ChunkPos> = ship.chunks().positions().collect();
    let stocks = decorate_in(&g, &mut world, &chunks);
    assert_eq!(stocks.len(), 15, "one for each container");
    for &chunk in &chunks {
      for (at, state, _) in ship.cells_in(chunk, c) {
        assert_eq!(world.block(at), Some(state), "{at:?}");
      }
    }
  }

  #[test]
  fn r642_nothing_of_the_harbour_reaches_into_the_hull_at_the_quay() {
    let c = Content::get();
    for seed in [SEED, 5] {
      let harbour = Harbour::of(seed);
      let g = Generator::for_dimension(DimensionId::End, seed, c);
      let ship = GreatShip::of_harbour(&harbour);
      let hull = ship.hull_at_pier().expand(3);
      let chunks = chunks_of(&hull);
      for chunk in chunks.positions() {
        let before = g.harbour_plan().cells_in(chunk, c);
        let town = g.harbour_town().cells_in(chunk, c);
        for (at, state, _) in before.into_iter().chain(town) {
          let bare = state == BlockStateId::AIR || !hull.contains(at);
          assert!(bare, "{at:?} is in her way");
        }
      }
    }
  }
}
