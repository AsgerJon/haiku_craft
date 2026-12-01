//! EntityEvent: effects an entity tick reports to the session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::Vec3;
use haiku_world::Explosion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect that leaves the entity store (architecture section 5).
///
/// `Session::tick` routes each event: explosions to step 12, chat lines
/// to the chat (step 11), the pickups and the mob voices to their sounds
/// (R380, R386).
#[derive(Clone, Debug, PartialEq)]
pub enum EntityEvent {
  /// An explosion to resolve in spec order (L2093-L2100).
  Exploded(Explosion),
  /// A chat line, such as a death message.
  Message(String),
  /// The player took an item stack from an item entity, in whole or in
  /// part (L3816, R380). Arrows and hoppers do not report this.
  ItemPickedUp,
  /// The player collected an experience orb worth `points` (L4086, R380).
  ExperiencePickedUp {
    /// The experience points the orb gives the player.
    points: u32,
  },
  /// A mob's ambient timer fired, so it makes its ambient voice (L6269,
  /// R386). The interval is APPROX (R386).
  MobAmbient {
    /// Which creature makes the voice.
    kind: MobKind,
    /// The feet of the creature, where the voice comes from (APPROX).
    pos: Vec3,
  },
  /// A hit dealt health to a mob that lives (L3942, L6269, R386).
  MobHurt {
    /// Which creature was hit.
    kind: MobKind,
    /// The feet of the creature when it was hit (APPROX).
    pos: Vec3,
  },
  /// A hit killed a mob, so it makes its death voice (L3942, L6269, R386).
  /// A killing blow plays this and no `MobHurt` (APPROX).
  MobDied {
    /// Which creature died.
    kind: MobKind,
    /// The feet of the creature when it died (APPROX).
    pos: Vec3,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
