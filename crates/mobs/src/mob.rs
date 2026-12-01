//! Mob: state and AI of one creature (Spec 8.1, 8.3, 8.6).
//!
//! APPROX: mobs steer straight at their goal, since the spec gives no
//! path finding, so a wall stops a mob until its goal moves (R100).
//! Noticing and shooting check no line of sight (R102).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  horse_food, BlockKind, BlockStateId, Content, DamageSource, DamageType,
  DyeColor, ItemKind, LootCondition, LootItem, MobAttack, MobDef, MobKind,
  StatusEffect, TameRule, XpReward,
};
use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, EntityId, Rng, Vec3,
};
use haiku_items::{ItemStack, TradeList};
use haiku_player::{
  ActiveEffects, Body, BodyParams, DamageWindow, EffectInstance, HurtOutcome,
};
use haiku_world::{
  Difficulty, Explosion, ExplosionInteraction, GameRuleKey, GameRuleValue,
  World,
};

use crate::ambient_timer::AmbientTimer;
use crate::entity::{decode_index, encode_index};
use crate::entity_event::EntityEvent;
use crate::kill_context::KillContext;
use crate::mob_brain::{panics_on, MobBrain, WANDER_ARRIVE};
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity of a mob, in blocks per tick squared (L3313).
const MOB_GRAVITY: f64 = 0.08;

/// Step height of a mob, in blocks (L3313).
const MOB_STEP_HEIGHT: f64 = 0.6;

/// Chance a new zombie is a leader (R41).
const LEADER_CHANCE: f64 = 0.05;

/// Health factor of a leader zombie (R41).
const LEADER_HEALTH_FACTOR: f32 = 1.5;

/// Chance a leader calls reinforcements for one hit (R41).
const REINFORCE_CHANCE: f64 = 0.25;

/// Ticks a player's hit keeps the kill credited to the player
/// (architecture section 3.7).
const PLAYER_CREDIT_TICKS: i32 = 100;

/// Ticks a dead mob lies before it may be removed (architecture
/// section 8: the dying tip turns it 90 degrees over 20 ticks).
const DEATH_TICKS: u32 = 20;

/// Burn counter set by a daylight ignition (L2056).
const BURN_TICKS: i32 = 160;

/// Spacing of the fire damage in burn counter ticks (L2057).
const BURN_PERIOD: i32 = 20;

/// Fire damage per burn period, in points (L2057).
const FIRE_DAMAGE: f32 = 1.0;

/// Fall distance that does no damage, in blocks (L1939).
const SAFE_FALL: f64 = 3.0;

/// Landing factor when no block lies under the mob (L1939).
const DEFAULT_FALL_FACTOR: f32 = 1.0;

/// Divisor base of the armor formula (L2556).
const DIVISOR_BASE: f32 = 2.0;

/// Lowest effective armor, as a share of the armor (L2556).
const EFFECTIVE_FLOOR: f32 = 0.2;

/// Highest effective armor (L2556).
const EFFECTIVE_CAP: f32 = 20.0;

/// Scale of the reduction per effective armor point (L2556).
const ARMOR_SCALE: f32 = 25.0;

/// Reach of a melee hit, in blocks (L2508). APPROX: the spec gives no
/// mob reach, so the minimum player reach is used.
const MELEE_REACH: f64 = 2.0;

/// Ticks between melee hits (R101).
const MELEE_COOLDOWN: i32 = 20;

/// Distance inside which a mob's idle timer resets, in blocks (L3458).
const IDLE_RANGE: f64 = 32.0;

/// Ticks a peaceful animal runs when hurt (R100).
const PANIC_TICKS: u32 = 100;

/// Speed factor of a running animal (R100).
const PANIC_SPEED: f64 = 1.25;

/// Distance a creeper swells within, in blocks (L3576).
const SWELL_RANGE: f64 = 3.0;

/// Distance beyond which a creeper's swell is cancelled, in blocks
/// (L3576). APPROX: the spec's "6 blocks" is read as the cancel range.
const CANCEL_RANGE: f64 = 6.0;

/// Ticks between skeleton shots on Easy and Normal (L3531).
const SHOT_INTERVAL: i32 = 40;

/// Ticks between skeleton shots on Hard (L3531).
const HARD_SHOT_INTERVAL: i32 = 20;

/// Distance a skeleton backs off within, in blocks (R102).
const BACKOFF_RANGE: f64 = 3.0;

/// Distance a skeleton closes in from beyond, in blocks (R102).
const HOLD_RANGE: f64 = 10.0;

/// Ticks a skeleton backs away (R102).
const RETREAT_TICKS: u32 = 20;

/// Speed of a skeleton arrow in blocks per tick (L4764).
const ARROW_SPEED: f64 = 1.6;

/// Chance per tick that a skeleton changes its strafing side (R102).
const STRAFE_FLIP: f64 = 0.05;

/// Upward speed of a spider climbing a wall, in blocks per tick (R103).
const CLIMB_SPEED: f64 = 0.2;

/// Light level at which a spider turns neutral (R103).
const SPIDER_NEUTRAL_LIGHT: u8 = 12;

/// Shortest chicken egg timer, in ticks (R103).
const EGG_MIN: i32 = 6000;

/// Longest chicken egg timer, in ticks (R103).
const EGG_MAX: i32 = 11999;

/// Ticks a fed animal stays in Love mode [L3611; R432].
const LOVE_TICKS: i32 = 600;

/// Ticks a parent waits after breeding before it can breed again [L3611].
const BREED_COOLDOWN: i32 = 6000;

/// Ticks a baby needs to grow up, as its negative age [L3611].
const BABY_TICKS: i32 = 24000;

/// Ticks of childhood one feeding takes off a baby. APPROX: the spec says
/// feeding shortens the time but gives no amount, so 10 percent of
/// `BABY_TICKS` is ours (R432).
const FEED_GROWTH: i32 = 2400;

/// The most temper a horse can have (Spec 8.5.2, a maximum of 100; R433).
pub(crate) const HORSE_TEMPER_MAX: i32 = 100;

/// Temper a horse gains per ride attempt. APPROX: the spec says riding
/// raises temper but gives no amount, so 5 is ours (R433).
const RIDE_TEMPER: i32 = 5;

/// Distance to the owner, in blocks, at which a tamed animal stops. APPROX:
/// the spec gives no follow rule, so this is ours (R433).
const OWNER_STOP: f64 = 2.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One creature: its health, AI state, and drop and kill data (Spec 8.1).
///
/// The body lives in the owning entity and is lent to `tick`. Damage
/// comes in through `hurt`, and the caller applies the drops of a kill.
#[derive(Clone, Debug, PartialEq)]
pub struct Mob {
  /// Which creature this is.
  pub kind: MobKind,
  /// Health in points, 0 once dead.
  pub health: f32,
  /// Status effects on the mob (Spec 10.9.1).
  pub effects: ActiveEffects,
  /// The invulnerability window (Spec 10.2.2).
  pub damage_window: DamageWindow,
  /// The goal the mob pursues.
  pub brain: MobBrain,
  /// Whether despawn never removes it (Spec 8.2.9). v1 has no name
  /// tags, leashes, or item pickups, so no mob sets this.
  pub persistent: bool,
  /// Ticks since a player was last within 32 blocks (L3458).
  pub idle_ticks: u32,
  /// The wool colour of a sheep (Spec 8.4).
  pub wool: Option<DyeColor>,
  /// Whether a sheep has been sheared.
  pub sheared: bool,
  /// Creeper fuse progress, from 0 up to the fuse (L3535).
  pub swell: i32,
  /// Whether a creeper was struck by lightning (doubles its power).
  pub charged: bool,
  /// Ticks until the next melee hit or shot.
  pub attack_cooldown: i32,
  /// Ticks until a chicken lays its next egg.
  pub egg_timer: i32,
  /// Ticks left of the player's credit for the last hit.
  pub last_player_hit: i32,
  /// Ticks spent dead.
  pub death_ticks: u32,
  /// Whether a zombie leads reinforcements (R41).
  pub leader: bool,
  /// Health of a full mob: the spec value, times 1.5 for a leader.
  max_health: f32,
  /// Where the last attacker stood, for a panicking animal.
  threat: Option<Vec3>,
  /// Self-inflicted damage waiting for `take_harm`.
  harm: Vec<(DamageType, f32)>,
  /// The arrow shot this tick, waiting for `take_arrow`.
  arrow: Option<(Vec3, Vec3)>,
  /// Whether an egg was laid this tick, waiting for `take_egg`.
  egg: bool,
  /// The current strafing side of a skeleton, true for left.
  strafe_left: bool,
  /// Ticks until the next ambient voice (APPROX, R386). Runtime state:
  /// the save does not hold it, so a loaded mob starts a fresh interval.
  ambient: AmbientTimer,
  /// The trades of a villager, once its trading screen has opened (R431).
  /// `None` for other mobs, and for a villager that has not traded yet.
  /// APPROX: not saved, so a reload draws the trades again (a gap).
  pub trades: Option<TradeList>,
  /// Ticks left of Love mode, `LOVE_TICKS` after a breeding food, and 0
  /// when the animal is not in love [L3611]. Not saved (a gap, R432).
  pub love_ticks: i32,
  /// Ticks left before this animal can breed again, 0 when it is ready
  /// [L3611]. Not saved (a gap, R432).
  pub breed_cooldown: i32,
  /// The age of a baby, from `-BABY_TICKS` up to 0 when it grows up
  /// [L3611]. 0 for an adult. Not saved (a gap, R432).
  pub growth: i32,
  /// Whether a player has tamed this animal, so it follows the player
  /// (Spec 8.5.2; R433). The one player is the owner. Not saved (a gap,
  /// R433), so a reload makes it wild again.
  pub tamed: bool,
  /// The temper of a horse, 0 to `HORSE_TEMPER_MAX` (Spec 8.5.2; R433).
  /// 0 for other mobs. Not saved (a gap, R433).
  pub temper: i32,
  /// Whether a horse wears a saddle (Spec 8.5.4; R433). Not saved (a gap,
  /// R433).
  pub saddled: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// A new creature of `kind` at full health (Spec 8.1.3, 8.3).
  ///
  /// A zombie rolls leadership (R41), a sheep a wool colour, and a
  /// chicken its first egg timer. APPROX: the colour is uniform over the
  /// 16 dye colours, since the spec's biome odds are unverified (L3602).
  pub fn new(kind: MobKind, content: &Content, rng: &mut Rng) -> Mob {
    let def = content.mob(kind);
    let leader = kind == MobKind::Zombie && rng.chance(LEADER_CHANCE);
    let max_health = if leader {
      def.max_health * LEADER_HEALTH_FACTOR
    } else {
      def.max_health
    };
    let wool = if kind == MobKind::Sheep {
      let n = DyeColor::ALL.len() as u32;
      Some(DyeColor::ALL[rng.below(n) as usize])
    } else {
      None
    };
    let egg_timer = if kind == MobKind::Chicken {
      rng.range_i32(EGG_MIN, EGG_MAX)
    } else {
      0
    };
    Mob {
      kind,
      health: max_health,
      effects: ActiveEffects::new(),
      damage_window: DamageWindow::default(),
      brain: MobBrain::idle(rng),
      persistent: false,
      idle_ticks: 0,
      wool,
      sheared: false,
      swell: 0,
      charged: false,
      attack_cooldown: 0,
      egg_timer,
      last_player_hit: 0,
      death_ticks: 0,
      leader,
      max_health,
      threat: None,
      harm: Vec::new(),
      arrow: None,
      egg: false,
      strafe_left: false,
      ambient: AmbientTimer::new(),
      trades: None,
      love_ticks: 0,
      breed_cooldown: 0,
      growth: 0,
      tamed: false,
      temper: 0,
      saddled: false,
    }
  }

  /// The health of a full mob, with the leader bonus applied.
  pub fn max_health(&self) -> f32 {
    self.max_health
  }

  /// Whether a dead mob has lain long enough to be removed.
  pub fn is_removable(&self) -> bool {
    self.health <= 0.0 && self.death_ticks >= DEATH_TICKS
  }

  /// The body parameters of a mob of kind `def` (L3313).
  ///
  /// Mobs have no fire immunity in v1 (Spec 8.3).
  pub fn body_params(def: &MobDef) -> BodyParams {
    BodyParams {
      width: def.width,
      height: def.height,
      eye_height: def.eye_height,
      gravity: MOB_GRAVITY,
      step_height: MOB_STEP_HEIGHT,
      fall_immune: def.fall_immune,
      fire_immune: false,
    }
  }

  /// Lights a creeper's fuse, as flint and steel does (APPROX, R105).
  ///
  /// The fuse is set to its full length, so the creeper detonates on its
  /// next tick while the player is in swell range. Returns false for a
  /// mob with no explosion, which is then unaffected.
  pub(crate) fn ignite(&mut self, def: &MobDef) -> bool {
    match def.attack {
      MobAttack::Explode { fuse, .. } => {
        self.swell = fuse;
        true
      }
      _ => false,
    }
  }

  /// Writes the mob's saved state into a chunk blob (architecture 7).
  ///
  /// The harm, arrow, and egg queues are empty at save time, since the
  /// store takes them after every tick, so they are not written.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.u8(encode_index(&MobKind::ALL, &self.kind));
    w.f32(self.health);
    w.f32(self.max_health);
    encode_effects(&self.effects, w);
    w.i32(self.damage_window.invul_ticks);
    w.f32(self.damage_window.last_hurt);
    w.i32(self.damage_window.hurt_flash);
    self.brain.encode(w);
    w.bool(self.persistent);
    w.u32(self.idle_ticks);
    match self.wool {
      Some(colour) => {
        w.bool(true);
        w.u8(encode_index(&DyeColor::ALL, &colour));
      }
      None => w.bool(false),
    }
    w.bool(self.sheared);
    w.i32(self.swell);
    w.bool(self.charged);
    w.i32(self.attack_cooldown);
    w.i32(self.egg_timer);
    w.i32(self.last_player_hit);
    w.u32(self.death_ticks);
    w.bool(self.leader);
    match self.threat {
      Some(point) => {
        w.bool(true);
        Codec::encode(&point, w);
      }
      None => w.bool(false),
    }
    w.bool(self.strafe_left);
  }

  /// Reads a mob's saved state from a chunk blob.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown family index, or a
  /// value out of its domain.
  pub(crate) fn decode(r: &mut BinReader<'_>) -> Result<Mob, CodecError> {
    let kind = decode_index(&MobKind::ALL, r.u8()?)?;
    let health = r.f32()?;
    let max_health = r.f32()?;
    let effects = decode_effects(r)?;
    let damage_window = DamageWindow {
      invul_ticks: r.i32()?,
      last_hurt: r.f32()?,
      hurt_flash: r.i32()?,
    };
    let brain = MobBrain::decode(r)?;
    let persistent = r.bool()?;
    let idle_ticks = r.u32()?;
    let wool = if r.bool()? {
      Some(decode_index(&DyeColor::ALL, r.u8()?)?)
    } else {
      None
    };
    let sheared = r.bool()?;
    let swell = r.i32()?;
    let charged = r.bool()?;
    let attack_cooldown = r.i32()?;
    let egg_timer = r.i32()?;
    let last_player_hit = r.i32()?;
    let death_ticks = r.u32()?;
    let leader = r.bool()?;
    let threat = if r.bool()? {
      Some(Vec3::decode(r)?)
    } else {
      None
    };
    let strafe_left = r.bool()?;
    Ok(Mob {
      kind,
      health,
      effects,
      damage_window,
      brain,
      persistent,
      idle_ticks,
      wool,
      sheared,
      swell,
      charged,
      attack_cooldown,
      egg_timer,
      last_player_hit,
      death_ticks,
      leader,
      max_health,
      threat,
      harm: Vec::new(),
      arrow: None,
      egg: false,
      strafe_left,
      ambient: AmbientTimer::new(),
      trades: None,
      love_ticks: 0,
      breed_cooldown: 0,
      growth: 0,
      tamed: false,
      temper: 0,
      saddled: false,
    })
  }

  /// Writes the trades back from the trading screen (R431). Each level the
  /// villager rose gives it Regeneration for 200 ticks (L3126).
  ///
  /// APPROX: the effect is given when the screen closes, not at the trade
  /// that raised the level, since the list is written back then.
  pub fn set_trades(&mut self, list: TradeList) {
    let before = self.trades.as_ref().map_or(1, TradeList::level);
    for _ in before..list.level() {
      self.effects.add(villager_regeneration());
    }
    self.trades = Some(list);
  }

  /// Whether the mob is a baby, which has not grown up yet [L3611].
  pub fn is_baby(&self) -> bool {
    self.growth < 0
  }

  /// Whether the mob is in Love mode [L3611].
  pub fn in_love(&self) -> bool {
    self.love_ticks > 0
  }

  /// Feeds the mob `food`, which it takes only when `foods` lists it
  /// [L3611; R432]. A baby takes `FEED_GROWTH` ticks off its childhood.
  /// An adult that is not on cooldown enters Love mode for `LOVE_TICKS`.
  /// Returns false, and the food is kept, when nothing happens.
  ///
  /// APPROX: an animal already in love keeps its timer, and the food is
  /// kept, since the spec gives no rule for a second feeding. A baby takes
  /// the same foods as its parents, since the spec gives one list per kind.
  pub(crate) fn feed(&mut self, food: ItemKind, foods: &[ItemKind]) -> bool {
    if !foods.contains(&food) {
      return false;
    }
    if self.is_baby() {
      self.growth = (self.growth + FEED_GROWTH).min(0);
      return true;
    }
    if self.in_love() || self.breed_cooldown > 0 {
      return false;
    }
    self.love_ticks = LOVE_TICKS;
    true
  }

  /// Makes this mob a newborn baby with the full childhood [L3611].
  pub(crate) fn make_baby(&mut self) {
    self.growth = -BABY_TICKS;
  }

  /// Ends Love mode and starts the cooldown of a parent once a baby is
  /// born [L3611; R432].
  pub(crate) fn mate(&mut self) {
    self.love_ticks = 0;
    self.breed_cooldown = BREED_COOLDOWN;
  }

  /// Runs the breeding timers for one tick: Love mode, the cooldown, and
  /// a baby's growth up to adulthood [L3611; R432].
  fn tick_breeding(&mut self) {
    self.love_ticks = (self.love_ticks - 1).max(0);
    self.breed_cooldown = (self.breed_cooldown - 1).max(0);
    if self.growth < 0 {
      self.growth += 1;
    }
  }

  /// Tames the mob when the taming roll is 0, which is one use in
  /// `rule.one_in` (Spec 8.5.2; R433). The store draws `roll` from
  /// `0..one_in` and uses the item whatever the roll. A tamed mob has the
  /// rule's health, and a mob that is already tamed is left as it is.
  /// Returns whether the mob is tamed now.
  ///
  /// APPROX: the health is set to the full tamed value, since the spec
  /// gives only the maximum.
  pub(crate) fn try_tame(&mut self, rule: &TameRule, roll: u32) -> bool {
    if roll != 0 {
      return self.tamed;
    }
    self.tamed = true;
    self.max_health = rule.tamed_health;
    self.health = rule.tamed_health;
    true
  }

  /// One attempt to ride an untamed horse (Spec 8.5.2; R433). The temper
  /// rises by `RIDE_TEMPER`, and the horse is tamed when the temper passes
  /// `roll`, a random number below `HORSE_TEMPER_MAX`. Returns false, and
  /// changes nothing, for another mob or a horse that is tamed.
  ///
  /// APPROX: the rise per attempt is ours, and the spec's riding seat and
  /// movement are a gap (Spec 8.5.4).
  pub(crate) fn ride_attempt(&mut self, roll: u32) -> bool {
    if self.kind != MobKind::Horse || self.tamed {
      return false;
    }
    self.temper = (self.temper + RIDE_TEMPER).min(HORSE_TEMPER_MAX);
    if self.temper > roll as i32 {
      self.tamed = true;
    }
    true
  }

  /// Puts a saddle on a horse that has none (Spec 8.5.4; R433). Returns
  /// false for another mob or a horse that is saddled already.
  ///
  /// APPROX: the spec gives no taming requirement for a saddle, so any
  /// horse takes one.
  pub(crate) fn saddle(&mut self) -> bool {
    if self.kind != MobKind::Horse || self.saddled {
      return false;
    }
    self.saddled = true;
    true
  }

  /// Feeds a horse `food` from the horse table (Spec 8.5.3; R433): it
  /// restores health and adds temper, up to the maximum. Returns false,
  /// and changes nothing, for another mob or a food the table lacks.
  pub(crate) fn feed_horse(&mut self, food: ItemKind) -> bool {
    if self.kind != MobKind::Horse {
      return false;
    }
    let Some(effect) = horse_food(food) else {
      return false;
    };
    self.health = (self.health + effect.heal).min(self.max_health);
    self.temper = (self.temper + effect.temper).min(HORSE_TEMPER_MAX);
    true
  }

  /// The arrow a skeleton loosed this tick, as (start, velocity).
  ///
  /// The store shoots it with `EntityStore::shoot_arrow`, owned by the
  /// mob. Call this once after each `tick`.
  pub fn take_arrow(&mut self) -> Option<(Vec3, Vec3)> {
    self.arrow.take()
  }

  /// Whether a chicken laid an egg this tick.
  ///
  /// The store drops the egg item where the chicken stands.
  pub fn take_egg(&mut self) -> bool {
    let laid = self.egg;
    self.egg = false;
    laid
  }

  /// The damage the mob took on its own this tick.
  ///
  /// Covers fall damage, burning, and magic. The store passes each entry
  /// to `hurt`, so a death from it is treated as any other kill.
  pub fn take_harm(&mut self) -> Vec<(DamageType, f32)> {
    std::mem::take(&mut self.harm)
  }

  /// Whether a leader zombie calls reinforcements for one hit (R41).
  ///
  /// Only a leader rolls. A non-leader never calls.
  pub fn rolls_reinforcement(&self, rng: &mut Rng) -> bool {
    self.leader && rng.chance(REINFORCE_CHANCE)
  }

  /// Runs one tick of the mob's timers, AI, physics, and self harm.
  ///
  /// `id` is the mob's entity id and `body` its physics body. The
  /// result holds the events for the store to route, which is one
  /// `Exploded` when a creeper detonates. A detonated creeper dies
  /// without a loot roll, since only a `hurt` kill rolls loot (APPROX:
  /// the spec does not say whether a detonation drops anything).
  ///
  /// # Panics
  ///
  /// When the mob's position lies in an unloaded chunk, which the
  /// ticking set rules out (R57), or a roster row breaks its kind's
  /// attack rule.
  pub fn tick(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Vec<EntityEvent> {
    let content = ctx.world.content();
    let def = content.mob(self.kind);
    if self.health <= 0.0 {
      self.death_ticks = self.death_ticks.saturating_add(1);
      return Vec::new();
    }
    self.damage_window.tick();
    self.last_player_hit = (self.last_player_hit - 1).max(0);
    self.attack_cooldown = (self.attack_cooldown - 1).max(0);
    self.tick_effects(def.undead);
    self.tick_fire(body, ctx.world, def.burns_in_daylight);
    if gap(body, ctx).length() <= IDLE_RANGE {
      self.idle_ticks = 0;
    } else {
      self.idle_ticks = self.idle_ticks.saturating_add(1);
    }
    self.tick_breeding();
    if self.kind == MobKind::Chicken {
      self.egg_timer -= 1;
      if self.egg_timer <= 0 {
        self.egg = true;
        self.egg_timer = ctx.rng.range_i32(EGG_MIN, EGG_MAX);
      }
    }
    let mut events = Vec::new();
    // R386: a living mob makes its ambient voice when its timer is due.
    if self.ambient.tick() {
      events.push(EntityEvent::MobAmbient {
        kind: self.kind,
        pos: body.pos,
      });
    }
    let (input, speed) = if def.category.is_friendly() {
      if self.tamed {
        self.follow(body, ctx, def.movement_speed)
      } else {
        self.roam(body, ctx.rng, def.movement_speed)
      }
    } else {
      self.hostile(id, body, ctx, def, &mut events)
    };
    if self.health <= 0.0 {
      return events;
    }
    let outcome = body.travel(ctx.world, input, speed, false);
    if let Some(distance) = outcome.landed {
      if !def.fall_immune {
        self.land(distance, outcome.landed_on, content);
      }
    }
    events
  }

  /// Applies a hit of `amount` from `src` and reports the outcome.
  ///
  /// The window, natural armor (L2556), and Resistance apply first. A
  /// hit that lands on a passive animal makes it run when the damage
  /// kind is one of those in L4643, and a hit by the player makes a
  /// hostile mob hunt that player. When the outcome says `killed`, the
  /// caller builds a `KillContext` and asks for the loot and experience.
  /// A dead mob takes nothing and returns None.
  ///
  /// # Panics
  ///
  /// When `amount` is NaN, through `DamageWindow::admit`.
  pub fn hurt(
    &mut self,
    src: &DamageSource,
    amount: f32,
    content: &Content,
  ) -> Option<HurtOutcome> {
    if self.health <= 0.0 {
      return None;
    }
    let def = content.mob(self.kind);
    let bypass = src.kind.bypasses_invulnerability();
    let admitted = self.damage_window.admit(amount, bypass)?;
    let mut dealt = if src.kind.ignores_armor() {
      admitted
    } else {
      armored(admitted, def.armor)
    };
    if !src.kind.bypasses_effects() {
      dealt *= self.effects.resistance_factor();
    }
    dealt = dealt.max(0.0);
    self.health -= dealt;
    if dealt > 0.0 {
      self.react(src, def);
      if src.attacker_is_player {
        self.last_player_hit = PLAYER_CREDIT_TICKS;
      }
    }
    let killed = self.health <= 0.0;
    if killed {
      self.health = 0.0;
    }
    Some(HurtOutcome {
      dealt,
      blocked: false,
      killed,
    })
  }

  /// The loot of a kill, rolled per entry (Spec 8.6.1, 8.6.2).
  ///
  /// An entry marked player-only needs `kill.by_player`. A burning mob
  /// drops the cooked form of an entry that is flagged for it. Counts
  /// below 1 drop nothing (R73). Looting adds nothing, since enchanting
  /// is out of v1 (R6).
  ///
  /// # Panics
  ///
  /// When a sheep's wool entry runs on a mob without a wool colour, or
  /// a flagged food has no cooked form (L3670).
  pub(crate) fn loot(
    &self,
    kill: KillContext,
    content: &Content,
    rng: &mut Rng,
  ) -> Vec<ItemStack> {
    let def = content.mob(self.kind);
    let mut stacks = Vec::new();
    for entry in def.loot {
      if entry.player_kill_only && !kill.by_player {
        continue;
      }
      if entry.condition == LootCondition::NotSheared && self.sheared {
        continue;
      }
      if !rng.chance(f64::from(entry.chance)) {
        continue;
      }
      let count = rng.range_i32(i32::from(entry.min), i32::from(entry.max));
      if count < 1 {
        continue;
      }
      let kind = match entry.item {
        LootItem::Item(kind) => kind,
        LootItem::OwnWoolColor => {
          let colour = self.wool.expect("a sheep has a wool colour");
          ItemKind::Block(BlockKind::Wool(colour))
        }
      };
      let count = count as u8;
      let stack = if entry.cooks_when_burning && kill.on_fire {
        let raw = content.items.id(kind);
        let cooked = content
          .cooked(raw)
          .expect("a burning drop has a cooked form (L3670)");
        ItemStack::new(cooked, count, content)
      } else {
        ItemStack::of(kind, count, content)
      };
      stacks.push(stack);
    }
    stacks
  }

  /// The experience a kill drops (Spec 8.6.3).
  ///
  /// Only a kill credited to a player drops experience (L3734). A
  /// `Between` reward is rolled inclusively.
  ///
  /// # Panics
  ///
  /// When a reward value does not fit in an `i32`.
  pub(crate) fn experience(
    &self,
    kill: KillContext,
    content: &Content,
    rng: &mut Rng,
  ) -> u32 {
    if !kill.by_player {
      return 0;
    }
    match content.mob(self.kind).xp {
      XpReward::None => 0,
      XpReward::Fixed(points) => points,
      XpReward::Between(low, high) => {
        let lo = i32::try_from(low).expect("xp reward fits i32");
        let hi = i32::try_from(high).expect("xp reward fits i32");
        rng.range_i32(lo, hi) as u32
      }
    }
  }

  /// Ticks the mob's status effects and queues their damage.
  fn tick_effects(&mut self, undead: bool) {
    let pulse = self.effects.tick(undead);
    self.health = (self.health + pulse.heal).min(self.max_health);
    if pulse.magic_damage > 0.0 {
      self.harm.push((DamageType::Magic, pulse.magic_damage));
    }
  }

  /// Sets or clears the burn counter and queues the burning damage.
  ///
  /// Rain and water clear burning. A burning-daylight mob ignites under
  /// open sky while the monsters-burn condition holds (L208, L2056).
  fn tick_fire(&mut self, body: &mut Body, world: &World, burns: bool) {
    let pos = BlockPos::containing(body.pos);
    if body.in_water || world.is_raining_at(pos) {
      body.fire_ticks = 0;
    } else if body.fire_ticks <= 0
      && burns
      && world.clock.monsters_burn()
      && world.can_see_sky(pos)
    {
      body.fire_ticks = BURN_TICKS;
    }
    if body.fire_ticks > 0 {
      if body.fire_ticks % BURN_PERIOD == 0 {
        self.harm.push((DamageType::OnFire, FIRE_DAMAGE));
      }
      body.fire_ticks -= 1;
    }
  }

  /// Queues the fall damage of a landing (L1939).
  ///
  /// The caller skips fall-immune kinds (L4583).
  fn land(
    &mut self,
    distance: f64,
    on: Option<BlockStateId>,
    content: &Content,
  ) {
    let factor = match on {
      Some(state) => {
        let block = content.blocks.block_of(state);
        content.blocks.def(block).fall_damage_factor
      }
      None => DEFAULT_FALL_FACTOR,
    };
    let points = fall_points(distance, factor);
    if points > 0.0 {
      self.harm.push((DamageType::Fall, points));
    }
  }

  /// Makes a hit change the mob's goal (Spec 4.643, 8.3.3).
  fn react(&mut self, src: &DamageSource, def: &MobDef) {
    if def.category.is_friendly() {
      if panics_on(src.kind) {
        self.brain = MobBrain::Panic { ticks: PANIC_TICKS };
        self.threat = src.position;
      }
    } else if src.attacker_is_player {
      self.brain = MobBrain::Hunt {
        target: EntityId::PLAYER,
      };
    }
  }

  /// The goal step of a creature that is not hunting (Spec 8.3.1).
  ///
  /// Idles, wanders, or runs. Returns the input and speed of the walk.
  fn roam(
    &mut self,
    body: &mut Body,
    rng: &mut Rng,
    speed: f64,
  ) -> (Vec3, f64) {
    match self.brain {
      MobBrain::Idle { cooldown } if cooldown > 0 => {
        self.brain = MobBrain::Idle {
          cooldown: cooldown - 1,
        };
        stand()
      }
      MobBrain::Idle { .. } => {
        self.brain = MobBrain::wander(body.pos, rng);
        stand()
      }
      MobBrain::Wander { goal, ticks } => {
        let dx = goal.x - body.pos.x;
        let dz = goal.z - body.pos.z;
        if ticks == 0 || Vec3::new(dx, 0.0, dz).length() < WANDER_ARRIVE {
          self.brain = MobBrain::idle(rng);
          stand()
        } else {
          self.brain = MobBrain::Wander {
            goal,
            ticks: ticks - 1,
          };
          walk(body, dx, dz, speed)
        }
      }
      MobBrain::Panic { ticks } => {
        if ticks == 0 {
          self.brain = MobBrain::idle(rng);
          return stand();
        }
        self.brain = MobBrain::Panic { ticks: ticks - 1 };
        let (dx, dz) = match self.threat {
          Some(from) => (body.pos.x - from.x, body.pos.z - from.z),
          None => (rng.next_f64() * 2.0 - 1.0, rng.next_f64() * 2.0 - 1.0),
        };
        walk(body, dx, dz, speed * PANIC_SPEED)
      }
      MobBrain::Hunt { .. } | MobBrain::Retreat { .. } => {
        unreachable!("combat goals are resolved before roaming")
      }
    }
  }

  /// The goal step of a tamed animal: it walks toward the player, its
  /// owner, and stands once within `OWNER_STOP` blocks (R433).
  fn follow(
    &self,
    body: &mut Body,
    ctx: &MobTickContext<'_>,
    speed: f64,
  ) -> (Vec3, f64) {
    let to = gap(body, ctx);
    if Vec3::new(to.x, 0.0, to.z).length() <= OWNER_STOP {
      return stand();
    }
    walk(body, to.x, to.z, speed)
  }

  /// The goal step of a hostile mob, which may hunt the player.
  fn hostile(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    events: &mut Vec<EntityEvent>,
  ) -> (Vec3, f64) {
    let dist = gap(body, ctx).length();
    if !self.notices(body, ctx, def, dist) {
      self.swell = 0;
      if matches!(
        self.brain,
        MobBrain::Hunt { .. } | MobBrain::Retreat { .. }
      ) {
        self.brain = MobBrain::idle(ctx.rng);
      }
      return self.roam(body, ctx.rng, def.movement_speed);
    }
    if let MobBrain::Retreat { from, ticks } = self.brain {
      if ticks > 0 {
        self.brain = MobBrain::Retreat {
          from,
          ticks: ticks - 1,
        };
        let away = body.pos - from;
        return walk(body, away.x, away.z, def.movement_speed);
      }
    }
    self.brain = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    self.hunt(id, body, ctx, def, events)
  }

  /// Whether the player is a target this tick (L343, L3536).
  ///
  /// A creative or spectator player, or a dead one, is never a target,
  /// and a spider keeps neutral in bright light (R103).
  fn notices(
    &self,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
    dist: f64,
  ) -> bool {
    let player = &*ctx.player;
    if player.dead || player.abilities.invulnerable {
      return false;
    }
    if dist > def.follow_range {
      return false;
    }
    if self.kind == MobKind::Spider {
      let pos = BlockPos::containing(body.pos);
      let light = ctx
        .world
        .brightness(pos)
        .expect("a mob stands in a loaded chunk");
      if light >= SPIDER_NEUTRAL_LIGHT {
        return false;
      }
    }
    true
  }

  /// One tick of the hunt, by kind (Spec 8.3.3, 8.3.5).
  fn hunt(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    events: &mut Vec<EntityEvent>,
  ) -> (Vec3, f64) {
    let to = gap(body, ctx);
    match self.kind {
      MobKind::Zombie | MobKind::Spider => {
        self.melee(id, body, ctx, def, to)
      }
      MobKind::Skeleton => self.shoot_or_hold(body, ctx, def, to),
      MobKind::Creeper => self.swell_toward(id, body, ctx, def, to, events),
      // Friendly mobs roam or follow in `tick` and never reach `hunt`, so
      // these arms stand. A Villager (R430) and the Wolf, Cat, and Horse
      // (R433) are friendly Creatures.
      MobKind::Pig
      | MobKind::Cow
      | MobKind::Sheep
      | MobKind::Chicken
      | MobKind::Villager
      | MobKind::Wolf
      | MobKind::Cat
      | MobKind::Horse => stand(),
    }
  }

  /// Walks at the player and strikes when within reach (Spec 8.3.3).
  fn melee(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    to: Vec3,
  ) -> (Vec3, f64) {
    let MobAttack::Melee { damage } = def.attack else {
      panic!("{:?} has no melee attack in the roster", self.kind);
    };
    let in_reach = to.length() <= MELEE_REACH;
    let motion = if in_reach {
      face(body, to.x, to.z);
      stand()
    } else {
      if self.kind == MobKind::Spider && body.horizontal_collision {
        body.velocity.y = CLIMB_SPEED;
      }
      walk(body, to.x, to.z, def.movement_speed)
    };
    if in_reach && self.attack_cooldown == 0 {
      let src = DamageSource::new(DamageType::MobAttack)
        .by(id, false)
        .at(body.pos);
      ctx.player.hurt(&src, damage, ctx.world, ctx.rng);
      self.attack_cooldown = MELEE_COOLDOWN;
    }
    motion
  }

  /// Holds range, strafes, and shoots an arrow (Spec 8.3.5).
  ///
  /// A skeleton closer than `BACKOFF_RANGE` retreats instead. The shot
  /// interval is 40 ticks, or 20 on Hard (L3531).
  fn shoot_or_hold(
    &mut self,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    to: Vec3,
  ) -> (Vec3, f64) {
    let dist = to.length();
    if dist < BACKOFF_RANGE {
      self.brain = MobBrain::Retreat {
        from: ctx.player.body.pos,
        ticks: RETREAT_TICKS,
      };
      return walk(body, -to.x, -to.z, def.movement_speed);
    }
    let motion = if dist > HOLD_RANGE {
      walk(body, to.x, to.z, def.movement_speed)
    } else {
      if ctx.rng.chance(STRAFE_FLIP) {
        self.strafe_left = !self.strafe_left;
      }
      face(body, to.x, to.z);
      let side = if self.strafe_left { -1.0 } else { 1.0 };
      (Vec3::new(side, 0.0, 0.0), def.movement_speed)
    };
    if self.attack_cooldown == 0 {
      let hard = matches!(ctx.world.difficulty, Difficulty::Hard);
      self.attack_cooldown = if hard {
        HARD_SHOT_INTERVAL
      } else {
        SHOT_INTERVAL
      };
      let eye = body.pos + Vec3::new(0.0, def.eye_height, 0.0);
      let aim = ctx.player.eye_pos() - eye;
      if aim.length_sq() > 0.0 {
        self.arrow = Some((eye, aim.normalized() * ARROW_SPEED));
      }
    }
    motion
  }

  /// Swells within 3 blocks and detonates at the fuse (L3576, L3535).
  fn swell_toward(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    to: Vec3,
    events: &mut Vec<EntityEvent>,
  ) -> (Vec3, f64) {
    let MobAttack::Explode { fuse, .. } = def.attack else {
      panic!("{:?} has no explosion in the roster", self.kind);
    };
    let dist = to.length();
    if dist <= SWELL_RANGE {
      self.swell = self.swell.saturating_add(1);
      face(body, to.x, to.z);
      if self.swell >= fuse {
        self.detonate(id, body, ctx, def, events);
      }
      return stand();
    }
    if dist > CANCEL_RANGE {
      self.swell = 0;
    }
    walk(body, to.x, to.z, def.movement_speed)
  }

  /// Emits the blast of a detonating creeper and ends the creeper.
  ///
  /// The power is doubled when charged (L3535). Blocks break only when
  /// `mob_griefing` is on, and decay when `mob_explosion_decay` is on.
  fn detonate(
    &mut self,
    id: EntityId,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
    events: &mut Vec<EntityEvent>,
  ) {
    let MobAttack::Explode { power, .. } = def.attack else {
      panic!("{:?} has no explosion in the roster", self.kind);
    };
    let radius = if self.charged { power * 2.0 } else { power };
    let center = body.pos + Vec3::new(0.0, def.height * 0.5, 0.0);
    let rules = &ctx.world.rules;
    let griefing = matches!(
      rules.get(GameRuleKey::MobGriefing),
      GameRuleValue::Bool(true)
    );
    let decay = matches!(
      rules.get(GameRuleKey::MobExplosionDecay),
      GameRuleValue::Bool(true)
    );
    let interaction = match (griefing, decay) {
      (false, _) => ExplosionInteraction::Keep,
      (true, false) => ExplosionInteraction::Destroy,
      (true, true) => ExplosionInteraction::DestroyWithDecay,
    };
    let source = DamageSource::new(DamageType::Explosion)
      .by(id, false)
      .at(center);
    events.push(EntityEvent::Exploded(Explosion {
      center,
      radius,
      fire: false,
      interaction,
      source,
    }));
    self.health = 0.0;
    self.death_ticks = DEATH_TICKS;
  }
}

/// Stands still: no walk, no input.
fn stand() -> (Vec3, f64) {
  (Vec3::ZERO, 0.0)
}

/// Turns to face (`dx`, `dz`) and walks forward at `speed`.
fn walk(body: &mut Body, dx: f64, dz: f64, speed: f64) -> (Vec3, f64) {
  face(body, dx, dz);
  (Vec3::new(0.0, 0.0, 1.0), speed)
}

/// Turns the body to face (`dx`, `dz`), keeping the yaw when that
/// direction is empty. Yaw 0 faces +Z (architecture 4.4).
fn face(body: &mut Body, dx: f64, dz: f64) {
  if dx * dx + dz * dz > 0.0 {
    body.prev_yaw = body.yaw;
    body.yaw = (-dx).atan2(dz).to_degrees() as f32;
  }
}

/// The vector from the mob to the player's feet.
fn gap(body: &Body, ctx: &MobTickContext<'_>) -> Vec3 {
  ctx.player.body.pos - body.pos
}

/// Damage left after natural armor (L2556, toughness 0 for mobs).
fn armored(amount: f32, armor: f32) -> f32 {
  let effective = (armor - amount / DIVISOR_BASE)
    .max(armor * EFFECTIVE_FLOOR)
    .min(EFFECTIVE_CAP);
  amount * (1.0 - effective / ARMOR_SCALE)
}

/// Fall damage of a landing: the excess over the safe distance, rounded
/// up, scaled by the landing factor (L1939).
fn fall_points(distance: f64, factor: f32) -> f32 {
  let excess = distance - SAFE_FALL;
  if excess <= 0.0 {
    0.0
  } else {
    excess.ceil() as f32 * factor
  }
}

/// Writes the active effects of a mob, one instance at a time.
fn encode_effects(effects: &ActiveEffects, w: &mut BinWriter) {
  let all = effects.all();
  let count = u32::try_from(all.len()).expect("effect count fits u32");
  w.u32(count);
  for instance in all {
    encode_effect(instance, w);
  }
}

/// Writes one effect instance, including a hidden one behind it.
fn encode_effect(instance: &EffectInstance, w: &mut BinWriter) {
  w.u8(encode_index(&StatusEffect::ALL, &instance.effect));
  w.u8(instance.amplifier);
  match instance.duration {
    Some(ticks) => {
      w.bool(true);
      w.u32(ticks);
    }
    None => w.bool(false),
  }
  w.bool(instance.ambient);
  w.bool(instance.show_particles);
  w.bool(instance.show_icon);
  match &instance.hidden {
    Some(hidden) => {
      w.bool(true);
      encode_effect(hidden, w);
    }
    None => w.bool(false),
  }
  w.u32(instance.elapsed);
}

/// Reads a mob's active effects.
///
/// # Errors
///
/// `CodecError` for truncated data, an unknown effect, or an effect that
/// does not start on its own (two instances of one effect).
fn decode_effects(
  r: &mut BinReader<'_>,
) -> Result<ActiveEffects, CodecError> {
  let mut effects = ActiveEffects::new();
  let count = r.u32()?;
  for _ in 0..count {
    let instance = decode_effect(r)?;
    if !effects.add(instance) {
      return Err(CodecError::InvalidValue {
        what: "active effect",
        value: u64::from(count),
      });
    }
  }
  Ok(effects)
}

/// Reads one effect instance, including a hidden one behind it.
/// The Regeneration a villager gets when it levels up: 200 ticks, which is
/// 10 seconds (L3126).
fn villager_regeneration() -> EffectInstance {
  EffectInstance {
    effect: StatusEffect::Regeneration,
    amplifier: 0,
    duration: Some(200),
    ambient: false,
    show_particles: true,
    show_icon: true,
    hidden: None,
    elapsed: 0,
  }
}

fn decode_effect(
  r: &mut BinReader<'_>,
) -> Result<EffectInstance, CodecError> {
  let effect = decode_index(&StatusEffect::ALL, r.u8()?)?;
  let amplifier = r.u8()?;
  let duration = if r.bool()? { Some(r.u32()?) } else { None };
  let ambient = r.bool()?;
  let show_particles = r.bool()?;
  let show_icon = r.bool()?;
  let hidden = if r.bool()? {
    Some(Box::new(decode_effect(r)?))
  } else {
    None
  };
  let elapsed = r.u32()?;
  Ok(EffectInstance {
    effect,
    amplifier,
    duration,
    ambient,
    show_particles,
    show_icon,
    hidden,
    elapsed,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::FoodKind;
  use haiku_content::{Profession, StatusEffect as Effect};
  use haiku_items::{PlayerInventory, TradeList};
  use haiku_player::{BodyParams, GameMode, Player};

  fn sample(kind: MobKind, seed: u64) -> Mob {
    let mut rng = Rng::new(seed);
    Mob::new(kind, Content::get(), &mut rng)
  }

  fn kill(by_player: bool, on_fire: bool) -> KillContext {
    KillContext { by_player, on_fire }
  }

  #[test]
  fn armor_follows_the_spec_formula() {
    assert_eq!(armored(4.0, 0.0), 4.0);
    assert!((armored(4.0, 20.0) - 1.12).abs() < 1e-5);
    assert!((armored(4.0, 2.0) - 3.936).abs() < 1e-5);
  }

  #[test]
  fn falls_are_free_within_the_safe_distance() {
    assert_eq!(fall_points(3.0, 1.0), 0.0);
    assert_eq!(fall_points(3.5, 1.0), 1.0);
    assert!((fall_points(5.5, 0.2) - 0.6).abs() < 1e-6);
  }

  #[test]
  fn a_leader_zombie_has_one_and_a_half_health() {
    let found = (0..500)
      .map(|seed| sample(MobKind::Zombie, seed))
      .find(|m| m.leader);
    let leader = found.expect("a leader in 500 zombies (R41)");
    assert_eq!(leader.max_health(), 30.0);
  }

  #[test]
  fn sheep_roll_a_wool_colour_and_others_do_not() {
    assert!(sample(MobKind::Sheep, 1).wool.is_some());
    assert!(sample(MobKind::Pig, 1).wool.is_none());
  }

  #[test]
  fn experience_needs_a_player_kill() {
    let mut rng = Rng::new(9);
    let zombie = sample(MobKind::Zombie, 9);
    let content = Content::get();
    assert_eq!(zombie.experience(kill(true, false), content, &mut rng), 5);
    assert_eq!(zombie.experience(kill(false, false), content, &mut rng), 0);
  }

  #[test]
  fn animal_experience_stays_between_one_and_three() {
    let mut rng = Rng::new(4);
    let pig = sample(MobKind::Pig, 4);
    for _ in 0..100 {
      let xp = pig.experience(kill(true, false), Content::get(), &mut rng);
      assert!((1..=3).contains(&xp));
    }
  }

  #[test]
  fn spider_eyes_drop_only_for_a_player() {
    let content = Content::get();
    let eye = content.items.id(ItemKind::Food(FoodKind::SpiderEye));
    let spider = sample(MobKind::Spider, 2);
    for seed in 0..100 {
      let mut rng = Rng::new(seed);
      let loot = spider.loot(kill(false, false), content, &mut rng);
      assert!(loot.iter().all(|s| s.item != eye));
    }
  }

  #[test]
  fn a_burning_pig_drops_cooked_pork() {
    let content = Content::get();
    let raw = content.items.id(ItemKind::Food(FoodKind::Porkchop));
    let cooked = content.cooked(raw).expect("porkchop cooks (L3670)");
    let pig = sample(MobKind::Pig, 5);
    let mut rng = Rng::new(5);
    let loot = pig.loot(kill(false, true), content, &mut rng);
    assert_eq!(loot.len(), 1);
    assert_eq!(loot[0].item, cooked);
    assert!((1..=3).contains(&loot[0].count));
  }

  #[test]
  fn a_fatal_hit_reports_the_kill_and_clamps_health() {
    let content = Content::get();
    let mut zombie = sample(MobKind::Zombie, 6);
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let out = zombie
      .hurt(&src, 1000.0, content)
      .expect("a full hit is admitted");
    assert!(out.killed);
    assert_eq!(zombie.health, 0.0);
    assert!(zombie.hurt(&src, 1.0, content).is_none());
  }

  #[test]
  fn an_animal_runs_when_struck() {
    let content = Content::get();
    let mut pig = sample(MobKind::Pig, 7);
    let src =
      DamageSource::new(DamageType::MobAttack).by(EntityId(3), false);
    pig.hurt(&src, 1.0, content);
    assert!(matches!(pig.brain, MobBrain::Panic { .. }));
  }

  /// A physics body for `kind` at `feet`, with the roster sizes and
  /// the spec step height 0.6 and gravity 0.08 (L3313).
  fn body_of(kind: MobKind, feet: Vec3, content: &Content) -> Body {
    let def = content.mob(kind);
    let params = BodyParams {
      width: def.width,
      height: def.height,
      eye_height: def.eye_height,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: def.fall_immune,
      fire_immune: false,
    };
    Body::new(feet, params)
  }

  #[test]
  fn a_creeper_detonates_on_the_thirtieth_tick_in_range() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(2.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(2);
    let mut creeper = sample(MobKind::Creeper, 2);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(MobKind::Creeper, feet, content);
    let mut ticks = 0;
    let mut blasts = 0;
    while blasts == 0 && ticks < 60 {
      ticks += 1;
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        rng: &mut rng,
      };
      for event in creeper.tick(EntityId(1), &mut body, &mut ctx) {
        if matches!(event, EntityEvent::Exploded(_)) {
          blasts += 1;
        }
      }
    }
    assert_eq!(blasts, 1);
    assert_eq!(ticks, 30);
    assert!(creeper.is_removable());
    assert!(creeper.take_harm().is_empty());
  }

  #[test]
  fn a_zombie_in_reach_strikes_the_player() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let before = player.health;
    let mut rng = Rng::new(3);
    let mut zombie = sample(MobKind::Zombie, 3);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(MobKind::Zombie, feet, content);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      rng: &mut rng,
    };
    zombie.tick(EntityId(1), &mut body, &mut ctx);
    assert!(player.health < before);
  }

  #[test]
  fn a_hostile_mob_hunts_the_player_who_hits_it() {
    let content = Content::get();
    let mut zombie = sample(MobKind::Zombie, 8);
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    zombie.hurt(&src, 1.0, content);
    assert_eq!(
      zombie.brain,
      MobBrain::Hunt {
        target: EntityId::PLAYER
      }
    );
  }

  #[test]
  fn r431_a_new_villager_has_no_trades_yet() {
    let villager = sample(MobKind::Villager, 4);
    assert_eq!(villager.trades, None);
  }

  #[test]
  fn r431_writing_trades_back_keeps_them_on_the_villager() {
    let mut villager = sample(MobKind::Villager, 4);
    let list = TradeList::new(Profession::Armorer, &mut Rng::new(2));
    villager.set_trades(list.clone());
    assert_eq!(villager.trades, Some(list));
    assert!(villager.effects.get(Effect::Regeneration).is_none());
  }

  #[test]
  fn r431_a_level_gained_gives_regeneration_for_200_ticks() {
    // [L3126] Ten redstone trades (1 experience each) reach level 2, and
    // the level gives Regeneration for 200 ticks.
    let c = Content::get();
    let mut list = TradeList::new(Profession::Cleric, &mut Rng::new(2));
    let redstone = list
      .offers()
      .iter()
      .position(|o| o.trade().gives.0 == ItemKind::Redstone)
      .expect("the Cleric's first pool holds redstone");
    let mut inv = PlayerInventory::new();
    let emeralds = ItemStack::of(ItemKind::Emerald, 10, c);
    assert!(inv.insert(emeralds, c).is_none());
    for _ in 0..10 {
      list
        .trade(redstone, &mut inv, c, &mut Rng::new(1))
        .expect("each trade has its emerald");
    }
    assert_eq!(list.level(), 2);
    let mut villager = sample(MobKind::Villager, 4);
    villager.set_trades(list);
    let regen = villager.effects.get(Effect::Regeneration);
    assert_eq!(regen.and_then(|e| e.duration), Some(200));
  }

  #[test]
  fn r432_the_right_food_puts_a_cow_in_love() {
    // [L3611] An adult cow fed wheat enters Love mode for 600 ticks.
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 1);
    assert!(cow.feed(ItemKind::Wheat, foods));
    assert!(cow.in_love());
    assert_eq!(cow.love_ticks, 600);
  }

  #[test]
  fn r432_the_wrong_food_does_nothing() {
    // [L3618] A pig takes carrot, potato, and beetroot, not wheat.
    let foods = Content::get().mob(MobKind::Pig).breed_foods;
    let mut pig = sample(MobKind::Pig, 2);
    assert!(!pig.feed(ItemKind::Wheat, foods));
    assert!(!pig.in_love());
    assert_eq!(pig.love_ticks, 0);
    let carrot = ItemKind::Food(FoodKind::Carrot);
    assert!(pig.feed(carrot, foods));
    assert!(pig.in_love());
  }

  #[test]
  fn r432_an_animal_in_love_or_on_cooldown_keeps_its_food() {
    // APPROX: a second feeding in love is refused (the spec gives no rule).
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 3);
    assert!(cow.feed(ItemKind::Wheat, foods));
    assert!(!cow.feed(ItemKind::Wheat, foods), "already in love");
    assert_eq!(cow.love_ticks, 600);
    cow.mate();
    assert!(!cow.feed(ItemKind::Wheat, foods), "on cooldown");
    assert!(!cow.in_love());
  }

  #[test]
  fn r432_love_lasts_600_ticks() {
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 4);
    assert!(cow.feed(ItemKind::Wheat, foods));
    for _ in 0..599 {
      cow.tick_breeding();
    }
    assert!(cow.in_love(), "599 ticks in");
    cow.tick_breeding();
    assert!(!cow.in_love(), "600 ticks in");
  }

  #[test]
  fn r432_a_parent_waits_6000_ticks_after_breeding() {
    // [L3611] Both parents wait 6,000 ticks before they breed again.
    let mut cow = sample(MobKind::Cow, 5);
    cow.mate();
    assert_eq!(cow.breed_cooldown, 6000);
    for _ in 0..5999 {
      cow.tick_breeding();
    }
    assert_eq!(cow.breed_cooldown, 1);
    cow.tick_breeding();
    assert_eq!(cow.breed_cooldown, 0);
  }

  #[test]
  fn r432_a_baby_grows_up_after_24000_ticks() {
    // [L3611] A baby starts at minus 24,000 ticks and grows up at 0.
    let mut baby = sample(MobKind::Cow, 6);
    baby.make_baby();
    assert!(baby.is_baby());
    for _ in 0..23_999 {
      baby.tick_breeding();
    }
    assert!(baby.is_baby(), "one tick short of adulthood");
    baby.tick_breeding();
    assert!(!baby.is_baby());
    assert_eq!(baby.growth, 0);
  }

  #[test]
  fn r432_feeding_a_baby_shortens_its_childhood() {
    // APPROX: a feeding takes 2,400 ticks off the childhood.
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut baby = sample(MobKind::Cow, 7);
    baby.make_baby();
    assert!(baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, -21_600);
    assert!(!baby.in_love(), "a baby does not enter love");
    baby.growth = -100;
    assert!(baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, 0, "a feeding never passes adulthood");
    assert!(!baby.is_baby());
  }

  #[test]
  fn r432_the_wrong_food_does_not_feed_a_baby() {
    let foods = Content::get().mob(MobKind::Pig).breed_foods;
    let mut baby = sample(MobKind::Pig, 8);
    baby.make_baby();
    assert!(!baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, -24_000);
  }

  #[test]
  fn r433_a_wolf_tamed_on_a_zero_roll_has_forty_health() {
    // [L3642] A bone tames a wolf on a roll of 0, one use in three, and a
    // tamed wolf has 40 health.
    let rule = Content::get().mob(MobKind::Wolf).tame.expect("a rule");
    let mut wolf = sample(MobKind::Wolf, 1);
    assert!(wolf.try_tame(&rule, 0));
    assert!(wolf.tamed);
    assert_eq!(wolf.max_health(), 40.0);
    assert_eq!(wolf.health, 40.0);
  }

  #[test]
  fn r433_a_wolf_stays_wild_on_the_other_rolls() {
    // [L3642] Rolls 1 and 2 of the three fail, so the wolf stays wild.
    let rule = Content::get().mob(MobKind::Wolf).tame.expect("a rule");
    assert_eq!(rule.one_in, 3, "one use in three");
    let mut wolf = sample(MobKind::Wolf, 1);
    assert!(!wolf.try_tame(&rule, 1));
    assert!(!wolf.try_tame(&rule, 2));
    assert!(!wolf.tamed);
    assert_eq!(wolf.max_health(), 8.0, "the wild wolf (L3491)");
  }

  #[test]
  fn r433_a_cat_is_tamed_by_its_first_raw_fish() {
    // [L3643] Raw fish tames a cat. No chance is given, so a roll of 0 of
    // one in one tames it (APPROX).
    let rule = Content::get().mob(MobKind::Cat).tame.expect("a rule");
    assert_eq!(rule.one_in, 1);
    let mut cat = sample(MobKind::Cat, 2);
    assert!(cat.try_tame(&rule, 0));
    assert!(cat.tamed);
    assert_eq!(cat.max_health(), 10.0);
  }

  #[test]
  fn r433_a_horse_is_tamed_when_its_temper_passes_the_roll() {
    // [L3645] Each ride raises temper, and the horse is tamed when the
    // temper passes a random number below 100. APPROX: 5 per ride.
    let mut horse = sample(MobKind::Horse, 3);
    assert!(horse.ride_attempt(99), "the attempt is made");
    assert_eq!(horse.temper, 5);
    assert!(!horse.tamed, "5 does not pass 99");
    assert!(horse.ride_attempt(4), "the second attempt is made");
    assert_eq!(horse.temper, 10);
    assert!(horse.tamed, "10 passes 4");
    assert!(!horse.ride_attempt(0), "a tamed horse takes no ride");
    assert_eq!(horse.temper, 10);
  }

  #[test]
  fn r433_a_ride_is_not_made_on_another_mob() {
    let mut cow = sample(MobKind::Cow, 4);
    assert!(!cow.ride_attempt(0));
    assert_eq!(cow.temper, 0);
    assert!(!cow.tamed);
  }

  #[test]
  fn r433_temper_stops_at_the_maximum() {
    // [L3645] The maximum temper is 100.
    let mut horse = sample(MobKind::Horse, 5);
    horse.temper = 98;
    assert!(horse.ride_attempt(99), "the attempt is made");
    assert_eq!(horse.temper, HORSE_TEMPER_MAX);
    assert!(horse.tamed, "100 passes 99");
  }

  #[test]
  fn r433_a_saddle_goes_on_a_horse_once() {
    // [L2590] A saddle equips a mount, and a saddled horse takes no
    // second one.
    let mut horse = sample(MobKind::Horse, 6);
    assert!(horse.saddle());
    assert!(horse.saddled);
    assert!(!horse.saddle(), "a saddled horse takes no second saddle");
    let mut cow = sample(MobKind::Cow, 6);
    assert!(!cow.saddle(), "a cow takes no saddle");
  }

  #[test]
  fn r433_horse_food_restores_health_and_adds_temper() {
    // [L3654] Wheat restores 2 health and adds 3 temper.
    let mut horse = sample(MobKind::Horse, 7);
    horse.health = 20.0;
    assert!(horse.feed_horse(ItemKind::Wheat));
    assert_eq!(horse.health, 22.0);
    assert_eq!(horse.temper, 3);
    assert!(
      !horse.feed_horse(ItemKind::Bone),
      "bone is not in the table"
    );
    assert_eq!(horse.temper, 3);
    let mut cow = sample(MobKind::Cow, 7);
    assert!(!cow.feed_horse(ItemKind::Wheat), "only a horse takes it");
  }

  #[test]
  fn r433_a_golden_apple_is_capped_at_full_health() {
    // [L3660] A golden apple restores 10 and adds 10 temper, and the
    // health does not pass the maximum.
    let mut horse = sample(MobKind::Horse, 8);
    horse.health = 50.0;
    assert!(horse.feed_horse(ItemKind::Food(FoodKind::GoldenApple)));
    assert_eq!(horse.health, 53.0);
    assert_eq!(horse.temper, 10);
  }

  #[test]
  fn r433_a_tamed_wolf_walks_toward_its_owner() {
    // [L3642] A tamed wolf has an owner and follows it. APPROX: it walks
    // whenever it is more than 2 blocks from the player.
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(10.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(5);
    let mut wolf = sample(MobKind::Wolf, 5);
    wolf.tamed = true;
    let mut body = body_of(MobKind::Wolf, Vec3::new(0.5, 0.0, 0.5), content);
    let ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      rng: &mut rng,
    };
    let (_, speed) = wolf.follow(&mut body, &ctx, 0.3);
    assert_eq!(speed, 0.3, "ten blocks away, so it walks");
  }

  #[test]
  fn r433_a_tamed_wolf_stands_beside_its_owner() {
    // APPROX: within 2 blocks of the owner, the wolf stands.
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(5);
    let mut wolf = sample(MobKind::Wolf, 5);
    wolf.tamed = true;
    let mut body = body_of(MobKind::Wolf, Vec3::new(0.5, 0.0, 0.5), content);
    let ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      rng: &mut rng,
    };
    let (_, speed) = wolf.follow(&mut body, &ctx, 0.3);
    assert_eq!(speed, 0.0, "one block away, so it stands");
  }
}
