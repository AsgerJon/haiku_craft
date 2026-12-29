//! TallySide: the way that a face of a gate before the challenge rooms looks
//! (R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A side of a part of a gate, as one sees the art who is about to go into
/// the arena. Its x goes to his right, its y down and its z towards him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TallySide {
  /// Towards him.
  Front,
  /// Towards the arena.
  Back,
  /// To his left.
  Left,
  /// To his right.
  Right,
  /// Up.
  Up,
  /// Down.
  Down,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallySide {
  /// The four sides on which a part has an edge wherever its texels end.
  pub(crate) const EDGES: [TallySide; 4] = [
    TallySide::Left,
    TallySide::Right,
    TallySide::Up,
    TallySide::Down,
  ];

  /// The axis along which the side looks, 0 for x, 1 for y and 2 for z, and
  /// 1 when it looks towards the larger coordinate, or -1.
  pub(crate) fn way(self) -> (usize, f64) {
    match self {
      TallySide::Front => (2, 1.0),
      TallySide::Back => (2, -1.0),
      TallySide::Left => (0, -1.0),
      TallySide::Right => (0, 1.0),
      TallySide::Up => (1, -1.0),
      TallySide::Down => (1, 1.0),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
