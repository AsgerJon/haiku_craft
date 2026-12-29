//! Which creatures a villager runs from, and from how far (villager
//! document, 13.1; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance of the zombies and the vex, in cells (villager document,
/// 13.1).
const NEAR: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The distance within which a villager that sees a creature of `kind`
/// panics, in cells, or `None` for a creature that it does not mind
/// (villager document, 13.1).
///
/// The document lists more creatures, which this game does not have: the
/// husk and the drowned with 8 cells, the vindicator and the zoglin with
/// 10, the evoker, the illusioner and the ravager with 12, and the pillager
/// with 15. It names neither the skeletons nor the creeper nor the witch.
pub(crate) fn reach_of(kind: MobKind) -> Option<f64> {
  match kind {
    MobKind::Zombie | MobKind::ZombieVillager | MobKind::Vex => Some(NEAR),
    MobKind::Pig
    | MobKind::Cow
    | MobKind::Sheep
    | MobKind::Chicken
    | MobKind::Skeleton
    | MobKind::Creeper
    | MobKind::Villager
    | MobKind::Wolf
    | MobKind::Cat
    | MobKind::Horse
    | MobKind::Rabbit
    | MobKind::Fox
    | MobKind::Armadillo
    | MobKind::Llama
    | MobKind::Camel
    | MobKind::WitherSkeleton
    | MobKind::IronGolem
    | MobKind::Witch
    | MobKind::Mooshroom => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r576_a_villager_minds_the_zombies_and_the_vex_within_8_cells() {
    // Villager document 13.1. The other creatures of its list are not in
    // the game.
    let minded: Vec<(MobKind, f64)> = MobKind::ALL
      .into_iter()
      .filter_map(|kind| Some((kind, reach_of(kind)?)))
      .collect();
    let want = [
      (MobKind::Zombie, 8.0),
      (MobKind::Vex, 8.0),
      (MobKind::ZombieVillager, 8.0),
    ];
    assert_eq!(minded, want);
  }
}
