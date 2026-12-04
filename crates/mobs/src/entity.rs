//! Entity: id, body, and kind data of one entity.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content, DecodeContext};
use haiku_content::ThrownKind;
use haiku_core::{
  BinReader, BinWriter, BlockPos, ChunkPos, Codec, CodecError, EntityId,
  Vec3,
};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams};

use crate::arrow::Arrow;
use crate::ender_pearl::EnderPearl;
use crate::entity_kind::EntityKind;
use crate::experience_orb::ExperienceOrb;
use crate::falling_block::FallingBlock;
use crate::item_entity::ItemEntity;
use crate::mob::Mob;
use crate::primed_tnt::PrimedTnt;
use crate::thrown::Thrown;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunk blob tag of a mob without the state of R447 (structural, R108).
/// Saves from before R447 hold it, and it reads with that state at its
/// defaults. No record is written with it any more.
const TAG_MOB: u8 = 0;

/// Chunk blob tag of a dropped item (structural, R108).
const TAG_ITEM: u8 = 1;

/// Chunk blob tag of an experience orb (structural, R108).
const TAG_ORB: u8 = 2;

/// Chunk blob tag of primed TNT (structural, R108).
const TAG_TNT: u8 = 3;

/// Chunk blob tag of a falling block (structural, R108).
const TAG_FALLING: u8 = 4;

/// Chunk blob tag of an arrow (structural, R108).
const TAG_ARROW: u8 = 5;

/// The tag of a thrown ender pearl (R199).
const TAG_PEARL: u8 = 6;

/// The tag of a thrown item in flight, a Snowball, Egg, Fire Charge, Wind
/// Charge, or Experience Bottle (R367). Its kind is one index byte.
const TAG_THROWN: u8 = 7;

/// The tag of a mob with the breeding, taming, and saddle state
/// (structural, R447). Every mob is written with it. Its layout is the
/// `TAG_MOB` fields, then `Mob::encode_state`. The data version is
/// unchanged, so a build from before R447 refuses this tag with an
/// unknown entity tag rather than reading the mob wrong.
const TAG_MOB_STATE: u8 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One entity of the session (architecture 3.7).
///
/// The chunk of the feet decides which chunk saves and ticks the
/// entity (architecture 3.7, section 7).
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
  /// The session id, handed out from 1 (architecture 4.5).
  pub id: EntityId,
  /// Position, velocity, and size.
  pub body: Body,
  /// The kind and its per-kind state.
  pub kind: EntityKind,
  /// Ticks since the entity was spawned.
  pub age: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Entity {
  /// The chunk that holds the feet of this entity.
  pub fn chunk(&self) -> ChunkPos {
    BlockPos::containing(self.body.pos).chunk()
  }

  /// Writes this entity into a chunk blob (architecture section 7).
  ///
  /// The entity id is not written, since ids are not saved. The tags
  /// and field order are ours (R105).
  ///
  /// # Panics
  ///
  /// For a lightning bolt, which is never saved (Spec 8.10.7).
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    match &self.kind {
      EntityKind::Mob(mob) => {
        w.u8(TAG_MOB_STATE);
        w.u32(self.age);
        mob.encode(w);
        mob.encode_state(w);
      }
      EntityKind::Item(item) => {
        w.u8(TAG_ITEM);
        w.u32(self.age);
        ItemStack::encode_slot(&Some(item.stack.clone()), w, c);
        w.i32(item.pickup_delay);
        w.f32(item.health);
        w.bool(item.no_expire);
        w.bool(item.thrower == Some(EntityId::PLAYER));
      }
      EntityKind::ExperienceOrb(orb) => {
        w.u8(TAG_ORB);
        w.u32(self.age);
        w.u32(orb.value);
        w.f32(orb.health);
      }
      EntityKind::PrimedTnt(tnt) => {
        w.u8(TAG_TNT);
        w.u32(self.age);
        w.i32(tnt.fuse);
        w.f32(tnt.power);
      }
      EntityKind::FallingBlock(block) => {
        w.u8(TAG_FALLING);
        w.u32(self.age);
        w.u16(block.state.0);
        w.u32(block.time);
        w.bool(block.hurts_entities);
      }
      EntityKind::Arrow(arrow) => {
        w.u8(TAG_ARROW);
        w.u32(self.age);
        w.bool(arrow.owner_is_player);
        w.bool(arrow.critical);
        w.bool(arrow.stuck.is_some());
        if let Some(pos) = arrow.stuck {
          Codec::encode(&pos, w);
        }
        w.u32(arrow.stuck_ticks);
        w.bool(arrow.pickup);
        w.bool(arrow.burning);
      }
      EntityKind::EnderPearl(pearl) => {
        w.u8(TAG_PEARL);
        w.u32(self.age);
        w.u32(pearl.flight);
      }
      EntityKind::Thrown(thrown) => {
        w.u8(TAG_THROWN);
        w.u32(self.age);
        w.u8(encode_index(&ThrownKind::ALL, &thrown.kind));
      }
      EntityKind::LightningBolt(_) => {
        panic!("a lightning bolt is never saved (Spec 8.10.7)");
      }
    }
    write_body(&self.body, w);
  }

  /// Reads one entity from a chunk blob, with the fresh id `id`.
  ///
  /// Arrows owned by the player keep the player as owner; every other
  /// owner becomes none, and a hunt target is reset to idle (R31).
  ///
  /// A mob in a retired save slot (see `MobKind::SAVE_SLOTS`) is read
  /// in full, so the blob stays aligned, and `Ok(None)` is returned:
  /// the mob is dropped.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown tag or family index,
  /// an unknown item, or a value out of its domain.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
    id: EntityId,
  ) -> Result<Option<Entity>, CodecError> {
    let content = ctx.content;
    let tag = r.u8()?;
    let age = r.u32()?;
    let (kind, params) = match tag {
      TAG_MOB | TAG_MOB_STATE => {
        let Some(mut mob) = Mob::decode(r)? else {
          // A retired slot: the record is read to its end, then dropped.
          if tag == TAG_MOB_STATE {
            Mob::skip_state(r)?;
          }
          skip_body(r)?;
          return Ok(None);
        };
        if tag == TAG_MOB_STATE {
          mob.decode_state(r)?;
        }
        let params =
          Mob::body_params(content.mob(mob.kind), mob.is_baby());
        (EntityKind::Mob(mob), params)
      }
      TAG_ITEM => {
        let stack = ItemStack::decode_slot(r, ctx)?.ok_or(
          CodecError::InvalidValue {
            what: "item entity stack",
            value: 0,
          },
        )?;
        let mut item = ItemEntity::new(stack, None);
        item.pickup_delay = r.i32()?;
        item.health = r.f32()?;
        item.no_expire = r.bool()?;
        if r.bool()? {
          item.thrower = Some(EntityId::PLAYER);
        }
        (EntityKind::Item(item), ItemEntity::body_params())
      }
      TAG_ORB => {
        let value = r.u32()?;
        let health = r.f32()?;
        let orb = ExperienceOrb { value, health };
        (EntityKind::ExperienceOrb(orb), ExperienceOrb::body_params())
      }
      TAG_TNT => {
        let fuse = r.i32()?;
        let power = r.f32()?;
        let tnt = PrimedTnt { fuse, power };
        (EntityKind::PrimedTnt(tnt), PrimedTnt::body_params())
      }
      TAG_FALLING => {
        let state = BlockStateId(r.u16()?);
        let time = r.u32()?;
        let hurts = r.bool()?;
        let mut block = FallingBlock::new(state, hurts);
        block.time = time;
        (EntityKind::FallingBlock(block), FallingBlock::body_params())
      }
      TAG_ARROW => {
        let owner_is_player = r.bool()?;
        let critical = r.bool()?;
        let stuck = if r.bool()? {
          Some(BlockPos::decode(r)?)
        } else {
          None
        };
        let stuck_ticks = r.u32()?;
        let pickup = r.bool()?;
        let burning = r.bool()?;
        let owner = if owner_is_player {
          Some(EntityId::PLAYER)
        } else {
          None
        };
        let mut arrow =
          Arrow::new(owner, owner_is_player, critical, pickup, burning);
        arrow.stuck = stuck;
        arrow.stuck_ticks = stuck_ticks;
        (EntityKind::Arrow(arrow), Arrow::body_params())
      }
      TAG_PEARL => {
        let flight = r.u32()?;
        let pearl = EnderPearl::resumed(flight);
        (EntityKind::EnderPearl(pearl), EnderPearl::body_params())
      }
      TAG_THROWN => {
        let kind = decode_index(&ThrownKind::ALL, r.u8()?)?;
        let thrown = Thrown::new(kind);
        (EntityKind::Thrown(thrown), Thrown::body_params(kind))
      }
      other => {
        return Err(CodecError::InvalidValue {
          what: "entity tag",
          value: u64::from(other),
        });
      }
    };
    let body = read_body(r, params)?;
    Ok(Some(Entity {
      id,
      body,
      kind,
      age,
    }))
  }
}

/// The index of `value` in a family's `ALL` table, for a blob byte.
///
/// # Panics
///
/// When `value` is not in `all`, which cannot happen for a family's own
/// `ALL` table.
pub(crate) fn encode_index<T: PartialEq>(all: &[T], value: &T) -> u8 {
  let index = all
    .iter()
    .position(|v| v == value)
    .expect("every family value is in its ALL table");
  u8::try_from(index).expect("a family has at most 256 members")
}

/// The family value at `index` in an `ALL` table, from a blob byte.
///
/// # Errors
///
/// `CodecError::InvalidValue` when `index` is past the table.
pub(crate) fn decode_index<T: Copy>(
  all: &[T],
  index: u8,
) -> Result<T, CodecError> {
  all
    .get(usize::from(index))
    .copied()
    .ok_or(CodecError::InvalidValue {
      what: "family index",
      value: u64::from(index),
    })
}

/// Writes the body fields that a chunk blob keeps.
fn write_body(body: &Body, w: &mut BinWriter) {
  Codec::encode(&body.pos, w);
  Codec::encode(&body.prev_pos, w);
  Codec::encode(&body.velocity, w);
  w.f32(body.yaw);
  w.f32(body.pitch);
  w.f32(body.prev_yaw);
  w.f32(body.prev_pitch);
  w.bool(body.on_ground);
  w.bool(body.horizontal_collision);
  w.f64(body.fall_distance);
  w.bool(body.in_water);
  w.bool(body.in_lava);
  w.bool(body.eyes_in_water);
  w.bool(body.in_powder_snow);
  w.i32(body.fire_ticks);
  w.i32(body.frozen_ticks);
  w.i32(body.air);
}

/// Reads the body fields of a chunk blob onto `params`.
///
/// # Errors
///
/// `CodecError` for truncated data or a malformed vector.
fn read_body(
  r: &mut BinReader<'_>,
  params: BodyParams,
) -> Result<Body, CodecError> {
  let pos = Vec3::decode(r)?;
  let prev_pos = Vec3::decode(r)?;
  let velocity = Vec3::decode(r)?;
  let mut body = Body::new(pos, params);
  body.prev_pos = prev_pos;
  body.velocity = velocity;
  body.yaw = r.f32()?;
  body.pitch = r.f32()?;
  body.prev_yaw = r.f32()?;
  body.prev_pitch = r.f32()?;
  body.on_ground = r.bool()?;
  body.horizontal_collision = r.bool()?;
  body.fall_distance = r.f64()?;
  body.in_water = r.bool()?;
  body.in_lava = r.bool()?;
  body.eyes_in_water = r.bool()?;
  body.in_powder_snow = r.bool()?;
  body.fire_ticks = r.i32()?;
  body.frozen_ticks = r.i32()?;
  body.air = r.i32()?;
  Ok(body)
}

/// Reads the body fields of a retired record and drops them.
///
/// This is `read_body` without the body, for a record that is not kept
/// (see `Entity::decode`). It reads the fields in the order that
/// `write_body` writes them.
///
/// # Errors
///
/// `CodecError` for truncated data or a malformed vector.
fn skip_body(r: &mut BinReader<'_>) -> Result<(), CodecError> {
  Vec3::decode(r)?;
  Vec3::decode(r)?;
  Vec3::decode(r)?;
  r.f32()?;
  r.f32()?;
  r.f32()?;
  r.f32()?;
  r.bool()?;
  r.bool()?;
  r.f64()?;
  r.bool()?;
  r.bool()?;
  r.bool()?;
  r.bool()?;
  r.i32()?;
  r.i32()?;
  r.i32()?;
  Ok(())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::lightning_bolt::LightningBolt;
  use haiku_content::MobKind;
  use haiku_core::{Rng, Vec3};
  use haiku_player::BodyParams;

  fn bolt_at(feet: Vec3) -> Entity {
    let params = BodyParams {
      width: 0.6,
      height: 1.8,
      eye_height: 1.62,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: false,
      fire_immune: false,
    };
    Entity {
      id: EntityId(1),
      body: Body::new(feet, params),
      kind: EntityKind::LightningBolt(LightningBolt {
        life: 0,
        struck: false,
      }),
      age: 0,
    }
  }

  #[test]
  fn chunk_of_negative_feet_uses_floor() {
    let entity = bolt_at(Vec3::new(-0.5, 70.0, 16.2));
    assert_eq!(entity.chunk(), ChunkPos::new(-1, 1));
  }

  #[test]
  fn chunk_of_feet_on_a_boundary_is_the_upper_chunk() {
    let entity = bolt_at(Vec3::new(16.0, 64.0, 0.0));
    assert_eq!(entity.chunk(), ChunkPos::new(1, 0));
  }

  #[test]
  fn family_index_round_trips_over_mob_slots() {
    for kind in MobKind::ALL {
      let index = encode_index(&MobKind::SAVE_SLOTS, &Some(kind));
      let back = decode_index(&MobKind::SAVE_SLOTS, index);
      assert_eq!(back, Ok(Some(kind)));
    }
  }

  #[test]
  fn family_index_past_the_table_is_an_error() {
    let past = u8::try_from(MobKind::SAVE_SLOTS.len())
      .expect("small table");
    assert!(decode_index(&MobKind::SAVE_SLOTS, past).is_err());
  }

  /// A horse with every R447 field set away from its default.
  fn saddled_horse(content: &Content) -> Mob {
    let mut rng = Rng::new(60);
    let mut horse = Mob::new(MobKind::Horse, content, &mut rng);
    horse.love_ticks = 120;
    horse.breed_cooldown = 3000;
    horse.growth = -9000;
    horse.tamed = true;
    horse.temper = 40;
    horse.saddled = true;
    horse
  }

  /// The R447 fields of a mob entity, in the order of `Mob`.
  fn mob_state(entity: &Entity) -> (i32, i32, i32, bool, i32, bool) {
    match &entity.kind {
      EntityKind::Mob(mob) => (
        mob.love_ticks,
        mob.breed_cooldown,
        mob.growth,
        mob.tamed,
        mob.temper,
        mob.saddled,
      ),
      _ => panic!("the entity is not a mob"),
    }
  }

  #[test]
  fn r447_a_mob_entity_keeps_its_state_through_the_blob() {
    let content = Content::get();
    let feet = Vec3::new(2.5, 64.0, 2.5);
    let params = Mob::body_params(content.mob(MobKind::Horse), false);
    let entity = Entity {
      id: EntityId(1),
      body: Body::new(feet, params),
      kind: EntityKind::Mob(saddled_horse(content)),
      age: 7,
    };
    let mut w = BinWriter::new();
    entity.encode(&mut w, content);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let loaded = Entity::decode(&mut r, &mut ctx, EntityId(2))
      .expect("decodes")
      .expect("a live kind");
    r.finish().expect("the blob holds one entity");
    assert_eq!(mob_state(&loaded), (120, 3000, -9000, true, 40, true));
    assert_eq!(mob_state(&loaded), mob_state(&entity));
    assert_eq!(loaded.age, 7);
    assert_eq!(loaded.body, entity.body);
  }

  #[test]
  fn r447_a_record_from_before_the_state_loads_with_the_defaults() {
    // A save from before R447 holds `TAG_MOB`, the age, the base mob
    // fields, and the body, and no state after the base.
    let content = Content::get();
    let feet = Vec3::new(2.5, 64.0, 2.5);
    let params = Mob::body_params(content.mob(MobKind::Horse), false);
    let body = Body::new(feet, params);
    let mut w = BinWriter::new();
    w.u8(TAG_MOB);
    w.u32(7);
    saddled_horse(content).encode(&mut w);
    write_body(&body, &mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let loaded = Entity::decode(&mut r, &mut ctx, EntityId(2))
      .expect("decodes")
      .expect("a live kind");
    r.finish().expect("nothing follows the body");
    assert_eq!(mob_state(&loaded), (0, 0, 0, false, 0, false));
    assert_eq!(loaded.age, 7);
    assert_eq!(loaded.body, body);
  }

  /// The bytes of one Creeper as a state record (`TAG_MOB_STATE`).
  fn creeper_blob(content: &Content, id: u64) -> Vec<u8> {
    let feet = Vec3::new(2.5, 64.0, 2.5);
    let params = Mob::body_params(content.mob(MobKind::Creeper), false);
    let mob = Mob::new(MobKind::Creeper, content, &mut Rng::new(id));
    let entity = Entity {
      id: EntityId(1),
      body: Body::new(feet, params),
      kind: EntityKind::Mob(mob),
      age: 7,
    };
    let mut w = BinWriter::new();
    entity.encode(&mut w, content);
    w.into_bytes()
  }

  #[test]
  fn spec_1_a_state_record_in_a_retired_slot_is_dropped() {
    let content = Content::get();
    let mut bytes = creeper_blob(content, 3);
    // The tag is one byte and the age four, so the slot is byte five.
    assert_eq!(bytes[5], 6, "the Creeper keeps its old save slot");
    bytes[5] = 7;
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let kept = Entity::decode(&mut r, &mut ctx, EntityId(2));
    assert!(kept.expect("decodes").is_none(), "the mob is dropped");
    r.finish().expect("the retired record is read in full");
  }

  #[test]
  fn spec_1_a_retired_record_keeps_the_next_record_aligned() {
    let content = Content::get();
    let feet = Vec3::new(2.5, 64.0, 2.5);
    // A pre-R447 record of a Creeper: tag, age, base mob, body.
    let creeper = Mob::new(MobKind::Creeper, content, &mut Rng::new(4));
    let creeper_def = content.mob(MobKind::Creeper);
    let creeper_params = Mob::body_params(creeper_def, false);
    let mut w = BinWriter::new();
    w.u8(TAG_MOB);
    w.u32(7);
    creeper.encode(&mut w);
    write_body(&Body::new(feet, creeper_params), &mut w);
    // Then a Horse as a state record, which must still read.
    let horse_params = Mob::body_params(content.mob(MobKind::Horse), false);
    let horse = Entity {
      id: EntityId(1),
      body: Body::new(feet, horse_params),
      kind: EntityKind::Mob(saddled_horse(content)),
      age: 9,
    };
    horse.encode(&mut w, content);
    let mut bytes = w.into_bytes();
    // The tag is one byte and the age four, so the slot is byte five.
    assert_eq!(bytes[5], 6, "the Creeper keeps its old save slot");
    bytes[5] = 7;
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let first = Entity::decode(&mut r, &mut ctx, EntityId(2));
    assert!(first.expect("decodes").is_none(), "the mob is dropped");
    let second = Entity::decode(&mut r, &mut ctx, EntityId(3));
    let second = second.expect("decodes").expect("a live kind");
    r.finish().expect("nothing follows the horse");
    assert_eq!(mob_state(&second), (120, 3000, -9000, true, 40, true));
    assert_eq!(second.body, horse.body);
    assert_eq!(second.age, 9);
  }
}
