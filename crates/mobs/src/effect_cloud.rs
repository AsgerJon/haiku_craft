//! EffectCloud: the cloud a lingering potion leaves, and the cloud of a
//! creeper that blew up with effects on it (potion spec, Forms, Lingering
//! potion; creature spec 7.3; R548).
//!
//! The figures and the pure rules are `PotionCloud` of the content crate
//! (R547). This is the state of one cloud entity: what it gives, its
//! colour, how often it was used, and whom it has affected. The age of
//! the cloud is the age of its entity, and the store steps it
//! (`entity_store/potions.rs`). A cloud does not move (APPROX: the spec
//! gives it no motion, so it stays where the bottle broke).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  CustomPotion, PotionBase, PotionCloud, PotionEffect, PotionTier,
  PotionType, StatusEffect,
};
use haiku_core::{BinReader, BinWriter, Codec, CodecError, EntityId, Rgb};
use haiku_items::ItemStack;
use haiku_player::{ActiveEffects, BodyParams, EffectInstance};

use crate::entity::{decode_index, encode_index};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The time a cloud carries for an effect that has no end, in ticks: the
/// longest a potion effect can hold (APPROX: a potion effect has no
/// endless time, and the spec's "infinite durations stay infinite" has no
/// other home here).
const ENDLESS_TICKS: u32 = u32::MAX;

/// Field name for a cloud whose age and uses leave it no radius.
const RADIUS_FIELD: &str = "effect cloud radius";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One area effect cloud (potion spec, Forms, Lingering potion; R548).
#[derive(Clone, Debug, PartialEq)]
pub struct EffectCloud {
  /// The effects each use applies, with the times of the potion: a use
  /// scales them by `Dose::cloud`.
  pub effects: Vec<PotionEffect>,
  /// The colour the cloud is drawn in: the colour of its potion.
  pub color: Rgb,
  /// How many times the cloud has affected a living thing. Each use
  /// shrinks it by half a block.
  pub uses: u32,
  /// Whether the player made the cloud, so that the harm it does is the
  /// player's (APPROX: the description credits a splash potion's harm to
  /// its thrower and says nothing of a cloud).
  pub by_player: bool,
  /// The living things the cloud has affected, each with the tick past
  /// the wait of its last use, for the rule that the same one is affected
  /// again only after 20 ticks. Runtime only: entity ids are not saved,
  /// so a reloaded cloud may affect anything at its next check (APPROX).
  touched: Vec<(EntityId, u32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EffectCloud {
  /// A fresh cloud that gives `effects` and is drawn in `color`.
  pub fn new(
    effects: Vec<PotionEffect>,
    color: Rgb,
    by_player: bool,
  ) -> EffectCloud {
    EffectCloud {
      effects,
      color,
      uses: 0,
      by_player,
      touched: Vec::new(),
    }
  }

  /// The cloud of the lingering potion `stack`: every effect of its type
  /// and its custom ones, in the potion's colour.
  ///
  /// # Panics
  ///
  /// When `stack` holds no potion type.
  pub fn of_potion(stack: &ItemStack, by_player: bool) -> EffectCloud {
    let color = stack
      .potion_color()
      .expect("a lingering potion holds a potion type");
    EffectCloud::new(stack.potion_effects(), color, by_player)
  }

  /// The cloud a creature leaves when it blows up while it carries
  /// `carried`, or None when it carries nothing (creature spec 7.3). Each
  /// effect is carried with its level and the time it had left, and the
  /// colour is the potion colour of those effects.
  pub fn of_effects(carried: &ActiveEffects) -> Option<EffectCloud> {
    let effects: Vec<PotionEffect> =
      carried.all().into_iter().map(carried_effect).collect();
    if effects.is_empty() {
      return None;
    }
    let custom = CustomPotion {
      color: None,
      effects: effects.clone(),
    };
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let color = water.color(Some(&custom));
    Some(EffectCloud::new(effects, color, false))
  }

  /// The radius of the cloud when its entity is `age` ticks old: the
  /// start radius during the wait, then less by time and by use
  /// (`PotionCloud::radius`).
  pub fn radius(&self, age: u32) -> f64 {
    let past = age.saturating_sub(PotionCloud::WAIT_TICKS);
    PotionCloud::radius(past, self.uses)
  }

  /// The body of a cloud of `radius`: as wide as the cloud and half a
  /// block tall, with no weight.
  pub fn body_params(radius: f64) -> BodyParams {
    BodyParams {
      width: 2.0 * radius,
      height: PotionCloud::HEIGHT,
      eye_height: 0.0,
      gravity: 0.0,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: true,
    }
  }

  /// Whether the cloud may affect the living thing `id` at `past` ticks
  /// past the wait: not within 20 ticks of its last use on it.
  pub(crate) fn may_affect(&self, id: EntityId, past: u32) -> bool {
    self.touched.iter().all(|&(who, at)| {
      who != id || past.saturating_sub(at) >= PotionCloud::REAPPLY_TICKS
    })
  }

  /// Records a use on the living thing `id` at `past` ticks past the
  /// wait.
  pub(crate) fn mark_used(&mut self, id: EntityId, past: u32) {
    self.touched.retain(|&(who, _)| who != id);
    self.touched.push((id, past));
    self.uses += 1;
  }

  /// Writes the saved state of the cloud: who made it, its uses, its
  /// colour and its effects. Its age is the entity's.
  ///
  /// # Panics
  ///
  /// When the cloud holds more than 65535 effects.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.bool(self.by_player);
    w.u32(self.uses);
    Codec::encode(&self.color, w);
    let count = u16::try_from(self.effects.len())
      .expect("the effects of a cloud fit a u16");
    w.u16(count);
    for fx in &self.effects {
      w.u8(encode_index(&StatusEffect::ALL, &fx.effect));
      w.u8(fx.amplifier);
      w.u32(fx.ticks);
    }
  }

  /// Reads the saved state of a cloud whose entity is `age` ticks old.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown effect, or an age and
  /// uses that leave the cloud no radius, which no saved cloud has.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    age: u32,
  ) -> Result<EffectCloud, CodecError> {
    let by_player = r.bool()?;
    let uses = r.u32()?;
    let color = Rgb::decode(r)?;
    let count = r.u16()?;
    let mut effects = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
      let effect = decode_index(&StatusEffect::ALL, r.u8()?)?;
      let amplifier = r.u8()?;
      let ticks = r.u32()?;
      effects.push(PotionEffect {
        effect,
        amplifier,
        ticks,
      });
    }
    let mut cloud = EffectCloud::new(effects, color, by_player);
    cloud.uses = uses;
    if cloud.radius(age) < PotionCloud::MIN_RADIUS {
      return Err(CodecError::InvalidValue {
        what: RADIUS_FIELD,
        value: u64::from(uses),
      });
    }
    Ok(cloud)
  }
}

/// The potion effect a cloud carries for the active effect `instance` of
/// the creature that left it: its level and the time it had left.
fn carried_effect(instance: &EffectInstance) -> PotionEffect {
  let ticks = match instance.duration {
    Some(left) => left.max(1),
    None => ENDLESS_TICKS,
  };
  PotionEffect {
    effect: instance.effect,
    amplifier: instance.amplifier,
    ticks,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{Content, Dose, ItemKind};

  use super::*;

  /// A lingering potion of `base` at `tier`.
  fn lingering(base: PotionBase, tier: PotionTier) -> ItemStack {
    let c = Content::get();
    ItemStack::of(ItemKind::LingeringPotion, 1, c)
      .with_potion(PotionType::new(base, tier), c)
  }

  /// A cloud of the player's with no effect, in the base colour.
  fn bare_cloud() -> EffectCloud {
    EffectCloud::new(Vec::new(), PotionType::BASE_COLOR, true)
  }

  /// The bytes of the saved state of `cloud`.
  fn bytes_of(cloud: &EffectCloud) -> Vec<u8> {
    let mut w = BinWriter::new();
    cloud.encode(&mut w);
    w.into_bytes()
  }

  #[test]
  fn r548_a_potions_cloud_holds_its_effects_and_its_colour() {
    let turtle = lingering(PotionBase::TurtleMaster, PotionTier::Strong);
    let cloud = EffectCloud::of_potion(&turtle, true);
    assert_eq!(cloud.effects, turtle.potion_effects());
    assert_eq!(cloud.effects.len(), 2, "Slowness VI and Resistance IV");
    assert_eq!(Some(cloud.color), turtle.potion_color());
    assert_eq!(cloud.uses, 0);
    assert!(cloud.by_player);
    // One use gives a quarter of the 400 ticks.
    assert_eq!(
      Dose::cloud(&cloud.effects[0]),
      Dose::Timed {
        effect: StatusEffect::Slowness,
        amplifier: 5,
        ticks: 100,
      }
    );
  }

  #[test]
  fn r548_the_radius_holds_through_the_wait_then_shrinks() {
    let mut cloud = bare_cloud();
    assert_eq!(cloud.radius(0), 3.0);
    assert_eq!(cloud.radius(10), 3.0, "the wait does not shrink it");
    assert!((cloud.radius(110) - 2.5).abs() < 1e-9, "100 ticks later");
    cloud.mark_used(EntityId(7), 0);
    assert!((cloud.radius(110) - 2.0).abs() < 1e-9, "one use less");
    let params = EffectCloud::body_params(cloud.radius(110));
    assert!((params.width - 4.0).abs() < 1e-9);
    assert_eq!(params.height, 0.5);
    assert_eq!(params.gravity, 0.0);
  }

  #[test]
  fn r548_the_same_thing_is_affected_again_only_after_20_ticks() {
    let mut cloud = bare_cloud();
    let (pig, cow) = (EntityId(3), EntityId(4));
    assert!(cloud.may_affect(pig, 0));
    cloud.mark_used(pig, 0);
    assert_eq!(cloud.uses, 1);
    assert!(!cloud.may_affect(pig, 5));
    assert!(!cloud.may_affect(pig, 19));
    assert!(cloud.may_affect(pig, 20));
    assert!(cloud.may_affect(cow, 5), "another one is not held back");
    cloud.mark_used(pig, 20);
    assert!(!cloud.may_affect(pig, 39));
    assert!(cloud.may_affect(pig, 40));
    assert_eq!(cloud.uses, 2);
  }

  #[test]
  fn r548_a_creatures_cloud_carries_what_the_creature_carried() {
    let mut carried = ActiveEffects::new();
    assert_eq!(EffectCloud::of_effects(&carried), None, "nothing carried");
    carried.add(EffectInstance::timed(StatusEffect::Speed, 1, 400));
    let mut endless = EffectInstance::timed(StatusEffect::Slowness, 0, 5);
    endless.duration = None;
    carried.add(endless);
    let cloud = EffectCloud::of_effects(&carried).expect("a cloud");
    assert!(!cloud.by_player);
    let speed = PotionEffect {
      effect: StatusEffect::Speed,
      amplifier: 1,
      ticks: 400,
    };
    let slow = PotionEffect {
      effect: StatusEffect::Slowness,
      amplifier: 0,
      ticks: u32::MAX,
    };
    assert_eq!(cloud.effects, vec![speed, slow]);
    // The colour is that of a potion with these effects.
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let custom = CustomPotion {
      color: None,
      effects: vec![speed, slow],
    };
    assert_eq!(cloud.color, water.color(Some(&custom)));
  }

  #[test]
  fn r548_a_cloud_keeps_its_saved_state_through_the_record() {
    let poison = lingering(PotionBase::Poison, PotionTier::Long);
    let mut cloud = EffectCloud::of_potion(&poison, true);
    cloud.mark_used(EntityId(9), 0);
    cloud.mark_used(EntityId(9), 20);
    let bytes = bytes_of(&cloud);
    let mut r = BinReader::new(&bytes);
    let loaded = EffectCloud::decode(&mut r, 40).expect("decodes");
    r.finish().expect("the record is read in full");
    assert_eq!(loaded.effects, cloud.effects);
    assert_eq!(loaded.color, cloud.color);
    assert_eq!(loaded.uses, 2);
    assert!(loaded.by_player);
    // Whom it affected is not saved: anything may be affected again.
    assert!(loaded.may_affect(EntityId(9), 31));
    assert!(!cloud.may_affect(EntityId(9), 31));
  }

  #[test]
  fn r548_a_record_that_leaves_no_radius_is_refused() {
    let mut cloud = bare_cloud();
    for use_at in 0..6 {
      cloud.mark_used(EntityId(1), use_at * 20);
    }
    let bytes = bytes_of(&cloud);
    let mut r = BinReader::new(&bytes);
    assert!(EffectCloud::decode(&mut r, 130).is_err(), "radius 0");
    // An effect code no effect has is refused too.
    let fresh = EffectCloud::of_potion(
      &lingering(PotionBase::Swiftness, PotionTier::Normal),
      true,
    );
    let mut bytes = bytes_of(&fresh);
    let code = bytes.len() - 6;
    bytes[code] = 200;
    let mut r = BinReader::new(&bytes);
    assert!(EffectCloud::decode(&mut r, 0).is_err(), "effect 200");
  }
}
