//! ItemUse: what using an item does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArmorPiece, FluidKind, MobKind, ThrownKind};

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
  /// Thrown as a projectile, such as an ender pearl (L3843).
  ThrowPearl,
  /// Thrown as a projectile of the kind given (L2610; R367). A Wind Charge
  /// has a 10 tick cooldown (L2386).
  Throw(ThrownKind),
  /// Places `ItemDef::places`.
  Place,
  /// Eats the item's `FoodDef`.
  Eat,
  /// Drinks milk, clearing effects.
  DrinkMilk,
  /// Drinks the potion the stack carries, applying its effects and
  /// leaving a Glass Bottle (Spec 6.8.2, 6.8.4, 10.10). The potion type
  /// rides on the stack, not on the item kind, so the use has no payload.
  DrinkPotion,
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
  /// Waxes the copper block it is applied to (L4454, L2849; R421).
  WaxOn,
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
