//! BoltDraw: the bolts of lightning, as light that is added to the picture
//! (R710; docs/sky_design.md, 3.6 and 8.7).
//!
//! `EntityModel` draws them as boxes yet, and nothing is recorded here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::EntityStore;

use crate::fog::Fog;
use crate::glow_batch::GlowBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the bolts among `_entities` in `_glow`, as an eye at `_eye` sees
/// them, `_partial` of the way to the next tick. `_fog` is the fog with the
/// render distance in blocks, past which no bolt is seen.
pub(crate) fn push_bolts(
  _glow: &mut GlowBatch,
  _entities: &EntityStore,
  _partial: f32,
  _eye: Vec3,
  _fog: (&Fog, f64),
) {
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
