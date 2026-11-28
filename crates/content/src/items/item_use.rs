//! ItemUse: what using an item does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArmorPiece, FluidKind, MobKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The use action of an item, read by the player crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemUse {
  /// No use action.
  None,
  /// Places `ItemDef::places`.
  Place,
  /// Eats the item's `FoodDef`.
  Eat,
  /// Drinks milk, clearing effects.
  DrinkMilk,
  /// Draws a bow (Spec 6.6.1).
  DrawBow,
  /// Raises a shield (Spec 6.4).
  Block,
  /// Fills an empty bucket from a fluid source.
  FillBucket,
  /// Empties a bucket of this fluid.
  EmptyBucket(FluidKind),
  /// Places Powder Snow from its bucket.
  PlacePowderSnow,
  /// Lights fire or TNT (Flint and Steel).
  Ignite,
  /// Applies bone meal.
  BoneMeal,
  /// Equips into an armour slot.
  Equip(ArmorPiece),
  /// A tool's secondary action (Spec 6.2.5) or shearing.
  ToolAction,
  /// Summons a mob (Spec 8.2.10).
  SpawnEgg(MobKind),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
