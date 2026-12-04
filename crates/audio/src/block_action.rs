//! BlockAction: what is done to a block when its sound plays
//! (architecture R523).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What is done to a block when its sound plays (Spec 13.7.4: "Each
/// block has a sound type that gives five sounds: break, step, place,
/// hit (mining), and fall").
///
/// The step sound is the footstep, which `StepPack` plays. The fall
/// sound is not built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockAction {
  /// The block breaks.
  Break,
  /// The block is placed.
  Place,
  /// The block is struck while it is mined.
  Hit,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockAction {
  /// Number of actions, the length of `BlockAction::ALL`.
  pub const COUNT: usize = 3;

  /// Every action, in declaration order.
  pub const ALL: [BlockAction; BlockAction::COUNT] =
    [BlockAction::Break, BlockAction::Place, BlockAction::Hit];

  /// Position of this action in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The volume this action's sound is played at on a block whose group
  /// has the volume `group` (the sound volume spec, "Common play
  /// volumes"): `(V + 1) / 2` for a break and a place, and `(V + 1) / 8`
  /// for a hit while mining. `V` is 1 for every group but the anvil.
  pub fn volume(self, group: f32) -> f32 {
    match self {
      BlockAction::Break | BlockAction::Place => (group + 1.0) / 2.0,
      BlockAction::Hit => (group + 1.0) / 8.0,
    }
  }

  /// The pitch of this action's sound, before the group's own pitch.
  ///
  /// APPROX: neither spec gives a pitch for these sounds. A break and a
  /// place play a little low, at 0.8, and a mining hit at 0.5, which are
  /// our own numbers.
  pub fn pitch(self) -> f32 {
    match self {
      BlockAction::Break | BlockAction::Place => 0.8,
      BlockAction::Hit => 0.5,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_index_follows_the_all_order() {
    assert_eq!(BlockAction::ALL.len(), BlockAction::COUNT);
    for (position, action) in BlockAction::ALL.iter().enumerate() {
      assert_eq!(action.index(), position);
    }
  }

  #[test]
  fn r524_the_volumes_are_those_of_the_sound_volume_spec() {
    // V is 1.0 for every group but the anvil, which is 0.3.
    assert_eq!(BlockAction::Break.volume(1.0), 1.0);
    assert_eq!(BlockAction::Place.volume(1.0), 1.0);
    assert_eq!(BlockAction::Hit.volume(1.0), 0.25);
    assert_eq!(BlockAction::Break.volume(0.3), 0.65);
    assert_eq!(BlockAction::Hit.volume(0.3), 0.1625);
    assert!(BlockAction::Hit.pitch() < BlockAction::Break.pitch());
  }
}
