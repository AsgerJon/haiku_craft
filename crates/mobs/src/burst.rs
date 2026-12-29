//! Burst: a cloud of stones, dust, embers or splinters
//! (docs/dragon_design.md, 10.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::burst_kind::BurstKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One burst. Where each of its pieces is follows from its age and its seed
/// alone, so nothing of it is stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
  /// Where it burst.
  pub at: Vec3,
  /// What flies.
  pub kind: BurstKind,
  /// The ticks since then, with the share of the running one.
  pub age: f32,
  /// The chance by which its pieces fly.
  pub seed: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
