//! Entity: id, body, and kind data of one entity.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockStateId, Content, DecodeContext, ThrownKind, WoodType,
};
use haiku_core::{
  BinReader, BinWriter, BlockPos, ChunkPos, Codec, CodecError, EntityId,
  Vec3,
};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams};

use crate::arrow::Arrow;
use crate::boat::Boat;
use crate::defender::Defender;
use crate::ender_pearl::EnderPearl;
use crate::eye_flight::EyeFlight;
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
/// (structural, R447). Every mob but those of `TAG_MOB_GEAR` is written
/// with it. Its layout is the
/// `TAG_MOB` fields, then `Mob::encode_state`. The data version is
/// unchanged, so a build from before R447 refuses this tag with an
/// unknown entity tag rather than reading the mob wrong.
const TAG_MOB_STATE: u8 = 8;

/// The tag of a zombie, skeleton or wither skeleton, with what it carries
/// and wears (structural, R527). Its layout is the `TAG_MOB_STATE`
/// fields, then `Mob::encode_gear`; every other mob is still written with
/// `TAG_MOB_STATE`. A record of either older tag reads as a creature with
/// no gear, except that a skeleton gets its bow and a wither skeleton its
/// sword back (`Mob::restore_legacy_gear`), so the data version is
/// unchanged. A build from before R527 refuses this tag with an unknown
/// entity tag rather than reading the mob wrong.
const TAG_MOB_GEAR: u8 = 9;

/// The tag of a defender of a stronghold fight (structural, R534). Its
/// layout is the `TAG_MOB_STATE` fields, then the gear of
/// `Mob::encode_gear` for the kinds that carry things (`Mob::has_gear`),
/// then the `Defender` mark. Every other mob is written as before, so an
/// old save loads unchanged. A build from before R534 refuses this tag
/// with an unknown entity tag rather than reading the mob wrong.
const TAG_MOB_DEFENDER: u8 = 10;

/// The tag of a boat, with the index of its wood (R554).
const TAG_BOAT: u8 = 11;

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
        w.u8(if mob.is_defender() {
          TAG_MOB_DEFENDER
        } else if mob.has_gear() {
          TAG_MOB_GEAR
        } else {
          TAG_MOB_STATE
        });
        w.u32(self.age);
        mob.encode(w);
        mob.encode_state(w);
        if mob.has_gear() {
          mob.encode_gear(w, c);
        }
        if let Some(tag) = mob.defender() {
          tag.encode(w);
        }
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
        // R536: a thrown eye adds its flight after the kind byte. Every
        // older kind writes nothing more, so old saves read as before.
        if let Some(flight) = &thrown.eye {
          w.f64(flight.target_x);
          w.f64(flight.target_z);
          w.u32(flight.ticks);
        }
      }
      EntityKind::Boat(boat) => {
        w.u8(TAG_BOAT);
        w.u32(self.age);
        w.u8(encode_index(&WoodType::ALL, &boat.wood));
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
      TAG_MOB | TAG_MOB_STATE | TAG_MOB_GEAR | TAG_MOB_DEFENDER => {
        let Some(mut mob) = Mob::decode(r)? else {
          // A retired slot: the record is read to its end, then dropped.
          // No defender was ever written in a retired slot.
          if tag == TAG_MOB_DEFENDER {
            return Err(CodecError::InvalidValue {
              what: "defender in a retired slot",
              value: u64::from(tag),
            });
          }
          if tag != TAG_MOB {
            Mob::skip_state(r)?;
          }
          if tag == TAG_MOB_GEAR {
            Mob::skip_gear(r, ctx)?;
          }
          skip_body(r)?;
          return Ok(None);
        };
        if tag != TAG_MOB {
          mob.decode_state(r)?;
        }
        if tag == TAG_MOB_GEAR || (tag == TAG_MOB_DEFENDER && mob.has_gear())
        {
          mob.decode_gear(r, ctx)?;
        } else {
          mob.restore_legacy_gear(content);
        }
        if tag == TAG_MOB_DEFENDER {
          mob.make_defender(Defender::decode(r)?);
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
        let thrown = if kind == ThrownKind::EyeOfEnder {
          let target_x = r.f64()?;
          let target_z = r.f64()?;
          let ticks = r.u32()?;
          if !target_x.is_finite() || !target_z.is_finite() {
            return Err(CodecError::InvalidValue {
              what: "thrown eye target",
              value: 0,
            });
          }
          Thrown::eye_resumed(EyeFlight {
            target_x,
            target_z,
            ticks,
          })
        } else {
          Thrown::new(kind)
        };
        (EntityKind::Thrown(thrown), Thrown::body_params(kind))
      }
      TAG_BOAT => {
        let wood = decode_index(&WoodType::ALL, r.u8()?)?;
        (EntityKind::Boat(Boat::new(wood)), Boat::body_params())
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
  use haiku_content::{
    ArmorMaterial, ArmorPiece, ItemKind, MobKind, ToolKind, ToolMaterial,
  };
  use haiku_core::{Rng, Vec3};
  use haiku_items::EquipmentSlot;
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

  /// A zombie with an iron sword, a golden helmet, a worn sword and the
  /// left hand (R527).
  fn armed_zombie(content: &Content) -> Mob {
    let mut zombie = Mob::new(MobKind::Zombie, content, &mut Rng::new(70));
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mut held = ItemStack::of(sword, 1, content);
    held.damage = 12;
    zombie.equip(EquipmentSlot::Mainhand, Some(held), content);
    let cap = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden);
    let helmet = ItemStack::of(cap, 1, content);
    zombie.equip(EquipmentSlot::Head, Some(helmet), content);
    zombie.set_left_handed(true);
    zombie
  }

  /// The record of `mob` as an entity at (2.5, 64, 2.5).
  fn record_of(mob: Mob, content: &Content) -> (Vec<u8>, Entity) {
    let params = Mob::body_params(content.mob(mob.kind), mob.is_baby());
    let entity = Entity {
      id: EntityId(1),
      body: Body::new(Vec3::new(2.5, 64.0, 2.5), params),
      kind: EntityKind::Mob(mob),
      age: 7,
    };
    let mut w = BinWriter::new();
    entity.encode(&mut w, content);
    (w.into_bytes(), entity)
  }

  fn load(bytes: &[u8], content: &'static Content) -> Entity {
    let mut r = BinReader::new(bytes);
    let mut ctx = DecodeContext::new(content);
    let loaded = Entity::decode(&mut r, &mut ctx, EntityId(2))
      .expect("decodes")
      .expect("a live kind");
    r.finish().expect("the record is read in full");
    loaded
  }

  fn gear_of(entity: &Entity) -> &Mob {
    match &entity.kind {
      EntityKind::Mob(mob) => mob,
      _ => panic!("the entity is not a mob"),
    }
  }

  #[test]
  fn r527_a_creature_keeps_its_gear_and_hand_through_the_blob() {
    let content = Content::get();
    let (bytes, entity) = record_of(armed_zombie(content), content);
    assert_eq!(bytes[0], TAG_MOB_GEAR, "the new tag");
    let loaded = load(&bytes, content);
    let mob = gear_of(&loaded);
    assert_eq!(mob.equipment(), gear_of(&entity).equipment());
    assert!(mob.equipment().left_handed());
    let held = mob.equipped(EquipmentSlot::Mainhand).expect("a sword");
    assert_eq!(held.damage, 12, "its wear is kept");
    assert!(mob.equipped(EquipmentSlot::Head).is_some());
    assert_eq!(loaded.body, entity.body);
  }

  #[test]
  fn r527_a_bow_less_skeleton_stays_bow_less_through_the_blob() {
    let content = Content::get();
    let mut skeleton =
      Mob::new(MobKind::Skeleton, content, &mut Rng::new(71));
    skeleton.equip(EquipmentSlot::Mainhand, None, content);
    let (bytes, _) = record_of(skeleton, content);
    let loaded = load(&bytes, content);
    assert!(gear_of(&loaded).equipment().is_empty());
  }

  #[test]
  fn r527_a_creature_that_carries_nothing_keeps_the_state_tag() {
    let content = Content::get();
    let creeper = Mob::new(MobKind::Creeper, content, &mut Rng::new(72));
    let (bytes, _) = record_of(creeper, content);
    assert_eq!(bytes[0], TAG_MOB_STATE);
  }

  #[test]
  fn r527_an_old_record_without_the_tag_loads_with_no_gear() {
    // A save from before R527 holds `TAG_MOB_STATE` or `TAG_MOB` for a
    // zombie, a skeleton and a wither skeleton alike.
    let content = Content::get();
    for tag in [TAG_MOB, TAG_MOB_STATE] {
      for kind in
        [MobKind::Zombie, MobKind::Skeleton, MobKind::WitherSkeleton]
      {
        let mut mob = Mob::new(kind, content, &mut Rng::new(73));
        mob.equip(EquipmentSlot::Mainhand, None, content);
        let params = Mob::body_params(content.mob(kind), mob.is_baby());
        let body = Body::new(Vec3::new(2.5, 64.0, 2.5), params);
        let mut w = BinWriter::new();
        w.u8(tag);
        w.u32(7);
        mob.encode(&mut w);
        if tag == TAG_MOB_STATE {
          mob.encode_state(&mut w);
        }
        write_body(&body, &mut w);
        let loaded = load(&w.into_bytes(), content);
        let got = gear_of(&loaded);
        assert_eq!(got.kind, kind);
        assert!(got.equipped(EquipmentSlot::Head).is_none());
        assert!(!got.equipment().left_handed());
        let hand = got
          .equipped(EquipmentSlot::Mainhand)
          .map(|s| s.def(content).kind);
        let want = match kind {
          MobKind::Skeleton => Some(ItemKind::Bow),
          MobKind::WitherSkeleton => {
            Some(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone))
          }
          _ => None,
        };
        assert_eq!(hand, want, "{kind:?} under tag {tag}");
      }
    }
  }

  #[test]
  fn r527_gear_on_a_creature_that_carries_nothing_is_refused() {
    let content = Content::get();
    let (mut bytes, _) = record_of(armed_zombie(content), content);
    // The tag is one byte and the age four, so the slot is byte five.
    let creeper = Some(MobKind::Creeper);
    bytes[5] = encode_index(&MobKind::SAVE_SLOTS, &creeper);
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    assert!(Entity::decode(&mut r, &mut ctx, EntityId(2)).is_err());
  }

  #[test]
  fn r527_a_retired_record_with_gear_keeps_the_next_record_aligned() {
    let content = Content::get();
    let (mut bytes, _) = record_of(armed_zombie(content), content);
    let retired = bytes[5];
    assert_ne!(retired, 7, "the zombie is not in the retired slot");
    bytes[5] = 7;
    let horse = Entity {
      id: EntityId(1),
      body: Body::new(
        Vec3::new(2.5, 64.0, 2.5),
        Mob::body_params(content.mob(MobKind::Horse), false),
      ),
      kind: EntityKind::Mob(saddled_horse(content)),
      age: 9,
    };
    let mut w = BinWriter::new();
    horse.encode(&mut w, content);
    bytes.extend(w.into_bytes());
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let first = Entity::decode(&mut r, &mut ctx, EntityId(2));
    assert!(first.expect("decodes").is_none(), "the mob is dropped");
    let second = Entity::decode(&mut r, &mut ctx, EntityId(3));
    let second = second.expect("decodes").expect("a live kind");
    r.finish().expect("nothing follows the horse");
    assert_eq!(mob_state(&second), (120, 3000, -9000, true, 40, true));
  }
}
