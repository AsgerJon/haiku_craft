//! EntityStore: every non-player entity of the session, keyed by id.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashSet};

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, DecodeContext,
  ItemKind, LootItem, MobKind, SpawnCategory,
};
use haiku_core::{
  Aabb, BinReader, BinWriter, BlockPos, ChunkPos, CodecError, EntityId, Rng,
  Vec3,
};
use haiku_items::{Hand, ItemStack};
use haiku_player::{
  Body, EntityTarget, GameMode, HurtOutcome, MeleeHit, Player,
};
use haiku_world::{Difficulty, ExplosionPlan, World};

use crate::arrow::{Arrow, FLAME_TICKS};
use crate::entity::Entity;
use crate::entity_event::EntityEvent;
use crate::entity_kind::EntityKind;
use crate::experience_orb::{ExperienceOrb, GROUP_LIMIT, SCAN_INTERVAL};
use crate::falling_block::FallingBlock;
use crate::item_entity::ItemEntity;
use crate::kill_context::KillContext;
use crate::lightning_bolt::{LightningBolt, DAMAGE, FIRE_TICKS};
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::primed_tnt::PrimedTnt;
use crate::spawn_reason::SpawnReason;
use crate::summon_error::SummonError;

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
    let outcome = mob.hurt(src, amount, content)?;
    let mut loot = Vec::new();
    let mut xp = 0;
    if outcome.killed {
      let kill = KillContext::of(mob, src, on_fire);
      loot = mob.loot(kill, content, ctx.rng);
      xp = mob.experience(kill, content, ctx.rng);
    }
    self.dirty.insert(BlockPos::containing(pos).chunk());
    if outcome.killed {
      self.drop_stacks(pos, loot, ctx.rng);
      self.drop_xp(pos, xp);
    }
    Some(outcome)
  }

  /// Applies a player's melee hit to the mob `id` and pushes it back.
  ///
  /// The push runs from the player toward the mob, as a player's
  /// knockback does (L4736). Returns None as `hurt` does.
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
    let outcome = self.hurt(id, &hit.source, hit.damage, ctx)?;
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
        ctx.player.hurt(&blast.source, damage, ctx.world);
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
      ctx.player.hurt(&src, DAMAGE, ctx.world);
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
    for id in ids {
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
    events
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
          item.tick(&mut entity.body, age, &*ctx.world, ctx.player);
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
        orb.tick(&mut entity.body, age, &*ctx.world, ctx.player)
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
        if let Some(target) =
          arrow.tick(&mut entity.body, &*ctx.world, &targets)
        {
          self.arrow_strike(target, arrow, &entity.body, ctx);
          return true;
        }
        if arrow.expired() {
          return true;
        }
        arrow.try_pickup(&entity.body, ctx.player, c)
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
      ctx.player.hurt(&src, amount, ctx.world);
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
      ctx.player.hurt(&src, amount, ctx.world);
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
      wear_slot(slot, c);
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
        wear_slot(slot, c);
        Some(Vec::new())
      } else {
        None
      }
    }
    _ => None,
  }
}

/// Wears the item in `slot` by one use, and empties the slot if it breaks.
///
/// # Panics
///
/// When the slot is empty, or the item has no durability.
fn wear_slot(slot: &mut Option<ItemStack>, c: &Content) {
  let stack = slot.as_mut().expect("the used item is held");
  if stack.wear(USE_WEAR, c) {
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
  use haiku_content::{ItemKind, MobKind};
  use haiku_player::BodyParams;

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
}
