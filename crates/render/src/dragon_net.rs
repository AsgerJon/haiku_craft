//! DragonNet: where a box of a model lies in a picture of the story of the
//! dragon (docs/dragon_design.md, 6.1 and 20; R641).
//!
//! In these pictures the rows of an under side run from back to front,
//! unlike those of a skin (`skin_faces.rs`). The crystals and the figures of
//! the Endermen are laid out so. She herself has had no box and no picture
//! since R649.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A rectangle of a sheet: its first column and row, its width and height.
pub(crate) type Rect = (u32, u32, u32, u32);

/// One side of a part of a box: the corners where the texels have their top
/// left, top right, bottom right and bottom left, as points of the box whose
/// corner of least x, y and z is 0, and the texels.
pub(crate) type Side = ([[u32; 3]; 4], Rect);

/// The net of a box in a sheet, all in units of the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DragonNet {
  /// The first column and the first row.
  corner: (u32, u32),
  /// The width of the box, to the left of the creature, its height, and its
  /// depth, ahead of the creature.
  size: [u32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonNet {
  /// The net of a box of `size` that begins at column and row `corner`.
  pub(crate) const fn new(
    corner: (u32, u32),
    size: [u32; 3],
  ) -> DragonNet {
    DragonNet { corner, size }
  }

  /// The width, the height and the depth of the box.
  pub(crate) const fn size(self) -> [u32; 3] {
    self.size
  }

  /// The six sides of the part of the box from the point `low` to the point
  /// `high`: the front, the back, the side of the least x, that of the
  /// greatest, the top and the under side.
  ///
  /// # Panics
  ///
  /// When the part is empty or leaves the box.
  pub(crate) fn cut(self, low: [u32; 3], high: [u32; 3]) -> [Side; 6] {
    let ([w, h, d], (u, v)) = (self.size, self.corner);
    let ([x0, y0, z0], [x1, y1, z1]) = (low, high);
    let whole = x1 <= w && y1 <= h && z1 <= d;
    assert!(
      whole && x0 < x1 && y0 < y1 && z0 < z1,
      "{low:?} to {high:?} is no part of a box of {w} by {h} by {d}"
    );
    let (wide, tall, deep) = (x1 - x0, y1 - y0, z1 - z0);
    let row = v + d + h - y1;
    [
      (
        [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1]],
        (u + d + x0, row, wide, tall),
      ),
      (
        [[x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0]],
        (u + 2 * d + 2 * w - x1, row, wide, tall),
      ),
      (
        [[x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [x0, y0, z0]],
        (u + z0, row, deep, tall),
      ),
      (
        [[x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1]],
        (u + 2 * d + w - z1, row, deep, tall),
      ),
      (
        [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
        (u + d + x0, v + z0, wide, deep),
      ),
      (
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        (u + d + w + x0, v + z0, wide, deep),
      ),
    ]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A box 24 wide, 24 high and 64 deep.
  const DEEP: DragonNet = DragonNet::new((0, 0), [24, 24, 64]);

  /// A box 12 wide, 4 high and 16 deep.
  const FLAT: DragonNet = DragonNet::new((176, 65), [12, 4, 16]);

  /// The texel corner at the point `p` of the side numbered `side`, as
  /// `spot` of the program in section 20 of the design has it.
  fn spot(net: DragonNet, side: usize, p: [u32; 3]) -> (u32, u32) {
    let ([w, h, d], (u, v), [x, y, z]) = (net.size, net.corner, p);
    match side {
      0 => (u + d + x, v + d + h - y),
      1 => (u + 2 * d + 2 * w - x, v + d + h - y),
      2 => (u + z, v + d + h - y),
      3 => (u + 2 * d + w - z, v + d + h - y),
      4 => (u + d + x, v + z),
      _ => (u + d + w + x, v + z),
    }
  }

  #[test]
  fn r641_a_part_of_a_box_has_the_texels_that_the_program_prints() {
    let sides = DEEP.cut([3, 5, 44], [21, 16, 64]);
    let rects: Vec<Rect> = sides.iter().map(|(_, rect)| *rect).collect();
    let want = [
      (67, 72, 18, 11),
      (155, 72, 18, 11),
      (44, 72, 20, 11),
      (88, 72, 20, 11),
      (67, 44, 18, 20),
      (91, 44, 18, 20),
    ];
    assert_eq!(rects, want);
    let [w, h, d] = FLAT.size();
    let jaw = FLAT.cut([0; 3], [w, h, d]);
    assert_eq!(jaw[0].1, (192, 81, 12, 4));
    assert_eq!(jaw[1].1, (220, 81, 12, 4));
    assert_eq!(jaw[5].1, (204, 65, 12, 16));
  }

  #[test]
  fn r641_every_corner_lies_where_its_texel_does() {
    let parts = [([3, 5, 44], [21, 16, 64]), ([0, 0, 0], [24, 24, 44])];
    for (low, high) in parts {
      let sides = DEEP.cut(low, high);
      for (side, (corners, rect)) in sides.into_iter().enumerate() {
        let (u, v, wide, tall) = rect;
        let texels =
          [(u, v), (u + wide, v), (u + wide, v + tall), (u, v + tall)];
        let spots = corners.map(|p| spot(DEEP, side, p));
        assert_eq!(spots, texels, "side {side}");
      }
    }
  }

  #[test]
  #[should_panic(expected = "is no part of a box of 12 by 4 by 16")]
  fn r641_a_part_that_leaves_its_box_is_refused() {
    FLAT.cut([0, 0, 0], [12, 5, 16]);
  }
}
