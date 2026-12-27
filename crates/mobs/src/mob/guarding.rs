//! How a creature goes for another creature: a zombie for a villager or an
//! iron golem, and the golem for the hostile creatures and for a player whom
//! the villagers hate (four-creatures spec 5.3; villager document, 9.3;
//! R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, MobDef};
use haiku_core::{Rng, Vec3};
use haiku_player::Body;

use super::{face, gap, stand, walk, Mob, MELEE_COOLDOWN, MELEE_REACH};
use crate::blow::Blow;
use crate::mob_brain::MobBrain;
use crate::mob_tick_context::MobTickContext;
use crate::prey::Prey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// Sets whom the creature goes for in its next tick besides the player.
  /// The store does so before each tick, `None` for most kinds.
  pub(crate) fn set_prey(&mut self, prey: Option<Prey>) {
    self.prey = prey;
  }

  /// Whom the creature went for in its last tick, besides the player.
  pub(crate) fn prey(&self) -> Option<Prey> {
    self.prey
  }

  /// The strike that the creature made at another one in its last tick. The
  /// store deals it out, once after each `tick`.
  pub(crate) fn take_blow(&mut self) -> Option<Blow> {
    self.blow.take()
  }

  /// Walks at `prey` and strikes it within reach, as `melee` does with the
  /// player: with the same reach, pause and points (four-creatures spec 3.3
  /// and 5.3).
  pub(super) fn chase(
    &mut self,
    prey: Prey,
    body: &mut Body,
    def: &MobDef,
    content: &Content,
  ) -> (Vec3, f64) {
    self.brain = MobBrain::Hunt { target: prey.id };
    let to = prey.feet - body.pos;
    if to.length() > MELEE_REACH {
      return walk(body, to.x, to.z, self.speed(def));
    }
    if self.attack_cooldown == 0 {
      self.blow = Some(Blow {
        victim: prey.id,
        points: self.blow_damage(def, content),
      });
      self.attack_cooldown = MELEE_COOLDOWN;
    }
    face(body, to.x, to.z);
    stand()
  }

  /// Whether the creature notices the player from `body`, by the rules of a
  /// hostile one (`Mob::notices`): not on Peaceful, only a player who can be
  /// hurt, within its follow range, and in sight. The store asks it for an
  /// iron golem (villager document, 9.3; R576).
  pub(crate) fn notices_player(
    &self,
    body: &Body,
    ctx: &MobTickContext<'_>,
  ) -> bool {
    let def = ctx.world.content().mob(self.kind);
    self.notices(body, ctx, def, gap(body, ctx).length())
  }

  /// The goal step of an iron golem: it fights its prey, and strolls about
  /// without one (APPROX: no document says how it spends its time).
  pub(super) fn guard(
    &mut self,
    body: &mut Body,
    rng: &mut Rng,
    def: &MobDef,
    content: &Content,
  ) -> (Vec3, f64) {
    if let Some(prey) = self.prey {
      return self.chase(prey, body, def, content);
    }
    if matches!(self.brain, MobBrain::Hunt { .. }) {
      self.brain = MobBrain::idle(rng);
    }
    let speed = self.speed(def);
    self.roam(body, rng, speed)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
