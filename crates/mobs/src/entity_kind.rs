//! EntityKind: the variants of an entity and their state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::arrow::Arrow;
use crate::boat::Boat;
use crate::effect_cloud::EffectCloud;
use crate::ender_pearl::EnderPearl;
use crate::experience_orb::ExperienceOrb;
use crate::falling_block::FallingBlock;
use crate::item_entity::ItemEntity;
use crate::lightning_bolt::LightningBolt;
use crate::mob::Mob;
use crate::primed_tnt::PrimedTnt;
use crate::thrown::Thrown;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The kind of one entity with its per-kind state (architecture 3.7).
///
/// A mob is the only variant with an owner-private AI state. Boxing
/// `Mob` is the pre-approved change of section 3.0 if clippy reports
/// `large_enum_variant`.
#[derive(Clone, Debug, PartialEq)]
pub enum EntityKind {
  /// A living mob with health, effects, and a brain.
  Mob(Mob),
  /// A dropped item stack (Spec 8.10.1).
  Item(ItemEntity),
  /// An experience orb (Spec 8.10.2).
  ExperienceOrb(ExperienceOrb),
  /// Primed TNT counting down its fuse (Spec 5.6.4).
  PrimedTnt(PrimedTnt),
  /// A block that falls under gravity (Spec 5.4.2).
  FallingBlock(FallingBlock),
  /// An arrow in flight or stuck in a block (Spec 10.6.1).
  Arrow(Arrow),
  /// A thrown ender pearl (L3843).
  EnderPearl(EnderPearl),
  /// A thrown Snowball, Egg, Fire Charge, Wind Charge, or Experience
  /// Bottle in flight (L3841 to L3850; R367), or a thrown Splash or
  /// Lingering Potion with its stack (R548).
  Thrown(Thrown),
  /// A boat or raft (Spec 8.10.4; R554).
  Boat(Boat),
  /// A lightning bolt, never saved (Spec 8.10.7).
  LightningBolt(LightningBolt),
  /// The cloud of a lingering potion, or of a creeper that blew up with
  /// effects on it (potion spec, Forms; creature spec 7.3; R548).
  EffectCloud(EffectCloud),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
