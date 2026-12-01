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

/// Chunk blob tag of a mob (structural, R108).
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
        w.u8(TAG_MOB);
        w.u32(self.age);
        mob.encode(w);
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
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown tag or family index,
  /// an unknown item, or a value out of its domain.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
    id: EntityId,
  ) -> Result<Entity, CodecError> {
    let content = ctx.content;
    let tag = r.u8()?;
    let age = r.u32()?;
    let (kind, params) = match tag {
      TAG_MOB => {
        let mob = Mob::decode(r)?;
        let params = Mob::body_params(content.mob(mob.kind));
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
    Ok(Entity {
      id,
      body,
      kind,
      age,
    })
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

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::lightning_bolt::LightningBolt;
  use haiku_content::MobKind;
  use haiku_core::Vec3;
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
  fn family_index_round_trips_over_mob_kinds() {
    for kind in MobKind::ALL {
      let index = encode_index(&MobKind::ALL, &kind);
      assert_eq!(decode_index(&MobKind::ALL, index), Ok(kind));
    }
  }

  #[test]
  fn family_index_past_the_table_is_an_error() {
    let past = u8::try_from(MobKind::ALL.len()).expect("small table");
    assert!(decode_index(&MobKind::ALL, past).is_err());
  }
}
