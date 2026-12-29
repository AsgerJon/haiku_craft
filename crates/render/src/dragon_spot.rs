//! DragonSpot: one crossing of a net on the dragon, as its maker gives it
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::dragon_hang::DragonHang;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One crossing of a net (`DragonMesh::sheet`), or one place on the middle
/// line of a rod (`DragonMesh::rod`). `DragonMesh` works out of it what else
/// a `DragonPoint` has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DragonSpot {
  /// Where it is in the rest pose, in the coordinates of `hang`.
  pub(crate) rest: Vec3,
  /// Where it is when the slot of the net has moved it all the way, or None
  /// for a net that nothing moves.
  pub(crate) moved: Option<Vec3>,
  /// What it hangs on.
  pub(crate) hang: DragonHang,
  /// The two measures of its skin. A rod makes them itself.
  pub(crate) uv: (f64, f64),
  /// Its colour, each channel from 0 to 1.
  pub(crate) rgb: Vec3,
  /// `DragonPoint::extra`.
  pub(crate) extra: f64,
  /// `DragonPoint::far`.
  pub(crate) far: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonSpot {
  /// The spot at `rest` on `hang`, `far` from her heart, in the colour
  /// `rgb`, that nothing moves and that has nothing more.
  pub(crate) fn new(
    rest: Vec3,
    hang: DragonHang,
    far: f64,
    rgb: Vec3,
  ) -> DragonSpot {
    DragonSpot {
      rest,
      moved: None,
      hang,
      uv: (0.0, 0.0),
      rgb,
      extra: 0.0,
      far,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
