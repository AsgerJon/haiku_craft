//! Counts: the sizes of the world, read at each lag log summary (stage
//! 10a).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sizes of the open world at one summary (stage 10a).
///
/// The session fills it when a summary is written, not on each tick, so
/// the tick does no counting for the log. All zero when no world is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
  /// Chunks loaded.
  pub loaded: usize,
  /// Loaded chunks whose status is `Full`.
  pub full: usize,
  /// Chunks whose blocks tick this tick.
  pub ticking: usize,
  /// Chunks within the simulation distance, full or not.
  pub live: usize,
  /// Every live entity.
  pub entities: usize,
  /// Every live mob, of any category.
  pub mobs: usize,
  /// Live mobs of the spawn category `Monster`.
  pub hostile: usize,
  /// Dropped item entities.
  pub items: usize,
  /// Arrows in flight or stuck in a block.
  pub arrows: usize,
  /// Chunks changed since their last save.
  pub dirty: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
