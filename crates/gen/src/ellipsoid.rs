//! Ellipsoid: one ball of carved space in block coordinates (Spec 2.9.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Margin, in blocks, added to each side of the bounding box (R368).
///
/// The box is taken a block wider than the radii, so the rounding of a
/// block centre never drops a cell that `contains` keeps.
const BOUNDS_MARGIN: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An ellipsoid of carved space, centred in block coordinates.
///
/// A block at (x, y, z) is inside when the centre of that block lies
/// within the radii of `centre`, and its scaled vertical offset is above
/// `floor`. A floor makes the lower part of a cave round and flat (Spec
/// 2.9.2, L779, floor level). Negative infinity means no floor, as the
/// spec gives none for ravines [L781].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ellipsoid {
  /// The centre, in block coordinates.
  centre: [f64; 3],
  /// The horizontal radius, in blocks, along x and z.
  horizontal: f64,
  /// The vertical radius, in blocks, along y.
  vertical: f64,
  /// The scaled vertical offset at or below which a block is kept.
  floor: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Ellipsoid {
  /// An ellipsoid at `centre` with the given radii and floor.
  ///
  /// # Panics
  ///
  /// When either radius is not positive, which would divide by zero.
  pub(crate) fn new(
    centre: [f64; 3],
    horizontal: f64,
    vertical: f64,
    floor: f64,
  ) -> Ellipsoid {
    assert!(
      horizontal > 0.0 && vertical > 0.0,
      "an ellipsoid needs positive radii, got {horizontal} and {vertical}"
    );
    Ellipsoid {
      centre,
      horizontal,
      vertical,
      floor,
    }
  }

  /// Whether the block at (`x`, `y`, `z`) lies inside the ellipsoid.
  pub(crate) fn contains(&self, x: i32, y: i32, z: i32) -> bool {
    let dx = (f64::from(x) + 0.5 - self.centre[0]) / self.horizontal;
    let dy = (f64::from(y) + 0.5 - self.centre[1]) / self.vertical;
    let dz = (f64::from(z) + 0.5 - self.centre[2]) / self.horizontal;
    dy > self.floor && dx * dx + dy * dy + dz * dz < 1.0
  }

  /// The lowest and highest block coordinates that may lie inside.
  ///
  /// Both corners are included. The box is wider than the ellipsoid by
  /// `BOUNDS_MARGIN`, so every block for which `contains` holds is in it.
  pub(crate) fn bounds(&self) -> ([i32; 3], [i32; 3]) {
    let reach = [self.horizontal, self.vertical, self.horizontal];
    let lo = std::array::from_fn(|a| {
      (self.centre[a] - reach[a] - BOUNDS_MARGIN).floor() as i32
    });
    let hi = std::array::from_fn(|a| {
      (self.centre[a] + reach[a] + BOUNDS_MARGIN).floor() as i32
    });
    (lo, hi)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::Ellipsoid;

  #[test]
  fn r368_the_centre_block_is_inside() {
    let e = Ellipsoid::new([0.5, 0.5, 0.5], 2.0, 2.0, f64::NEG_INFINITY);
    assert!(e.contains(0, 0, 0));
  }

  #[test]
  fn r368_a_floor_keeps_the_bottom_of_the_ellipsoid() {
    let e = Ellipsoid::new([0.5, 0.5, 0.5], 3.0, 3.0, 0.0);
    assert!(!e.contains(0, -2, 0), "the block under the floor was carved");
    assert!(e.contains(0, 2, 0), "the block above the floor was kept out");
  }

  #[test]
  fn r368_the_bounds_hold_every_inside_block() {
    let e = Ellipsoid::new([3.2, -7.9, 11.4], 2.5, 4.0, -0.5);
    let (lo, hi) = e.bounds();
    for y in -20..=10 {
      for z in -5..=25 {
        for x in -5..=15 {
          if e.contains(x, y, z) {
            let inside = (0..3).all(|a| {
              let v = [x, y, z][a];
              lo[a] <= v && v <= hi[a]
            });
            assert!(inside, "block ({x}, {y}, {z}) lies outside the box");
          }
        }
      }
    }
  }

  #[test]
  #[should_panic(expected = "positive radii")]
  fn r368_a_zero_radius_is_refused() {
    Ellipsoid::new([0.0; 3], 0.0, 1.0, 0.0);
  }
}
