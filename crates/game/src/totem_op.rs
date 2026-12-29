//! TotemOp: one sub-command of `totem` (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `totem` command does with the animations of a pop (R580): the
/// way to try a resource pack without dying. None of them spends a totem
/// or touches the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TotemOp {
  /// Plays the animation of this name, or without a name the one whose
  /// turn it is, which moves the turn on.
  Play(Option<String>),
  /// Ends the animation that is playing, and its sounds.
  Stop,
  /// Lists the animations in the order of their turns, which one is next,
  /// and what is wrong with the packs.
  Info,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
