//! What the creatures of the store are heard with (R608): they speak now and
//! then, step, are hurt, die, and do what has a sound of its own.
//!
//! `Choir` says when a creature speaks and which step is heard. The session
//! takes what is heard with `take_cries` once in a tick, and has the clips
//! of the kinds that came near (`take_met`) decoded ahead.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Activity, DamageType, FoodKind, ItemKind, MobCue, MobKind, VOICE_PLAN,
};
use haiku_core::{BlockPos, EntityId, Vec3};
use haiku_player::{Body, Player};
use haiku_world::World;

use super::villagers::serves;
use super::EntityStore;
use crate::entity_kind::EntityKind;
use crate::goal::at_work;
use crate::mob::{Mob, CAT_SCARE_RANGE, WOLF_SCARE_RANGE};
use crate::mob_brain::MobBrain;
use crate::mob_cry::MobCry;
use crate::mob_tick_context::MobTickContext;
use crate::seen::eye_of;
use crate::stand::feet_cell;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The creatures that never speak of their own accord. The creeper walks up
/// "without a sound" (four-creatures spec, 7), and the owner's table has no
/// voice of the iron golem.
const MUTE: [MobKind; 2] = [MobKind::Creeper, MobKind::IronGolem];

/// The creatures without a step: the creeper for the same reason, and the
/// vex, which flies.
const NO_STEP: [MobKind; 2] = [MobKind::Creeper, MobKind::Vex];

/// The lowest and the highest pitch of the string of a creature's bow (bow
/// document, 11; R691).
const STRING_PITCH: (f32, f32) = (0.83, 1.25);

/// The creatures that run from a wolf (four-creatures spec, 6.4 and 8.4).
const WOLF_FEARED: [MobKind; 2] =
  [MobKind::Skeleton, MobKind::WitherSkeleton];

/// The creature that runs from a cat (four-creatures spec, 7.4).
const CAT_FEARED: [MobKind; 1] = [MobKind::Creeper];

/// The way in one tick that is no walk, in blocks (structural): a creature
/// that is taken elsewhere takes no step.
const LEAP: f64 = 1.0;

/// The points of a heart (four-creatures spec, 2).
const HEART: f32 = 2.0;

/// The share of its health below which a tamed wolf whines (APPROX, own
/// value).
const WEAK_SHARE: f32 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Takes what the creatures were heard with since the last call, in order
  /// (R608).
  pub fn take_cries(&mut self) -> Vec<MobCry> {
    self.choir.take()
  }

  /// The kinds of creature that came near the player for the first time
  /// since the last call, each with whether it was a young one (R608). Their
  /// clips are decoded ahead.
  pub fn take_met(&mut self) -> Vec<(MobKind, bool)> {
    self.choir.take_met()
  }

  /// Has the creature `id` be heard as it does `cue`, unless it is too far
  /// from `player` (R608). Does nothing for any other entity.
  pub fn cry(&mut self, id: EntityId, cue: MobCue, player: &Player) {
    let entity = self.entities.get(&id);
    if let Some(EntityKind::Mob(mob)) = entity.map(|entity| &entity.kind) {
      let kind = mob.kind;
      self.cry_as(id, kind, cue, player);
    }
  }

  /// As `cry`, with the sound that a creature of `kind` has for it: one that
  /// has just turned is heard with what it was, or with what turned it.
  pub(super) fn cry_as(
    &mut self,
    id: EntityId,
    kind: MobKind,
    cue: MobCue,
    player: &Player,
  ) {
    let Some(entity) = self.entities.get(&id) else {
      return;
    };
    let EntityKind::Mob(mob) = &entity.kind else {
      return;
    };
    if self.earshot(entity.body.pos, player) > VOICE_PLAN.ready_within {
      return;
    }
    let (at, form) = (eye_of(&entity.body), (kind, mob.is_baby()));
    let mut cry = self.choir.compose(id, at, form, cue);
    if cue == MobCue::Shoot {
      // A bow has no voice of its own: each shot sounds a little different.
      let (low, high) = STRING_PITCH;
      cry.sound.pitch = low + (high - low) * self.choir.roll() as f32;
    }
    self.choir.say(cry);
  }

  /// Has the creature `id` be heard with what a harm of the type `by` does
  /// to it, whose health was `before` (R608).
  ///
  /// A death is heard, and no hurt with it. An iron golem cracks each time
  /// that a part of its health is gone (`VoicePlan::golem_parts`, APPROX). A
  /// blow is heard whenever it takes something. What hurts on and on, as
  /// fire and poison do, is heard only when a heart goes, and of a burning
  /// crowd now this one and now that one (`Choir::may_ache`, APPROX). Of a
  /// crowd in one blast a few are heard (`Choir::may_suffer`, APPROX). One
  /// at the edge of hearing is too faint to count there.
  pub(super) fn cry_harm(
    &mut self,
    id: EntityId,
    before: f32,
    by: DamageType,
    player: &Player,
  ) {
    let Some(entity) = self.entities.get(&id) else {
      return;
    };
    let EntityKind::Mob(mob) = &entity.kind else {
      return;
    };
    let now = mob.health;
    let part = mob.max_health() / VOICE_PLAN.golem_parts;
    let lost = |piece: f32| (now / piece).ceil() < (before / piece).ceil();
    let near =
      self.earshot(entity.body.pos, player) <= VOICE_PLAN.heard_within;
    let cue = if now <= 0.0 {
      MobCue::Death
    } else if now >= before {
      return;
    } else if mob.kind == MobKind::IronGolem && lost(part) {
      MobCue::Damage
    } else if !hurts_on(by) || (lost(HEART) && near && self.choir.may_ache())
    {
      MobCue::Hurt
    } else {
      return;
    };
    if near && !self.choir.may_suffer() {
      return;
    }
    self.cry(id, cue, player);
  }

  /// The part of a tick in which the creature `id` is heard of its own
  /// accord, once its step is done (R608): it takes steps, and it speaks
  /// when its time has come. A wolf that comes out of the water shakes
  /// itself.
  ///
  /// One that is out of hearing costs a look at where it is.
  pub(super) fn tick_voice(
    &mut self,
    id: EntityId,
    ctx: &MobTickContext<'_>,
  ) {
    let Some(entity) = self.entities.get(&id) else {
      return;
    };
    let EntityKind::Mob(mob) = &entity.kind else {
      return;
    };
    let body = &entity.body;
    let away = self.earshot(body.pos, ctx.player);
    if away > VOICE_PLAN.ready_within || mob.health <= 0.0 {
      return;
    }
    let heard = away <= VOICE_PLAN.heard_within;
    let form = (mob.kind, mob.is_baby());
    let at = eye_of(body);
    let hostile = self.is_hostile(entity);
    let hunts = hunts_player(mob);
    let mute = MUTE.contains(&mob.kind)
      || mob.villager().is_some_and(Villager::is_asleep);
    let wet = in_fluid(ctx.world, body);
    let ground = body.on_ground && !wet;
    let walks = ground
      && mob.reeling == 0
      && !NO_STEP.contains(&mob.kind)
      && !self.riders.contains_key(&id);
    let way = if walks { level_way(body) } else { 0.0 };
    let (least, more) = VOICE_PLAN.stride;
    let stride = least + more * body.params.height;

    self.choir.meet(form);
    let throat = self.choir.throat(id, hostile);
    let steps = throat.walk(way, stride);
    let shakes = throat.shakes(wet, ground) && form.0 == MobKind::Wolf;
    if steps && heard {
      let step = self.choir.compose(id, at, form, MobCue::Step);
      self.choir.offer_step(away, step);
    }
    if shakes {
      let shake = self.choir.compose(id, at, form, MobCue::Shake);
      self.choir.say(shake);
    }
    if mute {
      return;
    }
    if let Some(roused) = self.choir.speaks(id, hostile, hunts, heard) {
      let cue = self.own_cue(id, roused, ctx.player);
      let cry = self.choir.compose(id, at, form, cue);
      self.choir.say(cry);
    }
  }

  /// What the creature `id` says when it speaks of its own accord. `roused`
  /// says whether it has just taken the player for its target.
  ///
  /// APPROX, our own choice of what the table offers: a vex charges as it
  /// goes for him. A wolf growls and a cat hisses while a creature that runs
  /// from them is that near. A tamed wolf pants now and then, and whines
  /// when half of its health is gone. A tamed cat purrs now and then, and
  /// another one has the voice of a stray. A villager haggles while its
  /// trades are open, and is heard at work when it stands at its job site.
  fn own_cue(
    &mut self,
    id: EntityId,
    roused: bool,
    player: &Player,
  ) -> MobCue {
    let roll = self.choir.roll();
    let (mob, feet) = (self.mob_ref(id), self.entities[&id].body.pos);
    let weak = mob.health < WEAK_SHARE * mob.max_health();
    match mob.kind {
      MobKind::Vex if roused => MobCue::Charge,
      MobKind::Wolf if self.has_near(&WOLF_FEARED, feet, WOLF_SCARE_RANGE) =>
      {
        MobCue::Growl
      }
      MobKind::Wolf if mob.tamed && weak => MobCue::Whine,
      MobKind::Wolf if mob.tamed && roll < VOICE_PLAN.pant_share => {
        MobCue::Pant
      }
      MobKind::Cat if self.has_near(&CAT_FEARED, feet, CAT_SCARE_RANGE) => {
        MobCue::Hiss
      }
      MobKind::Cat if !mob.tamed => MobCue::StrayAmbient,
      MobKind::Cat if roll < VOICE_PLAN.purr_share => MobCue::Purr,
      MobKind::Villager if serves(id, player) => MobCue::Trade,
      MobKind::Villager if roll < VOICE_PLAN.work_share => {
        let villager = mob.villager().expect("a villager has its state");
        let job = villager.job().profession();
        job
          .filter(|_| is_at_work(villager, feet))
          .map_or(MobCue::Ambient, MobCue::Work)
      }
      _ => MobCue::Ambient,
    }
  }

  /// Whether a living creature of one of `kinds` is within `range` blocks of
  /// `from`.
  fn has_near(&self, kinds: &[MobKind], from: Vec3, range: f64) -> bool {
    kinds
      .iter()
      .filter_map(|&kind| self.nearest_living(kind, from))
      .any(|feet| (feet - from).length() <= range)
  }

  /// How far the place `at` is from where `player` hears: from his own place
  /// or from that at which he is seen in the land, whichever is nearer
  /// (`set_viewer`; R602).
  fn earshot(&self, at: Vec3, player: &Player) -> f64 {
    let own = (at - player.body.pos).length();
    (at - self.seen_from(player)).length().min(own)
  }
}

/// What a creature is heard with when `item` is used on it, if anything.
pub(super) fn use_cue(item: ItemKind) -> Option<MobCue> {
  match item {
    ItemKind::Shears => Some(MobCue::Shear),
    ItemKind::Bucket => Some(MobCue::Milk),
    ItemKind::IronIngot => Some(MobCue::Repair),
    ItemKind::Food(FoodKind::GoldenApple) => Some(MobCue::Cure),
    _ => None,
  }
}

/// Whether harm of the type `by` hurts on and on, and not in blows.
fn hurts_on(by: DamageType) -> bool {
  let in_a_place = matches!(
    by,
    DamageType::Lava
      | DamageType::HotFloor
      | DamageType::InWall
      | DamageType::Cramming
      | DamageType::Cactus
      | DamageType::SweetBerryBush
  );
  let within = matches!(
    by,
    DamageType::Drown
      | DamageType::Starve
      | DamageType::Freeze
      | DamageType::Magic
  );
  in_a_place || within || by.is_fire()
}

/// Whether the creature `mob` goes for the player.
fn hunts_player(mob: &Mob) -> bool {
  match mob.brain {
    MobBrain::Hunt { target } => target == EntityId::PLAYER,
    MobBrain::Retreat { .. } => true,
    MobBrain::Idle { .. }
    | MobBrain::Wander { .. }
    | MobBrain::Panic { .. } => false,
  }
}

/// Whether the feet of `body` are in water or lava. The body itself does not
/// know, since most creatures do not feel the water that they are in.
fn in_fluid(w: &World, body: &Body) -> bool {
  w.fluid(BlockPos::containing(body.pos)).is_some()
}

/// How far `body` has gone over the ground in this tick, in blocks.
fn level_way(body: &Body) -> f64 {
  let way = body.pos - body.prev_pos;
  let level = Vec3::new(way.x, 0.0, way.z).length();
  if level < LEAP {
    level
  } else {
    0.0
  }
}

/// Whether the villager `villager` with its feet at `feet` works at its job
/// site now (villager document, 7, Work).
fn is_at_work(villager: &Villager, feet: Vec3) -> bool {
  let site = villager.places.site;
  villager.day.activity == Some(Activity::Work)
    && site.is_some_and(|site| at_work(feet_cell(feet), site))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;
  use crate::entity_store::alarms::tests::{beast, within, NIGHT};
  use crate::entity_store::village_day::tests::{
    feet, live, mob, put, scene, settler, wall_in,
  };
  use crate::entity_store::village_talk::tests::own;
  use crate::spawn_reason::SpawnReason;
  use crate::villager::cure::Cure;
  use crate::villager::tests::cleric_trades;
  use haiku_content::{
    BlockKind, Content, DamageSource, Profession, StatusEffect,
    TradeSwitches, VillagerType,
  };
  use haiku_core::Rng;
  use haiku_items::{Hand, ItemStack, Menu, TradeTerms};
  use haiku_player::EffectInstance;
  use haiku_world::Difficulty;

  /// The cell in which the player of `pasture` stands.
  const HERE: BlockPos = BlockPos::new(8, 64, 8);

  /// The field at night with a player in its middle whom nobody goes for.
  fn pasture() -> (World, Player, EntityStore) {
    let (world, mut player, store) = scene(NIGHT);
    player.body.pos = Vec3::new(8.5, 64.0, 8.5);
    player.abilities.invulnerable = true;
    (world, player, store)
  }

  /// What the creature `id` was heard with since the last look. All others
  /// are forgotten.
  fn heard(store: &mut EntityStore, id: EntityId) -> Vec<MobCue> {
    let cries = store.take_cries().into_iter();
    let own = cries.filter(|cry| cry.id == id);
    own.map(|cry| cry.sound.cue).collect()
  }

  /// Harms the creature `id` by `points` of the type `by`.
  fn harm(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    (id, by, points): (EntityId, DamageType, f32),
  ) {
    let src = DamageSource::new(by);
    within(world, player, &mut Rng::new(5), |ctx| {
      store.hurt(id, &src, points, ctx);
    });
  }

  /// Lets the player use one `item` on `id`. Returns whether it was taken.
  fn use_item(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
    item: ItemKind,
  ) -> bool {
    let stack = ItemStack::of(item, 1, Content::get());
    *player.inventory.hand_mut(Hand::Main) = Some(stack);
    within(world, player, &mut Rng::new(5), |ctx| {
      store.use_on(id, Hand::Main, ctx)
    })
  }

  /// What `id` says when it speaks of its own accord 40 times.
  fn says(
    store: &mut EntityStore,
    id: EntityId,
    player: &Player,
  ) -> HashSet<MobCue> {
    (0..40).map(|_| store.own_cue(id, false, player)).collect()
  }

  #[test]
  fn r608_a_blow_is_heard_a_dodged_one_is_not_and_a_death_once() {
    let (mut world, mut player, mut store) = pasture();
    let id = beast(&mut store, &world, MobKind::Zombie, 10.5, 8.5);
    let by = DamageType::PlayerAttack;
    harm(&mut store, &mut world, &mut player, (id, by, 5.0));
    assert_eq!(heard(&mut store, id), [MobCue::Hurt]);
    harm(&mut store, &mut world, &mut player, (id, by, 3.0));
    assert!(heard(&mut store, id).is_empty(), "the window takes it");
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    store.take_cries();
    for _ in 0..2 {
      harm(&mut store, &mut world, &mut player, (id, by, 100.0));
    }
    assert_eq!(heard(&mut store, id), [MobCue::Death], "and no hurt on top");
    live(&mut store, &mut world, &mut player, &mut rng, 5);
    assert!(heard(&mut store, id).is_empty(), "the dead are silent");
  }

  #[test]
  fn r608_fire_is_heard_when_a_heart_goes_and_not_from_all_at_once() {
    let (mut world, mut player, mut store) = pasture();
    wall_in(&mut world, HERE);
    let pig = beast(&mut store, &world, MobKind::Pig, 8.5, 8.5);
    let mut rng = Rng::new(5);
    let fire = DamageType::OnFire;
    // Of its 10 points one goes with each harm.
    for hurts in [false, true, false, true] {
      harm(&mut store, &mut world, &mut player, (pig, fire, 1.0));
      let cues = heard(&mut store, pig);
      assert_eq!(cues.contains(&MobCue::Hurt), hurts, "{cues:?}");
      live(&mut store, &mut world, &mut player, &mut rng, 20);
    }
    store.take_cries();
    // Five that lose two hearts each in one tick are heard as one.
    let crowd: Vec<EntityId> = (0..5)
      .map(|i: i32| {
        let x = 4.5 + 2.0 * f64::from(i);
        beast(&mut store, &world, MobKind::Zombie, x, 14.5)
      })
      .collect();
    for &id in &crowd {
      harm(&mut store, &mut world, &mut player, (id, fire, 4.0));
    }
    assert_eq!(store.take_cries().len(), 1);
    // A blow is heard from each.
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    store.take_cries();
    let blow = DamageType::PlayerAttack;
    for &id in &crowd {
      harm(&mut store, &mut world, &mut player, (id, blow, 4.0));
    }
    assert_eq!(store.take_cries().len(), 5);
  }

  #[test]
  fn r608_of_a_crowd_in_one_blast_a_few_are_heard() {
    let (mut world, mut player, mut store) = pasture();
    let flock: Vec<EntityId> = (0..20)
      .map(|i: i32| {
        let x = 4.5 + 2.0 * f64::from(i % 5);
        let z = 10.5 + 2.0 * f64::from(i / 5);
        beast(&mut store, &world, MobKind::Sheep, x, z)
      })
      .collect();
    // This one is hurt first, and is too far off to take a place from them.
    let far = beast(&mut store, &world, MobKind::Sheep, 30.5, 8.5);
    let blast = DamageType::Explosion;
    harm(&mut store, &mut world, &mut player, (far, blast, 100.0));
    for &id in &flock {
      harm(&mut store, &mut world, &mut player, (id, blast, 100.0));
    }
    let cries = store.take_cries();
    assert!(cries.iter().all(|cry| cry.sound.cue == MobCue::Death));
    let near = cries.iter().filter(|cry| cry.id != far).count();
    assert_eq!((near, cries.len()), (6, 7));
    // The next tick has room again.
    let pig = beast(&mut store, &world, MobKind::Pig, 8.5, 6.5);
    harm(&mut store, &mut world, &mut player, (pig, blast, 1.0));
    assert_eq!(heard(&mut store, pig), [MobCue::Hurt]);
  }

  #[test]
  fn r608_a_zombie_from_afar_is_heard_again_when_it_is_near() {
    // The player can be hurt, and stands 20 blocks from it.
    let (mut world, mut player, mut store) = scene(NIGHT);
    player.body.pos = Vec3::new(8.5, 64.0, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 28.5, 8.5);
    let mut rng = Rng::new(5);
    let mut voices = Vec::new();
    for _ in 0..400 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let away = (feet(&store, zombie) - player.body.pos).length();
      if away < 2.5 {
        break;
      }
      if heard(&mut store, zombie).contains(&MobCue::Ambient) {
        voices.push(away);
      }
    }
    // First as it comes within hearing, and again before it strikes.
    assert_eq!(voices.len(), 2, "{voices:?}");
    assert!(voices[0] > 13.0 && voices[1] < 10.0, "{voices:?}");
  }

  #[test]
  fn r608_a_zombie_is_heard_as_it_comes_and_a_creeper_is_not() {
    // The player can be hurt, and stands 12 blocks from both.
    let (mut world, mut player, mut store) = scene(NIGHT);
    player.body.pos = Vec3::new(8.5, 64.0, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 20.5, 8.5);
    let creeper = beast(&mut store, &world, MobKind::Creeper, 8.5, 20.5);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    let cries = store.take_cries();
    assert!(cries.iter().all(|cry| cry.id != creeper), "{cries:?}");
    let count = |cue: MobCue| {
      cries.iter().filter(|cry| cry.sound.cue == cue).count()
    };
    assert!(count(MobCue::Ambient) >= 1, "it warns him");
    let way = 12.0 - (feet(&store, zombie) - player.body.pos).length();
    let strides = way / (0.5 + 0.35 * 1.95);
    let steps = count(MobCue::Step) as f64;
    assert!(way > 2.0 && (steps - strides).abs() <= 1.0, "{steps} in {way}");
  }

  #[test]
  fn r608_a_skeleton_is_heard_when_it_shoots() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    player.body.pos = Vec3::new(8.5, 64.0, 8.5);
    let mut rng = Rng::new(5);
    let at = Vec3::new(18.5, 64.0, 8.5);
    let why = SpawnReason::Command;
    let id = store
      .summon(MobKind::Skeleton, at, why, &world, &mut rng)
      .expect("the spot is free");
    // On Normal it looses its first arrow after a draw of 20 ticks and the
    // next one 60 ticks later (bow document, 4).
    live(&mut store, &mut world, &mut player, &mut rng, 45);
    let cues = heard(&mut store, id);
    let shots = cues.iter().filter(|cue| **cue == MobCue::Shoot).count();
    assert_eq!(shots, 1, "{cues:?}");
  }

  #[test]
  fn r691_the_string_of_a_bow_has_another_pitch_at_each_shot() {
    let (world, player, mut store) = pasture();
    let id = beast(&mut store, &world, MobKind::Skeleton, 4.5, 8.5);
    let mut pitches = Vec::new();
    for _ in 0..200 {
      store.cry(id, MobCue::Shoot, &player);
      pitches.extend(store.take_cries().iter().map(|cry| cry.sound.pitch));
    }
    assert_eq!(pitches.len(), 200);
    assert!(pitches.iter().all(|p| (0.83..=1.25).contains(p)));
    assert!(pitches.iter().any(|p| *p < 0.87), "some are low");
    assert!(pitches.iter().any(|p| *p > 1.21), "some are high");
  }

  #[test]
  fn r608_what_the_player_does_to_a_creature_is_heard() {
    let (mut world, mut player, mut store) = pasture();
    let cow = beast(&mut store, &world, MobKind::Cow, 4.5, 8.5);
    let sheep = beast(&mut store, &world, MobKind::Sheep, 6.5, 12.5);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 12.5, 8.5);
    mob(&mut store, golem).health = 60.0;
    for (id, item, cue) in [
      (cow, ItemKind::Bucket, MobCue::Milk),
      (sheep, ItemKind::Shears, MobCue::Shear),
      (golem, ItemKind::IronIngot, MobCue::Repair),
    ] {
      let took = use_item(&mut store, &mut world, &mut player, id, item);
      assert!(took, "{item:?}");
      assert_eq!(heard(&mut store, id), [cue]);
      // The shears do nothing to a cow, a golem or a shorn sheep.
      let shears = ItemKind::Shears;
      let took = use_item(&mut store, &mut world, &mut player, id, shears);
      assert!(!took && heard(&mut store, id).is_empty(), "{cue:?}");
    }
    let horse = beast(&mut store, &world, MobKind::Horse, 8.5, 4.5);
    *player.inventory.hand_mut(Hand::Main) = None;
    let mut rng = Rng::new(5);
    let rode = within(&mut world, &mut player, &mut rng, |ctx| {
      store.ride(horse, Hand::Main, ctx)
    });
    assert!(rode);
    let cues = heard(&mut store, horse);
    let wild = !store.mob_ref(horse).tamed;
    assert_eq!(cues.contains(&MobCue::Angry), wild, "it throws him off");
    let saddle = ItemStack::of(ItemKind::Saddle, 1, Content::get());
    *player.inventory.hand_mut(Hand::Main) = Some(saddle);
    within(&mut world, &mut player, &mut rng, |ctx| {
      assert!(store.saddle(horse, Hand::Main, ctx));
    });
    assert_eq!(heard(&mut store, horse), [MobCue::Saddle]);
    let hen = beast(&mut store, &world, MobKind::Chicken, 8.5, 12.5);
    mob(&mut store, hen).egg_timer = 1;
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(heard(&mut store, hen).contains(&MobCue::Egg));
  }

  #[test]
  fn r608_an_iron_golem_cracks_with_each_quarter_and_strikes() {
    let (mut world, mut player, mut store) = pasture();
    let golem = beast(&mut store, &world, MobKind::IronGolem, 8.5, 8.5);
    let mut rng = Rng::new(5);
    for cue in [MobCue::Hurt, MobCue::Hurt, MobCue::Damage, MobCue::Hurt] {
      let blow = (golem, DamageType::PlayerAttack, 10.0);
      harm(&mut store, &mut world, &mut player, blow);
      let left = store.mob_ref(golem).health;
      assert_eq!(heard(&mut store, golem), [cue], "{left} points left");
      live(&mut store, &mut world, &mut player, &mut rng, 20);
      store.take_cries();
    }
    let at = feet(&store, golem);
    let (x, z) = (at.x + 2.0, at.z);
    let zombie = beast(&mut store, &world, MobKind::Zombie, x, z);
    live(&mut store, &mut world, &mut player, &mut rng, 40);
    let cries = store.take_cries();
    let was = |id: EntityId, cue: MobCue| {
      cries.iter().any(|cry| cry.id == id && cry.sound.cue == cue)
    };
    assert!(was(golem, MobCue::Attack), "{cries:?}");
    assert!(was(zombie, MobCue::Hurt), "{cries:?}");
  }

  #[test]
  fn r608_a_bitten_villager_does_not_die_and_its_cure_is_heard() {
    let (mut world, mut player, mut store) = pasture();
    world.difficulty = Difficulty::Hard;
    let id = settler(&mut store, &world, 10.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 12.5, 8.5);
    let bite = DamageSource::new(DamageType::MobAttack).by(zombie, false);
    let mut rng = Rng::new(5);
    within(&mut world, &mut player, &mut rng, |ctx| {
      store.hurt(id, &bite, 100.0, ctx);
    });
    let what = |store: &mut EntityStore| -> Vec<(MobKind, MobCue)> {
      let cries = store.take_cries().into_iter();
      let own = cries.filter(|cry| cry.id == id);
      own.map(|cry| (cry.sound.kind, cry.sound.cue)).collect()
    };
    let infect = (MobKind::Zombie, MobCue::Infect);
    assert_eq!(what(&mut store), [infect], "and no death");
    let weak = EffectInstance::timed(StatusEffect::Weakness, 0, 200);
    mob(&mut store, id).effects.add(weak);
    let apple = ItemKind::Food(FoodKind::GoldenApple);
    assert!(use_item(&mut store, &mut world, &mut player, id, apple));
    let cure = (MobKind::ZombieVillager, MobCue::Cure);
    assert_eq!(what(&mut store), [cure]);
    own(&mut store, id).cure = Some(Cure {
      ticks: 1,
      by_player: true,
    });
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let converted = (MobKind::ZombieVillager, MobCue::Converted);
    assert!(what(&mut store).contains(&converted));
    assert_eq!(store.mob_ref(id).kind, MobKind::Villager);
  }

  #[test]
  fn r608_what_a_creature_says_goes_by_how_it_is() {
    let (world, mut player, mut store) = pasture();
    let set = |cues: &[MobCue]| -> HashSet<MobCue> {
      cues.iter().copied().collect()
    };
    let wolf = beast(&mut store, &world, MobKind::Wolf, 8.5, 8.5);
    assert_eq!(says(&mut store, wolf, &player), set(&[MobCue::Ambient]));
    mob(&mut store, wolf).tamed = true;
    let at_ease = set(&[MobCue::Ambient, MobCue::Pant]);
    assert_eq!(says(&mut store, wolf, &player), at_ease);
    mob(&mut store, wolf).health = 1.0;
    assert_eq!(says(&mut store, wolf, &player), set(&[MobCue::Whine]));
    beast(&mut store, &world, MobKind::Skeleton, 12.5, 8.5);
    assert_eq!(says(&mut store, wolf, &player), set(&[MobCue::Growl]));

    let cat = beast(&mut store, &world, MobKind::Cat, 30.5, 8.5);
    let stray = set(&[MobCue::StrayAmbient]);
    assert_eq!(says(&mut store, cat, &player), stray);
    mob(&mut store, cat).tamed = true;
    let at_home = set(&[MobCue::Ambient, MobCue::Purr]);
    assert_eq!(says(&mut store, cat, &player), at_home);
    beast(&mut store, &world, MobKind::Creeper, 32.5, 8.5);
    assert_eq!(says(&mut store, cat, &player), set(&[MobCue::Hiss]));

    let vex = beast(&mut store, &world, MobKind::Vex, 8.5, 20.5);
    assert_eq!(store.own_cue(vex, true, &player), MobCue::Charge);
    assert_eq!(says(&mut store, vex, &player), set(&[MobCue::Ambient]));

    let id = settler(&mut store, &world, 8.5, 30.5);
    own(&mut store, id).set_trades(cleric_trades());
    own(&mut store, id).places.site = Some(BlockPos::new(9, 64, 30));
    assert_eq!(says(&mut store, id, &player), set(&[MobCue::Ambient]));
    own(&mut store, id).day.activity = Some(Activity::Work);
    let work = MobCue::Work(Profession::Cleric);
    let busy = set(&[MobCue::Ambient, work]);
    assert_eq!(says(&mut store, id, &player), busy);
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    player.menu = Some(Menu::trading(id, cleric_trades(), terms));
    assert_eq!(says(&mut store, id, &player), set(&[MobCue::Trade]));
  }

  #[test]
  fn r608_a_wolf_shakes_the_water_off() {
    let (mut world, mut player, mut store) = pasture();
    let wolf = beast(&mut store, &world, MobKind::Wolf, 10.5, 8.5);
    let mut rng = Rng::new(5);
    let cell = BlockPos::new(10, 64, 8);
    let mut shakes = |world: &mut World, store: &mut EntityStore| {
      live(store, world, &mut player, &mut rng, 1);
      heard(store, wolf).contains(&MobCue::Shake)
    };
    assert!(!shakes(&mut world, &mut store), "it is dry");
    put(&mut world, cell, BlockKind::Water);
    assert!(!shakes(&mut world, &mut store), "it is in the water");
    put(&mut world, cell, BlockKind::Air);
    assert!(shakes(&mut world, &mut store));
    assert!(!shakes(&mut world, &mut store), "once is enough");
  }

  #[test]
  fn r608_who_is_out_of_hearing_is_neither_heard_nor_remembered() {
    let (mut world, mut player, mut store) = pasture();
    let far = beast(&mut store, &world, MobKind::Zombie, 45.5, 8.5);
    let near = beast(&mut store, &world, MobKind::Pig, 12.5, 8.5);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let blow = |id| (id, DamageType::PlayerAttack, 5.0);
    harm(&mut store, &mut world, &mut player, blow(far));
    assert!(heard(&mut store, far).is_empty(), "37 blocks away");
    assert_eq!(store.choir.len(), 1, "only the pig is near");
    assert_eq!(store.take_met(), [(MobKind::Pig, false)]);
    // One aboard an End ship hears where he is seen, too (R602).
    store.set_viewer(Some(Vec3::new(40.5, 64.0, 8.5)));
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    assert_eq!(store.take_met(), [(MobKind::Zombie, false)]);
    store.take_cries();
    for id in [near, far] {
      harm(&mut store, &mut world, &mut player, blow(id));
      assert_eq!(heard(&mut store, id), [MobCue::Hurt]);
    }
  }

  #[test]
  fn r608_a_voice_draws_nothing_from_the_stream_of_the_world() {
    let (mut world, mut player, mut store) = pasture();
    let pig = beast(&mut store, &world, MobKind::Pig, 10.5, 8.5);
    // It stands there and draws nothing for itself.
    mob(&mut store, pig).brain = MobBrain::Idle { cooldown: 5_000 };
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 900);
    let cues = heard(&mut store, pig);
    assert!(cues.contains(&MobCue::Ambient), "it has spoken: {cues:?}");
    assert!(!cues.contains(&MobCue::Step), "who stands takes no step");
    assert_eq!(rng, Rng::new(5));
  }
}
