//! EntityTarget: the entity under the player's crosshair (Spec 9.16).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, EntityId, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The entity a reach ray hit, as the player's tick receives it.
///
/// It derives `Copy` although it exceeds 32 bytes, because it is passed
/// by value (architecture section 3.0, R55).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityTarget {
  /// The entity the ray hit.
  pub id: EntityId,
  /// The point where the ray meets the entity's box.
  pub point: Vec3,
  /// The distance from the eye to `point`, in blocks.
  pub distance: f64,
  /// The entity's box at the time of the ray.
  pub aabb: Aabb,
  /// Whether the entity is a living creature (Spec 10.3.2 step 5).
  pub living: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
