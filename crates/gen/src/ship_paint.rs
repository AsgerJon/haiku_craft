//! ShipPaint: the block state of each role of the great End ship, for one
//! ship with her heading and her colour (docs/end_ship_design.md, 12.4;
//! R600).
//!
//! The plan is drawn with the bow to the east. Every direction in it is
//! turned by the quarter turns from the east to the heading, together with
//! the cells, and is never mirrored. The choice of the blocks is our own
//! (APPROX, R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DoorHinge, DoubleBlockHalf, DyeColor,
  MineralKind, PropertyKey, RockKind, SlabType, StateFlags, WallSide,
  WoodType,
};
use haiku_core::{gate_cells, Axis, BlockPos, Direction};

use crate::great_ship_plan::ShipPlan;
use crate::ship_role::ShipRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The four sides of a cell in the order in which a chest looks for a free
/// one: to the bow, to starboard, to the stern, to port.
const AROUND: [Direction; 4] = [
  Direction::East,
  Direction::South,
  Direction::West,
  Direction::North,
];

/// Every so many columns of a sail from its mast, one wears the colour of
/// the ship.
const SAIL_STRIPE: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The paint of one ship: what turns a role of the plan into a block.
pub(crate) struct ShipPaint<'a> {
  /// The way the bow points.
  heading: Direction,
  /// The colour of the runner, the blankets and the stripes of the sails.
  colour: DyeColor,
  /// The catalog of the blocks.
  content: &'a Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The place of a horizontal direction in `Direction::HORIZONTAL`, which is
/// the value of `PropertyKey::HorizontalFacing`.
///
/// # Panics
///
/// When `d` points up or down.
fn place(d: Direction) -> usize {
  Direction::HORIZONTAL
    .iter()
    .position(|&h| h == d)
    .expect("a ship and all that stands in her face a side")
}

/// The cell of the plan next to `cell` toward `d`.
fn beside(cell: [i32; 3], d: Direction) -> [i32; 3] {
  let (dx, dy, dz) = d.offset();
  [cell[0] + dx, cell[1] + dy, cell[2] + dz]
}

/// The way a flight rises, in the drawing: to the bow where the numbers of
/// its steps grow toward the bow.
///
/// # Panics
///
/// When no flight of the plan has a step in `cell`.
fn rise_of(cell: [i32; 3]) -> Direction {
  let [x, y, _] = cell;
  let deck = (y - 9).div_euclid(6) + 1;
  match (deck, x) {
    // The stair in the bow, the last stair.
    (2, 135..=140) | (4, 118..=123) => Direction::East,
    // The stores and the foot of the Heart, the hatch, the stern stairs
    // and the chart hall.
    (1, 45..=50 | 106..=111) | (2, 54..=59) | (3, 23..=28 | 106..=111) => {
      Direction::West
    }
    _ => panic!("no flight of the ship has a step at {cell:?}"),
  }
}

/// Where the back of the chair in `cell` points, in the drawing: away from
/// the table beside it, or as section 12.4 of the design names it.
///
/// # Panics
///
/// When a chair has no table and the design does not name it.
fn back_of(plan: &ShipPlan, cell: [i32; 3]) -> Direction {
  let table = AROUND
    .into_iter()
    .find(|&d| plan.role(beside(cell, d)) == Some(ShipRole::Table));
  if let Some(table) = table {
    return table.opposite();
  }
  match cell {
    // The bench of the quarterdeck, which looks back at the island.
    [6, 27, 13..=19] => Direction::East,
    // The one who wrote letters.
    [84, 15, 7] => Direction::North,
    // The missing chair of the mess, two on the bridge, the bow post.
    [97, 15, 13] | [143, 33, 10 | 22] | [147, 15, 16] => Direction::West,
    _ => panic!("the chair at {cell:?} has no table and no named side"),
  }
}

/// Where the front of the chest or the lectern in `cell` points, in the
/// drawing: the two chests beside the loom to the bow, any other to its
/// first free side.
///
/// # Panics
///
/// When a container is walled in on all four sides.
fn front_of(plan: &ShipPlan, cell: [i32; 3]) -> Direction {
  let [loom_x, loom_y, _] = ShipPlan::LOOM;
  if cell[0] == loom_x && cell[1] == loom_y {
    return Direction::East;
  }
  AROUND
    .into_iter()
    .find(|&d| {
      matches!(
        plan.role(beside(cell, d)),
        None | Some(ShipRole::Air | ShipRole::Runner | ShipRole::Rug)
      )
    })
    .unwrap_or_else(|| panic!("the container at {cell:?} is walled in"))
}

impl<'a> ShipPaint<'a> {
  /// The paint of a ship with this heading and colour.
  pub(crate) fn new(
    heading: Direction,
    colour: DyeColor,
    content: &'a Content,
  ) -> ShipPaint<'a> {
    ShipPaint {
      heading,
      colour,
      content,
    }
  }

  /// The state of a cell that plays `role` while the ship sleeps.
  ///
  /// # Panics
  ///
  /// When the cell does not fit its role: a stair outside every flight, a
  /// chair without a table, a container without a free side, or a door in a
  /// place that the design does not name. The plan has none of these.
  pub(crate) fn state(
    &self,
    plan: &ShipPlan,
    cell: [i32; 3],
    role: ShipRole,
  ) -> BlockStateId {
    if let Some(plain) = self.plain(role) {
      return plain;
    }
    let [x, y, z] = cell;
    match role {
      ShipRole::Stair => self.stairs(rise_of(cell)),
      ShipRole::Chair => self.stairs(back_of(plan, cell)),
      ShipRole::Chest => {
        self.facing(BlockKind::Chest, front_of(plan, cell))
      }
      ShipRole::Lectern => {
        self.facing(BlockKind::Lectern, front_of(plan, cell))
      }
      ShipRole::Door => {
        let front = match (x, z) {
          (81, 20) => Direction::North,
          (23 | 39 | 51 | 129, 16) => Direction::East,
          _ => panic!("the design names no door at {cell:?}"),
        };
        let kind = BlockKind::WoodDoor(WoodType::Cherry);
        self.door(plan, cell, kind, front, false)
      }
      ShipRole::IronDoor => self.iron_door(plan, cell, false),
      ShipRole::WingGate => self.wing_gate(cell),
      ShipRole::Rail => self.rail(plan, cell),
      ShipRole::Sail => self.sail(cell),
      // The boards of the galley and of the mess, on deck 2.
      ShipRole::Shelf
        if (15..=17).contains(&y) && matches!(x, 26..=36 | 87 | 88) =>
      {
        self.of_kind(BlockKind::Planks(WoodType::Cherry))
      }
      ShipRole::Shelf => self.of_kind(BlockKind::Bookshelf),
      _ => unreachable!("{role:?} has one state, see `plain`"),
    }
  }

  /// The state of a role that is the same in all of its cells; `None` for
  /// one that depends on the cell.
  pub(crate) fn plain(&self, role: ShipRole) -> Option<BlockStateId> {
    use ShipRole as R;
    Some(match role {
      R::Air => BlockStateId::AIR,
      R::Amethyst => self.of_kind(BlockKind::AmethystBlock),
      R::Bale => self.of_kind(BlockKind::Wool(DyeColor::LightGray)),
      R::Barrel => self.of_kind(BlockKind::Barrel),
      R::Bars => self.bars(),
      R::BeamX => self.pillar(Axis::X),
      R::BeamZ => self.pillar(Axis::Z),
      R::Black => self.of_kind(BlockKind::Concrete(DyeColor::Black)),
      R::Blanket => self.of_kind(BlockKind::WoolSlab(self.colour)),
      R::BrazierOn => {
        self.with(BlockKind::Brazier, &[(PropertyKey::Lit, 1)])
      }
      R::Bricks | R::Dais => self.rock(RockKind::EndStoneBricks),
      R::CandleOn => self.with(
        BlockKind::Candle,
        &[(PropertyKey::Candles, 3), (PropertyKey::Lit, 1)],
      ),
      R::Chorus => self.of_kind(BlockKind::ChorusPlant),
      R::ChorusFlower => self.of_kind(BlockKind::ChorusFlower),
      R::Crate => self.of_kind(BlockKind::StrippedLog(WoodType::Cherry)),
      R::EndRod => {
        let up = Direction::Up.index() as u8;
        self.with(BlockKind::EndRod, &[(PropertyKey::Facing, up)])
      }
      R::EndStone => self.rock(RockKind::EndStone),
      R::Feather => self.of_kind(BlockKind::Wool(DyeColor::White)),
      R::Froglight => self.of_kind(BlockKind::PearlescentFroglight),
      R::Glass => self.of_kind(BlockKind::Glass),
      R::Gold => self.of_kind(BlockKind::MineralBlock(MineralKind::Gold)),
      R::Helm => self.facing(BlockKind::Helm, Direction::West),
      R::Lamp => self.lamp(false),
      R::Loom => self.facing(BlockKind::WingLoom, Direction::East),
      R::Obsidian => self.of_kind(BlockKind::Obsidian),
      R::Pillar => self.pillar(Axis::Y),
      R::Pillow => self.of_kind(BlockKind::WoolSlab(DyeColor::White)),
      R::Plank => self.of_kind(BlockKind::Planks(WoodType::Cherry)),
      R::Pot => self.of_kind(BlockKind::DecoratedPot),
      R::Purpur => self.rock(RockKind::PurpurBlock),
      R::Rug => self.of_kind(BlockKind::Carpet(DyeColor::LightBlue)),
      R::Runner => self.of_kind(BlockKind::Carpet(self.colour)),
      R::Smoker => self.facing(BlockKind::Smoker, Direction::North),
      R::StairE => self.stairs(Direction::East),
      R::StairW => self.stairs(Direction::West),
      R::Table => self.with(
        BlockKind::RockSlab(RockKind::PurpurBlock),
        &[(PropertyKey::SlabType, SlabType::Top.index())],
      ),
      R::VioletGlass => {
        self.of_kind(BlockKind::StainedGlass(DyeColor::Purple))
      }
      R::WingMount => self.facing(BlockKind::WingMount, Direction::East),
      R::Chair
      | R::Chest
      | R::Door
      | R::IronDoor
      | R::Lectern
      | R::Rail
      | R::Sail
      | R::Shelf
      | R::Stair
      | R::WingGate => return None,
    })
  }

  /// A Ship Lamp, lit or dark.
  pub(crate) fn lamp(&self, lit: bool) -> BlockStateId {
    let lit = u8::from(lit);
    self.with(BlockKind::ShipLamp, &[(PropertyKey::Lit, lit)])
  }

  /// One half of an iron door, shut or open.
  pub(crate) fn iron_door(
    &self,
    plan: &ShipPlan,
    cell: [i32; 3],
    open: bool,
  ) -> BlockStateId {
    self.door(plan, cell, BlockKind::IronDoor, Direction::East, open)
  }

  /// One cell of a wing gate, shut and dull (R632). The gate runs across the
  /// ship. The number of a cell goes by the coordinates of the world, so it
  /// is not turned with the ship but read from `gate_cells`.
  ///
  /// # Panics
  ///
  /// When the cell is in none of the gates of the plan.
  fn wing_gate(&self, cell: [i32; 3]) -> BlockStateId {
    let side = self.heading.rotate_cw();
    let (sx, _, sz) = side.offset();
    let cells = gate_cells(BlockPos::new(0, 0, 0), side.axis());
    let mut gates = ShipPlan::WING_GATES.into_iter();
    let number = gates
      .find(|heart| heart[0] == cell[0])
      .and_then(|[_, y, z]| {
        let across = cell[2] - z;
        let at = BlockPos::new(sx * across, cell[1] - y, sz * across);
        cells.iter().position(|place| *place == at)
      })
      .unwrap_or_else(|| panic!("{cell:?} is in no gate of the ship"));
    self.with(
      BlockKind::WingGate,
      &[
        (
          PropertyKey::HorizontalAxis,
          u8::from(side.axis() == Axis::Z),
        ),
        (PropertyKey::GateCell, number as u8),
      ],
    )
  }

  /// The cloth of a sail: light grey wool, with every fourth column from
  /// the middle row in the colour of the ship.
  pub(crate) fn sail(&self, cell: [i32; 3]) -> BlockStateId {
    let from_mast = (cell[2] - ShipPlan::LOOM[2]).abs();
    let colour = if from_mast % SAIL_STRIPE == 0 {
      self.colour
    } else {
      DyeColor::LightGray
    };
    self.of_kind(BlockKind::Wool(colour))
  }

  /// The default state of `kind`.
  fn of_kind(&self, kind: BlockKind) -> BlockStateId {
    self.content.blocks.default_state(kind)
  }

  /// The default state of a rock block.
  fn rock(&self, rock: RockKind) -> BlockStateId {
    self.of_kind(BlockKind::Rock(rock))
  }

  /// The default state of `kind` with some of its properties set.
  fn with(
    &self,
    kind: BlockKind,
    values: &[(PropertyKey, u8)],
  ) -> BlockStateId {
    values.iter().fold(self.of_kind(kind), |state, &(key, v)| {
      self.content.blocks.with_value(state, key, v)
    })
  }

  /// A direction of the drawing, turned with the ship.
  fn turned(&self, drawn: Direction) -> Direction {
    let quarters = place(self.heading) + 4 - place(Direction::East);
    Direction::HORIZONTAL[(place(drawn) + quarters) % 4]
  }

  /// `kind` with its `HorizontalFacing` toward `drawn` of the drawing.
  fn facing(&self, kind: BlockKind, drawn: Direction) -> BlockStateId {
    let side = place(self.turned(drawn)) as u8;
    self.with(kind, &[(PropertyKey::HorizontalFacing, side)])
  }

  /// Purpur stairs that rise toward `drawn` of the drawing. A chair is one
  /// too, and its back is its high side.
  fn stairs(&self, drawn: Direction) -> BlockStateId {
    self.facing(BlockKind::RockStairs(RockKind::PurpurBlock), drawn)
  }

  /// A Purpur Pillar along `drawn` of the drawing.
  fn pillar(&self, drawn: Axis) -> BlockStateId {
    let across = self.heading.axis() == Axis::Z;
    let axis = match (drawn, across) {
      (Axis::X, true) => Axis::Z,
      (Axis::Z, true) => Axis::X,
      (axis, _) => axis,
    };
    let pillar = BlockKind::Rock(RockKind::PurpurPillar);
    self.with(pillar, &[(PropertyKey::Axis, axis.index())])
  }

  /// The iron bars over the loom, joined to port and to starboard.
  fn bars(&self) -> BlockStateId {
    let joined = [Direction::North, Direction::South].map(|side| {
      let key = match self.turned(side) {
        Direction::North => PropertyKey::North,
        Direction::East => PropertyKey::East,
        Direction::South => PropertyKey::South,
        _ => PropertyKey::West,
      };
      (key, 1)
    });
    self.with(BlockKind::IronBars, &joined)
  }

  /// One half of a door with its hinge on the left and its front toward
  /// `front` of the drawing: the upper one when the cell below is a part of
  /// the same door.
  fn door(
    &self,
    plan: &ShipPlan,
    cell: [i32; 3],
    kind: BlockKind,
    front: Direction,
    open: bool,
  ) -> BlockStateId {
    let below = plan.role(beside(cell, Direction::Down));
    let half = if below == plan.role(cell) {
      DoubleBlockHalf::Upper
    } else {
      DoubleBlockHalf::Lower
    };
    self.with(
      kind,
      &[
        (
          PropertyKey::HorizontalFacing,
          place(self.turned(front)) as u8,
        ),
        (PropertyKey::DoubleBlockHalf, half.index()),
        (PropertyKey::Hinge, DoorHinge::Left.index()),
        (PropertyKey::Open, u8::from(open)),
      ],
    )
  }

  /// A low wall with its post, joined to each rail and each full block
  /// beside it.
  fn rail(&self, plan: &ShipPlan, cell: [i32; 3]) -> BlockStateId {
    let post = (PropertyKey::Up, 1);
    let sides = AROUND.map(|side| {
      let key = match self.turned(side) {
        Direction::North => PropertyKey::WallNorth,
        Direction::East => PropertyKey::WallEast,
        Direction::South => PropertyKey::WallSouth,
        _ => PropertyKey::WallWest,
      };
      let joined = plan
        .role(beside(cell, side))
        .is_some_and(|r| r == ShipRole::Rail || self.is_full(r));
      let arm = if joined { WallSide::Low } else { WallSide::None };
      (key, arm.index())
    });
    let wall = BlockKind::RockWall(RockKind::EndStoneBricks);
    let state = self.with(wall, &[post]);
    sides.into_iter().fold(state, |state, (key, v)| {
      self.content.blocks.with_value(state, key, v)
    })
  }

  /// Whether the block of `role` fills its cell.
  fn is_full(&self, role: ShipRole) -> bool {
    match self.plain(role) {
      Some(state) => {
        let info = self.content.blocks.info(state);
        info.flags.contains(StateFlags::FULL_CUBE)
      }
      // Of the roles that depend on their cell only these two are cubes.
      None => matches!(role, ShipRole::Sail | ShipRole::Shelf),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The state of `cell` in a sleeping ship with this heading.
  fn at(heading: Direction, cell: [i32; 3]) -> BlockStateId {
    let plan = ShipPlan::get();
    let paint = ShipPaint::new(heading, DyeColor::Purple, Content::get());
    let role = plan.role(cell).expect("the plan writes this cell");
    paint.state(plan, cell, role)
  }

  /// The side that `cell` faces in a ship with this heading.
  fn side(heading: Direction, cell: [i32; 3]) -> Direction {
    let value = Content::get()
      .blocks
      .value(at(heading, cell), PropertyKey::HorizontalFacing)
      .expect("a block with a front");
    Direction::HORIZONTAL[usize::from(value)]
  }

  #[test]
  fn r600_the_cells_of_a_ship_that_heads_east_face_as_the_design_says() {
    let of = |x: i32, y: i32, z: i32| side(Direction::East, [x, y, z]);
    // The flights: stores, Heart, hatch, bow, stern, chart hall, bridge.
    assert_eq!(of(50, 9, 27), Direction::West);
    assert_eq!(of(111, 9, 5), Direction::West);
    assert_eq!(of(59, 15, 16), Direction::West);
    assert_eq!(of(140, 20, 16), Direction::East);
    assert_eq!(of(23, 26, 2), Direction::West);
    assert_eq!(of(111, 21, 29), Direction::West);
    assert_eq!(of(118, 27, 5), Direction::East);
    // Loom, chests, mount and helm.
    for cell in [ShipPlan::LOOM, [105, 34, 14], [105, 34, 18]] {
      assert_eq!(side(Direction::East, cell), Direction::East);
    }
    assert_eq!(of(104, 42, 16), Direction::East);
    assert_eq!(of(141, 34, 16), Direction::West);
    // Doors, a stove, a chest with a wall at its bow side.
    assert_eq!(of(22, 21, 16), Direction::East);
    assert_eq!(of(81, 15, 20), Direction::North);
    assert_eq!(of(30, 15, 29), Direction::North);
    assert_eq!(of(84, 15, 9), Direction::South);
    // Chairs: at the mess, on the quarterdeck, in the empty room.
    assert_eq!(of(89, 15, 8), Direction::North);
    assert_eq!(of(89, 15, 11), Direction::South);
    assert_eq!(of(6, 27, 16), Direction::East);
    assert_eq!(of(82, 15, 27), Direction::North);
    assert_eq!(of(119, 33, 22), Direction::North);
  }

  #[test]
  fn r600_every_front_turns_with_the_ship_and_none_is_mirrored() {
    let blocks = &Content::get().blocks;
    let fronts = [
      ShipPlan::LOOM,
      [105, 34, 14],
      [105, 34, 18],
      [59, 15, 16],
      [81, 15, 20],
      [84, 15, 9],
      [89, 15, 8],
      [141, 34, 16],
    ];
    let mut heading = Direction::East;
    for quarter in 0..4 {
      for cell in fronts {
        let mut want = side(Direction::East, cell);
        for _ in 0..quarter {
          want = want.rotate_cw();
        }
        assert_eq!(side(heading, cell), want, "{cell:?} {heading:?}");
      }
      // The deck lies along the ship, the yards across her.
      let axis = |cell: [i32; 3]| {
        blocks.value(at(heading, cell), PropertyKey::Axis)
      };
      let along = Some(heading.axis().index());
      let across = Some(heading.rotate_cw().axis().index());
      assert_eq!(axis([50, 20, 14]), along, "the deck {heading:?}");
      assert_eq!(axis([74, 64, 20]), across, "a yard {heading:?}");
      assert_eq!(axis([74, 40, 16]), Some(Axis::Y.index()), "a mast");
      heading = heading.rotate_cw();
    }
    assert_eq!(heading, Direction::East, "four quarters");
  }

  #[test]
  fn r600_rails_and_bars_join_along_the_ship_on_every_heading() {
    let blocks = &Content::get().blocks;
    // The rail along the hatch, from column 55 to 64 in row 12.
    let along_x = [
      (PropertyKey::WallEast, Some(1)),
      (PropertyKey::WallWest, Some(1)),
      (PropertyKey::WallNorth, Some(0)),
      (PropertyKey::WallSouth, Some(0)),
    ];
    let along_z = [
      (PropertyKey::WallEast, Some(0)),
      (PropertyKey::WallWest, Some(0)),
      (PropertyKey::WallNorth, Some(1)),
      (PropertyKey::WallSouth, Some(1)),
    ];
    for (heading, want, bars) in [
      (Direction::East, along_x, PropertyKey::North),
      (Direction::South, along_z, PropertyKey::East),
      (Direction::West, along_x, PropertyKey::South),
      (Direction::North, along_z, PropertyKey::West),
    ] {
      let rail = at(heading, [60, 21, 12]);
      for (key, value) in want {
        assert_eq!(blocks.value(rail, key), value, "{key:?} {heading:?}");
      }
      assert_eq!(blocks.value(rail, PropertyKey::Up), Some(1));
      let joined = at(heading, [105, 35, 16]);
      assert_eq!(blocks.value(joined, bars), Some(1), "{heading:?}");
    }
  }

  #[test]
  fn r600_doors_are_shut_and_have_a_lower_and_an_upper_half() {
    let blocks = &Content::get().blocks;
    for (x, y, z) in [(22, 21, 16), (52, 15, 16), (129, 27, 16)] {
      for (up, half) in (0..).zip(DoubleBlockHalf::ALL) {
        let state = at(Direction::East, [x, y + up, z]);
        let value = |key| blocks.value(state, key);
        assert_eq!(value(PropertyKey::DoubleBlockHalf), Some(half.index()));
        assert_eq!(value(PropertyKey::Open), Some(0), "shut");
        assert_eq!(value(PropertyKey::Hinge), Some(0), "hinge left");
      }
    }
  }

  #[test]
  fn r600_runner_blankets_and_stripes_wear_the_colour_of_the_ship() {
    let c = Content::get();
    let plan = ShipPlan::get();
    let paint = ShipPaint::new(Direction::East, DyeColor::Magenta, c);
    let kind = |cell: [i32; 3]| {
      let role = plan.role(cell).expect("a cell of the ship");
      c.blocks.kind_of(paint.state(plan, cell, role))
    };
    assert_eq!(kind([70, 15, 16]), BlockKind::Carpet(DyeColor::Magenta));
    assert_eq!(kind([66, 15, 4]), BlockKind::WoolSlab(DyeColor::Magenta));
    assert_eq!(kind([66, 15, 3]), BlockKind::WoolSlab(DyeColor::White));
    let cloth = |z: i32| c.blocks.kind_of(paint.sail([74, 60, z]));
    assert_eq!(cloth(17), BlockKind::Wool(DyeColor::LightGray));
    assert_eq!(cloth(20), BlockKind::Wool(DyeColor::Magenta));
    assert_eq!(cloth(8), BlockKind::Wool(DyeColor::Magenta));
    // The shelves of the galley are boards, those of a cabin hold books.
    assert_eq!(kind([30, 15, 3]), BlockKind::Planks(WoodType::Cherry));
    assert_eq!(kind([65, 15, 9]), BlockKind::Bookshelf);
  }
}
