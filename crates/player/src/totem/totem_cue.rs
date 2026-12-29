//! TotemCue: what a tick of a pop asks of the sounds (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a tick of a totem's pop asks of the sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TotemCue {
  /// The game's own totem sound starts, at its full level.
  OwnStarts,
  /// The game's own totem sound goes on at this share of its level. A
  /// share of 0 ends it.
  OwnLevel(f32),
  /// The sound of the animation starts.
  TrackStarts,
  /// The sound of the animation ends.
  TrackStops,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
