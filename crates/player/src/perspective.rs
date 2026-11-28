//! Perspective: first or third person (Spec 12.12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the camera sits relative to the player (Spec 12.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Perspective {
  /// The camera at the player's eyes.
  FirstPerson,
  /// The camera 4 blocks behind the player.
  ThirdPersonBack,
  /// The camera 4 blocks in front, looking back at the player.
  ThirdPersonFront,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Perspective {
  /// The next perspective in the F5 cycle (L5916).
  ///
  /// The cycle is first person, third person back, third person front,
  /// then first person again.
  pub fn next(self) -> Perspective {
    match self {
      Perspective::FirstPerson => Perspective::ThirdPersonBack,
      Perspective::ThirdPersonBack => Perspective::ThirdPersonFront,
      Perspective::ThirdPersonFront => Perspective::FirstPerson,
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
  fn spec_12_12_perspective_cycles_back_to_first_person() {
    let first = Perspective::FirstPerson;
    let back = first.next();
    assert_eq!(back, Perspective::ThirdPersonBack);
    let front = back.next();
    assert_eq!(front, Perspective::ThirdPersonFront);
    assert_eq!(front.next(), Perspective::FirstPerson);
  }
}
