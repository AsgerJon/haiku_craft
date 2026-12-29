//! TowerStone: the stones that a tower of the stage is built of
//! (docs/dragon_design.md, 5; R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::stage_role::StageRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stones that the parts of a tower are laid with, which are drawn
/// alike in all four (APPROX, R643).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TowerStone {
  /// The plinth.
  pub(crate) wall: StageRole,
  /// Ledges, landings, planks, and what carries a flight.
  pub(crate) cap: StageRole,
  /// Posts.
  pub(crate) post: StageRole,
  /// Rails.
  pub(crate) rail: StageRole,
  /// Whether its steps are the dark ones.
  pub(crate) dark: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TowerStone {
  /// The Archive, the Garden and the Stack.
  pub(crate) const PALE: TowerStone = TowerStone {
    wall: StageRole::Bricks,
    cap: StageRole::Purpur,
    post: StageRole::Pillar,
    rail: StageRole::Rail,
    dark: false,
  };

  /// The Fork.
  pub(crate) const DARK: TowerStone = TowerStone {
    wall: StageRole::Dark,
    cap: StageRole::Dark,
    post: StageRole::DarkEdge,
    rail: StageRole::RailDark,
    dark: true,
  };

  /// A step that climbs toward `climb`.
  pub(crate) fn step(&self, climb: Direction) -> StageRole {
    if self.dark {
      StageRole::UpDark(climb)
    } else {
      StageRole::Up(climb)
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
