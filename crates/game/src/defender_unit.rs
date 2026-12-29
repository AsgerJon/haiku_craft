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

/// A template of a defender: its kind and the exact gear it wears
/// (stronghold design 9.2; R534, R670). Its health is that of its kind.
///
/// The templates of all five levels are in `FightTable`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenderUnit {
  /// The creature kind.
  pub kind: MobKind,
  /// What it holds and wears. A skeleton lists its bow.
  pub gear: &'static [(EquipmentSlot, ItemKind)],
  /// The level of Protection on each piece of its armour, 0 for none
  /// (R670).
  pub protection: u8,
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
      max_health: None,
      gear: self.gear.to_vec(),
      protection: self.protection,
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
  fn r534_a_unit_makes_a_spec_with_its_gear() {
    static GEAR: [(EquipmentSlot, ItemKind); 1] =
      [(EquipmentSlot::Mainhand, ItemKind::Bow)];
    let unit = DefenderUnit {
      kind: MobKind::Skeleton,
      gear: &GEAR,
      protection: 1,
    };
    let tag = Defender::new((4, 2, 1), [0, 0, 0], [9, 9, 9]);
    let spec = unit.spec(tag);
    assert_eq!(spec.kind, MobKind::Skeleton);
    assert_eq!(spec.max_health, None, "the health of its kind");
    assert_eq!(spec.gear, GEAR.to_vec());
    assert_eq!(spec.protection, 1);
    assert_eq!(spec.tag, tag);
  }
}
