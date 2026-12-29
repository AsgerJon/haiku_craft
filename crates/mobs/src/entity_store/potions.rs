//! Potions in the entity store (potion spec, Forms and Effect
//! application; R548): the thrown splash and lingering potions, the
//! burst, the area effect cloud, the tipped arrow, and the dose that a
//! living thing takes from each.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  DamageSource, DamageType, Dose, PotionBase, PotionCloud, PotionEffect,
  ThrownKind,
};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_items::ItemStack;
use haiku_player::{Body, BowShot, GameMode, Player};

use super::{is_living_mob, reel, EntityStore};
use crate::arrow::Arrow;
use crate::effect_cloud::EffectCloud;
use crate::entity_event::EntityEvent;
use crate::entity_kind::EntityKind;
use crate::knockback::{along, knock, HURT_KNOCKBACK};
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::projectile::FlightStep;
use crate::thrown::Thrown;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the burst of a splash potion reaches to each side of the
/// bottle's box, in blocks (potion spec, Forms: a 4 by 2 by 4 expansion).
const SPLASH_SPREAD: f64 = 4.0;

/// How far the burst of a splash potion reaches above and below the
/// bottle's box, in blocks (potion spec, Forms).
const SPLASH_RISE: f64 = 2.0;

/// The squared distance under which a splashed water bottle puts out a
/// burning creature: 4 blocks (L4974).
const DOUSE_REACH_SQ: f64 = 16.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Adds a thrown potion of `kind` that carries `stack` and flies at
  /// `velocity` from `pos` (potion spec, Forms; R548). The player owns
  /// it, since the player is the only thrower. Returns its id.
  ///
  /// # Panics
  ///
  /// When `kind` is not a thrown potion or `stack` holds no potion type,
  /// or when the id counter would pass `u32::MAX`.
  pub fn throw_potion(
    &mut self,
    kind: ThrownKind,
    stack: ItemStack,
    pos: Vec3,
    velocity: Vec3,
  ) -> EntityId {
    let mut body = Body::new(pos, Thrown::body_params(kind));
    body.velocity = velocity;
    self.add(EntityKind::Thrown(Thrown::potion(kind, stack)), body, None)
  }

  /// Adds the arrow of the player's bow shot `shot` as the Tipped Arrow
  /// `arrow`, and returns its id (R548). It flies and hurts as the plain
  /// arrow of `shoot_bow` does, and gives the potion of its item to what
  /// it hurts.
  ///
  /// # Panics
  ///
  /// When `arrow` holds no potion type, or the id counter would pass
  /// `u32::MAX`.
  pub fn shoot_tipped_bow(
    &mut self,
    shot: &BowShot,
    arrow: ItemStack,
    rng: &mut Rng,
  ) -> EntityId {
    let id = self.shoot_bow(shot, rng);
    self.tip_arrow(id, arrow);
    id
  }

  /// Adds the area effect cloud `cloud` with the middle of its bottom at
  /// `feet`, and returns its id (R548).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn leave_cloud(&mut self, cloud: EffectCloud, feet: Vec3) -> EntityId {
    let body = Body::new(feet, EffectCloud::body_params(cloud.radius(0)));
    self.add(EntityKind::EffectCloud(cloud), body, None)
  }

  /// Leaves the cloud of a creature that blew up at `feet` while it
  /// carried effects (creature spec 7.3; R548). A creature that carried
  /// none leaves nothing.
  pub(super) fn leave_carried_cloud(&mut self, mob: &Mob, feet: Vec3) {
    if let Some(cloud) = EffectCloud::of_effects(&mob.effects) {
      self.leave_cloud(cloud, feet);
    }
  }

  /// Ends one tick of the flight of the thrown potion `thrown`, where
  /// `flight` is what the tick met, the bottle's body after it, and the
  /// boxes it could strike. Returns true when the bottle broke and is
  /// removed.
  ///
  /// A bottle that met a block breaks at the hit point, where `fly` left
  /// its box. One that struck a living thing stopped short of it, so its
  /// box is taken at the point where its path enters the struck box, and
  /// the struck thing counts as a direct hit. A splash potion bursts
  /// there (`burst`), and a lingering potion leaves its cloud there and
  /// applies nothing itself.
  ///
  /// # Panics
  ///
  /// When `thrown` is not a thrown potion with its stack.
  pub(super) fn end_potion_flight(
    &mut self,
    flight: (FlightStep, &Body, &[(EntityId, Aabb)]),
    thrown: &Thrown,
    ctx: &mut MobTickContext<'_>,
    events: &mut Vec<EntityEvent>,
  ) -> bool {
    let (step, body, targets) = flight;
    let (area, direct) = match step {
      FlightStep::Flying => return false,
      FlightStep::Blocked(_) => (body.aabb(), None),
      FlightStep::Struck(target) => {
        (struck_box(body, target, targets), Some(target))
      }
    };
    let stack = thrown
      .potion
      .as_ref()
      .expect("a thrown potion carries its stack");
    let centre = area.center();
    events.push(EntityEvent::PotionBroke(centre));
    match thrown.kind {
      ThrownKind::SplashPotion => self.burst(stack, area, direct, ctx),
      ThrownKind::LingeringPotion => {
        self.leave_cloud(EffectCloud::of_potion(stack, true), centre);
      }
      other => panic!("{other:?} is not a thrown potion (R548)"),
    }
    true
  }

  /// Bursts the splash potion `stack`, whose box at the impact is `area`
  /// (potion spec, Forms, Splash potion; R548).
  ///
  /// Every living thing whose box reaches into the 4 by 2 by 4 expansion
  /// of `area` is checked. Its distance is the gap between the two boxes,
  /// and 0 for `direct`, the thing the bottle struck. Each effect is
  /// given by `Dose::splash`: the proximity sets the time, a time of 20
  /// ticks or less is not given, and an instant effect acts once at the
  /// strength of the proximity. The thrower is affected like anyone. The
  /// harm is magic by the player, who is the only thrower (L5011), and it
  /// pushes what it hurts away from the bottle (`shove`; L4595).
  ///
  /// A water bottle has no effect and puts out the burning things within
  /// 4 blocks (L4974). Its other deeds there are not built: the fire
  /// blocks stay, no creature is hurt by water, and no axolotl exists.
  fn burst(
    &mut self,
    stack: &ItemStack,
    area: Aabb,
    direct: Option<EntityId>,
    ctx: &mut MobTickContext<'_>,
  ) {
    let effects = stack.potion_effects();
    let water = is_water(stack);
    let reach = area.inflate(SPLASH_SPREAD, SPLASH_RISE, SPLASH_SPREAD);
    for (id, _, aabb) in self.potion_targets(ctx.player) {
      if !aabb.intersects(&reach) {
        continue;
      }
      let distance_sq = if direct == Some(id) {
        0.0
      } else {
        gap_sq(&area, &aabb)
      };
      if water && distance_sq < DOUSE_REACH_SQ {
        self.douse(id, ctx);
      }
      for fx in &effects {
        if let Some(dose) = Dose::splash(fx, distance_sq) {
          if self.give_dose(id, dose, true, ctx) {
            self.shove(id, area.center(), ctx);
          }
        }
      }
    }
  }

  /// Steps the area effect cloud `cloud`, whose entity is `age` ticks old
  /// and has the body `body` (potion spec, Forms, Lingering potion;
  /// R548). Returns true when the cloud is gone and is removed.
  ///
  /// The cloud waits 10 ticks. From then on it is gone once its radius
  /// has fallen below half a block or its 600 ticks have run, and every
  /// fifth tick it gives `Dose::cloud` of each effect to the living
  /// things whose feet lie within its radius of its middle, level, and
  /// whose box reaches into its height (APPROX: the spec says "standing
  /// in the cloud" and gives the height of half a block). The same thing
  /// is affected again only after 20 ticks, and each use shrinks the
  /// cloud by half a block at once, for the things that follow in the
  /// same check too. A creature that is proof against every effect of the
  /// cloud, as the undead are against Poison, is skipped and uses nothing
  /// up (L5015). A cloud with no effect affects nothing and is not used up
  /// (APPROX). The body is kept as wide as the cloud.
  pub(super) fn step_cloud(
    &mut self,
    cloud: &mut EffectCloud,
    body: &mut Body,
    age: u32,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    body.prev_pos = body.pos;
    let Some(past) = age.checked_sub(PotionCloud::WAIT_TICKS) else {
      return false;
    };
    if PotionCloud::is_gone(past, cloud.uses) {
      return true;
    }
    if PotionCloud::checks_at(past) && !cloud.effects.is_empty() {
      let low = body.pos.y;
      let high = low + PotionCloud::HEIGHT;
      for (id, feet, aabb) in self.potion_targets(ctx.player) {
        let radius = PotionCloud::radius(past, cloud.uses);
        if radius < PotionCloud::MIN_RADIUS {
          break;
        }
        let level = aabb.min.y < high && aabb.max.y > low;
        let distance = (feet - body.pos).horizontal_length();
        let within = level && PotionCloud::reaches(radius, distance);
        if !within
          || !cloud.may_affect(id, past)
          || self.is_proof(id, &cloud.effects)
        {
          continue;
        }
        cloud.mark_used(id, past);
        // The uses are saved, so the chunk of the cloud is recorded (R70).
        self.dirty.insert(BlockPos::containing(body.pos).chunk());
        for fx in &cloud.effects {
          self.give_dose(id, Dose::cloud(fx), cloud.by_player, ctx);
        }
      }
      if PotionCloud::is_gone(past, cloud.uses) {
        return true;
      }
    }
    body.params.width = 2.0 * PotionCloud::radius(past, cloud.uses);
    false
  }

  /// Gives the effects of the tipped arrow `arrow` to `target`, which it
  /// has just hurt: each by `Dose::arrow`, at one eighth of its time, and
  /// an instant effect once in full (potion spec, Forms, Tipped arrow;
  /// R548). A plain arrow gives nothing. The harm of an instant effect
  /// is the shooter's when the player shot the arrow. It comes in the
  /// immunity window that the hit of the arrow has just opened, so only
  /// what exceeds that hit counts (Spec 10.2.2; APPROX: the potion spec
  /// makes no exception for it, and names none).
  pub(super) fn give_tip(
    &mut self,
    target: EntityId,
    arrow: &Arrow,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(tip) = &arrow.tip else {
      return;
    };
    for fx in tip.potion_effects() {
      self.give_dose(target, Dose::arrow(&fx), arrow.owner_is_player, ctx);
    }
  }

  /// Gives one dose to the living thing `target`: the player takes it by
  /// `Player::apply_dose`, a creature by `Mob::take_dose` with the undead
  /// rules of its kind (R548). The magic damage of a creature's dose is
  /// dealt through `hurt`, as the player's when `by_player` is set, so
  /// that a kill drops its loot and its experience. Anything else, and a
  /// dead creature, takes nothing. Returns whether the dose did harm. It
  /// pushes nothing itself: only the burst of a splash potion does.
  fn give_dose(
    &mut self,
    target: EntityId,
    dose: Dose,
    by_player: bool,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    if target == EntityId::PLAYER {
      let before = ctx.player.health + ctx.player.absorption;
      ctx.player.apply_dose(dose, ctx.world, ctx.rng);
      return ctx.player.health + ctx.player.absorption < before;
    }
    let content = self.content;
    let Some(entity) = self.entities.get_mut(&target) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    let undead = content.mob(mob.kind).undead;
    let harm = mob.take_dose(dose, undead);
    self.dirty.insert(chunk);
    if harm <= 0.0 {
      return false;
    }
    let magic = DamageSource::new(DamageType::Magic);
    let src = if by_player {
      magic.by(EntityId::PLAYER, true)
    } else {
      magic
    };
    let outcome = self.hurt(target, &src, harm, ctx);
    outcome.is_some_and(|hurt| hurt.dealt > 0.0)
  }

  /// Pushes the living thing `id` away from `from`, the middle of a burst
  /// that has just hurt it, by the default hurt of 0.4 (L4740; R548).
  /// APPROX: the line pushes along the path of a projectile that hits; a
  /// burst hurts what the bottle never touched, so its middle is the
  /// source for all.
  ///
  /// The harm of a splash potion is magic from a thrown source, which
  /// knocks back (L4595). The catalog has only the direct magic, whose
  /// type does not push, so the push is given here, as `arrow_strike`
  /// gives an arrow's. A cloud is no thrown thing, and its harm does not
  /// push (APPROX: the documents do not say).
  fn shove(
    &mut self,
    id: EntityId,
    from: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    if id == EntityId::PLAYER {
      // The player's push points toward the source (R546).
      let at = ctx.player.body.pos;
      let (dx, dz) = (from.x - at.x, from.z - at.z);
      ctx.player.knockback(HURT_KNOCKBACK, dx, dz);
      return;
    }
    let resistance = self.resistance_of(id);
    if let Some(entity) = self.entities.get_mut(&id) {
      let at = entity.body.pos;
      let push =
        along(at.x - from.x, at.z - from.z, HURT_KNOCKBACK, ctx.rng);
      knock(&mut entity.body, push, HURT_KNOCKBACK, resistance);
      reel(entity);
    }
  }

  /// Whether `id` is a creature that none of `effects` can affect
  /// (`Mob::is_proof`; R548). The player is proof against nothing.
  fn is_proof(&self, id: EntityId, effects: &[PotionEffect]) -> bool {
    match self.entities.get(&id).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => {
        mob.is_proof(effects, self.content.mob(mob.kind).undead)
      }
      _ => false,
    }
  }

  /// Puts out the living thing `id` when it burns (L4974).
  fn douse(&mut self, id: EntityId, ctx: &mut MobTickContext<'_>) {
    if id == EntityId::PLAYER {
      ctx.player.body.fire_ticks = 0;
    } else if let Some(entity) = self.entities.get_mut(&id) {
      entity.body.fire_ticks = 0;
    }
  }

  /// Makes the arrow `id`, which was just shot, the Tipped Arrow `tip`.
  ///
  /// # Panics
  ///
  /// When `id` is not an arrow, or `tip` holds no potion type.
  fn tip_arrow(&mut self, id: EntityId, tip: ItemStack) {
    let kind = self.entities.get_mut(&id).map(|entity| &mut entity.kind);
    let Some(EntityKind::Arrow(arrow)) = kind else {
      panic!("the entity that was just shot is an arrow");
    };
    arrow.set_tip(tip);
  }

  /// The living things a potion can reach, each with its id, its feet and
  /// its box: the player first, then the living mobs in id order. A dead
  /// player and a spectator are not affected by potions (APPROX for the
  /// spectator: the spec says only that entities that are not affected
  /// by potions are skipped).
  fn potion_targets(&self, player: &Player) -> Vec<(EntityId, Vec3, Aabb)> {
    let mut out = Vec::new();
    if !player.dead && !matches!(player.game_mode, GameMode::Spectator) {
      out.push((EntityId::PLAYER, player.body.pos, player.body.aabb()));
    }
    for entity in self.entities.values() {
      if is_living_mob(entity) {
        out.push((entity.id, entity.body.pos, entity.body.aabb()));
      }
    }
    out
  }
}

/// The box of a thrown potion with the body `body` at the point where its
/// path of this tick enters the box of `target`, which `fly` reported as
/// struck. `fly` leaves the bottle where it was, up to a tick's flight
/// short of what it struck.
///
/// # Panics
///
/// When `target` is not among `targets` or its box is off the path, which
/// a strike reported by `fly` rules out.
fn struck_box(
  body: &Body,
  target: EntityId,
  targets: &[(EntityId, Aabb)],
) -> Aabb {
  let from = body.aabb().center();
  let to = from + body.velocity;
  let entry = targets
    .iter()
    .find(|(id, _)| *id == target)
    .and_then(|(_, aabb)| aabb.ray(from, to));
  let (share, _) = entry.expect("a struck box lies on the bottle's path");
  body.aabb().offset(body.velocity * share)
}

/// The squared distance between the boxes `a` and `b`: 0 when they touch
/// or overlap (potion spec, Forms: "d is the distance between the
/// potion's box and the target's box").
fn gap_sq(a: &Aabb, b: &Aabb) -> f64 {
  let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
  let dy = (a.min.y - b.max.y).max(b.min.y - a.max.y).max(0.0);
  let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
  dx * dx + dy * dy + dz * dz
}

/// Whether `stack` is a water bottle: the Water type with no effect of
/// its own (L4974).
fn is_water(stack: &ItemStack) -> bool {
  let water = stack
    .potion
    .is_some_and(|potion| potion.base == PotionBase::Water);
  water && stack.potion_effects().is_empty()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    BlockKind, Content, DecodeContext, ItemKind, MobKind, PotionTier,
    PotionType, RockKind, StatusEffect,
  };
  use haiku_core::ChunkPos;
  use haiku_player::EffectInstance;
  use haiku_world::World;

  use super::*;
  use crate::entity::Entity;
  use crate::mob_shot::MobShot;
  use crate::natural_spawner::tests::sealed_world;
  use crate::spawn_reason::SpawnReason;

  /// The world, the player and the store of a test: a sealed stone room
  /// over chunk (0, 0) with its floor top at y 64, a survival player in
  /// its corner at (1.5, 64, 1.5), and an empty store.
  type Scene = (World, Player, EntityStore);

  /// A fresh scene.
  fn scene() -> Scene {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let feet = Vec3::new(1.5, 64.0, 1.5);
    let player = Player::new(feet, GameMode::Survival, content);
    (world, player, EntityStore::new(content))
  }

  /// Runs `f` on the store of `scene` with a tick context over its world
  /// and its player.
  fn with_ctx<T>(
    scene: &mut Scene,
    f: impl FnOnce(&mut EntityStore, &mut MobTickContext<'_>) -> T,
  ) -> T {
    let (world, player, store) = scene;
    let mut rng = Rng::new(548);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    f(store, &mut ctx)
  }

  /// Ticks the store of `scene` `n` times and returns its events.
  fn run(scene: &mut Scene, n: u32) -> Vec<EntityEvent> {
    let (world, player, store) = scene;
    let mut rng = Rng::new(9);
    let ticking = [ChunkPos::new(0, 0)];
    let mut events = Vec::new();
    for _ in 0..n {
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut *player,
        ticking: &ticking[..],
        live: &ticking[..],
        rng: &mut rng,
      };
      events.extend(store.tick(&mut ctx));
    }
    events
  }

  /// Summons a mob of `kind` with its feet at (`x`, 64, `z`).
  fn summon(scene: &mut Scene, kind: MobKind, x: f64, z: f64) -> EntityId {
    let (world, _, store) = scene;
    let mut rng = Rng::new(11);
    let feet = Vec3::new(x, 64.0, z);
    store
      .summon(kind, feet, SpawnReason::Command, world, &mut rng)
      .expect("the spot is free")
  }

  /// The mob `id` of `store`.
  fn mob(store: &EntityStore, id: EntityId) -> &Mob {
    match store.get(id).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => mob,
      _ => panic!("the entity is not a mob"),
    }
  }

  /// Sets the health of the mob `id` of `store`.
  fn set_health(store: &mut EntityStore, id: EntityId, health: f32) {
    store.mob_mut(id).expect("a mob").health = health;
  }

  /// The ticks of `effect` left on the mob `id`, or None without it.
  fn ticks_of(
    store: &EntityStore,
    id: EntityId,
    effect: StatusEffect,
  ) -> Option<u32> {
    mob(store, id).effects.get(effect).and_then(|e| e.duration)
  }

  /// The ticks of `effect` left on `player`, or None without it.
  fn player_ticks(player: &Player, effect: StatusEffect) -> Option<u32> {
    player.effects.get(effect).and_then(|e| e.duration)
  }

  /// One potion item of `kind` that holds `base` at `tier`.
  fn potion(
    kind: ItemKind,
    base: PotionBase,
    tier: PotionTier,
  ) -> ItemStack {
    let c = Content::get();
    ItemStack::of(kind, 1, c).with_potion(PotionType::new(base, tier), c)
  }

  /// A splash potion of `base` at `tier`.
  fn splash(base: PotionBase, tier: PotionTier) -> ItemStack {
    potion(ItemKind::SplashPotion, base, tier)
  }

  /// A lingering potion of `base` at `tier`.
  fn lingering(base: PotionBase, tier: PotionTier) -> ItemStack {
    potion(ItemKind::LingeringPotion, base, tier)
  }

  /// A tipped arrow of `base` at `tier`.
  fn tipped(base: PotionBase, tier: PotionTier) -> ItemStack {
    potion(ItemKind::TippedArrow, base, tier)
  }

  /// The box of a bottle, a quarter of a block each way, that lies `gap`
  /// blocks west of the box `target`, level with its bottom and in the
  /// middle of its depth. A negative gap overlaps the box.
  fn west_of(target: Aabb, gap: f64) -> Aabb {
    let east = target.min.x - gap;
    let mid = 0.5 * (target.min.z + target.max.z);
    Aabb::new(
      Vec3::new(east - 0.25, target.min.y, mid - 0.125),
      Vec3::new(east, target.min.y + 0.25, mid + 0.125),
    )
  }

  /// The box of a bottle `gap` blocks west of the box of the entity `id`
  /// (`west_of`).
  fn bottle_west_of(store: &EntityStore, id: EntityId, gap: f64) -> Aabb {
    west_of(store.get(id).expect("alive").body.aabb(), gap)
  }

  /// The Speed ticks a pig at (8.5, 64, 8.5) has after a splash potion
  /// of Swiftness at `tier` burst with the bottle's box that `area_of`
  /// gives for the pig's box.
  fn speed_after(
    tier: PotionTier,
    area_of: impl FnOnce(Aabb) -> Aabb,
  ) -> Option<u32> {
    let mut scene = scene();
    let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    let area = area_of(scene.2.get(pig).expect("alive").body.aabb());
    let bottle = splash(PotionBase::Swiftness, tier);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, None, ctx);
    });
    ticks_of(&scene.2, pig, StatusEffect::Speed)
  }

  /// The Speed ticks a pig has after a splash potion of Swiftness at
  /// `tier` burst `gap` blocks west of its box.
  fn speed_after_burst(gap: f64, tier: PotionTier) -> Option<u32> {
    speed_after(tier, |pig| west_of(pig, gap))
  }

  /// The health a mob of `kind` that starts at `health` has after the
  /// splash potion `bottle` burst `gap` blocks from its box.
  fn health_after_burst(
    kind: MobKind,
    health: f32,
    bottle: &ItemStack,
    gap: f64,
  ) -> f32 {
    let mut scene = scene();
    let id = summon(&mut scene, kind, 8.5, 8.5);
    set_health(&mut scene.2, id, health);
    let area = bottle_west_of(&scene.2, id, gap);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(bottle, area, None, ctx);
    });
    mob(&scene.2, id).health
  }

  /// The entities of `store` that are effect clouds, in id order.
  fn clouds(store: &EntityStore) -> Vec<&Entity> {
    store
      .ids()
      .into_iter()
      .filter_map(|id| store.get(id))
      .filter(|entity| matches!(entity.kind, EntityKind::EffectCloud(_)))
      .collect()
  }

  /// The state of the one cloud of `store`.
  fn only_cloud(store: &EntityStore) -> &EffectCloud {
    let all = clouds(store);
    assert_eq!(all.len(), 1, "one cloud is expected");
    let entity: &Entity = all[0];
    match &entity.kind {
      EntityKind::EffectCloud(cloud) => cloud,
      _ => panic!("the entity is not a cloud"),
    }
  }

  /// How many entities of `store` satisfy `is`.
  fn count(store: &EntityStore, is: impl Fn(&EntityKind) -> bool) -> usize {
    store
      .ids()
      .into_iter()
      .filter_map(|id| store.get(id))
      .filter(|entity| is(&entity.kind))
      .count()
  }

  /// Whether `kind` is a thrown item in flight.
  fn is_thrown(kind: &EntityKind) -> bool {
    matches!(kind, EntityKind::Thrown(_))
  }

  /// How many bottles broke among `events`.
  fn breaks(events: &[EntityEvent]) -> usize {
    events
      .iter()
      .filter(|event| matches!(event, EntityEvent::PotionBroke(_)))
      .count()
  }

  #[test]
  fn r548_the_gap_between_two_boxes_is_zero_when_they_touch() {
    let unit = |x: f64, y: f64, z: f64| {
      let low = Vec3::new(x, y, z);
      Aabb::new(low, low + Vec3::new(1.0, 1.0, 1.0))
    };
    let a = unit(0.0, 0.0, 0.0);
    assert_eq!(gap_sq(&a, &unit(0.5, 0.5, 0.5)), 0.0, "overlapping");
    assert_eq!(gap_sq(&a, &unit(1.0, 0.0, 0.0)), 0.0, "touching");
    assert_eq!(gap_sq(&a, &unit(3.0, 0.0, 0.0)), 4.0, "2 apart in x");
    assert_eq!(gap_sq(&a, &unit(-4.0, 0.0, 0.0)), 9.0, "3 apart, west");
    assert_eq!(gap_sq(&a, &unit(4.0, 5.0, 0.0)), 25.0, "3 and 4 apart");
    assert_eq!(gap_sq(&unit(4.0, 5.0, 0.0), &a), 25.0, "either way round");
  }

  #[test]
  fn r548_a_burst_gives_the_time_by_the_distance_between_the_boxes() {
    let normal = PotionTier::Normal;
    // A direct hit has p of 1: the whole 3:00.
    assert_eq!(speed_after_burst(-0.1, normal), Some(3600));
    assert_eq!(speed_after_burst(0.0, normal), Some(3600));
    // Two blocks away p is a half.
    assert_eq!(speed_after_burst(2.0, normal), Some(1800));
    // Just inside 4 blocks p is 0.0025: the long potion's 9600 ticks
    // give 24, and just outside nothing is given.
    assert_eq!(speed_after_burst(3.99, PotionTier::Long), Some(24));
    assert_eq!(speed_after_burst(4.01, PotionTier::Long), None);
  }

  #[test]
  fn r548_a_burst_gives_no_time_of_20_ticks_or_less() {
    let normal = PotionTier::Normal;
    // p of 0.00585 gives floor(21.06 + 0.5), which is 21, and p of 0.0055
    // gives floor(19.8 + 0.5), which is 20 and is not given.
    assert_eq!(speed_after_burst(3.9766, normal), Some(21));
    assert_eq!(speed_after_burst(3.978, normal), None);
    assert_eq!(speed_after_burst(3.99, normal), None, "9 ticks");
  }

  #[test]
  fn r548_the_struck_thing_counts_as_a_direct_hit() {
    let mut scene = scene();
    let near = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    let area = bottle_west_of(&scene.2, near, 1.2);
    let bottle = splash(PotionBase::Swiftness, PotionTier::Normal);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, None, ctx);
    });
    // 1.2 blocks away p is 0.7.
    assert_eq!(ticks_of(&scene.2, near, StatusEffect::Speed), Some(2520));
    let mut scene = self::scene();
    let hit = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    let area = bottle_west_of(&scene.2, hit, 1.2);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, Some(hit), ctx);
    });
    assert_eq!(ticks_of(&scene.2, hit, StatusEffect::Speed), Some(3600));
  }

  #[test]
  fn r548_a_burst_reaches_4_blocks_sideways_and_2_up_and_down() {
    let normal = PotionTier::Normal;
    let quarter = Vec3::new(0.25, 0.25, 0.25);
    // The bottle's box `rise` blocks above the pig's box, over its
    // middle.
    let above = |rise: f64| {
      speed_after(normal, |pig| {
        let low = Vec3::new(8.375, pig.max.y + rise, 8.375);
        Aabb::new(low, low + quarter)
      })
    };
    // The bottle's box `off` blocks west and `off` blocks north of the
    // pig's box, level with its feet.
    let aside = |off: f64| {
      speed_after(normal, |pig| {
        let high =
          Vec3::new(pig.min.x - off, pig.min.y + 0.25, pig.min.z - off);
        Aabb::new(high - quarter, high)
      })
    };
    // 1.5 blocks above, p is 0.625.
    assert_eq!(above(1.5), Some(2250));
    // 2.5 blocks above is past the 2 blocks of the expansion, though it
    // is nearer than 4.
    assert_eq!(above(2.5), None);
    // 3 blocks off both ways lies inside the expansion, and its distance
    // squared is 18, which is not under 16.
    assert_eq!(aside(3.0), None);
    // 2 blocks off both ways: the distance is the root of 8.
    let p = 1.0 - 8.0_f64.sqrt() / 4.0;
    let want = (p * 3600.0 + 0.5).floor() as u32;
    assert_eq!(want, 1054);
    assert_eq!(aside(2.0), Some(want));
  }

  #[test]
  fn r548_instant_effects_act_at_the_strength_of_the_proximity() {
    let harming = splash(PotionBase::Harming, PotionTier::Normal);
    let healing = splash(PotionBase::Healing, PotionTier::Normal);
    let pig = MobKind::Pig;
    // A living creature: 6 points at a direct hit, 3 at two blocks.
    assert_eq!(health_after_burst(pig, 10.0, &harming, -0.1), 4.0);
    assert_eq!(health_after_burst(pig, 10.0, &harming, 2.0), 7.0);
    assert_eq!(health_after_burst(pig, 3.0, &healing, -0.1), 7.0);
    assert_eq!(health_after_burst(pig, 3.0, &healing, 2.0), 5.0);
    // Just inside 4 blocks the strength rounds to nothing.
    assert_eq!(health_after_burst(pig, 10.0, &harming, 3.99), 10.0);
  }

  #[test]
  fn r548_a_burst_turns_the_instant_effects_around_for_the_undead() {
    let harming = splash(PotionBase::Harming, PotionTier::Normal);
    let healing = splash(PotionBase::Healing, PotionTier::Normal);
    let zombie = MobKind::Zombie;
    assert!(Content::get().mob(zombie).undead);
    // Healing harms it by its own 4, and by 2 at two blocks.
    assert_eq!(health_after_burst(zombie, 20.0, &healing, -0.1), 16.0);
    assert_eq!(health_after_burst(zombie, 20.0, &healing, 2.0), 18.0);
    // Harming heals it by its own 6, and by 3 at two blocks.
    assert_eq!(health_after_burst(zombie, 10.0, &harming, -0.1), 16.0);
    assert_eq!(health_after_burst(zombie, 10.0, &harming, 2.0), 13.0);
  }

  #[test]
  fn r548_the_harm_of_a_burst_pushes_what_it_hurts_away_from_it() {
    let normal = PotionTier::Normal;
    let harming = splash(PotionBase::Harming, normal);
    let healing = splash(PotionBase::Healing, normal);
    // The bottle breaks half a block west, so the push goes east. Only
    // harm pushes: the pig is healed and the zombie is harmed by Healing.
    for (kind, bottle, push) in [
      (MobKind::Pig, &harming, HURT_KNOCKBACK),
      (MobKind::Pig, &healing, 0.0),
      (MobKind::Zombie, &healing, HURT_KNOCKBACK),
    ] {
      let mut scene = scene();
      let id = summon(&mut scene, kind, 8.5, 8.5);
      let area = bottle_west_of(&scene.2, id, 0.5);
      with_ctx(&mut scene, |store, ctx| {
        store.burst(bottle, area, None, ctx);
      });
      let v = scene.2.get(id).expect("alive").body.velocity;
      assert!((v.x - push).abs() < 1e-9, "{kind:?}: {v:?}");
      assert!(v.z.abs() < 1e-9, "{kind:?}: {v:?}");
    }
    // The player is pushed the same way.
    let mut scene = scene();
    let area = west_of(scene.1.body.aabb(), 0.5);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&harming, area, None, ctx);
    });
    // p is 0.875, and floor(0.875 x 6 + 0.5) is 5.
    assert_eq!(scene.1.health, 15.0);
    let v = scene.1.body.velocity;
    assert!((v.x - HURT_KNOCKBACK).abs() < 1e-9, "{v:?}");
    assert!(v.z.abs() < 1e-9, "{v:?}");
  }

  #[test]
  fn r548_a_kill_by_a_splash_potion_is_the_throwers() {
    let mut scene = scene();
    let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    set_health(&mut scene.2, pig, 3.0);
    let area = bottle_west_of(&scene.2, pig, -0.1);
    let harming = splash(PotionBase::Harming, PotionTier::Normal);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&harming, area, None, ctx);
    });
    assert_eq!(mob(&scene.2, pig).health, 0.0, "the pig is dead");
    let orbs = count(&scene.2, |kind| {
      matches!(kind, EntityKind::ExperienceOrb(_))
    });
    assert!(orbs >= 1, "a kill by the player's potion gives experience");
  }

  #[test]
  fn r548_a_thrown_splash_potion_bursts_on_the_thrower_too() {
    let mut scene = scene();
    let bottle = splash(PotionBase::Swiftness, PotionTier::Normal);
    // Thrown straight down from above the player's feet: it cannot strike
    // its thrower, so it breaks on the floor under the player.
    scene.2.throw_potion(
      ThrownKind::SplashPotion,
      bottle,
      Vec3::new(1.5, 65.5, 1.5),
      Vec3::new(0.0, -0.5, 0.0),
    );
    let events = run(&mut scene, 6);
    assert_eq!(breaks(&events), 1, "the bottle broke once");
    let flying = count(&scene.2, is_thrown);
    assert_eq!(flying, 0, "the bottle is used up");
    assert!(clouds(&scene.2).is_empty(), "a splash potion leaves no cloud");
    let speed = player_ticks(&scene.1, StatusEffect::Speed);
    assert_eq!(speed, Some(3600), "the thrower stands in the burst");
  }

  #[test]
  fn r548_a_spectator_and_the_dead_take_nothing_from_a_burst() {
    let bottle = splash(PotionBase::Swiftness, PotionTier::Normal);
    let feet_box = |scene: &Scene| scene.1.body.aabb();
    let mut scene = scene();
    scene.1.set_game_mode(GameMode::Spectator);
    let area = feet_box(&scene);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, None, ctx);
    });
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), None);
    let mut scene = self::scene();
    scene.1.dead = true;
    let area = feet_box(&scene);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, None, ctx);
    });
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), None);
    // A living survival player in the same place takes it.
    let mut scene = self::scene();
    let area = feet_box(&scene);
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&bottle, area, None, ctx);
    });
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), Some(3600));
  }

  #[test]
  fn r548_a_splashed_water_bottle_puts_out_the_burning() {
    let c = Content::get();
    let water = ItemStack::of(ItemKind::SplashPotion, 1, c);
    assert!(is_water(&water));
    let swift = splash(PotionBase::Swiftness, PotionTier::Normal);
    assert!(!is_water(&swift));
    for (bottle, left) in [(&water, 0), (&swift, 100)] {
      let mut scene = scene();
      let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
      scene.2.get_mut(pig).expect("alive").body.fire_ticks = 100;
      let area = bottle_west_of(&scene.2, pig, 1.0);
      with_ctx(&mut scene, |store, ctx| {
        store.burst(bottle, area, None, ctx);
      });
      let burning = scene.2.get(pig).expect("alive").body.fire_ticks;
      assert_eq!(burning, left);
    }
    // The player is put out too, and water gives no effect.
    let mut scene = scene();
    scene.1.body.fire_ticks = 60;
    let area = scene.1.body.aabb();
    with_ctx(&mut scene, |store, ctx| {
      store.burst(&water, area, None, ctx);
    });
    assert_eq!(scene.1.body.fire_ticks, 0);
    assert!(scene.1.effects.all().is_empty());
  }

  #[test]
  fn r548_a_thrown_splash_potion_bursts_on_what_it_strikes() {
    let mut scene = scene();
    let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    // The bottle flies east at the pig's side. In its second tick its
    // path enters the pig's box, 1.2 blocks from where the bottle is.
    scene.2.throw_potion(
      ThrownKind::SplashPotion,
      splash(PotionBase::Harming, PotionTier::Normal),
      Vec3::new(5.35, 64.3, 8.5),
      Vec3::new(1.5, 0.0, 0.0),
    );
    let events = run(&mut scene, 4);
    assert_eq!(breaks(&events), 1);
    let flying = count(&scene.2, is_thrown);
    assert_eq!(flying, 0, "the bottle is used up");
    // A direct hit has p of 1, so the pig takes all 6 points, though the
    // bottle stopped more than a block short of it.
    assert_eq!(mob(&scene.2, pig).health, 4.0);
  }

  #[test]
  fn r548_a_lingering_potion_leaves_a_cloud_and_applies_nothing_itself() {
    let mut scene = scene();
    let bottle = lingering(PotionBase::Swiftness, PotionTier::Normal);
    scene.2.throw_potion(
      ThrownKind::LingeringPotion,
      bottle.clone(),
      Vec3::new(1.5, 65.5, 1.5),
      Vec3::new(0.0, -0.5, 0.0),
    );
    let mut broke = 0;
    for _ in 0..10 {
      if !clouds(&scene.2).is_empty() {
        break;
      }
      broke += breaks(&run(&mut scene, 1));
    }
    assert_eq!(broke, 1, "the bottle broke on the floor");
    let cloud = only_cloud(&scene.2);
    assert_eq!(cloud.effects, bottle.potion_effects());
    assert_eq!(Some(cloud.color), bottle.potion_color());
    assert!(cloud.by_player);
    let at = clouds(&scene.2)[0].body.pos;
    assert!((at.x - 1.5).abs() < 1e-6 && (at.z - 1.5).abs() < 1e-6);
    assert!((at.y - 64.0).abs() < 1e-6, "on the floor: {at:?}");
    // The impact itself gives nothing, and the cloud waits 10 ticks.
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), None);
    run(&mut scene, 9);
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), None);
    run(&mut scene, 1);
    // One use gives a quarter of the 3:00.
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), Some(900));
  }

  #[test]
  fn r548_a_cloud_waits_then_is_used_up_half_a_block_a_use() {
    let mut scene = scene();
    let healing = lingering(PotionBase::Healing, PotionTier::Normal);
    let cloud = EffectCloud::of_potion(&healing, true);
    // The player stands in the middle of the cloud and is not ticked, so
    // each use shows as 2 points of health: half of Instant Health's 4.
    scene.1.health = 5.0;
    let feet = scene.1.body.pos;
    scene.2.leave_cloud(cloud, feet);
    run(&mut scene, 9);
    assert_eq!(scene.1.health, 5.0, "nothing during the wait");
    // A save in the wait clears the marks of the changed chunks.
    scene.2.take_dirty_chunks();
    run(&mut scene, 1);
    assert_eq!(scene.1.health, 7.0, "the first use, at tick 10");
    assert_eq!(only_cloud(&scene.2).uses, 1);
    let home = ChunkPos::new(0, 0);
    let dirty = scene.2.take_dirty_chunks();
    assert!(dirty.contains(&home), "a use is saved with its chunk (R70)");
    let width = clouds(&scene.2)[0].body.params.width;
    assert!((width - 5.0).abs() < 1e-9, "radius 2.5 after one use");
    // It checks every 5 ticks, and the same thing only after 20.
    run(&mut scene, 19);
    assert_eq!(scene.1.health, 7.0, "not again within 20 ticks");
    run(&mut scene, 1);
    assert_eq!(scene.1.health, 9.0, "the second use, at tick 30");
    run(&mut scene, 40);
    assert_eq!(scene.1.health, 13.0, "two more, at ticks 50 and 70");
    run(&mut scene, 19);
    assert_eq!(only_cloud(&scene.2).uses, 4, "still there at tick 89");
    // The fifth use leaves a radius of 0.1, under half a block: gone.
    run(&mut scene, 1);
    assert_eq!(scene.1.health, 15.0);
    assert!(clouds(&scene.2).is_empty(), "used up at tick 90");
  }

  #[test]
  fn r548_an_unused_cloud_shrinks_with_time_and_goes() {
    let mut scene = scene();
    let swift = lingering(PotionBase::Swiftness, PotionTier::Normal);
    let cloud = EffectCloud::of_potion(&swift, true);
    // Nobody is near: the player stands 12 blocks away.
    scene.2.leave_cloud(cloud, Vec3::new(10.5, 64.0, 10.5));
    run(&mut scene, 110);
    let width = clouds(&scene.2)[0].body.params.width;
    assert!((width - 5.0).abs() < 1e-9, "0.005 a tick for 100 ticks");
    run(&mut scene, 395);
    // At tick 505 the radius is 0.525.
    let width = clouds(&scene.2)[0].body.params.width;
    assert!((width - 1.05).abs() < 1e-9, "the width is {width}");
    assert_eq!(only_cloud(&scene.2).uses, 0);
    // It falls below half a block at tick 511.
    run(&mut scene, 10);
    assert!(clouds(&scene.2).is_empty(), "gone by tick 515");
    assert_eq!(player_ticks(&scene.1, StatusEffect::Speed), None);
  }

  #[test]
  fn r548_a_cloud_reaches_to_its_radius_and_shrinks_at_each_use() {
    let mut scene = scene();
    // Three pigs: in the middle, 2.7 blocks east and 2.2 blocks south.
    let a = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    let b = summon(&mut scene, MobKind::Pig, 11.2, 8.5);
    let c = summon(&mut scene, MobKind::Pig, 8.5, 10.7);
    let swift = lingering(PotionBase::Swiftness, PotionTier::Normal);
    let mut cloud = EffectCloud::of_potion(&swift, true);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut body = Body::new(feet, EffectCloud::body_params(3.0));
    let speed = StatusEffect::Speed;
    // Tick 10: the middle pig is used first and the radius falls to 2.5,
    // so the pig at 2.7 is out of reach and the one at 2.2 is in.
    let gone = with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 10, ctx)
    });
    assert!(!gone);
    assert_eq!(cloud.uses, 2);
    assert_eq!(ticks_of(&scene.2, a, speed), Some(900));
    assert_eq!(ticks_of(&scene.2, b, speed), None);
    assert_eq!(ticks_of(&scene.2, c, speed), Some(900));
    assert!((body.params.width - 4.0).abs() < 1e-9, "radius 2.0");
    // Tick 15: nobody new is in reach, and the middle pig must wait.
    with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 15, ctx)
    });
    assert_eq!(cloud.uses, 2);
    // Tick 30: 20 ticks after its first use the middle pig is used again.
    with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 30, ctx)
    });
    assert_eq!(cloud.uses, 3);
    // A tick that is no check does nothing, whoever stands inside.
    with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 52, ctx)
    });
    assert_eq!(cloud.uses, 3);
  }

  #[test]
  fn r548_a_cloud_reaches_only_what_stands_in_its_height() {
    let swift = lingering(PotionBase::Swiftness, PotionTier::Normal);
    // The uses of a fresh cloud whose bottom is at `y`, after its first
    // check, with a pig on the floor under its middle.
    let uses_at = |y: f64| {
      let mut scene = scene();
      summon(&mut scene, MobKind::Pig, 8.5, 8.5);
      let mut cloud = EffectCloud::of_potion(&swift, true);
      let feet = Vec3::new(8.5, y, 8.5);
      let mut body = Body::new(feet, EffectCloud::body_params(3.0));
      with_ctx(&mut scene, |store, ctx| {
        store.step_cloud(&mut cloud, &mut body, 10, ctx)
      });
      cloud.uses
    };
    assert_eq!(uses_at(64.0), 1, "on the floor");
    assert_eq!(uses_at(64.6), 1, "the pig's back reaches into it");
    assert_eq!(uses_at(66.0), 0, "above the pig");
    assert_eq!(uses_at(63.0), 0, "below the floor");
  }

  #[test]
  fn r548_a_cloud_gives_half_an_instant_effect_and_minds_the_undead() {
    let mut scene = scene();
    let zombie = summon(&mut scene, MobKind::Zombie, 8.5, 8.5);
    let pig = summon(&mut scene, MobKind::Pig, 9.5, 8.5);
    set_health(&mut scene.2, zombie, 20.0);
    set_health(&mut scene.2, pig, 5.0);
    let healing = lingering(PotionBase::Healing, PotionTier::Normal);
    let mut cloud = EffectCloud::of_potion(&healing, true);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut body = Body::new(feet, EffectCloud::body_params(3.0));
    with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 10, ctx)
    });
    assert_eq!(cloud.uses, 2);
    assert_eq!(mob(&scene.2, zombie).health, 18.0, "half of 4 as harm");
    assert_eq!(mob(&scene.2, pig).health, 7.0, "half of 4 as healing");
    // Poison from a cloud is not kept on the undead, and is on a pig.
    let poison = lingering(PotionBase::Poison, PotionTier::Normal);
    let mut cloud = EffectCloud::of_potion(&poison, true);
    with_ctx(&mut scene, |store, ctx| {
      store.step_cloud(&mut cloud, &mut body, 10, ctx)
    });
    assert_eq!(cloud.uses, 1, "the zombie is skipped and uses nothing up");
    let kept = StatusEffect::Poison;
    assert_eq!(ticks_of(&scene.2, zombie, kept), None);
    assert_eq!(ticks_of(&scene.2, pig, kept), Some(225), "900 by 0.25");
  }

  #[test]
  fn r548_a_tipped_arrow_gives_an_eighth_of_the_time() {
    let mut scene = scene();
    let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    set_health(&mut scene.2, pig, 1.0);
    let owner = Some(EntityId::PLAYER);
    let shot = |tip: ItemStack| {
      Arrow::new(owner, true, false, true, false).with_tip(tip)
    };
    let swift = shot(tipped(PotionBase::Swiftness, PotionTier::Normal));
    let poison = shot(tipped(PotionBase::Poison, PotionTier::Long));
    let heal = shot(tipped(PotionBase::Healing, PotionTier::Strong));
    let plain = Arrow::new(owner, true, false, true, false);
    with_ctx(&mut scene, |store, ctx| {
      store.give_tip(pig, &plain, ctx);
    });
    assert!(mob(&scene.2, pig).effects.all().is_empty(), "a plain arrow");
    with_ctx(&mut scene, |store, ctx| {
      store.give_tip(pig, &swift, ctx);
      store.give_tip(pig, &poison, ctx);
      store.give_tip(pig, &heal, ctx);
    });
    // 3600 and 1800 ticks at 0.125.
    assert_eq!(ticks_of(&scene.2, pig, StatusEffect::Speed), Some(450));
    assert_eq!(ticks_of(&scene.2, pig, StatusEffect::Poison), Some(225));
    // An instant effect acts once in full: Instant Health II heals 8.
    assert_eq!(mob(&scene.2, pig).health, 9.0);
  }

  /// The arrow of a creature that flies from the east at the player's chest,
  /// one block a tick, with the damage number 3: it deals 3 on Normal
  /// (R690).
  fn at_his_chest(tip: Option<ItemStack>) -> MobShot {
    MobShot {
      from: Vec3::new(5.5, 65.05, 1.5),
      velocity: Vec3::new(-1.0, 0.0, 0.0),
      base: 3.0,
      power: 0,
      punch: 0,
      flame: false,
      tip,
    }
  }

  #[test]
  fn r548_a_creatures_tipped_arrow_hurts_and_doses_the_player() {
    let mut scene = scene();
    let slow = tipped(PotionBase::Slowness, PotionTier::Normal);
    scene.2.shoot_mob_arrow(at_his_chest(Some(slow)), EntityId(99));
    run(&mut scene, 8);
    assert!(scene.2.is_empty(), "the arrow is removed by its hit");
    assert_eq!(scene.1.health, 17.0, "the arrow's own 3 points");
    // 1800 ticks at one eighth.
    let slow = player_ticks(&scene.1, StatusEffect::Slowness);
    assert_eq!(slow, Some(225));
    // A plain arrow of the same shot gives no effect.
    let mut scene = self::scene();
    scene.2.shoot_mob_arrow(at_his_chest(None), EntityId(99));
    run(&mut scene, 8);
    assert_eq!(scene.1.health, 17.0);
    assert!(scene.1.effects.all().is_empty());
  }

  #[test]
  fn r548_the_harm_of_a_tipped_arrow_meets_the_window_of_its_hit() {
    let mut scene = scene();
    let harm = tipped(PotionBase::Harming, PotionTier::Strong);
    scene.2.shoot_mob_arrow(at_his_chest(Some(harm)), EntityId(99));
    run(&mut scene, 8);
    // The arrow deals 3 and opens the window, in which only the excess of
    // a stronger blow counts: 9 of the 12 points of Instant Damage II.
    assert_eq!(scene.1.health, 8.0, "12 points in all");
    assert!(scene.1.effects.all().is_empty(), "it acts once");
  }

  #[test]
  fn r548_the_players_tipped_arrow_doses_the_creature_it_hurts() {
    let mut scene = scene();
    let pig = summon(&mut scene, MobKind::Pig, 8.5, 8.5);
    // At 3 blocks a tick the first tick's path reaches the pig, whose side
    // is 2.45 blocks away; the aim strays there by less than 0.05.
    let shot = BowShot {
      pos: Vec3::new(5.6, 64.45, 8.5),
      velocity: Vec3::new(3.0, 0.0, 0.0),
      critical: false,
      power: 0,
      punch: 0,
      flame: false,
      pickup: true,
    };
    let mut rng = Rng::new(4);
    let slow = tipped(PotionBase::Slowness, PotionTier::Normal);
    scene.2.shoot_tipped_bow(&shot, slow, &mut rng);
    run(&mut scene, 1);
    assert_eq!(scene.2.ids(), vec![pig], "the arrow is removed");
    // The arrow deals 6, or 7 when its speed rounds just above 3.
    let left = mob(&scene.2, pig).health;
    assert!((3.0..=4.0).contains(&left), "{left} points are left");
    // 1800 ticks at one eighth.
    assert_eq!(ticks_of(&scene.2, pig, StatusEffect::Slowness), Some(225));
  }

  #[test]
  fn r548_the_players_tipped_arrow_is_picked_up_as_the_same_arrow() {
    let mut scene = scene();
    let tip = tipped(PotionBase::Weakness, PotionTier::Long);
    let shot = BowShot {
      pos: Vec3::new(1.5, 65.5, 1.5),
      velocity: Vec3::new(0.0, -1.0, 0.0),
      critical: false,
      power: 0,
      punch: 0,
      flame: false,
      pickup: true,
    };
    let mut rng = Rng::new(3);
    let id = scene.2.shoot_tipped_bow(&shot, tip.clone(), &mut rng);
    match &scene.2.get(id).expect("the arrow flies").kind {
      EntityKind::Arrow(arrow) => assert_eq!(arrow.tip, Some(tip.clone())),
      other => panic!("an arrow is expected, not {other:?}"),
    }
    // It sticks in the floor under the player, who takes it at once.
    run(&mut scene, 4);
    assert!(scene.2.is_empty(), "the stuck arrow is picked up");
    assert_eq!(scene.1.inventory.slot(0), Some(&tip));
    let plain = Content::get().items.id(ItemKind::Arrow);
    assert_eq!(scene.1.inventory.count(plain), 0, "no plain arrow");
  }

  #[test]
  fn r548_a_creeper_that_carries_effects_leaves_a_cloud_of_them() {
    let mut scene = scene();
    let creeper = summon(&mut scene, MobKind::Creeper, 8.5, 8.5);
    let lit = scene.2.mob_mut(creeper).expect("a creeper");
    lit.effects.add(EffectInstance::timed(StatusEffect::Speed, 1, 400));
    lit.forced = true;
    lit.swell = 29;
    let events = run(&mut scene, 1);
    let blasts = events
      .iter()
      .filter(|event| matches!(event, EntityEvent::Exploded(_)))
      .count();
    assert_eq!(blasts, 1, "the creeper blew up");
    let cloud = only_cloud(&scene.2);
    assert!(!cloud.by_player);
    assert_eq!(cloud.effects.len(), 1);
    let carried = cloud.effects[0];
    assert_eq!(carried.effect, StatusEffect::Speed);
    assert_eq!(carried.amplifier, 1);
    // The time it had left: the tick of the blast may have taken one.
    assert!((399..=400).contains(&carried.ticks), "{}", carried.ticks);
    let at = clouds(&scene.2)[0].body.pos;
    assert!((at.x - 8.5).abs() < 0.01 && (at.z - 8.5).abs() < 0.01);
    // A use of it gives a quarter of that time.
    let dose = Dose::cloud(&carried);
    assert!(matches!(dose, Dose::Timed { amplifier: 1, .. }));
  }

  #[test]
  fn r548_a_creeper_without_effects_leaves_no_cloud() {
    let mut scene = scene();
    let creeper = summon(&mut scene, MobKind::Creeper, 8.5, 8.5);
    let lit = scene.2.mob_mut(creeper).expect("a creeper");
    lit.forced = true;
    lit.swell = 29;
    let events = run(&mut scene, 1);
    let blew = events
      .iter()
      .any(|event| matches!(event, EntityEvent::Exploded(_)));
    assert!(blew, "the creeper blew up");
    assert!(clouds(&scene.2).is_empty());
  }

  #[test]
  fn r548_the_chunk_blob_keeps_a_bottle_a_tipped_arrow_and_a_cloud() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    store.throw_potion(
      ThrownKind::LingeringPotion,
      lingering(PotionBase::Poison, PotionTier::Strong),
      Vec3::new(4.5, 68.0, 4.5),
      Vec3::new(0.1, 0.2, 0.3),
    );
    let slow = tipped(PotionBase::Slowness, PotionTier::Strong);
    let shot = MobShot {
      from: Vec3::new(6.5, 68.25, 6.5),
      velocity: Vec3::ZERO,
      ..at_his_chest(Some(slow))
    };
    store.shoot_mob_arrow(shot, EntityId(99));
    let turtle = lingering(PotionBase::TurtleMaster, PotionTier::Long);
    let cloud = EffectCloud::of_potion(&turtle, true);
    store.leave_cloud(cloud, Vec3::new(8.5, 64.0, 8.5));
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut loaded = EntityStore::new(content);
    let mut ctx = DecodeContext::new(content);
    loaded.load_chunk(&blob, &mut ctx).expect("the blob loads");
    assert_eq!(loaded.ids(), store.ids());
    for id in store.ids() {
      let was = store.get(id).expect("saved");
      let is = loaded.get(id).expect("loaded");
      assert_eq!(is.body, was.body, "{:?}", was.kind);
      match (&was.kind, &is.kind) {
        // A creature's arrow comes back without its owner. Its tip and its
        // damage number are kept (R690).
        (EntityKind::Arrow(a), EntityKind::Arrow(b)) => {
          assert!(a.tip.is_some() && a.base.is_some());
          assert_eq!((&b.tip, b.base), (&a.tip, a.base));
        }
        (a, b) => assert_eq!(b, a),
      }
    }
    assert_eq!(clouds(&loaded).len(), 1);
  }

  #[test]
  fn r548_a_cloud_presses_no_plate_and_is_no_target() {
    let mut scene = scene();
    let swift = lingering(PotionBase::Swiftness, PotionTier::Normal);
    let cloud = EffectCloud::of_potion(&swift, true);
    let id = scene.2.leave_cloud(cloud, Vec3::new(8.5, 64.0, 8.5));
    assert!(scene.2.occupant_boxes().is_empty(), "it has no weight");
    let from = Vec3::new(8.5, 66.0, 8.5);
    let to = Vec3::new(8.5, 63.0, 8.5);
    assert!(scene.2.raycast(from, to).is_none(), "nothing to hit");
    assert!(scene.2.get(id).is_some());
    // A pearl beside it still counts for the plates.
    scene.2.shoot_pearl(Vec3::new(4.5, 66.0, 4.5), Vec3::ZERO);
    assert_eq!(scene.2.occupant_boxes().len(), 1);
  }

  #[test]
  fn r603_all_but_a_cloud_occupies_its_cell() {
    let mut scene = scene();
    let at = Vec3::new(8.5, 64.0, 8.5);
    let cell = Aabb::of_body(at, 1.0, 1.0);
    let swift = lingering(PotionBase::Swiftness, PotionTier::Normal);
    scene.2.leave_cloud(EffectCloud::of_potion(&swift, true), at);
    assert!(!scene.2.occupied(cell), "a cloud has no weight");
    scene.2.shoot_pearl(Vec3::new(10.5, 64.5, 8.5), Vec3::ZERO);
    assert!(!scene.2.occupied(cell), "the pearl is two cells away");
    scene.2.shoot_pearl(Vec3::new(8.5, 64.5, 8.5), Vec3::ZERO);
    assert!(scene.2.occupied(cell));
  }
}
