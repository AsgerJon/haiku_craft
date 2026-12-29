//! Turn: how a piece of a model is turned against the one before it
//! (docs/dragon_design.md, 14.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Three angles in radians, applied in this order: the yaw, then the pitch
/// about the axis that the yaw has turned, then the roll. The default turns
/// nothing. Left and right are those of the model.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
  /// Toward its left.
  pub yaw: f64,
  /// Nose down.
  pub pitch: f64,
  /// Left side up.
  pub roll: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Turn {
  /// A turn of nothing but the pitch.
  pub const fn nod(pitch: f64) -> Turn {
    Turn {
      yaw: 0.0,
      pitch,
      roll: 0.0,
    }
  }

  /// This turn `share` of the way to `to`, angle by angle.
  pub fn mix(self, to: Turn, share: f64) -> Turn {
    let part = |a: f64, b: f64| a + (b - a) * share;
    Turn {
      yaw: part(self.yaw, to.yaw),
      pitch: part(self.pitch, to.pitch),
      roll: part(self.roll, to.roll),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::Turn;

  #[test]
  fn r640_turns_are_mixed_angle_by_angle() {
    let to = Turn {
      yaw: 1.0,
      pitch: -2.0,
      roll: 0.5,
    };
    let from = Turn::nod(2.0);
    assert_eq!(from.mix(to, 0.0), from);
    assert_eq!(from.mix(to, 1.0), to);
    let half = Turn {
      yaw: 0.5,
      pitch: 0.0,
      roll: 0.25,
    };
    assert_eq!(from.mix(to, 0.5), half);
  }
}
