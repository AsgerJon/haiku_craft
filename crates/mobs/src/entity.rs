//! Entity: id, body, and kind data of one entity.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockStateId, Content, ContentCodec, DecodeContext, Enchantment,
  ThrownKind, WoodType,
};
use haiku_core::{
  BinReader, BinWriter, BlockPos, ChunkPos, Codec, CodecError, EntityId,
  Vec3,
};
use haiku_items::{Container, ItemStack};
use haiku_player::{Body, BodyParams};

use crate::arrow::Arrow;
use crate::boat::{Boat, BOAT_CHEST_SLOTS};
use crate::defender::Defender;
use crate::effect_cloud::EffectCloud;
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

/// Chunk blob tag of a falling block with the bare number of its state
/// (structural, R108). Saves from before R572 hold it. The numbers move
/// when a build adds a block, so no record is written with it any more.
const TAG_FALLING: u8 = 4;

/// Chunk blob tag of a falling block whose state is written by name, as a
/// chunk palette writes it (Spec 11.9, L5378; R572). The other fields are
/// those of `TAG_FALLING`. 11 is the boat, 12 and 13 belong to the potion
/// cloud and the tipped arrow (R548), and 15 to the villager (R574). A
/// build from before R572 refuses this tag with an unknown entity tag.
const TAG_FALLING_NAMED: u8 = 14;

/// Chunk blob tag of an arrow (structural, R108).
const TAG_ARROW: u8 = 5;

/// The tag of a thrown ender pearl (R199).
const TAG_PEARL: u8 = 6;

/// The tag of a thrown item in flight, a Snowball, Egg, Fire Charge, Wind
/// Charge, or Experience Bottle (R367). Its kind is one index byte. A
/// thrown eye adds its flight (R536), and a thrown potion the slot record
/// of its stack (R548).
const TAG_THROWN: u8 = 7;

/// The tag of a mob with the breeding, taming, and saddle state
/// (structural, R447). Every mob without gear is written with it, except
/// a villager (`TAG_MOB_VILLAGER`) and a mooshroom that remembers a flower
/// (`TAG_MOB_FLOWER`). Its layout is the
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

/// The tag of a boat, with the index of its wood (R554). From R568 the
/// byte of the wood may carry `BOAT_CHEST_FLAG`, and the record of such a
/// boat goes on with its chest.
const TAG_BOAT: u8 = 11;

/// The bit of a boat's wood byte that marks a boat with a chest
/// (structural, R568). The 27 slots of the chest follow the byte, each
/// written as `ItemStack::encode_slot` writes it. A wood index is below
/// 13, so no record from before R568 has the bit: a plain boat is written
/// and read as before, and an old save loads unchanged. A build from
/// before R568 refuses a byte with the bit as a family index out of range
/// rather than reading the boat wrong.
const BOAT_CHEST_FLAG: u8 = 0x80;

/// The tag of an area effect cloud (R548). Its layout is the age, then
/// `EffectCloud::encode`. A build from before R548 refuses this tag with
/// an unknown entity tag.
const TAG_CLOUD: u8 = 12;

/// The tag of a tipped arrow (R548). Its layout is the `TAG_ARROW`
/// fields, then the slot record of the Tipped Arrow it was shot as. A
/// plain arrow is still written with `TAG_ARROW`, so an old save loads
/// unchanged, and a build from before R548 refuses this tag with an
/// unknown entity tag rather than reading the arrow wrong.
const TAG_TIPPED_ARROW: u8 = 13;

/// The tag of a villager (structural, R574) and of a zombie villager
/// (R576). Its layout is the `TAG_MOB_STATE` fields, then the gear of
/// `Mob::encode_gear` for a kind that carries things (`Mob::has_gear`; the
/// zombie villager does and the villager does not), then what
/// `Villager::encode` writes: a form byte, a length and the block. A
/// villager of an older save has `TAG_MOB` or `TAG_MOB_STATE` and
/// loads with no job, no places and no biome type, which its first tick
/// gives it. A build from before R574 refuses this tag with an unknown
/// entity tag rather than reading the villager wrong.
const TAG_MOB_VILLAGER: u8 = 15;

/// The tag of a brown mooshroom that remembers a flower (structural; stew
/// document, 6.2: "The memory is saved with the mooshroom"; R596). Its
/// layout is the `TAG_MOB_STATE` fields, then `Mob::encode_flower`. One that
/// remembers none has `TAG_MOB_STATE`. No older build knows the creature.
const TAG_MOB_FLOWER: u8 = 16;

/// The tag of an arrow that a creature shot (structural, R690). Its layout
/// is the `TAG_ARROW` fields, then the damage number of its shot, its Power,
/// its Punch, whether it hurts nobody any more, and the slot record of the
/// Tipped Arrow that it is, which is empty for a plain one. An arrow of the
/// player is written as before. A creature's arrow in an older save has
/// `TAG_ARROW` and flies on as it did there, with the damage number 2. A
/// build from before R690 refuses this tag with an unknown entity tag rather
/// than reading the arrow wrong.
const TAG_MOB_ARROW: u8 = 17;

/// Field name for a thrown potion whose stack is missing or holds no
/// potion type (R548).
const THROWN_POTION_FIELD: &str = "thrown potion stack";

/// Field name for a tipped arrow whose stack is missing or holds no
/// potion type (R548).
const ARROW_TIP_FIELD: &str = "tipped arrow stack";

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
        } else if mob.villager().is_some() {
          TAG_MOB_VILLAGER
        } else if mob.remembered_flower().is_some() {
          TAG_MOB_FLOWER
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
        } else if mob.remembered_flower().is_some() {
          // R596: a mooshroom has no gear and is no villager.
          mob.encode_flower(w);
        }
        // R574: never both, since a villager is no defender.
        if let Some(villager) = mob.villager() {
          villager.encode(w, c);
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
        w.u8(TAG_FALLING_NAMED);
        w.u32(self.age);
        w.str(&c.blocks.describe(block.state));
        w.u32(block.time);
        w.bool(block.hurts_entities);
      }
      EntityKind::Arrow(arrow) => {
        // R548: a tipped arrow has a tag of its own and adds its stack
        // after the fields of a plain one. So has a creature's (R690).
        w.u8(if arrow.base.is_some() {
          TAG_MOB_ARROW
        } else if arrow.tip.is_some() {
          TAG_TIPPED_ARROW
        } else {
          TAG_ARROW
        });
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
        if let Some(base) = arrow.base {
          w.f64(base);
          w.u8(arrow.power);
          w.u8(arrow.punch);
          w.bool(arrow.spent);
        }
        if arrow.base.is_some() || arrow.tip.is_some() {
          ItemStack::encode_slot(&arrow.tip, w, c);
        }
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
        // R548: a thrown potion adds the slot record of its stack.
        if thrown.potion.is_some() {
          ItemStack::encode_slot(&thrown.potion, w, c);
        }
      }
      EntityKind::Boat(boat) => {
        w.u8(TAG_BOAT);
        w.u32(self.age);
        // R564: by `WITH_BOAT`, the first eleven of `ALL` in its order,
        // so the bytes are those of R554.
        let wood = encode_index(&WoodType::WITH_BOAT, &boat.wood);
        // R568: a boat with a chest marks its wood byte and adds its
        // slots. A plain boat writes the byte alone, as it always did.
        match &boat.chest {
          Some(chest) => {
            assert!(
              chest.len() == BOAT_CHEST_SLOTS,
              "the chest of a boat has {BOAT_CHEST_SLOTS} slots, not {}",
              chest.len()
            );
            w.u8(wood | BOAT_CHEST_FLAG);
            for index in 0..BOAT_CHEST_SLOTS {
              ItemStack::encode_slot(&chest.slot(index).cloned(), w, c);
            }
          }
          None => w.u8(wood),
        }
      }
      EntityKind::LightningBolt(_) => {
        panic!("a lightning bolt is never saved (Spec 8.10.7)");
      }
      EntityKind::EffectCloud(cloud) => {
        w.u8(TAG_CLOUD);
        w.u32(self.age);
        cloud.encode(w);
      }
    }
    write_body(&self.body, w);
  }

  /// Reads one entity from a chunk blob, with the fresh id `id`.
  ///
  /// Arrows owned by the player keep the player as owner; every other
  /// owner becomes none, and a hunt target is reset to idle (R31). A
  /// creature's arrow still hurts as one (`Arrow::base`; R690).
  ///
  /// A mob in a retired save slot (see `MobKind::SAVE_SLOTS`) is read
  /// in full, so the blob stays aligned, and `Ok(None)` is returned:
  /// the mob is dropped. So is a dropped item whose item the catalog
  /// lacks, and a falling block whose state it lacks; their names are
  /// noted in `ctx` (Spec 11.9, L5378; R13, R572).
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown tag or family index,
  /// a dropped item with an empty slot, or a value out of its domain.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
    id: EntityId,
  ) -> Result<Option<Entity>, CodecError> {
    let content = ctx.content;
    let tag = r.u8()?;
    let age = r.u32()?;
    let (kind, params) = match tag {
      TAG_MOB
      | TAG_MOB_STATE
      | TAG_MOB_GEAR
      | TAG_MOB_DEFENDER
      | TAG_MOB_VILLAGER
      | TAG_MOB_FLOWER => {
        let Some(mut mob) = Mob::decode(r)? else {
          // A retired slot: the record is read to its end, then dropped.
          // No defender was ever written in a retired slot.
          if tag == TAG_MOB_DEFENDER {
            return Err(CodecError::InvalidValue {
              what: "defender in a retired slot",
              value: u64::from(tag),
            });
          }
          // R574: no villager either.
          if tag == TAG_MOB_VILLAGER {
            return Err(CodecError::InvalidValue {
              what: "villager in a retired slot",
              value: u64::from(tag),
            });
          }
          // R596: nor a mooshroom.
          if tag == TAG_MOB_FLOWER {
            return Err(CodecError::InvalidValue {
              what: "mooshroom in a retired slot",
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
        let marked = tag == TAG_MOB_DEFENDER || tag == TAG_MOB_VILLAGER;
        if tag == TAG_MOB_GEAR || (marked && mob.has_gear()) {
          mob.decode_gear(r, ctx)?;
        } else {
          mob.restore_legacy_gear(content);
        }
        if tag == TAG_MOB_DEFENDER {
          if mob.villager().is_some() {
            return Err(CodecError::InvalidValue {
              what: "villager as a defender",
              value: u64::from(tag),
            });
          }
          mob.make_defender(Defender::decode(r)?);
        }
        if tag == TAG_MOB_VILLAGER {
          mob.decode_villager(r, ctx)?;
        }
        if tag == TAG_MOB_FLOWER {
          mob.decode_flower(r)?;
        }
        let params =
          Mob::body_params(content.mob(mob.kind), mob.is_baby());
        (EntityKind::Mob(mob), params)
      }
      TAG_ITEM => {
        let unknown_before = ctx.unknown_items.len();
        let Some(stack) = ItemStack::decode_slot(r, ctx)? else {
          if ctx.unknown_items.len() == unknown_before {
            return Err(CodecError::InvalidValue {
              what: "item entity stack",
              value: 0,
            });
          }
          // The item is unknown and its name noted (R13, R572). The
          // record is read to its end: the pickup delay, the health and
          // the two flags, then the body.
          r.i32()?;
          r.f32()?;
          r.bool()?;
          r.bool()?;
          skip_body(r)?;
          return Ok(None);
        };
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
        // R572: a number past the table names no state of this build, and
        // the first look at it would panic.
        if state.index() >= content.blocks.state_count() {
          note_block(ctx, &format!("block state {}", state.0));
          skip_body(r)?;
          return Ok(None);
        }
        let mut block = FallingBlock::new(state, hurts);
        block.time = time;
        (EntityKind::FallingBlock(block), FallingBlock::body_params())
      }
      TAG_FALLING_NAMED => {
        let name = r.str(r.remaining())?;
        let time = r.u32()?;
        let hurts = r.bool()?;
        // R572: APPROX, a state whose block still exists and whose
        // properties do not fit it any more counts as unknown too.
        let Ok(state) = content.blocks.parse_state(name) else {
          note_block(ctx, name);
          skip_body(r)?;
          return Ok(None);
        };
        let mut block = FallingBlock::new(state, hurts);
        block.time = time;
        (EntityKind::FallingBlock(block), FallingBlock::body_params())
      }
      TAG_ARROW | TAG_TIPPED_ARROW | TAG_MOB_ARROW => {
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
        if tag == TAG_TIPPED_ARROW {
          arrow.set_tip(potion_stack(r, ctx, ARROW_TIP_FIELD)?);
        }
        if tag == TAG_MOB_ARROW {
          arrow = read_shot(arrow, r, ctx)?;
        }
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
        } else if kind.potion_form().is_some() {
          Thrown::potion(kind, potion_stack(r, ctx, THROWN_POTION_FIELD)?)
        } else {
          Thrown::new(kind)
        };
        (EntityKind::Thrown(thrown), Thrown::body_params(kind))
      }
      TAG_BOAT => {
        let byte = r.u8()?;
        // R564: Crimson and Warped, the last two of `ALL`, have no boat
        // item, and a boat of them could not be broken or named.
        let wood =
          decode_index(&WoodType::WITH_BOAT, byte & !BOAT_CHEST_FLAG)?;
        let mut boat = Boat::new(wood);
        // R568: the slots of the chest follow a marked wood byte.
        if byte & BOAT_CHEST_FLAG != 0 {
          let mut slots = Vec::with_capacity(BOAT_CHEST_SLOTS);
          for _ in 0..BOAT_CHEST_SLOTS {
            slots.push(ItemStack::decode_slot(r, ctx)?);
          }
          boat.chest = Some(Container::from_slots(slots));
        }
        (EntityKind::Boat(boat), Boat::body_params())
      }
      TAG_CLOUD => {
        let cloud = EffectCloud::decode(r, age)?;
        let params = EffectCloud::body_params(cloud.radius(age));
        (EntityKind::EffectCloud(cloud), params)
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

/// Reads what the record of a creature's arrow adds to that of any arrow,
/// onto `arrow` (`TAG_MOB_ARROW`; R690).
///
/// # Errors
///
/// `CodecError` for truncated data, a damage number that is negative or not
/// finite, a level that Power or Punch does not have, or a stack that is no
/// tipped arrow.
fn read_shot(
  arrow: Arrow,
  r: &mut BinReader<'_>,
  ctx: &mut DecodeContext,
) -> Result<Arrow, CodecError> {
  let base = r.f64()?;
  if !base.is_finite() || base < 0.0 {
    return Err(CodecError::InvalidValue {
      what: "damage number of an arrow",
      value: base.to_bits(),
    });
  }
  let (power, punch) = (r.u8()?, r.u8()?);
  for (level, of) in
    [(power, Enchantment::Power), (punch, Enchantment::Punch)]
  {
    if level > of.max_level() {
      return Err(CodecError::InvalidValue {
        what: "enchantment level of an arrow",
        value: u64::from(level),
      });
    }
  }
  let mut arrow = arrow.with_base(base).with_power(power).with_punch(punch);
  arrow.spent = r.bool()?;
  if let Some(tip) = ItemStack::decode_slot(r, ctx)? {
    if tip.potion.is_none() {
      return Err(CodecError::InvalidValue {
        what: ARROW_TIP_FIELD,
        value: 0,
      });
    }
    arrow.set_tip(tip);
  }
  Ok(arrow)
}

/// Notes `name` as a block the catalog lacks, once (R13, R572).
fn note_block(ctx: &mut DecodeContext, name: &str) {
  if !ctx.unknown_blocks.iter().any(|known| known == name) {
    ctx.unknown_blocks.push(name.to_string());
  }
}

/// Reads the slot record of the potion stack that a thrown potion or a
/// tipped arrow carries (R548).
///
/// # Errors
///
/// `CodecError` for a malformed record, and `InvalidValue` under `what`
/// for an empty slot, an item the catalog lacks, or a stack that holds no
/// potion type.
fn potion_stack(
  r: &mut BinReader<'_>,
  ctx: &mut DecodeContext,
  what: &'static str,
) -> Result<ItemStack, CodecError> {
  let bad = CodecError::InvalidValue { what, value: 0 };
  let stack = ItemStack::decode_slot(r, ctx)?.ok_or(bad)?;
  if stack.potion.is_none() {
    return Err(bad);
  }
  Ok(stack)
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
  use crate::villager::tests::full_villager;
  use crate::villager::Villager;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, ItemKind, MobKind, PotionBase,
    PotionTier, PotionType, SmallFlower, StatusEffect, ToolKind,
    ToolMaterial,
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

  /// An entity of `kind` at (2.5, 64, 2.5), 7 ticks old.
  fn thing(kind: EntityKind, params: BodyParams) -> Entity {
    Entity {
      id: EntityId(1),
      body: Body::new(Vec3::new(2.5, 64.0, 2.5), params),
      kind,
      age: 7,
    }
  }

  /// `count` sticks lying on the ground, which the player threw.
  fn sticks(content: &Content, count: u8) -> Entity {
    let stack = ItemStack::of(ItemKind::Stick, count, content);
    let mut item = ItemEntity::new(stack, Some(EntityId::PLAYER));
    item.no_expire = true;
    thing(EntityKind::Item(item), ItemEntity::body_params())
  }

  /// A chipped anvil in flight, 30 ticks after it left its place.
  fn falling_anvil(content: &Content) -> Entity {
    use haiku_content::{BlockKind, PropertyKey};
    let blocks = &content.blocks;
    let state = blocks.default_state(BlockKind::ChippedAnvil);
    let turned = blocks.with_value(state, PropertyKey::HorizontalFacing, 1);
    let mut block = FallingBlock::new(turned, true);
    block.time = 30;
    thing(EntityKind::FallingBlock(block), FallingBlock::body_params())
  }

  /// `bytes` with the one run of `from` in it replaced by `to`, which is
  /// as long.
  fn renamed(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len(), "the length prefix stays true");
    let at = bytes
      .windows(from.len())
      .position(|run| run == from)
      .expect("the name is in the record");
    let mut out = bytes.to_vec();
    out[at..at + to.len()].copy_from_slice(to);
    out
  }

  #[test]
  fn r572_a_dropped_item_of_an_unknown_kind_is_dropped_alone() {
    let content = Content::get();
    let mut w = BinWriter::new();
    sticks(content, 3).encode(&mut w, content);
    let mut bytes = renamed(&w.into_bytes(), b"stick", b"stixk");
    let mut w = BinWriter::new();
    let next = sticks(content, 5);
    next.encode(&mut w, content);
    bytes.extend(w.into_bytes());
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let first = Entity::decode(&mut r, &mut ctx, EntityId(1));
    assert!(first.expect("no error").is_none(), "the item is dropped");
    assert_eq!(ctx.unknown_items, vec!["stixk".to_string()]);
    let second = Entity::decode(&mut r, &mut ctx, EntityId(1))
      .expect("the next record is aligned")
      .expect("a known item");
    assert_eq!(second, next);
    r.finish().expect("nothing follows");
  }

  #[test]
  fn r572_a_dropped_item_with_an_empty_slot_is_still_an_error() {
    let content = Content::get();
    let mut w = BinWriter::new();
    w.u8(TAG_ITEM);
    w.u32(7);
    ItemStack::encode_slot(&None, &mut w, content);
    let bytes = w.into_bytes();
    let mut ctx = DecodeContext::new(content);
    let got =
      Entity::decode(&mut BinReader::new(&bytes), &mut ctx, EntityId(1));
    assert!(matches!(
      got,
      Err(CodecError::InvalidValue {
        what: "item entity stack",
        ..
      })
    ));
  }

  #[test]
  fn r572_a_falling_block_is_saved_by_the_name_of_its_state() {
    let content = Content::get();
    let anvil = falling_anvil(content);
    let mut w = BinWriter::new();
    anvil.encode(&mut w, content);
    let bytes = w.into_bytes();
    assert_eq!(bytes[0], TAG_FALLING_NAMED);
    assert_eq!(load(&bytes, content).kind, anvil.kind);
    assert_eq!(load(&bytes, content).body, anvil.body);
    // A build that lacks the block drops it and says its name, and the
    // record is read to its end.
    let gone = renamed(&bytes, b"chipped_anvil", b"chipped_anvyl");
    let mut r = BinReader::new(&gone);
    let mut ctx = DecodeContext::new(content);
    let got = Entity::decode(&mut r, &mut ctx, EntityId(1));
    assert!(got.expect("no error").is_none(), "the block is dropped");
    assert_eq!(ctx.unknown_blocks.len(), 1);
    assert!(ctx.unknown_blocks[0].starts_with("chipped_anvyl"));
    r.finish().expect("the record is read in full");
  }

  #[test]
  fn r572_a_falling_block_of_an_old_save_still_loads() {
    let content = Content::get();
    let anvil = falling_anvil(content);
    let EntityKind::FallingBlock(block) = &anvil.kind else {
      panic!("a falling block");
    };
    // The record of a build before R572, with the state's number.
    let old = |number: u16| -> Vec<u8> {
      let mut w = BinWriter::new();
      w.u8(TAG_FALLING);
      w.u32(7);
      w.u16(number);
      w.u32(30);
      w.bool(true);
      write_body(&anvil.body, &mut w);
      w.into_bytes()
    };
    assert_eq!(load(&old(block.state.0), content).kind, anvil.kind);
    // A number that this build has no state for.
    let bytes = old(u16::MAX);
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content);
    let got = Entity::decode(&mut r, &mut ctx, EntityId(1));
    assert!(got.expect("no error").is_none(), "the block is dropped");
    assert_eq!(ctx.unknown_blocks, vec!["block state 65535".to_string()]);
    r.finish().expect("the record is read in full");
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

  /// The record of an entity of `kind` with a body of `params`, aged 7
  /// ticks and moving, and that entity (R548).
  fn r548_record(kind: EntityKind, params: BodyParams) -> (Vec<u8>, Entity) {
    let content = Content::get();
    let mut body = Body::new(Vec3::new(2.5, 64.0, 2.5), params);
    body.velocity = Vec3::new(0.25, -0.5, 0.0);
    let entity = Entity {
      id: EntityId(1),
      body,
      kind,
      age: 7,
    };
    let mut w = BinWriter::new();
    entity.encode(&mut w, content);
    (w.into_bytes(), entity)
  }

  /// A potion item of `kind` that holds long Poison (R548).
  fn r548_poison(kind: ItemKind) -> ItemStack {
    let content = Content::get();
    let poison = PotionType::new(PotionBase::Poison, PotionTier::Long);
    ItemStack::of(kind, 1, content).with_potion(poison, content)
  }

  #[test]
  fn r548_the_entity_tags_are_append_only() {
    // The tags a save may hold, in the order they were given out. The two
    // of R548 follow the boat's 11, the falling block by name of R572 has
    // 14, the villager of R574 has 15, the mooshroom of R596 has 16, the
    // creature's arrow of R690 has 17, and no older tag moved.
    let tags = [
      TAG_MOB,
      TAG_ITEM,
      TAG_ORB,
      TAG_TNT,
      TAG_FALLING,
      TAG_ARROW,
      TAG_PEARL,
      TAG_THROWN,
      TAG_MOB_STATE,
      TAG_MOB_GEAR,
      TAG_MOB_DEFENDER,
      TAG_BOAT,
      TAG_CLOUD,
      TAG_TIPPED_ARROW,
      TAG_FALLING_NAMED,
      TAG_MOB_VILLAGER,
      TAG_MOB_FLOWER,
      TAG_MOB_ARROW,
    ];
    let want: Vec<u8> = (0..18).collect();
    assert_eq!(tags.to_vec(), want);
  }

  #[test]
  fn r548_a_thrown_potion_keeps_its_stack_through_the_blob() {
    let content = Content::get();
    for (kind, item) in [
      (ThrownKind::SplashPotion, ItemKind::SplashPotion),
      (ThrownKind::LingeringPotion, ItemKind::LingeringPotion),
    ] {
      let mut stack = r548_poison(item);
      stack.name = Some("Bad brew".to_string());
      let thrown = Thrown::potion(kind, stack.clone());
      let params = Thrown::body_params(kind);
      let (bytes, entity) = r548_record(EntityKind::Thrown(thrown), params);
      assert_eq!(bytes[0], TAG_THROWN, "the tag of every thrown item");
      let loaded = load(&bytes, content);
      assert_eq!(loaded.kind, entity.kind, "{kind:?}");
      assert_eq!(loaded.body, entity.body);
      assert_eq!(loaded.age, 7);
      match &loaded.kind {
        EntityKind::Thrown(t) => assert_eq!(t.potion, Some(stack)),
        other => panic!("a thrown potion is expected, not {other:?}"),
      }
    }
  }

  #[test]
  fn r548_an_older_thrown_record_loads_as_before() {
    // A save from before R548 holds the kind byte and nothing more for
    // an egg: the layout of the older kinds did not change.
    let content = Content::get();
    let params = Thrown::body_params(ThrownKind::Egg);
    let body = Body::new(Vec3::new(2.5, 64.0, 2.5), params);
    let mut w = BinWriter::new();
    w.u8(TAG_THROWN);
    w.u32(3);
    w.u8(1);
    write_body(&body, &mut w);
    let loaded = load(&w.into_bytes(), content);
    let egg = EntityKind::Thrown(Thrown::new(ThrownKind::Egg));
    assert_eq!(loaded.kind, egg);
    assert_eq!(loaded.age, 3);
  }

  #[test]
  fn r548_a_tipped_arrow_keeps_its_item_through_the_blob() {
    let content = Content::get();
    let tip = r548_poison(ItemKind::TippedArrow);
    let owner = Some(EntityId::PLAYER);
    let mut arrow =
      Arrow::new(owner, true, true, true, false).with_tip(tip.clone());
    arrow.stuck = Some(BlockPos::new(2, 63, 2));
    arrow.stuck_ticks = 55;
    let kind = EntityKind::Arrow(arrow);
    let (bytes, entity) = r548_record(kind, Arrow::body_params());
    assert_eq!(bytes[0], TAG_TIPPED_ARROW, "a tag of its own");
    let loaded = load(&bytes, content);
    assert_eq!(loaded.kind, entity.kind);
    assert_eq!(loaded.body, entity.body);
    match &loaded.kind {
      EntityKind::Arrow(a) => {
        assert_eq!(a.tip, Some(tip));
        assert_eq!((a.stuck_ticks, a.pickup, a.critical), (55, true, true));
      }
      other => panic!("an arrow is expected, not {other:?}"),
    }
  }

  #[test]
  fn r548_a_plain_arrow_keeps_the_old_tag_and_an_old_record_loads() {
    let content = Content::get();
    let plain = Arrow::new(Some(EntityId::PLAYER), true, false, true, true);
    let kind = EntityKind::Arrow(plain);
    let (bytes, entity) = r548_record(kind, Arrow::body_params());
    assert_eq!(bytes[0], TAG_ARROW, "a plain arrow is written as before");
    // The record of a save from before R548, written field by field.
    let mut w = BinWriter::new();
    w.u8(TAG_ARROW);
    w.u32(7);
    w.bool(true);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    w.bool(true);
    w.bool(true);
    write_body(&entity.body, &mut w);
    let old = w.into_bytes();
    assert_eq!(bytes, old, "the layout of a plain arrow did not change");
    let loaded = load(&old, content);
    assert_eq!(loaded.kind, entity.kind);
    match &loaded.kind {
      EntityKind::Arrow(a) => assert_eq!(a.tip, None),
      other => panic!("an arrow is expected, not {other:?}"),
    }
  }

  #[test]
  fn r690_a_creatures_arrow_keeps_its_shot_through_the_blob() {
    let content = Content::get();
    let archer = Some(EntityId(40));
    for tip in [None, Some(r548_poison(ItemKind::TippedArrow))] {
      let mut arrow = Arrow::new(archer, false, false, false, true)
        .with_base(2.625)
        .with_power(3)
        .with_punch(2);
      arrow.tip = tip;
      let kind = EntityKind::Arrow(arrow.clone());
      let (bytes, entity) = r548_record(kind, Arrow::body_params());
      assert_eq!(bytes[0], TAG_MOB_ARROW);
      let loaded = load(&bytes, content);
      // The ids of creatures are not saved (R31).
      arrow.owner = None;
      assert_eq!(loaded.kind, EntityKind::Arrow(arrow));
      assert_eq!(loaded.body, entity.body);
    }
  }

  #[test]
  fn r690_a_creatures_arrow_of_an_older_save_loads_as_it_did() {
    let content = Content::get();
    let body = Body::new(Vec3::new(2.5, 64.0, 2.5), Arrow::body_params());
    let mut w = BinWriter::new();
    w.u8(TAG_ARROW);
    w.u32(7);
    for flag in [false, false, false] {
      w.bool(flag);
    }
    w.u32(0);
    w.bool(false);
    w.bool(false);
    write_body(&body, &mut w);
    let loaded = load(&w.into_bytes(), content);
    let want = Arrow::new(None, false, false, false, false);
    assert_eq!(want.base, None);
    assert_eq!(loaded.kind, EntityKind::Arrow(want));
  }

  #[test]
  fn r690_a_creatures_arrow_with_a_bad_figure_is_refused() {
    let content = Content::get();
    let body = Body::new(Vec3::new(2.5, 64.0, 2.5), Arrow::body_params());
    for (base, power, punch) in
      [(-1.0, 0, 0), (f64::NAN, 0, 0), (2.0, 6, 0), (2.0, 0, 3)]
    {
      let mut w = BinWriter::new();
      w.u8(TAG_MOB_ARROW);
      w.u32(7);
      for flag in [false, false, false] {
        w.bool(flag);
      }
      w.u32(0);
      w.bool(false);
      w.bool(false);
      w.f64(base);
      w.u8(power);
      w.u8(punch);
      w.bool(false);
      ItemStack::encode_slot(&None, &mut w, content);
      write_body(&body, &mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(content);
      let got = Entity::decode(&mut r, &mut ctx, EntityId(2));
      assert!(got.is_err(), "{base}, Power {power}, Punch {punch}");
    }
  }

  #[test]
  fn r548_a_tipped_arrow_record_without_a_potion_is_refused() {
    let content = Content::get();
    let body = Body::new(Vec3::new(2.5, 64.0, 2.5), Arrow::body_params());
    for slot in [None, Some(ItemStack::of(ItemKind::Arrow, 1, content))] {
      let mut w = BinWriter::new();
      w.u8(TAG_TIPPED_ARROW);
      w.u32(7);
      w.bool(true);
      w.bool(false);
      w.bool(false);
      w.u32(0);
      w.bool(true);
      w.bool(false);
      ItemStack::encode_slot(&slot, &mut w, content);
      write_body(&body, &mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(content);
      let got = Entity::decode(&mut r, &mut ctx, EntityId(2));
      assert!(got.is_err(), "{slot:?} is no tipped arrow");
    }
  }

  #[test]
  fn r548_a_cloud_keeps_its_state_and_its_width_through_the_blob() {
    let content = Content::get();
    let stack = r548_poison(ItemKind::LingeringPotion);
    let cloud = EffectCloud::of_potion(&stack, true);
    let params = EffectCloud::body_params(cloud.radius(7));
    let kind = EntityKind::EffectCloud(cloud);
    let (bytes, entity) = r548_record(kind, params);
    assert_eq!(bytes[0], TAG_CLOUD);
    let loaded = load(&bytes, content);
    assert_eq!(loaded.kind, entity.kind);
    assert_eq!(loaded.body, entity.body, "the body is as wide as before");
    assert_eq!(loaded.body.params.width, 6.0);
    assert_eq!(loaded.age, 7);
  }

  /// A villager with every field of its state set (R574).
  fn r574_villager(content: &Content) -> Mob {
    let mut mob = Mob::new(MobKind::Villager, content, &mut Rng::new(5));
    mob.breed_cooldown = 3000;
    mob.villager = Some(Box::new(full_villager()));
    mob
  }

  #[test]
  fn r574_a_villager_keeps_its_state_through_the_blob() {
    // Villager document 4.1: "All of this must survive saving and
    // loading."
    let content = Content::get();
    let (bytes, entity) = record_of(r574_villager(content), content);
    assert_eq!(bytes[0], TAG_MOB_VILLAGER);
    let loaded = load(&bytes, content);
    assert_eq!(loaded.kind, entity.kind);
    assert_eq!(loaded.body, entity.body, "the body follows the block");
    let mut child = r574_villager(content);
    child.breed_cooldown = 0;
    child.make_baby();
    let (bytes, entity) = record_of(child, content);
    let loaded = load(&bytes, content);
    assert_eq!(loaded.kind, entity.kind);
    assert_eq!(loaded.body.params.height, 0.98, "a child stays small");
  }

  #[test]
  fn r574_a_villager_of_an_older_save_loads_with_the_defaults() {
    // Builds before R574 wrote a villager with the state tag, and those
    // before R447 with the first one, as any creature.
    let content = Content::get();
    let mut old = r574_villager(content);
    for tag in [TAG_MOB, TAG_MOB_STATE] {
      let params = Mob::body_params(content.mob(old.kind), false);
      let body = Body::new(Vec3::new(2.5, 64.0, 2.5), params);
      let mut w = BinWriter::new();
      w.u8(tag);
      w.u32(7);
      old.encode(&mut w);
      if tag == TAG_MOB_STATE {
        old.encode_state(&mut w);
      }
      write_body(&body, &mut w);
      let loaded = load(&w.into_bytes(), content);
      let EntityKind::Mob(mob) = &loaded.kind else {
        panic!("a villager loads as a creature");
      };
      let villager = mob.villager().expect("a villager keeps its state");
      assert_eq!(*villager, Villager::unsettled(), "tag {tag}");
      assert_eq!(loaded.body, body);
    }
    // It is written with the new tag from now on.
    old.villager = Some(Box::new(Villager::unsettled()));
    let (bytes, entity) = record_of(old, content);
    assert_eq!(bytes[0], TAG_MOB_VILLAGER);
    assert_eq!(load(&bytes, content).kind, entity.kind);
  }

  #[test]
  fn r574_the_villager_tag_and_the_villager_belong_together() {
    let content = Content::get();
    let refused = |bytes: &[u8]| {
      let mut ctx = DecodeContext::new(content);
      let mut r = BinReader::new(bytes);
      Entity::decode(&mut r, &mut ctx, EntityId(2)).is_err()
    };
    // The tag is one byte and the age four, so the slot is byte five. A
    // retired slot holds no kind.
    let (good, _) = record_of(r574_villager(content), content);
    let cow = encode_index(&MobKind::SAVE_SLOTS, &Some(MobKind::Cow));
    let retired = encode_index(&MobKind::SAVE_SLOTS, &None);
    for slot in [cow, retired] {
      let mut bad = good.clone();
      bad[5] = slot;
      assert!(refused(&bad), "slot {slot} is no villager");
    }
    // A villager was never written as a defender.
    let mut bad = good;
    bad[0] = TAG_MOB_DEFENDER;
    assert!(refused(&bad), "a villager defends no arena");
  }

  #[test]
  fn r576_a_zombie_villager_keeps_its_state_and_its_gear_in_the_blob() {
    // Villager document 13.4: it keeps what the villager had.
    let content = Content::get();
    let kind = MobKind::ZombieVillager;
    let mut mob = Mob::new(kind, content, &mut Rng::new(5));
    mob.villager = Some(Box::new(full_villager()));
    mob.persistent = true;
    let iron = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let helmet = ItemStack::of(iron, 1, content);
    mob.equip(EquipmentSlot::Head, Some(helmet), content);
    for child in [false, true] {
      if child {
        mob.make_baby();
      }
      let (bytes, entity) = record_of(mob.clone(), content);
      assert_eq!((bytes[0], bytes[5]), (TAG_MOB_VILLAGER, 20));
      let loaded = load(&bytes, content);
      assert_eq!(loaded.kind, entity.kind);
      assert_eq!(loaded.body, entity.body);
      let height = if child { 0.98 } else { 1.95 };
      assert_eq!(loaded.body.params.height, height);
    }
  }

  #[test]
  fn r576_a_golem_and_a_witch_are_saved_in_slots_19_and_21() {
    let content = Content::get();
    for (kind, slot) in [(MobKind::IronGolem, 19), (MobKind::Witch, 21)] {
      let mut mob = Mob::new(kind, content, &mut Rng::new(5));
      mob.health = 7.0;
      let (bytes, entity) = record_of(mob, content);
      assert_eq!((bytes[0], bytes[5]), (TAG_MOB_STATE, slot), "{kind:?}");
      assert_eq!(load(&bytes, content).kind, entity.kind);
    }
  }

  #[test]
  fn r596_a_mooshroom_keeps_its_flower_through_the_blob() {
    // Stew document 6.2: "The memory is saved with the mooshroom." The
    // colour stands after the records of a chunk (`coats.rs`), so the one
    // of this single record is red again.
    let content = Content::get();
    let kind = MobKind::Mooshroom;
    let mut mob = Mob::new(kind, content, &mut Rng::new(5));
    let (bytes, entity) = record_of(mob.clone(), content);
    assert_eq!((bytes[0], bytes[5]), (TAG_MOB_STATE, 22));
    assert_eq!(load(&bytes, content).kind, entity.kind);
    mob.set_coat(haiku_content::Coat::Brown);
    let allium = BlockKind::Flower(SmallFlower::Allium);
    assert!(mob.offer_flower(allium).is_some(), "it eats the flower");
    let (bytes, entity) = record_of(mob, content);
    assert_eq!((bytes[0], bytes[5]), (TAG_MOB_FLOWER, 22));
    let loaded = load(&bytes, content);
    let EntityKind::Mob(back) = &loaded.kind else {
      panic!("a mooshroom loads as a creature");
    };
    let effect = StatusEffect::FireResistance;
    assert_eq!(back.remembered_flower(), Some((effect, 60)));
    assert_eq!(loaded.body, entity.body, "the body follows the flower");
    // The tag belongs to a mooshroom: slot 1 is the cow, and the slot of
    // the Spider holds no kind.
    for slot in [1, 7] {
      let mut bad = bytes.clone();
      bad[5] = slot;
      let mut ctx = DecodeContext::new(content);
      let mut r = BinReader::new(&bad);
      let read = Entity::decode(&mut r, &mut ctx, EntityId(2));
      assert!(read.is_err(), "slot {slot}");
    }
  }
}
