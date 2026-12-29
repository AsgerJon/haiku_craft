//! How a creature turns on another one that has struck it: "A creature hit
//! by a skeleton's arrow takes the skeleton as target. Skeletons can thus be
//! made to fight other creatures, and each other" (four-creatures spec, 6.4;
//! bow document, 8.1; R690).
//!
//! The arrow begins it (`EntityStore::arrow_strike`), and the blows that
//! follow keep it up. A zombie, a zombie villager, a wither skeleton and a
//! skeleton fight back. An animal and a villager run, an iron golem fights
//! every hostile creature anyway, and a creeper and a vex know only the
//! player (a gap).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::EntityId;

use super::Mob;
use crate::mark::Mark;
use crate::prey::Prey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a creature goes for one that has struck it, counted from
/// the last strike (APPROX, our own: no document gives a time). It is over
/// at once when that one is dead or farther away than it can notice anybody.
const GRUDGE_TICKS: u32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// Notes that the creature `foe` has struck this one, which goes for it
  /// from now on, before the player and all else. A defender of a stronghold
  /// fight minds only the player (R576), and so does a kind that does not
  /// fight back.
  pub(crate) fn resent(&mut self, foe: EntityId) {
    let fights = matches!(
      self.kind,
      MobKind::Zombie
        | MobKind::ZombieVillager
        | MobKind::Skeleton
        | MobKind::WitherSkeleton
    );
    if fights && foe != EntityId::PLAYER && self.defender.is_none() {
      self.grudge = Some((foe, GRUDGE_TICKS));
    }
  }

  /// The creature that it has turned on, if any.
  pub(crate) fn resents(&self) -> Option<EntityId> {
    self.grudge.map(|(foe, _)| foe)
  }

  /// Sets where the creature that it has turned on is in this tick. The
  /// store does so before each tick, with `None` when there is none or it is
  /// gone, and then it is forgotten.
  pub(crate) fn set_foe(&mut self, foe: Option<Mark>) {
    if foe.is_none() {
      self.grudge = None;
    }
    self.foe = foe.map(Box::new);
  }

  /// That creature as one that it goes for by hand (`Mob::chase`).
  pub(super) fn foe_as_prey(&self) -> Option<Prey> {
    self.foe.as_deref().map(|foe| Prey {
      id: foe.id,
      feet: foe.feet,
    })
  }

  /// Counts down the time for which it goes for that creature.
  pub(super) fn cool_down(&mut self) {
    self.grudge = self
      .grudge
      .filter(|(_, left)| *left > 1)
      .map(|(foe, left)| (foe, left - 1));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::Rng;

  fn sample(kind: MobKind) -> Mob {
    Mob::new(kind, Content::get(), &mut Rng::new(690))
  }

  #[test]
  fn r690_who_can_fight_goes_for_the_one_that_struck_it_for_10_seconds() {
    let foe = EntityId(9);
    for (kind, fights) in [
      (MobKind::Zombie, true),
      (MobKind::Skeleton, true),
      (MobKind::WitherSkeleton, true),
      (MobKind::Pig, false),
      (MobKind::Creeper, false),
      (MobKind::Witch, false),
    ] {
      let mut mob = sample(kind);
      mob.resent(foe);
      assert_eq!(mob.resents(), fights.then_some(foe), "{kind:?}");
    }
    let mut zombie = sample(MobKind::Zombie);
    zombie.resent(EntityId::PLAYER);
    assert_eq!(zombie.resents(), None, "the player has a rule of his own");
    zombie.resent(foe);
    for _ in 0..199 {
      zombie.cool_down();
    }
    assert_eq!(zombie.resents(), Some(foe));
    zombie.cool_down();
    assert_eq!(zombie.resents(), None);
  }
}
