//! VoicePlace: where a sound that plays comes from (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where a sound that plays comes from. It is asked anew in every frame, so
/// a sound keeps its side when the player turns, and goes along with what
/// makes it (L6263: "Entity-bound sounds follow their entity as it moves").
///
/// A place is a point in the coordinates of the space that it lies in: the
/// land, or the docks of an End ship. `Hearing::seen` brings it to the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoicePlace {
  /// The player himself, so many blocks below his ear. It is heard in the
  /// middle and goes along with him.
  Own(f64),
  /// A fixed place.
  At(Vec3),
  /// The entity with this id, and where it was when it was last asked for.
  /// Once the entity is gone the sound stays at that place.
  Entity(EntityId, Vec3),
  /// The way to a place: it is heard from there, though never from farther
  /// than so many blocks from the ear. So the voice of a whole End ship is
  /// heard everywhere aboard her (R603).
  Toward(Vec3, f64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VoicePlace {
  /// Whether the player himself is the source.
  pub(crate) fn is_own(self) -> bool {
    matches!(self, VoicePlace::Own(_))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
