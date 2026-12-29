//! FightEvent: what has just happened in the fight with the dragon
//! (docs/dragon_design.md, 14.4 and 14.7; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageType;
use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One thing that the fight tells of a tick. It changes nothing itself: the
/// session deals the harm and writes the record, and the bars and the score
/// read the same list for what is seen and heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FightEvent {
  /// A beat of her wings.
  Flap,
  /// She growls.
  Growl,
  /// She roars before a pass.
  Roar,
  /// She shoots a fireball.
  Shoots,
  /// An arrow rings on her there and does no harm.
  Rings(Vec3),
  /// A fireball bursts.
  Burst {
    /// Where.
    at: Vec3,
    /// Whether it breaks blocks, which only those of phase two do.
    breaks: bool,
  },
  /// The embers of a fireball lie there from now on.
  Embers(Vec3),
  /// The player is hurt.
  Hurt {
    /// The points before difficulty and armour.
    points: f32,
    /// The kind of the harm.
    kind: DamageType,
    /// Where it comes from.
    from: Vec3,
  },
  /// She has hit him straight on.
  Rammed {
    /// The place of her heart.
    from: Vec3,
  },
  /// He is thrown, with this speed in blocks a tick.
  Throw(Vec3),
  /// She has struck a ruin.
  Blow {
    /// The tower, 0 to 3.
    tower: u8,
    /// The sixth of the ruin, 0 to 5.
    side: u8,
    /// Where the blow fell.
    at: Vec3,
  },
  /// Her heart is struck.
  HeartStruck {
    /// Where it was.
    at: Vec3,
    /// Whether by a blow of the hand and not by an arrow.
    by_hand: bool,
  },
  /// A blow of the hand was in time, but his arm had not rested. It rings
  /// there.
  TiredArm(Vec3),
  /// One of the figures of the island screams there.
  ShadeScreams(Vec3),
  /// One of them goes over the edge there.
  ShadeLeaps(Vec3),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
