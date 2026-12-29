//! DefenderSpec: what `EntityStore::summon_defender` makes (R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ItemKind, MobKind};
use haiku_items::EquipmentSlot;

use crate::defender::Defender;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One defender to summon for a fight (stronghold design 11.1, R534).
///
/// The creature is persistent, an adult, wears exactly `gear` (nothing
/// else, whatever the difficulty would roll), has `max_health` points
/// when that is set and the roster's figure otherwise, and carries the
/// mark `tag`. Every piece of the gear gets the Curse of Vanishing (the
/// owner; R670).
#[derive(Clone, Debug, PartialEq)]
pub struct DefenderSpec {
  /// The creature kind.
  pub kind: MobKind,
  /// The fight it belongs to and the box it is held to.
  pub tag: Defender,
  /// Its own health, or `None` for the roster's.
  pub max_health: Option<f32>,
  /// What it holds and wears. Only a zombie, a skeleton and a wither
  /// skeleton can carry things; a skeleton needs its bow listed.
  pub gear: Vec<(EquipmentSlot, ItemKind)>,
  /// The level of Protection on each piece of armour, 0 for none (R670).
  pub protection: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
