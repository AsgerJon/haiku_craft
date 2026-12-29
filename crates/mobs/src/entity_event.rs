//! EntityEvent: effects an entity tick reports to the session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::{EntityId, Vec3};
use haiku_world::Explosion;

use crate::defender::Defender;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect that leaves the entity store (architecture section 5).
///
/// `Session::tick` routes each event: explosions to step 12 and chat lines
/// to the chat (step 11). An item pickup is reported too, and it is silent
/// for now (R380, R461).
#[derive(Clone, Debug, PartialEq)]
pub enum EntityEvent {
  /// An explosion to resolve in spec order (L2093-L2100).
  Exploded(Explosion),
  /// A chat line, such as a death message.
  Message(String),
  /// The player took an item stack from an item entity, in whole or in
  /// part (L3816, R380). Arrows and hoppers do not report this.
  ItemPickedUp,
  /// A creeper's fuse started, and it hisses (four creatures spec 7.2;
  /// R530). The session plays the sound, which goes along with the creeper
  /// (R608).
  Hissed {
    /// The creeper.
    id: EntityId,
    /// Where its feet are.
    at: Vec3,
  },
  /// A defender of a stronghold fight died, by whatever cause (stronghold
  /// design 11.1, R534). It is reported once, in the first tick that
  /// finds the creature dead, with the mark it carried and the point
  /// where it fell.
  DefenderDied {
    /// The fight it belonged to.
    tag: Defender,
    /// What it was.
    kind: MobKind,
    /// Where it fell.
    pos: Vec3,
  },
  /// A thrown bottle broke at this point: a Splash or Lingering Potion
  /// (potion spec, Forms; R548) or one of experience (R732). The session
  /// plays the sound.
  PotionBroke(Vec3),
  /// An experience orb went into the player (R732). The session plays the
  /// sound.
  OrbTaken,
  /// The arrow of a creature struck a block or a body at this point (bow
  /// document, 11; R691). The session plays the knock. One that a shield
  /// stops is heard on the shield, and the player's own make no sound.
  ArrowStruck(Vec3),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
