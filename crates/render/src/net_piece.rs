//! NetPiece: a box of a model that hangs on a joint, with its net
//! (docs/dragon_design.md, 6.1; R641).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Placement, Vec3};

use crate::dragon_net::{DragonNet, Rect};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The box of a net, or a part of it, where it hangs in the land. One unit
/// of the net is one unit of the joint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NetPiece {
  /// What it hangs on.
  joint: Placement,
  /// Its net.
  net: DragonNet,
  /// The corner of least x, y and z of the part, as a point of the box.
  low: [u32; 3],
  /// The corner opposite to `low`.
  high: [u32; 3],
  /// The place of the corner 0 of the box from the joint: to its left, up
  /// and ahead.
  base: Vec3,
  /// Whether the box runs to the right from `base`, which turns its picture
  /// over: so the two of a pair are each other's mirror image.
  mirrored: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NetPiece {
  /// The whole box of `net` with its corner of least x, y and z at the
  /// point `base` of `joint`.
  pub(crate) fn whole(
    joint: &Placement,
    net: DragonNet,
    base: [f64; 3],
  ) -> NetPiece {
    let [left, up, ahead] = base;
    NetPiece {
      joint: *joint,
      net,
      low: [0; 3],
      high: net.size(),
      base: Vec3::new(left, up, ahead),
      mirrored: false,
    }
  }

  /// The part of this box from `low` to `high`, two points of the box. It
  /// stays where it was in the box.
  pub(crate) fn part(self, low: [u32; 3], high: [u32; 3]) -> NetPiece {
    NetPiece { low, high, ..self }
  }

  /// The piece for the left side that this one is for the right side: the
  /// same box on the other side of the middle of its joint, turned over.
  pub(crate) fn mirrored(self) -> NetPiece {
    let base = Vec3::new(-self.base.x, self.base.y, self.base.z);
    NetPiece {
      base,
      mirrored: true,
      ..self
    }
  }

  /// The place in the land of the point `p` of the box.
  fn at(&self, p: [u32; 3]) -> Vec3 {
    let [x, y, z] = p.map(f64::from);
    let x = if self.mirrored { -x } else { x };
    self.joint.at(self.base + Vec3::new(x, y, z))
  }

  /// The six sides of the piece, each with its corners in the land and its
  /// texels, in the order of `DragonNet::cut`.
  ///
  /// # Panics
  ///
  /// When the part leaves its box.
  pub(crate) fn sides(&self) -> [([Vec3; 4], Rect); 6] {
    let sides = self.net.cut(self.low, self.high);
    sides.map(|(corners, rect)| (corners.map(|p| self.at(p)), rect))
  }

  /// The middle of the piece.
  pub(crate) fn middle(&self) -> Vec3 {
    (self.at(self.low) + self.at(self.high)) * 0.5
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A box 12 wide, 4 high and 16 deep.
  const FLAT: DragonNet = DragonNet::new((176, 65), [12, 4, 16]);

  /// One that is 56 wide.
  const LONG: DragonNet = DragonNet::new((112, 88), [56, 8, 8]);

  /// A joint at (10, 20, 30) that looks south, with units of half a block.
  fn joint() -> Placement {
    let south = Vec3::new(0.0, 0.0, 1.0);
    Placement::facing(Vec3::new(10.0, 20.0, 30.0), south, 0.0, 0.5)
  }

  #[test]
  fn r641_a_piece_hangs_where_its_base_says() {
    let jaw = NetPiece::whole(&joint(), FLAT, [-6.0, -4.0, 0.0]);
    assert_eq!(jaw.middle(), Vec3::new(10.0, 19.0, 34.0));
    let [front, back, ..] = jaw.sides();
    // Seen from before her, her right side is on the left.
    assert_eq!(front.0[0], Vec3::new(7.0, 20.0, 38.0));
    assert_eq!(front.0[2], Vec3::new(13.0, 18.0, 38.0));
    assert_eq!(back.0[0], Vec3::new(13.0, 20.0, 30.0));
    let half = jaw.part([0, 0, 8], [6, 4, 16]);
    assert_eq!(half.middle(), Vec3::new(8.5, 19.0, 36.0));
  }

  #[test]
  fn r641_a_mirrored_piece_shows_the_same_texels_turned_over() {
    let right = NetPiece::whole(&joint(), LONG, [-56.0, -4.0, -4.0]);
    let left = right.mirrored();
    let turned = |p: Vec3| Vec3::new(20.0 - p.x, p.y, p.z);
    for (a, b) in right.sides().iter().zip(left.sides()) {
      assert_eq!(a.0.map(turned), b.0);
      assert_eq!(a.1, b.1);
    }
    assert_eq!(left.middle(), Vec3::new(24.0, 20.0, 30.0));
  }
}
