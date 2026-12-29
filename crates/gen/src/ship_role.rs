//! ShipRole: what a cell of the great End ship is, before it gets a block
//! (docs/end_ship_design.md, 12.4 and 19; R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The part that a cell of the ship plays: one variant for each block name
/// of the program of the design, in the order of those names.
///
/// `ShipPaint` turns a role into a block state. The order counts: the check
/// of the port gives each role the letter of its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ShipRole {
  /// Air that the plan writes, where land might reach in.
  Air,
  /// The body of the Heart.
  Amethyst,
  /// A bale of light grey wool, or a coil of rope on deck.
  Bale,
  /// A barrel with a stock.
  Barrel,
  /// The iron bars before the wall over the loom.
  Bars,
  /// A pillar that lies along the ship.
  BeamX,
  /// A pillar that lies across the ship: yards and arch.
  BeamZ,
  /// The black sea of the map in the floor.
  Black,
  /// The foot of a bunk, in the ship's colour.
  Blanket,
  /// One of the two fires beside the hatch.
  BrazierOn,
  /// A floor or a band of End Stone Bricks.
  Bricks,
  /// Three lit candles on a table.
  CandleOn,
  /// A chair or a bench.
  Chair,
  /// A chest with a stock.
  Chest,
  /// The stem of a chorus tree of the garden.
  Chorus,
  /// The flower of a chorus tree, or a young one.
  ChorusFlower,
  /// A crate, or the side of a boat on its chocks.
  Crate,
  /// A raised floor, one block high.
  Dais,
  /// One half of a wooden door, off the way.
  Door,
  /// An End Rod, the only common light while she sleeps.
  EndRod,
  /// An island of the map, or the bed of a chorus tree.
  EndStone,
  /// The white of the figurehead and of the folded wings.
  Feather,
  /// The glimmer inside the Heart.
  Froglight,
  /// A window or a glass floor.
  Glass,
  /// The golden point of the map, and the head of the bow.
  Gold,
  /// The helm of the bridge.
  Helm,
  /// One half of the iron door of the master's cabin.
  IronDoor,
  /// A Ship Lamp, which the awakening lights.
  Lamp,
  /// The lectern of the master's cabin.
  Lectern,
  /// The Wing Loom.
  Loom,
  /// The keel, a band of the hull, the foot of the Heart.
  Obsidian,
  /// An upright pillar: masts, ribs and posts.
  Pillar,
  /// The head of a bunk.
  Pillow,
  /// The board between folded cloths.
  Plank,
  /// A pot.
  Pot,
  /// The hull and the walls.
  Purpur,
  /// A low wall round an opening in a floor.
  Rail,
  /// A light blue rug.
  Rug,
  /// The carpet along the way, in the ship's colour.
  Runner,
  /// The first row of a furled sail, right under its yard.
  Sail,
  /// A bookshelf, or a board of the galley and the mess.
  Shelf,
  /// A stove of the galley.
  Smoker,
  /// A step of a flight from deck to deck.
  Stair,
  /// A single step that rises toward the bow.
  StairE,
  /// A single step that rises toward the stern.
  StairW,
  /// A table.
  Table,
  /// The glass round the glimmer of the Heart.
  VioletGlass,
  /// A cell of a gate of the castle, shut and dull while she sleeps (R632).
  WingGate,
  /// The hook from which the great wings hang.
  WingMount,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShipRole {
  /// Every role in its order, so that `ALL[role as usize]` is the role.
  pub(crate) const ALL: [ShipRole; 49] = [
    ShipRole::Air,
    ShipRole::Amethyst,
    ShipRole::Bale,
    ShipRole::Barrel,
    ShipRole::Bars,
    ShipRole::BeamX,
    ShipRole::BeamZ,
    ShipRole::Black,
    ShipRole::Blanket,
    ShipRole::BrazierOn,
    ShipRole::Bricks,
    ShipRole::CandleOn,
    ShipRole::Chair,
    ShipRole::Chest,
    ShipRole::Chorus,
    ShipRole::ChorusFlower,
    ShipRole::Crate,
    ShipRole::Dais,
    ShipRole::Door,
    ShipRole::EndRod,
    ShipRole::EndStone,
    ShipRole::Feather,
    ShipRole::Froglight,
    ShipRole::Glass,
    ShipRole::Gold,
    ShipRole::Helm,
    ShipRole::IronDoor,
    ShipRole::Lamp,
    ShipRole::Lectern,
    ShipRole::Loom,
    ShipRole::Obsidian,
    ShipRole::Pillar,
    ShipRole::Pillow,
    ShipRole::Plank,
    ShipRole::Pot,
    ShipRole::Purpur,
    ShipRole::Rail,
    ShipRole::Rug,
    ShipRole::Runner,
    ShipRole::Sail,
    ShipRole::Shelf,
    ShipRole::Smoker,
    ShipRole::Stair,
    ShipRole::StairE,
    ShipRole::StairW,
    ShipRole::Table,
    ShipRole::VioletGlass,
    ShipRole::WingGate,
    ShipRole::WingMount,
  ];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r600_the_list_of_roles_follows_the_order_of_the_variants() {
    for (i, role) in ShipRole::ALL.into_iter().enumerate() {
      assert_eq!(role as usize, i, "{role:?}");
    }
  }
}
