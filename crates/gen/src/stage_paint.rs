//! StagePaint: the block state of each role of the stage
//! (docs/dragon_design.md, 5, "Blocks"; R643).
//!
//! None of the blocks is new. Stairs face the way up, chairs look at their
//! table or have the wall at their back, containers look at the middle of
//! the tower, and rails join what is beside them, much as in the great End
//! ship (`ship_paint.rs`). The choice of the blocks is our own (APPROX,
//! R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DyeColor, PropertyKey, RockKind,
  SlabType, WallSide, WoodType,
};
use haiku_core::{Axis, BlockPos, Direction};

use crate::placed_cells::PlacedCells;
use crate::stage_cells::StageCells;
use crate::stage_role::StageRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The four sides of a cell in the order in which a container looks for a
/// free one.
const AROUND: [Direction; 4] = [
  Direction::East,
  Direction::South,
  Direction::West,
  Direction::North,
];

/// The cells that a chair looks ahead for its table, and back for its wall
/// (APPROX, R643).
const SIGHT: i32 = 6;

/// The age of the flowers of the Garden, the oldest there is (APPROX, R643):
/// a young one is drawn two sixteenths of a block high and is not seen.
const GROWN: u8 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The paint of a part of the stage: what turns its roles into blocks.
pub(crate) struct StagePaint<'a> {
  /// The part, turned as it stands in the land: `u` east, `v` south.
  cells: &'a StageCells,
  /// The catalog of the blocks.
  content: &'a Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell that lies `far` cells from `cell` toward `d`.
fn toward(cell: [i32; 3], d: Direction, far: i32) -> [i32; 3] {
  let (dx, dy, dz) = d.offset();
  [cell[0] + dx * far, cell[1] + dy * far, cell[2] + dz * far]
}

/// The cell next to `cell` toward `d`.
fn beside(cell: [i32; 3], d: Direction) -> [i32; 3] {
  toward(cell, d, 1)
}

/// The place of a horizontal direction in `Direction::HORIZONTAL`, which is
/// the value of `PropertyKey::HorizontalFacing`.
///
/// # Panics
///
/// When `d` points up or down.
fn facing_value(d: Direction) -> u8 {
  let place = Direction::HORIZONTAL.iter().position(|&h| h == d);
  place.expect("all that stands on the stage faces a side") as u8
}

impl<'a> StagePaint<'a> {
  /// The blocks of `cells`, whose cell (0, 0, 0) lies at `foot`. Room that
  /// is kept free is no block.
  ///
  /// # Panics
  ///
  /// When a chair has neither a table nor a wall, or a container is walled
  /// in on all four sides.
  pub(crate) fn placed(
    cells: &'a StageCells,
    foot: BlockPos,
    content: &'a Content,
  ) -> PlacedCells {
    let paint = StagePaint { cells, content };
    let blocks = cells
      .iter()
      .filter(|(_, role)| *role != StageRole::Air)
      .map(|(cell, role)| {
        let [u, h, v] = cell;
        (foot.add(u, h, v), paint.state(cell, role))
      });
    PlacedCells::of(blocks)
  }

  /// The state of `cell`, which plays `role`.
  fn state(&self, cell: [i32; 3], role: StageRole) -> BlockStateId {
    use StageRole as R;
    match role {
      R::Air => BlockStateId::AIR,
      R::Bale => self.of_kind(BlockKind::Wool(DyeColor::LightGray)),
      R::Barrel => self.of_kind(BlockKind::Barrel),
      R::BeamX => self.pillar(Axis::X),
      R::Bedrock => self.of_kind(BlockKind::Bedrock),
      R::Blanket => self.of_kind(BlockKind::WoolSlab(DyeColor::Purple)),
      R::Bricks => self.rock(RockKind::EndStoneBricks),
      R::Brittle => {
        self.of_kind(BlockKind::StainedGlass(DyeColor::Magenta))
      }
      R::Candle => self.with(
        BlockKind::Candle,
        &[(PropertyKey::Candles, 3), (PropertyKey::Lit, 1)],
      ),
      R::Chair => self.stairs(RockKind::PurpurBlock, self.back_of(cell)),
      R::Chest => self.facing(BlockKind::Chest, self.front_of(cell)),
      R::Chorus => self.of_kind(BlockKind::ChorusPlant),
      R::Cloth => self.of_kind(BlockKind::Wool(DyeColor::White)),
      R::ClothMark => self.of_kind(BlockKind::Wool(DyeColor::Magenta)),
      R::Crate => self.of_kind(BlockKind::StrippedLog(WoodType::Cherry)),
      R::Crying => self.of_kind(BlockKind::CryingObsidian),
      R::Dark => self.rock(RockKind::PolishedBlackstoneBricks),
      R::DarkEdge => self.rock(RockKind::PolishedBasalt),
      R::EndStone => self.rock(RockKind::EndStone),
      R::Flower => {
        self.with(BlockKind::ChorusFlower, &[(PropertyKey::Age, GROWN)])
      }
      R::Froglight => self.of_kind(BlockKind::PearlescentFroglight),
      R::Glass => self.of_kind(BlockKind::Glass),
      R::Lamp => self.with(BlockKind::ShipLamp, &[(PropertyKey::Lit, 1)]),
      R::Lectern => self.facing(BlockKind::Lectern, self.front_of(cell)),
      R::Log => self.of_kind(BlockKind::StrippedLog(WoodType::Cherry)),
      R::Obsidian => self.of_kind(BlockKind::Obsidian),
      R::Pillar => self.pillar(Axis::Y),
      R::Pillow => self.of_kind(BlockKind::WoolSlab(DyeColor::White)),
      R::Plank => self.of_kind(BlockKind::Planks(WoodType::Cherry)),
      R::Portal => self.of_kind(BlockKind::EndPortal),
      R::Pot => self.of_kind(BlockKind::FlowerPot),
      R::Purpur => self.rock(RockKind::PurpurBlock),
      R::Rail => self.rail(RockKind::EndStoneBricks, cell),
      R::RailDark => self.rail(RockKind::PolishedBlackstoneBricks, cell),
      R::Rod => {
        let up = Direction::Up.index() as u8;
        self.with(BlockKind::EndRod, &[(PropertyKey::Facing, up)])
      }
      R::Rug => self.of_kind(BlockKind::Carpet(DyeColor::Purple)),
      R::Shelf => self.of_kind(BlockKind::Bookshelf),
      R::Stove => self.facing(BlockKind::Smoker, self.front_of(cell)),
      R::Table => self.with(
        BlockKind::RockSlab(RockKind::PurpurBlock),
        &[(PropertyKey::SlabType, SlabType::Top.index())],
      ),
      R::Up(climb) => self.stairs(RockKind::PurpurBlock, climb),
      R::UpDark(climb) => {
        self.stairs(RockKind::PolishedBlackstoneBricks, climb)
      }
      R::Violet => self.of_kind(BlockKind::StainedGlass(DyeColor::Purple)),
    }
  }

  /// The role of `cell`; `None` where nothing was drawn.
  fn role(&self, cell: [i32; 3]) -> Option<StageRole> {
    let [u, h, v] = cell;
    self.cells.at(u, h, v)
  }

  /// Whether somebody can stand in `cell`.
  fn is_free(&self, cell: [i32; 3]) -> bool {
    self.role(cell).is_none_or(StageRole::is_open)
  }

  /// The first thing that one sees from the chair in `cell` toward `d`, and
  /// how far off it is; `None` where nothing stands within `SIGHT`. One
  /// looks past other chairs.
  fn ahead(&self, cell: [i32; 3], d: Direction) -> Option<(i32, StageRole)> {
    (1..=SIGHT).find_map(|far| {
      let role = self.role(toward(cell, d, far))?;
      let is_past = role.is_open() || role == StageRole::Chair;
      (!is_past).then_some((far, role))
    })
  }

  /// Where the back of the chair in `cell` points: away from the nearest
  /// table, book or bed, or else to the nearest wall.
  ///
  /// # Panics
  ///
  /// When it has neither.
  fn back_of(&self, cell: [i32; 3]) -> Direction {
    let nearest = |is_it: fn(StageRole) -> bool| {
      let seen = AROUND.into_iter().filter_map(|d| {
        let (far, role) = self.ahead(cell, d)?;
        is_it(role).then_some((far, d))
      });
      seen.min_by_key(|&(far, _)| far).map(|(_, d)| d)
    };
    let table = nearest(|role| {
      matches!(
        role,
        StageRole::Table
          | StageRole::Lectern
          | StageRole::Pillow
          | StageRole::Blanket
      )
    });
    table
      .map(Direction::opposite)
      .or_else(|| nearest(StageRole::is_cube))
      .unwrap_or_else(|| {
        panic!("the chair at {cell:?} has neither a table nor a wall")
      })
  }

  /// Where the front of the container in `cell` points: to the middle of
  /// the tower if there is room for two steps before it, or else to the
  /// first side with room for two, or for one if there is no such side.
  ///
  /// # Panics
  ///
  /// When it is walled in on all four sides.
  fn front_of(&self, cell: [i32; 3]) -> Direction {
    let [u, _, v] = cell;
    let across = if u > 0 {
      Direction::West
    } else {
      Direction::East
    };
    let along = if v > 0 {
      Direction::North
    } else {
      Direction::South
    };
    let inward = if u.abs() >= v.abs() {
      [across, along]
    } else {
      [along, across]
    };
    let sides = || inward.into_iter().chain(AROUND);
    let near = |d: Direction| self.is_free(beside(cell, d));
    let far = |d: Direction| self.is_free(toward(cell, d, 2));
    sides()
      .find(|&d| near(d) && far(d))
      .or_else(|| sides().find(|&d| near(d)))
      .unwrap_or_else(|| panic!("the container at {cell:?} is walled in"))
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

  /// `kind` with its front toward `side`.
  fn facing(&self, kind: BlockKind, side: Direction) -> BlockStateId {
    let value = facing_value(side);
    self.with(kind, &[(PropertyKey::HorizontalFacing, value)])
  }

  /// Stairs of `rock` that rise toward `climb`. A chair is one too, and its
  /// back is its high side.
  fn stairs(&self, rock: RockKind, climb: Direction) -> BlockStateId {
    self.facing(BlockKind::RockStairs(rock), climb)
  }

  /// A Purpur Pillar along `axis`.
  fn pillar(&self, axis: Axis) -> BlockStateId {
    let pillar = BlockKind::Rock(RockKind::PurpurPillar);
    self.with(pillar, &[(PropertyKey::Axis, axis.index())])
  }

  /// A low wall of `rock` with its post, joined to each rail and each full
  /// block beside it.
  fn rail(&self, rock: RockKind, cell: [i32; 3]) -> BlockStateId {
    let post = [(PropertyKey::Up, 1)];
    let mut state = self.with(BlockKind::RockWall(rock), &post);
    for (side, key) in [
      (Direction::North, PropertyKey::WallNorth),
      (Direction::East, PropertyKey::WallEast),
      (Direction::South, PropertyKey::WallSouth),
      (Direction::West, PropertyKey::WallWest),
    ] {
      let joined = match self.role(beside(cell, side)) {
        Some(StageRole::Rail | StageRole::RailDark) => true,
        other => other.is_some_and(StageRole::is_cube),
      };
      let arm = if joined { WallSide::Low } else { WallSide::None };
      state = self.content.blocks.with_value(state, key, arm.index());
    }
    state
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::StateFlags;

  use super::*;
  use crate::tower_archive::archive;

  /// A small room round the column (0, 0): a table with chairs, two books,
  /// a bench at a wall, a bed with one who sits by it, and a rail.
  fn room() -> StageCells {
    let mut cells = StageCells::default();
    cells.put(0, 1, 0, StageRole::Table);
    cells.put(1, 1, 0, StageRole::Chair);
    cells.put(0, 1, 1, StageRole::Chair);
    cells.put(8, 1, 0, StageRole::Lectern);
    cells.put(7, 1, 0, StageRole::Shelf);
    cells.put(10, 1, 0, StageRole::Bricks);
    cells.put(1, 1, 9, StageRole::Lectern);
    cells.put(-20, 1, 9, StageRole::Bricks);
    cells.put(-19, 1, 9, StageRole::Chair);
    cells.put(-19, 1, -9, StageRole::Chair);
    cells.put(-17, 1, -9, StageRole::Chair);
    cells.put(-15, 1, -9, StageRole::Blanket);
    cells.put(20, 1, 0, StageRole::Rail);
    cells.put(21, 1, 0, StageRole::Rail);
    cells.put(19, 1, 0, StageRole::Glass);
    cells.put(20, 1, 1, StageRole::Rod);
    cells
  }

  /// The state of `cell` of the room.
  fn at(cell: [i32; 3]) -> BlockStateId {
    let [x, y, z] = cell;
    let cells = room();
    let foot = BlockPos::new(0, 0, 0);
    let placed = StagePaint::placed(&cells, foot, Content::get());
    placed.at(BlockPos::new(x, y, z)).expect("a cell of the room")
  }

  /// The side that the block in `cell` of the room faces.
  fn side(cell: [i32; 3]) -> Direction {
    let value = Content::get()
      .blocks
      .value(at(cell), PropertyKey::HorizontalFacing)
      .expect("a block with a front");
    Direction::HORIZONTAL[usize::from(value)]
  }

  #[test]
  fn r643_chairs_look_at_the_table_and_books_at_the_room() {
    assert_eq!(side([1, 1, 0]), Direction::East, "its back");
    assert_eq!(side([0, 1, 1]), Direction::South, "its back");
    // A bench has the wall at its back; who sits by a bed looks at it, also
    // past another chair.
    assert_eq!(side([-19, 1, 9]), Direction::West, "to the wall");
    assert_eq!(side([-17, 1, -9]), Direction::West, "from the bed");
    assert_eq!(side([-19, 1, -9]), Direction::West, "past a chair");
    // A book looks at the middle. A shelf stands before the other one, and
    // the wall two cells to the east leaves room for one step alone.
    assert_eq!(side([1, 1, 9]), Direction::North);
    assert_eq!(side([8, 1, 0]), Direction::South);
  }

  #[test]
  fn r643_the_books_of_the_archive_look_at_their_readers() {
    let cells = archive();
    let paint = StagePaint {
      cells: &cells,
      content: Content::get(),
    };
    let books: Vec<([i32; 3], Direction)> = cells
      .iter()
      .filter(|(_, role)| *role == StageRole::Lectern)
      .map(|(cell, _)| (cell, paint.front_of(cell)))
      .collect();
    // Each at one who stands between two tables, and the Tally at the rug
    // before its niche.
    let want = [
      ([5, 13, 0], Direction::East),
      ([-7, 61, 0], Direction::East),
      ([0, 69, -5], Direction::North),
    ];
    assert_eq!(books, want);
  }

  #[test]
  fn r643_a_rail_joins_rails_and_full_blocks_alone() {
    let blocks = &Content::get().blocks;
    let arms = |cell| {
      [
        PropertyKey::WallNorth,
        PropertyKey::WallEast,
        PropertyKey::WallSouth,
        PropertyKey::WallWest,
        PropertyKey::Up,
      ]
      .map(|key| blocks.value(at(cell), key))
    };
    let (on, off) = (Some(1), Some(0));
    assert_eq!(arms([20, 1, 0]), [off, on, off, on, on]);
    assert_eq!(arms([21, 1, 0]), [off, off, off, on, on]);
  }

  #[test]
  fn r643_the_roles_that_fill_their_cell_do_so_in_the_catalog() {
    let content = Content::get();
    let mut cells = StageCells::default();
    cells.put(0, 0, 1, StageRole::Table);
    let paint = StagePaint {
      cells: &cells,
      content,
    };
    for role in [
      StageRole::Bale,
      StageRole::Barrel,
      StageRole::BeamX,
      StageRole::Bedrock,
      StageRole::Blanket,
      StageRole::Bricks,
      StageRole::Brittle,
      StageRole::Candle,
      StageRole::Chair,
      StageRole::Chest,
      StageRole::Chorus,
      StageRole::Cloth,
      StageRole::ClothMark,
      StageRole::Crate,
      StageRole::Crying,
      StageRole::Dark,
      StageRole::DarkEdge,
      StageRole::EndStone,
      StageRole::Flower,
      StageRole::Froglight,
      StageRole::Glass,
      StageRole::Lamp,
      StageRole::Lectern,
      StageRole::Log,
      StageRole::Obsidian,
      StageRole::Pillar,
      StageRole::Pillow,
      StageRole::Plank,
      StageRole::Portal,
      StageRole::Pot,
      StageRole::Purpur,
      StageRole::Rail,
      StageRole::RailDark,
      StageRole::Rod,
      StageRole::Rug,
      StageRole::Shelf,
      StageRole::Stove,
      StageRole::Table,
      StageRole::Up(Direction::East),
      StageRole::UpDark(Direction::East),
      StageRole::Violet,
    ] {
      let info = content.blocks.info(paint.state([0, 0, 0], role));
      let full = info.flags.contains(StateFlags::FULL_CUBE);
      assert_eq!(role.is_cube(), full, "{role:?}");
      if role.is_open() {
        let shape = content.blocks.shape(info.collision);
        let high = shape.iter().map(|part| part.max.y).fold(0.0, f64::max);
        assert!(high <= 1.0 / 16.0, "{role:?} is {high} high");
      }
    }
  }
}
