//! BannerLayer: one pattern in one dye (6.10.1, L2740; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BannerPattern, DyeColor};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One layer of a banner or a shield: a pattern laid over all that is under
/// it, in the colour of one dye (L2740).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BannerLayer {
  /// What is laid over the cloth.
  pub pattern: BannerPattern,
  /// The colour of it.
  pub dye: DyeColor,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BannerLayer {
  /// The layer in the words of a tooltip: its colour and its pattern, as
  /// "Red Chevron" (L2393; the words are our own, R652).
  pub fn describe(self) -> String {
    let (dye, pattern) = (self.dye, self.pattern);
    format!("{} {}", dye.display_name(), pattern.display_name())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r652_a_layer_is_called_by_its_colour_and_its_pattern() {
    let layer = |pattern, dye| BannerLayer { pattern, dye }.describe();
    let red = layer(BannerPattern::Chevron, DyeColor::Red);
    assert_eq!(red, "Red Chevron");
    let blue = layer(BannerPattern::PaleDexter, DyeColor::LightBlue);
    assert_eq!(blue, "Light Blue Pale Dexter");
  }
}
