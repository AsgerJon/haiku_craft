//! HousePlan: the house at the harbour of the End ships
//! (docs/end_ship_design.md, 17.2; R604), and the same house as one dreams
//! of it, in which the sleeper wakes (docs/aether_design.md, 3.3; R616).
//!
//! The owner asked for "a cozy house" with "a bed, food and some gear", a
//! book on a lectern, a bath, and a third lectern whose book is missing. The
//! drawing and the walls are those of the program in section 19 of the
//! design; all of it is our own (APPROX, R604). Beyond the drawing go the
//! things that the text beside it names: the bricks round the fire with
//! their chimney, the third lantern, which hangs from the ridge, and the
//! porch. The plan is never turned: x is east, z is south, layer 0 is the
//! floor. The house of the dream has a drawing of its own with larger
//! windows, and every cell that has a name lies where it lies in the other
//! (APPROX, R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BedPart, BlockKind, BlockStateId, Content, DoorHinge, DoubleBlockHalf,
  DyeColor, PropertyKey, RockKind, SlabType, WoodType,
};
use haiku_core::Direction;
use haiku_world::ShipStock;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The drawing, row 0 in the north, column 0 in the west (APPROX, R604).
///
/// `#` wall, `W` window, `.` floor, `~` carpet, `f` fire, `h` chair, `T`
/// table, `C` table with a cake, `e` lectern, `B` books, `k` furnace, `K`
/// crafting table, `c` food chest, `g` chest of gear, `u` and `U` foot and
/// head of the bed, `n` nightstand and `l` post, each with a lantern, `p`
/// pot, `D` doorway to the bath, `d` door, `w` water.
const HOUSE: [&str; 14] = [
  "###WWWWWWWW##WWWWW#",
  "#BB..p....BB#....p#",
  "#...........#.www.#",
  "#...~~~~~...#.www.#",
  "f...~~~~~...D.www.#",
  "#.h.~~~~~...#.www.#",
  "#.h.~~~~~...#.....#",
  "#...........#######",
  "#..h.h.......g...p#",
  "#..TCT............#",
  "#..h.h..........uUW",
  "#................n#",
  "#kKk.c....e.e.e..l#",
  "####WW##d##WW######",
];

/// The drawing of the house in the dream, with the signs of `HOUSE` and
/// with `V` for a tall window, which reaches from the floor to a man's
/// height and a half (APPROX, R616). The table stands one row further north
/// than at the harbour, the nightstand on the other side of the bed, and
/// the post with its lantern beside the door.
const DREAM_HOUSE: [&str; 14] = [
  "###WWWWWWWW##WWWWW#",
  "#BB..p....BB#....p#",
  "#...........#.www.#",
  "#...~~~~~...#.www.#",
  "f...~~~~~...D.www.#",
  "#.h.~~~~~...#.www.#",
  "#.h.~~~~~...#.....#",
  "V..h.h......##VVV##",
  "V..TCT.......g...p#",
  "V..h.h...........n#",
  "V...............uUW",
  "V.................#",
  "#kKk.c...le.e.e...#",
  "####WW##d##VVVVVVV#",
];

/// The last column and the last row of the drawing: the east wall and the
/// south wall.
const LAST: (i32, i32) = (18, 13);

/// The layer of the roof at the walls, and over all of the bath.
const EAVES: i32 = 5;

/// The highest layer of the walls below the eaves.
const WALL_TOP: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The house, drawn with the blocks of one catalog (R604).
pub(crate) struct HousePlan<'a> {
  /// The catalog of the blocks.
  content: &'a Content,
  /// The drawing that it is built after: `HOUSE` or `DREAM_HOUSE`.
  drawing: &'static [&'static str; 14],
  /// What its second lectern holds.
  second: ShipStock,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the column lies in the bath, which has tiles and a glass roof.
fn is_bath(x: i32, z: i32) -> bool {
  (13..=17).contains(&x) && (1..=6).contains(&z)
}

/// The layer of the roof over a column of the drawing: it rises by one for
/// every two rows, from both long walls to the ridge.
fn roof_layer(x: i32, z: i32) -> i32 {
  if is_bath(x, z) {
    EAVES
  } else {
    EAVES + z.min(LAST.1 - z) / 2
  }
}

impl<'a> HousePlan<'a> {
  /// The lowest cell of the box that is warded: the house with its porch
  /// and one cell round them.
  pub(crate) const LOW: [i32; 3] = [-1, -1, -1];

  /// The highest cell of that box.
  pub(crate) const HIGH: [i32; 3] = [19, 9, 17];

  /// The cell that lies in the middle of the island, in its top layer.
  pub(crate) const MIDDLE: [i32; 3] = [8, 0, 7];

  /// The head of the bed.
  pub(crate) const BED: [i32; 3] = [17, 1, 10];

  /// The cell beside the bed in which the player rises.
  pub(crate) const BEDSIDE: [i32; 3] = [16, 1, 9];

  /// The lowest and the highest cell of the water of the bath.
  pub(crate) const BATH: [[i32; 3]; 2] = [[14, 0, 2], [16, 0, 5]];

  /// The fire in its hearth.
  pub(crate) const FIRE: [i32; 3] = [0, 1, 4];

  /// The food chest.
  pub(crate) const FOOD: [i32; 3] = [5, 1, 12];

  /// The chest of gear.
  pub(crate) const GEAR: [i32; 3] = [13, 1, 8];

  /// The first lectern, with the poem.
  pub(crate) const POEM: [i32; 3] = [14, 1, 12];

  /// The second lectern: the book about the bath at the harbour, and that
  /// about the dream in the dream.
  pub(crate) const SECOND: [i32; 3] = [12, 1, 12];

  /// The bare lectern, which waits for the book of the ship.
  pub(crate) const BARE: [i32; 3] = [10, 1, 12];

  /// The house at the harbour, in the blocks of `content`.
  pub(crate) fn new(content: &'a Content) -> HousePlan<'a> {
    HousePlan {
      content,
      drawing: &HOUSE,
      second: ShipStock::HouseBathBook,
    }
  }

  /// The house of the dream, in the blocks of `content` (R616).
  pub(crate) fn dreamt(content: &'a Content) -> HousePlan<'a> {
    HousePlan {
      content,
      drawing: &DREAM_HOUSE,
      second: ShipStock::AetherBook,
    }
  }

  /// The chests and the lecterns with what they hold at first: section 14
  /// of the design of the End ship (APPROX, R604).
  pub(crate) fn stocks(&self) -> [(ShipStock, [i32; 3]); 5] {
    [
      (ShipStock::HouseFood, HousePlan::FOOD),
      (ShipStock::HouseGear, HousePlan::GEAR),
      (ShipStock::HousePoem, HousePlan::POEM),
      (self.second, HousePlan::SECOND),
      (ShipStock::HouseBare, HousePlan::BARE),
    ]
  }

  /// The stock of the container in `cell`, if it holds one.
  pub(crate) fn stock(&self, cell: [i32; 3]) -> Option<ShipStock> {
    self
      .stocks()
      .into_iter()
      .find(|(_, at)| *at == cell)
      .map(|(stock, _)| stock)
  }

  /// Whether it is the house of the dream (R616).
  fn is_dreamt(&self) -> bool {
    self.second == ShipStock::AetherBook
  }

  /// The sign of the drawing at column `x` and row `z`; `None` beside it.
  pub(crate) fn sign(&self, x: i32, z: i32) -> Option<char> {
    let row = self.drawing.get(usize::try_from(z).ok()?)?;
    let at = usize::try_from(x).ok()?;
    row.as_bytes().get(at).map(|&byte| char::from(byte))
  }

  /// Where the back of the chair at row `z` and column `x` points: away
  /// from the table, or, for the two before the fire, back into the room.
  fn back_of_chair(&self, x: i32, z: i32) -> Direction {
    let to_table = [(-1, Direction::South), (1, Direction::North)]
      .into_iter()
      .find(|(dz, _)| self.sign(x, z + dz) == Some('T'));
    match to_table {
      Some((_, back)) => back,
      None => Direction::East,
    }
  }

  /// The block of `cell`, air within the rooms included; `None` where the
  /// house writes nothing.
  pub(crate) fn state(&self, cell: [i32; 3]) -> Option<BlockStateId> {
    let [x, y, z] = cell;
    match cell {
      // The back of the hearth, its two sides, and the chimney.
      [-1, 1..=3, 3..=5] | [0, 1..=3, 3 | 5] | [0, 2..=9, 4] => {
        return Some(self.rock(RockKind::Bricks));
      }
      // The third lantern hangs from the ridge.
      [9, 7, 6] => {
        let hanging = [(PropertyKey::Hanging, 1)];
        return Some(self.with(BlockKind::Lantern, &hanging));
      }
      // The water of the dream is lit from below (R616).
      [15, -1, 3 | 4] if self.is_dreamt() => {
        return Some(self.of_kind(BlockKind::SeaLantern));
      }
      [6..=10, _, 14..=16] => return self.porch(cell),
      _ => {}
    }
    let sign = self.sign(x, z)?;
    let roof = roof_layer(x, z);
    let tiled = is_bath(x, z) || sign == '#';
    if y < HousePlan::LOW[1] || y > roof {
      return None;
    }
    Some(match y {
      -1 => self.rock(RockKind::SmoothQuartz),
      0 if sign == 'w' => self.of_kind(BlockKind::Water),
      0 if tiled => self.rock(RockKind::SmoothQuartz),
      0 => self.of_kind(BlockKind::Planks(WoodType::Oak)),
      1..=WALL_TOP => self.standing(sign, cell),
      _ if y == roof => self.roof(x, z),
      // The gables, and the room under the roof.
      _ if "#WVfDd".contains(sign) => self.wall(),
      _ => BlockStateId::AIR,
    })
  }

  /// The block of a cell between the floor and the top of the walls, where
  /// the drawing has `sign`.
  fn standing(&self, sign: char, [x, y, z]: [i32; 3]) -> BlockStateId {
    let at_end = |v: i32, last: i32| v == 0 || v == last;
    match (sign, y) {
      ('#', _) if at_end(x, LAST.0) && at_end(z, LAST.1) => {
        self.of_kind(BlockKind::StrippedLog(WoodType::DarkOak))
      }
      ('W', 2 | 3) | ('V', 1..=3) => self.of_kind(BlockKind::Glass),
      ('f', _) => self.with(BlockKind::Brazier, &[(PropertyKey::Lit, 1)]),
      ('d', 1) => self.door(DoubleBlockHalf::Lower),
      ('d', 2) => self.door(DoubleBlockHalf::Upper),
      ('D', 1 | 2) => BlockStateId::AIR,
      ('#' | 'W' | 'V' | 'd' | 'D', _) => self.wall(),
      ('B', 1 | 2) => self.of_kind(BlockKind::Bookshelf),
      ('h', 1) => {
        let chair = BlockKind::WoodStairs(WoodType::Spruce);
        self.facing(chair, self.back_of_chair(x, z))
      }
      ('T' | 'C' | 'n', 1) => self.with(
        BlockKind::WoodSlab(WoodType::Spruce),
        &[(PropertyKey::SlabType, SlabType::Top.index())],
      ),
      ('C', 2) => self.of_kind(BlockKind::Cake),
      ('l', 1) => self.of_kind(BlockKind::Fence(WoodType::Spruce)),
      ('n' | 'l', 2) => self.of_kind(BlockKind::Lantern),
      ('e', 1) => self.facing(BlockKind::Lectern, Direction::North),
      ('k', 1) => self.facing(BlockKind::Furnace, Direction::North),
      ('K', 1) => self.of_kind(BlockKind::CraftingTable),
      ('c', 1) => self.facing(BlockKind::Chest, Direction::North),
      ('g', 1) => self.facing(BlockKind::Chest, Direction::South),
      ('u', 1) => self.bed(BedPart::Foot),
      ('U', 1) => self.bed(BedPart::Head),
      ('p', 1) => self.of_kind(BlockKind::DecoratedPot),
      ('~', 1) => self.of_kind(BlockKind::Carpet(DyeColor::Red)),
      _ => BlockStateId::AIR,
    }
  }

  /// A cell of the porch before the door: its floor, a lantern on a fence
  /// at each of the two outer corners, and the air over it.
  fn porch(&self, [x, y, z]: [i32; 3]) -> Option<BlockStateId> {
    let post = (x == 6 || x == 10) && z == 16;
    match y {
      0 => Some(self.rock(RockKind::EndStoneBricks)),
      1 if post => Some(self.of_kind(BlockKind::Fence(WoodType::Spruce))),
      2 if post => Some(self.of_kind(BlockKind::Lantern)),
      1..=3 => Some(BlockStateId::AIR),
      _ => None,
    }
  }

  /// The roof over a column: glass over the bath, stairs at the eaves that
  /// rise to the ridge, planks between them.
  fn roof(&self, x: i32, z: i32) -> BlockStateId {
    let stairs = BlockKind::WoodStairs(WoodType::DarkOak);
    if is_bath(x, z) {
      self.of_kind(BlockKind::Glass)
    } else if z == 0 {
      self.facing(stairs, Direction::South)
    } else if z == LAST.1 {
      self.facing(stairs, Direction::North)
    } else {
      self.of_kind(BlockKind::Planks(WoodType::DarkOak))
    }
  }

  /// The boards of a wall.
  fn wall(&self) -> BlockStateId {
    self.of_kind(BlockKind::Planks(WoodType::Spruce))
  }

  /// One half of the bed, whose head lies in the east.
  fn bed(&self, part: BedPart) -> BlockStateId {
    let bed = self.facing(BlockKind::Bed(DyeColor::Red), Direction::East);
    let blocks = &self.content.blocks;
    blocks.with_value(bed, PropertyKey::BedPart, part.index())
  }

  /// One half of the door, shut, its panel flush with the outside.
  fn door(&self, half: DoubleBlockHalf) -> BlockStateId {
    let kind = BlockKind::WoodDoor(WoodType::Spruce);
    let blocks = &self.content.blocks;
    [
      (PropertyKey::DoubleBlockHalf, half.index()),
      (PropertyKey::Hinge, DoorHinge::Left.index()),
      (PropertyKey::Open, 0),
    ]
    .into_iter()
    .fold(self.facing(kind, Direction::North), |state, (key, v)| {
      blocks.with_value(state, key, v)
    })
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
  ///
  /// # Panics
  ///
  /// When `side` points up or down.
  fn facing(&self, kind: BlockKind, side: Direction) -> BlockStateId {
    let place = Direction::HORIZONTAL
      .iter()
      .position(|&d| d == side)
      .expect("the furniture of the house faces a side");
    self.with(kind, &[(PropertyKey::HorizontalFacing, place as u8)])
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::hash_map::Entry;
  use std::collections::{HashMap, HashSet, VecDeque};

  use haiku_content::StateFlags;

  use super::*;

  /// The highest top of a block that one walks through, in blocks: a
  /// carpet.
  const CARPET: f64 = 1.0 / 16.0;

  /// The house at the harbour.
  fn at_the_harbour() -> HousePlan<'static> {
    HousePlan::new(Content::get())
  }

  /// The house of the dream.
  fn dreamt() -> HousePlan<'static> {
    HousePlan::dreamt(Content::get())
  }

  /// Every cell of the box of `house`, with its block where it has one.
  fn cells(house: &HousePlan<'_>) -> HashMap<[i32; 3], BlockStateId> {
    let ([x0, y0, z0], [x1, y1, z1]) = (HousePlan::LOW, HousePlan::HIGH);
    let mut out = HashMap::new();
    for y in y0..=y1 {
      for z in z0..=z1 {
        for x in x0..=x1 {
          if let Some(state) = house.state([x, y, z]) {
            out.insert([x, y, z], state);
          }
        }
      }
    }
    out
  }

  /// The kind of the block in `cell` of `house`.
  fn kind_in(house: &HousePlan<'_>, cell: [i32; 3]) -> BlockKind {
    let state = house.state(cell).expect("a cell of the house");
    Content::get().blocks.kind_of(state)
  }

  /// The kind of the block in `cell` of the house at the harbour.
  fn kind(cell: [i32; 3]) -> BlockKind {
    kind_in(&at_the_harbour(), cell)
  }

  /// The side that the block in `cell` faces.
  fn side(cell: [i32; 3]) -> Direction {
    let c = Content::get();
    let state = HousePlan::new(c).state(cell).expect("a cell");
    let value = c
      .blocks
      .value(state, PropertyKey::HorizontalFacing)
      .expect("a block with a front");
    Direction::HORIZONTAL[usize::from(value)]
  }

  /// The highest layer of the collision of the block in `cell`, 0 for one
  /// without and where the house writes nothing.
  fn top(house: &HashMap<[i32; 3], BlockStateId>, cell: [i32; 3]) -> f64 {
    let blocks = &Content::get().blocks;
    let Some(&state) = house.get(&cell) else {
      return 0.0;
    };
    let shape = blocks.shape(blocks.info(state).collision);
    shape.iter().map(|part| part.max.y).fold(0.0, f64::max)
  }

  /// The steps to every place of `house` that one reaches on foot from the
  /// bedside, without a jump. The door counts as open.
  fn steps_from_the_bed(house: &HousePlan<'_>) -> HashMap<[i32; 3], u32> {
    let house = cells(house);
    let blocks = &Content::get().blocks;
    let free = |cell: [i32; 3]| {
      let door = house.get(&cell).is_some_and(|&state| {
        matches!(blocks.kind_of(state), BlockKind::WoodDoor(_))
      });
      door || top(&house, cell) <= CARPET
    };
    let stands = |[x, y, z]: [i32; 3]| {
      top(&house, [x, y - 1, z]) == 1.0
        && free([x, y, z])
        && free([x, y + 1, z])
    };
    let start = HousePlan::BEDSIDE;
    assert!(stands(start), "he rises on a floor");
    let mut steps = HashMap::from([(start, 0)]);
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      let [x, y, z] = at;
      let count = steps[&at] + 1;
      for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let next = [x + dx, y, z + dz];
        let below = [x + dx, y - 1, z + dz];
        let head = [x + dx, y + 1, z + dz];
        if !free(next) || !free(head) {
          continue;
        }
        let Some(to) = [next, below].into_iter().find(|&c| stands(c)) else {
          continue;
        };
        if let Entry::Vacant(place) = steps.entry(to) {
          place.insert(count);
          line.push_back(to);
        }
      }
    }
    steps
  }

  #[test]
  fn r604_every_place_of_the_house_is_reached_from_the_bed() {
    // The steps are those of section 17.2 of the design.
    let steps = steps_from_the_bed(&at_the_harbour());
    for (name, cell, want) in [
      ("the gear", [13, 1, 9], 3),
      ("the poem", [14, 1, 11], 4),
      ("the book of the bath", [12, 1, 11], 6),
      ("the bare lectern", [10, 1, 11], 8),
      ("the food", [5, 1, 11], 13),
      ("the fire", [1, 1, 4], 20),
      ("the rim of the bath", [13, 1, 4], 12),
      ("the water", [15, 0, 3], 15),
      ("the door", [8, 1, 13], 12),
      ("the path", [8, 1, 16], 15),
    ] {
      assert_eq!(steps.get(&cell), Some(&want), "{name}");
    }
  }

  /// Whether a ray in `house` from `eye` reaches the point `goal` in the
  /// cell `last`: `sees` of the program of the design.
  fn sees(
    house: &HousePlan<'_>,
    eye: [f64; 3],
    goal: [f64; 3],
    last: [i32; 3],
  ) -> bool {
    let blocks = &Content::get().blocks;
    let far = (0..3)
      .map(|a| (eye[a] - goal[a]).abs())
      .fold(0.0_f64, f64::max);
    let steps = 6 + (4.0 * far) as i32;
    for i in 1..=steps {
      let part = f64::from(i) / f64::from(steps);
      let cell = [0, 1, 2]
        .map(|a| (eye[a] + (goal[a] - eye[a]) * part).floor() as i32);
      if cell == last {
        return true;
      }
      let clear = house.state(cell).is_none_or(|state| {
        matches!(
          blocks.kind_of(state),
          BlockKind::Air
            | BlockKind::Glass
            | BlockKind::Carpet(_)
            | BlockKind::Bed(_)
        )
      });
      if !clear {
        return false;
      }
    }
    true
  }

  /// The eye of one who lies in the bed, and of one who stands beside it.
  const EYES: [(&str, [f64; 3]); 2] =
    [("pillow", [17.5, 1.9, 10.5]), ("bedside", [16.5, 2.62, 9.5])];

  /// Asserts that half of each stand of `house` at least is seen from the
  /// pillow and from the bedside.
  fn assert_the_stands_are_seen(house: &HousePlan<'_>) {
    for (name, eye) in EYES {
      for x in [14, 12, 10] {
        assert_eq!(kind_in(house, [x, 1, 12]), BlockKind::Lectern);
        let mut seen = 0;
        for a in [0.1, 0.5, 0.9] {
          for b in [0.1, 0.5, 0.9] {
            for depth in [0.02, 0.5] {
              let goal = [f64::from(x) + a, 1.0 + b, 12.0 + depth];
              seen += i32::from(sees(house, eye, goal, [x, 1, 12]));
            }
          }
        }
        assert!(seen >= 9, "{seen} of 18 points of {x} from the {name}");
      }
    }
  }

  #[test]
  fn r604_the_three_stands_are_seen_from_the_pillow_and_the_bedside() {
    assert_the_stands_are_seen(&at_the_harbour());
  }

  #[test]
  fn r604_the_house_holds_what_the_drawing_says() {
    for row in HOUSE {
      assert_eq!(row.len(), 19, "{row}");
    }
    let wool = DyeColor::Red;
    for (cell, want) in [
      ([16, 1, 10], BlockKind::Bed(wool)),
      (HousePlan::BED, BlockKind::Bed(wool)),
      (HousePlan::BEDSIDE, BlockKind::Air),
      (HousePlan::FOOD, BlockKind::Chest),
      ([13, 1, 8], BlockKind::Chest),
      (HousePlan::BARE, BlockKind::Lectern),
      ([0, 1, 4], BlockKind::Brazier),
      ([0, 9, 4], BlockKind::Rock(RockKind::Bricks)),
      ([4, 2, 9], BlockKind::Cake),
      ([4, 1, 3], BlockKind::Carpet(wool)),
      ([8, 2, 13], BlockKind::WoodDoor(WoodType::Spruce)),
      ([12, 1, 4], BlockKind::Air),
      ([12, 3, 4], BlockKind::Planks(WoodType::Spruce)),
      ([18, 2, 10], BlockKind::Glass),
      ([0, 3, 0], BlockKind::StrippedLog(WoodType::DarkOak)),
      ([15, 5, 3], BlockKind::Glass),
      ([3, 8, 7], BlockKind::Planks(WoodType::DarkOak)),
      ([3, 5, 0], BlockKind::WoodStairs(WoodType::DarkOak)),
      ([6, 2, 16], BlockKind::Lantern),
      ([8, 0, 14], BlockKind::Rock(RockKind::EndStoneBricks)),
    ] {
      assert_eq!(kind(cell), want, "{cell:?}");
    }
    let [low, high] = HousePlan::BATH;
    let mut water = 0;
    for (cell, state) in cells(&at_the_harbour()) {
      if Content::get().blocks.kind_of(state) == BlockKind::Water {
        assert!((0..3).all(|a| low[a] <= cell[a] && cell[a] <= high[a]));
        let [x, y, z] = cell;
        for under in [[x, y - 1, z], [13, y, z], [17, y, z]] {
          let tile = BlockKind::Rock(RockKind::SmoothQuartz);
          assert_eq!(kind(under), tile, "{under:?}");
        }
        water += 1;
      }
    }
    assert_eq!(water, 12, "3 by 4");
    // What has a front looks into the room.
    assert_eq!(side(HousePlan::BED), Direction::East);
    assert_eq!(side(HousePlan::FOOD), Direction::North);
    assert_eq!(side([13, 1, 8]), Direction::South);
    assert_eq!(side(HousePlan::BARE), Direction::North);
    assert_eq!(side([3, 1, 8]), Direction::North, "a chair at the table");
    assert_eq!(side([5, 1, 10]), Direction::South, "and one across it");
    assert_eq!(side([2, 1, 5]), Direction::East, "one before the fire");
    assert_eq!(side([9, 5, 13]), Direction::North, "the eaves");
  }

  /// The stocks of `house`, asserted to lie in a chest or a lectern each,
  /// and none of these to be without one.
  fn stocks_in(house: &HousePlan<'_>) -> HashSet<ShipStock> {
    let blocks = &Content::get().blocks;
    let mut stocks = HashSet::new();
    for (cell, state) in cells(house) {
      let keeps = matches!(
        blocks.kind_of(state),
        BlockKind::Chest | BlockKind::Lectern
      );
      let stock = house.stock(cell);
      assert_eq!(stock.is_some(), keeps, "{cell:?} holds {stock:?}");
      if let Some(stock) = stock {
        assert!(stocks.insert(stock), "{stock:?} lies in two places");
      }
    }
    assert_eq!(stocks.len(), 5);
    stocks
  }

  #[test]
  fn r604_every_chest_and_every_stand_of_the_house_has_its_own_stock() {
    let stocks = stocks_in(&at_the_harbour());
    assert!(stocks.contains(&ShipStock::HouseBathBook));
  }

  /// Asserts that `house` has no hole, that a fire and five lanterns light
  /// it, and that nothing in it burns a player.
  fn assert_shut_and_lit(house: &HousePlan<'_>) {
    let blocks = &Content::get().blocks;
    let house = cells(house);
    let shut = |cell: [i32; 3]| {
      let state = house[&cell];
      blocks.info(state).flags.contains(StateFlags::FULL_CUBE)
        || matches!(
          blocks.kind_of(state),
          BlockKind::Glass
            | BlockKind::WoodDoor(_)
            | BlockKind::WoodStairs(WoodType::DarkOak)
        )
    };
    // From the bedside through all that is no wall: never outside.
    let start = HousePlan::BEDSIDE;
    let mut seen = HashSet::from([start]);
    let mut line = VecDeque::from([start]);
    while let Some([x, y, z]) = line.pop_front() {
      assert!((0..=LAST.0).contains(&x) && (0..=LAST.1).contains(&z));
      for d in Direction::ALL {
        let (dx, dy, dz) = d.offset();
        let next = [x + dx, y + dy, z + dz];
        assert!(house.contains_key(&next), "a hole at {next:?}");
        if !shut(next) && seen.insert(next) {
          line.push_back(next);
        }
      }
    }
    assert!(seen.contains(&[15, 0, 3]), "the bath is a part of it");
    let count = |of: BlockKind| {
      house.values().filter(|&&s| blocks.kind_of(s) == of).count()
    };
    assert_eq!(count(BlockKind::Lantern), 5, "three and two on the porch");
    let fire = house[&[0, 1, 4]];
    assert_eq!(blocks.info(fire).emission, 15, "the fire is lit");
    for hot in [BlockKind::Campfire, BlockKind::Fire, BlockKind::Lava] {
      assert_eq!(count(hot), 0, "{hot:?}");
    }
  }

  #[test]
  fn r604_the_house_is_shut_and_lit_and_nothing_in_it_burns_a_player() {
    assert_shut_and_lit(&at_the_harbour());
  }

  #[test]
  fn r616_the_house_at_the_harbour_has_not_moved_by_one_block() {
    // The cells of the house as R604 built it, each as "x y z kind side;",
    // through the hash FNV-1a. It stands in the worlds of players, so a
    // change of this number is a change of their land.
    let blocks = &Content::get().blocks;
    let house = at_the_harbour();
    let ([x0, y0, z0], [x1, y1, z1]) = (HousePlan::LOW, HousePlan::HIGH);
    let (mut hash, mut count) = (0xCBF2_9CE4_8422_2325_u64, 0);
    for y in y0..=y1 {
      for z in z0..=z1 {
        for x in x0..=x1 {
          let Some(state) = house.state([x, y, z]) else {
            continue;
          };
          let kind = blocks.kind_of(state);
          let side = blocks.value(state, PropertyKey::HorizontalFacing);
          let text = format!("{x} {y} {z} {kind:?} {side:?};");
          for byte in text.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
          }
          count += 1;
        }
      }
    }
    assert_eq!(count, 2_230, "the cells that it writes");
    assert_eq!(hash, 0x4EE6_586C_3464_6F96, "{hash:#X}");
  }

  #[test]
  fn r616_the_house_of_the_dream_has_larger_windows_and_all_its_places() {
    let house = dreamt();
    let kind = |cell: [i32; 3]| kind_in(&house, cell);
    for row in DREAM_HOUSE {
      assert_eq!(row.len(), 19, "{row}");
    }
    let wall = BlockKind::Planks(WoodType::Spruce);
    // The windows: in the south, in the west, and toward the bath.
    for column in [[11, 13], [14, 13], [17, 13], [0, 7], [0, 11], [15, 7]] {
      let [x, z] = column;
      for y in 1..=3 {
        assert_eq!(kind([x, y, z]), BlockKind::Glass, "{x} {y} {z}");
      }
      assert_eq!(kind([x, 4, z]), wall, "over the window {x} {z}");
      let floor = BlockKind::Planks(WoodType::Oak);
      assert_eq!(kind([x, 0, z]), floor, "under the window {x} {z}");
    }
    assert_eq!(kind([15, 6, 7]), wall, "the gable over the bath");
    assert_eq!(kind([0, 7, 7]), wall, "the gable in the west");
    // The water is lit from below, here and not at the harbour.
    let tile = BlockKind::Rock(RockKind::SmoothQuartz);
    for cell in [[15, -1, 3], [15, -1, 4]] {
      assert_eq!(kind(cell), BlockKind::SeaLantern);
      assert_eq!(kind_in(&at_the_harbour(), cell), tile);
    }
    assert_eq!(kind([17, 2, 9]), BlockKind::Lantern, "the nightstand");
    assert_eq!(kind([9, 2, 12]), BlockKind::Lantern, "beside the door");
    assert_eq!(kind([4, 2, 8]), BlockKind::Cake);
    // Every cell with a name is what it is at the harbour.
    let [low, high] = HousePlan::BATH;
    for cell in [
      HousePlan::BED,
      HousePlan::BEDSIDE,
      HousePlan::FIRE,
      HousePlan::FOOD,
      HousePlan::GEAR,
      HousePlan::POEM,
      HousePlan::SECOND,
      HousePlan::BARE,
      low,
      high,
    ] {
      let here = house.state(cell);
      assert_eq!(here, at_the_harbour().state(cell), "{cell:?}");
    }
    let stocks = stocks_in(&house);
    assert!(stocks.contains(&ShipStock::AetherBook));
    assert!(!stocks.contains(&ShipStock::HouseBathBook));
    assert_shut_and_lit(&house);
  }

  #[test]
  fn r616_every_place_of_the_house_of_the_dream_is_reached_from_the_bed() {
    let steps = steps_from_the_bed(&dreamt());
    for (name, cell) in [
      ("the gear", [13, 1, 9]),
      ("the poem", [14, 1, 11]),
      ("the book of the dream", [12, 1, 11]),
      ("the bare lectern", [10, 1, 11]),
      ("the food", [5, 1, 11]),
      ("the fire", [1, 1, 4]),
      ("the water", [15, 0, 3]),
      ("the door", [8, 1, 13]),
      ("the path", [8, 1, 16]),
    ] {
      assert!(steps.contains_key(&cell), "no way to {name}");
    }
  }

  #[test]
  fn r616_the_stands_and_the_water_are_seen_as_the_eyes_open() {
    let house = dreamt();
    assert_the_stands_are_seen(&house);
    // The whole water of the bath, from beside the bed, through the pane.
    let [[x0, y0, z0], [x1, _, z1]] = HousePlan::BATH;
    let (_, bedside) = EYES[1];
    for z in z0..=z1 {
      for x in x0..=x1 {
        for a in [0.1, 0.5, 0.9] {
          for b in [0.1, 0.5, 0.9] {
            let goal = [f64::from(x) + a, 1.0, f64::from(z) + b];
            let seen = sees(&house, bedside, goal, [x, y0, z]);
            assert!(seen, "the water at {goal:?}");
          }
        }
      }
    }
  }
}
