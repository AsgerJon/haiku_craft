//! SkinRegion: where the texels of one body part sit on the skin (R162).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The regions of the six boxes of the player model, in the order
/// `entity_model` builds them: right leg, left leg, body, right arm, left
/// arm, head (R162). Each entry is the base layer and the outer layer
/// that is drawn over it, with the size of the box in texels.
pub(crate) const PLAYER_SKIN_REGIONS: [SkinRegion; 6] = [
  SkinRegion {
    base: (0, 16),
    outer: (0, 32),
    size: [4, 12, 4],
  },
  SkinRegion {
    base: (16, 48),
    outer: (0, 48),
    size: [4, 12, 4],
  },
  SkinRegion {
    base: (16, 16),
    outer: (16, 32),
    size: [8, 12, 4],
  },
  SkinRegion {
    base: (40, 16),
    outer: (40, 32),
    size: [4, 12, 4],
  },
  SkinRegion {
    base: (32, 48),
    outer: (48, 48),
    size: [4, 12, 4],
  },
  SkinRegion {
    base: (0, 0),
    outer: (32, 0),
    size: [8, 8, 8],
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where one box of the player model is on the skin (R162).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SkinRegion {
  /// The top-left texel of the base layer.
  pub(crate) base: (u32, u32),
  /// The top-left texel of the outer layer drawn over the base.
  pub(crate) outer: (u32, u32),
  /// The width, height, and depth of the box in texels.
  pub(crate) size: [u32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::skin::SKIN_SIDE;

  #[test]
  fn every_region_lies_on_the_skin() {
    for region in PLAYER_SKIN_REGIONS {
      let [w, h, d] = region.size;
      for (u, v) in [region.base, region.outer] {
        assert!(
          u + 2 * d + 2 * w <= SKIN_SIDE,
          "{region:?} is off the skin"
        );
        assert!(v + d + h <= SKIN_SIDE, "{region:?} is off the skin");
      }
    }
  }
}
