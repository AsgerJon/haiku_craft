//! DefenderUnit: one kind of defender a fight may field (R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ItemKind, MobKind};
use haiku_items::EquipmentSlot;
use haiku_mobs::{Defender, DefenderSpec};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A template of a defender: its kind, its own health figure where the
/// roster's is not enough, and the exact gear it wears (stronghold design
/// 9.2, 11.2; R534).
///
/// The templates of all five levels are in `FightTable`, the one file to
/// replace when more creature kinds exist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenderUnit {
  /// The creature kind.
  pub kind: MobKind,
  /// Its own health, or `None` for the roster's.
  pub health: Option<f32>,
  /// What it holds and wears. A skeleton lists its bow.
  pub gear: &'static [(EquipmentSlot, ItemKind)],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DefenderUnit {
  /// The spec that summons this unit as a defender with the mark `tag`.
  pub fn spec(&self, tag: Defender) -> DefenderSpec {
    DefenderSpec {
      kind: self.kind,
      tag,
      max_health: self.health,
      gear: self.gear.to_vec(),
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
  fn r534_a_unit_makes_a_spec_with_its_own_numbers_and_gear() {
    static GEAR: [(EquipmentSlot, ItemKind); 1] =
      [(EquipmentSlot::Mainhand, ItemKind::Bow)];
    let unit = DefenderUnit {
      kind: MobKind::Skeleton,
      health: Some(24.0),
      gear: &GEAR,
    };
    let tag = Defender::new((4, 2, 1), [0, 0, 0], [9, 9, 9]);
    let spec = unit.spec(tag);
    assert_eq!(spec.kind, MobKind::Skeleton);
    assert_eq!(spec.max_health, Some(24.0));
    assert_eq!(spec.gear, GEAR.to_vec());
    assert_eq!(spec.tag, tag);
  }
}
