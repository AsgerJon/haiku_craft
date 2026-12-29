//! TallyGroup: which parts of a gate before the challenge rooms move
//! together (docs/challenge_gates_design.md, 4 and 5; R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The parts of a gate that move as one. `tally_pose` tells where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TallyGroup {
  /// The frame and all that never moves.
  Still,
  /// The door of gate 1.
  Door,
  /// The plank of gate 1 and the drawbar of gate 2.
  Bar,
  /// The left leaf of gates 2 and 3.
  Left,
  /// The right leaf of gates 2 and 3.
  Right,
  /// The small wheel in the left leaf of gate 3.
  SmallLeft,
  /// The small wheel in the right leaf of gate 3.
  SmallRight,
  /// The great wheel in the left leaf of gate 3.
  WheelLeft,
  /// The great wheel in the right leaf of gate 3.
  WheelRight,
  /// The middle sword of gate 3.
  Bolt,
  /// The two panels at the sides of gate 4.
  Side,
  /// The two panels in the middle of gate 4.
  Mid,
  /// The half of gate 5 over the cut.
  High,
  /// The half of gate 5 under the cut.
  Low,
  /// The pupil of the eye over gate 5.
  Pupil,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyGroup {
  /// The group that the files of the art call `name`, or None when there is
  /// none of that name.
  pub(crate) fn named(name: &str) -> Option<TallyGroup> {
    let group = match name {
      "still" => TallyGroup::Still,
      "door" => TallyGroup::Door,
      "bar" => TallyGroup::Bar,
      "left" => TallyGroup::Left,
      "right" => TallyGroup::Right,
      "small_l" => TallyGroup::SmallLeft,
      "small_r" => TallyGroup::SmallRight,
      "wheel_l" => TallyGroup::WheelLeft,
      "wheel_r" => TallyGroup::WheelRight,
      "bolt" => TallyGroup::Bolt,
      "side" => TallyGroup::Side,
      "mid" => TallyGroup::Mid,
      "high" => TallyGroup::High,
      "low" => TallyGroup::Low,
      "pupil" => TallyGroup::Pupil,
      _ => return None,
    };
    Some(group)
  }

  /// Whether the group turns in the plane of the wall as it goes aside.
  pub(crate) fn is_wheel(self) -> bool {
    matches!(
      self,
      TallyGroup::SmallLeft
        | TallyGroup::SmallRight
        | TallyGroup::WheelLeft
        | TallyGroup::WheelRight
    )
  }

  /// Whether the group goes into the stone or the floor beside the opening
  /// of gate `level`, and is not drawn any further in there.
  pub(crate) fn slides(self, level: u8) -> bool {
    match level {
      2 => self == TallyGroup::Bar,
      3..=5 => !matches!(self, TallyGroup::Still | TallyGroup::Pupil),
      _ => false,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_the_door_and_the_leaves_that_swing_do_not_go_into_the_wall() {
    assert!(!TallyGroup::Door.slides(1) && !TallyGroup::Bar.slides(1));
    assert!(!TallyGroup::Left.slides(2) && TallyGroup::Bar.slides(2));
    assert!(TallyGroup::Left.slides(3) && TallyGroup::Bolt.slides(3));
    assert!(TallyGroup::Mid.slides(4) && TallyGroup::High.slides(5));
    for level in 1..=5 {
      assert!(!TallyGroup::Still.slides(level), "the frame of {level}");
    }
    assert_eq!(TallyGroup::named("wheel_r"), Some(TallyGroup::WheelRight));
    assert_eq!(TallyGroup::named("lid"), None);
  }
}
