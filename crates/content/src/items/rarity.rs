//! Rarity: the tooltip colour rank of an item (Spec 6.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Common: white (L2371); the shade is our own (R21).
const COMMON: Rgb = Rgb::from_hex(0xFFFFFF);

/// Uncommon: yellow (L2371); the shade is our own (R21).
const UNCOMMON: Rgb = Rgb::from_hex(0xFFE14D);

/// Rare: aqua (L2371); the shade is our own (R21).
const RARE: Rgb = Rgb::from_hex(0x4DE1FF);

/// Epic: light purple (L2371); the shade is our own (R21).
const EPIC: Rgb = Rgb::from_hex(0xE14DFF);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rank that colours an item's name; no gameplay effect (L2371).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
  /// White.
  Common,
  /// Yellow.
  Uncommon,
  /// Aqua.
  Rare,
  /// Light purple.
  Epic,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rarity {
  /// The name colour (APPROX shades, R21).
  pub fn color(self) -> Rgb {
    match self {
      Rarity::Common => COMMON,
      Rarity::Uncommon => UNCOMMON,
      Rarity::Rare => RARE,
      Rarity::Epic => EPIC,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
