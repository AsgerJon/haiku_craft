//! UiRect: a rectangle in canvas units (12.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A rectangle in canvas units with its origin at the top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiRect {
  /// Left edge in canvas units.
  pub x: i32,
  /// Top edge in canvas units.
  pub y: i32,
  /// Width in canvas units.
  pub w: i32,
  /// Height in canvas units.
  pub h: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UiRect {
  /// A rectangle from its top left corner and its size.
  pub const fn new(x: i32, y: i32, w: i32, h: i32) -> UiRect {
    UiRect { x, y, w, h }
  }

  /// Whether the point `(x, y)` lies inside the rectangle.
  ///
  /// The left and top edges count as inside; the right and bottom
  /// edges do not. Arithmetic is done in 64 bits, so no edge overflows.
  pub fn contains(&self, x: i32, y: i32) -> bool {
    let (x, y) = (i64::from(x), i64::from(y));
    x >= i64::from(self.x)
      && y >= i64::from(self.y)
      && x < i64::from(self.x) + i64::from(self.w)
      && y < i64::from(self.y) + i64::from(self.h)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contains_includes_left_and_top_edges_only() {
    let rect = UiRect::new(10, 20, 4, 3);
    assert!(rect.contains(10, 20));
    assert!(rect.contains(13, 22));
    assert!(!rect.contains(14, 20));
    assert!(!rect.contains(10, 23));
    assert!(!rect.contains(9, 20));
    assert!(!rect.contains(10, 19));
  }

  #[test]
  fn contains_handles_extreme_coordinates() {
    let rect = UiRect::new(i32::MAX - 1, 0, 5, 5);
    assert!(rect.contains(i32::MAX, 0));
    assert!(!rect.contains(i32::MIN, 0));
    let empty = UiRect::new(0, 0, 0, 0);
    assert!(!empty.contains(0, 0));
  }
}
