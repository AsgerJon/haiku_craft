//! EntityStore: every non-player entity of the session, keyed by id.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashSet};

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, DecodeContext,
  ItemKind, LootItem, MobKind, SpawnCategory, ThrownKind,
};
use haiku_core::{
  Aabb, BinReader, BinWriter, BlockPos, ChunkPos, CodecError, EntityId, Rng,
  Vec3,
};
use haiku_items::{Hand, ItemStack, TradeList};
use haiku_player::{
  Body, EntityTarget, GameMode, HurtOutcome, MeleeHit, Player,
};
use haiku_world::{
  BlockHit, Difficulty, ExplosionPlan, SetBlockFlags, World,
};

use crate::arrow::{Arrow, ARROW_RULES, FLAME_TICKS};
use crate::ender_pearl::{EnderPearl, PearlStep, ARRIVAL_DAMAGE};
use crate::entity::Entity;
use crate::entity_event::EntityEvent;
use crate::entity_kind::EntityKind;
use crate::projectile::{fly, FlightStep};
use crate::experience_orb::{ExperienceOrb, GROUP_LIMIT, SCAN_INTERVAL};
use crate::falling_block::FallingBlock;
use crate::item_entity::{kind_at, ItemEntity};
use crate::kill_context::KillContext;
use crate::lightning_bolt::{LightningBolt, DAMAGE, FIRE_TICKS};
use crate::mob::{Mob, HORSE_TEMPER_MAX};
use crate::mob_tick_context::MobTickContext;
use crate::primed_tnt::PrimedTnt;
use crate::spawn_reason::SpawnReason;
use crate::summon_error::SummonError;
use crate::thrown::{Thrown, WIND_CHARGE_RADIUS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Within this distance a mob is never removed for distance (L3309).
const SAFE_DISTANCE: f64 = 32.0;

/// Idle ticks a mob must exceed to despawn past the safe distance (L3458).
const IDLE_LIMIT: u32 = 600;

/// Chance per tick of despawning past the safe distance, 1 in 800 (L3458).
const DESPAWN_ROLL: f64 = 1.0 / 800.0;

/// One full turn in degrees, a unit (structural, R108).
const FULL_TURN_DEGREES: f32 = 360.0;

/// Share of the horizontal velocity kept after a hit (L4736).
const PUSH_HALVING: f64 = 0.5;

/// Highest vertical velocity a hit gives on the ground (L4736).
const PUSH_LIFT_CAP: f64 = 0.4;

/// Radius in which a strike picks a living target, in blocks (L261).
const CANDIDATE_RADIUS: f64 = 3.0;

/// Durability one use of flint and steel, or of shears, costs (L2113).
const USE_WEAR: u16 = 1;

/// Odds that a thrown Egg hatches a Chicken: 1 in 8 (L3842, inferred from
/// the constant 8; R367).
const HATCH_ROLL: u32 = 8;

/// Odds that a hatch makes four Chickens rather than one: 1 in 32 (L3842,
/// inferred from the constant 32; R367).
const FOUR_ROLL: u32 = 32;

/// Fewest experience points an Experience Bottle releases (APPROX: the
/// spec gives no amount, so 3 to 11 is ours, as the game's usual spread).
const BOTTLE_XP_MIN: u32 = 3;

/// The spread of an Experience Bottle's points: 9 values from the minimum,
/// so 3 to 11 (APPROX, as `BOTTLE_XP_MIN`).
const BOTTLE_XP_SPAN: u32 = 9;

/// Knockback of a Snowball's hit, in blocks per tick (APPROX: the spec
/// gives knockback but no strength, own).
const SNOWBALL_KNOCKBACK: f64 = 0.4;

/// Push of a Wind Charge's burst at its centre, in blocks per tick
/// (APPROX: the spec gives the radius and no strength, own). It falls to
/// 0 at the radius.
const WIND_PUSH: f64 = 1.0;

/// Widest gap between two lovers that breed, in blocks (APPROX: the spec
/// says only "close to each other", so 8 blocks is ours, R432).
const BREED_RANGE: f64 = 8.0;

/// Fewest experience points a breeding gives (L3611).
const BREED_XP_MIN: i32 = 1;

/// Most experience points a breeding gives (L3611).
const BREED_XP_MAX: i32 = 7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every non-player entity of the session (architecture 3.7).
///
/// Entities live in a map keyed by `EntityId`, so iteration is in id
/// order. Every add, remove, and chunk change records the chunk as
/// dirty (R70).
#[derive(Clone, Debug, PartialEq)]
pub struct EntityStore {
  /// The catalog, kept for the life of the store (section 3.0).
  content: &'static Content,
  /// The entities, in id order.
  entities: BTreeMap<EntityId, Entity>,
  /// The reason each live mob was spawned with.
  reasons: BTreeMap<EntityId, SpawnReason>,
  /// Chunks whose saved entities changed since the last take (R70).
  dirty: HashSet<ChunkPos>,
  /// The next id to hand out; ids start at 1 (architecture 4.5).
  next_id: u32,
  /// Events that hurts raised outside `tick`, handed on by `take_events`
  /// or by the next tick (R386).
  pending: Vec<EntityEvent>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// An empty store whose first id is 1.
  pub fn new(content: &'static Content) -> EntityStore {
    EntityStore {
      content,
      entities: BTreeMap::new(),
      reasons: BTreeMap::new(),
      dirty: HashSet::new(),
      next_id: 1,
      pending: Vec::new(),
    }
  }

  /// Adds a mob or other entity and returns its new id.
  ///
  /// The chunk of the feet is marked dirty (R70).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn spawn(
    &mut self,
    kind: EntityKind,
    body: Body,
    why: SpawnReason,
  ) -> EntityId {
    self.add(kind, body, Some(why))
  }

  /// Summons a mob with its feet at `feet`, facing a random direction.
  ///
  /// Checks only the world height, the loaded chunk, and the body's own
  /// space against solid blocks (L3333). Light and biome rules belong to
  /// the spawner, so command and spawn egg summons skip them (L3462).
  /// Entities do not block a summon (APPROX, no overlap rule in the
  /// spec text).
  ///
  /// # Errors
  ///
  /// `SummonError::OutOfWorld` when the feet block lies outside the
  /// dimension height, `SummonError::ChunkNotLoaded` when its chunk is
  /// not loaded, and `SummonError::Obstructed` when the body would
  /// overlap a solid block.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`, as in `spawn`.
  pub fn summon(
    &mut self,
    mob: MobKind,
    feet: Vec3,
    why: SpawnReason,
    w: &World,
    rng: &mut Rng,
  ) -> Result<EntityId, SummonError> {
    let def = self.content.mob(mob);
    let at = BlockPos::containing(feet);
    if !w.dimension.heights.contains_y(at.y) {
      return Err(SummonError::OutOfWorld);
    }
    if w.chunk(at.chunk()).is_none() {
      return Err(SummonError::ChunkNotLoaded);
    }
    let area = Aabb::of_body(feet, def.width, def.height);
    if !w.collisions(area).is_empty() {
      return Err(SummonError::Obstructed);
    }
    let yaw = rng.next_f32() * FULL_TURN_DEGREES;
    let mut body = Body::new(feet, Mob::body_params(def));
    body.yaw = yaw;
    body.prev_yaw = yaw;
    let state = Mob::new(mob, self.content, rng);
    Ok(self.spawn(EntityKind::Mob(state), body, why))
  }

  /// Adds an arrow flying from `pos` at `velocity` and returns its id.
  ///
  /// An arrow owned by the player can be picked up again, and one owned
  /// by a mob cannot (APPROX: the spec gives no owner rule for mobs).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_arrow(
    &mut self,
    pos: Vec3,
    velocity: Vec3,
    critical: bool,
    owner: Option<EntityId>,
  ) -> EntityId {
    let owner_is_player = owner == Some(EntityId::PLAYER);
    let arrow =
      Arrow::new(owner, owner_is_player, critical, owner_is_player, false);
    let mut body = Body::new(pos, Arrow::body_params());
    body.velocity = velocity;
    self.add(EntityKind::Arrow(arrow), body, None)
  }

  /// Adds a thrown ender pearl that flies at `velocity` from `pos`
  /// (L3843). Its owner is the player, who it teleports on arrival.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_pearl(&mut self, pos: Vec3, velocity: Vec3) -> EntityId {
    let mut body = Body::new(pos, EnderPearl::body_params());
    body.velocity = velocity;
    self.add(EntityKind::EnderPearl(EnderPearl::thrown()), body, None)
  }

  /// Adds a thrown item of `kind` that flies at `velocity` from `pos`
  /// (R367). The player owns it, since the player is the only thrower.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_thrown(
    &mut self,
    kind: ThrownKind,
    pos: Vec3,
    velocity: Vec3,
  ) -> EntityId {
    let mut body = Body::new(pos, Thrown::body_params(kind));
    body.velocity = velocity;
    self.add(EntityKind::Thrown(Thrown::new(kind)), body, None)
  }

  /// Adds a dropped item stack that flies at `velocity` from `pos`.
  ///
  /// `thrower` holds the item from being picked up again, and the
  /// player is the thrower of a player's throw (Spec 8.10.1).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn throw_item(
    &mut self,
    stack: ItemStack,
    pos: Vec3,
    velocity: Vec3,
    thrower: Option<EntityId>,
  ) -> EntityId {
    let item = ItemEntity::new(stack, thrower);
    let mut body = Body::new(pos, ItemEntity::body_params());
    body.velocity = velocity;
    self.add(EntityKind::Item(item), body, None)
  }

  /// Adds primed TNT over the block at `pos` and returns its id.
  ///
  /// The fuse is the default one, or a chain fuse when `chained`, and
  /// the TNT launches with a random velocity (L2114, L3824, 5.6.4).
  /// The caller has already removed the block.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn prime_tnt(
    &mut self,
    pos: BlockPos,
    chained: bool,
    rng: &mut Rng,
  ) -> EntityId {
    let tnt = PrimedTnt::primed(chained, rng);
    let mut body = Body::new(block_feet(pos), PrimedTnt::body_params());
    body.velocity = PrimedTnt::launch_velocity(rng);
    self.add(EntityKind::PrimedTnt(tnt), body, None)
  }

  /// The entity with `id`, if it is live.
  pub fn get(&self, id: EntityId) -> Option<&Entity> {
    self.entities.get(&id)
  }

  /// The entity with `id` for mutation, if it is live.
  pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
    self.entities.get_mut(&id)
  }

  /// Removes the entity with `id` and marks its chunk dirty (R70).
  pub fn remove(&mut self, id: EntityId) -> Option<Entity> {
    let removed = self.entities.remove(&id)?;
    self.dirty.insert(removed.chunk());
    self.reasons.remove(&id);
    Some(removed)
  }

  /// The ids of all live entities, in ascending order.
  pub fn ids(&self) -> Vec<EntityId> {
    self.entities.keys().copied().collect()
  }

  /// The number of live entities.
  pub fn len(&self) -> usize {
    self.entities.len()
  }

  /// Whether no entity is live.
  pub fn is_empty(&self) -> bool {
    self.entities.is_empty()
  }

  /// The number of mobs of `category` in the whole store.
  ///
  /// # Panics
  ///
  /// When the count does not fit in `u32`, which needs over four
  /// billion entities.
  pub fn count(&self, category: SpawnCategory) -> u32 {
    let n = self
      .entities
      .values()
      .filter(|e| self.category_of(e) == Some(category))
      .count();
    u32::try_from(n).expect("entity count fits u32")
  }

  /// Why the live mob `id` was spawned, if it is live and was spawned.
  ///
  /// Mobs read from a chunk blob have no reason (R105).
  pub fn reason(&self, id: EntityId) -> Option<SpawnReason> {
    self.reasons.get(&id).copied()
  }

  /// The chunks whose saved entities changed, sorted, and clears them.
  ///
  /// Architecture R70: a later save marks these chunks dirty before it
  /// captures them.
  pub fn take_dirty_chunks(&mut self) -> Vec<ChunkPos> {
    let mut chunks: Vec<ChunkPos> = self.dirty.drain().collect();
    chunks.sort_by_key(|c| (c.x, c.z));
    chunks
  }

  /// The number of mobs of `category` whose feet lie in `chunks`.
  pub(crate) fn count_in(
    &self,
    category: SpawnCategory,
    chunks: &HashSet<ChunkPos>,
  ) -> u64 {
    let n = self
      .entities
      .values()
      .filter(|e| self.category_of(e) == Some(category))
      .filter(|e| chunks.contains(&e.chunk()))
      .count();
    u64::try_from(n).expect("entity count fits u64")
  }

  /// The entity that a ray from `from` to `to` hits first.
  ///
  /// Only living mobs can be hit (architecture 3.7). The result is the
  /// nearest hit along the ray, with its distance from `from`.
  pub fn raycast(&self, from: Vec3, to: Vec3) -> Option<EntityTarget> {
    let len = (to - from).length();
    let mut best: Option<EntityTarget> = None;
    for entity in self.entities.values() {
      if !is_living_mob(entity) {
        continue;
      }
      let aabb = entity.body.aabb();
      let Some((t, _)) = aabb.ray(from, to) else {
        continue;
      };
      let distance = t * len;
      if best.as_ref().is_none_or(|b| distance < b.distance) {
        best = Some(EntityTarget {
          id: entity.id,
          point: from + (to - from) * t,
          distance,
          aabb,
          living: true,
        });
      }
    }
    best
  }

  /// The boxes of living mobs that overlap `area`, in id order.
  pub fn boxes_in(&self, area: Aabb) -> Vec<Aabb> {
    self
      .entities
      .values()
      .filter(|e| is_living_mob(e))
      .map(|e| e.body.aabb())
      .filter(|b| b.intersects(&area))
      .collect()
  }

  /// The ids of the item entities whose box overlaps `area`, in id order
  /// (R308). A hopper takes its items from these.
  pub fn item_ids_in(&self, area: Aabb) -> Vec<EntityId> {
    self
      .entities
      .iter()
      .filter(|(_, e)| matches!(e.kind, EntityKind::Item(_)))
      .filter(|(_, e)| e.body.aabb().intersects(&area))
      .map(|(&id, _)| id)
      .collect()
  }

  /// Takes one item from the item entity `id` (R308). Its stack gives one
  /// item up, and the entity is removed when that item was the last one.
  /// Returns `None` when `id` is not an item entity. The chunk is marked
  /// dirty, since the stack changed.
  pub fn take_one_item(&mut self, id: EntityId) -> Option<ItemStack> {
    let entity = self.entities.get_mut(&id)?;
    let chunk = entity.chunk();
    let EntityKind::Item(item) = &mut entity.kind else {
      return None;
    };
    let last = item.stack.count == 1;
    let one = if last {
      item.stack.clone()
    } else {
      item.stack.split(1)
    };
    if last {
      self.remove(id);
    } else {
      self.dirty.insert(chunk);
    }
    Some(one)
  }

  /// The box of every entity, in id order, with whether it is a living
  /// mob. Items, projectiles, and the other non-mob entities are not living
  /// (R302: a stone pressure plate ignores them).
  pub fn occupant_boxes(&self) -> Vec<(Aabb, bool)> {
    self
      .entities
      .values()
      .map(|e| (e.body.aabb(), is_living_mob(e)))
      .collect()
  }

  /// Whether a hostile living mob overlaps `area` (Spec 9.8.2).
  pub fn monsters_near(&self, area: Aabb) -> bool {
    self.entities.values().any(|e| {
      is_living_mob(e)
        && self.is_hostile(e)
        && e.body.aabb().intersects(&area)
    })
  }

  /// Applies `amount` damage from `src` to the mob `id`.
  ///
  /// When the blow kills, the mob's loot and experience fall where it
  /// stood (Spec 8.6). Returns None when `id` is not a live mob or the
  /// damage window refuses the blow.
  ///
  /// # Panics
  ///
  /// When `amount` is NaN, through the mob's damage window.
  pub fn hurt(
    &mut self,
    id: EntityId,
    src: &DamageSource,
    amount: f32,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<HurtOutcome> {
    let content = self.content;
    let entity = self.entities.get_mut(&id)?;
    let on_fire = entity.body.fire_ticks > 0;
    let pos = entity.body.pos;
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return None;
    };
    let kind = mob.kind;
    let outcome = mob.hurt(src, amount, content)?;
    let mut loot = Vec::new();
    let mut xp = 0;
    if outcome.killed {
      let kill = KillContext::of(mob, src, on_fire);
      loot = mob.loot(kill, content, ctx.rng);
      xp = mob.experience(kill, content, ctx.rng);
    }
    self.dirty.insert(BlockPos::containing(pos).chunk());
    // R386: a blow that dealt health plays the mob's hurt voice, and a
    // killing blow plays its death voice instead (APPROX).
    if outcome.killed {
      self.drop_stacks(pos, loot, ctx.rng);
      self.drop_xp(pos, xp);
      self.pending.push(EntityEvent::MobDied { kind, pos });
    } else if outcome.dealt > 0.0 {
      self.pending.push(EntityEvent::MobHurt { kind, pos });
    }
    Some(outcome)
  }

  /// Applies a player's melee hit to the mob `id` and pushes it back.
  ///
  /// The push runs from the player toward the mob, as a player's
  /// knockback does (L4736). The Smite and Bane of Arthropods points
  /// for the mob's kind are added to the damage (R335). Returns None as
  /// `hurt` does.
  ///
  /// # Panics
  ///
  /// When `hit.damage` is NaN, through `hurt`.
  pub fn melee(
    &mut self,
    id: EntityId,
    hit: &MeleeHit,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<HurtOutcome> {
    let bonus = match self.entities.get(&id).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => {
        let def = self.content.mob(mob.kind);
        hit.victim_bonus(def.undead, def.arthropod)
      }
      _ => 0.0,
    };
    let outcome = self.hurt(id, &hit.source, hit.damage + bonus, ctx)?;
    let from = ctx.player.body.pos;
    if let Some(entity) = self.entities.get_mut(&id) {
      let dx = entity.body.pos.x - from.x;
      let dz = entity.body.pos.z - from.z;
      push_mob(&mut entity.body, f64::from(hit.knockback), dx, dz);
    }
    Some(outcome)
  }

  /// Applies the item in `hand` to the mob `id`, when the pair has a use.
  ///
  /// Shears shear a sheep, a bucket milks a cow, and flint and steel
  /// light a creeper (Spec 8.3, 2113). The item takes its wear or is
  /// replaced. Returns false when nothing happens and the item stays.
  ///
  /// # Panics
  ///
  /// When the held item is not in its slot, which cannot happen.
  pub fn use_on(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let content = self.content;
    let Some(item) =
      ctx.player.inventory.hand(hand).map(|s| s.def(content).kind)
    else {
      return false;
    };
    let slot = ctx.player.inventory.hand_mut(hand);
    let outcome = match self.entities.get_mut(&id) {
      Some(entity) => {
        let pos = entity.body.pos;
        match &mut entity.kind {
          EntityKind::Mob(mob) if mob.health > 0.0 => {
            apply_use(mob, item, slot, content, ctx.rng)
              .map(|drops| (drops, pos))
          }
          _ => None,
        }
      }
      None => None,
    };
    match outcome {
      Some((drops, pos)) => {
        self.dirty.insert(BlockPos::containing(pos).chunk());
        self.drop_stacks(pos, drops, ctx.rng);
        true
      }
      None => false,
    }
  }

  /// Feeds the animal `id` the item in `hand` when that item is one of
  /// its breeding foods (Spec 8.5.1; R432) or, for a horse, one of its
  /// feeding foods (Spec 8.5.3; R433). The food is used up when it takes
  /// effect and is kept when nothing happens. Returns whether the animal
  /// took it.
  ///
  /// # Panics
  ///
  /// When the held item is not in its slot, which cannot happen.
  pub fn feed(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let content = self.content;
    let Some(food) =
      ctx.player.inventory.hand(hand).map(|s| s.def(content).kind)
    else {
      return false;
    };
    let slot = ctx.player.inventory.hand_mut(hand);
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    if mob.health <= 0.0 {
      return false;
    }
    let foods = content.mob(mob.kind).breed_foods;
    if !mob.feed_horse(food) && !mob.feed(food, foods) {
      return false;
    }
    eat_one(slot);
    self.dirty.insert(chunk);
    true
  }

  /// Uses the item in `hand` to tame the animal `id` (Spec 8.5.2; R433).
  /// A wolf takes a bone and a cat takes raw fish, one use each. Each use
  /// uses one item, even when the roll fails. Returns whether the animal
  /// took the use, which is false for a tamed animal or a wrong item.
  ///
  /// # Panics
  ///
  /// When the held item is not in its slot, which cannot happen.
  pub fn tame(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let content = self.content;
    let Some(food) =
      ctx.player.inventory.hand(hand).map(|s| s.def(content).kind)
    else {
      return false;
    };
    let slot = ctx.player.inventory.hand_mut(hand);
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    if mob.health <= 0.0 || mob.tamed {
      return false;
    }
    let Some(rule) = content.mob(mob.kind).tame.as_ref() else {
      return false;
    };
    if !rule.foods.contains(&food) {
      return false;
    }
    let roll = ctx.rng.below(rule.one_in);
    eat_one(slot);
    mob.try_tame(rule, roll);
    self.dirty.insert(chunk);
    true
  }

  /// Puts the saddle in `hand` on the horse `id` (Spec 8.5.4; R433). The
  /// saddle is used up. Returns whether the horse took it.
  ///
  /// # Panics
  ///
  /// When the held item is not in its slot, which cannot happen.
  pub fn saddle(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let content = self.content;
    let Some(item) =
      ctx.player.inventory.hand(hand).map(|s| s.def(content).kind)
    else {
      return false;
    };
    if item != ItemKind::Saddle {
      return false;
    }
    let slot = ctx.player.inventory.hand_mut(hand);
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    if !mob.saddle() {
      return false;
    }
    eat_one(slot);
    self.dirty.insert(chunk);
    true
  }

  /// Rides the horse `id` with an empty `hand` (Spec 8.5.2; R433): one
  /// attempt raises its temper, and it may be tamed by the roll. Returns
  /// whether the horse took the attempt.
  ///
  /// APPROX: riding is only the attempt. The rider's seat and movement
  /// are a gap (Spec 8.5.4).
  pub fn ride(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    if ctx.player.inventory.hand(hand).is_some() {
      return false;
    }
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    if mob.health <= 0.0 || mob.kind != MobKind::Horse || mob.tamed {
      return false;
    }
    let roll = ctx.rng.below(HORSE_TEMPER_MAX as u32);
    if !mob.ride_attempt(roll) {
      return false;
    }
    self.dirty.insert(chunk);
    true
  }

  /// Writes `list` back to the villager `id` from its trading screen
  /// (R431). Returns false when no villager has that id, which happens
  /// when it is gone; its trades are then dropped (a gap).
  pub fn set_trades(&mut self, id: EntityId, list: TradeList) -> bool {
    match self.get_mut(id).map(|entity| &mut entity.kind) {
      Some(EntityKind::Mob(mob)) if mob.kind == MobKind::Villager => {
        mob.set_trades(list);
        true
      }
      _ => false,
    }
  }

  /// Applies an explosion to the entities it reaches (Spec 5.6.2 step 3).
  ///
  /// Every entity within twice the radius takes damage by the distance
  /// and exposure rules, and is pushed away from the centre. Items and
  /// orbs in the blast are destroyed (L3816, L4085), and TNT in it takes
  /// a chain fuse.
  /// The player takes the same damage, with an APPROX push (R105).
  ///
  /// # Panics
  ///
  /// When a mob is hurt by a NaN amount, through `hurt`.
  pub fn explode_entities(
    &mut self,
    plan: &ExplosionPlan,
    ctx: &mut MobTickContext<'_>,
  ) {
    let blast = &plan.explosion;
    let radius = f64::from(blast.radius);
    let reach = 2.0 * radius;
    let centre = blast.center;
    for id in self.ids() {
      let Some(entity) = self.entities.get_mut(&id) else {
        continue;
      };
      let aabb = entity.body.aabb();
      let distance = (aabb.center() - centre).length();
      if distance > reach {
        continue;
      }
      let ratio = PrimedTnt::blast_ratio(distance, radius);
      let exposure = f64::from(ctx.world.explosion_exposure(centre, aabb));
      let damage = PrimedTnt::blast_damage(ratio, exposure, radius);
      let strength = PrimedTnt::blast_knockback(ratio, exposure, 0.0);
      let is_mob = matches!(entity.kind, EntityKind::Mob(_));
      let removed = match &mut entity.kind {
        EntityKind::Mob(_) => {
          let eye = entity.body.pos
            + Vec3::new(0.0, entity.body.params.eye_height, 0.0);
          blast_push(&mut entity.body, centre, eye, strength);
          false
        }
        EntityKind::Item(item) => item.blast(),
        EntityKind::ExperienceOrb(orb) => orb.blast(),
        EntityKind::PrimedTnt(tnt) => {
          tnt.fuse = tnt.fuse.min(PrimedTnt::chain_fuse(ctx.rng));
          let point = entity.body.pos;
          blast_push(&mut entity.body, centre, point, strength);
          false
        }
        _ => false,
      };
      if removed {
        self.remove(id);
      } else if is_mob {
        self.hurt(id, &blast.source, damage, ctx);
      }
    }
    if !ctx.player.dead
      && !matches!(ctx.player.game_mode, GameMode::Spectator)
    {
      let aabb = ctx.player.body.aabb();
      let distance = (aabb.center() - centre).length();
      if distance <= reach {
        let ratio = PrimedTnt::blast_ratio(distance, radius);
        let exposure = f64::from(ctx.world.explosion_exposure(centre, aabb));
        let damage = PrimedTnt::blast_damage(ratio, exposure, radius);
        let strength = PrimedTnt::blast_knockback(ratio, exposure, 0.0);
        ctx.player.hurt(&blast.source, damage, ctx.world, ctx.rng);
        let dir = aabb.center() - centre;
        ctx.player.knockback(strength, dir.x, dir.z);
      }
    }
  }

  /// Spawns a falling block that left `pos` as `state` (Spec 5.4.2).
  ///
  /// No v1 block hurts the entities it lands on, since anvils are
  /// absent from the catalog, so the block never hurts (APPROX).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn on_falling_block(
    &mut self,
    pos: BlockPos,
    state: BlockStateId,
    ctx: &mut MobTickContext<'_>,
  ) {
    if !ctx.world.dimension.heights.contains_y(pos.y) {
      return;
    }
    let block = FallingBlock::new(state, false);
    let body = Body::new(block_feet(pos), FallingBlock::body_params());
    self.add(EntityKind::FallingBlock(block), body, None);
  }

  /// Answers a lightning candidate at `pos` (Spec 1.5.6, R28).
  ///
  /// A living entity under open sky within 3 blocks of `pos` is struck
  /// at its feet, one picked at random. Otherwise the strike lands at
  /// `pos`. The strike is valid only while it rains at that cell. A
  /// bolt damages and sets fire to the mobs and player within its
  /// damage radius, and a struck creeper is charged.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`, or the
  /// candidate count does not fit in `u32`.
  pub fn on_lightning_candidate(
    &mut self,
    pos: BlockPos,
    ctx: &mut MobTickContext<'_>,
  ) {
    let top = block_feet(pos);
    let mut candidates: Vec<Vec3> = Vec::new();
    for entity in self.entities.values() {
      if is_living_mob(entity)
        && near_strike(top, entity.body.pos)
        && ctx.world.can_see_sky(BlockPos::containing(entity.body.pos))
      {
        candidates.push(entity.body.pos);
      }
    }
    let player = &ctx.player;
    if !player.dead
      && near_strike(top, player.body.pos)
      && ctx.world.can_see_sky(BlockPos::containing(player.body.pos))
    {
      candidates.push(player.body.pos);
    }
    let strike = if candidates.is_empty() {
      top
    } else {
      let n = u32::try_from(candidates.len()).expect("few candidates");
      let index = ctx.rng.below(n) as usize;
      let feet = candidates[index];
      if feet.y <= f64::from(ctx.world.dimension.heights.min_y) {
        feet + Vec3::new(0.0, 2.0, 0.0)
      } else {
        feet
      }
    };
    if !ctx.world.is_raining_at(BlockPos::containing(strike)) {
      return;
    }
    let body = Body::new(strike, LightningBolt::body_params());
    self.add(EntityKind::LightningBolt(LightningBolt::new()), body, None);
    for id in self.ids() {
      self.strike_mob(id, strike, ctx);
    }
    if !ctx.player.dead
      && LightningBolt::in_damage_range(strike, &ctx.player.body.aabb())
    {
      let src = DamageSource::new(DamageType::LightningBolt);
      ctx.player.hurt(&src, DAMAGE, ctx.world, ctx.rng);
      ctx.player.body.fire_ticks = FIRE_TICKS;
    }
  }

  /// Spawns one item entity per stack at `pos`, each with a random push.
  ///
  /// Empty stacks spawn nothing (Spec 8.10.1).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn drop_stacks(
    &mut self,
    pos: Vec3,
    stacks: Vec<ItemStack>,
    rng: &mut Rng,
  ) {
    for stack in stacks {
      let item = ItemEntity::new(stack, None);
      let mut body = Body::new(pos, ItemEntity::body_params());
      body.velocity = ItemEntity::spawn_motion(rng);
      self.add(EntityKind::Item(item), body, None);
    }
  }

  /// Spawns experience orbs at `pos` that together hold `points` (8.10.2).
  ///
  /// Zero points spawn nothing.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn drop_xp(&mut self, pos: Vec3, points: u32) {
    for value in ExperienceOrb::split(points) {
      let orb = ExperienceOrb::new(value);
      let body = Body::new(pos, ExperienceOrb::body_params());
      self.add(EntityKind::ExperienceOrb(orb), body, None);
    }
  }

  /// The chunk blob of the entities whose feet lie in `pos` (section 7).
  ///
  /// Lightning is never saved (Spec 8.10.7). Ids are not written.
  /// The blob layout (a count, then tagged entries) is ours (R105).
  ///
  /// # Panics
  ///
  /// When the chunk holds more than `u32::MAX` entities.
  pub fn encode_chunk(&self, pos: ChunkPos) -> Vec<u8> {
    let mut w = BinWriter::new();
    let members = self.saved_ids(pos);
    let count = u32::try_from(members.len()).expect("entity count fits u32");
    w.u32(count);
    for id in members {
      let entity = self.entities.get(&id).expect("saved ids are live");
      entity.encode(&mut w, self.content);
    }
    w.into_bytes()
  }

  /// Captures the chunk blob of `pos` and removes its entities.
  ///
  /// Unlike `remove`, this records nothing dirty: the caller saves the
  /// blob it gets back (architecture section 7, R70).
  ///
  /// # Panics
  ///
  /// When the chunk holds more than `u32::MAX` entities.
  pub fn take_chunk(&mut self, pos: ChunkPos) -> Vec<u8> {
    let blob = self.encode_chunk(pos);
    for id in self.ids_at(pos) {
      self.entities.remove(&id);
      self.reasons.remove(&id);
    }
    blob
  }

  /// Adds the entities of a chunk blob with fresh ids.
  ///
  /// Nothing is recorded dirty: a loaded chunk matches its saved blob.
  ///
  /// # Errors
  ///
  /// `CodecError` for a malformed blob. Nothing is added then.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn load_chunk(
    &mut self,
    blob: &[u8],
    ctx: &mut DecodeContext,
  ) -> Result<(), CodecError> {
    let mut r = BinReader::new(blob);
    let count = r.u32()?;
    let mut loaded = Vec::new();
    for _ in 0..count {
      let next = self.next_id + loaded.len() as u32;
      let id = EntityId(next);
      loaded.push(Entity::decode(&mut r, ctx, id)?);
    }
    r.finish()?;
    for entity in loaded {
      self.next_id = self.next_id.checked_add(1).expect("ids run out");
      self.entities.insert(entity.id, entity);
    }
    Ok(())
  }

  /// Advances the entities in `ctx.ticking` in id order (Spec 8.2.9).
  ///
  /// Each ticked entity ages by one tick and runs its own step. A mob
  /// then applies the harm, arrow, and egg it produced, and may despawn.
  /// Entities outside the ticking set are not touched (R57). Entities
  /// spawned during the tick wait for the next one.
  ///
  /// # Panics
  ///
  /// When an entity age passes `u32::MAX`.
  pub fn tick(&mut self, ctx: &mut MobTickContext<'_>) -> Vec<EntityEvent> {
    let ids = self.ticking_ids(ctx.ticking);
    let mut events = Vec::new();
    for &id in &ids {
      let Some(mut entity) = self.entities.remove(&id) else {
        continue;
      };
      let before = entity.chunk();
      entity.age = entity.age.checked_add(1).expect("entity age fits u32");
      let removed = self.step_kind(id, &mut entity, ctx, &mut events);
      let after = entity.chunk();
      if after != before {
        self.dirty.insert(before);
        self.dirty.insert(after);
      }
      if removed {
        self.dirty.insert(after);
        self.reasons.remove(&id);
        continue;
      }
      self.entities.insert(id, entity);
      self.mob_follow_up(id, ctx);
    }
    self.breed_pairs(&ids, ctx);
    // R386: the hurts raised before this tick, and during it, are handed
    // on with the tick's own events.
    events.append(&mut self.pending);
    events
  }

  /// Takes the hurt and death events that were raised outside a tick
  /// (R386). A tick takes them too, so no event is lost.
  pub fn take_events(&mut self) -> Vec<EntityEvent> {
    std::mem::take(&mut self.pending)
  }

  /// The live entities whose chunk is in `ticking`, in id order.
  fn ticking_ids(&self, ticking: &[ChunkPos]) -> Vec<EntityId> {
    let set: HashSet<ChunkPos> = ticking.iter().copied().collect();
    self
      .entities
      .values()
      .filter(|e| set.contains(&e.chunk()))
      .map(|e| e.id)
      .collect()
  }

  /// The ids of saved entities in `pos`, in id order (lightning excluded).
  fn saved_ids(&self, pos: ChunkPos) -> Vec<EntityId> {
    self
      .entities
      .values()
      .filter(|e| e.chunk() == pos)
      .filter(|e| !matches!(e.kind, EntityKind::LightningBolt(_)))
      .map(|e| e.id)
      .collect()
  }

  /// The ids of all entities in `pos`, in id order.
  fn ids_at(&self, pos: ChunkPos) -> Vec<EntityId> {
    self
      .entities
      .values()
      .filter(|e| e.chunk() == pos)
      .map(|e| e.id)
      .collect()
  }

  /// Adds an entity; a mob also records its spawn reason.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  fn add(
    &mut self,
    kind: EntityKind,
    body: Body,
    why: Option<SpawnReason>,
  ) -> EntityId {
    let id = EntityId(self.next_id);
    self.next_id = self.next_id.checked_add(1).expect("entity ids run out");
    let entity = Entity {
      id,
      body,
      kind,
      age: 0,
    };
    self.dirty.insert(entity.chunk());
    if let Some(why) = why {
      self.reasons.insert(id, why);
    }
    self.entities.insert(id, entity);
    id
  }

  /// Runs the step of one entity that was taken out of the store.
  ///
  /// Returns true when the entity is removed. Mobs are never removed
  /// here, since their follow-up step decides it.
  fn step_kind(
    &mut self,
    id: EntityId,
    entity: &mut Entity,
    ctx: &mut MobTickContext<'_>,
    events: &mut Vec<EntityEvent>,
  ) -> bool {
    let age = entity.age;
    let c = ctx.world.content();
    match &mut entity.kind {
      EntityKind::Mob(mob) => {
        events.extend(mob.tick(id, &mut entity.body, ctx));
        false
      }
      EntityKind::Item(item) => {
        let before = item.stack.count;
        let removed =
          item.tick(&mut entity.body, age, &*ctx.world, ctx.player, events);
        if !removed && ItemEntity::merge_due(&entity.body, age) {
          self.merge_items(item, &entity.body, c);
        }
        if item.stack.count != before {
          let pos = BlockPos::containing(entity.body.pos);
          self.dirty.insert(pos.chunk());
        }
        removed
      }
      EntityKind::ExperienceOrb(orb) => {
        if u64::from(age) % SCAN_INTERVAL == 0 {
          self.absorb_orbs(orb, &entity.body);
        }
        orb.tick(&mut entity.body, age, &*ctx.world, ctx.player, events)
      }
      EntityKind::PrimedTnt(tnt) => {
        match tnt.tick(&mut entity.body, &*ctx.world) {
          Some(explosion) => {
            events.push(EntityEvent::Exploded(explosion));
            true
          }
          None => false,
        }
      }
      EntityKind::FallingBlock(block) => {
        let mut drops = Vec::new();
        let removed = block.tick(&mut entity.body, ctx.world, &mut drops);
        let landing = block.landing_damage();
        let at = entity.body.pos;
        self.drop_stacks(at, drops, ctx.rng);
        if removed && landing > 0.0 {
          self.crush(at, landing, ctx);
        }
        removed
      }
      EntityKind::Arrow(arrow) => {
        let targets = self.hittables(ctx.player);
        match arrow.tick(&mut entity.body, &*ctx.world, &targets) {
          FlightStep::Struck(target) => {
            self.arrow_strike(target, arrow, &entity.body, ctx);
            return true;
          }
          FlightStep::Blocked(hit) => {
            // R366: the block reacts to the hit (a target, a wooden button).
            ctx.world.projectile_hit(hit, ARROW_RULES.pickup_style);
          }
          FlightStep::Flying => {}
        }
        if arrow.expired() {
          return true;
        }
        arrow.try_pickup(&entity.body, ctx.player, c)
      }
      EntityKind::EnderPearl(pearl) => {
        match pearl.tick(&mut entity.body, &*ctx.world) {
          PearlStep::Flying => false,
          PearlStep::Expired => true,
          PearlStep::Landed(at) => {
            ctx.player.body.pos = at;
            let src = DamageSource::new(DamageType::Fall);
            ctx.player.hurt(&src, ARRIVAL_DAMAGE, ctx.world, ctx.rng);
            true
          }
        }
      }
      EntityKind::Thrown(thrown) => {
        let kind = thrown.kind;
        let rules = thrown.rules();
        let targets = self.hittables(ctx.player);
        let owner = Some(EntityId::PLAYER);
        match fly(&mut entity.body, &*ctx.world, &rules, owner, &targets) {
          FlightStep::Flying => false,
          FlightStep::Struck(target) => {
            self.thrown_struck(target, kind, &entity.body, ctx);
            true
          }
          FlightStep::Blocked(hit) => {
            self.thrown_blocked(hit, kind, ctx);
            true
          }
        }
      }
      EntityKind::LightningBolt(bolt) => bolt.tick(&entity.body, ctx.world),
    }
  }

  /// Merges the orbs near `orb` into it, at most `GROUP_LIMIT` of them
  /// (L4083). The merged orbs are removed.
  fn absorb_orbs(&mut self, orb: &mut ExperienceOrb, body: &Body) {
    let near: Vec<EntityId> = self
      .entities
      .iter()
      .filter(|(_, e)| match &e.kind {
        EntityKind::ExperienceOrb(_) => {
          ExperienceOrb::merges_with(body, &e.body)
        }
        _ => false,
      })
      .map(|(id, _)| *id)
      .take(GROUP_LIMIT)
      .collect();
    for id in near {
      if let Some(entity) = self.remove(id) {
        if let EntityKind::ExperienceOrb(theirs) = &entity.kind {
          orb.merge(theirs);
        }
      }
    }
  }

  /// Moves the stacks near `item` into it (Spec 8.10.1, L3816).
  ///
  /// Each stack that empties is removed, and the item's chunk is marked
  /// dirty by the caller when its own count changed (R70).
  fn merge_items(
    &mut self,
    item: &mut ItemEntity,
    body: &Body,
    c: &Content,
  ) {
    let mut emptied = Vec::new();
    for (id, other) in self.entities.iter_mut() {
      let EntityKind::Item(theirs) = &mut other.kind else {
        continue;
      };
      if item.can_merge(theirs, body, &other.body, c)
        && item.merge_from(theirs, c)
      {
        emptied.push(*id);
      }
    }
    for id in emptied {
      self.remove(id);
    }
  }

  /// Applies the harm, arrow, and egg of a mob, then checks removal.
  ///
  /// A dead mob is removed once it has lain long enough (Spec 8.1). A
  /// living one despawns by the rules of `despawns` (Spec 8.2.9).
  fn mob_follow_up(&mut self, id: EntityId, ctx: &mut MobTickContext<'_>) {
    let (arrow, egg, harm, pos) = match self.entities.get_mut(&id) {
      Some(entity) => {
        let pos = entity.body.pos;
        match &mut entity.kind {
          EntityKind::Mob(mob) => {
            (mob.take_arrow(), mob.take_egg(), mob.take_harm(), pos)
          }
          _ => return,
        }
      }
      None => return,
    };
    if let Some((start, velocity)) = arrow {
      self.shoot_arrow(start, velocity, false, Some(id));
    }
    if egg {
      let stack = ItemStack::of(ItemKind::Egg, 1, ctx.world.content());
      self.drop_stacks(pos, vec![stack], ctx.rng);
    }
    for (kind, amount) in harm {
      self.hurt(id, &DamageSource::new(kind), amount, ctx);
    }
    let content = self.content;
    let player = ctx.player.body.pos;
    let difficulty = ctx.world.difficulty;
    let Some(entity) = self.entities.get_mut(&id) else {
      return;
    };
    let removable = match &entity.kind {
      EntityKind::Mob(mob) => mob.is_removable(),
      _ => false,
    };
    if removable || despawns(content, entity, player, difficulty, ctx.rng) {
      self.remove(id);
    }
  }

  /// Breeds the lovers of `ids` that stand close together (Spec 8.5.1;
  /// R432). Two animals of one kind in Love mode within `BREED_RANGE`
  /// make a baby at the first one's feet, and both then start the
  /// cooldown. Each birth drops `BREED_XP_MIN` to `BREED_XP_MAX` points
  /// of experience (L3611). A pair whose baby has no room waits (APPROX:
  /// the spec gives no rule for a birth with no room).
  ///
  /// # Panics
  ///
  /// When the experience roll is not a positive count, which the fixed
  /// bounds rule out.
  fn breed_pairs(&mut self, ids: &[EntityId], ctx: &mut MobTickContext<'_>) {
    let lovers: Vec<(EntityId, MobKind, Vec3)> = ids
      .iter()
      .filter_map(|&id| {
        let entity = self.entities.get(&id)?;
        match &entity.kind {
          EntityKind::Mob(mob) if mob.in_love() => {
            Some((id, mob.kind, entity.body.pos))
          }
          _ => None,
        }
      })
      .collect();
    let mut bred: HashSet<EntityId> = HashSet::new();
    for (i, &(first, kind, feet)) in lovers.iter().enumerate() {
      if bred.contains(&first) {
        continue;
      }
      for &(second, other, other_feet) in &lovers[i + 1..] {
        if bred.contains(&second) || other != kind {
          continue;
        }
        if (feet - other_feet).length() > BREED_RANGE {
          continue;
        }
        let born =
          self.summon(kind, feet, SpawnReason::Breed, &*ctx.world, ctx.rng);
        let Ok(baby) = born else {
          break;
        };
        if let Some(mob) = self.mob_mut(baby) {
          mob.make_baby();
        }
        for parent in [first, second] {
          if let Some(mob) = self.mob_mut(parent) {
            mob.mate();
          }
        }
        let points = ctx.rng.range_i32(BREED_XP_MIN, BREED_XP_MAX);
        let points =
          u32::try_from(points).expect("a breeding gives positive xp");
        self.drop_xp(feet, points);
        bred.insert(first);
        bred.insert(second);
        break;
      }
    }
  }

  /// The mob `id` for writing, or None when `id` is not a mob.
  fn mob_mut(&mut self, id: EntityId) -> Option<&mut Mob> {
    match self.entities.get_mut(&id).map(|e| &mut e.kind) {
      Some(EntityKind::Mob(mob)) => Some(mob),
      _ => None,
    }
  }

  /// The boxes an arrow can strike: the living mobs and the player.
  fn hittables(&self, player: &Player) -> Vec<(EntityId, Aabb)> {
    let mut out = Vec::new();
    if !player.dead {
      out.push((EntityId::PLAYER, player.body.aabb()));
    }
    for entity in self.entities.values() {
      if is_living_mob(entity) {
        out.push((entity.id, entity.body.aabb()));
      }
    }
    out
  }

  /// Applies an arrow's hit to the entity `target` (Spec 10.6.1).
  fn arrow_strike(
    &mut self,
    target: EntityId,
    arrow: &Arrow,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let amount = arrow.impact_damage(body, ctx.rng);
    let src = match arrow.owner {
      Some(owner) => {
        DamageSource::new(DamageType::Arrow).by(owner, arrow.owner_is_player)
      }
      None => DamageSource::new(DamageType::Arrow),
    };
    if target == EntityId::PLAYER {
      ctx.player.hurt(&src, amount, ctx.world, ctx.rng);
      if arrow.burning {
        ctx.player.body.fire_ticks = FLAME_TICKS;
      }
      return;
    }
    self.hurt(target, &src, amount, ctx);
    if arrow.burning {
      if let Some(entity) = self.entities.get_mut(&target) {
        entity.body.fire_ticks = FLAME_TICKS;
      }
    }
  }

  /// Applies a thrown item's hit on the entity `target` (R367). A Snowball
  /// knocks it back and does no damage (L4773). An Egg may hatch Chickens.
  /// A Fire Charge does nothing to a creature (gap: the spec gives it no
  /// hit effect). A Wind Charge bursts from the item's box, and an
  /// Experience Bottle releases its orbs there. `body` is the item's body,
  /// which a hit leaves where it was.
  fn thrown_struck(
    &mut self,
    target: EntityId,
    kind: ThrownKind,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    match kind {
      ThrownKind::Snowball => {
        self.snowball_knock(target, body.velocity, ctx);
      }
      ThrownKind::Egg => {
        self.hatch_chicks(body.pos, ctx);
      }
      ThrownKind::FireCharge => {}
      ThrownKind::WindCharge => {
        self.wind_burst(body.aabb().center(), ctx);
      }
      ThrownKind::ExperienceBottle => {
        let points = bottle_points(ctx);
        self.drop_xp(body.pos, points);
      }
    }
  }

  /// Applies a thrown item's hit on a block (R367). A Snowball breaks
  /// nothing. An Egg may hatch Chickens in front of the face it hit. A
  /// Fire Charge lights TNT, or else the cell in front of a flammable
  /// block. A Wind Charge bursts at the hit point, and an Experience
  /// Bottle releases its orbs there.
  fn thrown_blocked(
    &mut self,
    hit: BlockHit,
    kind: ThrownKind,
    ctx: &mut MobTickContext<'_>,
  ) {
    match kind {
      ThrownKind::Snowball => {}
      ThrownKind::Egg => {
        self.hatch_chicks(front_feet(hit), ctx);
      }
      ThrownKind::FireCharge => {
        if !self.ignite_tnt(hit.pos, ctx) {
          ctx.world.fire_charge_hit(hit);
        }
      }
      ThrownKind::WindCharge => {
        self.wind_burst(hit.point, ctx);
      }
      ThrownKind::ExperienceBottle => {
        let points = bottle_points(ctx);
        self.drop_xp(hit.point, points);
      }
    }
  }

  /// Knocks back the entity `target` that a Snowball struck, along the
  /// throw (L4773; APPROX strength). The player and the mobs are pushed.
  fn snowball_knock(
    &mut self,
    target: EntityId,
    velocity: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    if target == EntityId::PLAYER {
      if !ctx.player.dead {
        let (dx, dz) = (velocity.x, velocity.z);
        ctx.player.knockback(SNOWBALL_KNOCKBACK, dx, dz);
      }
      return;
    }
    if let Some(entity) = self.entities.get_mut(&target) {
      if is_living_mob(entity) {
        let (dx, dz) = (velocity.x, velocity.z);
        push_mob(&mut entity.body, SNOWBALL_KNOCKBACK, dx, dz);
      }
    }
  }

  /// Hatches the Chickens of a thrown Egg at `at` (L3842; R367). A roll of
  /// 1 in 8 hatches; of the hatches, 1 in 32 makes four Chickens and the
  /// rest make one (APPROX: the spec gives the two odds as inferred
  /// constants, and does not say whether the four is a share of the
  /// hatches). A Chicken whose box does not fit is not hatched (APPROX).
  /// Returns how many were hatched.
  fn hatch_chicks(&mut self, at: Vec3, ctx: &mut MobTickContext<'_>) -> u32 {
    if ctx.rng.below(HATCH_ROLL) != 0 {
      return 0;
    }
    let count = if ctx.rng.below(FOUR_ROLL) == 0 { 4 } else { 1 };
    let mut hatched = 0;
    for _ in 0..count {
      let chick = self.summon(
        MobKind::Chicken,
        at,
        SpawnReason::Hatch,
        &*ctx.world,
        ctx.rng,
      );
      if chick.is_ok() {
        hatched += 1;
      }
    }
    hatched
  }

  /// Lights the TNT at `pos` that a Fire Charge hit (L2113; R367): the
  /// block is removed and primed, as flint and steel lights it. When the
  /// TNT-explodes rule is off nothing happens (L2113; the disabled message
  /// is a player's, so it is not sent for a projectile). Returns whether
  /// the block was TNT that the charge lit.
  fn ignite_tnt(
    &mut self,
    pos: BlockPos,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    if kind_at(ctx.world, pos) != Some(BlockKind::Tnt) {
      return false;
    }
    if !ctx.world.rules.tnt_explodes {
      return false;
    }
    ctx
      .world
      .set_block(pos, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("a hit block is in a loaded chunk");
    self.prime_tnt(pos, false, ctx.rng);
    true
  }

  /// Bursts a Wind Charge at `centre` (L3850, L2134; R367). The switches
  /// in reach take a use, and each living mob or the player whose box lies
  /// within `WIND_CHARGE_RADIUS` is pushed from `centre`, with no damage
  /// (L4773). Items, orbs and falling blocks are not pushed (gap).
  fn wind_burst(&mut self, centre: Vec3, ctx: &mut MobTickContext<'_>) {
    ctx.world.wind_burst(centre, WIND_CHARGE_RADIUS);
    for id in self.ids() {
      let Some(entity) = self.entities.get_mut(&id) else {
        continue;
      };
      if !is_living_mob(entity) {
        continue;
      }
      let reach = box_distance(&entity.body.aabb(), centre);
      if reach > WIND_CHARGE_RADIUS {
        continue;
      }
      let eye = entity.body.pos
        + Vec3::new(0.0, entity.body.params.eye_height, 0.0);
      let strength = wind_strength(reach);
      blast_push(&mut entity.body, centre, eye, strength);
    }
    if !ctx.player.dead {
      let aabb = ctx.player.body.aabb();
      let reach = box_distance(&aabb, centre);
      if reach <= WIND_CHARGE_RADIUS {
        let dir = aabb.center() - centre;
        ctx.player.knockback(wind_strength(reach), dir.x, dir.z);
      }
    }
  }

  /// Hurts the living mobs and the player that a falling block lands on.
  fn crush(&mut self, at: Vec3, amount: f32, ctx: &mut MobTickContext<'_>) {
    let cell = BlockPos::containing(at);
    let low =
      Vec3::new(f64::from(cell.x), f64::from(cell.y), f64::from(cell.z));
    let area = Aabb::new(low, low + Vec3::new(1.0, 1.0, 1.0));
    let src = DamageSource::new(DamageType::FallingBlock);
    for id in self.ids() {
      let hit = match self.entities.get(&id) {
        Some(entity) => {
          is_living_mob(entity) && entity.body.aabb().intersects(&area)
        }
        None => false,
      };
      if hit {
        self.hurt(id, &src, amount, ctx);
      }
    }
    if !ctx.player.dead && ctx.player.body.aabb().intersects(&area) {
      ctx.player.hurt(&src, amount, ctx.world, ctx.rng);
    }
  }

  /// Strikes the mob `id` if the bolt at `strike` reaches it.
  fn strike_mob(
    &mut self,
    id: EntityId,
    strike: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(entity) = self.entities.get_mut(&id) else {
      return;
    };
    if !is_living_mob(entity)
      || !LightningBolt::in_damage_range(strike, &entity.body.aabb())
    {
      return;
    }
    if let EntityKind::Mob(mob) = &mut entity.kind {
      if mob.kind == MobKind::Creeper {
        mob.charged = true;
      }
    }
    entity.body.fire_ticks = FIRE_TICKS;
    let src = DamageSource::new(DamageType::LightningBolt);
    self.hurt(id, &src, DAMAGE, ctx);
  }

  /// Whether `entity` is a hostile mob, which is not a friendly one.
  fn is_hostile(&self, entity: &Entity) -> bool {
    match &entity.kind {
      EntityKind::Mob(mob) => {
        !self.content.mob(mob.kind).category.is_friendly()
      }
      _ => false,
    }
  }

  /// The spawn category of `entity`, or `None` for non-mob entities.
  ///
  /// Items, vehicles, and projectiles have no spawn category (L3307).
  fn category_of(&self, entity: &Entity) -> Option<SpawnCategory> {
    match &entity.kind {
      EntityKind::Mob(mob) => Some(self.content.mob(mob.kind).category),
      _ => None,
    }
  }
}

/// Whether `entity` is a mob that is still alive.
fn is_living_mob(entity: &Entity) -> bool {
  match &entity.kind {
    EntityKind::Mob(mob) => mob.health > 0.0,
    _ => false,
  }
}

/// The feet point at the bottom centre of the block `pos`.
fn block_feet(pos: BlockPos) -> Vec3 {
  Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y),
    f64::from(pos.z) + 0.5,
  )
}

/// Whether `feet` lies within the candidate radius of `strike` (L261).
fn near_strike(strike: Vec3, feet: Vec3) -> bool {
  let dx = feet.x - strike.x;
  let dz = feet.z - strike.z;
  dx * dx + dz * dz <= CANDIDATE_RADIUS * CANDIDATE_RADIUS
}

/// Pushes a mob away from a hit, as a player's knockback does (L4736).
///
/// The horizontal velocity is halved and then the push is subtracted.
/// On the ground the vertical velocity becomes the smaller of 0.4 and
/// half its value plus the strength (L4736). A zero direction pushes
/// nothing (APPROX: the spec asks for a random direction).
fn push_mob(body: &mut Body, strength: f64, dx: f64, dz: f64) {
  let len = dx.hypot(dz);
  if len <= 0.0 || strength <= 0.0 {
    return;
  }
  let on_ground = body.on_ground;
  let v = &mut body.velocity;
  v.x = v.x * PUSH_HALVING - dx / len * strength;
  v.z = v.z * PUSH_HALVING - dz / len * strength;
  if on_ground {
    v.y = (v.y * PUSH_HALVING + strength).min(PUSH_LIFT_CAP);
  }
}

/// The distance from `p` to the nearest point of `aabb`, 0 inside it.
fn box_distance(aabb: &Aabb, p: Vec3) -> f64 {
  let dx = (aabb.min.x - p.x).max(p.x - aabb.max.x).max(0.0);
  let dy = (aabb.min.y - p.y).max(p.y - aabb.max.y).max(0.0);
  let dz = (aabb.min.z - p.z).max(p.z - aabb.max.z).max(0.0);
  Vec3::new(dx, dy, dz).length()
}

/// The push of a Wind Charge at `reach` blocks from its centre: full at the
/// centre and 0 at the radius (APPROX, R367).
fn wind_strength(reach: f64) -> f64 {
  WIND_PUSH * (1.0 - reach / WIND_CHARGE_RADIUS).max(0.0)
}

/// The feet point at the bottom centre of the cell in front of the face
/// that `hit` struck, where a hatch lands (R367).
fn front_feet(hit: BlockHit) -> Vec3 {
  let cell = hit.pos.offset(hit.face);
  let x = f64::from(cell.x) + 0.5;
  let z = f64::from(cell.z) + 0.5;
  Vec3::new(x, f64::from(cell.y), z)
}

/// The points an Experience Bottle releases: 3 to 11 (APPROX, R367).
fn bottle_points(ctx: &mut MobTickContext<'_>) -> u32 {
  BOTTLE_XP_MIN + ctx.rng.below(BOTTLE_XP_SPAN)
}

/// Adds the blast push from `centre` toward `point` to the velocity.
///
/// The push is `strength` blocks per tick along that direction
/// (Spec 5.6.2 step 3). A point at the centre pushes nothing.
fn blast_push(body: &mut Body, centre: Vec3, point: Vec3, strength: f64) {
  let d = point - centre;
  let len = d.length();
  if len <= 0.0 || strength <= 0.0 {
    return;
  }
  body.velocity = body.velocity + d * (strength / len);
}

/// Applies a held item to a mob, or returns None when it does nothing.
///
/// The held slot takes its wear, or is replaced by milk. The stacks
/// returned are dropped where the mob stands. A stack of buckets gives
/// its milk to the ground (APPROX: one bucket is replaced in the
/// hand, R105).
fn apply_use(
  mob: &mut Mob,
  item: ItemKind,
  slot: &mut Option<ItemStack>,
  c: &Content,
  rng: &mut Rng,
) -> Option<Vec<ItemStack>> {
  match (mob.kind, item) {
    (MobKind::Sheep, ItemKind::Shears) if !mob.sheared => {
      let colour = mob.wool.expect("a sheep has a wool colour");
      mob.sheared = true;
      wear_slot(slot, c, rng);
      let (low, high) = wool_range(c);
      let count =
        u8::try_from(rng.range_i32(low, high)).expect("wool count fits u8");
      let wool = ItemKind::Block(BlockKind::Wool(colour));
      Some(vec![ItemStack::of(wool, count, c)])
    }
    (MobKind::Cow, ItemKind::Bucket) => {
      let milk = ItemStack::of(ItemKind::MilkBucket, 1, c);
      match slot {
        Some(bucket) if bucket.count > 1 => {
          bucket.count -= 1;
          Some(vec![milk])
        }
        _ => {
          *slot = Some(milk);
          Some(Vec::new())
        }
      }
    }
    (MobKind::Creeper, ItemKind::FlintAndSteel) => {
      if mob.ignite(c.mob(MobKind::Creeper)) {
        wear_slot(slot, c, rng);
        Some(Vec::new())
      } else {
        None
      }
    }
    _ => None,
  }
}

/// Uses one item from `slot`, and empties the slot when it was the last
/// one (R432).
fn eat_one(slot: &mut Option<ItemStack>) {
  match slot {
    Some(stack) if stack.count > 1 => stack.count -= 1,
    _ => *slot = None,
  }
}

/// Wears the item in `slot` by one use, and empties the slot if it breaks.
///
/// # Panics
///
/// When the slot is empty, or the item has no durability.
fn wear_slot(slot: &mut Option<ItemStack>, c: &Content, rng: &mut Rng) {
  let stack = slot.as_mut().expect("the used item is held");
  if stack.wear(USE_WEAR, c, rng) {
    *slot = None;
  }
}

/// The count range of the sheep's own wool drop (Spec 8.6.2). Shears
/// use the same range (R105).
///
/// # Panics
///
/// When the sheep's loot table has no wool entry.
fn wool_range(c: &Content) -> (i32, i32) {
  let entry = c
    .mob(MobKind::Sheep)
    .loot
    .iter()
    .find(|e| matches!(e.item, LootItem::OwnWoolColor))
    .expect("a sheep drops its own wool");
  (i32::from(entry.min), i32::from(entry.max))
}

/// Whether the despawn check removes `entity` this tick (Spec 8.2.9).
///
/// A persistent or dead mob is never removed here. On Peaceful, a
/// monster not allowed there is removed (L3317). Land animals never
/// despawn for distance (L3458). Past 128 blocks the mob is removed.
/// Within 32 blocks its idle timer resets. Between them, a mob idle for
/// more than 600 ticks has a 1 in 800 chance per tick (L3458).
fn despawns(
  content: &Content,
  entity: &mut Entity,
  player: Vec3,
  difficulty: Difficulty,
  rng: &mut Rng,
) -> bool {
  let pos = entity.body.pos;
  let EntityKind::Mob(mob) = &mut entity.kind else {
    return false;
  };
  if mob.persistent || mob.health <= 0.0 {
    return false;
  }
  let def = content.mob(mob.kind);
  if difficulty == Difficulty::Peaceful && !def.allowed_in_peaceful {
    return true;
  }
  if def.category.is_persistent() {
    return false;
  }
  let distance = (pos - player).length();
  if distance > def.category.despawn_distance() {
    return true;
  }
  if distance <= SAFE_DISTANCE {
    mob.idle_ticks = 0;
    return false;
  }
  mob.idle_ticks > IDLE_LIMIT && rng.chance(DESPAWN_ROLL)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ambient_timer::AMBIENT_INTERVAL;
  use haiku_content::{FoodKind, ItemKind, MobKind};
  use haiku_core::DimensionHeights;
  use haiku_player::BodyParams;
  use haiku_world::Chunk;

  fn body(feet: Vec3) -> Body {
    let params = BodyParams {
      width: 0.6,
      height: 1.8,
      eye_height: 1.62,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: false,
      fire_immune: false,
    };
    Body::new(feet, params)
  }

  fn bolt_free_orb() -> EntityKind {
    EntityKind::ExperienceOrb(ExperienceOrb::new(4))
  }

  fn bolt() -> EntityKind {
    EntityKind::LightningBolt(LightningBolt {
      life: 0,
      struck: false,
    })
  }

  #[test]
  fn arch_4_5_ids_start_at_one_and_ascend() {
    let mut store = EntityStore::new(Content::get());
    let feet = Vec3::new(0.0, 64.0, 0.0);
    let a = store.spawn(bolt(), body(feet), SpawnReason::Command);
    let b = store.spawn(bolt(), body(feet), SpawnReason::Command);
    assert_eq!(a, EntityId(1));
    assert_eq!(b, EntityId(2));
    assert_eq!(store.ids(), vec![a, b]);
  }

  #[test]
  fn r70_take_dirty_chunks_is_sorted_and_clears() {
    let mut store = EntityStore::new(Content::get());
    store.spawn(
      bolt(),
      body(Vec3::new(40.0, 64.0, 0.0)),
      SpawnReason::Command,
    );
    store.spawn(
      bolt(),
      body(Vec3::new(0.0, 64.0, 0.0)),
      SpawnReason::Command,
    );
    let first = store.take_dirty_chunks();
    assert_eq!(first, vec![ChunkPos::new(0, 0), ChunkPos::new(2, 0)]);
    assert!(store.take_dirty_chunks().is_empty());
  }

  #[test]
  fn r70_remove_marks_the_chunk_dirty_again() {
    let mut store = EntityStore::new(Content::get());
    let feet = Vec3::new(-1.0, 64.0, 0.0);
    let id = store.spawn(bolt(), body(feet), SpawnReason::Command);
    store.take_dirty_chunks();
    assert!(store.remove(id).is_some());
    assert!(store.remove(id).is_none());
    assert_eq!(store.take_dirty_chunks(), vec![ChunkPos::new(-1, 0)]);
  }

  #[test]
  fn reason_is_kept_until_the_entity_is_removed() {
    let mut store = EntityStore::new(Content::get());
    let feet = Vec3::new(0.0, 64.0, 0.0);
    let id = store.spawn(bolt(), body(feet), SpawnReason::SpawnEgg);
    assert_eq!(store.reason(id), Some(SpawnReason::SpawnEgg));
    store.remove(id);
    assert_eq!(store.reason(id), None);
    assert!(store.is_empty());
  }

  #[test]
  fn blob_of_an_empty_chunk_is_a_zero_count() {
    let store = EntityStore::new(Content::get());
    assert_eq!(store.encode_chunk(ChunkPos::new(0, 0)), vec![0, 0, 0, 0]);
  }

  #[test]
  fn take_chunk_removes_its_entities_and_records_nothing() {
    let mut store = EntityStore::new(Content::get());
    let feet = Vec3::new(1.0, 64.0, 1.0);
    store.spawn(
      EntityKind::ExperienceOrb(ExperienceOrb::new(3)),
      body(feet),
      SpawnReason::Command,
    );
    store.take_dirty_chunks();
    let blob = store.take_chunk(ChunkPos::new(0, 0));
    assert!(store.is_empty());
    assert!(store.take_dirty_chunks().is_empty());
    let mut ctx = DecodeContext::new(Content::get());
    let mut other = EntityStore::new(Content::get());
    other.load_chunk(&blob, &mut ctx).expect("own blob decodes");
    assert_eq!(other.len(), 1);
    assert!(other.take_dirty_chunks().is_empty());
  }

  #[test]
  fn chunk_blob_round_trips_mobs_and_items() {
    let content = Content::get();
    let mut rng = Rng::new(9);
    let mut store = EntityStore::new(content);
    let feet = Vec3::new(3.5, 64.0, 3.5);
    let mob = Mob::new(MobKind::Sheep, content, &mut rng);
    let mob_body = Body::new(feet, Mob::body_params(content.mob(mob.kind)));
    let mob_id =
      store.spawn(EntityKind::Mob(mob), mob_body, SpawnReason::Natural);
    let stack = ItemStack::of(ItemKind::Stick, 3, content);
    let item = ItemEntity::new(stack, Some(EntityId::PLAYER));
    let item_body =
      Body::new(Vec3::new(4.5, 64.0, 4.5), ItemEntity::body_params());
    let item_id =
      store.spawn(EntityKind::Item(item), item_body, SpawnReason::Command);
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut ctx = DecodeContext::new(content);
    let mut loaded = EntityStore::new(content);
    loaded
      .load_chunk(&blob, &mut ctx)
      .expect("own blob decodes");
    assert_eq!(loaded.ids(), vec![mob_id, item_id]);
    let before = store.get(mob_id).expect("mob is live");
    let after = loaded.get(mob_id).expect("mob is loaded");
    assert_eq!(before.kind, after.kind);
    assert_eq!(before.body, after.body);
    assert_eq!(before.age, after.age);
    let before = store.get(item_id).expect("item is live");
    let after = loaded.get(item_id).expect("item is loaded");
    assert_eq!(before.kind, after.kind);
    assert_eq!(before.body, after.body);
  }

  #[test]
  fn load_chunk_rejects_a_truncated_blob_and_adds_nothing() {
    let mut store = EntityStore::new(Content::get());
    store.spawn(
      bolt_free_orb(),
      body(Vec3::new(1.0, 64.0, 1.0)),
      SpawnReason::Command,
    );
    let mut blob = store.encode_chunk(ChunkPos::new(0, 0));
    blob.pop();
    let mut ctx = DecodeContext::new(Content::get());
    let mut loaded = EntityStore::new(Content::get());
    assert!(loaded.load_chunk(&blob, &mut ctx).is_err());
    assert!(loaded.is_empty());
  }

  #[test]
  fn lightning_is_left_out_of_the_blob() {
    let mut store = EntityStore::new(Content::get());
    store.spawn(
      bolt(),
      body(Vec3::new(1.0, 64.0, 1.0)),
      SpawnReason::Command,
    );
    assert_eq!(store.encode_chunk(ChunkPos::new(0, 0)), vec![0, 0, 0, 0]);
  }

  #[test]
  fn r366_a_projectile_hits_an_entity_and_deals_its_damage_once() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    let mut player =
      Player::new(Vec3::new(5.5, 100.0, 0.5), GameMode::Survival, content);
    let before = player.health;
    let mut rng = Rng::new(5);
    let mut store = EntityStore::new(content);
    // The feet start 0.5 higher, so the arrow stays in the player's box
    // while it falls (L3838). It reaches the player's near face in tick 5.
    store.shoot_arrow(
      Vec3::new(0.5, 100.5, 0.5),
      Vec3::new(1.0, 0.0, 0.0),
      false,
      None,
    );
    let ticking = [ChunkPos::new(0, 0)];
    for _ in 0..30 {
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &ticking[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
    assert!(store.is_empty(), "the arrow is removed by its hit");
    assert_eq!(before - player.health, 2.0, "one hit of 2, dealt once");
  }

  /// A world with one loaded chunk, a player far from the flights, and an
  /// empty store (R367).
  fn thrown_world() -> (World, Player, EntityStore) {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    let player =
      Player::new(Vec3::new(50.5, 100.0, 0.5), GameMode::Survival, content);
    (world, player, EntityStore::new(content))
  }

  /// Ticks `store` for `n` ticks in `world` (R367).
  fn run_store(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    n: u32,
  ) {
    let mut rng = Rng::new(9);
    let ticking = [ChunkPos::new(0, 0)];
    for _ in 0..n {
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut *player,
        ticking: &ticking[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
  }

  /// Whether any thrown item is still in flight in `store` (R367).
  fn any_thrown(store: &EntityStore) -> bool {
    store.ids().iter().any(|id| {
      let kind = store.get(*id).map(|e| &e.kind);
      matches!(kind, Some(EntityKind::Thrown(_)))
    })
  }

  #[test]
  fn r367_an_egg_that_hits_a_block_is_removed_and_breaks_nothing() {
    let (mut world, mut player, mut store) = thrown_world();
    let content = Content::get();
    let stone = content.blocks.default_state(BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    let wall = BlockPos::new(3, 100, 0);
    world.set_block(wall, stone, SetBlockFlags::DEFAULT).expect("loaded");
    let from = Vec3::new(0.5, 100.5, 0.5);
    store.shoot_thrown(ThrownKind::Egg, from, Vec3::new(1.0, 0.0, 0.0));
    run_store(&mut store, &mut world, &mut player, 10);
    assert!(!any_thrown(&store), "the egg is removed by its hit");
    assert_eq!(world.block(wall), Some(stone), "the wall is unbroken");
  }

  #[test]
  fn r367_a_fire_charge_on_planks_lights_the_cell_in_front() {
    let (mut world, mut player, mut store) = thrown_world();
    let content = Content::get();
    let planks =
      content.blocks.default_state(BlockKind::Planks(
        haiku_content::WoodType::Oak,
      ));
    let wall = BlockPos::new(3, 100, 0);
    world.set_block(wall, planks, SetBlockFlags::DEFAULT).expect("loaded");
    let from = Vec3::new(0.5, 100.5, 0.5);
    let velocity = Vec3::new(1.0, 0.0, 0.0);
    store.shoot_thrown(ThrownKind::FireCharge, from, velocity);
    run_store(&mut store, &mut world, &mut player, 10);
    let front = BlockPos::new(2, 100, 0);
    let state = world.block(front).expect("loaded");
    let kind = world.content().blocks.kind_of(state);
    assert_eq!(kind, BlockKind::Fire, "the cell in front of the planks");
    assert!(!any_thrown(&store), "the charge is removed by its hit");
  }

  #[test]
  fn r367_a_wind_burst_pushes_a_mob_in_reach() {
    let (mut world, mut player, mut store) = thrown_world();
    let mut rng = Rng::new(3);
    let chicken = store
      .summon(
        MobKind::Chicken,
        Vec3::new(1.3, 100.0, 0.5),
        SpawnReason::Command,
        &world,
        &mut rng,
      )
      .expect("the chicken fits");
    let centre = Vec3::new(0.5, 100.5, 0.5);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.wind_burst(centre, &mut ctx);
    let velocity = store.get(chicken).expect("alive").body.velocity;
    assert!(velocity.x > 0.0, "pushed away from the burst, along +x");
  }

  #[test]
  fn r367_an_experience_bottle_releases_orbs_on_impact() {
    let (mut world, mut player, mut store) = thrown_world();
    let content = Content::get();
    let stone = content.blocks.default_state(BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    let wall = BlockPos::new(3, 100, 0);
    world.set_block(wall, stone, SetBlockFlags::DEFAULT).expect("loaded");
    let from = Vec3::new(0.5, 100.5, 0.5);
    let bottle = ThrownKind::ExperienceBottle;
    store.shoot_thrown(bottle, from, Vec3::new(1.0, 0.0, 0.0));
    run_store(&mut store, &mut world, &mut player, 10);
    assert!(!any_thrown(&store), "the bottle is removed by its hit");
    let ids = store.ids();
    let orbs = ids
      .iter()
      .filter(|id| {
        let kind = store.get(**id).map(|e| &e.kind);
        matches!(kind, Some(EntityKind::ExperienceOrb(_)))
      })
      .count();
    assert!(orbs >= 1, "the bottle released experience orbs");
  }

  /// A world of 5 by 5 loaded chunks over a stone floor at y 99, with the
  /// chunks that tick them and a player at the origin (R386). The floor
  /// keeps a walking mob from falling, and the ring of chunks keeps it in
  /// the ticking set for a whole ambient interval.
  fn floored_world() -> (World, Player, Vec<ChunkPos>) {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut ticking = Vec::new();
    for cx in -2..=2 {
      for cz in -2..=2 {
        let pos = ChunkPos::new(cx, cz);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
        ticking.push(pos);
      }
    }
    let stone = content.blocks.default_state(BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    for x in -32..32 {
      for z in -32..32 {
        let floor = BlockPos::new(x, 99, z);
        world
          .set_block(floor, stone, SetBlockFlags::DEFAULT)
          .expect("loaded");
      }
    }
    let player =
      Player::new(Vec3::new(0.5, 100.0, 0.5), GameMode::Survival, content);
    (world, player, ticking)
  }

  /// Summons one pig on the floor at the origin and returns its id (R386).
  fn summon_pig(
    store: &mut EntityStore,
    world: &World,
    rng: &mut Rng,
  ) -> EntityId {
    store
      .summon(
        MobKind::Pig,
        Vec3::new(0.5, 100.0, 0.5),
        SpawnReason::Command,
        world,
        rng,
      )
      .expect("the pig fits on the floor")
  }

  /// Ticks `store` once and returns the events it raised (R386).
  fn tick_once(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    ticking: &[ChunkPos],
    rng: &mut Rng,
  ) -> Vec<EntityEvent> {
    let mut ctx = MobTickContext {
      world,
      player,
      ticking,
      rng,
    };
    store.tick(&mut ctx)
  }

  #[test]
  fn r386_a_blow_that_leaves_a_mob_alive_reports_a_hurt() {
    let (mut world, mut player, ticking) = floored_world();
    let mut rng = Rng::new(5);
    let mut store = EntityStore::new(Content::get());
    let pig = summon_pig(&mut store, &world, &mut rng);
    let feet = store.get(pig).expect("the pig is live").body.pos;
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    let outcome = store.hurt(pig, &src, 1.0, &mut ctx).expect("it lands");
    assert!(!outcome.killed, "a pig of 10 health lives");
    let hurt = EntityEvent::MobHurt {
      kind: MobKind::Pig,
      pos: feet,
    };
    assert_eq!(store.take_events(), vec![hurt], "one hurt, at the feet");
  }

  #[test]
  fn r386_a_killing_blow_reports_a_death_and_no_hurt() {
    let (mut world, mut player, ticking) = floored_world();
    let mut rng = Rng::new(5);
    let mut store = EntityStore::new(Content::get());
    let pig = summon_pig(&mut store, &world, &mut rng);
    let feet = store.get(pig).expect("the pig is live").body.pos;
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    let outcome = store.hurt(pig, &src, 1000.0, &mut ctx).expect("it lands");
    assert!(outcome.killed, "1000 damage kills a pig");
    let death = EntityEvent::MobDied {
      kind: MobKind::Pig,
      pos: feet,
    };
    assert_eq!(store.take_events(), vec![death], "one death, no hurt");
  }

  #[test]
  fn r386_a_tick_hands_on_the_hurts_raised_before_it() {
    let (mut world, mut player, ticking) = floored_world();
    let mut rng = Rng::new(5);
    let mut store = EntityStore::new(Content::get());
    let pig = summon_pig(&mut store, &world, &mut rng);
    let feet = store.get(pig).expect("the pig is live").body.pos;
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.hurt(pig, &src, 1.0, &mut ctx).expect("it lands");
    let events = tick_once(
      &mut store,
      &mut world,
      &mut player,
      &ticking[..],
      &mut rng,
    );
    let hurt = EntityEvent::MobHurt {
      kind: MobKind::Pig,
      pos: feet,
    };
    assert!(events.contains(&hurt), "the tick returns the earlier hurt");
    assert!(store.take_events().is_empty(), "nothing is left behind");
  }

  #[test]
  fn r386_a_living_mob_makes_its_ambient_voice_on_its_interval() {
    let (mut world, mut player, ticking) = floored_world();
    let mut rng = Rng::new(4);
    let mut store = EntityStore::new(Content::get());
    let pig = summon_pig(&mut store, &world, &mut rng);
    let mut voices = Vec::new();
    for tick in 1..=AMBIENT_INTERVAL {
      let events = tick_once(
        &mut store,
        &mut world,
        &mut player,
        &ticking[..],
        &mut rng,
      );
      for event in events {
        if let EntityEvent::MobAmbient { kind, .. } = event {
          voices.push((tick, kind));
        }
      }
    }
    assert_eq!(
      voices,
      vec![(AMBIENT_INTERVAL, MobKind::Pig)],
      "one voice, on the interval and not before"
    );
    assert!(store.get(pig).is_some(), "the pig is still in the store");
  }

  /// Summons a mob of `kind` with its feet at (`x`, 64, `z`) in `store`
  /// (R432).
  fn summon_at(
    store: &mut EntityStore,
    world: &World,
    kind: MobKind,
    x: f64,
    z: f64,
  ) -> EntityId {
    let mut rng = Rng::new(11);
    let feet = Vec3::new(x, 64.0, z);
    store
      .summon(kind, feet, SpawnReason::Command, world, &mut rng)
      .expect("the spot is free")
  }

  /// Runs `f` on the mob `id` of `store` for writing (R432).
  fn with_mob(
    store: &mut EntityStore,
    id: EntityId,
    f: impl FnOnce(&mut Mob),
  ) {
    match store.get_mut(id).map(|e| &mut e.kind) {
      Some(EntityKind::Mob(mob)) => f(mob),
      _ => panic!("the entity is not a mob"),
    }
  }

  /// The mob `id` of `store`, when it is a mob (R432).
  fn mob_of(store: &EntityStore, id: EntityId) -> Option<&Mob> {
    match store.get(id).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => Some(mob),
      _ => None,
    }
  }

  /// The number of mobs of `kind` in `store` (R432).
  fn count_mobs(store: &EntityStore, kind: MobKind) -> usize {
    store
      .ids()
      .into_iter()
      .filter(|id| mob_of(store, *id).is_some_and(|m| m.kind == kind))
      .count()
  }

  /// Feeds the animal `id` from the main hand of `player` (R432).
  fn feed_main(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
  ) -> bool {
    let ticking = [ChunkPos::new(0, 0)];
    let mut rng = Rng::new(9);
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.feed(id, Hand::Main, &mut ctx)
  }

  /// Puts `count` of `held` in the main hand of `player` (R432).
  fn hold(player: &mut Player, held: ItemKind, count: u8) {
    let stack = ItemStack::of(held, count, Content::get());
    *player.inventory.hand_mut(Hand::Main) = Some(stack);
  }

  /// The count of the main-hand stack of `player`, 0 when it is empty.
  fn held_count(player: &Player) -> u8 {
    player.inventory.hand(Hand::Main).map_or(0, |s| s.count)
  }

  /// Uses the main-hand item to tame `id` (R433).
  fn tame_main(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
  ) -> bool {
    let ticking = [ChunkPos::new(0, 0)];
    let mut rng = Rng::new(9);
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.tame(id, Hand::Main, &mut ctx)
  }

  /// Puts the main-hand saddle on `id` (R433).
  fn saddle_main(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
  ) -> bool {
    let ticking = [ChunkPos::new(0, 0)];
    let mut rng = Rng::new(9);
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.saddle(id, Hand::Main, &mut ctx)
  }

  /// One ride attempt on `id` with the main hand (R433).
  fn ride_main(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
  ) -> bool {
    let ticking = [ChunkPos::new(0, 0)];
    let mut rng = Rng::new(9);
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      rng: &mut rng,
    };
    store.ride(id, Hand::Main, &mut ctx)
  }

  #[test]
  fn r432_wheat_in_hand_puts_a_cow_in_love_and_uses_one() {
    // [L3617] Wheat feeds a cow into Love mode for 600 ticks, and one of
    // the two wheat is used.
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(feed_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(mob_of(&store, cow).map(|m| m.love_ticks), Some(600));
    assert_eq!(held_count(&player), 1, "one wheat is used");
  }

  #[test]
  fn r432_the_wrong_food_does_nothing() {
    // [L3618] A pig takes carrot, potato, and beetroot, never wheat, and
    // a cow takes no carrot. The food stays in hand.
    let (mut world, mut player, mut store) = thrown_world();
    let pig = summon_at(&mut store, &world, MobKind::Pig, 8.5, 8.5);
    let cow = summon_at(&mut store, &world, MobKind::Cow, 12.5, 12.5);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(!feed_main(&mut store, &mut world, &mut player, pig));
    assert_eq!(held_count(&player), 2, "the wheat is kept");
    assert_eq!(mob_of(&store, pig).map(|m| m.love_ticks), Some(0));
    hold(&mut player, ItemKind::Food(FoodKind::Carrot), 1);
    assert!(!feed_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(held_count(&player), 1, "the carrot is kept");
    assert_eq!(mob_of(&store, cow).map(|m| m.love_ticks), Some(0));
  }

  #[test]
  fn r432_two_cows_in_love_make_a_baby_and_both_parents_wait() {
    // [L3611] A baby is born with a childhood of minus 24,000 ticks, and
    // the parents wait 6,000 ticks. A birth drops 1 to 7 experience.
    let (mut world, mut player, mut store) = thrown_world();
    let a = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    let b = summon_at(&mut store, &world, MobKind::Cow, 9.5, 8.5);
    with_mob(&mut store, a, |m| m.love_ticks = 600);
    with_mob(&mut store, b, |m| m.love_ticks = 600);
    run_store(&mut store, &mut world, &mut player, 1);
    assert_eq!(count_mobs(&store, MobKind::Cow), 3, "one baby is born");
    for parent in [a, b] {
      let mob = mob_of(&store, parent).expect("a parent is still there");
      assert_eq!(mob.love_ticks, 0, "love ends at the birth");
      assert_eq!(mob.breed_cooldown, 6000, "the parent waits");
    }
    let baby = store
      .ids()
      .into_iter()
      .find(|id| *id != a && *id != b && mob_of(&store, *id).is_some())
      .expect("the baby is a mob");
    assert_eq!(mob_of(&store, baby).map(|m| m.growth), Some(-24000));
    let xp: u32 = store
      .ids()
      .iter()
      .filter_map(|id| match store.get(*id).map(|e| &e.kind) {
        Some(EntityKind::ExperienceOrb(orb)) => Some(orb.value),
        _ => None,
      })
      .sum();
    assert!((1..=7).contains(&xp), "a birth drops 1 to 7 experience");
  }

  #[test]
  fn r432_a_parent_on_cooldown_takes_no_food() {
    // [L3611] A parent waits 6,000 ticks before it can breed again.
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    with_mob(&mut store, cow, |m| m.breed_cooldown = 6000);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(!feed_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(held_count(&player), 2, "the wheat is kept");
    assert_eq!(mob_of(&store, cow).map(|m| m.love_ticks), Some(0));
  }

  #[test]
  fn r432_lovers_of_two_kinds_do_not_breed() {
    // [L3611] Only two animals of the same species breed.
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    let sheep = summon_at(&mut store, &world, MobKind::Sheep, 9.5, 8.5);
    with_mob(&mut store, cow, |m| m.love_ticks = 600);
    with_mob(&mut store, sheep, |m| m.love_ticks = 600);
    run_store(&mut store, &mut world, &mut player, 1);
    assert_eq!(count_mobs(&store, MobKind::Cow), 1, "no cow is born");
    assert_eq!(count_mobs(&store, MobKind::Sheep), 1, "no sheep is born");
  }

  #[test]
  fn r432_lovers_too_far_apart_do_not_breed() {
    // APPROX: the lovers must stand within 8 blocks of each other.
    let (mut world, mut player, mut store) = thrown_world();
    let a = summon_at(&mut store, &world, MobKind::Cow, 0.5, 0.5);
    let b = summon_at(&mut store, &world, MobKind::Cow, 15.5, 0.5);
    with_mob(&mut store, a, |m| m.love_ticks = 600);
    with_mob(&mut store, b, |m| m.love_ticks = 600);
    run_store(&mut store, &mut world, &mut player, 1);
    assert_eq!(count_mobs(&store, MobKind::Cow), 2, "no baby is born");
  }

  #[test]
  fn r432_a_baby_takes_wheat_and_grows_sooner() {
    // APPROX: a feeding takes 2,400 ticks off the childhood of a baby.
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    with_mob(&mut store, cow, |m| m.make_baby());
    hold(&mut player, ItemKind::Wheat, 1);
    assert!(feed_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(mob_of(&store, cow).map(|m| m.growth), Some(-21600));
    assert_eq!(mob_of(&store, cow).map(|m| m.love_ticks), Some(0));
    assert_eq!(held_count(&player), 0, "the wheat is used up");
  }

  #[test]
  fn r433_a_cod_tames_a_cat_and_uses_one() {
    // [L3643] Raw fish tames a cat, and one fish is used (APPROX: every
    // use tames, since the spec gives no chance for a cat).
    let (mut world, mut player, mut store) = thrown_world();
    let cat = summon_at(&mut store, &world, MobKind::Cat, 8.5, 8.5);
    hold(&mut player, ItemKind::Food(FoodKind::Cod), 2);
    assert!(tame_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(mob_of(&store, cat).map(|m| m.tamed), Some(true));
    assert_eq!(held_count(&player), 1, "one cod is used");
  }

  #[test]
  fn r433_a_tamed_cat_takes_no_more_fish() {
    // The fish stays in hand once the cat is tamed.
    let (mut world, mut player, mut store) = thrown_world();
    let cat = summon_at(&mut store, &world, MobKind::Cat, 8.5, 8.5);
    hold(&mut player, ItemKind::Food(FoodKind::Salmon), 2);
    assert!(tame_main(&mut store, &mut world, &mut player, cat));
    assert!(!tame_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(held_count(&player), 1, "the second fish is kept");
  }

  #[test]
  fn r433_a_bone_is_used_up_on_a_wolf_whatever_the_roll() {
    // [L3642] A bone is the wolf's tame item, and each use uses one bone.
    // The roll decides only whether the wolf is tamed, so the bone count
    // is the same for any seed.
    let (mut world, mut player, mut store) = thrown_world();
    let wolf = summon_at(&mut store, &world, MobKind::Wolf, 8.5, 8.5);
    hold(&mut player, ItemKind::Bone, 2);
    assert!(tame_main(&mut store, &mut world, &mut player, wolf));
    assert_eq!(held_count(&player), 1, "one bone is used");
  }

  #[test]
  fn r433_the_wrong_food_does_not_tame() {
    // A wolf takes a bone, not wheat, and a cow takes no bone at all.
    let (mut world, mut player, mut store) = thrown_world();
    let wolf = summon_at(&mut store, &world, MobKind::Wolf, 8.5, 8.5);
    let cow = summon_at(&mut store, &world, MobKind::Cow, 12.5, 12.5);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(!tame_main(&mut store, &mut world, &mut player, wolf));
    assert_eq!(held_count(&player), 2, "the wheat is kept");
    hold(&mut player, ItemKind::Bone, 1);
    assert!(!tame_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(held_count(&player), 1, "the bone is kept");
    assert_eq!(mob_of(&store, cow).map(|m| m.tamed), Some(false));
  }

  #[test]
  fn r433_a_saddle_goes_on_a_horse_and_is_used_up() {
    // [L2590] A saddle equips a horse, and the saddle is used up.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    hold(&mut player, ItemKind::Saddle, 1);
    assert!(saddle_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(mob_of(&store, horse).map(|m| m.saddled), Some(true));
    assert_eq!(held_count(&player), 0, "the saddle is used up");
  }

  #[test]
  fn r433_a_saddle_does_not_go_on_a_cow() {
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    hold(&mut player, ItemKind::Saddle, 1);
    assert!(!saddle_main(&mut store, &mut world, &mut player, cow));
    assert_eq!(held_count(&player), 1, "the saddle is kept");
  }

  #[test]
  fn r433_wheat_feeds_a_horse_and_adds_temper() {
    // [L3654] Wheat restores 2 health and adds 3 temper to a horse.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    with_mob(&mut store, horse, |m| m.health = 20.0);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(feed_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(held_count(&player), 1, "one wheat is used");
    let (health, temper) = match mob_of(&store, horse) {
      Some(m) => (m.health, m.temper),
      None => (-1.0, -1),
    };
    assert_eq!(health, 22.0);
    assert_eq!(temper, 3);
  }

  #[test]
  fn r433_an_empty_hand_rides_a_horse_and_raises_its_temper() {
    // [L3645] A ride attempt raises the temper. APPROX: 5 per attempt.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    assert!(ride_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(mob_of(&store, horse).map(|m| m.temper), Some(5));
  }

  #[test]
  fn r433_a_held_item_stops_a_ride() {
    // With an item in hand the use is not a ride.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    hold(&mut player, ItemKind::Bone, 1);
    assert!(!ride_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(mob_of(&store, horse).map(|m| m.temper), Some(0));
  }

  #[test]
  fn r433_a_ride_is_not_made_on_a_cow() {
    let (mut world, mut player, mut store) = thrown_world();
    let cow = summon_at(&mut store, &world, MobKind::Cow, 8.5, 8.5);
    assert!(!ride_main(&mut store, &mut world, &mut player, cow));
  }
}
