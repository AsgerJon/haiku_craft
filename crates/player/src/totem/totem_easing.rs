//! TotemEasing: the shape of the way from one keyframe to the next
//! (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The shape of the way that arrives at a keyframe (the README,
/// "Keyframes", the field `easing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TotemEasing {
  /// At one speed.
  #[default]
  Linear,
  /// Slow at the start.
  EaseIn,
  /// Slow at the end.
  EaseOut,
  /// Slow at the start and at the end.
  EaseInOut,
  /// Not at all until the keyframe, and then at once.
  Step,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemEasing {
  /// Every easing, in declaration order.
  pub const ALL: [TotemEasing; 5] = [
    TotemEasing::Linear,
    TotemEasing::EaseIn,
    TotemEasing::EaseOut,
    TotemEasing::EaseInOut,
    TotemEasing::Step,
  ];

  /// The word for this easing in the file of an animation.
  pub fn name(self) -> &'static str {
    match self {
      TotemEasing::Linear => "linear",
      TotemEasing::EaseIn => "ease_in",
      TotemEasing::EaseOut => "ease_out",
      TotemEasing::EaseInOut => "ease_in_out",
      TotemEasing::Step => "step",
    }
  }

  /// The easing whose word is `name`, or `None`.
  pub fn from_name(name: &str) -> Option<TotemEasing> {
    TotemEasing::ALL.into_iter().find(|e| e.name() == name)
  }

  /// The share of the way that is done after the share `part` of the
  /// time, both from 0 to 1.
  ///
  /// APPROX: the README gives the names and no curves. The square of the
  /// time, its mirror image, and the smooth step are ours.
  pub fn apply(self, part: f32) -> f32 {
    let p = part.clamp(0.0, 1.0);
    match self {
      TotemEasing::Linear => p,
      TotemEasing::EaseIn => p * p,
      TotemEasing::EaseOut => p * (2.0 - p),
      TotemEasing::EaseInOut => p * p * (3.0 - 2.0 * p),
      TotemEasing::Step if p < 1.0 => 0.0,
      TotemEasing::Step => 1.0,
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
  fn r580_the_words_of_the_easings_round_trip() {
    for easing in TotemEasing::ALL {
      assert_eq!(TotemEasing::from_name(easing.name()), Some(easing));
    }
    assert_eq!(TotemEasing::from_name("bounce"), None);
  }

  #[test]
  fn r580_every_easing_goes_from_nothing_to_the_whole() {
    for easing in TotemEasing::ALL {
      assert_eq!(easing.apply(0.0), 0.0, "{easing:?}");
      assert_eq!(easing.apply(1.0), 1.0, "{easing:?}");
    }
    assert_eq!(TotemEasing::Linear.apply(0.25), 0.25);
    assert_eq!(TotemEasing::EaseIn.apply(0.5), 0.25);
    assert_eq!(TotemEasing::EaseOut.apply(0.5), 0.75);
    assert_eq!(TotemEasing::EaseInOut.apply(0.5), 0.5);
    assert_eq!(TotemEasing::Step.apply(0.99), 0.0);
  }
}
