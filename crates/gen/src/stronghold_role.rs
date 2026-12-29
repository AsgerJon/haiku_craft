//! StrongholdRole: what one cell of a stronghold plan is for (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The job of one cell in a stronghold or sanctuary plan (design
/// sections 7, 8, 13 and 14, R529).
///
/// The plan names a role, never a block: a later writer maps each role to
/// the block kinds of the host game. The roles that need a parameter
/// carry it, so the writer needs no second lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrongholdRole {
  /// Empty space.
  Air,
  /// Unbreakable brick that looks like stone brick. `dark` is the share
  /// of dark deep-stone brick in percent, 0 to 100 (design 14.1).
  Warded {
    /// Percent of dark brick in the masonry at this depth.
    dark: u8,
  },
  /// Breakable stone brick of the Gatehouse tower above ground, worn by
  /// its height over the plaza (R627).
  Brick,
  /// Unbreakable bedrock of the perimeter (design 8.6).
  Bedrock,
  /// Unbreakable solid filling between the rooms (R529).
  Fill,
  /// See-through unbreakable full cube: Well sides, Well layers, windows.
  Grate,
  /// Closeable cell of an arena door; later code opens and closes it.
  Gate {
    /// The level number, 1 to 5, whose arena the gate closes.
    level: u8,
    /// 0 first rank arena, 1 second rank arena, 2 champion arena.
    arena: u8,
  },
  /// Closeable cell of the Well stair that passes holders of a credit.
  Ward {
    /// The level number, 1 to 5, whose champion's credit opens it.
    credit: u8,
  },
  /// A stair step; `facing` is the direction of going down.
  Stair {
    /// The horizontal direction a walker faces going down.
    facing: Direction,
  },
  /// Plaza paving and the floor of the Gatehouse tower.
  Paving,
  /// The accent material: plaza marks and the dais of the End portal.
  Accent,
  /// A fire that burns without end: crown, deep hall, and so on.
  Fire,
  /// The head end of a bed; `facing` points from foot to head.
  BedHead {
    /// The direction from the foot cell to the head cell.
    facing: Direction,
  },
  /// The foot end of a bed.
  BedFoot {
    /// The direction from the foot cell to the head cell.
    facing: Direction,
  },
  /// A provision chest of one staging place.
  ProvisionChest {
    /// The staging place: 0 to 4 before levels 1 to 5, 5 the camp, 6 the
    /// sanctuary.
    place: u8,
  },
  /// The reward vault, on the last level alone (R669).
  Vault {
    /// The level number, 5.
    level: u8,
  },
  /// A brazier beside a staging hall door; `number` counts from 1.
  Brazier {
    /// The brazier's number in its hall, 1 to the level number.
    number: u8,
  },
  /// A sign with half of the lore fragment of one level's reward room, on
  /// the south wall and facing north (R668). A body and the light pass it.
  Lore {
    /// The level number, 1 to 5.
    level: u8,
  },
  /// A frame cell of a Nether portal.
  PortalFrame,
  /// A cell inside a Nether portal's frame, lit when the world is made.
  Portal {
    /// The axis the portal's frame extends along (X or Z).
    axis: Axis,
  },
  /// A wall or roof cell of the closed shrine (accent masonry).
  ShrineWall,
  /// A respawn anchor.
  Anchor,
  /// A creature spawner.
  Spawner,
  /// A frame cell of the End portal. No eye is set at generation.
  EndFrame,
  /// A cell of the End portal's opening, filled when twelve eyes sit.
  EndOpening,
  /// Lava of the pit under the End portal.
  Lava,
  /// A post that carries the plaza or its boat landing over water.
  Pier,
  /// A lamp set in a floor of a safe part, lit when the world is made
  /// (design 8.3, 14.1; R531).
  Lamp,
  /// A lamp set in a floor of an arena: the same pattern as `Lamp`, but
  /// unlit, for the code that lights an arena when it is won (R531).
  ArenaLamp,
  /// Unbreakable masonry of the common brick that breaks a wall or
  /// stands in a ceiling: a pilaster, a cornice step (design 14.2,
  /// R541). `dark` is the share of dark brick, as for `Warded`.
  Relief {
    /// Percent of dark brick in the masonry at this depth.
    dark: u8,
  },
  /// Breakable block of an arena's theme: cover, ledges, kerbs and the
  /// stepped ceiling (design 9.2, 14.1; R541). The shell behind it
  /// stays unbreakable.
  Dress {
    /// The theme, which is the level number, 1 to 5.
    theme: u8,
    /// Which material of the theme: 0 structure, 1 variation, 2 vault.
    tone: u8,
  },
  /// A still source of water in the flooded arena of level 4 (R541).
  Water,
  /// A brazier beside a staging hall door that is not lit yet: the
  /// hall shows the levels reached by its lit braziers, out of five
  /// (design 8.3; R541).
  BrazierUnlit {
    /// The brazier's number in its hall, 1 to 5.
    number: u8,
  },
  /// A stair block of the tower's breakable brick that nobody climbs: the
  /// slope on a ledge, and upside down a corbel (R627).
  Trim {
    /// The side on which the block has its full height.
    facing: Direction,
    /// Whether it hangs upside down, its whole face on top.
    hanging: bool,
  },
  /// A glowing block of the great fire on the tower (R627).
  Ember,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdRole {
  /// Whether the cell is a closed solid for a body (a gate or ward is
  /// counted as open: later code decides, see `is_closeable`).
  pub fn is_solid(self) -> bool {
    !matches!(
      self,
      StrongholdRole::Air
        | StrongholdRole::Fire
        | StrongholdRole::Gate { .. }
        | StrongholdRole::Ward { .. }
        | StrongholdRole::Portal { .. }
        | StrongholdRole::EndOpening
        | StrongholdRole::Lava
        | StrongholdRole::Water
        | StrongholdRole::Lore { .. }
    )
  }

  /// Whether a gate or a ward: a barrier that later code opens.
  pub fn is_closeable(self) -> bool {
    matches!(
      self,
      StrongholdRole::Gate { .. } | StrongholdRole::Ward { .. }
    )
  }

  /// Whether no tool and no explosion may break the cell (design 8.6).
  ///
  /// A role that is not solid is not a block and counts as no.
  pub fn is_unbreakable(self) -> bool {
    matches!(
      self,
      StrongholdRole::Warded { .. }
        | StrongholdRole::Bedrock
        | StrongholdRole::Fill
        | StrongholdRole::Grate
        | StrongholdRole::Stair { .. }
        | StrongholdRole::Pier
        | StrongholdRole::Lamp
        | StrongholdRole::ArenaLamp
        | StrongholdRole::Relief { .. }
    )
  }

  /// Whether the eye sees through the cell (design 8.3, T5).
  pub fn is_see_through(self) -> bool {
    matches!(
      self,
      StrongholdRole::Air
        | StrongholdRole::Grate
        | StrongholdRole::Fire
        | StrongholdRole::Gate { .. }
        | StrongholdRole::Ward { .. }
        | StrongholdRole::Portal { .. }
        | StrongholdRole::EndOpening
        | StrongholdRole::Lava
        | StrongholdRole::Water
        | StrongholdRole::Lore { .. }
    )
  }

  /// Whether a walker may stand on the top of this cell.
  pub fn is_floor(self) -> bool {
    self.is_solid()
      && !matches!(
        self,
        StrongholdRole::BedHead { .. }
          | StrongholdRole::BedFoot { .. }
          | StrongholdRole::Brazier { .. }
          | StrongholdRole::BrazierUnlit { .. }
          | StrongholdRole::Anchor
          | StrongholdRole::Spawner
          | StrongholdRole::ProvisionChest { .. }
          | StrongholdRole::Vault { .. }
          | StrongholdRole::PortalFrame
          | StrongholdRole::EndFrame
      )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::StrongholdRole;
  use haiku_core::Direction;

  #[test]
  fn r529_air_is_open_and_masonry_is_solid() {
    assert!(!StrongholdRole::Air.is_solid());
    assert!(StrongholdRole::Warded { dark: 0 }.is_solid());
    assert!(StrongholdRole::Warded { dark: 0 }.is_unbreakable());
    assert!(!StrongholdRole::Brick.is_unbreakable());
  }

  #[test]
  fn r668_a_sign_on_a_wall_stops_neither_a_body_nor_the_light() {
    let sign = StrongholdRole::Lore { level: 2 };
    assert!(!sign.is_solid() && sign.is_see_through());
    assert!(!sign.is_floor() && !sign.is_unbreakable());
  }

  #[test]
  fn r529_a_grate_is_closed_to_the_body_and_open_to_the_eye() {
    assert!(StrongholdRole::Grate.is_solid());
    assert!(StrongholdRole::Grate.is_see_through());
    assert!(StrongholdRole::Grate.is_unbreakable());
  }

  #[test]
  fn r531_a_lamp_is_a_solid_unbreakable_floor_that_stops_the_eye() {
    for lamp in [StrongholdRole::Lamp, StrongholdRole::ArenaLamp] {
      assert!(lamp.is_solid() && lamp.is_unbreakable());
      assert!(lamp.is_floor() && !lamp.is_see_through());
    }
  }

  #[test]
  fn r627_the_trim_and_the_embers_of_the_tower_are_ordinary_blocks() {
    let facing = Direction::North;
    let trims = [false, true].map(|hanging| StrongholdRole::Trim {
      facing,
      hanging,
    });
    for role in [trims[0], trims[1], StrongholdRole::Ember] {
      assert!(role.is_solid() && role.is_floor(), "{role:?}");
      assert!(!role.is_unbreakable(), "{role:?}");
      assert!(!role.is_see_through(), "{role:?}");
    }
  }

  #[test]
  fn r529_gates_and_wards_are_closeable() {
    assert!(StrongholdRole::Gate { level: 1, arena: 0 }.is_closeable());
    assert!(StrongholdRole::Ward { credit: 1 }.is_closeable());
    assert!(!StrongholdRole::Grate.is_closeable());
  }
}
