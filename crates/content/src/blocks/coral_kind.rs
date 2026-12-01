//! CoralKind: the five coral types of Spec 4.4.14 (L1753).
//!
//! Each type has a live and a dead form of the block (R208), the plant,
//! the fan, and the wall fan (R376). The type names are the spec's own
//! (Tube, Brain, Bubble, Fire, Horn).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the five coral types, in the order of Spec 4.4.14 (L1753).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoralKind {
  /// Tube coral.
  Tube,
  /// Brain coral.
  Brain,
  /// Bubble coral.
  Bubble,
  /// Fire coral.
  Fire,
  /// Horn coral.
  Horn,
}

impl CoralKind {
  /// Every member in declaration order.
  pub const ALL: [CoralKind; 5] = [
    CoralKind::Tube,
    CoralKind::Brain,
    CoralKind::Bubble,
    CoralKind::Fire,
    CoralKind::Horn,
  ];
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::CoralKind;

  #[test]
  fn r376_the_five_coral_types_are_listed_once_in_spec_order() {
    let names: Vec<CoralKind> = CoralKind::ALL.to_vec();
    assert_eq!(
      names,
      vec![
        CoralKind::Tube,
        CoralKind::Brain,
        CoralKind::Bubble,
        CoralKind::Fire,
        CoralKind::Horn,
      ],
      "L1753"
    );
  }
}
