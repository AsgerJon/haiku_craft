//! FlatPreset: the kinds of superflat world, as data (R665).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, RockKind};

use crate::flat_layer::FlatLayer;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The layers of Classic Flat, from the bottom up (the playtest report of
/// 2026-12-28, issue 13).
const CLASSIC_LAYERS: [FlatLayer; 3] = [
  layer(BlockKind::Bedrock, 1),
  layer(BlockKind::Dirt, 2),
  layer(BlockKind::GrassBlock, 1),
];

/// The layers of Redstone Ready, from the bottom up (the playtest report of
/// 2026-12-28, issue 13).
const REDSTONE_LAYERS: [FlatLayer; 3] = [
  layer(BlockKind::Bedrock, 1),
  layer(BlockKind::Rock(RockKind::Stone), 3),
  layer(BlockKind::Rock(RockKind::Sandstone), 116),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One kind of superflat world: the same stack of layers in every column,
/// and one biome (the playtest report of 2026-12-28, issue 13; R665).
///
/// The generator reads nothing else, so a new preset is a new row in `ALL`
/// with a code of its own. The level keeps only the code. So the layers of
/// a preset that worlds were made with never change, or new land would not
/// fit the old.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlatPreset {
  /// The stored code, 1 or more: 0 is the normal world.
  code: u8,
  /// The name on the Create New World screen.
  pub name: &'static str,
  /// The biome of every column.
  pub biome: Biome,
  /// The layers from the bottom of the world up.
  pub layers: &'static [FlatLayer],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FlatPreset {
  /// Grass over dirt in the plains, the preset that is chosen first.
  pub const CLASSIC: FlatPreset = FlatPreset {
    code: 1,
    name: "Classic Flat",
    biome: Biome::Plains,
    layers: &CLASSIC_LAYERS,
  };

  /// A deep floor of sandstone to build on.
  ///
  /// APPROX: the report names no biome. The desert is ours, since its rock
  /// is sandstone and no rain falls on what is built there.
  pub const REDSTONE_READY: FlatPreset = FlatPreset {
    code: 2,
    name: "Redstone Ready",
    biome: Biome::Desert,
    layers: &REDSTONE_LAYERS,
  };

  /// Every preset, in the order of the Create New World screen.
  pub const ALL: [FlatPreset; 2] =
    [FlatPreset::CLASSIC, FlatPreset::REDSTONE_READY];

  /// The stored code.
  pub fn code(self) -> u8 {
    self.code
  }

  /// The preset stored as `code`, or `None`.
  pub fn from_code(code: u8) -> Option<FlatPreset> {
    FlatPreset::ALL.into_iter().find(|p| p.code == code)
  }

  /// The preset after this one on the screen; the first follows the last.
  ///
  /// # Panics
  ///
  /// When this preset is not one of `ALL`.
  pub fn next(self) -> FlatPreset {
    let at = FlatPreset::ALL
      .iter()
      .position(|p| p.code == self.code)
      .expect("every preset is in the list");
    FlatPreset::ALL[(at + 1) % FlatPreset::ALL.len()]
  }

  /// How many blocks thick all layers are together.
  pub fn thickness(self) -> i32 {
    self.layers.iter().map(|l| l.thickness).sum()
  }
}

/// A layer of `thickness` blocks of `block`.
const fn layer(block: BlockKind, thickness: i32) -> FlatLayer {
  FlatLayer { block, thickness }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::DimensionHeights;

  #[test]
  fn r665_the_layers_are_those_of_the_report() {
    let rows = |p: FlatPreset| -> Vec<(BlockKind, i32)> {
      p.layers.iter().map(|l| (l.block, l.thickness)).collect()
    };
    assert_eq!(
      rows(FlatPreset::CLASSIC),
      [
        (BlockKind::Bedrock, 1),
        (BlockKind::Dirt, 2),
        (BlockKind::GrassBlock, 1),
      ]
    );
    assert_eq!(FlatPreset::CLASSIC.biome, Biome::Plains);
    assert_eq!(
      rows(FlatPreset::REDSTONE_READY),
      [
        (BlockKind::Bedrock, 1),
        (BlockKind::Rock(RockKind::Stone), 3),
        (BlockKind::Rock(RockKind::Sandstone), 116),
      ]
    );
  }

  #[test]
  fn r665_a_player_stands_where_the_report_says() {
    // The feet are in the first block over the layers, which start at the
    // bottom of the world, Y -64.
    let feet =
      |p: FlatPreset| DimensionHeights::OVERWORLD.min_y + p.thickness();
    assert_eq!(feet(FlatPreset::CLASSIC), -60);
    assert_eq!(feet(FlatPreset::REDSTONE_READY), 56);
  }

  #[test]
  fn r665_every_preset_fits_the_world_and_has_its_own_code() {
    for (i, p) in FlatPreset::ALL.into_iter().enumerate() {
      assert!(p.layers.iter().all(|l| l.thickness > 0), "{}", p.name);
      assert!(p.thickness() < DimensionHeights::OVERWORLD.height);
      assert_ne!(p.code(), 0, "0 is the normal world");
      assert_eq!(FlatPreset::from_code(p.code()), Some(p));
      let after = FlatPreset::ALL[(i + 1) % FlatPreset::ALL.len()];
      assert_eq!(p.next(), after);
    }
    assert_eq!(FlatPreset::from_code(0), None);
  }
}
