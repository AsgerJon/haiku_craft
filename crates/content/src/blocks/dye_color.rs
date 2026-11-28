//! DyeColor: the 16 dye colours (Spec 4.4.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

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
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
