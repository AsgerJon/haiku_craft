//! PlanPart: the names of the boxes of a stronghold plan (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a named box of a plan is (design sections 7, 8, 10 and 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanPart {
  /// The whole underground structure with its perimeter, 59 by 59.
  Underground,
  /// The tower on the surface: the inside, from the plaza up to the old
  /// crown row (7.1).
  Gatehouse,
  /// The rest of the tower, over the plan's own box (R627): `slot` 0 the
  /// inside up to the top layer of the world, 1 the deck on the crown with
  /// all that stands on it.
  Tower,
  /// The paved square of 53 by 53, one layer, the floor cells (7.1).
  Plaza,
  /// The cells above the plaza that the writer must clear (7.2). Under
  /// the plaza there is nothing left to fill: the mass is solid up to
  /// the paving.
  PlazaClear,
  /// The Well, 11 by 11 with its grate sides (8.2).
  Well,
  /// The stair ring around the Well, with the tower inside (8.4).
  WellStair,
  /// A staging hall of one level, 21 by 15 by 7 (8.2).
  Staging,
  /// The first rank arena of a level, 21 by 15 by 9 (8.2).
  FirstRank,
  /// The second rank arena of a level, 21 by 15 by 9 (8.2).
  SecondRank,
  /// The champion arena of a level, 21 by 15 by 9 (8.2).
  Champion,
  /// A corner stair room, 15 by 15 by 7 and stepping down 3 (8.2).
  CornerStair,
  /// The reward room of a level, 15 by 15 by 7 (8.2).
  Reward,
  /// The deep hall, 33 by 33 by 13 (13.1).
  DeepHall,
  /// The camp terrace of the deep hall, 33 by 9 (8.2).
  Camp,
  /// The dais under the Well, 9 by 9 by 3 (13.1).
  Dais,
  /// The closed shrine on the dais (13.1).
  Shrine,
  /// The stair from the last reward room down to the camp (8.2).
  Tunnel,
  /// The last warded flight of the Well stair, down to the camp (8.4).
  FinalFlight,
  /// An open doorway between two spaces; `slot` numbers them per level.
  Door,
  /// The cells of an arena door that close during the encounter.
  Gate,
  /// The cells of a ward on the Well stair.
  Ward,
  /// A grated window onto the Well (8.3).
  Window,
  /// The inside of the sanctuary on the Nether roof (13.4).
  Sanctuary,
  /// The dais of the End portal in the sanctuary (13.4).
  EndDais,
  /// The last staging area in the sanctuary (10.1, 13.4).
  SanctuaryStaging,
  /// A groove cut into the outer wall of the Well stair to break its
  /// flat face (14.2; R541). Nobody fights there, so it is safe.
  Niche,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanPart {
  /// Whether no hostile creature may appear in the part (10.1, 11.4):
  /// every part of the plan except the three arenas of a level and the
  /// gates that close them. The open doors between rooms and the wards
  /// of the Well stair are safe: a doorway is no place to spawn.
  pub fn is_safe(self) -> bool {
    matches!(
      self,
      PlanPart::Gatehouse
        | PlanPart::Tower
        | PlanPart::Well
        | PlanPart::WellStair
        | PlanPart::Staging
        | PlanPart::CornerStair
        | PlanPart::Reward
        | PlanPart::DeepHall
        | PlanPart::Camp
        | PlanPart::Dais
        | PlanPart::Shrine
        | PlanPart::Tunnel
        | PlanPart::FinalFlight
        | PlanPart::Door
        | PlanPart::Ward
        | PlanPart::Sanctuary
        | PlanPart::SanctuaryStaging
        | PlanPart::Niche
    )
  }

  /// Whether the part belongs to an encounter: one of the three arenas,
  /// or a gate, which closes an arena while it is fought (for spawning,
  /// a gate cell counts as part of its arena).
  pub fn is_arena(self) -> bool {
    matches!(
      self,
      PlanPart::FirstRank
        | PlanPart::SecondRank
        | PlanPart::Champion
        | PlanPart::Gate
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::PlanPart;

  #[test]
  fn r529_arenas_are_the_only_unsafe_rooms() {
    assert!(PlanPart::Champion.is_arena());
    assert!(!PlanPart::Champion.is_safe());
    assert!(PlanPart::Gate.is_arena() && !PlanPart::Gate.is_safe());
    assert!(PlanPart::Door.is_safe() && !PlanPart::Door.is_arena());
    assert!(PlanPart::Tower.is_safe() && !PlanPart::Tower.is_arena());
    assert!(PlanPart::Ward.is_safe());
    assert!(PlanPart::Staging.is_safe());
    assert!(PlanPart::DeepHall.is_safe());
    assert!(!PlanPart::Staging.is_arena());
  }
}
