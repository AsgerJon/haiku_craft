//! StoryTick: what the session tells the record of the dragon in a tick
//! (docs/dragon_design.md, 14.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the record cannot know by itself, for one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoryTick {
  /// He is alive, no spectator, on the stage, and neither the loading
  /// screen nor an arrival waits.
  pub on_stage: bool,
  /// He is off the 9 by 9 of Obsidian, or has stood on it for 200 ticks
  /// since he arrived. The session counts these ticks. They are not saved.
  pub left_platform: bool,
  /// He has had her head within 30 degrees of his look for 5 ticks, or she
  /// has waited for 100.
  pub sees_her: bool,
  /// He has come down from the stage: he sits in nothing and stands on a
  /// loaded block, or swims with a floor within 3 blocks under him, below
  /// layer 144.
  pub landed: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
