//! StepKind: how a body gets from one place to the next (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::stand::Stand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest difference in height that a body walks up or down without a
/// jump or a fall, in pixels: the step height of 0.6 is 9.6.
pub(crate) const STEP_PX: i32 = 9;

/// The highest rise of a step, in pixels. A jump clears 1.25 blocks, so
/// 1.125 is within it. APPROX: the way finding of the game is out of the
/// villager document's scope; its section 16.2 says that a villager climbs
/// one cell.
pub(crate) const RISE_PX: i32 = 18;

/// The highest rise out of deep water, in pixels: onto a bank level with
/// the top of the water's cell, or a pixel over it.
pub(crate) const SWIM_RISE_PX: i32 = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The kinds of steps between two places in neighbour columns, or in one
/// column on a ladder (villager document, 16.1; R577).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StepKind {
  /// Level, or up or down so little that no jump is needed.
  Walk,
  /// Up one cell, with a jump.
  Up,
  /// Down one cell, an ordinary step (16.2, rule 1).
  Down,
  /// Down more than a jump comes back up.
  Drop,
  /// Through deep water, into it or out of it.
  Swim,
  /// Along a ladder, onto it or off it.
  Climb,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StepKind {
  /// The kind of the step from `from` to `to`, by their heights alone. A
  /// step into water that lies so low that nobody climbs out of it is a
  /// `Drop`, and one from or to a rung of a ladder a `Climb`.
  pub(crate) fn between(from: Stand, to: Stand) -> StepKind {
    if from.clings || to.clings {
      return StepKind::Climb;
    }
    let rise = to.floor - from.floor;
    let back = if to.afloat { SWIM_RISE_PX } else { RISE_PX };
    if rise < -back {
      StepKind::Drop
    } else if from.afloat || to.afloat {
      StepKind::Swim
    } else if rise > STEP_PX {
      StepKind::Up
    } else if rise < -STEP_PX {
      StepKind::Down
    } else {
      StepKind::Walk
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::BlockPos;

  #[test]
  fn r577_the_kind_of_a_step_follows_from_the_heights() {
    // Villager document 16.2: a drop of 1 cell is an ordinary step, one of
    // 2 or 3 cells is a one-way step.
    let from = Stand::ground(0, 1_024, 0);
    let kind = |rise: i32| {
      StepKind::between(from, Stand::ground(1, 1_024 + rise, 0))
    };
    let cases = [
      (18, StepKind::Up),
      (10, StepKind::Up),
      (9, StepKind::Walk),
      (0, StepKind::Walk),
      (-9, StepKind::Walk),
      (-10, StepKind::Down),
      (-18, StepKind::Down),
      (-19, StepKind::Drop),
      (-48, StepKind::Drop),
    ];
    for (rise, want) in cases {
      assert_eq!(kind(rise), want, "{rise} pixels");
    }
    // The surface in the cell under the floor is 8 pixels lower. From the
    // cell under that one nobody comes back.
    let near = Stand::afloat(BlockPos::new(1, 63, 0));
    let deep = Stand::afloat(BlockPos::new(1, 62, 0));
    assert_eq!(StepKind::between(from, near), StepKind::Swim);
    assert_eq!(StepKind::between(near, from), StepKind::Swim);
    assert_eq!(StepKind::between(from, deep), StepKind::Drop);
  }
}
