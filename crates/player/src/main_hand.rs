//! MainHand: the side of the screen where the first-person arm and the
//! held item are drawn (R211, Skin menu).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The hand the player holds items in (R211, Skin menu).
///
/// The off-hand slot in the HUD is always on the opposite side of the
/// main hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MainHand {
  /// The arm and held item are drawn on the right. This is the default,
  /// so options.txt without a main_hand line keeps the right hand.
  #[default]
  Right,
  /// The arm and held item are drawn on the left, using the skin's left
  /// arm.
  Left,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MainHand {
  /// The lowercase name written to options.txt as `main_hand=`.
  pub fn name(self) -> &'static str {
    match self {
      MainHand::Right => "right",
      MainHand::Left => "left",
    }
  }

  /// The hand whose lowercase name is `text`, or `None`.
  ///
  /// Matching is exact, so a capitalised name such as "Right" is
  /// rejected.
  pub fn parse(text: &str) -> Option<MainHand> {
    match text {
      "right" => Some(MainHand::Right),
      "left" => Some(MainHand::Left),
      _ => None,
    }
  }

  /// The other side: the side of the off hand when `self` is the main
  /// hand's (R216).
  pub fn opposite(self) -> MainHand {
    match self {
      MainHand::Right => MainHand::Left,
      MainHand::Left => MainHand::Right,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::MainHand;

  /// Own choice (R211): every name parses back to its hand.
  #[test]
  fn name_round_trips_through_parse() {
    for hand in [MainHand::Right, MainHand::Left] {
      assert_eq!(MainHand::parse(hand.name()), Some(hand));
    }
  }

  /// Own choice (R211): parsing is case sensitive.
  #[test]
  fn capitalised_right_is_rejected() {
    assert_eq!(MainHand::parse("Right"), None);
  }

  /// R216: the off hand is drawn on the side opposite the main hand.
  #[test]
  fn r216_the_opposite_of_each_side_is_the_other() {
    assert_eq!(MainHand::Right.opposite(), MainHand::Left);
    assert_eq!(MainHand::Left.opposite(), MainHand::Right);
  }
}
