//! Census: who is where, for the creatures that look for others (R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, MobKind, SpawnCategory};

use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::seen::{eye_of, Seen};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The living villagers, iron golems and hostile creatures at the start of a
/// tick, each list in id order. The store counts them once a tick, so that
/// no creature walks over all entities by itself. Not saved.
///
/// A creature that is born or turned during a tick is in it from the next
/// one on. The defenders of a stronghold fight are left out: they meet no
/// villager (R534).
#[derive(Clone, Debug, Default)]
pub(crate) struct Census {
  /// The villagers, children too. A zombie villager is none.
  pub(crate) villagers: Vec<Seen>,
  /// The iron golems.
  pub(crate) golems: Vec<Seen>,
  /// The hostile creatures. Empty when there is neither a villager nor a
  /// golem, since nobody else looks for them.
  pub(crate) monsters: Vec<Seen>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Census {
  /// Counts the creatures among `entities` anew.
  pub(crate) fn take<'a>(
    &mut self,
    entities: impl Iterator<Item = &'a Entity>,
    c: &Content,
  ) {
    self.villagers.clear();
    self.golems.clear();
    self.monsters.clear();
    for entity in entities {
      let EntityKind::Mob(mob) = &entity.kind else {
        continue;
      };
      if mob.health <= 0.0 || mob.is_defender() {
        continue;
      }
      let hostile = c.mob(mob.kind).category == SpawnCategory::Monster;
      let list = match mob.kind {
        MobKind::Villager => &mut self.villagers,
        MobKind::IronGolem => &mut self.golems,
        _ if hostile => &mut self.monsters,
        _ => continue,
      };
      list.push(Seen {
        id: entity.id,
        kind: mob.kind,
        feet: entity.body.pos,
        eye: eye_of(&entity.body),
      });
    }
    if self.villagers.is_empty() && self.golems.is_empty() {
      self.monsters.clear();
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
