//! DyeColor: the 16 dye colours (Spec 4.4.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the 16 dye colours, in the order of Spec 4.4.9 (L1700).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DyeColor {
  /// White.
  White,
  /// Orange.
  Orange,
  /// Magenta.
  Magenta,
  /// Light Blue.
  LightBlue,
  /// Yellow.
  Yellow,
  /// Lime.
  Lime,
  /// Pink.
  Pink,
  /// Gray.
  Gray,
  /// Light Gray.
  LightGray,
  /// Cyan.
  Cyan,
  /// Purple.
  Purple,
  /// Blue.
  Blue,
  /// Brown.
  Brown,
  /// Green.
  Green,
  /// Red.
  Red,
  /// Black.
  Black,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DyeColor {
  /// Every member in declaration order.
  pub const ALL: [DyeColor; 16] = [
    DyeColor::White,
    DyeColor::Orange,
    DyeColor::Magenta,
    DyeColor::LightBlue,
    DyeColor::Yellow,
    DyeColor::Lime,
    DyeColor::Pink,
    DyeColor::Gray,
    DyeColor::LightGray,
    DyeColor::Cyan,
    DyeColor::Purple,
    DyeColor::Blue,
    DyeColor::Brown,
    DyeColor::Green,
    DyeColor::Red,
    DyeColor::Black,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      DyeColor::White => "white",
      DyeColor::Orange => "orange",
      DyeColor::Magenta => "magenta",
      DyeColor::LightBlue => "light_blue",
      DyeColor::Yellow => "yellow",
      DyeColor::Lime => "lime",
      DyeColor::Pink => "pink",
      DyeColor::Gray => "gray",
      DyeColor::LightGray => "light_gray",
      DyeColor::Cyan => "cyan",
      DyeColor::Purple => "purple",
      DyeColor::Blue => "blue",
      DyeColor::Brown => "brown",
      DyeColor::Green => "green",
      DyeColor::Red => "red",
      DyeColor::Black => "black",
    }
  }

  /// The name of the colour as the player reads it, "Light Blue" (R652).
  pub fn display_name(self) -> &'static str {
    match self {
      DyeColor::White => "White",
      DyeColor::Orange => "Orange",
      DyeColor::Magenta => "Magenta",
      DyeColor::LightBlue => "Light Blue",
      DyeColor::Yellow => "Yellow",
      DyeColor::Lime => "Lime",
      DyeColor::Pink => "Pink",
      DyeColor::Gray => "Gray",
      DyeColor::LightGray => "Light Gray",
      DyeColor::Cyan => "Cyan",
      DyeColor::Purple => "Purple",
      DyeColor::Blue => "Blue",
      DyeColor::Brown => "Brown",
      DyeColor::Green => "Green",
      DyeColor::Red => "Red",
      DyeColor::Black => "Black",
    }
  }

  /// The diffuse colour of the dye, which dyeing an item mixes (elytra
  /// spec, "Dye diffuse colours"; R565). It is not the colour of a dyed
  /// block, which the renderer keeps for itself.
  pub fn diffuse(self) -> Rgb {
    match self {
      DyeColor::White => Rgb::from_hex(0xF9FFFE),
      DyeColor::Orange => Rgb::from_hex(0xF9801D),
      DyeColor::Magenta => Rgb::from_hex(0xC74EBD),
      DyeColor::LightBlue => Rgb::from_hex(0x3AB3DA),
      DyeColor::Yellow => Rgb::from_hex(0xFED83D),
      DyeColor::Lime => Rgb::from_hex(0x80C71F),
      DyeColor::Pink => Rgb::from_hex(0xF38BAA),
      DyeColor::Gray => Rgb::from_hex(0x474F52),
      DyeColor::LightGray => Rgb::from_hex(0x9D9D97),
      DyeColor::Cyan => Rgb::from_hex(0x169C9C),
      DyeColor::Purple => Rgb::from_hex(0x8932B8),
      DyeColor::Blue => Rgb::from_hex(0x3C44AA),
      DyeColor::Brown => Rgb::from_hex(0x835432),
      DyeColor::Green => Rgb::from_hex(0x5E7C16),
      DyeColor::Red => Rgb::from_hex(0xB02E26),
      DyeColor::Black => Rgb::from_hex(0x1D1D21),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn r565_the_16_diffuse_colours_follow_the_table() {
    let table = [
      (DyeColor::White, 0xF9FFFE),
      (DyeColor::Orange, 0xF9801D),
      (DyeColor::Magenta, 0xC74EBD),
      (DyeColor::LightBlue, 0x3AB3DA),
      (DyeColor::Yellow, 0xFED83D),
      (DyeColor::Lime, 0x80C71F),
      (DyeColor::Pink, 0xF38BAA),
      (DyeColor::Red, 0xB02E26),
      (DyeColor::Gray, 0x474F52),
      (DyeColor::LightGray, 0x9D9D97),
      (DyeColor::Cyan, 0x169C9C),
      (DyeColor::Purple, 0x8932B8),
      (DyeColor::Blue, 0x3C44AA),
      (DyeColor::Brown, 0x835432),
      (DyeColor::Green, 0x5E7C16),
      (DyeColor::Black, 0x1D1D21),
    ];
    assert_eq!(table.len(), DyeColor::ALL.len(), "one row per dye");
    for (dye, hex) in table {
      assert_eq!(dye.diffuse().to_u32(), hex, "{dye:?}");
    }
    let listed: HashSet<DyeColor> =
      table.iter().map(|&(dye, _)| dye).collect();
    assert_eq!(listed.len(), 16, "the table names each dye once");
  }

  #[test]
  fn r565_a_diffuse_colour_splits_into_its_channels() {
    let red = DyeColor::Red.diffuse();
    assert_eq!((red.r, red.g, red.b), (176, 46, 38));
    let white = DyeColor::White.diffuse();
    assert_eq!((white.r, white.g, white.b), (249, 255, 254));
  }
}
