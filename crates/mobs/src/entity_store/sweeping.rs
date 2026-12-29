//! The sweep of a sword: what a blow does to the creatures beside the one
//! that it strikes (the playtest of 28 December 2026, 19; R671).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, EntityId, Vec3};
use haiku_player::MeleeHit;

use super::{reel, EntityStore};
use crate::entity_kind::EntityKind;
use crate::knockback::{along, knock, HURT_KNOCKBACK};
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far beside the one that was struck, over it and under it, a sweep
/// reaches, in blocks (the playtest of 28 December 2026, 19).
const REACH: Vec3 = Vec3::new(1.0, 0.25, 1.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Sweeps with the blow `hit` over the creatures beside `struck`, whose
  /// box was `around` as it was struck: each takes `points`, with what Smite
  /// and Bane of Arthropods add against it, and is thrown back from the
  /// player as by any hurt.
  ///
  /// APPROX: tamed creatures are spared, since they are his.
  pub(super) fn sweep(
    &mut self,
    (struck, around): (EntityId, Aabb),
    points: f32,
    hit: &MeleeHit,
    ctx: &mut MobTickContext<'_>,
  ) {
    let area = Aabb::new(around.min - REACH, around.max + REACH);
    let mut beside = Vec::new();
    for (id, entity) in &self.entities {
      let EntityKind::Mob(mob) = &entity.kind else {
        continue;
      };
      let near = *id != struck && entity.body.aabb().intersects(&area);
      if near && !mob.tamed && mob.health > 0.0 {
        let def = self.content.mob(mob.kind);
        beside.push((*id, hit.victim_bonus(def.undead, def.arthropod)));
      }
    }
    let from = ctx.player.body.pos;
    for (id, bonus) in beside {
      let marks = (hit.looting, false);
      let dealt =
        self.hurt_with(id, &hit.source, points + bonus, marks, ctx);
      if dealt.is_none() {
        continue;
      }
      let resistance = self.resistance_of(id);
      if let Some(entity) = self.entities.get_mut(&id) {
        let (dx, dz) =
          (entity.body.pos.x - from.x, entity.body.pos.z - from.z);
        let push = along(dx, dz, HURT_KNOCKBACK, ctx.rng);
        knock(&mut entity.body, push, HURT_KNOCKBACK, resistance);
        reel(entity);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
