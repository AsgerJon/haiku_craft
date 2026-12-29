//! MobBrain: the goal a mob pursues this tick (Spec 8.3.5, L4643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageType;
use haiku_core::{
  BinReader, BinWriter, Codec, CodecError, EntityId, Rng, Vec3,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunk blob tag of an idle goal (structural, R108).
const TAG_IDLE: u8 = 0;

/// Chunk blob tag of a wander goal (structural, R108).
const TAG_WANDER: u8 = 1;

/// Chunk blob tag of a panic goal (structural, R108).
const TAG_PANIC: u8 = 2;

/// Chunk blob tag of a retreat goal (structural, R108).
const TAG_RETREAT: u8 = 3;

/// Shortest idle cooldown, in ticks (R100).
pub(crate) const IDLE_MIN: i32 = 60;

/// Longest idle cooldown, in ticks (R100).
pub(crate) const IDLE_MAX: i32 = 120;

/// Radius of a wander goal around the mob, in blocks (R100).
pub(crate) const WANDER_RANGE: f64 = 10.0;

/// Most ticks one wander walk may take (R100).
pub(crate) const WANDER_TICKS: u32 = 200;

/// Distance to a wander goal that ends the walk, in blocks (R100).
pub(crate) const WANDER_ARRIVE: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The goal a mob pursues (Spec 8.3.5).
///
/// Passive animals use `Idle`, `Wander`, and `Panic`. Hostile mobs add
/// `Hunt`, and `Retreat` in old saves. A target is the player
/// (`EntityId::PLAYER`) or another creature: for a zombie, a zombie villager
/// and an iron golem (R576), and for who was hit by an arrow (R690).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MobBrain {
  /// Standing still until `cooldown` ticks have passed.
  Idle {
    /// Ticks left before the next wander goal.
    cooldown: u32,
  },
  /// Walking toward `goal` for at most `ticks` ticks.
  Wander {
    /// The point to walk to, on the mob's own level.
    goal: Vec3,
    /// Ticks left before the walk is abandoned.
    ticks: u32,
  },
  /// Running away from the last attacker (L4643).
  Panic {
    /// Ticks left of the run.
    ticks: u32,
  },
  /// Chasing and attacking a creature.
  Hunt {
    /// The creature hunted.
    target: EntityId,
  },
  /// Backing away from a point the skeleton was too close to. Only a save
  /// from before R689 has it: a skeleton now steps back as it circles
  /// (`mob/archery.rs`), and one that is loaded with this hunts or idles
  /// from its first tick on.
  Retreat {
    /// The point backed away from.
    from: Vec3,
    /// Ticks left of the retreat.
    ticks: u32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobBrain {
  /// An idle goal with a random cooldown (R100).
  pub(crate) fn idle(rng: &mut Rng) -> MobBrain {
    let cooldown = rng.range_i32(IDLE_MIN, IDLE_MAX);
    MobBrain::Idle {
      cooldown: cooldown as u32,
    }
  }

  /// A wander goal within `WANDER_RANGE` of `center` (R100).
  pub(crate) fn wander(center: Vec3, rng: &mut Rng) -> MobBrain {
    let dx = (rng.next_f64() * 2.0 - 1.0) * WANDER_RANGE;
    let dz = (rng.next_f64() * 2.0 - 1.0) * WANDER_RANGE;
    let goal = Vec3::new(center.x + dx, center.y, center.z + dz);
    MobBrain::Wander {
      goal,
      ticks: WANDER_TICKS,
    }
  }

  /// Writes the goal into a chunk blob.
  ///
  /// A hunt is saved as an idle goal with no cooldown, since its target
  /// id does not survive a reload (R31). The idle choice is ours (R105).
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    match *self {
      MobBrain::Idle { cooldown } => {
        w.u8(TAG_IDLE);
        w.u32(cooldown);
      }
      MobBrain::Wander { goal, ticks } => {
        w.u8(TAG_WANDER);
        Codec::encode(&goal, w);
        w.u32(ticks);
      }
      MobBrain::Panic { ticks } => {
        w.u8(TAG_PANIC);
        w.u32(ticks);
      }
      MobBrain::Hunt { .. } => {
        w.u8(TAG_IDLE);
        w.u32(0);
      }
      MobBrain::Retreat { from, ticks } => {
        w.u8(TAG_RETREAT);
        Codec::encode(&from, w);
        w.u32(ticks);
      }
    }
  }

  /// Reads a goal from a chunk blob.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown tag, or a malformed
  /// vector.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<MobBrain, CodecError> {
    let tag = r.u8()?;
    let brain = match tag {
      TAG_IDLE => MobBrain::Idle { cooldown: r.u32()? },
      TAG_WANDER => {
        let goal = Vec3::decode(r)?;
        MobBrain::Wander {
          goal,
          ticks: r.u32()?,
        }
      }
      TAG_PANIC => MobBrain::Panic { ticks: r.u32()? },
      TAG_RETREAT => {
        let from = Vec3::decode(r)?;
        MobBrain::Retreat {
          from,
          ticks: r.u32()?,
        }
      }
      other => {
        return Err(CodecError::InvalidValue {
          what: "mob brain tag",
          value: u64::from(other),
        });
      }
    };
    Ok(brain)
  }
}

/// Whether a damage kind makes a peaceful animal run (L4643).
///
/// The spec lists attacks, arrows, thrown items, explosions, fireballs,
/// stings, Wither, fire, lightning, cactus, freezing, and hot floors.
/// Only the kinds that exist in v1 are named here.
pub(crate) fn panics_on(kind: DamageType) -> bool {
  matches!(
    kind,
    DamageType::PlayerAttack
      | DamageType::MobAttack
      | DamageType::Arrow
      | DamageType::Explosion
      | DamageType::PlayerExplosion
      | DamageType::InFire
      | DamageType::OnFire
      | DamageType::LightningBolt
      | DamageType::Cactus
      | DamageType::Freeze
      | DamageType::HotFloor
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_l4643_fire_and_attacks_panic_a_peaceful_animal() {
    assert!(panics_on(DamageType::OnFire));
    assert!(panics_on(DamageType::MobAttack));
    assert!(!panics_on(DamageType::Starve));
    assert!(!panics_on(DamageType::Fall));
  }

  #[test]
  fn idle_cooldowns_stay_in_range() {
    let mut rng = Rng::new(3);
    for _ in 0..200 {
      match MobBrain::idle(&mut rng) {
        MobBrain::Idle { cooldown } => {
          assert!(cooldown >= IDLE_MIN as u32);
          assert!(cooldown <= IDLE_MAX as u32);
        }
        other => panic!("idle made {other:?}"),
      }
    }
  }
}
