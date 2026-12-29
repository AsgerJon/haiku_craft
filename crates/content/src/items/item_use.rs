//! ItemUse: what using an item does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArmorPiece, FluidKind, MobKind, ThrownKind, WoodType};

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
  /// Thrown as a projectile, as an ender pearl is (L3843) and the Super
  /// Ender Pearl, which a throw does not use up (R694).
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
  /// Sets a boat or raft of this wood on water or land (Spec 8.10.4;
  /// R554).
  PlaceBoat(WoodType),
  /// Lights a firework rocket of this flight duration, which carries a
  /// gliding player on (the elytra spec, "Firework rocket boost"; R558).
  Rocket(u8),
  /// Summons a mob (Spec 8.2.10).
  SpawnEgg(MobKind),
  /// Sets a boat or raft of this wood with a chest in it on water or
  /// land (Spec 8.10.4 (L3828); R568).
  PlaceChestBoat(WoodType),
  /// Opens the book that the item is (end ship design 7.1; R600). Nothing
  /// answers it yet: the reading is R601.
  ReadBook,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
