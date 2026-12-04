//! SkinPlace: where one picture lies in the skin sheet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place of one picture in the skin sheet of the GPU (lag stage 16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SkinPlace {
  /// The picture.
  pub(crate) key: SkinKey,
  /// The column and the row of the picture's first texel in the sheet.
  pub(crate) origin: (u32, u32),
  /// The width and the height of the picture in texels.
  pub(crate) size: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkinPlace {
  /// Whether the texel rectangle `rect` (column, row, width, height) of
  /// the picture lies inside it.
  pub(crate) fn holds(&self, rect: (u32, u32, u32, u32)) -> bool {
    let (tu, tv, tw, th) = rect;
    tu + tw <= self.size.0 && tv + th <= self.size.1
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A 64 by 32 picture at (128, 16) in the sheet.
  fn place() -> SkinPlace {
    SkinPlace {
      key: SkinKey::Player,
      origin: (128, 16),
      size: (64, 32),
    }
  }

  #[test]
  fn a_rectangle_inside_the_picture_is_held() {
    assert!(place().holds((0, 0, 64, 32)));
    assert!(place().holds((60, 28, 4, 4)));
  }

  #[test]
  fn a_rectangle_past_an_edge_is_not_held() {
    assert!(!place().holds((61, 0, 4, 4)));
    assert!(!place().holds((0, 29, 4, 4)));
  }
}
