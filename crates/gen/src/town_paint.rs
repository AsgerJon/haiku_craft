//! TownPaint: the block state of each role of the town round the harbour
//! (docs/dragon_design.md, 5 "Blocks" and 9; R642). The blocks and the ways
//! they face are our own (APPROX, R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DyeColor, PropertyKey, RockKind,
  SlabType, WallSide, WoodType,
};
use haiku_core::{Axis, Direction};

use crate::town_plan::TownPlan;
use crate::town_role::TownRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sides in the order in which a chest looks for a free one.
const AROUND: [Direction; 4] = [
  Direction::East,
  Direction::South,
  Direction::West,
  Direction::North,
];

/// The same for a stove: into the room, away from the wall behind it.
const STOVE_SIDES: [Direction; 4] = [
  Direction::West,
  Direction::North,
  Direction::South,
  Direction::East,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The paint of the town: what turns a role of the plan into a block.
pub(crate) struct TownPaint<'a> {
  /// The plan, for what stands beside a cell.
  plan: &'static TownPlan,
  /// The catalog of the blocks.
  content: &'a Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell next to `cell` toward `d`.
fn beside(cell: [i32; 3], d: Direction) -> [i32; 3] {
  let (dx, dy, dz) = d.offset();
  [cell[0] + dx, cell[1] + dy, cell[2] + dz]
}

/// The value of `PropertyKey::HorizontalFacing` for a side.
///
/// # Panics
///
/// When `d` points up or down.
fn place(d: Direction) -> u8 {
  let at = Direction::HORIZONTAL.iter().position(|&side| side == d);
  at.expect("what stands in the town faces a side") as u8
}

impl<'a> TownPaint<'a> {
  /// The paint out of the blocks of `content`.
  pub(crate) fn new(content: &'a Content) -> TownPaint<'a> {
    TownPaint {
      plan: TownPlan::get(),
      content,
    }
  }

  /// The state of the cell `cell`, which plays `role`. The lamps are dark,
  /// and so is the candle of the twelfth stone.
  ///
  /// # Panics
  ///
  /// When the cell does not fit its role: a chair that has no table and is
  /// not named, or a container that is walled in. The plan has none of
  /// these.
  pub(crate) fn state(
    &self,
    cell: [i32; 3],
    role: TownRole,
  ) -> BlockStateId {
    use TownRole as R;
    match role {
      R::Air => BlockStateId::AIR,
      R::Bale => self.of_kind(BlockKind::Wool(DyeColor::LightGray)),
      R::Barrel => self.of_kind(BlockKind::Barrel),
      R::Bars => self.bars(cell),
      R::BeamX => self.pillar(Axis::X),
      R::BeamZ => self.pillar(Axis::Z),
      R::Bedrock => self.of_kind(BlockKind::Bedrock),
      R::Bell => self.of_kind(BlockKind::Bell),
      R::Blanket => self.of_kind(BlockKind::WoolSlab(DyeColor::Purple)),
      R::Bricks => self.rock(RockKind::EndStoneBricks),
      R::Candle => self.candle(true),
      R::CandleDead => self.candle(false),
      R::Carpet => self.of_kind(BlockKind::Carpet(DyeColor::LightGray)),
      R::Chain => self.of_kind(BlockKind::IronChain),
      R::Chair => {
        let chair = BlockKind::RockStairs(RockKind::PurpurBlock);
        self.facing(chair, self.back_of(cell))
      }
      R::Chest => {
        let front = self.first_free(cell, AROUND).unwrap_or_else(|| {
          panic!("the chest at {cell:?} is walled in")
        });
        self.facing(BlockKind::Chest, front)
      }
      R::Chorus => self.of_kind(BlockKind::ChorusPlant),
      R::Cloth => self.of_kind(BlockKind::Wool(DyeColor::White)),
      R::ClothMark => self.of_kind(BlockKind::Wool(DyeColor::Magenta)),
      R::Crate => self.of_kind(BlockKind::StrippedLog(WoodType::Cherry)),
      R::EndStone => self.rock(RockKind::EndStone),
      R::Flower => self.of_kind(BlockKind::ChorusFlower),
      R::Glass => self.of_kind(BlockKind::Glass),
      R::Lamp => self.with(BlockKind::ShipLamp, &[(PropertyKey::Lit, 0)]),
      R::Lantern => self.of_kind(BlockKind::Lantern),
      // He sat behind it and looked out to the cloth in the east.
      R::Lectern => self.facing(BlockKind::Lectern, Direction::West),
      R::Log => self.log(cell),
      // A chair stands before each, to the south.
      R::Loom => self.facing(BlockKind::Loom, Direction::South),
      R::Obsidian => self.of_kind(BlockKind::Obsidian),
      R::Pillar => self.pillar(Axis::Y),
      R::Pillow => self.of_kind(BlockKind::WoolSlab(DyeColor::White)),
      R::Plank => self.of_kind(BlockKind::Planks(WoodType::Cherry)),
      R::Portal => self.of_kind(BlockKind::EndPortal),
      R::Pot => self.of_kind(BlockKind::FlowerPot),
      R::Purpur => self.rock(RockKind::PurpurBlock),
      R::Rail => self.rail(cell),
      R::Rod => {
        let up = Direction::Up.index() as u8;
        self.with(BlockKind::EndRod, &[(PropertyKey::Facing, up)])
      }
      R::Roof => self.rock(RockKind::PolishedBlackstoneBricks),
      R::Rug => self.of_kind(BlockKind::Carpet(DyeColor::Purple)),
      R::Shelf => self.of_kind(BlockKind::Bookshelf),
      R::Stove => {
        // One in the corner behind two others looks into the room too.
        let front = self.first_free(cell, STOVE_SIDES);
        self.facing(BlockKind::Smoker, front.unwrap_or(Direction::West))
      }
      R::Table => self.with(
        BlockKind::RockSlab(RockKind::PurpurBlock),
        &[(PropertyKey::SlabType, SlabType::Top.index())],
      ),
      R::UpE => self.step(Direction::East),
      R::UpN => self.step(Direction::North),
      R::UpS => self.step(Direction::South),
      R::UpW => self.step(Direction::West),
    }
  }

  /// Three candles, lit or not.
  fn candle(&self, lit: bool) -> BlockStateId {
    let lit = (PropertyKey::Lit, u8::from(lit));
    self.with(BlockKind::Candle, &[(PropertyKey::Candles, 3), lit])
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

  /// `kind` with its `HorizontalFacing` toward `side`.
  fn facing(&self, kind: BlockKind, side: Direction) -> BlockStateId {
    self.with(kind, &[(PropertyKey::HorizontalFacing, place(side))])
  }

  /// A step that rises toward `side`.
  fn step(&self, side: Direction) -> BlockStateId {
    self.facing(BlockKind::RockStairs(RockKind::PurpurBlock), side)
  }

  /// A Purpur Pillar along `axis`.
  fn pillar(&self, axis: Axis) -> BlockStateId {
    let pillar = BlockKind::Rock(RockKind::PurpurPillar);
    self.with(pillar, &[(PropertyKey::Axis, axis.index())])
  }

  /// A log of the town: upright where one stands on another, as in a rib,
  /// and else along the row that it lies in, as in a floor or a keel.
  fn log(&self, cell: [i32; 3]) -> BlockStateId {
    let goes_on = |d: Direction| {
      self.plan.role(beside(cell, d)) == Some(TownRole::Log)
    };
    let axis = if goes_on(Direction::Up) || goes_on(Direction::Down) {
      Axis::Y
    } else if goes_on(Direction::East) || goes_on(Direction::West) {
      Axis::X
    } else if goes_on(Direction::South) || goes_on(Direction::North) {
      Axis::Z
    } else {
      Axis::Y
    };
    let log = BlockKind::StrippedLog(WoodType::Cherry);
    self.with(log, &[(PropertyKey::Axis, axis.index())])
  }

  /// The first of `sides` on which nothing stands beside `cell`.
  fn first_free(
    &self,
    cell: [i32; 3],
    sides: [Direction; 4],
  ) -> Option<Direction> {
    sides.into_iter().find(|&d| {
      let next = self.plan.role(beside(cell, d));
      next.is_none_or(TownRole::is_open)
    })
  }

  /// Where the back of the chair in `cell` points: away from the table or
  /// the loom beside it, or as it is named here.
  ///
  /// # Panics
  ///
  /// When it has neither and is not named.
  fn back_of(&self, cell: [i32; 3]) -> Direction {
    let table = AROUND.into_iter().find(|&d| {
      let next = self.plan.role(beside(cell, d));
      matches!(next, Some(TownRole::Table | TownRole::Loom))
    });
    if let Some(table) = table {
      return table.opposite();
    }
    match cell {
      // The benches of the waiting hall look to the ship in the south.
      [8..=26, _, 44 | 46 | 51 | 53] => Direction::North,
      // Three before the twelve stones, which lie to the north.
      [-78..=-76, _, -76] => Direction::South,
      // The one in the empty cottage looks out of its window, and that of
      // the clerk of the baggage shed over his hall.
      [-25, _, -30] | [58, _, 49] => Direction::East,
      _ => panic!("the chair at {cell:?} has no table and no name"),
    }
  }

  /// The iron bars of the walk, joined to those beside them.
  fn bars(&self, cell: [i32; 3]) -> BlockStateId {
    let sides = [
      (PropertyKey::North, Direction::North),
      (PropertyKey::East, Direction::East),
      (PropertyKey::South, Direction::South),
      (PropertyKey::West, Direction::West),
    ];
    let joined = sides.map(|(key, side)| {
      let next = self.plan.role(beside(cell, side));
      let joins = next.is_some_and(|r| r == TownRole::Bars || r.is_full());
      (key, u8::from(joins))
    });
    self.with(BlockKind::IronBars, &joined)
  }

  /// A low wall with its post, joined to each rail and to each full block
  /// beside it.
  fn rail(&self, cell: [i32; 3]) -> BlockStateId {
    let sides = [
      (PropertyKey::WallNorth, Direction::North),
      (PropertyKey::WallEast, Direction::East),
      (PropertyKey::WallSouth, Direction::South),
      (PropertyKey::WallWest, Direction::West),
    ];
    let mut values = vec![(PropertyKey::Up, 1)];
    values.extend(sides.map(|(key, side)| {
      let next = self.plan.role(beside(cell, side));
      let joins = next.is_some_and(|r| r == TownRole::Rail || r.is_full());
      let arm = if joins { WallSide::Low } else { WallSide::None };
      (key, arm.index())
    }));
    let wall = BlockKind::RockWall(RockKind::EndStoneBricks);
    self.with(wall, &values)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
