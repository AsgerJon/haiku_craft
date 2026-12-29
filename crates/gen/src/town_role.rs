//! TownRole: what a cell of the town round the harbour is, before it gets a
//! block (docs/dragon_design.md, 5, 9 and 19; R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The part that a cell of the town plays: one variant for each block name
/// of the program of the design that the harbour uses. `TownPaint` turns a
/// role into a block state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TownRole {
  /// Air that the plan writes: the room in a house, the low quay.
  Air,
  /// A bale of light grey wool.
  Bale,
  /// A barrel.
  Barrel,
  /// The iron bars round the walk of the lighthouse.
  Bars,
  /// A pillar that lies from west to east.
  BeamX,
  /// A pillar that lies from north to south.
  BeamZ,
  /// The frame of the gate that leads home.
  Bedrock,
  /// The bell at the south quay.
  Bell,
  /// The foot of a bunk.
  Blanket,
  /// A wall, a floor or a worn pavement of End Stone Bricks.
  Bricks,
  /// Three lit candles, on a table or on a stone.
  Candle,
  /// The candle of the twelfth stone, which waits.
  CandleDead,
  /// A light grey carpet.
  Carpet,
  /// A chain.
  Chain,
  /// A chair or a bench.
  Chair,
  /// A chest.
  Chest,
  /// The stem of a chorus tree of the orchard.
  Chorus,
  /// The white of the cloth on which one lands.
  Cloth,
  /// The rings of the cloth.
  ClothMark,
  /// A crate.
  Crate,
  /// End Stone: the ground, and the bed of a chorus tree.
  EndStone,
  /// The flower of a chorus tree, or a young one.
  Flower,
  /// A window, or the room of the light.
  Glass,
  /// A Ship Lamp, which waits for the death of the dragon.
  Lamp,
  /// A lantern on a post.
  Lantern,
  /// The lectern with the log.
  Lectern,
  /// A log: a floor of them, a keel, a rib.
  Log,
  /// A loom of the cloth loft.
  Loom,
  /// The counterweight of a crane, and the floor of the old gate.
  Obsidian,
  /// An upright pillar.
  Pillar,
  /// The head of a bunk.
  Pillow,
  /// A plank of a boat or of the ship that nobody finished.
  Plank,
  /// A cell of a gate.
  Portal,
  /// A flower pot.
  Pot,
  /// A wall, a post or a band of purpur.
  Purpur,
  /// A low wall, as a rail and as the post of a lantern.
  Rail,
  /// An End Rod, upright.
  Rod,
  /// The dark roof of a house.
  Roof,
  /// A purple carpet.
  Rug,
  /// A bookshelf.
  Shelf,
  /// A stove.
  Stove,
  /// A table.
  Table,
  /// A step that rises toward the east.
  UpE,
  /// A step that rises toward the north.
  UpN,
  /// A step that rises toward the south.
  UpS,
  /// A step that rises toward the west.
  UpW,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TownRole {
  /// Whether the block fills its cell, or carries what stands on it: `FULL`
  /// of the program.
  pub(crate) fn is_full(self) -> bool {
    matches!(
      self,
      TownRole::Bale
        | TownRole::Barrel
        | TownRole::BeamX
        | TownRole::BeamZ
        | TownRole::Bedrock
        | TownRole::Bricks
        | TownRole::Cloth
        | TownRole::ClothMark
        | TownRole::Crate
        | TownRole::EndStone
        | TownRole::Glass
        | TownRole::Lamp
        | TownRole::Log
        | TownRole::Loom
        | TownRole::Obsidian
        | TownRole::Pillar
        | TownRole::Plank
        | TownRole::Purpur
        | TownRole::Roof
        | TownRole::Shelf
        | TownRole::Stove
        | TownRole::Table
    )
  }

  /// Whether a body passes through the cell: `FREE` of the program.
  pub(crate) fn is_open(self) -> bool {
    matches!(
      self,
      TownRole::Air
        | TownRole::Candle
        | TownRole::CandleDead
        | TownRole::Carpet
        | TownRole::Portal
        | TownRole::Rug
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
