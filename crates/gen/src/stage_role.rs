//! StageRole: what a cell of the stage is (docs/dragon_design.md, 5; R643).
//!
//! The plan of the towers and of the island is drawn in roles, and
//! `stage_paint.rs` says which block each of them is.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The roles of the cells of the stage (APPROX, R643). The names are those
/// of the program in section 19 of the design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum StageRole {
  /// Room that is kept free.
  Air,
  /// A bale of cloth.
  Bale,
  /// A barrel.
  Barrel,
  /// A beam from west to east.
  BeamX,
  /// The stone of the exit.
  Bedrock,
  /// The foot of a bed.
  Blanket,
  /// The pale stone of floors and walls.
  Bricks,
  /// The thin glass under a crystal, and nowhere else.
  Brittle,
  /// Candles that burn.
  Candle,
  /// A chair, which looks at the table or the book beside it.
  Chair,
  /// A chest.
  Chest,
  /// The trunk of a chorus tree.
  Chorus,
  /// White cloth.
  Cloth,
  /// The coloured cloth under the gate to the harbour.
  ClothMark,
  /// A crate.
  Crate,
  /// Obsidian that has gone out, or was burnt by a blast.
  Crying,
  /// The dark stone of the Fork.
  Dark,
  /// The edges of the Fork.
  DarkEdge,
  /// The rock of the island, and the beds of the Garden.
  EndStone,
  /// The flower on a chorus tree, or one that stands alone in its bed.
  Flower,
  /// The soft lamp in the floors of the Garden.
  Froglight,
  /// A window.
  Glass,
  /// A lamp that nobody can break.
  Lamp,
  /// A lectern.
  Lectern,
  /// The wood of corners, floors and mast in the Stack.
  Log,
  /// The floor on which a crystal lands, and that of the arrival.
  Obsidian,
  /// A post.
  Pillar,
  /// The head of a bed.
  Pillow,
  /// The boards of a house.
  Plank,
  /// A gate.
  Portal,
  /// A flower pot.
  Pot,
  /// The violet stone of ledges, bands and bridges.
  Purpur,
  /// A pale rail.
  Rail,
  /// A dark rail.
  RailDark,
  /// An End Rod that stands upright.
  Rod,
  /// A rug.
  Rug,
  /// Books.
  Shelf,
  /// A stove.
  Stove,
  /// A table.
  Table,
  /// A step that climbs that way.
  Up(Direction),
  /// A dark step that climbs that way.
  UpDark(Direction),
  /// The great windows of the Fork.
  Violet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StageRole {
  /// What stands in a cell of a drawn room with this sign, from the floor
  /// up: the signs of the program that its rooms use (APPROX, R643).
  ///
  /// # Panics
  ///
  /// When no room of the design has such a sign.
  pub(crate) fn of_sign(sign: char) -> &'static [StageRole] {
    match sign {
      '.' => &[],
      'T' => &[StageRole::Table],
      't' => &[StageRole::Table, StageRole::Candle],
      'h' => &[StageRole::Chair],
      'U' => &[StageRole::Pillow],
      'u' => &[StageRole::Blanket],
      'B' => &[StageRole::Shelf, StageRole::Shelf, StageRole::Shelf],
      'c' => &[StageRole::Chest],
      'b' => &[StageRole::Barrel],
      'p' => &[StageRole::Pot],
      'q' => &[StageRole::Crate],
      'y' => &[StageRole::Bale],
      'e' => &[StageRole::Lectern],
      'k' => &[StageRole::Stove],
      'z' => &[StageRole::Rug],
      '*' => &[StageRole::Rod],
      _ => panic!("no room of the stage has the sign {sign:?}"),
    }
  }

  /// This role in a tower that is turned by `quarters` clockwise as seen
  /// from above: a step climbs another way then.
  ///
  /// # Panics
  ///
  /// When a step climbs up or down, which no flight does.
  pub(crate) fn turned(self, quarters: i32) -> StageRole {
    let turn = |climb: Direction| {
      (0..quarters.rem_euclid(4)).fold(climb, |way, _| way.rotate_cw())
    };
    match self {
      StageRole::Up(climb) => StageRole::Up(turn(climb)),
      StageRole::UpDark(climb) => StageRole::UpDark(turn(climb)),
      other => other,
    }
  }

  /// Whether the block of this role fills its cell. A new role has to say
  /// so here: rails join by it, and the walk of the tests goes by it.
  pub(crate) fn is_cube(self) -> bool {
    match self {
      StageRole::Bale
      | StageRole::Barrel
      | StageRole::BeamX
      | StageRole::Bedrock
      | StageRole::Bricks
      | StageRole::Brittle
      | StageRole::Cloth
      | StageRole::ClothMark
      | StageRole::Crate
      | StageRole::Crying
      | StageRole::Dark
      | StageRole::DarkEdge
      | StageRole::EndStone
      | StageRole::Froglight
      | StageRole::Glass
      | StageRole::Lamp
      | StageRole::Log
      | StageRole::Obsidian
      | StageRole::Pillar
      | StageRole::Plank
      | StageRole::Purpur
      | StageRole::Shelf
      | StageRole::Stove
      | StageRole::Violet => true,
      StageRole::Air
      | StageRole::Blanket
      | StageRole::Candle
      | StageRole::Chair
      | StageRole::Chest
      | StageRole::Chorus
      | StageRole::Flower
      | StageRole::Lectern
      | StageRole::Pillow
      | StageRole::Portal
      | StageRole::Pot
      | StageRole::Rail
      | StageRole::RailDark
      | StageRole::Rod
      | StageRole::Rug
      | StageRole::Table
      | StageRole::Up(_)
      | StageRole::UpDark(_) => false,
    }
  }

  /// Whether one stands and walks in a cell of this role: there is nothing
  /// in it, or only what lies flat.
  pub(crate) fn is_open(self) -> bool {
    matches!(self, StageRole::Air | StageRole::Portal | StageRole::Rug)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r643_a_step_turns_with_its_tower() {
    let step = StageRole::Up(Direction::North);
    assert_eq!(step.turned(0), step);
    assert_eq!(step.turned(1), StageRole::Up(Direction::East));
    let dark = StageRole::UpDark(Direction::East);
    assert_eq!(dark.turned(2), StageRole::UpDark(Direction::West));
    assert_eq!(dark.turned(-1), StageRole::UpDark(Direction::North));
    assert_eq!(StageRole::BeamX.turned(2), StageRole::BeamX);
  }

  #[test]
  #[should_panic(expected = "no room of the stage")]
  fn r643_a_sign_that_no_room_has_is_refused() {
    StageRole::of_sign('?');
  }
}
