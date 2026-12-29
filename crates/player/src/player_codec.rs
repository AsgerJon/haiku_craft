//! ContentCodec for Player: the persisted player record (Spec 11.5,
//! architecture 3.6 and 7).
//!
//! The record holds, in this order: the body (every public field and
//! the body parameters), the inventory, the game modes, the abilities,
//! health, absorption, food, experience, effects, sleep, respawn,
//! pose, sprinting, sneaking, perspective, ticks since a swing, the
//! death state, the score, and the last death position, and then, only
//! when a respawn point is saved, its dimension code and its kind code
//! (R539). A record that ends before them is an older record, and its
//! point is a bed of the Overworld. Numbers are big-endian, booleans
//! and presence flags are one byte (0 or 1), and enums are one-byte
//! tags.
//!
//! Behind all of that stands the tail of the dream (R618;
//! docs/aether_design.md, 9.1), only when it says something new
//! (`Player::has_dream_tail`): the byte `DREAM_TAG`, a byte of flags, and
//! his homes, the one used last at the end. A record without it is read as
//! `Homes::of_older_file` says. A later field comes behind a tag of its
//! own.
//!
//! Behind that stands the tail of the Super Ender Pearl (R694), only when he
//! has it (`Player::has_super_pearl`): the byte `PEARL_TAG`, and the slot
//! that is made for it as any slot is written, empty while the pearl lies
//! elsewhere. A record without it is one of a player without the pearl. The
//! tail is there wherever the pearl lies, since an older version of the game
//! would skip its name in a slot and lose it; so it refuses the record.
//!
//! Not saved, with the reason for each:
//! - `menu`, `damage_window`, `mining`, and `using`: the record list of
//!   Spec 11.5 (L5254) names what a player record holds, and none of
//!   these is on it. A loaded player has no open menu, no hit window,
//!   and no mining or item use in progress.
//! - `recipes`: the recipe book (Spec 7.10, R404). Spec 11.5 (L5254)
//!   names the recipe book in the record, but this record does not hold
//!   it yet. A loaded player has the Crafting Table recipe unlocked, and
//!   the recipes of the items it holds again after its first tick.
//! - The body's private `sprinting`, `sneaking`, and `flying` flags:
//!   `Player::tick` sets them again from the saved `Player::sprinting`,
//!   `Player::sneaking`, and `Abilities::flying` before any movement
//!   (architecture 3.6, `Body::travel` takes `flying` on every call).
//! - `death_reported` and `last_hurt`: private to the player. `decode`
//!   takes a dead player as already reported (R104), and `last_hurt`
//!   is read only when a death is first reported.
//! - `content`: the catalog, taken from the decode context instead.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, ContentCodec, DecodeContext, ItemKind, StatusEffect,
};
use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, DimensionId, Vec3,
};
use haiku_items::{ItemStack, PlayerInventory};

use crate::abilities::Abilities;
use crate::active_effects::ActiveEffects;
use crate::body::Body;
use crate::body_params::BodyParams;
use crate::effect_instance::{EffectInstance, PHASE_PERIOD};
use crate::experience::Experience;
use crate::food_data::FoodData;
use crate::game_mode::GameMode;
use crate::home::Home;
use crate::homes::Homes;
use crate::perspective::Perspective;
use crate::player::Player;
use crate::pose::Pose;
use crate::respawn_kind::RespawnKind;
use crate::respawn_point::RespawnPoint;
use crate::sleep_state::SleepState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Largest food level (architecture 4.8).
const FOOD_LEVEL_MAX: i32 = 20;

/// Largest food exhaustion (architecture 4.8).
const EXHAUSTION_MAX: f32 = 40.0;

/// Largest total experience, the largest i32 (architecture 4.8).
const XP_TOTAL_MAX: u32 = i32::MAX as u32;

/// Deepest hidden chain a record may hold (R104).
const HIDDEN_DEPTH_MAX: u32 = 256;

/// The byte before the tail of the dream (R618; APPROX, our own).
const DREAM_TAG: u8 = 0xD1;

/// The flag of one whose place is in the dream (R618).
const DREAMING: u8 = 1;

/// The flag of homes that came from an older file (R618).
const OLDER_HOMES: u8 = 2;

/// The byte before the tail of the Super Ender Pearl (R694; APPROX, our
/// own).
const PEARL_TAG: u8 = 0xD2;

/// Field name for a tail of the pearl in a record without the pearl, or with
/// another thing in its slot (R694).
const PEARL_FIELD: &str = "super ender pearl";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ContentCodec for Player {
  /// Writes the record in the field order of the module docs.
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    let mut body = self.body.clone();
    body.pos = self.saved_feet();
    encode_body(&body, w);
    ContentCodec::encode(&self.inventory, w, content);
    w.u8(self.game_mode.id());
    match self.previous_game_mode {
      Some(mode) => {
        w.bool(true);
        w.u8(mode.id());
      }
      None => w.bool(false),
    }
    encode_abilities(&self.abilities, w);
    w.f32(self.health);
    w.f32(self.absorption);
    encode_food(&self.food, w);
    encode_experience(&self.experience, w);
    encode_effects(&self.effects, w);
    encode_sleep(self.sleep, w);
    match self.respawn {
      Some(point) => {
        w.bool(true);
        Codec::encode(&point.pos, w);
        w.f32(point.angle);
      }
      None => w.bool(false),
    }
    encode_pose(self.pose, w);
    w.bool(self.sprinting);
    w.bool(self.sneaking);
    encode_perspective(self.perspective, w);
    w.u32(self.ticks_since_swing);
    w.bool(self.dead);
    w.u32(self.death_ticks);
    w.u32(self.score);
    match self.last_death {
      Some(pos) => {
        w.bool(true);
        Codec::encode(&pos, w);
      }
      None => w.bool(false),
    }
    // R539: the guarded tail; old records end before it.
    if let Some(point) = self.respawn {
      Codec::encode(&point.dimension, w);
      w.u8(point.kind.code());
    }
    if self.has_dream_tail() {
      w.u8(DREAM_TAG);
      encode_dream(self, w);
    }
    if self.has_super_pearl() {
      w.u8(PEARL_TAG);
      encode_pearl(self, w, content);
    }
  }

  /// Reads the record that `encode` wrote.
  ///
  /// Nothing is defaulted: a missing byte is an error, and so is a
  /// value outside its domain. A dead player counts as reported (R104).
  ///
  /// # Errors
  ///
  /// Any `CodecError` from the reads, or `InvalidValue` for a game
  /// mode id, pose, perspective, or sleep tag that names no value, a
  /// health above the maximum, an effect or a home repeated in the
  /// record, or a number outside the range the game keeps it in.
  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Player, CodecError> {
    let body = decode_body(r)?;
    let mut inventory = <PlayerInventory as ContentCodec>::decode(r, ctx)?;
    let game_mode = decode_mode(r)?;
    let previous_game_mode = if r.bool()? {
      Some(decode_mode(r)?)
    } else {
      None
    };
    let abilities = decode_abilities(r)?;
    let health = finite_f32(r, "player health")?;
    let absorption = ranged_f32(r, "player absorption", 0.0, f32::MAX)?;
    let food = decode_food(r)?;
    let experience = decode_experience(r)?;
    let effects = decode_effects(r)?;
    let sleep = decode_sleep(r)?;
    let respawn = if r.bool()? {
      let pos = <BlockPos as Codec>::decode(r)?;
      let angle = finite_f32(r, "respawn angle")?;
      Some(RespawnPoint::bed(pos, angle))
    } else {
      None
    };
    let pose = decode_pose(r)?;
    let sprinting = r.bool()?;
    let sneaking = r.bool()?;
    let perspective = decode_perspective(r)?;
    let ticks_since_swing = r.u32()?;
    let dead = r.bool()?;
    let death_ticks = r.u32()?;
    let score = r.u32()?;
    let last_death = if r.bool()? {
      Some(<BlockPos as Codec>::decode(r)?)
    } else {
      None
    };
    // R539: a point is read as an Overworld bed until its tail says
    // otherwise, and a record that ends here is an older one.
    let respawn = match respawn {
      Some(point) if r.remaining() > 0 => Some(decode_point_tail(r, point)?),
      other => other,
    };
    // R618: a record that ends here is one without the tail of the dream.
    let (dreaming, homes) = if r.peek() == Some(DREAM_TAG) {
      r.u8()?;
      decode_dream(r)?
    } else {
      (false, Homes::of_older_file(respawn))
    };
    // R694: a record that ends here is one of a player without the pearl.
    if r.peek() == Some(PEARL_TAG) {
      r.u8()?;
      decode_pearl(r, ctx, &mut inventory)?;
    }

    let mut player = Player::new(body.pos, game_mode, ctx.content);
    if !(0.0..=player.max_health()).contains(&health) {
      let raw = u64::from(health.to_bits());
      return Err(invalid("player health", raw));
    }
    player.body = body;
    player.inventory = inventory;
    player.previous_game_mode = previous_game_mode;
    player.abilities = abilities;
    player.health = health;
    player.absorption = absorption;
    player.food = food;
    player.experience = experience;
    player.effects = effects;
    player.sleep = sleep;
    player.respawn = respawn;
    player.homes = homes;
    player.dreaming = dreaming;
    player.pose = pose;
    // A saved glide goes on where it was (R558).
    player.gliding = pose == Pose::Gliding;
    player.sprinting = sprinting;
    player.sneaking = sneaking;
    player.perspective = perspective;
    player.ticks_since_swing = ticks_since_swing;
    player.dead = dead;
    player.death_ticks = death_ticks;
    player.score = score;
    player.last_death = last_death;
    player.set_death_reported(dead);
    Ok(player)
  }
}

/// Reads the dimension and the kind that follow a saved respawn point
/// and puts them on `point`.
///
/// # Errors
///
/// `InvalidValue` for a dimension or kind code that names nothing, or a
/// pair that no device works in: a bed outside the Overworld, an anchor
/// outside the Nether (R539).
fn decode_point_tail(
  r: &mut BinReader<'_>,
  point: RespawnPoint,
) -> Result<RespawnPoint, CodecError> {
  let dimension = <DimensionId as Codec>::decode(r)?;
  let code = r.u8()?;
  let kind = RespawnKind::from_code(code)
    .ok_or_else(|| invalid("respawn kind", u64::from(code)))?;
  let point = RespawnPoint {
    dimension,
    kind,
    ..point
  };
  if !point.is_consistent() {
    return Err(invalid("respawn dimension", u64::from(dimension.code())));
  }
  Ok(point)
}

/// Writes the tail of the dream behind its tag (R618): the flags, the
/// count, and the homes in the order of the list.
fn encode_dream(player: &Player, w: &mut BinWriter) {
  let mut flags = 0;
  if player.dreaming {
    flags |= DREAMING;
  }
  if player.homes.older {
    flags |= OLDER_HOMES;
  }
  w.u8(flags);
  let homes = player.homes.oldest_first();
  let count = u32::try_from(homes.len())
    .expect("a player keeps at most `Homes::MOST` homes");
  w.u32(count);
  for home in homes {
    Codec::encode(&home.point.pos, w);
    w.f32(home.point.angle);
    Codec::encode(&home.point.dimension, w);
    w.u8(home.point.kind.code());
    w.bool(home.day.is_some());
    if let Some(day) = home.day {
      w.u64(day);
    }
  }
}

/// Reads the tail that `encode_dream` wrote: whether he dreams, and his
/// homes.
///
/// # Errors
///
/// `InvalidValue` for a flag that has no meaning, for more homes than a
/// player keeps, for two at one place, and as `decode_point_tail`.
fn decode_dream(r: &mut BinReader<'_>) -> Result<(bool, Homes), CodecError> {
  let flags = r.u8()?;
  if flags & !(DREAMING | OLDER_HOMES) != 0 {
    return Err(invalid("dream flags", u64::from(flags)));
  }
  let count = r.u32()?;
  if count as usize > Homes::MOST {
    return Err(invalid("home count", u64::from(count)));
  }
  let mut homes = Homes::default();
  for place in 0..count {
    let pos = <BlockPos as Codec>::decode(r)?;
    let angle = finite_f32(r, "home angle")?;
    let point = decode_point_tail(r, RespawnPoint::bed(pos, angle))?;
    let day = if r.bool()? { Some(r.u64()?) } else { None };
    if homes.at(point.dimension, point.pos).is_some() {
      return Err(invalid("home repeated", u64::from(place)));
    }
    homes.note(Home { point, day });
  }
  homes.older = flags & OLDER_HOMES != 0;
  Ok((flags & DREAMING != 0, homes))
}

/// Writes the tail of the Super Ender Pearl behind its tag (R694): the slot
/// that is made for it. The open menu is not saved, so a pearl on its cursor
/// is written into the slot, which is empty then: it is not lost by a crash
/// after a save.
fn encode_pearl(player: &Player, w: &mut BinWriter, content: &Content) {
  let own = player.inventory.slot(PlayerInventory::PEARL);
  let kept = own.or(player.carried_super_pearl()).cloned();
  ItemStack::encode_slot(&kept, w, content);
}

/// Reads the tail that `encode_pearl` wrote, and puts what it has into the
/// slot of `inventory` that is made for the pearl.
///
/// # Errors
///
/// As `ItemStack::decode_slot`, and `InvalidValue` when the slot holds
/// another thing, or when the player has no Super Ender Pearl at all.
fn decode_pearl(
  r: &mut BinReader<'_>,
  ctx: &mut DecodeContext,
  inventory: &mut PlayerInventory,
) -> Result<(), CodecError> {
  let kept = ItemStack::decode_slot(r, ctx)?;
  let c = ctx.content;
  if let Some(other) = kept.as_ref().filter(|s| !s.is_super_pearl(c)) {
    return Err(invalid(PEARL_FIELD, other.item.index() as u64));
  }
  *inventory.slot_mut(PlayerInventory::PEARL) = kept;
  if inventory.count(c.items.id(ItemKind::SuperEnderPearl)) == 0 {
    return Err(invalid(PEARL_FIELD, 0));
  }
  Ok(())
}

/// A `CodecError::InvalidValue` for field `what` holding `value`.
fn invalid(what: &'static str, value: u64) -> CodecError {
  CodecError::InvalidValue { what, value }
}

/// Reads an `f32` that must lie within `lo` to `hi`, NaN excluded.
fn ranged_f32(
  r: &mut BinReader<'_>,
  what: &'static str,
  lo: f32,
  hi: f32,
) -> Result<f32, CodecError> {
  let v = r.f32()?;
  if (lo..=hi).contains(&v) {
    Ok(v)
  } else {
    Err(invalid(what, u64::from(v.to_bits())))
  }
}

/// Reads an `f32` that must be finite.
fn finite_f32(
  r: &mut BinReader<'_>,
  what: &'static str,
) -> Result<f32, CodecError> {
  ranged_f32(r, what, f32::MIN, f32::MAX)
}

/// Reads an `f64` that must lie within `lo` to `hi`, NaN excluded.
fn ranged_f64(
  r: &mut BinReader<'_>,
  what: &'static str,
  lo: f64,
  hi: f64,
) -> Result<f64, CodecError> {
  let v = r.f64()?;
  if (lo..=hi).contains(&v) {
    Ok(v)
  } else {
    Err(invalid(what, v.to_bits()))
  }
}

/// Writes the body: every public field, then the body parameters.
///
/// The private movement flags are not written (see the module docs).
fn encode_body(b: &Body, w: &mut BinWriter) {
  Codec::encode(&b.pos, w);
  Codec::encode(&b.prev_pos, w);
  Codec::encode(&b.velocity, w);
  w.f32(b.yaw);
  w.f32(b.pitch);
  w.f32(b.prev_yaw);
  w.f32(b.prev_pitch);
  w.bool(b.on_ground);
  w.bool(b.horizontal_collision);
  w.f64(b.fall_distance);
  w.bool(b.in_water);
  w.bool(b.in_lava);
  w.bool(b.eyes_in_water);
  w.bool(b.in_powder_snow);
  w.i32(b.fire_ticks);
  w.i32(b.frozen_ticks);
  w.i32(b.air);
  let p = &b.params;
  w.f64(p.width);
  w.f64(p.height);
  w.f64(p.eye_height);
  w.f64(p.gravity);
  w.f64(p.step_height);
  w.bool(p.fall_immune);
  w.bool(p.fire_immune);
}

/// Reads the body, with the checks `Body::new` would otherwise assert.
fn decode_body(r: &mut BinReader<'_>) -> Result<Body, CodecError> {
  let pos = <Vec3 as Codec>::decode(r)?;
  let prev_pos = <Vec3 as Codec>::decode(r)?;
  let velocity = <Vec3 as Codec>::decode(r)?;
  let yaw = finite_f32(r, "body yaw")?;
  let pitch = finite_f32(r, "body pitch")?;
  let prev_yaw = finite_f32(r, "body previous yaw")?;
  let prev_pitch = finite_f32(r, "body previous pitch")?;
  let on_ground = r.bool()?;
  let horizontal_collision = r.bool()?;
  let fall_distance = ranged_f64(r, "body fall", f64::MIN, f64::MAX)?;
  let in_water = r.bool()?;
  let in_lava = r.bool()?;
  let eyes_in_water = r.bool()?;
  let in_powder_snow = r.bool()?;
  let fire_ticks = r.i32()?;
  let frozen_ticks = r.i32()?;
  let air = r.i32()?;
  let params = decode_body_params(r)?;
  let mut body = Body::new(pos, params);
  body.prev_pos = prev_pos;
  body.velocity = velocity;
  body.yaw = yaw;
  body.pitch = pitch;
  body.prev_yaw = prev_yaw;
  body.prev_pitch = prev_pitch;
  body.on_ground = on_ground;
  body.horizontal_collision = horizontal_collision;
  body.fall_distance = fall_distance;
  body.in_water = in_water;
  body.in_lava = in_lava;
  body.eyes_in_water = eyes_in_water;
  body.in_powder_snow = in_powder_snow;
  body.fire_ticks = fire_ticks;
  body.frozen_ticks = frozen_ticks;
  body.air = air;
  Ok(body)
}

/// Reads the body parameters, in the domain `Body::new` asserts.
fn decode_body_params(
  r: &mut BinReader<'_>,
) -> Result<BodyParams, CodecError> {
  let width = ranged_f64(r, "body width", f64::MIN_POSITIVE, f64::MAX)?;
  let height = ranged_f64(r, "body height", f64::MIN_POSITIVE, f64::MAX)?;
  let eye_height = ranged_f64(r, "body eye height", 0.0, f64::MAX)?;
  let gravity = ranged_f64(r, "body gravity", 0.0, f64::MAX)?;
  let step_height = ranged_f64(r, "body step height", 0.0, f64::MAX)?;
  let fall_immune = r.bool()?;
  let fire_immune = r.bool()?;
  Ok(BodyParams {
    width,
    height,
    eye_height,
    gravity,
    step_height,
    fall_immune,
    fire_immune,
  })
}

/// Writes a game mode as its id.
fn decode_mode(r: &mut BinReader<'_>) -> Result<GameMode, CodecError> {
  let id = r.u8()?;
  GameMode::from_id(id)
    .ok_or_else(|| invalid("player game mode", u64::from(id)))
}

/// Writes the six permissions in field order.
fn encode_abilities(a: &Abilities, w: &mut BinWriter) {
  w.bool(a.may_fly);
  w.bool(a.flying);
  w.bool(a.instabuild);
  w.bool(a.invulnerable);
  w.bool(a.may_build);
  w.bool(a.infinite_materials);
}

/// Reads the six permissions, in field order.
fn decode_abilities(r: &mut BinReader<'_>) -> Result<Abilities, CodecError> {
  Ok(Abilities {
    may_fly: r.bool()?,
    flying: r.bool()?,
    instabuild: r.bool()?,
    invulnerable: r.bool()?,
    may_build: r.bool()?,
    infinite_materials: r.bool()?,
  })
}

/// Writes the food level, saturation, exhaustion, and timer.
fn encode_food(f: &FoodData, w: &mut BinWriter) {
  w.i32(f.level);
  w.f32(f.saturation);
  w.f32(f.exhaustion);
  w.u32(f.timer);
}

/// Reads the food, with the level, saturation, and exhaustion ranges.
fn decode_food(r: &mut BinReader<'_>) -> Result<FoodData, CodecError> {
  let level = r.i32()?;
  if !(0..=FOOD_LEVEL_MAX).contains(&level) {
    return Err(invalid("food level", level as u64));
  }
  let saturation = ranged_f32(r, "food saturation", 0.0, level as f32)?;
  let exhaustion = ranged_f32(r, "food exhaustion", 0.0, EXHAUSTION_MAX)?;
  let timer = r.u32()?;
  Ok(FoodData {
    level,
    saturation,
    exhaustion,
    timer,
  })
}

/// Writes the experience level, progress, and total.
fn encode_experience(e: &Experience, w: &mut BinWriter) {
  w.u32(e.level);
  w.f32(e.progress);
  w.u32(e.total);
}

/// Reads the experience, with the progress and total ranges.
fn decode_experience(
  r: &mut BinReader<'_>,
) -> Result<Experience, CodecError> {
  let level = r.u32()?;
  let progress = ranged_f32(r, "experience progress", 0.0, 1.0)?;
  let total = r.u32()?;
  if total > XP_TOTAL_MAX {
    return Err(invalid("experience total", u64::from(total)));
  }
  Ok(Experience {
    level,
    progress,
    total,
  })
}

/// Writes the count of active effects, then each one.
fn encode_effects(effects: &ActiveEffects, w: &mut BinWriter) {
  let all = effects.all();
  let count = u32::try_from(all.len())
    .expect("a player holds at most one effect per status effect");
  w.u32(count);
  for e in all {
    encode_effect(e, w);
  }
}

/// Reads the active effects, refusing a repeated effect.
fn decode_effects(
  r: &mut BinReader<'_>,
) -> Result<ActiveEffects, CodecError> {
  let count = r.u32()?;
  if count as usize > StatusEffect::ALL.len() {
    return Err(invalid("player effect count", u64::from(count)));
  }
  let mut effects = ActiveEffects::new();
  for _ in 0..count {
    let instance = decode_effect(r, 1)?;
    if effects.get(instance.effect).is_some() {
      let tag = effect_tag(instance.effect);
      return Err(invalid("player effect repeated", u64::from(tag)));
    }
    effects.add(instance);
  }
  Ok(effects)
}

/// Writes one effect instance and the chain of hidden ones under it.
fn encode_effect(e: &EffectInstance, w: &mut BinWriter) {
  w.u8(effect_tag(e.effect));
  w.u8(e.amplifier);
  match e.duration {
    Some(ticks) => {
      w.bool(true);
      w.u32(ticks);
    }
    None => w.bool(false),
  }
  w.bool(e.ambient);
  w.bool(e.show_particles);
  w.bool(e.show_icon);
  match e.hidden.as_deref() {
    Some(hidden) => {
      w.bool(true);
      encode_effect(hidden, w);
    }
    None => w.bool(false),
  }
  w.u32(e.elapsed);
}

/// Reads one effect instance; `depth` counts it and the ones above it.
fn decode_effect(
  r: &mut BinReader<'_>,
  depth: u32,
) -> Result<EffectInstance, CodecError> {
  if depth > HIDDEN_DEPTH_MAX {
    return Err(invalid("effect hidden depth", u64::from(depth)));
  }
  let effect = decode_status_effect(r)?;
  let amplifier = r.u8()?;
  let duration = if r.bool()? { Some(r.u32()?) } else { None };
  let ambient = r.bool()?;
  let show_particles = r.bool()?;
  let show_icon = r.bool()?;
  let hidden = if r.bool()? {
    Some(Box::new(decode_effect(r, depth + 1)?))
  } else {
    None
  };
  let elapsed = r.u32()?;
  if elapsed >= PHASE_PERIOD {
    return Err(invalid("effect elapsed", u64::from(elapsed)));
  }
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

/// The position of `effect` in `StatusEffect::ALL`, as a tag.
fn effect_tag(effect: StatusEffect) -> u8 {
  let at = StatusEffect::ALL.iter().position(|a| *a == effect);
  let at = at.expect("every status effect is listed in ALL");
  u8::try_from(at).expect("StatusEffect::ALL holds under 256 effects")
}

/// Reads a status effect tag through `StatusEffect::ALL`.
fn decode_status_effect(
  r: &mut BinReader<'_>,
) -> Result<StatusEffect, CodecError> {
  let tag = r.u8()?;
  StatusEffect::ALL
    .get(usize::from(tag))
    .copied()
    .ok_or_else(|| invalid("player effect kind", u64::from(tag)))
}

/// Writes the sleep state as a tag, then its fields.
fn encode_sleep(sleep: SleepState, w: &mut BinWriter) {
  match sleep {
    SleepState::Awake => w.u8(0),
    SleepState::Asleep { bed, ticks } => {
      w.u8(1);
      Codec::encode(&bed, w);
      w.u32(ticks);
    }
    SleepState::Waking { ticks } => {
      w.u8(2);
      w.u32(ticks);
    }
  }
}

/// Reads the sleep state from its tag.
fn decode_sleep(r: &mut BinReader<'_>) -> Result<SleepState, CodecError> {
  match r.u8()? {
    0 => Ok(SleepState::Awake),
    1 => {
      let bed = <BlockPos as Codec>::decode(r)?;
      let ticks = r.u32()?;
      Ok(SleepState::Asleep { bed, ticks })
    }
    2 => {
      let ticks = r.u32()?;
      Ok(SleepState::Waking { ticks })
    }
    other => Err(invalid("player sleep state", u64::from(other))),
  }
}

/// Writes the pose as a tag.
fn encode_pose(pose: Pose, w: &mut BinWriter) {
  let tag: u8 = match pose {
    Pose::Standing => 0,
    Pose::Sneaking => 1,
    Pose::Swimming => 2,
    Pose::Sleeping => 3,
    Pose::Dying => 4,
    Pose::Gliding => 5,
  };
  w.u8(tag);
}

/// Reads the pose from its tag.
fn decode_pose(r: &mut BinReader<'_>) -> Result<Pose, CodecError> {
  match r.u8()? {
    0 => Ok(Pose::Standing),
    1 => Ok(Pose::Sneaking),
    2 => Ok(Pose::Swimming),
    3 => Ok(Pose::Sleeping),
    4 => Ok(Pose::Dying),
    5 => Ok(Pose::Gliding),
    other => Err(invalid("player pose", u64::from(other))),
  }
}

/// Writes the perspective as a tag.
fn encode_perspective(perspective: Perspective, w: &mut BinWriter) {
  let tag: u8 = match perspective {
    Perspective::FirstPerson => 0,
    Perspective::ThirdPersonBack => 1,
    Perspective::ThirdPersonFront => 2,
  };
  w.u8(tag);
}

/// Reads the perspective from its tag.
fn decode_perspective(
  r: &mut BinReader<'_>,
) -> Result<Perspective, CodecError> {
  match r.u8()? {
    0 => Ok(Perspective::FirstPerson),
    1 => Ok(Perspective::ThirdPersonBack),
    2 => Ok(Perspective::ThirdPersonFront),
    other => Err(invalid("player perspective", u64::from(other))),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::mining_state::MiningState;
  use haiku_core::{Direction, Rng};
  use haiku_items::Menu;
  use haiku_world::World;

  fn content() -> &'static Content {
    Content::get()
  }

  fn encode_bytes(p: &Player) -> Vec<u8> {
    let mut w = BinWriter::new();
    ContentCodec::encode(p, &mut w, content());
    w.into_bytes()
  }

  fn decode_bytes(bytes: &[u8]) -> Result<Player, CodecError> {
    let mut r = BinReader::new(bytes);
    let mut ctx = DecodeContext::new(content());
    let player = <Player as ContentCodec>::decode(&mut r, &mut ctx)?;
    r.finish()?;
    Ok(player)
  }

  /// The busy player as a file from before R618 has him, with the respawn
  /// point `point`.
  fn older_player(point: Option<RespawnPoint>) -> Player {
    let mut p = busy_player();
    p.respawn = point;
    p.homes = Homes::of_older_file(point);
    p
  }

  /// A player with non-default values in every persisted field but the
  /// dream, so that his record has no tail of R618.
  fn busy_player() -> Player {
    let feet = Vec3::new(10.5, 64.0, -3.25);
    let mut p = Player::new(feet, GameMode::Creative, content());
    p.body.prev_pos = Vec3::new(10.25, 64.0, -3.0);
    p.body.velocity = Vec3::new(0.25, -0.5, 0.0);
    p.body.yaw = 90.0;
    p.body.pitch = -15.0;
    p.body.prev_yaw = 80.0;
    p.body.prev_pitch = -10.0;
    p.body.on_ground = true;
    p.body.horizontal_collision = true;
    p.body.fall_distance = 2.5;
    p.body.in_water = true;
    p.body.eyes_in_water = true;
    p.body.in_powder_snow = true;
    p.body.fire_ticks = 40;
    p.body.frozen_ticks = 7;
    p.body.air = 120;
    p.inventory.selected = 2;
    let shears = ItemStack::of(ItemKind::Shears, 1, content());
    *p.inventory.slot_mut(2) = Some(shears);
    p.previous_game_mode = Some(GameMode::Survival);
    p.abilities.flying = true;
    p.health = 13.5;
    p.absorption = 4.0;
    p.food = FoodData {
      level: 15,
      saturation: 2.5,
      exhaustion: 1.25,
      timer: 33,
    };
    p.experience = Experience {
      level: 7,
      progress: 0.4,
      total: 150,
    };
    let weaker = EffectInstance {
      effect: StatusEffect::Regeneration,
      amplifier: 0,
      duration: None,
      ambient: true,
      show_particles: false,
      show_icon: true,
      hidden: None,
      elapsed: 3,
    };
    let stronger = EffectInstance {
      effect: StatusEffect::Regeneration,
      amplifier: 1,
      duration: Some(200),
      ambient: false,
      show_particles: true,
      show_icon: false,
      hidden: Some(Box::new(weaker)),
      elapsed: 42,
    };
    p.effects.add(stronger);
    p.effects.add(EffectInstance {
      effect: StatusEffect::Absorption,
      amplifier: 0,
      duration: None,
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed: 299,
    });
    p.sleep = SleepState::Waking { ticks: 5 };
    p.respawn = Some(RespawnPoint::anchor(BlockPos::new(5, 64, -2), 1.5));
    p.homes = Homes::of_older_file(p.respawn);
    p.pose = Pose::Swimming;
    p.sprinting = true;
    p.perspective = Perspective::ThirdPersonBack;
    p.ticks_since_swing = 12;
    p.dead = true;
    p.death_ticks = 9;
    p.score = 150;
    p.last_death = Some(BlockPos::new(-4, 70, 9));
    p.damage_window.invul_ticks = 10;
    p.damage_window.hurt_flash = 4;
    p.mining = Some(MiningState {
      pos: BlockPos::new(1, 2, 3),
      face: Direction::Up,
      progress: 0.5,
      ticks: 4,
    });
    p
  }

  #[test]
  fn player_record_round_trips_persisted_values() {
    let before = busy_player();
    let bytes = encode_bytes(&before);
    let after = decode_bytes(&bytes).expect("a written record decodes");
    assert_eq!(encode_bytes(&after), bytes);
    assert_eq!(after.body.pos, before.body.pos);
    assert_eq!(after.body.prev_pos, before.body.prev_pos);
    assert_eq!(after.body.velocity, before.body.velocity);
    assert_eq!(after.body.yaw, 90.0);
    assert_eq!(after.body.pitch, -15.0);
    assert_eq!(after.body.fall_distance, 2.5);
    assert_eq!(after.body.air, 120);
    assert_eq!(after.body.params, before.body.params);
    assert_eq!(after.inventory, before.inventory);
    assert_eq!(after.game_mode, GameMode::Creative);
    assert_eq!(after.previous_game_mode, Some(GameMode::Survival));
    assert_eq!(after.abilities, before.abilities);
    assert_eq!(after.health, 13.5);
    assert_eq!(after.absorption, 4.0);
    assert_eq!(after.food, before.food);
    assert_eq!(after.experience, before.experience);
    assert_eq!(after.effects, before.effects);
    assert_eq!(after.sleep, before.sleep);
    assert_eq!(after.respawn, before.respawn);
    assert_eq!(after.homes, before.homes);
    assert_eq!(after.pose, Pose::Swimming);
    assert!(after.sprinting);
    assert!(!after.sneaking);
    assert_eq!(after.perspective, Perspective::ThirdPersonBack);
    assert_eq!(after.ticks_since_swing, 12);
    assert!(after.dead);
    assert_eq!(after.death_ticks, 9);
    assert_eq!(after.score, 150);
    assert_eq!(after.last_death, Some(BlockPos::new(-4, 70, 9)));
  }

  #[test]
  fn transient_state_is_not_restored() {
    let before = busy_player();
    assert!(before.mining.is_some());
    let after = decode_bytes(&encode_bytes(&before)).expect("decodes");
    assert!(after.menu.is_none());
    assert!(after.mining.is_none());
    assert!(after.using.is_none());
    assert_eq!(after.damage_window.invul_ticks, 0);
    assert_eq!(after.damage_window.hurt_flash, 0);
  }

  #[test]
  fn r597_the_icon_of_an_effect_that_has_run_out_is_not_saved() {
    let mut p = Player::new(Vec3::ZERO, GameMode::Survival, content());
    let clean = encode_bytes(&p);
    p.effects.add(EffectInstance::timed(StatusEffect::Speed, 0, 1));
    p.effects.tick(false);
    assert_eq!(p.shown_effects(true).len(), 1, "its icon lingers");
    assert_eq!(encode_bytes(&p), clean, "leaving the world ends it");
  }

  #[test]
  fn truncated_or_empty_input_is_refused_not_defaulted() {
    let bytes = encode_bytes(&busy_player());
    let cut = &bytes[..bytes.len() - 1];
    assert!(matches!(
      decode_bytes(cut),
      Err(CodecError::UnexpectedEnd { .. })
    ));
    assert!(matches!(
      decode_bytes(&[]),
      Err(CodecError::UnexpectedEnd { .. })
    ));
  }

  #[test]
  fn unknown_game_mode_id_is_refused() {
    let p = busy_player();
    let mut w = BinWriter::new();
    encode_body(&p.body, &mut w);
    ContentCodec::encode(&p.inventory, &mut w, content());
    w.u8(9);
    let bytes = w.into_bytes();
    let err = decode_bytes(&bytes).err();
    let expected = CodecError::InvalidValue {
      what: "player game mode",
      value: 9,
    };
    assert_eq!(err, Some(expected));
  }

  #[test]
  fn r539_a_record_without_the_tail_loads_as_an_overworld_bed() {
    let at = BlockPos::new(5, 64, -2);
    let p = older_player(Some(RespawnPoint::bed(at, 1.5)));
    let bytes = encode_bytes(&p);
    // An older file ends where the tail begins: two bytes before the end.
    let old = &bytes[..bytes.len() - 2];
    let after = decode_bytes(old).expect("an old record still loads");
    assert_eq!(after.respawn, Some(RespawnPoint::bed(at, 1.5)));
  }

  #[test]
  fn r539_a_record_with_no_point_has_no_tail_and_loads() {
    let bytes = encode_bytes(&older_player(None));
    let after = decode_bytes(&bytes).expect("decodes");
    assert_eq!(after.respawn, None);
  }

  #[test]
  fn r539_an_anchor_point_keeps_its_dimension_and_kind() {
    let point = RespawnPoint::anchor(BlockPos::new(7, 130, 9), 2.0);
    let p = older_player(Some(point));
    let after = decode_bytes(&encode_bytes(&p)).expect("decodes");
    assert_eq!(after.respawn, Some(point));
    assert_eq!(after.respawn_dimension(), DimensionId::Nether);
  }

  #[test]
  fn r539_a_point_no_device_works_in_is_refused() {
    let anchor = RespawnPoint::anchor(BlockPos::new(1, 2, 3), 0.0);
    let mut bytes = encode_bytes(&older_player(Some(anchor)));
    let n = bytes.len();
    // The dimension byte of the tail names the Overworld: an anchor
    // there is no point.
    bytes[n - 2] = DimensionId::Overworld.code();
    assert!(matches!(
      decode_bytes(&bytes),
      Err(CodecError::InvalidValue { .. })
    ));
    bytes[n - 2] = DimensionId::Nether.code();
    bytes[n - 1] = 9;
    assert_eq!(
      decode_bytes(&bytes).err(),
      Some(CodecError::InvalidValue {
        what: "respawn kind",
        value: 9
      })
    );
  }

  /// A bed of the Overworld at x `x`, used on `day`.
  fn bed_home(x: i32, day: Option<u64>) -> Home {
    Home {
      point: RespawnPoint::bed(BlockPos::new(x, 64, -2), 1.5),
      day,
    }
  }

  /// An anchor of the Nether at x `x`, used on `day`.
  fn anchor_home(x: i32, day: Option<u64>) -> Home {
    Home {
      point: RespawnPoint::anchor(BlockPos::new(x, 130, 7), -90.0),
      day,
    }
  }

  /// The homes in `list`, the one used last at its end.
  fn homes_of(list: &[Home], older: bool) -> Homes {
    let mut homes = Homes::default();
    for home in list {
      homes.note(*home);
    }
    homes.older = older;
    homes
  }

  #[test]
  fn r618_a_record_from_before_the_dream_keeps_its_bytes() {
    let bed = bed_home(5, None).point;
    let anchor = anchor_home(9, None).point;
    for point in [None, Some(bed), Some(anchor)] {
      let mut p = older_player(point);
      assert!(!p.has_dream_tail(), "{point:?}");
      let old = encode_bytes(&p);
      let read = decode_bytes(&old).expect("an old record loads");
      assert_eq!(encode_bytes(&read), old, "{point:?}");
      assert!(!read.dreaming);
      // The tail comes behind all that an older version wrote.
      p.dreaming = true;
      let new = encode_bytes(&p);
      assert_eq!(new[..old.len()], old[..], "{point:?}");
      assert_eq!(new[old.len()], DREAM_TAG);
    }
  }

  #[test]
  fn r618_an_old_point_is_one_home_without_a_day_until_he_uses_a_bed() {
    let old_bed = bed_home(5, None);
    let old = encode_bytes(&older_player(Some(old_bed.point)));
    let mut p = decode_bytes(&old).expect("an old record loads");
    let homes: Vec<&Home> = p.homes.latest_first().collect();
    assert_eq!(homes, [&old_bed]);
    assert!(p.homes.older, "his other beds are not in it");
    assert_eq!(encode_bytes(&p), old, "until he uses a bed");
    let mut w = World::new(1, Rng::new(1), content());
    w.clock.set(5 * 24_000 + 18_000);
    p.settle(old_bed.point, &w);
    assert_eq!(p.respawn, Some(old_bed.point));
    assert!(p.has_dream_tail());
    let back = decode_bytes(&encode_bytes(&p)).expect("loads");
    let homes: Vec<&Home> = back.homes.latest_first().collect();
    assert_eq!(homes, [&bed_home(5, Some(5))], "the day of the clock");
    assert!(back.homes.older, "the others are still missing");
    // Nobody but an old file with a point has older homes.
    let none = encode_bytes(&older_player(None));
    let none = decode_bytes(&none).expect("loads");
    assert_eq!(none.homes, Homes::default());
  }

  #[test]
  fn r618_every_mixture_of_the_dream_reads_back() {
    let (bed, anchor) = (bed_home(5, None), anchor_home(9, None));
    let lists = [
      vec![],
      vec![bed],
      vec![bed_home(5, Some(0))],
      vec![anchor],
      vec![anchor_home(9, Some(41))],
      vec![bed_home(8, Some(3)), anchor, bed_home(5, Some(u64::MAX))],
    ];
    for list in &lists {
      for point in [None, Some(bed.point), Some(anchor.point)] {
        for flags in 0..4 {
          let mut p = older_player(point);
          p.dreaming = flags & 1 != 0;
          p.homes = homes_of(list, flags & 2 != 0);
          let bytes = encode_bytes(&p);
          let back = decode_bytes(&bytes).expect("it decodes");
          let what = format!("{list:?}, {point:?}, {flags}");
          assert_eq!(back.dreaming, p.dreaming, "{what}");
          assert_eq!(back.homes, p.homes, "{what}");
          assert_eq!(back.respawn, point, "{what}");
          assert_eq!(encode_bytes(&back), bytes, "{what}");
        }
      }
    }
  }

  #[test]
  fn r618_a_point_without_a_home_is_not_read_as_one() {
    // His bed is gone and forgotten, and the respawn point stays until he
    // dies, as it always has.
    let point = bed_home(5, None).point;
    let mut p = older_player(Some(point));
    assert!(p.homes.forget(point.dimension, point.pos));
    let back = decode_bytes(&encode_bytes(&p)).expect("loads");
    assert_eq!(back.homes.latest_first().count(), 0);
    assert!(back.homes.older);
    assert_eq!(back.respawn, p.respawn);
  }

  #[test]
  fn r618_a_record_that_is_cut_off_is_an_error() {
    let mut p = older_player(Some(anchor_home(9, None).point));
    let before = encode_bytes(&p).len();
    p.dreaming = true;
    p.homes = homes_of(
      &[bed_home(5, None), bed_home(8, Some(3)), anchor_home(9, Some(4))],
      true,
    );
    let bytes = encode_bytes(&p);
    for end in 0..bytes.len() {
      let back = decode_bytes(&bytes[..end]);
      // Two lengths are those of older versions: that of R539, and the one
      // before it, whose two bytes are missing.
      let older = end == before || end == before - 2;
      assert_eq!(back.is_ok(), older, "{end} of {} bytes", bytes.len());
    }
  }

  #[test]
  fn r618_a_tail_that_no_player_can_have_is_refused() {
    let before = encode_bytes(&older_player(None)).len();
    let mut p = older_player(None);
    let home = bed_home(5, None);
    p.homes = homes_of(&[home, bed_home(6, None)], false);
    let bytes = encode_bytes(&p);
    assert!(decode_bytes(&bytes).is_ok());
    let refused = |at: usize, value: u8| {
      let mut bytes = bytes.clone();
      bytes[at] = value;
      match decode_bytes(&bytes) {
        Err(CodecError::InvalidValue { what, .. }) => what,
        other => panic!("byte {at} as {value} is read: {other:?}"),
      }
    };
    // The tag, the flags, the count, and then each home: 12 bytes of its
    // cell, 4 of its angle, its dimension, its kind, and whether it has a
    // day.
    let (flags, count, first) = (before + 1, before + 2, before + 6);
    assert_eq!(refused(flags, 4), "dream flags");
    assert_eq!(refused(count + 3, 65), "home count");
    let nether = DimensionId::Nether.code();
    assert_eq!(refused(first + 16, nether), "respawn dimension");
    assert_eq!(refused(first + 17, 9), "respawn kind");
    // The lowest byte of the x of the second one makes it the first again.
    assert_eq!(refused(first + 19 + 3, 5), "home repeated");
  }

  /// One item of `kind`.
  fn one(kind: ItemKind) -> ItemStack {
    ItemStack::of(kind, 1, content())
  }

  #[test]
  fn r694_the_super_pearl_comes_back_in_every_slot_with_every_tail() {
    let pearl = one(ItemKind::SuperEnderPearl);
    let bed = bed_home(5, None).point;
    let slots = [0, 20, PlayerInventory::OFFHAND, PlayerInventory::PEARL];
    for point in [None, Some(bed)] {
      for dreaming in [false, true] {
        let mut p = older_player(point);
        p.dreaming = dreaming;
        let without = encode_bytes(&p);
        let read = decode_bytes(&without).expect("a record of old loads");
        assert!(!read.has_super_pearl());
        assert_eq!(encode_bytes(&read), without, "it keeps its bytes");
        for slot in slots {
          let mut p = older_player(point);
          p.dreaming = dreaming;
          *p.inventory.slot_mut(slot) = Some(pearl.clone());
          let bytes = encode_bytes(&p);
          let back = decode_bytes(&bytes).expect("it decodes");
          let what = format!("slot {slot}, {point:?}, {dreaming}");
          assert_eq!(back.inventory, p.inventory, "{what}");
          assert_eq!(back.dreaming, dreaming, "{what}");
          assert_eq!(back.respawn, point, "{what}");
          assert_eq!(encode_bytes(&back), bytes, "{what}");
        }
      }
    }
  }

  #[test]
  fn r694_a_version_without_the_super_pearl_finds_bytes_that_it_refuses() {
    // It reads up to where a record without the pearl ends, and `finish`
    // refuses what follows.
    let bare = encode_bytes(&older_player(None));
    let bytes_with = |slot: usize| {
      let mut p = older_player(None);
      *p.inventory.slot_mut(slot) = Some(one(ItemKind::SuperEnderPearl));
      encode_bytes(&p)
    };
    let bytes = bytes_with(PlayerInventory::PEARL);
    assert_eq!(bytes[..bare.len()], bare[..]);
    assert_eq!(bytes[bare.len()], PEARL_TAG);
    // So it is with a pearl in the hotbar, whose unknown name that version
    // would skip: the tag and an empty slot stand at the end.
    let bytes = bytes_with(4);
    assert_eq!(bytes[bytes.len() - 2..], [PEARL_TAG, 0]);
  }

  #[test]
  fn r694_a_save_while_he_carries_the_pearl_on_the_cursor_keeps_it() {
    let mut p = older_player(None);
    let mut menu = Menu::inventory();
    menu.cursor = Some(one(ItemKind::SuperEnderPearl));
    p.menu = Some(menu);
    assert!(p.has_super_pearl());
    let back = decode_bytes(&encode_bytes(&p)).expect("it decodes");
    let own = back.inventory.slot(PlayerInventory::PEARL);
    assert_eq!(own, Some(&one(ItemKind::SuperEnderPearl)));
  }

  #[test]
  fn r694_a_tail_of_the_pearl_that_no_player_can_have_is_refused() {
    let tail = |slot: Option<ItemStack>| {
      let mut w = BinWriter::new();
      w.u8(PEARL_TAG);
      ItemStack::encode_slot(&slot, &mut w, content());
      let mut bytes = encode_bytes(&older_player(None));
      bytes.extend(w.into_bytes());
      decode_bytes(&bytes)
    };
    assert!(tail(Some(one(ItemKind::SuperEnderPearl))).is_ok());
    for slot in [None, Some(one(ItemKind::EnderPearl))] {
      match tail(slot) {
        Err(CodecError::InvalidValue { what, .. }) => {
          assert_eq!(what, PEARL_FIELD);
        }
        other => panic!("it is read: {other:?}"),
      }
    }
    // A record that ends in the middle of the tail.
    let mut p = older_player(None);
    let before = encode_bytes(&p).len();
    *p.inventory.slot_mut(PlayerInventory::PEARL) =
      Some(one(ItemKind::SuperEnderPearl));
    let bytes = encode_bytes(&p);
    for end in before..bytes.len() {
      let read = decode_bytes(&bytes[..end]);
      assert_eq!(read.is_ok(), end == before, "{end}");
    }
  }
}
