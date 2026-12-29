//! MobShot: one arrow as it leaves the bow of a creature (bow document, 6 to
//! 9; R690).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_items::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An arrow as it leaves the bow of a creature. `Mob::take_arrow` gives it,
/// and `EntityStore::shoot_mob_arrow` lets it fly.
#[derive(Clone, Debug, PartialEq)]
pub struct MobShot {
  /// Where the middle of the arrow starts.
  pub from: Vec3,
  /// Its velocity, with the error of the aim.
  pub velocity: Vec3,
  /// The arrow's own damage number, rolled for the shot, which the speed at
  /// the hit multiplies (bow document, 8).
  pub base: f64,
  /// The Power level of the bow, 0 for none (bow document, 9).
  pub power: u8,
  /// The Punch level of the bow, 0 for none.
  pub punch: u8,
  /// Whether the bow has Flame.
  pub flame: bool,
  /// The Tipped Arrow that it is, or `None` for a plain arrow (bow document,
  /// 12).
  pub tip: Option<ItemStack>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
