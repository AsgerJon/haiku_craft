//! EntityStore: every non-player entity of the session, keyed by id.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, DecodeContext,
  FoodKind, HeadKind, ItemKind, LootItem, MobCue, MobKind, SpawnCategory,
  ThrownKind, WoodType,
};
use haiku_core::{
  Aabb, BinReader, BinWriter, BlockPos, ChunkPos, CodecError, EntityId,
  PosSet, Rng, Vec3,
};
use haiku_items::{Hand, ItemStack, TradeList};
use haiku_player::{
  Body, BowShot, EntityTarget, GameMode, HurtOutcome, MeleeHit, Player,
};
use haiku_world::{
  BlockHit, Difficulty, ExplosionPlan, SetBlockFlags, World,
};

use crate::arrow::{Arrow, ARROW_RULES, ARROW_SIZE, FLAME_TICKS};
use crate::bed_swap::BedSwap;
use crate::boat::{Boat, BoatStep};
use crate::census::Census;
use crate::choir::Choir;
use crate::claims::Claims;
use crate::coats::{decode_coats, encode_coats, first_coat};
use crate::crowd::Crowd;
use crate::door_watch::DoorWatch;
use crate::ender_pearl::{EnderPearl, PearlStep, ARRIVAL_DAMAGE};
use crate::entity::Entity;
use crate::entity_event::EntityEvent;
use crate::entity_kind::EntityKind;
use crate::entity_tick_timing::EntityTickTiming;
use crate::eye_flight::{EyeFlight, EyeStep};
use crate::orb_step::OrbStep;
use crate::projectile::{fly, orient, FlightStep};
use crate::experience_orb::{ExperienceOrb, GROUP_LIMIT, SCAN_INTERVAL};
use crate::falling_block::FallingBlock;
use crate::item_entity::{is_tangible, kind_at, ItemEntity};
use crate::kill_context::KillContext;
use crate::knockback::{along, knock, HURT_KNOCKBACK};
use crate::lightning_bolt::{LightningBolt, DAMAGE, FIRE_TICKS};
use crate::mob::{scatter, Mob, HORSE_TEMPER_MAX};
use crate::mob_shot::MobShot;
use crate::mob_tick_context::MobTickContext;
use crate::natural_spawner::reinforce;
use crate::no_spawn_zones::NoSpawnZones;
use crate::primed_tnt::PrimedTnt;
use crate::reservation::Reservation;
use crate::search_desk::SearchDesk;
use crate::spawn_reason::SpawnReason;
use crate::summon_error::SummonError;
use crate::thrown::{Thrown, WIND_CHARGE_RADIUS};
use cries::use_cue;
use turning::turn_chance;

mod boats;
mod cries;
mod defenders;
mod potions;
mod sweeping;
mod villagers;
mod village_day;
mod village_places;
mod village_rest;
mod village_farm;
mod village_opinions;
mod village_pickup;
mod village_talk;
mod village_births;
mod village_gifts;
mod alarms;
mod village_flight;
mod village_refuge;
mod golems;
mod mooshrooms;
mod turning;
mod village_footing;
mod village_doors;
mod village_crowd;
mod village_ways;
mod village_choice;
mod village_swaps;
mod village_shelter;
mod village_escape;
mod village_manners;
#[cfg(test)]
mod smart_village_tests;
#[cfg(test)]
mod village_way_tests;
#[cfg(test)]
mod village_night_tests;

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

/// Radius in which a strike picks a living target, in blocks (L261).
const CANDIDATE_RADIUS: f64 = 3.0;

/// Distance within which lightning charges a creeper, in blocks (Spec
/// 7.5). It is measured to the creeper's feet, as the other mob distances
/// are. APPROX: the spec gives no height, so the feet are the point.
const CHARGE_RANGE: f64 = 4.0;

/// Health that one iron ingot gives an iron golem, in points (L3509; R576).
const INGOT_HEAL: f32 = 25.0;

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

/// How far the arrow of the player's bow strays from the aim at most, in
/// degrees. APPROX: the spec gives an aim uncertainty of 1 and no unit
/// (L2601, L4763), which is read as degrees (R553).
const BOW_SPREAD_DEG: f64 = 1.0;

/// How far a rider may be from the seat of the boat before the player is
/// taken to have left it, in blocks (R554, own).
const SEAT_SLACK: f64 = 1.0;

/// Knockback of a Snowball's hit, in blocks per tick (APPROX: the spec
/// gives knockback but no strength, own).
const SNOWBALL_KNOCKBACK: f64 = 0.4;

/// Push of a Wind Charge's burst at its centre, in blocks per tick
/// (APPROX: the spec gives the radius and no strength, own). It falls to
/// 0 at the radius.
const WIND_PUSH: f64 = 1.0;

/// Widest gap between two lovers that breed, in blocks (APPROX: the spec
/// says only "close to each other", so 8 blocks is ours, R432). A villager
/// looks as far for a partner (R575).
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
#[derive(Clone, Debug)]
pub struct EntityStore {
  /// The catalog, kept for the life of the store (section 3.0).
  content: &'static Content,
  /// The entities, in id order.
  entities: BTreeMap<EntityId, Entity>,
  /// The reason each live mob was spawned with.
  reasons: BTreeMap<EntityId, SpawnReason>,
  /// Chunks whose saved entities changed since the last take (R70).
  dirty: PosSet<ChunkPos>,
  /// The next id to hand out; ids start at 1 (architecture 4.5).
  next_id: u32,
  /// The wall time of each part of the last tick (stage 10b). It is a
  /// measurement, not state, so it is left out of equality.
  last_tick: EntityTickTiming,
  /// The cells where no hostile creature may appear by natural spawning
  /// or reinforcement (R532). A rule of the place, not state of the
  /// entities, so it is left out of equality.
  no_spawn: NoSpawnZones,
  /// The creepers whose charged blast the last tick reported, so that the
  /// session's `explode_entities` knows the blast is charged (spec 7.5;
  /// R530). Cleared at the start of each tick. Not saved, and left out of
  /// equality.
  charged_blasts: Vec<EntityId>,
  /// The creatures in the back seat of a boat, each with its boat (R568).
  /// A runtime link: ids are not saved, and a loaded creature that stands
  /// in its boat is linked again by the touch rule on the boat's first
  /// tick, so it is left out of equality.
  riders: BTreeMap<EntityId, EntityId>,
  /// Who holds which bed, job site and bell (villager document, section 5;
  /// R574). It is made again from the villagers as their chunks load, so
  /// it is neither saved nor part of equality.
  claims: Claims,
  /// The turns of the villagers to look for a way in this tick, and whether
  /// the switch "Smarter villagers" is on in it (R574, R577). Not saved, and
  /// left out of equality.
  desk: SearchDesk,
  /// The villagers, iron golems and hostile creatures at the start of the
  /// tick, for those that look for one another (R576). Not saved, and left
  /// out of equality.
  census: Census,
  /// Who is in the way of the villagers, from the start of the tick on
  /// (villager document, 16.6; R577). This and the next five are neither
  /// saved nor part of equality.
  crowd: Crowd,
  /// The doors that villagers have moved and that are put back (villager
  /// document, 16.4; R577).
  doors: Vec<DoorWatch>,
  /// The first claims on what the player has placed (villager document,
  /// 16.7; R577).
  reservations: Vec<Reservation>,
  /// The pairs that may swap their beds on this day, the next one last
  /// (villager document, 16.7; R577).
  swaps: Vec<BedSwap>,
  /// The day of the world's clock for which they were listed (R577).
  swap_day: Option<u64>,
  /// The villager near him at which the player looks in this tick with
  /// something in his hands (villager document, 16.9; R577).
  regarded: Option<EntityId>,
  /// Where the player is in the land, while his own place lies in the docks
  /// of an End ship (R602). The session sets it anew in each tick, so it is
  /// neither saved nor part of equality.
  viewer: Option<Vec3>,
  /// What the creatures near the player are heard with (R608). Its chance
  /// is a stream of its own, and it is neither saved nor part of equality.
  choir: Choir,
  /// The arrows that flew in the last tick, in id order (R640,
  /// `flying_arrows`). Neither saved nor part of equality.
  flown: Vec<EntityId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PartialEq for EntityStore {
  /// Two stores are equal when their entities, reasons, dirty chunks, and
  /// next ids are equal. The tick timing is not part of that.
  fn eq(&self, other: &EntityStore) -> bool {
    self.content == other.content
      && self.entities == other.entities
      && self.reasons == other.reasons
      && self.dirty == other.dirty
      && self.next_id == other.next_id
  }
}

impl EntityStore {
  /// An empty store whose first id is 1.
  pub fn new(content: &'static Content) -> EntityStore {
    EntityStore {
      content,
      entities: BTreeMap::new(),
      reasons: BTreeMap::new(),
      dirty: PosSet::default(),
      next_id: 1,
      last_tick: EntityTickTiming::default(),
      no_spawn: NoSpawnZones::none(),
      charged_blasts: Vec::new(),
      riders: BTreeMap::new(),
      claims: Claims::default(),
      desk: SearchDesk::default(),
      census: Census::default(),
      crowd: Crowd::default(),
      doors: Vec::new(),
      reservations: Vec::new(),
      swaps: Vec::new(),
      swap_day: None,
      regarded: None,
      viewer: None,
      choir: Choir::new(),
      flown: Vec::new(),
    }
  }

  /// Replaces the cells where no hostile creature may appear by natural
  /// spawning or as a zombie's reinforcement (R532). A creature that is
  /// already inside is not touched, and summons by command, egg or the
  /// like are not refused.
  pub fn set_no_spawn_zones(&mut self, zones: NoSpawnZones) {
    self.no_spawn = zones;
  }

  /// The cells where no hostile creature may appear by natural spawning
  /// or reinforcement (R532).
  pub fn no_spawn_zones(&self) -> &NoSpawnZones {
    &self.no_spawn
  }

  /// Where the player is in the land, for the creatures that go when he is
  /// far away and for those that a zombie calls: a player aboard an End
  /// ship stands in her docks, and is seen in the land (R602). `None`: his
  /// own place counts. All that is done at the player himself goes by his
  /// own place.
  pub fn set_viewer(&mut self, at: Option<Vec3>) {
    self.viewer = at;
  }

  /// The place that `set_viewer` gave, or that of `player` (R602).
  fn seen_from(&self, player: &Player) -> Vec3 {
    self.viewer.unwrap_or(player.body.pos)
  }

  /// The wall time of each part of the last `tick` (stage 10b). All zero
  /// before the first tick.
  pub fn last_tick(&self) -> EntityTickTiming {
    self.last_tick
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
  /// Checks only the world height, the no-spawn zones of a natural or
  /// reinforcement summon, the loaded chunk, and the body's own space
  /// against solid blocks (L3333). Light and biome rules belong to
  /// the spawner, so command and spawn egg summons skip them (L3462).
  /// Entities do not block a summon (APPROX, no overlap rule in the
  /// spec text).
  ///
  /// # Errors
  ///
  /// `SummonError::OutOfWorld` when the feet block lies outside the
  /// dimension height or `feet` lies off the block grid (R572),
  /// `SummonError::ChunkNotLoaded` when its chunk is
  /// not loaded, and `SummonError::Obstructed` when the body would
  /// overlap a solid block. `SummonError::NoSpawnZone` when `why` is
  /// natural spawning or a reinforcement, the mob is hostile and its cell
  /// lies in a no-spawn zone (R532).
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
    if !on_block_grid(feet) {
      return Err(SummonError::OutOfWorld);
    }
    let at = BlockPos::containing(feet);
    if !w.dimension.heights.contains_y(at.y) {
      return Err(SummonError::OutOfWorld);
    }
    // R532: no hostile creature appears inside a no-spawn zone, whether a
    // natural pack or a reinforcement summons it (stronghold 10.1, 11.4).
    let natural =
      matches!(why, SpawnReason::Natural | SpawnReason::Reinforcement);
    let hostile = def.category == SpawnCategory::Monster;
    if natural && hostile && self.no_spawn.refuses(at) {
      return Err(SummonError::NoSpawnZone);
    }
    if w.chunk(at.chunk()).is_none() {
      return Err(SummonError::ChunkNotLoaded);
    }
    let yaw = rng.next_f32() * FULL_TURN_DEGREES;
    let mut state = Mob::new(mob, self.content, rng);
    // The gear that depends on the difficulty of this moment (R527).
    state.roll_gear(w.difficulty, self.content, rng);
    // The coat of the place where the creature comes into being (R571), or
    // the colour that a mooshroom draws (R596).
    state.set_coat(first_coat(mob, w, at, rng));
    // And the biome type of a villager, which it keeps for life (R574).
    villagers::settle_land(&mut state, at, w);
    // The body is sized after the roll, since a zombie may be a baby.
    let params = Mob::body_params(def, state.is_baby());
    let area = Aabb::of_body(feet, params.width, params.height);
    if !w.collisions(area).is_empty() {
      return Err(SummonError::Obstructed);
    }
    let mut body = Body::new(feet, params);
    body.yaw = yaw;
    body.prev_yaw = yaw;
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

  /// Adds the arrow of the player's bow shot `shot` and returns its id
  /// (Spec 6.6.1; R553). The middle of the arrow starts at the shot's
  /// point, and its way strays from the aim by up to `BOW_SPREAD_DEG`.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_bow(&mut self, shot: &BowShot, rng: &mut Rng) -> EntityId {
    let mut arrow = Arrow::new(
      Some(EntityId::PLAYER),
      true,
      shot.critical,
      shot.pickup,
      shot.flame,
    )
    .with_power(shot.power);
    arrow = arrow.with_punch(shot.punch);
    let speed = shot.velocity.length();
    let aim = shot.velocity.normalized();
    let feet = shot.pos - Vec3::new(0.0, 0.5 * ARROW_SIZE, 0.0);
    let mut body = Body::new(feet, Arrow::body_params());
    body.velocity = scatter(aim, BOW_SPREAD_DEG, rng) * speed;
    self.add(EntityKind::Arrow(arrow), body, None)
  }

  /// Adds an arrow as `shoot_arrow` does, from a bow with the Punch
  /// level `punch`, which adds to the push of its hit (L4742; R546).
  ///
  /// # Panics
  ///
  /// When `punch` is above the maximum of Punch, or the id counter would
  /// pass `u32::MAX`.
  pub fn shoot_punched_arrow(
    &mut self,
    pos: Vec3,
    velocity: Vec3,
    owner: Option<EntityId>,
    punch: u8,
  ) -> EntityId {
    let owner_is_player = owner == Some(EntityId::PLAYER);
    let arrow =
      Arrow::new(owner, owner_is_player, false, owner_is_player, false)
        .with_punch(punch);
    let mut body = Body::new(pos, Arrow::body_params());
    body.velocity = velocity;
    self.add(EntityKind::Arrow(arrow), body, None)
  }

  /// Adds the arrow `shot` of the creature `owner` (bow document, 6 to 9;
  /// R690), and returns its id. It is no critical hit (8.1), and nobody can
  /// pick it up (10).
  ///
  /// # Panics
  ///
  /// When a figure of the shot is out of its range (`Arrow::with_base`,
  /// `with_power`, `with_punch`, `set_tip`), or the id counter would pass
  /// `u32::MAX`.
  pub fn shoot_mob_arrow(
    &mut self,
    shot: MobShot,
    owner: EntityId,
  ) -> EntityId {
    let mut arrow = Arrow::new(Some(owner), false, false, false, shot.flame)
      .with_base(shot.base)
      .with_power(shot.power)
      .with_punch(shot.punch);
    if let Some(tip) = shot.tip {
      arrow.set_tip(tip);
    }
    let feet = shot.from - Vec3::new(0.0, 0.5 * ARROW_SIZE, 0.0);
    let mut body = Body::new(feet, Arrow::body_params());
    body.velocity = shot.velocity;
    self.add(EntityKind::Arrow(arrow), body, None)
  }

  /// Adds a thrown ender pearl that flies at `velocity` from `pos`
  /// (L3843). Its owner is the player, who it teleports on arrival.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_pearl(&mut self, pos: Vec3, velocity: Vec3) -> EntityId {
    self.launch_pearl(EnderPearl::thrown(), pos, velocity)
  }

  /// `shoot_pearl` for the Super Ender Pearl, which flies the same way and
  /// looks different (R725).
  ///
  /// # Panics
  ///
  /// As `shoot_pearl`.
  pub fn shoot_super_pearl(
    &mut self,
    pos: Vec3,
    velocity: Vec3,
  ) -> EntityId {
    self.launch_pearl(EnderPearl::super_thrown(), pos, velocity)
  }

  /// Adds `pearl`, which flies at `velocity` from `pos`.
  fn launch_pearl(
    &mut self,
    pearl: EnderPearl,
    pos: Vec3,
    velocity: Vec3,
  ) -> EntityId {
    let mut body = Body::new(pos, EnderPearl::body_params());
    body.velocity = velocity;
    self.add(EntityKind::EnderPearl(pearl), body, None)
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

  /// Adds a thrown eye of ender at `pos` that drifts toward `door`, the
  /// door cell of the nearest Gatehouse (design 6.5, R536). At the end of
  /// its flight it becomes a dropped item (see `step_eye`).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn shoot_eye(&mut self, pos: Vec3, door: BlockPos) -> EntityId {
    let kind = ThrownKind::EyeOfEnder;
    let body = Body::new(pos, Thrown::body_params(kind));
    self.add(EntityKind::Thrown(Thrown::eye_toward(door)), body, None)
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

  /// Throws out `stack`, which `player` parts with on purpose in a screen,
  /// and returns its id (R579). Wherever there is room for it, it comes to
  /// rest where he does not pick it up again (`ItemEntity::throw_clear`).
  /// He is its thrower.
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn throw_out(
    &mut self,
    stack: ItemStack,
    player: &Player,
    w: &World,
  ) -> EntityId {
    let (from, velocity) = ItemEntity::throw_clear(player, w);
    self.throw_item(stack, from, velocity, Some(EntityId::PLAYER))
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
    self.riders.remove(&id);
    self.release_claims(&removed);
    Some(removed)
  }

  /// The id and the feet of all that is no creature and no lightning bolt,
  /// in id order: what goes along when it comes aboard an End ship (R602).
  pub fn things(&self) -> Vec<(EntityId, Vec3)> {
    self
      .entities
      .values()
      .filter(|e| {
        !matches!(e.kind, EntityKind::Mob(_) | EntityKind::LightningBolt(_))
      })
      .map(|e| (e.id, e.body.pos))
      .collect()
  }

  /// Takes the entity `id` into another space of the End, as `Body::cross`
  /// does, and marks the chunks of both places dirty (R70; R602). An arrow
  /// keeps the block it is stuck in. Creatures never go along, so one in
  /// the back seat of a boat is set down where it sat.
  ///
  /// # Panics
  ///
  /// When `id` is not live. The caller has it from `things`.
  pub fn cross(&mut self, id: EntityId, now: Vec3, prev: Vec3) {
    let entity =
      self.entities.get_mut(&id).expect("what goes aboard is live");
    self.dirty.insert(entity.chunk());
    entity.body.cross(now, prev);
    if let EntityKind::Arrow(arrow) = &mut entity.kind {
      arrow.stuck =
        arrow.stuck.map(|cell| BlockPos::containing(cell.center() + now));
    }
    self.dirty.insert(entity.chunk());
    self.riders.retain(|_, boat| *boat != id);
  }

  /// Removes the ender pearls in flight, for a player who falls asleep:
  /// one that lands would fetch him back (R602).
  pub fn forget_pearls(&mut self) {
    let pearls: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| matches!(e.kind, EntityKind::EnderPearl(_)))
      .map(|e| e.id)
      .collect();
    for id in pearls {
      self.remove(id);
    }
  }

  /// The arrows that flew in the last tick, in id order, each with the
  /// middle of its box before it and after it (R640): also one that stuck
  /// at the end of it, since what it met on the way it has met. One that
  /// struck a creature or the player is gone. An arrow that was shot since
  /// then has not flown yet, and one whose chunk does not tick stands
  /// still, so neither is among them.
  pub fn flying_arrows(&self) -> Vec<(EntityId, Vec3, Vec3)> {
    self
      .flown
      .iter()
      .filter_map(|id| self.entities.get(id))
      .map(|e| {
        let now = e.body.aabb().center();
        (e.id, now - (e.body.pos - e.body.prev_pos), now)
      })
      .collect()
  }

  /// The arrows that stick in a block whose cell has its middle within
  /// `area`, in id order, each with that cell (R640).
  pub fn arrows_stuck_in(&self, area: Aabb) -> Vec<(EntityId, BlockPos)> {
    self
      .entities
      .values()
      .filter_map(|e| match &e.kind {
        EntityKind::Arrow(arrow) => Some((e.id, arrow.stuck?)),
        _ => None,
      })
      .filter(|(_, cell)| area.contains(cell.center()))
      .collect()
  }

  /// Frees the arrow `id` from where it sticks, if it does, and lets it fly
  /// on with `velocity` from `at`, the middle of its box: an arrow that
  /// rings on something that it cannot hurt (R640). Where it was at the
  /// beginning of the tick it keeps, so it is seen to come and to go.
  ///
  /// # Panics
  ///
  /// When `id` is no live arrow. The caller has it from `flying_arrows` or
  /// from `arrows_stuck_in`.
  pub fn turn_arrow(&mut self, id: EntityId, at: Vec3, velocity: Vec3) {
    let entity = self.entities.get_mut(&id).expect("the arrow is live");
    let from = entity.chunk();
    let EntityKind::Arrow(arrow) = &mut entity.kind else {
      panic!("{id:?} is no arrow and rings on nothing");
    };
    arrow.stuck = None;
    arrow.stuck_ticks = 0;
    let body = &mut entity.body;
    body.pos = at - (body.aabb().center() - body.pos);
    body.velocity = velocity;
    orient(body);
    let to = entity.chunk();
    self.dirty.insert(from);
    self.dirty.insert(to);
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

  /// The number of mobs of `category` in the whole store, which the
  /// natural spawner holds against its cap. Villagers and iron golems are
  /// left out: a village would stop the animals of the whole world (R574,
  /// R576).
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
      .filter(|e| !is_settler(e))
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

  /// The entity that a ray from `from` to `to` hits first.
  ///
  /// Only living mobs can be hit (architecture 3.7). The result is the
  /// nearest hit along the ray, with its distance from `from`.
  pub fn raycast(&self, from: Vec3, to: Vec3) -> Option<EntityTarget> {
    self.raycast_past(from, to, None)
  }

  /// `raycast`, with the ray passing through the entity `skip`: the boat
  /// the player sits in, which a look down would else always hit (R554).
  pub fn raycast_past(
    &self,
    from: Vec3,
    to: Vec3,
    skip: Option<EntityId>,
  ) -> Option<EntityTarget> {
    let len = (to - from).length();
    let mut best: Option<EntityTarget> = None;
    for entity in self.entities.values() {
      let living = is_living_mob(entity);
      let boat = matches!(entity.kind, EntityKind::Boat(_));
      if !(living || boat) || skip == Some(entity.id) {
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
          living,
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

  /// Whether an entity that nothing can be pushed through overlaps `area`,
  /// the half block that the lid of a shulker box moves into (the owner,
  /// R682). Boats and shulkers are of that kind, and of the two the game has
  /// the boats. Any other creature, an item or an orb is no hindrance.
  pub fn stops_a_lid(&self, area: Aabb) -> bool {
    self
      .entities
      .values()
      .filter(|e| matches!(e.kind, EntityKind::Boat(_)))
      .any(|e| e.body.aabb().intersects(&area))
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
  /// (R302: a stone pressure plate ignores them). An effect cloud is left
  /// out: it has no weight, so it presses no plate and touches no string
  /// (R548, APPROX: the documents do not say). The box of an experience orb
  /// is as high as its room (`ExperienceOrb::weight`; R677).
  pub fn occupant_boxes(&self) -> Vec<(Aabb, bool)> {
    let of = |e: &Entity| match e.kind {
      EntityKind::ExperienceOrb(_) => ExperienceOrb::weight(&e.body),
      _ => e.body.aabb(),
    };
    self
      .entities
      .values()
      .filter(|e| !matches!(e.kind, EntityKind::EffectCloud(_)))
      .map(|e| (of(e), is_living_mob(e)))
      .collect()
  }

  /// Whether the box of an entity overlaps `area`: of any that
  /// `occupant_boxes` lists, so an effect cloud does not count. It makes no
  /// list, since an End ship asks for cell after cell (R603).
  pub fn occupied(&self, area: Aabb) -> bool {
    self.entities.values().any(|e| {
      !matches!(e.kind, EntityKind::EffectCloud(_))
        && e.body.aabb().intersects(&area)
    })
  }

  /// Whether a hostile living mob overlaps `area` (Spec 9.8.2).
  pub fn monsters_near(&self, area: Aabb) -> bool {
    self.entities.values().any(|e| {
      is_living_mob(e)
        && self.is_hostile(e)
        && e.body.aabb().intersects(&area)
    })
  }

  /// The number of living mobs of `kind` whose box overlaps `area`: what
  /// a spawner counts to keep its cap (R540). A dead mob that has not yet
  /// been removed does not count.
  ///
  /// # Panics
  ///
  /// When the count does not fit in `u32`, which needs over four billion
  /// entities.
  pub fn count_living_in(&self, kind: MobKind, area: Aabb) -> u32 {
    let n = self
      .entities
      .values()
      .filter(|e| is_living_mob(e))
      .filter(|e| matches!(&e.kind, EntityKind::Mob(m) if m.kind == kind))
      .filter(|e| e.body.aabb().intersects(&area))
      .count();
    u32::try_from(n).expect("entity count fits u32")
  }

  /// Applies `amount` damage from `src` to the mob `id`.
  ///
  /// When `src` carries a position and its type is not in the
  /// no-knockback group, the mob is also pushed away from that place by
  /// the default hurt of 0.4 (L4740; R546). A caller must therefore not
  /// push the mob by hand for the same blow. A source without a position
  /// has no direction and does not push.
  ///
  /// When the blow kills, the mob's loot and experience fall where it
  /// stood (Spec 8.6), or its experience feeds the sculk catalyst near by
  /// (R679). Returns None when `id` is not a live mob or the damage window
  /// refuses the blow.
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
    let outcome = self.hurt_with(id, src, amount, (0, false), ctx)?;
    // A blow that carries a place pushes the victim away from it, as
    // every hit outside the no-knockback group does (L4740; R546). A
    // blow without a place has no direction to push along.
    if let (false, Some(from)) = (src.kind.no_knockback(), src.position) {
      let resistance = self.resistance_of(id);
      if let Some(entity) = self.entities.get_mut(&id) {
        let pos = entity.body.pos;
        let push = along(
          pos.x - from.x,
          pos.z - from.z,
          HURT_KNOCKBACK,
          ctx.rng,
        );
        knock(&mut entity.body, push, HURT_KNOCKBACK, resistance);
        reel(entity);
      }
    }
    Some(outcome)
  }

  /// The knockback resistance of the mob `id`, 0 when it is not a mob
  /// (spec 10.4.1; R546).
  fn resistance_of(&self, id: EntityId) -> f64 {
    match self.entities.get(&id).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => mob.knockback_resistance(self.content),
      _ => 0.0,
    }
  }

  /// As `hurt`, for a blow with a Looting level and a charged-blast mark
  /// in `marks` (spec 3.6, 7.5, 8.5; R530). A kill of the blow rolls its
  /// loot with them.
  ///
  /// A villager that a zombie kills may turn into a zombie villager instead
  /// of dying (villager document, 13.4; R576). The outcome says `killed` all
  /// the same, and nothing drops.
  ///
  /// Of a death within 8 blocks of a sculk catalyst no orbs are left: the
  /// nearest one gets the experience that a kill by the player would have
  /// left, whatever the cause of the death (R679).
  fn hurt_with(
    &mut self,
    id: EntityId,
    src: &DamageSource,
    amount: f32,
    marks: (u8, bool),
    ctx: &mut MobTickContext<'_>,
  ) -> Option<HurtOutcome> {
    let (looting, charged_blast) = marks;
    let content = self.content;
    let bitten = src.attacker.is_some_and(|by| self.infects(by));
    let striker = src.attacker.and_then(|by| {
      if by == EntityId::PLAYER {
        return Some(ctx.player.body.pos);
      }
      self.entities.get(&by).map(|one| one.body.pos)
    });
    let entity = self.entities.get_mut(&id)?;
    let on_fire = entity.body.fire_ticks > 0;
    let pos = entity.body.pos;
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return None;
    };
    let before = mob.health;
    let outcome = mob.hurt(src, amount, content)?;
    // The blow of the player and an arrow carry no place, so a villager
    // runs from where the one stands that struck it (villager document,
    // 13.1; R576).
    if mob.kind == MobKind::Villager
      && src.position.is_none()
      && outcome.dealt > 0.0
    {
      let state = mob.villager.as_deref_mut();
      let villager = state.expect("a villager has its state");
      villager.day.alarm.hurt(striker);
    }
    if outcome.killed
      && bitten
      && mob.kind == MobKind::Villager
      && ctx.rng.chance(turn_chance(ctx.world.difficulty))
    {
      self.turn(id, MobKind::ZombieVillager, ctx.world, ctx.rng);
      // It is no death, so what is heard is the zombie (R608).
      self.cry_as(id, MobKind::Zombie, MobCue::Infect, ctx.player);
      return Some(outcome);
    }
    let struck = mob.kind == MobKind::Villager
      && src.attacker_is_player
      && outcome.dealt > 0.0;
    let mut loot = Vec::new();
    let mut xp = 0;
    let mut catalyst = None;
    if outcome.killed {
      let mut kill =
        KillContext::of(mob, src, on_fire).with_looting(looting);
      if charged_blast {
        kill = kill.with_charged_blast();
      }
      loot = mob.loot(kill, content, ctx.rng);
      catalyst = ctx.world.catalyst_near(pos);
      if catalyst.is_some() {
        kill = kill.whoever_did_it();
      }
      xp = mob.experience(kill, content, ctx.rng);
    }
    self.dirty.insert(BlockPos::containing(pos).chunk());
    if outcome.killed {
      // R574: the places of a villager are free at once (5.4 there), and
      // so is the bed it was killed in.
      self.clear_deathbed(id, ctx.world);
      self.bury_claims(id);
      self.drop_stacks(pos, loot, ctx.rng);
      match catalyst {
        Some(at) => ctx.world.feed_catalyst(at, pos, xp),
        None => self.drop_xp(pos, xp),
      }
    }
    self.cry_harm(id, before, src.kind, ctx.player);
    if struck {
      // R575: a villager minds a blow of the player, and the others mind a
      // killing that they see (villager document, 9.1).
      self.player_struck(id, outcome.killed, ctx.world);
    }
    Some(outcome)
  }

  /// Applies a player's melee hit to the mob `id` and pushes it back.
  ///
  /// The push is the default hurt of 0.4 away from the player plus the
  /// weapon's own strength along the way the player faces (L4740,
  /// L4741; R546). The Knockback level and the sprint bonus are in
  /// `hit.knockback`. The two are added into one push, which halves the
  /// creature's old motion once. The Smite and Bane of Arthropods points
  /// for the mob's kind are added to the damage (R335), and the Looting
  /// level of the weapon raises the drops of a kill (R530). The push
  /// is given also when the blow kills: the body of a dying creature
  /// still flies. Returns None as `hurt` does.
  ///
  /// APPROX: the spec gives the hurt's 0.4 away from the source (L4740)
  /// and the weapon's strength along the facing (L4741), but does not
  /// say whether the two add or whether the weapon part replaces the
  /// 0.4. They are added into one push, halved once, and the lift is
  /// 0.4 plus the weapon part.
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
    if self.hit_boat(id, hit.damage, ctx) {
      return None;
    }
    let bonus = match self.entities.get(&id).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => {
        let def = self.content.mob(mob.kind);
        hit.victim_bonus(def.undead, def.arthropod)
      }
      _ => 0.0,
    };
    let marks = (hit.looting, false);
    let damage = hit.damage + bonus;
    let around = self.entities.get(&id).map(|e| e.body.aabb());
    let outcome = self.hurt_with(id, &hit.source, damage, marks, ctx)?;
    // R671: the sword goes on to those beside it.
    if let (Some(points), Some(around)) = (hit.sweep, around) {
      self.sweep((id, around), points, hit, ctx);
    }
    let from = ctx.player.body.pos;
    let yaw = f64::from(ctx.player.body.yaw).to_radians();
    let resistance = self.resistance_of(id);
    if let Some(entity) = self.entities.get_mut(&id) {
      let pos = entity.body.pos;
      let weapon = f64::from(hit.knockback);
      let away =
        along(pos.x - from.x, pos.z - from.z, HURT_KNOCKBACK, ctx.rng);
      let facing = along(-yaw.sin(), yaw.cos(), weapon, ctx.rng);
      let push = (away.0 + facing.0, away.1 + facing.1);
      knock(&mut entity.body, push, HURT_KNOCKBACK + weapon, resistance);
      reel(entity);
    }
    Some(outcome)
  }

  /// Sets a boat of `wood` with its bottom at `feet` and its bow along
  /// `yaw`, and returns its id (Spec 8.10.4; R554).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn set_boat(
    &mut self,
    wood: WoodType,
    feet: Vec3,
    yaw: f32,
  ) -> EntityId {
    let mut body = Body::new(feet, Boat::body_params());
    body.yaw = yaw;
    body.prev_yaw = yaw;
    self.add(EntityKind::Boat(Boat::new(wood)), body, None)
  }

  /// Sits `player` in the boat `id` (R554). Returns false when `id` is no
  /// boat, or the player sneaks, sits in a boat already, or is a
  /// spectator, or is dead or in bed (R564: a sleeper would ride on
  /// asleep, with the bed taken), or is `spared` (R640: he falls to the
  /// harbour, and in a boat he would not come down).
  pub fn board(&self, id: EntityId, player: &mut Player) -> bool {
    let Some(entity) = self.entities.get(&id) else {
      return false;
    };
    let free = player.vehicle.is_none()
      && !player.sneaking
      && !player.dead
      && !player.spared
      && player.sleep == haiku_player::SleepState::Awake
      && player.game_mode != GameMode::Spectator;
    if !free || !matches!(entity.kind, EntityKind::Boat(_)) {
      return false;
    }
    player.board(id, Boat::seat(&entity.body));
    true
  }

  /// Strikes the boat `id` for `points`, and breaks it when it has taken
  /// enough, which drops it as an item (Spec 8.10.4; R554). In creative
  /// one blow breaks it and the boat does not drop, as a block broken
  /// there drops nothing (APPROX). The slots of a chest spill either way,
  /// and a creature in the back seat is set down (R568). Returns false
  /// when `id` is no boat.
  fn hit_boat(
    &mut self,
    id: EntityId,
    points: f32,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let EntityKind::Boat(boat) = &mut entity.kind else {
      return false;
    };
    let creative = ctx.player.abilities.infinite_materials;
    if !boat.hit(points) && !creative {
      return true;
    }
    self.break_boat(id, !creative, ctx);
    true
  }

  /// Frees a player whose boat is gone, or who was moved out of it by
  /// something else, such as a command or a portal, or who died (R554).
  fn check_rider(&self, player: &mut Player) {
    let Some(id) = player.vehicle else {
      return;
    };
    let seated = self.entities.get(&id).is_some_and(|entity| {
      let off = Boat::seat(&entity.body) - player.body.pos;
      matches!(entity.kind, EntityKind::Boat(_))
        && off.length() < SEAT_SLACK
    });
    if seated && player.dead {
      // R564: a death between his tick and this one is reported in the
      // next tick, and its drops fall from the bottom of the boat. The
      // last position is lifted too, since the view is drawn between the
      // two until the next tick of the dead player sets it (R586).
      let feet = player.saved_feet();
      let lift = feet - player.body.pos;
      player.body.pos = feet;
      player.body.prev_pos = player.body.prev_pos + lift;
    }
    if !seated || player.dead || player.game_mode == GameMode::Spectator {
      player.vehicle = None;
    }
  }

  /// Applies the item in `hand` to the mob `id`, when the pair has a use.
  ///
  /// Shears shear a sheep, a bucket milks a cow, and flint and steel or a
  /// fire charge light a creeper (Spec 7.2, 8.3, 2113). An iron ingot heals
  /// an iron golem (L3509; R576), and a golden apple begins the cure of a
  /// zombie villager with Weakness (villager document, 13.5; R576). The item
  /// takes its wear or is used up, or is replaced. A player with infinite
  /// materials keeps the ingot and the apple (L4172; R576). A mooshroom has
  /// a method of its own, `use_on_mooshroom` (R596). Returns false when
  /// nothing happens and the item stays.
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
    let keeps = ctx.player.abilities.infinite_materials;
    let slot = ctx.player.inventory.hand_mut(hand);
    let outcome = match self.entities.get_mut(&id) {
      Some(entity) => {
        let pos = entity.body.pos;
        match &mut entity.kind {
          EntityKind::Mob(mob) if mob.health > 0.0 => {
            apply_use(mob, item, slot, keeps, content, ctx.rng)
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
        if let Some(cue) = use_cue(item) {
          self.cry(id, cue, ctx.player);
        }
        true
      }
      None => false,
    }
  }

  /// Feeds the animal `id` the item in `hand` when that item is one of
  /// its breeding foods (Spec 8.5.1; R432) or, for a horse, one of its
  /// feeding foods (Spec 8.5.3; R433). A golden food does both for a
  /// horse (R434). A food that tames an untamed animal is a taming use
  /// and is not fed (L3643; R434). The food is used up when it takes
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
    let def = content.mob(mob.kind);
    // APPROX: a wild cat's first raw fish is a taming use, not a breeding
    // use, since L3643 says raw fish tames a cat (R434).
    let taming_foods: &[ItemKind] = match def.tame.as_ref() {
      Some(rule) => rule.foods,
      None => &[],
    };
    if !mob.tamed && taming_foods.contains(&food) {
      return false;
    }
    // Both run, so a golden food heals a horse and also breeds it (R434).
    let fed = mob.feed_horse(food);
    let bred = mob.feed(food, def.breed_foods);
    if !fed && !bred {
      return false;
    }
    eat_one(slot);
    self.dirty.insert(chunk);
    self.cry(id, MobCue::Eat, ctx.player);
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
    self.cry(id, MobCue::Eat, ctx.player);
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
    self.cry(id, MobCue::Saddle, ctx.player);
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
    if mob.health <= 0.0 || !mob.kind.is_horse_family() || mob.tamed {
      return false;
    }
    let roll = ctx.rng.below(HORSE_TEMPER_MAX as u32);
    if !mob.ride_attempt(roll) {
      return false;
    }
    let refuses = !mob.tamed;
    self.dirty.insert(chunk);
    if refuses {
      self.cry(id, MobCue::Angry, ctx.player);
    }
    true
  }

  /// Writes `list` back to the villager `id` from its trading screen
  /// (R431) and marks its chunk, since the trades are saved (R574).
  /// Returns false, and changes nothing, when no villager has that id,
  /// which happens when it is gone, and when the list is not of the
  /// villager's own profession: it lost that job meanwhile, and gets one
  /// only at a job site. The trades are then dropped.
  pub fn set_trades(&mut self, id: EntityId, list: TradeList) -> bool {
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return false;
    };
    let Some(villager) = mob.villager() else {
      return false;
    };
    if villager.job().profession() != Some(list.profession()) {
      return false;
    }
    mob.set_trades(list);
    self.dirty.insert(chunk);
    true
  }

  /// Applies an explosion to the entities it reaches (Spec 5.6.2 step 3).
  ///
  /// Every entity within twice the radius takes damage by the distance
  /// and exposure rules, and is pushed away from the centre. Items and
  /// orbs in the blast are destroyed (L3816, L4085). TNT that is already
  /// primed is pushed from its own position (L2096) and keeps its fuse:
  /// the short fuse is for TNT blocks (L2116; R572).
  /// The player takes the same damage, with an APPROX push (R105). A blast
  /// comes from its centre, also one that no creature made, so a raised
  /// shield stops it from before him, and with it the push (R650).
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
    // A blast of a charged creeper marks its kills, and one of the
    // creatures it kills that have a head drops it (spec 7.5; R530).
    let charged = blast
      .source
      .attacker
      .is_some_and(|attacker| self.charged_blasts.contains(&attacker));
    let mut heads: Vec<(HeadKind, Vec3)> = Vec::new();
    let content = self.content;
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
      // The victim's knockback resistance cuts the push (L2096; R546).
      let resistance = match &entity.kind {
        EntityKind::Mob(mob) => mob.knockback_resistance(content),
        _ => 0.0,
      };
      let strength =
        PrimedTnt::blast_knockback(ratio, exposure, resistance);
      let is_mob = matches!(entity.kind, EntityKind::Mob(_));
      let victim = match &entity.kind {
        EntityKind::Mob(mob) => Some((mob.kind, entity.body.pos)),
        _ => None,
      };
      let removed = match &mut entity.kind {
        EntityKind::Mob(_) => {
          let eye = entity.body.pos
            + Vec3::new(0.0, entity.body.params.eye_height, 0.0);
          blast_push(&mut entity.body, centre, eye, strength, 0.0);
          false
        }
        EntityKind::Item(item) => item.blast(),
        EntityKind::ExperienceOrb(orb) => orb.blast(),
        EntityKind::PrimedTnt(_) => {
          let point = entity.body.pos;
          blast_push(&mut entity.body, centre, point, strength, 0.0);
          false
        }
        _ => false,
      };
      if removed {
        self.remove(id);
      } else if is_mob {
        let marks = (0, charged);
        let outcome =
          self.hurt_with(id, &blast.source, damage, marks, ctx);
        let killed = outcome.is_some_and(|out| out.killed);
        if let (true, true, Some((kind, at))) = (charged, killed, victim) {
          if let Some(head) = HeadKind::of_mob(kind) {
            heads.push((head, at));
          }
        }
      }
    }
    if !heads.is_empty() {
      // Of all the creatures the blast killed, one at random drops its
      // head (spec 7.5).
      let count = u32::try_from(heads.len()).expect("few heads");
      let (head, at) = heads[ctx.rng.below(count) as usize];
      let stack = ItemStack::of(ItemKind::Head(head), 1, self.content);
      self.drop_stacks(at, vec![stack], ctx.rng);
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
        let src = blast.source.at(centre);
        let outcome = ctx.player.hurt(&src, damage, ctx.world, ctx.rng);
        if outcome.blocked {
          return;
        }
        // The player's push points toward the source (R546).
        let dir = centre - aabb.center();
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
  /// `pos`. The strike is valid only while it rains at that cell, and
  /// only in a ticking chunk: a rod or a creature may draw it into one
  /// that does not tick, where nothing changes (L5969) and nothing would
  /// step the bolt and take it away (R572). A
  /// bolt damages and sets fire to the mobs and player within its
  /// damage radius, and charges each creeper within `CHARGE_RANGE`
  /// (Spec 7.5).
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
    if is_tangible(player)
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
    let cell = BlockPos::containing(strike);
    if !ctx.world.is_raining_at(cell)
      || !ctx.ticking.contains(&cell.chunk())
    {
      return;
    }
    let body = Body::new(strike, LightningBolt::body_params());
    self.add(EntityKind::LightningBolt(LightningBolt::new()), body, None);
    for id in self.ids() {
      self.strike_mob(id, strike, ctx);
    }
    if is_tangible(ctx.player)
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
  /// The blob layout is ours (R105): a count, the tagged entries, and the
  /// coats of `coats.rs` when a creature wears one (R571).
  ///
  /// # Panics
  ///
  /// When the chunk holds more than `u32::MAX` entities.
  pub fn encode_chunk(&self, pos: ChunkPos) -> Vec<u8> {
    self.encode_ids(&self.saved_ids(pos))
  }

  /// The ids of the entities that the blob of each chunk holds, in the
  /// order of `encode_chunk`, from one walk over the store (R585). A chunk
  /// that holds none is not listed. `encode_ids` makes the blob of a list.
  pub fn saved_by_chunk(&self) -> HashMap<ChunkPos, Vec<EntityId>> {
    let mut out: HashMap<ChunkPos, Vec<EntityId>> = HashMap::new();
    for entity in self.entities.values().filter(|e| is_saved(e)) {
      out.entry(entity.chunk()).or_default().push(entity.id);
    }
    out
  }

  /// The blob of every chunk that holds saved entities, as `encode_chunk`
  /// gives it, for a store that is given up with its world. It takes one
  /// walk over the store and not one for each chunk (R720).
  ///
  /// # Panics
  ///
  /// As `encode_chunk`.
  pub fn blobs_by_chunk(&self) -> HashMap<ChunkPos, Vec<u8>> {
    let members = self.saved_by_chunk();
    let blobs = members.iter().map(|(pos, ids)| {
      (*pos, self.encode_ids(ids))
    });
    blobs.collect()
  }

  /// The chunk blob of the entities `members`, which are those of one
  /// chunk as `saved_by_chunk` lists them, or none.
  ///
  /// # Panics
  ///
  /// When one of them is not live, or for more than `u32::MAX` of them.
  pub fn encode_ids(&self, members: &[EntityId]) -> Vec<u8> {
    let mut w = BinWriter::new();
    let count = u32::try_from(members.len()).expect("entity count fits u32");
    w.u32(count);
    let mut records = Vec::with_capacity(members.len());
    for id in members {
      let entity = self.entities.get(id).expect("saved ids are live");
      entity.encode(&mut w, self.content);
      records.push(entity);
    }
    // R571: the coats follow the last record.
    encode_coats(&records, &mut w);
    w.into_bytes()
  }

  /// Captures the chunk blob of `pos` and removes its entities.
  ///
  /// Unlike `remove`, this records nothing dirty: the caller saves the
  /// blob it gets back (architecture section 7, R70). It walks over the
  /// store once (R720), so whoever gives all of it up takes
  /// `blobs_by_chunk`.
  ///
  /// # Panics
  ///
  /// When the chunk holds more than `u32::MAX` entities.
  pub fn take_chunk(&mut self, pos: ChunkPos) -> Vec<u8> {
    let ids = self.ids_at(pos);
    let is_kept = |id: &EntityId| self.get(*id).is_some_and(is_saved);
    let saved: Vec<EntityId> = ids.iter().copied().filter(is_kept).collect();
    let blob = self.encode_ids(&saved);
    for id in ids {
      if let Some(entity) = self.entities.remove(&id) {
        // R574: nobody takes the bed of a villager that is away.
        self.shelve_claims(&entity, pos);
      }
      self.reasons.remove(&id);
      self.riders.remove(&id);
    }
    blob
  }

  /// Adds the entities of a chunk blob with fresh ids.
  ///
  /// A mob in a retired save slot, a dropped item the catalog lacks and a
  /// falling block whose state it lacks are dropped here and take no id
  /// (see `Entity::decode`, R572). Nothing is recorded dirty, so such a
  /// record stays in the saved blob until the chunk is saved for another
  /// reason. The one exception is a villager that finds a place of its own
  /// taken, which loses it (`reclaim_places`, R574).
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
    // The record each loaded entity was read from (R571).
    let mut records = Vec::new();
    for record in 0..count {
      let next = self.next_id + loaded.len() as u32;
      let id = EntityId(next);
      // A retired mob comes back as None and is dropped (spec 1).
      if let Some(entity) = Entity::decode(&mut r, ctx, id)? {
        loaded.push(entity);
        records.push(record);
      }
    }
    // R571: the coats follow the last record; an older blob ends here.
    decode_coats(&mut r, &mut loaded, &records)?;
    r.finish()?;
    for mut entity in loaded {
      self.next_id = self.next_id.checked_add(1).expect("ids run out");
      self.reclaim_places(&mut entity);
      self.entities.insert(entity.id, entity);
    }
    Ok(())
  }

  /// Advances the entities in `ctx.ticking` in id order (Spec 8.2.9).
  ///
  /// Each ticked entity ages by one tick and runs its own step. A mob
  /// then applies the harm, arrow, and egg it produced, and may despawn.
  /// Entities outside the ticking set are not ticked (R57). Their frozen
  /// mobs, and the hostile mobs outside `ctx.live`, are checked by
  /// `sweep_frozen` at the end. What has fallen into the void is removed
  /// (R602). Entities spawned during the tick wait for the next one. The
  /// wall time of each part is kept for `last_tick` (stage 10b), and the
  /// timing does not change the tick's result.
  ///
  /// # Panics
  ///
  /// When an entity age passes `u32::MAX`.
  pub fn tick(&mut self, ctx: &mut MobTickContext<'_>) -> Vec<EntityEvent> {
    self.charged_blasts.clear();
    self.flown.clear();
    self.check_rider(ctx.player);
    let ids = self.ticking_ids(ctx.ticking);
    self.begin_villagers(ctx);
    self.choir.begin();
    let mut events = Vec::new();
    let mut timing = EntityTickTiming::default();
    for &id in &ids {
      let Some(mut entity) = self.entities.remove(&id) else {
        continue;
      };
      let is_mob = matches!(entity.kind, EntityKind::Mob(_));
      let is_item = matches!(
        entity.kind,
        EntityKind::Item(_) | EntityKind::ExperienceOrb(_)
      );
      let mark = Instant::now();
      let searched = self.desk.time();
      let before = entity.chunk();
      entity.age = entity.age.checked_add(1).expect("entity age fits u32");
      let removed = self.step_kind(id, &mut entity, ctx, &mut events);
      let after = entity.chunk();
      if after != before {
        self.dirty.insert(before);
        self.dirty.insert(after);
      }
      // R564: a boat is saved where it lies, so one that moved or turned
      // inside its chunk marks the chunk too (R70 has the border). A
      // boat at rest marks nothing.
      let rowed = matches!(entity.kind, EntityKind::Boat(_))
        && (entity.body.pos != entity.body.prev_pos
          || entity.body.yaw != entity.body.prev_yaw);
      if rowed {
        self.dirty.insert(after);
      }
      if removed {
        self.dirty.insert(after);
        self.reasons.remove(&id);
      } else {
        self.entities.insert(id, entity);
        self.mob_follow_up(id, ctx);
        // A defender that has fallen is reported once (R534).
        if is_mob {
          events.extend(self.take_defender_death(id));
          self.tick_danger(id, ctx);
          self.tick_voice(id, ctx);
        }
      }
      if is_mob {
        // The searches for a way are a part of their own (R577).
        let searches = self.desk.time() - searched;
        timing.mob_ticks += mark.elapsed().saturating_sub(searches);
      } else if is_item {
        timing.item_ticks += mark.elapsed();
      }
    }
    let mark = Instant::now();
    let searched = self.desk.time();
    self.breed_pairs(&ids, ctx);
    self.settle_villagers(&ids, ctx);
    self.choir.end();
    let searches = self.desk.time() - searched;
    timing.breeding = mark.elapsed().saturating_sub(searches);
    timing.routes = self.desk.time();
    let mark = Instant::now();
    self.sweep_void(ctx.world);
    self.sweep_frozen(ctx);
    timing.sweep = mark.elapsed();
    self.last_tick = timing;
    events
  }

  /// The live entities whose chunk is in `ticking`, in id order.
  fn ticking_ids(&self, ticking: &[ChunkPos]) -> Vec<EntityId> {
    let set: PosSet<ChunkPos> = ticking.iter().copied().collect();
    self
      .entities
      .values()
      .filter(|e| set.contains(&e.chunk()))
      .map(|e| e.id)
      .collect()
  }

  /// Removes every entity that has fallen into the void (L70; R602). It
  /// leaves nothing behind.
  fn sweep_void(&mut self, w: &World) {
    let lost: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| w.in_void(e.body.pos))
      .map(|e| e.id)
      .collect();
    for id in lost {
      self.remove(id);
    }
  }

  /// Checks the removal rules that run after the ticks (owner, 2026-12-03).
  ///
  /// A hostile mob (`SpawnCategory::Monster`) whose chunk is not in
  /// `ctx.live` is outside the simulation distance, and is removed at
  /// once, whether or not its chunk ticks, unless it is persistent
  /// (Spec 8.2.9). Then the frozen mobs, which are the mobs whose chunk
  /// is not in `ctx.ticking`, get the despawn rules.
  /// A frozen mob runs no follow-up step, so `despawns` is checked here
  /// with the player's position and the difficulty (Spec 3.1). A frozen
  /// mob past 128 blocks is removed at once. Every removal goes through
  /// `remove`, which marks its chunk dirty and clears its reason. A frozen
  /// mob is not ticked, so its idle counter does not advance: the random
  /// rule of `despawns` can fire only for a mob already idle past its
  /// limit when it froze. Non-mob entities are left alone.
  fn sweep_frozen(&mut self, ctx: &mut MobTickContext<'_>) {
    let live: PosSet<ChunkPos> = ctx.live.iter().copied().collect();
    let outside: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| self.category_of(e) == Some(SpawnCategory::Monster))
      .filter(|e| !live.contains(&e.chunk()))
      .filter(|e| !is_persistent_mob(e))
      .map(|e| e.id)
      .collect();
    for id in outside {
      self.remove(id);
    }
    let ticking: PosSet<ChunkPos> = ctx.ticking.iter().copied().collect();
    let frozen: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| matches!(e.kind, EntityKind::Mob(_)))
      .filter(|e| !ticking.contains(&e.chunk()))
      .map(|e| e.id)
      .collect();
    let content = self.content;
    let difficulty = ctx.world.difficulty;
    let player = self.seen_from(ctx.player);
    for id in frozen {
      let Some(entity) = self.entities.get_mut(&id) else {
        continue;
      };
      if despawns(content, entity, player, difficulty, ctx.rng) {
        self.remove(id);
      }
    }
  }

  /// The ids of saved entities in `pos`, in id order (lightning excluded).
  fn saved_ids(&self, pos: ChunkPos) -> Vec<EntityId> {
    self
      .entities
      .values()
      .filter(|e| e.chunk() == pos && is_saved(e))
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
        // What only a villager does, before its body moves (R574).
        if mob.kind == MobKind::Villager && mob.health > 0.0 {
          self.live_villager(id, mob, &mut entity.body, ctx);
        }
        // A creeper flees from a cat (spec 7.4), a skeleton and a wither
        // skeleton from a wolf (spec 6.4, 8.4; R530).
        let scare = match mob.kind {
          MobKind::Creeper => {
            self.nearest_living(MobKind::Cat, entity.body.pos)
          }
          MobKind::Skeleton | MobKind::WitherSkeleton => {
            self.nearest_living(MobKind::Wolf, entity.body.pos)
          }
          _ => None,
        };
        // R576: a zombie goes for a villager too, and a golem for a zombie.
        let prey = self.prey_of((id, age), mob, &entity.body, ctx);
        mob.set_prey(prey);
        // R690: and for one that has struck it.
        let foe = self.foe_of(mob, &entity.body, ctx.world.difficulty);
        mob.set_foe(foe);
        let from_mob = mob.tick(id, &mut entity.body, ctx, scare);
        // A charged creeper's blast is marked for `explode_entities`.
        if mob.charged
          && from_mob.iter().any(|e| matches!(e, EntityEvent::Exploded(_)))
        {
          self.charged_blasts.push(id);
        }
        // A creature that blew up with effects on it leaves a cloud of
        // them (creature spec 7.3; R548).
        if from_mob.iter().any(|e| matches!(e, EntityEvent::Exploded(_))) {
          self.leave_carried_cloud(mob, entity.body.pos);
        }
        events.extend(from_mob);
        // R568: a creature in the back seat of a boat stays on it.
        self.hold_seat(id, &mut entity.body);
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
        if u64::from(age).is_multiple_of(SCAN_INTERVAL) {
          self.absorb_orbs(orb, &entity.body, &*ctx.world);
        }
        let body = &mut entity.body;
        let end = orb.tick(body, age, &*ctx.world, ctx.player, ctx.rng);
        if end == OrbStep::Taken {
          events.push(EntityEvent::OrbTaken);
        }
        end != OrbStep::Stays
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
        if arrow.stuck.is_none() {
          self.flown.push(id);
        }
        // A stuck arrow only counts its time (arrow.rs), so it needs no
        // targets and must not scan the entities (R366).
        // Nor does one that a shield has stopped strike anybody (R650).
        let targets = if arrow.stuck.is_some() || arrow.spent {
          Vec::new()
        } else {
          self.hittables(ctx.player)
        };
        match arrow.tick(&mut entity.body, &*ctx.world, &targets) {
          FlightStep::Struck(target) => {
            if self.arrow_strike(target, arrow, &entity.body, ctx) {
              let shield = ctx.player.body.aabb();
              arrow.bounce(&mut entity.body, &shield);
              return false;
            }
            if arrow.base.is_some() {
              // R691: the knock of the hit.
              let at = entity.body.aabb().center();
              events.push(EntityEvent::ArrowStruck(at));
            }
            return true;
          }
          FlightStep::Blocked(hit) => {
            if arrow.base.is_some() && !arrow.spent {
              events.push(EntityEvent::ArrowStruck(hit.point));
            }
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
        let thrower = &ctx.player.body.params;
        match pearl.tick(&mut entity.body, &*ctx.world, thrower) {
          PearlStep::Flying => false,
          PearlStep::Expired => true,
          PearlStep::Landed(at) => {
            // R564: a pearl takes its thrower out of a boat. A boat
            // with a higher id ticks after it, and would carry a
            // player who still sat in it back to the seat.
            ctx.player.vehicle = None;
            // A sleeper leaves his bed, as with /tp. The hurt below wakes
            // only a player it can hurt, so not one in Creative (R572).
            ctx.player.wake_up(ctx.world);
            ctx.player.body.pos = at;
            // The arrival ends the player's fall and motion, as /tp does,
            // so the fall of before is not paid on top (R572).
            ctx.player.body.prev_pos = at;
            ctx.player.body.velocity = Vec3::ZERO;
            ctx.player.body.fall_distance = 0.0;
            ctx.player.body.on_ground = false;
            let src = DamageSource::new(DamageType::Fall);
            ctx.player.hurt(&src, ARRIVAL_DAMAGE, ctx.world, ctx.rng);
            true
          }
        }
      }
      EntityKind::Thrown(thrown) => {
        if let Some(flight) = &mut thrown.eye {
          return self.step_eye(flight, &mut entity.body, ctx);
        }
        let kind = thrown.kind;
        let rules = thrown.rules();
        let targets = self.hittables(ctx.player);
        let owner = Some(EntityId::PLAYER);
        let step =
          fly(&mut entity.body, &*ctx.world, &rules, owner, &targets);
        // A thrown potion bursts, or leaves its cloud, where it met
        // something (potion spec, Forms; R548).
        if thrown.potion.is_some() {
          let flight = (step, &entity.body, &targets[..]);
          return self.end_potion_flight(flight, thrown, ctx, events);
        }
        match step {
          FlightStep::Flying => false,
          FlightStep::Struck(target) => {
            if kind == ThrownKind::ExperienceBottle {
              let at = entity.body.aabb().center();
              events.push(EntityEvent::PotionBroke(at));
            }
            self.thrown_struck(target, kind, &entity.body, ctx);
            true
          }
          FlightStep::Blocked(hit) => {
            if kind == ThrownKind::ExperienceBottle {
              events.push(EntityEvent::PotionBroke(hit.point));
            }
            self.thrown_blocked(hit, kind, ctx);
            true
          }
        }
      }
      EntityKind::Boat(boat) => {
        let ridden = ctx.player.vehicle == Some(id);
        let steer = ridden.then_some(ctx.player.steer);
        let step = boat.tick(&mut entity.body, ctx.world, steer);
        if ridden {
          match step {
            BoatStep::Moved(turn) => {
              let seat = Boat::seat(&entity.body);
              ctx.player.carry(seat, entity.body.yaw, turn);
            }
            BoatStep::Ejects | BoatStep::Lost => {
              ctx.player.leave_boat(ctx.world);
            }
          }
        }
        // R568: the creature in the back seat goes with the boat.
        self.seat_creature(id, boat, &entity.body, step);
        let lost = step == BoatStep::Lost;
        if lost {
          // L4240: a boat that lava takes still drops its contents.
          self.spill_chest(boat, entity.body.pos, ctx.rng);
        }
        lost
      }
      EntityKind::LightningBolt(bolt) => bolt.tick(&entity.body, ctx.world),
      EntityKind::EffectCloud(cloud) => {
        self.step_cloud(cloud, &mut entity.body, age, ctx)
      }
    }
  }

  /// Merges the orbs near `orb` into it, at most `GROUP_LIMIT` of them
  /// (L4083). The merged orbs are removed, and the chunk of `orb`, which
  /// is worth more after it, is marked dirty with theirs (R70, R572). A
  /// block between two orbs keeps them apart (R677).
  fn absorb_orbs(
    &mut self,
    orb: &mut ExperienceOrb,
    body: &Body,
    w: &World,
  ) {
    let near: Vec<EntityId> = self
      .entities
      .iter()
      .filter(|(_, e)| match &e.kind {
        EntityKind::ExperienceOrb(_) => {
          ExperienceOrb::merges_with(w, body, &e.body)
        }
        _ => false,
      })
      .map(|(id, _)| *id)
      .take(GROUP_LIMIT)
      .collect();
    if !near.is_empty() {
      self.dirty.insert(BlockPos::containing(body.pos).chunk());
    }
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
  /// dirty by the caller when its own count changed (R70). A stack that
  /// gave only a part of its items stays, so its chunk is marked here
  /// (R572).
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
      if !item.can_merge(theirs, body, &other.body, c) {
        continue;
      }
      if item.merge_from(theirs, c) {
        emptied.push(*id);
      } else {
        self.dirty.insert(other.chunk());
      }
    }
    for id in emptied {
      self.remove(id);
    }
  }

  /// Applies the arrow, egg, reinforcement call, blow, and harm of a mob,
  /// then checks removal.
  ///
  /// A dead mob is removed once it has lain long enough (Spec 8.1). A
  /// living one despawns by the rules of `despawns` (Spec 8.2.9). A
  /// reinforcement call spawns its newcomer here (Spec 5.6).
  fn mob_follow_up(&mut self, id: EntityId, ctx: &mut MobTickContext<'_>) {
    let difficulty = ctx.world.difficulty;
    let (arrow, egg, harm, pos, call, blow) =
      match self.entities.get_mut(&id) {
        Some(entity) => {
          let pos = entity.body.pos;
          match &mut entity.kind {
            EntityKind::Mob(mob) => (
              mob.take_arrow(),
              mob.take_egg(),
              mob.take_harm(),
              pos,
              mob.take_reinforcement(difficulty, ctx.rng),
              mob.take_blow(),
            ),
            _ => return,
          }
        }
        None => return,
      };
    if let Some(shot) = arrow {
      self.shoot_mob_arrow(shot, id);
      self.cry(id, MobCue::Shoot, ctx.player);
    }
    if egg {
      let stack = ItemStack::of(ItemKind::Egg, 1, ctx.world.content());
      self.drop_stacks(pos, vec![stack], ctx.rng);
      self.cry(id, MobCue::Egg, ctx.player);
    }
    if call {
      let near = BlockPos::containing(self.seen_from(ctx.player));
      reinforce(self, &*ctx.world, pos, near, ctx.rng);
    }
    if let Some(blow) = blow {
      self.cry(id, MobCue::Attack, ctx.player);
      self.deal_blow(id, blow, pos, ctx);
    }
    for (kind, amount) in harm {
      self.hurt(id, &DamageSource::new(kind), amount, ctx);
    }
    let content = self.content;
    let player = self.seen_from(ctx.player);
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
  /// the spec gives no rule for a birth with no room). Villagers breed by
  /// rules of their own (villager document, 8.4), so none is a lover here
  /// (R575).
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
          EntityKind::Mob(mob)
            if mob.in_love() && mob.kind != MobKind::Villager =>
          {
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

  /// The boxes an arrow can strike: the living mobs and the player, unless
  /// the player is dead or a spectator (`is_tangible`, R572).
  fn hittables(&self, player: &Player) -> Vec<(EntityId, Aabb)> {
    let mut out = Vec::new();
    if is_tangible(player) {
      out.push((EntityId::PLAYER, player.body.aabb()));
    }
    for entity in self.entities.values() {
      if is_living_mob(entity) {
        out.push((entity.id, entity.body.aabb()));
      }
    }
    out
  }

  /// Applies an arrow's hit to the entity `target` (Spec 10.6.1). Returns
  /// whether a raised shield of the player stopped it (Spec 10.5; R650).
  /// Such an arrow neither lights him nor gives him its potion.
  ///
  /// The hit comes to the player from where the arrow came: that is the
  /// side his shield has to be on, and it pushes him along the path of the
  /// arrow (L4740). Until R650 an arrow had no place, so that no shield
  /// stopped one.
  ///
  /// The arrow of a creature is scaled by the difficulty when it hits the
  /// player, as every blow of a creature is, and not when it hits another
  /// creature, which turns on the archer (bow document, 8 and 8.1; R690).
  fn arrow_strike(
    &mut self,
    target: EntityId,
    arrow: &Arrow,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let amount = arrow.impact_damage(body, ctx.rng);
    let harm = DamageSource::new(DamageType::Arrow);
    let src = match arrow.owner {
      Some(owner) => harm.by(owner, arrow.owner_is_player),
      // One that was saved in its flight does not know its archer any more.
      None if arrow.base.is_some() => harm.of_nameless_creature(),
      None => harm,
    };
    if target == EntityId::PLAYER {
      let src = src.at(ctx.player.body.pos - body.velocity);
      let outcome = ctx.player.hurt(&src, amount, ctx.world, ctx.rng);
      if outcome.blocked {
        return true;
      }
      if arrow.punch > 0 && outcome.dealt > 0.0 {
        // R691: Punch throws him on, the way that the hit has pushed him.
        let way = (-body.velocity.x, -body.velocity.z);
        ctx.player.thrust(arrow.punch_strength(), way.0, way.1);
      }
      if arrow.burning {
        ctx.player.body.fire_ticks = FLAME_TICKS;
      }
      // A tipped arrow gives its effects to what it hurts (R548).
      if outcome.dealt > 0.0 {
        self.give_tip(target, arrow, ctx);
      }
      return false;
    }
    let outcome = self.hurt(target, &src, amount, ctx);
    if outcome.is_some() {
      // The hurt of 0.4 plus what its Punch adds, along the arrow's path
      // (L4740, L4742; R546).
      let strength = HURT_KNOCKBACK + arrow.punch_strength();
      let resistance = self.resistance_of(target);
      if let Some(entity) = self.entities.get_mut(&target) {
        let push =
          along(body.velocity.x, body.velocity.z, strength, ctx.rng);
        knock(&mut entity.body, push, strength, resistance);
        reel(entity);
      }
    }
    if arrow.burning {
      if let Some(entity) = self.entities.get_mut(&target) {
        entity.body.fire_ticks = FLAME_TICKS;
      }
    }
    // A tipped arrow gives its effects to what it hurts (R548).
    if outcome.is_some_and(|hurt| hurt.dealt > 0.0) {
      self.give_tip(target, arrow, ctx);
      // And who is hurt turns on the creature that shot it (R690).
      let archer = arrow.owner.filter(|_| !arrow.owner_is_player);
      if let (Some(archer), Some(mob)) = (archer, self.mob_mut(target)) {
        mob.resent(archer);
      }
    }
    false
  }

  /// Applies a thrown item's hit on the entity `target` (R367). A Snowball
  /// knocks it back and does no damage (L4773). An Egg does the same and
  /// then may hatch Chickens (R546).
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
        // An egg does no damage but pushes like a snowball (L4740,
        // L4775), and then may hatch (R546).
        self.snowball_knock(target, body.velocity, ctx);
        self.hatch_chicks(body.pos, ctx);
      }
      ThrownKind::FireCharge => {}
      ThrownKind::WindCharge => {
        self.wind_burst(body.aabb().center(), ctx);
      }
      ThrownKind::ExperienceBottle => {
        let points = bottle_points(ctx);
        // It flies by its middle, and close over a floor its feet are in
        // the floor, where an orb would sink (R677).
        self.drop_xp(body.aabb().center(), points);
      }
      // The eye flies on its own rules and never strikes (step_eye).
      ThrownKind::EyeOfEnder => {}
      ThrownKind::SplashPotion | ThrownKind::LingeringPotion => {
        panic!("a thrown potion ends in end_potion_flight (R548)");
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
        self.drop_xp(ExperienceOrb::feet_before(&hit), points);
      }
      // The eye flies on its own rules and never strikes (step_eye).
      ThrownKind::EyeOfEnder => {}
      ThrownKind::SplashPotion | ThrownKind::LingeringPotion => {
        panic!("a thrown potion ends in end_potion_flight (R548)");
      }
    }
  }

  /// Flies a thrown eye by one tick (design 6.5, R536). Returns true when
  /// the flight is over and the eye has become a dropped item at its
  /// place, which falls and lies there until the player picks it up. The
  /// item does not expire (APPROX: the design says only that it can be
  /// picked up again and never breaks), and has no thrower hold, so the
  /// player who stands under it takes it at once.
  fn step_eye(
    &mut self,
    flight: &mut EyeFlight,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    if flight.tick(body, &*ctx.world) == EyeStep::Flying {
      return false;
    }
    let stack = ItemStack::of(ItemKind::EyeOfEnder, 1, ctx.world.content());
    let mut item = ItemEntity::new(stack, None);
    item.no_expire = true;
    let body = Body::new(body.pos, ItemEntity::body_params());
    self.add(EntityKind::Item(item), body, None);
    true
  }

  /// Knocks back the entity `target` that a Snowball or an Egg struck,
  /// along the throw (L4773, L4775; APPROX strength). The player and the
  /// mobs are pushed.
  fn snowball_knock(
    &mut self,
    target: EntityId,
    velocity: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    if target == EntityId::PLAYER {
      if !ctx.player.dead {
        // The player's push points toward the source, which is back
        // along the throw (R546).
        let (dx, dz) = (-velocity.x, -velocity.z);
        ctx.player.knockback(SNOWBALL_KNOCKBACK, dx, dz);
      }
      return;
    }
    let resistance = self.resistance_of(target);
    if let Some(entity) = self.entities.get_mut(&target) {
      if is_living_mob(entity) {
        let push =
          along(velocity.x, velocity.z, SNOWBALL_KNOCKBACK, ctx.rng);
        knock(&mut entity.body, push, SNOWBALL_KNOCKBACK, resistance);
        reel(entity);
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
    let content = self.content;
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
      let resistance = match &entity.kind {
        EntityKind::Mob(mob) => mob.knockback_resistance(content),
        _ => 0.0,
      };
      blast_push(&mut entity.body, centre, eye, strength, resistance);
    }
    if is_tangible(ctx.player) {
      let aabb = ctx.player.body.aabb();
      let reach = box_distance(&aabb, centre);
      if reach <= WIND_CHARGE_RADIUS {
        let dir = centre - aabb.center();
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

  /// Charges the creeper `id` when the strike is within `CHARGE_RANGE`,
  /// and strikes the mob `id` if the bolt at `strike` reaches it (Spec
  /// 7.5). A villager that is struck becomes a witch, a child too (villager
  /// document, 13.6; R576). APPROX: the bolt neither hurts nor burns it,
  /// since the document names only the change.
  fn strike_mob(
    &mut self,
    id: EntityId,
    strike: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(entity) = self.entities.get_mut(&id) else {
      return;
    };
    if !is_living_mob(entity) {
      return;
    }
    let feet = entity.body.pos;
    if let EntityKind::Mob(mob) = &mut entity.kind {
      let near = (feet - strike).length() <= CHARGE_RANGE;
      if mob.kind == MobKind::Creeper && near {
        mob.charged = true;
      }
    }
    if !LightningBolt::in_damage_range(strike, &entity.body.aabb()) {
      return;
    }
    if villagers::living_villager(entity).is_some() {
      self.turn(id, MobKind::Witch, ctx.world, ctx.rng);
      return;
    }
    entity.body.fire_ticks = FIRE_TICKS;
    let src = DamageSource::new(DamageType::LightningBolt);
    self.hurt(id, &src, DAMAGE, ctx);
  }

  /// The feet of every living mob of `kind` (R543), for the crowding
  /// rule of the natural spawner.
  pub(crate) fn living_feet(&self, kind: MobKind) -> Vec<Vec3> {
    self
      .entities
      .values()
      .filter(|e| is_living_mob(e))
      .filter(|e| match &e.kind {
        EntityKind::Mob(mob) => mob.kind == kind,
        _ => false,
      })
      .map(|e| e.body.pos)
      .collect()
  }

  /// The feet of the nearest living mob of `kind` to `from`, or None
  /// when none lives: a cat for a creeper (Spec 7.4), a wolf for a
  /// skeleton (four-creatures spec 6.4, 8.4; R530). A tie goes to the mob
  /// with the lower id, since the entities are kept in id order.
  fn nearest_living(&self, kind: MobKind, from: Vec3) -> Option<Vec3> {
    self
      .entities
      .values()
      .filter(|e| is_living_mob(e))
      .filter(|e| match &e.kind {
        EntityKind::Mob(mob) => mob.kind == kind,
        _ => false,
      })
      .map(|e| e.body.pos)
      .min_by(|a, b| {
        let da = (*a - from).length();
        let db = (*b - from).length();
        da.total_cmp(&db)
      })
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

/// Whether `entity` is written to the save: lightning is not (Spec
/// 8.10.7).
fn is_saved(entity: &Entity) -> bool {
  !matches!(entity.kind, EntityKind::LightningBolt(_))
}

/// Whether `entity` is a mob that is still alive.
fn is_living_mob(entity: &Entity) -> bool {
  match &entity.kind {
    EntityKind::Mob(mob) => mob.health > 0.0,
    _ => false,
  }
}

/// Whether `entity` is a villager or an iron golem, which no cap of the
/// natural spawner counts (R574, R576).
fn is_settler(entity: &Entity) -> bool {
  matches!(
    &entity.kind,
    EntityKind::Mob(mob)
      if matches!(mob.kind, MobKind::Villager | MobKind::IronGolem)
  )
}

/// Starts the reeling of `entity` when it is a creature that a blow has
/// just thrown back (R546); other entities do not reel.
fn reel(entity: &mut Entity) {
  if let EntityKind::Mob(mob) = &mut entity.kind {
    mob.reel();
  }
}

/// Whether `entity` is a mob whose persistent flag is set (Spec 8.2.9).
fn is_persistent_mob(entity: &Entity) -> bool {
  match &entity.kind {
    EntityKind::Mob(mob) => mob.persistent,
    _ => false,
  }
}

/// Whether `p` lies in a cell of the block grid, so that
/// `BlockPos::containing` takes it. A typed coordinate may be any number
/// (R572).
fn on_block_grid(p: Vec3) -> bool {
  let grid = f64::from(i32::MIN)..=f64::from(i32::MAX);
  [p.x, p.y, p.z].iter().all(|part| grid.contains(&part.floor()))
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
/// The push is `strength` blocks per tick along that direction, cut by
/// the victim's knockback `resistance` (Spec 5.6.2 step 3, L4736; R546).
/// A point at the centre pushes nothing.
fn blast_push(
  body: &mut Body,
  centre: Vec3,
  point: Vec3,
  strength: f64,
  resistance: f64,
) {
  let d = point - centre;
  let len = d.length();
  let factor = (1.0 - resistance).max(0.0);
  if len <= 0.0 || strength <= 0.0 || factor <= 0.0 {
    return;
  }
  body.velocity = body.velocity + d * (strength * factor / len);
}

/// Applies a held item to a mob, or returns None when it does nothing.
///
/// The held slot takes its wear, or is replaced by milk. The stacks
/// returned are dropped where the mob stands. A stack of buckets gives
/// its milk to the ground (APPROX: one bucket is replaced in the
/// hand, R105). With `keeps` the player has infinite materials, and an iron
/// ingot and a golden apple stay in the slot (L4172; R576).
fn apply_use(
  mob: &mut Mob,
  item: ItemKind,
  slot: &mut Option<ItemStack>,
  keeps: bool,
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
    (MobKind::Creeper, ItemKind::FireCharge) => {
      if mob.ignite(c.mob(MobKind::Creeper)) {
        eat_one(slot);
        Some(Vec::new())
      } else {
        None
      }
    }
    // "healed 25 by an Iron Ingot" (L3509; R576). APPROX: a golem that is
    // whole takes none.
    (MobKind::IronGolem, ItemKind::IronIngot)
      if mob.health < mob.max_health() =>
    {
      mob.health = (mob.health + INGOT_HEAL).min(mob.max_health());
      if !keeps {
        eat_one(slot);
      }
      Some(Vec::new())
    }
    (MobKind::ZombieVillager, ItemKind::Food(FoodKind::GoldenApple)) => {
      if mob.start_cure(rng) {
        if !keeps {
          eat_one(slot);
        }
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
/// despawn for distance (L3458). Past 128 blocks the mob is removed at
/// once (Spec 3.1). Within 32 blocks its idle timer resets. Between
/// them, a mob idle for more than 600 ticks has a 1 in 800 chance per
/// tick, so it may vanish at random (Spec 3.1, L3458).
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
  use crate::arrow::STUCK_LIFE;
  use crate::mob_brain::MobBrain;
  use haiku_content::{FoodKind, ItemKind, MobKind, RockKind};
  use haiku_core::DimensionHeights;
  use haiku_items::EquipmentSlot;
  use crate::natural_spawner::tests::sealed_world;
  use haiku_player::{BodyParams, GameMode, Player};
  use haiku_world::{Chunk, Explosion, ExplosionInteraction};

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

  /// Spawns a mob of `kind` with its feet at `feet`, and returns its id.
  fn spawn_mob(
    store: &mut EntityStore,
    kind: MobKind,
    feet: Vec3,
  ) -> EntityId {
    let content = Content::get();
    let mut rng = Rng::new(34);
    let mob = Mob::new(kind, content, &mut rng);
    let params = Mob::body_params(content.mob(kind), false);
    let body = Body::new(feet, params);
    store.spawn(EntityKind::Mob(mob), body, SpawnReason::Command)
  }

  /// Whether the creeper `id` in `store` is charged (Spec 7.5).
  fn charged(store: &EntityStore, id: EntityId) -> bool {
    match &store.get(id).expect("the creeper is alive").kind {
      EntityKind::Mob(mob) => mob.charged,
      _ => panic!("the entity is not a mob"),
    }
  }

  /// The health a player on `difficulty` loses to a blast of `radius` at
  /// the centre of its box (Spec 7.3, 3.4). The player stands one block
  /// above a stone floor, so that no block lies between the centre and
  /// the box. The player starts at 200 health, so that the largest figure
  /// of the spec (127.5 on Hard) does not reach zero and clamp the loss.
  fn centre_blast_loss(difficulty: Difficulty, radius: f32) -> f32 {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    world.difficulty = difficulty;
    let mut player =
      Player::new(Vec3::new(8.5, 65.0, 8.5), GameMode::Survival, content);
    player.health = 200.0;
    let centre = player.body.aabb().center();
    let source = DamageSource::new(DamageType::Explosion)
      .by(EntityId(1), false)
      .at(centre);
    let explosion = Explosion {
      center: centre,
      radius,
      fire: false,
      interaction: ExplosionInteraction::Keep,
      source,
    };
    let plan = world.plan_explosion(explosion);
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(31);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    store.explode_entities(&plan, &mut ctx);
    200.0 - player.health
  }

  #[test]
  fn spec_7_3_a_creeper_centre_damage_is_22_5_43_and_64_5() {
    assert_eq!(centre_blast_loss(Difficulty::Easy, 3.0), 22.5);
    assert_eq!(centre_blast_loss(Difficulty::Normal, 3.0), 43.0);
    assert_eq!(centre_blast_loss(Difficulty::Hard, 3.0), 64.5);
  }

  #[test]
  fn spec_7_5_a_charged_creeper_centre_damage_is_85_on_normal() {
    assert_eq!(centre_blast_loss(Difficulty::Normal, 6.0), 85.0);
    assert_eq!(centre_blast_loss(Difficulty::Easy, 6.0), 43.5);
    assert_eq!(centre_blast_loss(Difficulty::Hard, 6.0), 127.5);
  }

  #[test]
  fn spec_7_5_lightning_charges_a_creeper_within_4_blocks_only() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut player =
      Player::new(Vec3::new(14.5, 65.0, 14.5), GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let near_feet = Vec3::new(4.5, 64.0, 0.5);
    let far_feet = Vec3::new(5.0, 64.0, 0.5);
    let near = spawn_mob(&mut store, MobKind::Creeper, near_feet);
    let far = spawn_mob(&mut store, MobKind::Creeper, far_feet);
    let strike = Vec3::new(0.5, 64.0, 0.5);
    let mut rng = Rng::new(35);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    store.strike_mob(near, strike, &mut ctx);
    store.strike_mob(far, strike, &mut ctx);
    assert!(charged(&store, near), "a creeper 4 blocks off is charged");
    assert!(!charged(&store, far), "a creeper 4.5 blocks off is not");
  }

  #[test]
  fn spec_7_4_the_store_finds_the_nearest_cat() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let from = Vec3::new(0.5, 64.0, 0.5);
    assert!(store.nearest_living(MobKind::Cat, from).is_none());
    spawn_mob(&mut store, MobKind::Cat, Vec3::new(8.5, 64.0, 0.5));
    spawn_mob(&mut store, MobKind::Zombie, Vec3::new(1.5, 64.0, 0.5));
    spawn_mob(&mut store, MobKind::Cat, Vec3::new(3.5, 64.0, 0.5));
    let found = store.nearest_living(MobKind::Cat, from);
    let found = found.expect("a cat lives");
    assert_eq!(found.x, 3.5, "the nearer cat is found, not the zombie");
  }

  #[test]
  fn spec_7_2_a_fire_charge_lights_a_creeper_and_is_used_up() {
    let content = Content::get();
    let mut rng = Rng::new(36);
    let mut creeper = Mob::new(MobKind::Creeper, content, &mut rng);
    let mut slot = Some(ItemStack::of(ItemKind::FireCharge, 2, content));
    let used = apply_use(
      &mut creeper,
      ItemKind::FireCharge,
      &mut slot,
      false,
      content,
      &mut rng,
    );
    assert!(used.is_some_and(|drops| drops.is_empty()));
    assert!(creeper.forced, "the creeper is lit");
    assert_eq!(slot.map(|stack| stack.count), Some(1), "one is used up");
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
    let mob_params = Mob::body_params(content.mob(mob.kind), mob.is_baby());
    let mob_body = Body::new(feet, mob_params);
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
  fn r447_the_chunk_blob_keeps_taming_saddle_love_and_growth() {
    // [L3611; L3645] A tamed and saddled horse keeps its temper, a cow
    // keeps its love, and a baby keeps its age, across a save and load.
    let content = Content::get();
    let mut rng = Rng::new(12);
    let mut store = EntityStore::new(content);
    let mut horse = Mob::new(MobKind::Horse, content, &mut rng);
    horse.tamed = true;
    horse.temper = 60;
    horse.saddled = true;
    let mut cow = Mob::new(MobKind::Cow, content, &mut rng);
    cow.love_ticks = 200;
    let mut pig = Mob::new(MobKind::Pig, content, &mut rng);
    pig.make_baby();
    pig.growth = -5000;
    for (x, mob) in [(3.5, horse), (4.5, cow), (5.5, pig)] {
      let feet = Vec3::new(x, 64.0, 3.5);
      let params = Mob::body_params(content.mob(mob.kind), mob.is_baby());
      store.spawn(
        EntityKind::Mob(mob),
        Body::new(feet, params),
        SpawnReason::Natural,
      );
    }
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut ctx = DecodeContext::new(content);
    let mut loaded = EntityStore::new(content);
    loaded
      .load_chunk(&blob, &mut ctx)
      .expect("own blob decodes");
    assert_eq!(loaded.len(), 3);
    for id in loaded.ids() {
      let mob = mob_of(&loaded, id).expect("every entry is a mob");
      match mob.kind {
        MobKind::Horse => {
          assert!(mob.tamed);
          assert_eq!(mob.temper, 60);
          assert!(mob.saddled);
        }
        MobKind::Cow => assert_eq!(mob.love_ticks, 200),
        MobKind::Pig => assert_eq!(mob.growth, -5000),
        _ => panic!("an unexpected mob was loaded"),
      }
    }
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
  fn r585_the_saved_ids_by_chunk_make_the_blob_of_each_chunk() {
    let mut store = EntityStore::new(Content::get());
    for at in [(1.0, 1.0), (20.0, 1.0), (3.0, 2.0)] {
      let feet = Vec3::new(at.0, 64.0, at.1);
      store.spawn(bolt_free_orb(), body(feet), SpawnReason::Command);
    }
    let struck = body(Vec3::new(40.0, 64.0, 1.0));
    store.spawn(bolt(), struck, SpawnReason::Command);
    let all = store.saved_by_chunk();
    assert_eq!(all.len(), 2, "lightning is not saved");
    for (pos, count) in [(0, 2), (1, 1)] {
      let pos = ChunkPos::new(pos, 0);
      assert_eq!(all[&pos].len(), count);
      assert_eq!(store.encode_ids(&all[&pos]), store.encode_chunk(pos));
    }
    let empty = store.encode_chunk(ChunkPos::new(2, 0));
    assert_eq!(store.encode_ids(&[]), empty);
  }

  #[test]
  fn r720_the_blobs_of_all_chunks_are_those_that_each_chunk_gives() {
    let mut store = EntityStore::new(Content::get());
    for at in [(1.0, 1.0), (20.0, 1.0), (3.0, 2.0)] {
      let feet = Vec3::new(at.0, 64.0, at.1);
      store.spawn(bolt_free_orb(), body(feet), SpawnReason::Command);
    }
    // One stands beside an orb, and one alone in its chunk.
    for x in [2.0, 40.0] {
      let struck = body(Vec3::new(x, 64.0, 1.0));
      store.spawn(bolt(), struck, SpawnReason::Command);
    }
    let blobs = store.blobs_by_chunk();
    assert_eq!(blobs.len(), 2, "lightning is not saved");
    for (pos, blob) in &blobs {
      assert_eq!(*blob, store.encode_chunk(*pos), "{pos:?}");
      assert_eq!(*blob, store.take_chunk(*pos), "{pos:?}");
    }
    assert_eq!(store.len(), 1, "the lightning of the chunk without a blob");
    let alone = store.take_chunk(ChunkPos::new(2, 0));
    assert_eq!(alone, store.encode_ids(&[]));
    assert!(store.is_empty());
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
        live: &ticking[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
    assert!(store.is_empty(), "the arrow is removed by its hit");
    assert_eq!(before - player.health, 2.0, "one hit of 2, dealt once");
  }

  /// The shot of a creature that flies east from `from`, a block a tick,
  /// with the damage number 3 and a bow without enchantments (R690).
  fn shot_from(from: Vec3) -> MobShot {
    MobShot {
      from,
      velocity: Vec3::new(1.0, 0.0, 0.0),
      base: 3.0,
      power: 0,
      punch: 0,
      flame: false,
      tip: None,
    }
  }

  #[test]
  fn r690_the_difficulty_counts_for_the_player_whom_an_arrow_hits() {
    // Bow document, 8, step 3: 3 points become 2.5 on Easy and 4.5 on Hard.
    // The same of an arrow that was saved and has no archer any more.
    for (difficulty, want) in [
      (Difficulty::Easy, 2.5),
      (Difficulty::Normal, 3.0),
      (Difficulty::Hard, 4.5),
    ] {
      for saved in [false, true] {
        let (mut world, mut player, mut store) = thrown_world();
        world.difficulty = difficulty;
        player.body.pos = Vec3::new(5.5, 100.0, 0.5);
        let from = Vec3::new(0.5, 100.75, 0.5);
        let id = store.shoot_mob_arrow(shot_from(from), EntityId(9));
        if saved {
          let entity = store.get_mut(id).expect("it flies");
          let EntityKind::Arrow(arrow) = &mut entity.kind else {
            panic!("it was shot as an arrow");
          };
          arrow.owner = None;
        }
        run_store(&mut store, &mut world, &mut player, 10);
        assert!(store.is_empty(), "the arrow is removed by its hit");
        let took = 20.0 - player.health;
        assert_eq!(took, want, "{difficulty:?}, saved: {saved}");
      }
    }
  }

  #[test]
  fn r690_b11_a_zombie_takes_no_more_on_hard() {
    // Bow document, 13, B11: "3 to 5 points, not one and a half times as
    // much", and 8.1: it turns on the archer.
    let (mut world, mut player, mut store) = thrown_world();
    world.difficulty = Difficulty::Hard;
    // At night, so that neither of them burns.
    world.clock.set(18_000);
    let (here, there) = (MobKind::Skeleton, MobKind::Zombie);
    let archer = spawn_mob(&mut store, here, Vec3::new(1.5, 100.0, 8.5));
    let zombie = spawn_mob(&mut store, there, Vec3::new(6.5, 100.0, 8.5));
    let armour = Content::get().mob(MobKind::Zombie).armor;
    let from = Vec3::new(5.0, 100.9, 8.5);
    store.shoot_mob_arrow(shot_from(from), archer);
    run_store(&mut store, &mut world, &mut player, 2);
    let mob = store.mob_ref(zombie);
    // Its natural armour takes a little of the 3 points.
    let most = 3.0_f32;
    let took = mob.max_health() - mob.health;
    assert!(took <= most && took > most * (1.0 - armour / 25.0) - 0.01);
    assert_eq!(mob.resents(), Some(archer));
  }

  #[test]
  fn r690_a_creature_that_an_arrow_hit_fights_the_archer() {
    // Bow document, 8.1, and four-creatures spec, 6.4. The player is far
    // away and the ground is a floor of stone.
    let (mut world, mut player, mut store) = stuck_world();
    player.body.pos = Vec3::new(200.5, 64.0, 200.5);
    world.clock.set(18_000);
    let archer = summon_at(&mut store, &world, MobKind::Skeleton, 3.5, 8.5);
    let zombie = summon_at(&mut store, &world, MobKind::Zombie, 12.5, 8.5);
    for id in [archer, zombie] {
      let mob = store.mob_mut(id).expect("a creature");
      mob.persistent = true;
      // Neither strolls about.
      mob.brain = MobBrain::Idle { cooldown: 10_000 };
    }
    run_store(&mut store, &mut world, &mut player, 40);
    let brain = store.mob_ref(zombie).brain;
    assert!(!matches!(brain, MobBrain::Hunt { .. }), "they are at peace");
    store.mob_mut(zombie).expect("a zombie").resent(archer);
    let hunts = |target: EntityId| MobBrain::Hunt { target };
    run_store(&mut store, &mut world, &mut player, 1);
    assert_eq!(store.mob_ref(zombie).brain, hunts(archer));
    // It walks there and strikes, and the skeleton shoots back.
    let mut answered = false;
    for _ in 0..190 {
      run_store(&mut store, &mut world, &mut player, 1);
      let there = store.get(archer).is_some();
      answered |= there && store.mob_ref(archer).brain == hunts(zombie);
    }
    assert!(answered, "the skeleton has turned on it too");
  }

  #[test]
  fn r691_the_hit_of_a_creatures_arrow_is_told_and_the_players_is_not() {
    let content = Content::get();
    let stone = content.blocks.default_state(BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    let told = |own: bool| {
      let (mut world, mut player, mut store) = thrown_world();
      let wall = BlockPos::new(3, 100, 0);
      world.set_block(wall, stone, SetBlockFlags::DEFAULT).expect("loaded");
      let from = Vec3::new(0.5, 100.5, 0.5);
      if own {
        let feet = from - Vec3::new(0.0, 0.25, 0.0);
        let way = Vec3::new(1.0, 0.0, 0.0);
        store.shoot_arrow(feet, way, false, Some(EntityId::PLAYER));
      } else {
        store.shoot_mob_arrow(shot_from(from), EntityId(9));
      }
      let ticking = [ChunkPos::new(0, 0)];
      let mut rng = Rng::new(1);
      let mut told = Vec::new();
      for _ in 0..10 {
        let mut ctx = MobTickContext {
          world: &mut world,
          player: &mut player,
          ticking: &ticking[..],
          live: &ticking[..],
          rng: &mut rng,
        };
        told.extend(store.tick(&mut ctx));
      }
      told
    };
    assert!(told(true).is_empty(), "as before");
    let [EntityEvent::ArrowStruck(at)] = told(false)[..] else {
      panic!("one knock");
    };
    assert!((at.x - 3.0).abs() < 1e-9, "at the face of the wall: {at:?}");
  }

  #[test]
  fn r691_punch_throws_the_player_about_as_far_as_the_document_says() {
    // Bow document, 9: about 3.5 cells more at level I and 3.3 more for the
    // next one. The player stands on stone and does not walk.
    let thrown = |punch: u8| {
      let (mut world, mut player, mut store) = stuck_world();
      player.body.pos = Vec3::new(2.5, 64.0, 8.5);
      player.body.on_ground = true;
      let shot = MobShot {
        punch,
        ..shot_from(Vec3::new(1.4, 65.0, 8.5))
      };
      store.shoot_mob_arrow(shot, EntityId(9));
      run_store(&mut store, &mut world, &mut player, 1);
      assert!(store.is_empty(), "it is hit at once");
      let start = player.body.pos;
      for _ in 0..40 {
        player.body.travel(&world, Vec3::ZERO, 0.0, false);
      }
      player.body.pos.x - start.x
    };
    let (plain, one, two) = (thrown(0), thrown(1), thrown(2));
    assert!((one - plain - 3.5).abs() < 0.4, "{one} against {plain}");
    assert!((two - one - 3.3).abs() < 0.4, "{two} against {one}");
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
        live: &ticking[..],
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
      live: &ticking[..],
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
      live: &ticking[..],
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
      live: &ticking[..],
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
      live: &ticking[..],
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
      live: &ticking[..],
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
  fn r575_villagers_do_not_breed_by_the_rule_of_the_animals() {
    // Villager document 8.4: they need food and a bed.
    assert_eq!(breed_pair(MobKind::Villager), (2, 0));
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

  /// Puts two lovers of `kind` one block apart, runs one tick, and returns
  /// the number of `kind` afterwards and the first parent's cooldown
  /// (R434).
  fn breed_pair(kind: MobKind) -> (usize, i32) {
    let (mut world, mut player, mut store) = thrown_world();
    let a = summon_at(&mut store, &world, kind, 8.5, 8.5);
    let b = summon_at(&mut store, &world, kind, 9.5, 8.5);
    with_mob(&mut store, a, |m| m.love_ticks = 600);
    with_mob(&mut store, b, |m| m.love_ticks = 600);
    run_store(&mut store, &mut world, &mut player, 1);
    let cooldown = mob_of(&store, a).map_or(-1, |m| m.breed_cooldown);
    (count_mobs(&store, kind), cooldown)
  }

  #[test]
  fn r434_raw_beef_puts_a_wolf_in_love_and_uses_one() {
    // [L3625] Meat feeds a wolf into Love mode, and one item is used.
    let (mut world, mut player, mut store) = thrown_world();
    let wolf = summon_at(&mut store, &world, MobKind::Wolf, 8.5, 8.5);
    hold(&mut player, ItemKind::Food(FoodKind::Beef), 2);
    assert!(feed_main(&mut store, &mut world, &mut player, wolf));
    assert_eq!(mob_of(&store, wolf).map(|m| m.love_ticks), Some(600));
    assert_eq!(held_count(&player), 1, "one beef is used");
  }

  #[test]
  fn r434_a_wild_cat_takes_cod_as_a_taming_use_not_a_feeding() {
    // [L3643] The first raw cod tames a wild cat, so it does not breed it.
    let (mut world, mut player, mut store) = thrown_world();
    let cat = summon_at(&mut store, &world, MobKind::Cat, 8.5, 8.5);
    hold(&mut player, ItemKind::Food(FoodKind::Cod), 2);
    assert!(!feed_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(mob_of(&store, cat).map(|m| m.love_ticks), Some(0));
    assert_eq!(held_count(&player), 2, "the cod is kept for taming");
    assert!(tame_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(mob_of(&store, cat).map(|m| m.tamed), Some(true));
    assert_eq!(held_count(&player), 1, "one cod is used to tame it");
  }

  #[test]
  fn r434_a_tamed_cat_takes_raw_salmon_into_love() {
    // [L3624] A tamed cat breeds on raw salmon, and one is used.
    let (mut world, mut player, mut store) = thrown_world();
    let cat = summon_at(&mut store, &world, MobKind::Cat, 8.5, 8.5);
    with_mob(&mut store, cat, |m| m.tamed = true);
    hold(&mut player, ItemKind::Food(FoodKind::Salmon), 2);
    assert!(feed_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(mob_of(&store, cat).map(|m| m.love_ticks), Some(600));
    assert_eq!(held_count(&player), 1, "one salmon is used");
  }

  #[test]
  fn r434_a_golden_carrot_breeds_a_horse_and_heals_it() {
    // [L3621; L3659] A golden carrot heals a horse by 4, adds 5 temper,
    // and puts it in Love mode, and one carrot is used.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    with_mob(&mut store, horse, |m| m.health = 20.0);
    hold(&mut player, ItemKind::Food(FoodKind::GoldenCarrot), 2);
    assert!(feed_main(&mut store, &mut world, &mut player, horse));
    let (love, health, temper) = match mob_of(&store, horse) {
      Some(m) => (m.love_ticks, m.health, m.temper),
      None => (-1, -1.0, -1),
    };
    assert_eq!(love, 600, "the horse is in love");
    assert_eq!(health, 24.0, "the golden carrot heals 4");
    assert_eq!(temper, 5, "the golden carrot adds 5 temper");
    assert_eq!(held_count(&player), 1, "one golden carrot is used");
  }

  #[test]
  fn r434_the_wrong_food_does_nothing_for_a_wolf_cat_or_horse() {
    // [L3621; L3624; L3625] Wheat breeds no wolf, cat, or horse; a horse
    // takes wheat only for its health. A horse keeps a bone.
    let (mut world, mut player, mut store) = thrown_world();
    let wolf = summon_at(&mut store, &world, MobKind::Wolf, 8.5, 8.5);
    let cat = summon_at(&mut store, &world, MobKind::Cat, 12.5, 12.5);
    let horse = summon_at(&mut store, &world, MobKind::Horse, 4.5, 12.5);
    hold(&mut player, ItemKind::Wheat, 2);
    assert!(!feed_main(&mut store, &mut world, &mut player, wolf));
    assert!(!feed_main(&mut store, &mut world, &mut player, cat));
    assert_eq!(held_count(&player), 2, "the wheat is kept");
    assert_eq!(mob_of(&store, wolf).map(|m| m.love_ticks), Some(0));
    assert_eq!(mob_of(&store, cat).map(|m| m.love_ticks), Some(0));
    assert!(feed_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(mob_of(&store, horse).map(|m| m.love_ticks), Some(0));
    hold(&mut player, ItemKind::Bone, 1);
    assert!(!feed_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(held_count(&player), 1, "the bone is kept");
  }

  #[test]
  fn r434_two_lovers_of_each_kind_make_a_baby() {
    // [L3611] Two wolves, two cats, or two horses in Love mode make one
    // baby, and the first parent waits 6,000 ticks.
    for kind in [MobKind::Wolf, MobKind::Cat, MobKind::Horse] {
      let (count, cooldown) = breed_pair(kind);
      assert_eq!(count, 3, "{kind:?}: one baby is born");
      assert_eq!(cooldown, 6000, "{kind:?}: the parent waits");
    }
  }

  #[test]
  fn r444_two_llamas_in_love_make_a_baby() {
    // [L3611] Two llamas in Love mode make one baby, and the first
    // parent waits 6,000 ticks (R444).
    let (count, cooldown) = breed_pair(MobKind::Llama);
    assert_eq!(count, 3, "one llama baby is born");
    assert_eq!(cooldown, 6000, "the parent waits");
  }

  #[test]
  fn r434_a_baby_horse_takes_golden_apple_by_its_table() {
    // [L3660] A golden apple cuts 4,800 ticks off a baby horse's
    // childhood. The enchanted apple has no growth row, so it is kept.
    let (mut world, mut player, mut store) = thrown_world();
    let horse = summon_at(&mut store, &world, MobKind::Horse, 8.5, 8.5);
    with_mob(&mut store, horse, |m| m.make_baby());
    hold(&mut player, ItemKind::Food(FoodKind::GoldenApple), 1);
    assert!(feed_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(mob_of(&store, horse).map(|m| m.growth), Some(-19200));
    assert_eq!(held_count(&player), 0, "the golden apple is used");
    let enchanted = ItemKind::Food(FoodKind::EnchantedGoldenApple);
    hold(&mut player, enchanted, 1);
    assert!(!feed_main(&mut store, &mut world, &mut player, horse));
    assert_eq!(held_count(&player), 1, "a baby horse keeps it");
  }

  /// A world whose chunk at the origin is floored with stone at y 63, and
  /// an empty store. The player stands on the floor, away from the arrows.
  fn stuck_world() -> (World, Player, EntityStore) {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    let stone = content.blocks.default_state(BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    for x in 0..16 {
      for z in 0..16 {
        let floor = BlockPos::new(x, 63, z);
        world
          .set_block(floor, stone, SetBlockFlags::DEFAULT)
          .expect("loaded");
      }
    }
    let player =
      Player::new(Vec3::new(12.5, 64.0, 12.5), GameMode::Survival, content);
    (world, player, EntityStore::new(content))
  }

  /// Stores an arrow stuck in the floor at (`x`, 63, `z`) and returns its
  /// id. A stuck arrow only counts its time, as long as its block is there
  /// (arrow.rs; R690).
  fn stuck_arrow(store: &mut EntityStore, x: i32, z: i32) -> EntityId {
    let mut arrow = Arrow::new(None, false, false, false, false);
    arrow.stuck = Some(BlockPos::new(x, 63, z));
    let pos = Vec3::new(f64::from(x) + 0.5, 63.75, f64::from(z) + 0.5);
    let body = Body::new(pos, Arrow::body_params());
    store.add(EntityKind::Arrow(arrow), body, None)
  }

  /// Sets the stuck time of the arrow `id` back to 0 (APPROX), so that a
  /// timing run keeps the arrow in the store.
  fn rearm(store: &mut EntityStore, id: EntityId) {
    if let Some(entity) = store.get_mut(id) {
      if let EntityKind::Arrow(arrow) = &mut entity.kind {
        arrow.stuck_ticks = 0;
      }
    }
  }

  #[test]
  fn issue_stuck_arrows_do_not_scan_the_entities() {
    // A stuck arrow builds no target list (arrow.rs). The helper count is
    // not exposed, so this checks by behaviour: the arrow stays for its
    // life with mobs beside it, and is removed on the tick after.
    let (mut world, mut player, mut store) = stuck_world();
    summon_at(&mut store, &world, MobKind::Chicken, 4.5, 4.5);
    summon_at(&mut store, &world, MobKind::Chicken, 8.5, 8.5);
    summon_at(&mut store, &world, MobKind::Cow, 12.5, 4.5);
    let arrow = stuck_arrow(&mut store, 2, 2);
    run_store(&mut store, &mut world, &mut player, STUCK_LIFE);
    assert!(store.get(arrow).is_some(), "the arrow stays for its life");
    run_store(&mut store, &mut world, &mut player, 1);
    assert!(store.get(arrow).is_none(), "the arrow expires after its life");
  }

  #[test]
  fn issue_stuck_arrow_tick_timing() {
    // Prints the time of 2000 store ticks with 500 stuck arrows. It asserts
    // nothing. Each block of 100 ticks re-arms the arrows first (APPROX:
    // the spec gives no rule for a timing run), outside the timed part.
    let (mut world, mut player, mut store) = stuck_world();
    let mut ids = Vec::new();
    for i in 0..500 {
      ids.push(stuck_arrow(&mut store, i % 16, (i / 16) % 16));
    }
    let mut total_ms = 0.0_f64;
    for _ in 0..20 {
      for &id in &ids {
        rearm(&mut store, id);
      }
      let start = std::time::Instant::now();
      run_store(&mut store, &mut world, &mut player, 100);
      total_ms += start.elapsed().as_secs_f64() * 1_000.0;
    }
    let left = ids.iter().filter(|id| store.get(**id).is_some()).count();
    println!("TIMING stuck_arrows=500 ticks=2000 ms={total_ms:.3}");
    println!("TIMING arrows_left={left} of 500");
  }

  /// Hits a zombie on a sealed floor with a blow from the player, on
  /// `difficulty`, then ticks the store once. Returns how many
  /// reinforcements the store holds afterwards (Spec 5.6).
  fn reinforcements_after_a_hit(difficulty: Difficulty, seed: u64) -> usize {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    world.difficulty = difficulty;
    let far = Vec3::new(200.5, 64.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let zombie = summon_at(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut rng = Rng::new(seed);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    store.hurt(zombie, &src, 1.0, &mut ctx);
    store.tick(&mut ctx);
    store
      .ids()
      .into_iter()
      .filter(|id| store.reason(*id) == Some(SpawnReason::Reinforcement))
      .count()
  }

  #[test]
  fn spec_5_6_on_hard_a_hit_may_call_one_reinforcement() {
    let mut calls = 0;
    for seed in 0..300 {
      let got = reinforcements_after_a_hit(Difficulty::Hard, seed);
      assert!(got <= 1, "one call per hit, seed {seed}");
      calls += got;
    }
    assert!(calls > 0, "a call on Hard in 300 hits");
  }

  #[test]
  fn spec_5_6_easy_and_normal_never_call_a_reinforcement() {
    for difficulty in [Difficulty::Easy, Difficulty::Normal] {
      for seed in 0..120 {
        let got = reinforcements_after_a_hit(difficulty, seed);
        assert_eq!(got, 0, "{difficulty:?} never calls, seed {seed}");
      }
    }
  }

  #[test]
  fn spec_5_1_a_summoned_zombie_baby_has_the_baby_body() {
    let content = Content::get();
    let world = sealed_world(BlockKind::GrassBlock);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut babies = 0;
    for seed in 0..200 {
      let mut store = EntityStore::new(content);
      let mut rng = Rng::new(seed);
      let id = store
        .summon(
          MobKind::Zombie,
          feet,
          SpawnReason::Command,
          &world,
          &mut rng,
        )
        .expect("the spot is free");
      let baby = match mob_of(&store, id) {
        Some(mob) => mob.is_baby(),
        None => false,
      };
      if !baby {
        continue;
      }
      babies += 1;
      let entity = store.get(id).expect("the baby is in the store");
      assert!((entity.body.params.width - 0.3).abs() < 1e-9);
      assert!((entity.body.params.height - 0.975).abs() < 1e-9);
    }
    assert!(babies > 0, "a baby in 200 summoned zombies");
  }

  /// What `count` summoned mobs of `kind` carry on `difficulty`, as the
  /// number armed with a main-hand item and the number with a helmet
  /// (R527).
  fn summoned_gear(
    kind: MobKind,
    difficulty: Difficulty,
    count: u32,
  ) -> (u32, u32) {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    world.difficulty = difficulty;
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(527);
    let (mut armed, mut helmets) = (0, 0);
    for _ in 0..count {
      let id = store
        .summon(kind, feet, SpawnReason::Command, &world, &mut rng)
        .expect("the spot is free");
      let mob = mob_of(&store, id).expect("a mob");
      armed += u32::from(mob.equipped(EquipmentSlot::Mainhand).is_some());
      helmets += u32::from(mob.equipped(EquipmentSlot::Head).is_some());
      store.remove(id);
    }
    (armed, helmets)
  }

  #[test]
  fn r527_a_summoned_zombie_rolls_its_gear_with_the_difficulty_then() {
    // 1 percent armed on Easy and 5 on Hard, over 6,000 summons: 60 with
    // a deviation of 8, and 300 with a deviation of 17. Armour is 0 on
    // Easy and 8.4375 percent on Hard: 506 with a deviation of 22.
    let easy = summoned_gear(MobKind::Zombie, Difficulty::Easy, 6_000);
    let (armed, helmets) = easy;
    assert!((30..=90).contains(&armed), "Easy armed: {armed}");
    assert_eq!(helmets, 0, "no armour on Easy");
    let hard = summoned_gear(MobKind::Zombie, Difficulty::Hard, 6_000);
    let (armed, helmets) = hard;
    assert!((240..=360).contains(&armed), "Hard armed: {armed}");
    assert!((420..=590).contains(&helmets), "Hard helmets: {helmets}");
  }

  #[test]
  fn r527_a_summoned_skeleton_holds_a_bow_whatever_the_difficulty() {
    for difficulty in
      [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard]
    {
      let (armed, _) = summoned_gear(MobKind::Skeleton, difficulty, 50);
      assert_eq!(armed, 50, "{difficulty:?}");
    }
  }

  #[test]
  fn spec_3_1_a_hostile_130_blocks_from_every_player_vanishes_at_once() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let id = spawn_mob(&mut store, MobKind::Zombie, feet);
    let player = Vec3::new(130.5, 64.0, 0.5);
    let difficulty = Difficulty::Normal;
    let mut rng = Rng::new(34);
    let entity = store.get_mut(id).expect("the zombie is alive");
    assert!(despawns(content, entity, player, difficulty, &mut rng));
  }

  #[test]
  fn r540_a_vex_survives_the_despawn_check_on_peaceful() {
    // [L3317] The Vex is named as allowed in Peaceful; a zombie is not.
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let vex = spawn_mob(&mut store, MobKind::Vex, feet);
    let zombie = spawn_mob(&mut store, MobKind::Zombie, feet);
    let player = Vec3::new(5.5, 64.0, 0.5);
    let mut rng = Rng::new(40);
    let peaceful = Difficulty::Peaceful;
    let entity = store.get_mut(vex).expect("the vex is alive");
    assert!(!despawns(content, entity, player, peaceful, &mut rng));
    let entity = store.get_mut(zombie).expect("the zombie is alive");
    assert!(despawns(content, entity, player, peaceful, &mut rng));
  }

  #[test]
  fn spec_3_1_a_hostile_within_32_blocks_is_never_removed_for_distance() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let id = spawn_mob(&mut store, MobKind::Zombie, feet);
    with_mob(&mut store, id, |mob| mob.idle_ticks = 10_000);
    let player = Vec3::new(20.5, 64.0, 0.5);
    let difficulty = Difficulty::Normal;
    let mut rng = Rng::new(32);
    for _ in 0..100 {
      let entity = store.get_mut(id).expect("the zombie is alive");
      assert!(!despawns(content, entity, player, difficulty, &mut rng));
    }
    assert_eq!(mob_of(&store, id).map(|m| m.idle_ticks), Some(0));
  }

  #[test]
  fn spec_3_1_a_hostile_past_32_blocks_vanishes_at_random_when_idle() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let id = spawn_mob(&mut store, MobKind::Zombie, feet);
    let player = Vec3::new(100.5, 64.0, 0.5);
    let difficulty = Difficulty::Normal;
    let mut rng = Rng::new(33);
    let entity = store.get_mut(id).expect("the zombie is alive");
    assert!(!despawns(content, entity, player, difficulty, &mut rng));
    with_mob(&mut store, id, |mob| mob.idle_ticks = 601);
    let mut removals = 0;
    for _ in 0..20_000 {
      let entity = store.get_mut(id).expect("the zombie is alive");
      if despawns(content, entity, player, difficulty, &mut rng) {
        removals += 1;
      }
    }
    assert!(removals > 0, "no random removal in 20000 idle ticks");
    assert!(removals < 20_000, "every idle tick removed the mob");
  }

  #[test]
  fn owner_2026_12_03_a_frozen_mob_past_128_blocks_is_swept() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    // The chunks of the two zombies are loaded, but none of them ticks.
    for cx in [6, 8] {
      let pos = ChunkPos::new(cx, 0);
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      world.finish_chunk(pos);
    }
    let mut player =
      Player::new(Vec3::new(0.5, 64.0, 0.5), GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let far_feet = Vec3::new(130.5, 64.0, 0.5);
    let far = spawn_mob(&mut store, MobKind::Zombie, far_feet);
    let near_feet = Vec3::new(100.5, 64.0, 0.5);
    let near = spawn_mob(&mut store, MobKind::Zombie, near_feet);
    store.drop_xp(far_feet, 4);
    // Every entity that is not one of the two zombies is an orb.
    let orbs = store.len() - 2;
    store.take_dirty_chunks();
    let mut rng = Rng::new(130);
    let ticking = [ChunkPos::new(0, 0)];
    // The three loaded chunks are all inside the square, so the 128 block
    // rule alone decides here, as the owner test intends.
    let live = [
      ChunkPos::new(0, 0),
      ChunkPos::new(6, 0),
      ChunkPos::new(8, 0),
    ];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(far).is_none(), "the zombie at 130 blocks stayed");
    assert!(store.get(near).is_some(), "the zombie at 100 blocks went");
    assert!(store.reason(far).is_none(), "the swept zombie kept a reason");
    assert_eq!(store.len(), 1 + orbs, "the orbs must stay");
    let dirty = store.take_dirty_chunks();
    assert!(dirty.contains(&ChunkPos::new(8, 0)), "dirty: {dirty:?}");
  }

  /// The chunks of the row `z = 0` within `radius` of chunk `centre`. The
  /// store reads only this slice as the live set of a player in that row.
  fn row(centre: i32, radius: i32) -> Vec<ChunkPos> {
    (centre - radius..=centre + radius)
      .map(|cx| ChunkPos::new(cx, 0))
      .collect()
  }

  /// Loads the chunk at `pos` as a finished chunk.
  fn load_finished(world: &mut World, pos: ChunkPos) {
    world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    world.finish_chunk(pos);
  }

  /// The world, player, store and id for the 60 block tests: the chunks
  /// (0, 0) and (3, 0) are loaded, the player stands at the origin, and
  /// one mob of `kind` stands 60 blocks east, in the chunk (3, 0).
  fn mob_sixty_east(
    kind: MobKind,
  ) -> (World, Player, EntityStore, EntityId) {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    load_finished(&mut world, ChunkPos::new(3, 0));
    let player =
      Player::new(Vec3::new(0.5, 64.0, 0.5), GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let id = spawn_mob(&mut store, kind, Vec3::new(60.5, 64.0, 0.5));
    store.take_dirty_chunks();
    (world, player, store, id)
  }

  #[test]
  fn owner_2026_12_03_a_hostile_outside_live_is_removed_at_60_blocks() {
    let (mut world, mut player, mut store, zombie) =
      mob_sixty_east(MobKind::Zombie);
    let live = row(0, 0);
    let mut rng = Rng::new(60);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(zombie).is_none(), "the zombie outside live stayed");
    assert!(
      store.reason(zombie).is_none(),
      "the removed zombie kept a reason"
    );
    let dirty = store.take_dirty_chunks();
    assert!(dirty.contains(&ChunkPos::new(3, 0)), "dirty: {dirty:?}");
  }

  #[test]
  fn owner_2026_12_03_b_hostile_inside_live_but_frozen_is_kept() {
    let (mut world, mut player, mut store, zombie) =
      mob_sixty_east(MobKind::Zombie);
    let live = row(0, 3);
    let ticking = [ChunkPos::new(0, 0)];
    let mut rng = Rng::new(62);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(zombie).is_some(), "the zombie inside live went");
  }

  #[test]
  fn owner_2026_12_03_c_a_creature_outside_live_is_kept() {
    let (mut world, mut player, mut store, cow) =
      mob_sixty_east(MobKind::Cow);
    let live = row(0, 0);
    let mut rng = Rng::new(63);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(cow).is_some(), "the cow outside live went");
  }

  #[test]
  fn owner_2026_12_03_d_hostile_in_a_ticking_chunk_is_not_removed() {
    let (mut world, mut player, mut store, zombie) =
      mob_sixty_east(MobKind::Zombie);
    let live = row(0, 3);
    let ticking = [ChunkPos::new(3, 0)];
    let mut rng = Rng::new(64);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(
      store.get(zombie).is_some(),
      "the zombie in a ticking chunk went"
    );
  }

  #[test]
  fn owner_2026_12_03_e_hostile_that_leaves_live_goes_on_the_next_tick() {
    let (mut world, mut player, mut store, zombie) =
      mob_sixty_east(MobKind::Zombie);
    let inside = row(0, 3);
    let mut rng = Rng::new(65);
    {
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &inside[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
    assert!(store.get(zombie).is_some(), "the zombie inside live went");
    // The player walks 21 blocks west, to chunk -2. Chunk 3 is then
    // outside the square, and the zombie is 81 blocks away, within 128.
    player.body.pos = Vec3::new(-20.5, 64.0, 0.5);
    let outside = row(-2, 3);
    {
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &outside[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
    assert!(store.get(zombie).is_none(), "the zombie that left live stayed");
  }

  #[test]
  fn s9_persistent_hostile_outside_live_is_kept_at_60_blocks() {
    let (mut world, mut player, mut store, zombie) =
      mob_sixty_east(MobKind::Zombie);
    with_mob(&mut store, zombie, |mob| mob.persistent = true);
    let live = row(0, 0);
    let mut rng = Rng::new(66);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(zombie).is_some(), "the persistent zombie went");
  }

  #[test]
  fn s9_persistent_hostile_past_128_blocks_is_kept() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    load_finished(&mut world, ChunkPos::new(8, 0));
    let mut player =
      Player::new(Vec3::new(0.5, 64.0, 0.5), GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let zombie =
      spawn_mob(&mut store, MobKind::Zombie, Vec3::new(130.5, 64.0, 0.5));
    with_mob(&mut store, zombie, |mob| mob.persistent = true);
    store.take_dirty_chunks();
    // The zombie stands 130 blocks away, in chunk 8, outside live.
    let live = row(0, 0);
    let mut rng = Rng::new(68);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &live[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert!(store.get(zombie).is_some(), "the persistent zombie went");
  }

  #[test]
  fn s9_summoned_and_loaded_hostiles_are_not_persistent() {
    let content = Content::get();
    let (world, _player, mut store) = thrown_world();
    let zombie = summon_at(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    let summoned = mob_of(&store, zombie).expect("the zombie is a mob");
    assert!(!summoned.persistent, "a summoned zombie is persistent");
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut ctx = DecodeContext::new(content);
    let mut loaded = EntityStore::new(content);
    loaded
      .load_chunk(&blob, &mut ctx)
      .expect("own blob decodes");
    let reloaded = loaded.ids()[0];
    let mob = mob_of(&loaded, reloaded).expect("the zombie is a mob");
    assert!(!mob.persistent, "a loaded zombie is persistent");
  }

  /// Ticks `store` once in the ticking chunk (0, 0) of a sealed world,
  /// with the player far away, so that no mob is near the player.
  fn tick_once_far_from_player(store: &mut EntityStore) {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::GrassBlock);
    let mut player = Player::new(
      Vec3::new(200.5, 64.0, 200.5),
      GameMode::Survival,
      content,
    );
    let mut rng = Rng::new(3);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
  }

  #[test]
  fn a_tick_with_one_mob_times_the_mob_ticks() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    spawn_mob(&mut store, MobKind::Zombie, Vec3::new(8.5, 64.0, 8.5));
    tick_once_far_from_player(&mut store);
    let timing = store.last_tick();
    let idle = std::time::Duration::ZERO;
    assert!(timing.mob_ticks > idle, "the zombie's step is timed");
    assert_eq!(timing.item_ticks, idle, "no item or orb ticked");
  }

  #[test]
  fn a_tick_with_no_mob_times_no_mob_ticks() {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    assert_eq!(store.last_tick(), EntityTickTiming::default());
    tick_once_far_from_player(&mut store);
    let timing = store.last_tick();
    let idle = std::time::Duration::ZERO;
    assert_eq!(timing.mob_ticks, idle, "no mob ticked");
    assert_eq!(timing.item_ticks, idle, "no item or orb ticked");
  }

  // ------------------------------------------------------------------
  // R530: heads, charged blasts, Looting, and wolves.
  // ------------------------------------------------------------------

  /// A world and a far player for the blast scenes of R530.
  fn blast_scene() -> (World, Player, EntityStore) {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    // 42 blocks east of the creatures: too far to be noticed, and near
    // enough that no hostile vanishes for the distance (spec 3.1).
    let far = Vec3::new(50.5, 64.0, 8.5);
    let player = Player::new(far, GameMode::Survival, content);
    (world, player, EntityStore::new(content))
  }

  /// The heads that lie as items in `store`, as their kinds.
  fn heads_in(store: &EntityStore) -> Vec<HeadKind> {
    let mut heads = Vec::new();
    for id in store.ids() {
      let Some(EntityKind::Item(item)) = store.get(id).map(|e| &e.kind)
      else {
        continue;
      };
      if let ItemKind::Head(head) =
        item.stack.def(Content::get()).kind
      {
        heads.push(head);
      }
    }
    heads
  }

  /// Runs the blast of a creeper at (8.5, 64, 8.5) that has one tick of
  /// fuse left, charged or not, over `victims` (a kind and a position
  /// each, all on one health point), and returns the heads that lie
  /// around afterwards (four-creatures spec 7.5, 8.5).
  fn blast_heads(
    charged: bool,
    victims: &[(MobKind, f64, f64)],
    seed: u64,
  ) -> Vec<HeadKind> {
    let (mut world, mut player, mut store) = blast_scene();
    let mut rng = Rng::new(seed);
    let creeper = summon_at(&mut store, &world, MobKind::Creeper, 8.5, 8.5);
    with_mob(&mut store, creeper, |mob| {
      mob.charged = charged;
      mob.forced = true;
      mob.swell = 29;
    });
    for (kind, x, z) in victims {
      let id = summon_at(&mut store, &world, *kind, *x, *z);
      with_mob(&mut store, id, |mob| mob.health = 1.0);
    }
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let events = store.tick(&mut ctx);
    let blast = events.iter().find_map(|event| match event {
      EntityEvent::Exploded(explosion) => Some(explosion.clone()),
      _ => None,
    });
    let blast = blast.expect("the fuse ran out and the creeper exploded");
    assert_eq!(blast.radius, if charged { 6.0 } else { 3.0 });
    let plan = ctx.world.plan_explosion(blast);
    store.explode_entities(&plan, &mut ctx);
    heads_in(&store)
  }

  #[test]
  fn r530_a_charged_blast_makes_a_lone_victim_drop_its_head() {
    let cases = [
      (MobKind::Zombie, HeadKind::Zombie),
      (MobKind::Skeleton, HeadKind::Skeleton),
      (MobKind::Creeper, HeadKind::Creeper),
      (MobKind::WitherSkeleton, HeadKind::WitherSkeleton),
    ];
    for (kind, head) in cases {
      for seed in 0..5 {
        let heads = blast_heads(true, &[(kind, 10.5, 8.5)], seed);
        assert_eq!(heads, vec![head], "{kind:?}, seed {seed}");
      }
    }
  }

  #[test]
  fn r530_an_ordinary_blast_leaves_no_head() {
    let victims = [
      (MobKind::Zombie, 10.5, 8.5),
      (MobKind::Skeleton, 6.5, 8.5),
      (MobKind::WitherSkeleton, 8.5, 10.5),
    ];
    for seed in 0..5 {
      assert!(blast_heads(false, &victims, seed).is_empty(), "{seed}");
    }
  }

  #[test]
  fn r530_a_charged_blast_with_a_pig_in_it_gives_the_pig_no_head() {
    let heads = blast_heads(true, &[(MobKind::Pig, 10.5, 8.5)], 1);
    assert!(heads.is_empty());
  }

  #[test]
  fn r530_one_charged_blast_drops_exactly_one_head_chosen_at_random() {
    let victims = [
      (MobKind::Zombie, 10.5, 8.5),
      (MobKind::Skeleton, 6.5, 8.5),
      (MobKind::WitherSkeleton, 8.5, 10.5),
      (MobKind::Creeper, 8.5, 6.5),
    ];
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60 {
      let heads = blast_heads(true, &victims, seed);
      assert_eq!(heads.len(), 1, "seed {seed}: {heads:?}");
      seen.insert(format!("{:?}", heads[0]));
    }
    assert_eq!(seen.len(), 4, "every victim is chosen now and then");
  }

  #[test]
  fn r530_the_charged_mark_lasts_one_tick() {
    let (mut world, mut player, mut store) = blast_scene();
    let mut rng = Rng::new(3);
    let creeper = summon_at(&mut store, &world, MobKind::Creeper, 8.5, 8.5);
    with_mob(&mut store, creeper, |mob| {
      mob.charged = true;
      mob.forced = true;
      mob.swell = 29;
    });
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert_eq!(store.charged_blasts, vec![creeper]);
    store.tick(&mut ctx);
    assert!(store.charged_blasts.is_empty(), "the next tick clears it");
  }

  /// A melee hit of `damage` carrying `looting` (spec 3.6).
  fn looting_hit(damage: f32, looting: u8) -> MeleeHit {
    MeleeHit {
      source: DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true),
      damage,
      knockback: 0.0,
      critical: false,
      sprint_hit: false,
      disables_shield: false,
      strength: 1.0,
      smite: 0,
      bane: 0,
      looting,
      sweep: None,
    }
  }

  #[test]
  fn r671_a_sweep_strikes_those_beside_the_victim_and_nobody_else() {
    let (mut world, mut player, mut store) = blast_scene();
    let mut rng = Rng::new(7);
    let at = |store: &mut EntityStore, kind, x, z| {
      summon_at(store, &world, kind, x, z)
    };
    let struck = at(&mut store, MobKind::Zombie, 8.5, 8.5);
    let beside = at(&mut store, MobKind::Zombie, 9.6, 8.5);
    let spider = at(&mut store, MobKind::Spider, 8.5, 10.1);
    let far = at(&mut store, MobKind::Zombie, 8.5, 5.5);
    let health = |store: &EntityStore, id| {
      match store.get(id).map(|e| &e.kind) {
        Some(EntityKind::Mob(mob)) => mob.health,
        _ => panic!("the creature is there"),
      }
    };
    let whole = [struck, beside, spider, far].map(|id| health(&store, id));
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let mut hit = looting_hit(4.0, 0);
    hit.sweep = Some(1.0);
    hit.bane = 1;
    store.melee(struck, &hit, &mut ctx).expect("a hit");
    let left = [struck, beside, spider, far].map(|id| health(&store, id));
    let lost: Vec<f32> =
      whole.iter().zip(left).map(|(was, is)| was - is).collect();
    // A zombie has armour that a small blow hardly dents (L3513).
    assert!(lost[0] > lost[1] && lost[1] > 0.8, "{lost:?}");
    assert!(lost[2] > lost[1] + 1.0, "Bane of Arthropods: {lost:?}");
    assert_eq!(lost[3], 0.0, "it stands too far off");
    let flies = |id| store.get(id).expect("there").body.velocity.length();
    assert!(flies(beside) > 0.1 && flies(far) == 0.0);
  }

  /// The most rotten flesh one of `kills` zombie kills by a melee hit of
  /// Looting `looting` leaves.
  fn most_flesh(kills: u32, looting: u8) -> u8 {
    let (mut world, mut player, mut store) = blast_scene();
    let mut rng = Rng::new(77);
    let ticking = [ChunkPos::new(0, 0)];
    let mut most = 0;
    for _ in 0..kills {
      let zombie = summon_at(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &ticking[..],
        live: &ticking[..],
        rng: &mut rng,
      };
      let hit = looting_hit(100.0, looting);
      let out = store.melee(zombie, &hit, &mut ctx).expect("a hit");
      assert!(out.killed);
      for id in store.ids() {
        let Some(EntityKind::Item(item)) = store.get(id).map(|e| &e.kind)
        else {
          continue;
        };
        if item.stack.def(Content::get()).kind
          == ItemKind::Food(FoodKind::RottenFlesh)
        {
          most = most.max(item.stack.count);
        }
        store.remove(id);
      }
      store.remove(zombie);
    }
    most
  }

  #[test]
  fn r530_the_looting_of_a_melee_hit_reaches_the_drops_of_its_kill() {
    assert_eq!(most_flesh(300, 0), 2, "no Looting: 0 to 2");
    assert_eq!(most_flesh(300, 1), 3, "Looting I: 0 to 3");
    assert_eq!(most_flesh(400, 3), 5, "Looting III: 0 to 5");
  }

  #[test]
  fn r530_a_skeleton_next_to_a_wolf_runs_and_a_zombie_does_not() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let far = Vec3::new(50.5, 64.0, 8.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let skeleton =
      summon_at(&mut store, &world, MobKind::Skeleton, 8.5, 8.5);
    let wither =
      summon_at(&mut store, &world, MobKind::WitherSkeleton, 8.5, 12.5);
    let zombie = summon_at(&mut store, &world, MobKind::Zombie, 12.5, 4.5);
    // The wolves stand 2 blocks west of each.
    let wolf_a = summon_at(&mut store, &world, MobKind::Wolf, 6.5, 8.5);
    let wolf_b = summon_at(&mut store, &world, MobKind::Wolf, 6.5, 12.5);
    let wolf_c = summon_at(&mut store, &world, MobKind::Wolf, 10.5, 4.5);
    for id in [skeleton, wither, zombie, wolf_a, wolf_b, wolf_c] {
      with_mob(&mut store, id, |mob| {
        mob.brain = crate::mob_brain::MobBrain::Idle { cooldown: 10_000 };
      });
    }
    let mut rng = Rng::new(5);
    let ticking = [ChunkPos::new(0, 0)];
    for _ in 0..12 {
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &ticking[..],
        live: &ticking[..],
        rng: &mut rng,
      };
      store.tick(&mut ctx);
    }
    let x = |id: EntityId| store.get(id).expect("alive").body.pos.x;
    assert!(x(skeleton) > 9.0, "the skeleton ran east: {}", x(skeleton));
    assert!(x(wither) > 9.0, "the wither skeleton ran: {}", x(wither));
    assert!((x(zombie) - 12.5).abs() < 1e-9, "the zombie does not mind");
  }

  #[test]
  fn r540_a_spawner_makes_a_vex_where_natural_spawning_is_refused() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    store.set_no_spawn_zones(NoSpawnZones::from_boxes(vec![(
      [0, 60, 0],
      [15, 80, 15],
    )]));
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut rng = Rng::new(2);
    let natural = store.summon(
      MobKind::Vex,
      feet,
      SpawnReason::Natural,
      &world,
      &mut rng,
    );
    assert_eq!(natural, Err(SummonError::NoSpawnZone));
    let id = store
      .summon(MobKind::Vex, feet, SpawnReason::Spawner, &world, &mut rng)
      .expect("a spawner is not natural spawning");
    assert_eq!(store.reason(id), Some(SpawnReason::Spawner));
  }

  #[test]
  fn r540_count_living_in_counts_the_living_of_one_kind_in_the_box() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let near = summon_at(&mut store, &world, MobKind::Vex, 4.5, 4.5);
    summon_at(&mut store, &world, MobKind::Vex, 6.5, 4.5);
    summon_at(&mut store, &world, MobKind::Vex, 14.5, 14.5);
    summon_at(&mut store, &world, MobKind::Zombie, 5.5, 5.5);
    let area =
      Aabb::new(Vec3::new(0.0, 60.0, 0.0), Vec3::new(8.0, 70.0, 8.0));
    assert_eq!(store.count_living_in(MobKind::Vex, area), 2);
    assert_eq!(store.count_living_in(MobKind::Zombie, area), 1);
    assert_eq!(store.count_living_in(MobKind::Skeleton, area), 0);
    with_mob(&mut store, near, |mob| mob.health = 0.0);
    assert_eq!(
      store.count_living_in(MobKind::Vex, area),
      1,
      "a dead one does not count"
    );
  }

  #[test]
  fn r540_the_chunk_blob_keeps_a_vex() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let id = summon_at(&mut store, &world, MobKind::Vex, 6.5, 6.5);
    with_mob(&mut store, id, |mob| mob.health = 9.0);
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut ctx = DecodeContext::new(content);
    let mut loaded = EntityStore::new(content);
    loaded.load_chunk(&blob, &mut ctx).expect("own blob decodes");
    let after = mob_of(&loaded, id).expect("the vex is loaded");
    assert_eq!(after.kind, MobKind::Vex);
    assert_eq!(after.health, 9.0);
    let before = store.get(id).expect("live");
    assert_eq!(before.body, loaded.get(id).expect("loaded").body);
  }

  // ------------------------------------------------------------------
  // R572: the bugs that the audit of this crate found.
  // ------------------------------------------------------------------

  /// A tick context of `world`, `player` and `rng` with `ticking` as the
  /// ticking and the live set.
  fn context<'a>(
    world: &'a mut World,
    player: &'a mut Player,
    ticking: &'a [ChunkPos],
    rng: &'a mut Rng,
  ) -> MobTickContext<'a> {
    MobTickContext {
      world,
      player,
      ticking,
      live: ticking,
      rng,
    }
  }

  #[test]
  fn r572_a_blast_leaves_the_fuse_of_primed_tnt_alone() {
    // L2096: a blast pushes primed TNT from its own position. The short
    // fuse of L2116 is for TNT blocks.
    let (mut world, mut player, mut store) = blast_scene();
    let mut rng = Rng::new(572);
    let id = store.prime_tnt(BlockPos::new(6, 64, 8), false, &mut rng);
    let centre = Vec3::new(8.5, 65.0, 8.5);
    let plan = world.plan_explosion(Explosion {
      center: centre,
      radius: 4.0,
      fire: false,
      interaction: ExplosionInteraction::Keep,
      source: DamageSource::new(DamageType::Explosion),
    });
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = context(&mut world, &mut player, &ticking, &mut rng);
    store.explode_entities(&plan, &mut ctx);
    let entity = store.get(id).expect("the TNT is not destroyed");
    let EntityKind::PrimedTnt(tnt) = &entity.kind else {
      panic!("the entity is not TNT");
    };
    assert_eq!(tnt.fuse, 80, "the default fuse (L2114)");
    let push = entity.body.velocity.x;
    assert!(push < -0.2, "it is pushed west, away: {push}");
  }

  /// The feet of every bolt in `store`.
  fn bolts_in(store: &EntityStore) -> Vec<Vec3> {
    store
      .entities
      .values()
      .filter(|e| matches!(e.kind, EntityKind::LightningBolt(_)))
      .map(|e| e.body.pos)
      .collect()
  }

  /// The bolts that a strike at (8, 71, 8), on the roof of the sealed
  /// world, leaves in the rain with `ticking` as the ticking chunks. The
  /// player stands on the roof, one block to the east, in `mode`.
  fn bolts_of_a_strike(
    mode: GameMode,
    ticking: &[ChunkPos],
  ) -> (Vec<Vec3>, Player) {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut rng = Rng::new(572);
    let storm = haiku_world::WeatherKind::Thunder;
    world.weather.set(storm, Some(1_000), &mut rng);
    let mut player =
      Player::new(Vec3::new(9.5, 71.0, 8.5), mode, content);
    let mut store = EntityStore::new(content);
    let mut ctx = context(&mut world, &mut player, ticking, &mut rng);
    store.on_lightning_candidate(BlockPos::new(8, 71, 8), &mut ctx);
    (bolts_in(&store), player)
  }

  #[test]
  fn r572_no_bolt_stands_in_a_chunk_that_does_not_tick() {
    // L5969: nothing changes there, and nothing would step the bolt.
    let home = [ChunkPos::new(0, 0)];
    let (bolts, _) = bolts_of_a_strike(GameMode::Survival, &home);
    assert_eq!(bolts.len(), 1, "the strike in a ticking chunk");
    let away = [ChunkPos::new(5, 0)];
    let (bolts, player) = bolts_of_a_strike(GameMode::Survival, &away);
    assert!(bolts.is_empty(), "a bolt that nothing takes away: {bolts:?}");
    assert_eq!(player.health, player.max_health(), "nothing is struck");
  }

  #[test]
  fn r572_lightning_does_not_look_for_a_spectator() {
    // L4177: "You can look but don't touch."
    let home = [ChunkPos::new(0, 0)];
    let (bolts, _) = bolts_of_a_strike(GameMode::Survival, &home);
    assert_eq!(bolts, vec![Vec3::new(9.5, 71.0, 8.5)], "at the player");
    let (bolts, player) = bolts_of_a_strike(GameMode::Spectator, &home);
    assert_eq!(bolts, vec![Vec3::new(8.5, 71.0, 8.5)], "at the column");
    assert_eq!(player.body.fire_ticks, 0, "he does not burn");
  }

  #[test]
  fn r572_a_spectator_stops_no_projectile_and_takes_no_push() {
    // L4177: a spectator "cannot interact with blocks or items".
    let (mut world, mut player, mut store) = thrown_world();
    player.body.pos = Vec3::new(5.5, 100.0, 0.5);
    assert_eq!(store.hittables(&player).len(), 1, "a target in survival");
    player.set_game_mode(GameMode::Spectator);
    assert!(store.hittables(&player).is_empty());
    let centre = Vec3::new(5.0, 100.9, 0.5);
    let mut rng = Rng::new(572);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = context(&mut world, &mut player, &ticking, &mut rng);
    store.wind_burst(centre, &mut ctx);
    assert_eq!(ctx.player.body.velocity, Vec3::ZERO, "the burst missed");
    ctx.player.set_game_mode(GameMode::Survival);
    store.wind_burst(centre, &mut ctx);
    assert!(ctx.player.body.velocity.x > 0.0, "the control is pushed");
  }

  #[test]
  fn r572_a_summon_off_the_block_grid_is_out_of_the_world() {
    // A typed coordinate may be any finite number.
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(572);
    for feet in [
      Vec3::new(3e9, 64.0, 0.5),
      Vec3::new(0.5, -1e12, 0.5),
      Vec3::new(0.5, 64.0, 1e300),
    ] {
      let why = SpawnReason::Command;
      let got = store.summon(MobKind::Zombie, feet, why, &world, &mut rng);
      assert_eq!(got, Err(SummonError::OutOfWorld), "{feet:?}");
    }
    assert!(store.is_empty());
  }

  #[test]
  fn r572_a_partial_merge_marks_the_chunk_of_the_giving_stack() {
    // R70. The stack at x 0.2 is in the chunk (0, 0) and takes 24 of the
    // 40 sticks at x -0.2, in the chunk (-1, 0), which does not tick.
    let (mut world, mut player, mut store) = stuck_world();
    let sticks = ItemStack::of(ItemKind::Stick, 40, Content::get());
    let near = Vec3::new(0.2, 64.0, 0.5);
    let across = Vec3::new(-0.2, 64.0, 0.5);
    let taker =
      store.throw_item(sticks.clone(), near, Vec3::ZERO, None);
    let giver = store.throw_item(sticks, across, Vec3::ZERO, None);
    // Stacks merge every 40 ticks (L3816).
    run_store(&mut store, &mut world, &mut player, 39);
    store.take_dirty_chunks();
    run_store(&mut store, &mut world, &mut player, 1);
    let count = |id: EntityId| match store.get(id).map(|e| &e.kind) {
      Some(EntityKind::Item(item)) => item.stack.count,
      _ => panic!("the stack is gone"),
    };
    assert_eq!((count(taker), count(giver)), (64, 16));
    assert_eq!(
      store.take_dirty_chunks(),
      vec![ChunkPos::new(-1, 0), ChunkPos::new(0, 0)]
    );
  }

  #[test]
  fn r677_orbs_of_a_bottle_that_strikes_low_stay_over_the_floor() {
    // The middle of the bottle is 0.05 over the floor, and its feet are
    // 0.075 under it.
    let (mut world, mut player, mut store) = stuck_world();
    let cow = Vec3::new(8.5, 64.0, 4.5);
    spawn_mob(&mut store, MobKind::Cow, cow);
    let from = Vec3::new(7.0, 63.925, 4.5);
    let bottle = ThrownKind::ExperienceBottle;
    store.shoot_thrown(bottle, from, Vec3::new(3.0, 0.0, 0.0));
    run_store(&mut store, &mut world, &mut player, 1);
    assert!(!any_thrown(&store), "it struck the cow");
    run_store(&mut store, &mut world, &mut player, 15);
    let orbs: Vec<f64> = store
      .ids()
      .iter()
      .filter_map(|id| store.get(*id))
      .filter(|e| matches!(e.kind, EntityKind::ExperienceOrb(_)))
      .map(|e| e.body.pos.y)
      .collect();
    assert!(!orbs.is_empty(), "the bottle gives some");
    assert!(orbs.iter().all(|&y| y > 63.999), "{orbs:?}");
  }

  #[test]
  fn r572_an_orb_that_takes_another_marks_its_own_chunk() {
    // R70. As above: the orb at x 0.3 takes the one at x -0.1.
    let (mut world, mut player, mut store) = stuck_world();
    store.drop_xp(Vec3::new(0.3, 64.0, 0.5), 1);
    store.drop_xp(Vec3::new(-0.1, 64.0, 0.5), 3);
    assert_eq!(store.len(), 2);
    // Orbs are scanned every 20 ticks (L4083).
    run_store(&mut store, &mut world, &mut player, 19);
    store.take_dirty_chunks();
    run_store(&mut store, &mut world, &mut player, 1);
    assert_eq!(store.len(), 1, "they are one orb");
    assert_eq!(
      store.take_dirty_chunks(),
      vec![ChunkPos::new(-1, 0), ChunkPos::new(0, 0)]
    );
  }

  #[test]
  fn r572_a_pearl_ends_the_fall_of_its_thrower() {
    // The arrival costs 5 points (L3843), and the 30 blocks the player had
    // fallen when it landed are not paid as well.
    let (mut world, mut player, mut store) = stuck_world();
    player.body.pos = Vec3::new(12.5, 90.0, 12.5);
    player.body.velocity = Vec3::new(0.0, -2.0, 0.0);
    player.body.fall_distance = 30.0;
    let down = Vec3::new(0.0, -1.0, 0.0);
    store.shoot_pearl(Vec3::new(4.5, 65.0, 4.5), down);
    run_store(&mut store, &mut world, &mut player, 3);
    assert!(store.is_empty(), "the pearl landed");
    let feet = player.body.pos;
    let off = feet - Vec3::new(4.5, 64.0, 4.5);
    assert!(off.length() < 0.01, "he stands at {feet:?}");
    assert_eq!(player.body.prev_pos, feet);
    assert_eq!(player.body.velocity, Vec3::ZERO);
    assert_eq!(player.body.fall_distance, 0.0);
    assert_eq!(player.health, player.max_health() - ARRIVAL_DAMAGE);
  }

  #[test]
  fn r572_a_pearl_gets_a_sleeper_up_whom_it_cannot_hurt() {
    // The arrival hurts no player in Creative, and it is the hurt that
    // wakes a sleeper elsewhere.
    let (mut world, mut player, mut store) = stuck_world();
    player.set_game_mode(GameMode::Creative);
    player.sleep = haiku_player::SleepState::Asleep {
      bed: BlockPos::new(12, 64, 12),
      ticks: 5,
    };
    let down = Vec3::new(0.0, -1.0, 0.0);
    store.shoot_pearl(Vec3::new(4.5, 65.0, 4.5), down);
    run_store(&mut store, &mut world, &mut player, 3);
    assert!(store.is_empty(), "the pearl landed");
    // He gets up, as a sleeper does whom /tp carries off.
    let rising = haiku_player::SleepState::Waking { ticks: 0 };
    assert_eq!(player.sleep, rising, "he sleeps on where he landed");
    assert_eq!(player.health, player.max_health(), "nothing hurt him");
  }

  #[test]
  fn r576_an_iron_ingot_heals_a_golem_by_25() {
    // L3509.
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let id = summon_at(&mut store, &world, MobKind::IronGolem, 8.5, 8.5);
    let ingot = ItemStack::of(ItemKind::IronIngot, 3, content);
    let mut slot = Some(ingot);
    let mut rng = Rng::new(5);
    let mut feed = |health: f32| {
      let golem = store.mob_mut(id).expect("a golem");
      golem.health = health;
      let iron = ItemKind::IronIngot;
      let took = apply_use(golem, iron, &mut slot, false, content, &mut rng);
      let left = slot.as_ref().map_or(0, |stack| stack.count);
      (took.is_some(), golem.health, left)
    };
    assert_eq!(feed(100.0), (false, 100.0, 3), "it is whole");
    assert_eq!(feed(40.0), (true, 65.0, 2));
    assert_eq!(feed(90.0), (true, 100.0, 1), "not above its maximum");
  }

  #[test]
  fn r576_golems_and_villagers_leave_room_for_the_animals() {
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(Content::get());
    summon_at(&mut store, &world, MobKind::IronGolem, 4.5, 4.5);
    summon_at(&mut store, &world, MobKind::Villager, 8.5, 4.5);
    summon_at(&mut store, &world, MobKind::Cow, 12.5, 4.5);
    summon_at(&mut store, &world, MobKind::ZombieVillager, 4.5, 12.5);
    assert_eq!(store.count(SpawnCategory::Creature), 1, "the cow");
    assert_eq!(store.count(SpawnCategory::Monster), 1);
  }

  /// `thrown_world` with a stone at (5, 100, 0), and an arrow that flies at
  /// it from the west with 3 blocks a tick.
  fn arrow_at_a_wall() -> (World, Player, EntityStore, EntityId) {
    let (mut world, player, mut store) = thrown_world();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = Content::get().blocks.default_state(rock);
    world
      .set_block(BlockPos::new(5, 100, 0), stone, SetBlockFlags::DEFAULT)
      .expect("the chunk is loaded");
    let from = Vec3::new(0.5, 100.0, 0.5);
    let fast = Vec3::new(3.0, 0.0, 0.0);
    let id = store.shoot_arrow(from, fast, true, Some(EntityId::PLAYER));
    (world, player, store, id)
  }

  #[test]
  fn r640_an_arrow_tells_its_whole_step_also_when_it_sticks() {
    let (mut world, mut player, mut store, id) = arrow_at_a_wall();
    assert!(store.flying_arrows().is_empty(), "it has not flown yet");
    let step = |store: &EntityStore| {
      let told = store.flying_arrows();
      let [(arrow, before, after)] = told[..] else {
        panic!("one arrow flies, not {told:?}");
      };
      assert_eq!(arrow, id);
      (before, after)
    };
    let near = |a: Vec3, b: Vec3| (a - b).length() < 1e-9;
    run_store(&mut store, &mut world, &mut player, 1);
    let (before, after) = step(&store);
    // The middle of its box lies a quarter of a block over its feet.
    let first = Vec3::new(3.5, 100.25, 0.5);
    assert!(near(before, Vec3::new(0.5, 100.25, 0.5)), "{before:?}");
    assert!(near(after, first), "{after:?}");
    // In the second tick it meets the wall, 1.5 blocks on.
    run_store(&mut store, &mut world, &mut player, 1);
    let (before, after) = step(&store);
    assert!(near(before, first), "{before:?}");
    assert!((after.x - 5.0).abs() < 1e-9, "{after:?}");
    let cell = BlockPos::new(5, 100, 0);
    let area = Aabb::new(
      Vec3::new(5.0, 100.0, 0.0),
      Vec3::new(6.0, 101.0, 1.0),
    );
    assert_eq!(store.arrows_stuck_in(area), vec![(id, cell)]);
    let beside = area.offset(Vec3::new(1.0, 0.0, 0.0));
    assert!(store.arrows_stuck_in(beside).is_empty());
    // It sticks, and tells nothing any more.
    for _ in 0..3 {
      run_store(&mut store, &mut world, &mut player, 1);
      assert!(store.flying_arrows().is_empty(), "it sticks");
    }
    assert_eq!(store.arrows_stuck_in(area), vec![(id, cell)]);
  }

  #[test]
  fn r640_an_arrow_that_is_turned_flies_on_from_there() {
    let (mut world, mut player, mut store, id) = arrow_at_a_wall();
    run_store(&mut store, &mut world, &mut player, 2);
    store.take_dirty_chunks();
    let at = Vec3::new(4.0, 100.5, 0.5);
    let velocity = Vec3::new(-0.5, 0.25, 0.0);
    store.turn_arrow(id, at, velocity);
    assert_eq!(store.take_dirty_chunks(), vec![ChunkPos::new(0, 0)]);
    let arrow = store.get(id).expect("it is live");
    assert!((arrow.body.aabb().center() - at).length() < 1e-9);
    assert_eq!(arrow.body.yaw, 90.0, "it points to the west");
    let everywhere = arrow.body.aabb().inflate(50.0, 50.0, 50.0);
    assert!(store.arrows_stuck_in(everywhere).is_empty());
    run_store(&mut store, &mut world, &mut player, 1);
    let (_, before, after) = store.flying_arrows()[0];
    assert!((before - at).length() < 1e-9, "{before:?}");
    assert!((after - (at + velocity)).length() < 1e-9, "{after:?}");
  }

  #[test]
  #[should_panic(expected = "is no arrow and rings on nothing")]
  fn r640_nothing_but_an_arrow_is_turned() {
    let mut store = EntityStore::new(Content::get());
    let cow = spawn_mob(&mut store, MobKind::Cow, Vec3::ZERO);
    store.turn_arrow(cow, Vec3::ZERO, Vec3::ZERO);
  }

  #[test]
  fn r640_the_spared_boards_no_boat() {
    let (_, mut player, mut store) = thrown_world();
    let boat = store.set_boat(WoodType::Oak, player.body.pos, 0.0);
    player.spared = true;
    assert!(!store.board(boat, &mut player));
    assert_eq!(player.vehicle, None);
    player.spared = false;
    assert!(store.board(boat, &mut player));
  }
}
