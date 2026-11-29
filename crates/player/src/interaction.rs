//! Block use and building rules (Spec 9.16, 6.2.5, 9.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BedPart, BlockKind, BlockStateId, ChestType, Content, CookingStation,
  DamageSource, DamageType, FluidKind, ItemKind, ItemUse, MobKind,
  PropertyKey, ToolKind,
};
use haiku_core::{Aabb, BlockPos, DimensionType, Direction, Vec3};
use haiku_items::{
  BlockEntities, BlockEntity, Container, Furnace, Hand, ItemStack, Menu,
  PlayerInventory,
};
use haiku_world::{
  BlockHit, Explosion, ExplosionInteraction, PlaceContext, SetBlockFlags,
  World,
};

use crate::body::Body;
use crate::player_event::PlayerEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slots of a chest, which a chest entity is made with when it has none
/// (R159).
const CHEST_SLOTS: usize = 27;

/// Durability a flint and steel use costs (L2113).
const FLINT_WEAR: u16 = 1;

/// Durability a tool action on a block costs. APPROX: the spec gives no
/// cost for tool actions, so the block break cost of L2429 is used.
const TOOL_ACTION_WEAR: u16 = 1;

/// Power of a bed blast in a dimension where beds explode (L4104).
const BED_BLAST_POWER: f32 = 5.0;

/// Message shown when TNT is disabled. APPROX: L2113 gives the sense of
/// the message only, not its text.
const TNT_DISABLED_TEXT: &str = "TNT is disabled";

/// Half the width of a standing player, from a 0.6 wide box (L3932).
const PLAYER_HALF_WIDTH: f64 = 0.3;

/// The height of a standing player (L3932).
const PLAYER_HEIGHT: f64 = 1.8;

/// The offset from a cell's corner to its centre (R67).
const CELL_CENTRE: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a use on a block did (Spec 9.16).
#[derive(Debug, Default)]
pub(crate) struct Interaction {
  /// Whether a rule took effect. False lets the caller try to place
  /// the held item instead.
  pub applied: bool,
  /// Events for the player tick to route, in emission order.
  pub events: Vec<PlayerEvent>,
  /// The screen to open, for a container or the crafting table.
  pub menu: Option<Menu>,
  /// A bed blast for the caller to run like any explosion (L4104).
  pub blast: Option<Explosion>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Applies the block rules to a use on `hit` with the item in `hand`.
///
/// Beds, containers, and the crafting table act first, since the block
/// takes the use itself (Spec 9.16). Otherwise the held item's use rule
/// applies. `body` is the player: its feet are where spilled stacks land
/// and where a placed block may not lie, and its yaw and pitch give the
/// facing of a placed block. `infinite` is the infinite materials
/// ability (Spec 9.10): held consumables are then kept.
///
/// # Panics
///
/// When the hit cell lies in an unloaded chunk.
pub(crate) fn use_on_block(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  blocks: &mut BlockEntities,
  world: &mut World,
  body: &Body,
  infinite: bool,
) -> Interaction {
  let c = world.content();
  let state = state_at(world, hit.pos);
  let mut out = Interaction::default();
  out.applied = open_block(c, world, state, hit.pos, blocks, &mut out)
    || held_rule(hit, hand, inv, world, body, infinite, &mut out);
  out
}

/// The state of the loaded cell at `pos`.
///
/// # Panics
///
/// When the cell lies in an unloaded chunk.
fn state_at(world: &World, pos: BlockPos) -> BlockStateId {
  world.block(pos).expect("the cell lies in a loaded chunk")
}

/// Opens the screen or sleep request of a block the use lands on.
///
/// Returns false for blocks that take no use of their own.
fn open_block(
  c: &Content,
  world: &World,
  state: BlockStateId,
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) -> bool {
  match c.blocks.kind_of(state) {
    BlockKind::Chest => {
      let halves = chest_halves(c, state, pos, blocks);
      out.menu = Some(Menu::chest(halves));
    }
    BlockKind::Furnace => {
      furnace_screen(CookingStation::Furnace, pos, blocks, out);
    }
    BlockKind::BlastFurnace => {
      furnace_screen(CookingStation::BlastFurnace, pos, blocks, out);
    }
    BlockKind::Smoker => {
      furnace_screen(CookingStation::Smoker, pos, blocks, out);
    }
    BlockKind::CraftingTable => {
      out.menu = Some(Menu::crafting_table());
    }
    BlockKind::Stonecutter => {
      out.menu = Some(Menu::stonecutter());
    }
    BlockKind::Bed(_) => {
      if world.dimension == DimensionType::OVERWORLD {
        let bed = bed_head(c, state, pos);
        out.events.push(PlayerEvent::SleepRequested { bed });
      } else {
        out.blast = Some(bed_blast(pos));
      }
    }
    _ => return false,
  }
  true
}

/// Opens the screen of the furnace-style block at `pos`, adding an empty
/// furnace entity when the block has none (R159).
fn furnace_screen(
  station: CookingStation,
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if blocks.get(pos).is_none() {
    blocks.insert(pos, BlockEntity::Furnace(Furnace::new(station)));
  }
  out.menu = Some(Menu::furnace(station, pos));
}

/// The chest halves a screen shows, the left half first (L1741). A half
/// with no block entity gets an empty chest, as a furnace does (R159).
fn chest_halves(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  blocks: &mut BlockEntities,
) -> Vec<BlockPos> {
  let facing = facing_of(c, state);
  let kind = ChestType::from_index(value(c, state, PropertyKey::ChestType));
  let halves = match kind {
    ChestType::Single => vec![pos],
    ChestType::Left => vec![pos, pos.offset(facing.rotate_cw())],
    ChestType::Right => vec![pos.offset(ccw(facing)), pos],
  };
  for &half in &halves {
    if blocks.get(half).is_none() {
      blocks.insert(half, BlockEntity::Chest(Container::new(CHEST_SLOTS)));
    }
  }
  halves
}

/// The head half of the bed whose half lies at `pos` (L1530).
fn bed_head(c: &Content, state: BlockStateId, pos: BlockPos) -> BlockPos {
  match BedPart::from_index(value(c, state, PropertyKey::BedPart)) {
    BedPart::Head => pos,
    BedPart::Foot => pos.offset(facing_of(c, state)),
  }
}

/// The blast of a bed used where beds explode (L4104).
fn bed_blast(pos: BlockPos) -> Explosion {
  Explosion {
    center: pos.center(),
    radius: BED_BLAST_POWER,
    fire: false,
    interaction: ExplosionInteraction::Destroy,
    source: DamageSource::new(DamageType::Explosion),
  }
}

/// The value of property `key` in state `s`, which the block carries.
///
/// # Panics
///
/// When the block of `s` has no property `key`.
fn value(c: &Content, s: BlockStateId, key: PropertyKey) -> u8 {
  c.blocks
    .value(s, key)
    .expect("the block carries this property")
}

/// The horizontal direction the block of state `s` faces.
fn facing_of(c: &Content, s: BlockStateId) -> Direction {
  let index = value(c, s, PropertyKey::HorizontalFacing);
  Direction::HORIZONTAL[usize::from(index)]
}

/// `d` turned counter-clockwise, seen from above.
fn ccw(d: Direction) -> Direction {
  d.rotate_cw().rotate_cw().rotate_cw()
}

/// Applies the use rule of the held item to the block at `hit`.
fn held_rule(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  world: &mut World,
  body: &Body,
  infinite: bool,
  out: &mut Interaction,
) -> bool {
  let c = world.content();
  let feet = body.pos;
  let (kind, rule) = match inv.hand(hand) {
    Some(stack) => (stack.def(c).kind, stack.def(c).use_kind),
    None => return false,
  };
  match rule {
    ItemUse::ToolAction => tool_action(world, inv, hand, hit.pos, kind),
    ItemUse::FillBucket => {
      fill_bucket(world, inv, hand, hit.pos, feet, infinite, out)
    }
    ItemUse::EmptyBucket(fluid) => {
      let block = match fluid {
        FluidKind::Water => BlockKind::Water,
        FluidKind::Lava => BlockKind::Lava,
      };
      let placed = place_against(world, hit, block, body);
      if placed {
        swap_bucket(world, inv, hand, infinite, feet, out);
      }
      placed
    }
    ItemUse::PlacePowderSnow => {
      let placed = place_against(world, hit, BlockKind::PowderSnow, body);
      if placed {
        swap_bucket(world, inv, hand, infinite, feet, out);
      }
      placed
    }
    ItemUse::Place => {
      let block = inv.hand(hand).and_then(|s| s.def(c).places);
      let Some(block) = block else {
        return false;
      };
      let placed = place_against(world, hit, block, body);
      if placed && !infinite {
        consume_held(inv, hand);
      }
      placed
    }
    ItemUse::Ignite => ignite(hit, world, inv, hand, body, out),
    ItemUse::BoneMeal => bone_meal(world, inv, hand, hit.pos, infinite),
    ItemUse::SpawnEgg(mob) => spawn_egg(hit, mob, inv, hand, infinite, out),
    _ => false,
  }
}

/// Strips, tills, or paths the block at `pos` with a held tool (Spec
/// 6.2.5). Returns false for an item with no such action.
fn tool_action(
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  pos: BlockPos,
  kind: ItemKind,
) -> bool {
  let ItemKind::Tool(tool, _) = kind else {
    return false;
  };
  let c = world.content();
  let state = state_at(world, pos);
  let from = c.blocks.kind_of(state);
  let to = match tool {
    ToolKind::Axe => c.stripped(from),
    ToolKind::Hoe => c.tilled(from),
    ToolKind::Shovel => c.flattened(from),
    ToolKind::Pickaxe | ToolKind::Sword => None,
  };
  let Some(to) = to else {
    return false;
  };
  let next = convert(c, state, to);
  set_block(world, pos, next);
  wear_held(c, inv, hand, TOOL_ACTION_WEAR);
  true
}

/// The state of `to` that keeps the properties `old` shares with it.
///
/// # Panics
///
/// When a shared property has a value outside the new block's range.
fn convert(c: &Content, old: BlockStateId, to: BlockKind) -> BlockStateId {
  let blocks = &c.blocks;
  let from_def = blocks.def(blocks.block_of(old));
  let to_def = blocks.def(blocks.id(to));
  let mut next = blocks.default_state(to);
  for spec in from_def.properties {
    if to_def.property_index(spec.key).is_some() {
      let v = value(c, old, spec.key);
      next = blocks.with_value(next, spec.key, v);
    }
  }
  next
}

/// Fills the held empty bucket from the fluid source at `pos` (Spec 9.16).
fn fill_bucket(
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  pos: BlockPos,
  feet: Vec3,
  infinite: bool,
  out: &mut Interaction,
) -> bool {
  let Some(fluid) = world.fluid(pos).filter(|f| f.is_source()) else {
    return false;
  };
  let c = world.content();
  let kind = c.blocks.kind_of(state_at(world, pos));
  if !matches!(kind, BlockKind::Water | BlockKind::Lava) {
    return false;
  }
  let filled = match fluid.kind {
    FluidKind::Water => ItemKind::WaterBucket,
    FluidKind::Lava => ItemKind::LavaBucket,
  };
  set_block(world, pos, BlockStateId::AIR);
  if !infinite {
    consume_held(inv, hand);
  }
  give(c, inv, ItemStack::of(filled, 1, c), feet, out);
  true
}

/// Places a block against the clicked face (Spec 4.1, 9.16).
///
/// The placed block takes the yaw and pitch of `body`, so a stairs block
/// faces the way the player looks (Spec 4.3, L1553).
///
/// A refusal by `World::place_block` is an answer, not a fault: the
/// rule then does not apply and the caller may try something else.
fn place_against(
  world: &mut World,
  hit: BlockHit,
  block: BlockKind,
  body: &Body,
) -> bool {
  let ctx = PlaceContext {
    block,
    pos: hit.pos.offset(hit.face),
    against: hit.pos,
    face: hit.face,
    hit: hit.point,
    yaw: body.yaw,
    pitch: body.pitch,
    sneaking: false,
    blockers: vec![player_box(body.pos)],
  };
  world.place_block(&ctx).is_ok()
}

/// Returns the empty bucket after a placement (Spec 9.16).
///
/// Under infinite materials the held filled bucket stays as it is.
fn swap_bucket(
  world: &World,
  inv: &mut PlayerInventory,
  hand: Hand,
  infinite: bool,
  feet: Vec3,
  out: &mut Interaction,
) {
  if infinite {
    return;
  }
  let c = world.content();
  consume_held(inv, hand);
  give(c, inv, ItemStack::of(ItemKind::Bucket, 1, c), feet, out);
}

/// Lights TNT, or the cell in front of the clicked face (Spec 5.6.4).
fn ignite(
  hit: BlockHit,
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  body: &Body,
  out: &mut Interaction,
) -> bool {
  let c = world.content();
  if c.blocks.kind_of(state_at(world, hit.pos)) == BlockKind::Tnt {
    if !world.rules.tnt_explodes {
      let text = TNT_DISABLED_TEXT.to_string();
      out.events.push(PlayerEvent::Message(text));
      return true;
    }
    set_block(world, hit.pos, BlockStateId::AIR);
    out.events.push(PlayerEvent::TntIgnited { pos: hit.pos });
    wear_held(c, inv, hand, FLINT_WEAR);
    return true;
  }
  let lit = place_against(world, hit, BlockKind::Fire, body);
  if lit {
    wear_held(c, inv, hand, FLINT_WEAR);
  }
  lit
}

/// Applies bone meal to the block at `pos` (Spec 4.4.3 to 4.4.7).
///
/// The item is used up only when the world reports an effect.
fn bone_meal(
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  pos: BlockPos,
  infinite: bool,
) -> bool {
  if !world.apply_bone_meal(pos) {
    return false;
  }
  if !infinite {
    consume_held(inv, hand);
  }
  true
}

/// Takes one egg from the hand and reports the spawn (R67, Spec 8.2.10).
///
/// The egg leaves the hand at use, so the event carries it; under
/// infinite materials no egg is taken.
fn spawn_egg(
  hit: BlockHit,
  mob: MobKind,
  inv: &mut PlayerInventory,
  hand: Hand,
  infinite: bool,
  out: &mut Interaction,
) -> bool {
  let egg = if infinite {
    None
  } else {
    Some(take_one(inv, hand))
  };
  let p = hit.pos.offset(hit.face);
  let spot = Vec3 {
    x: f64::from(p.x) + CELL_CENTRE,
    y: f64::from(p.y),
    z: f64::from(p.z) + CELL_CENTRE,
  };
  out.events.push(PlayerEvent::SpawnEggUsed {
    mob,
    feet: spot,
    egg,
  });
  true
}

/// Removes one item from the held stack, clearing the slot at one.
///
/// # Panics
///
/// When the hand holds nothing.
fn consume_held(inv: &mut PlayerInventory, hand: Hand) {
  let slot = inv.hand_mut(hand);
  let stack = slot.as_mut().expect("the held item was read before use");
  if stack.count > 1 {
    stack.count -= 1;
  } else {
    *slot = None;
  }
}

/// Takes one item off the held stack and returns it.
///
/// # Panics
///
/// When the hand holds nothing.
fn take_one(inv: &mut PlayerInventory, hand: Hand) -> ItemStack {
  let slot = inv.hand_mut(hand);
  let stack = slot.as_mut().expect("the held item was read before use");
  if stack.count > 1 {
    stack.split(1)
  } else {
    slot.take().expect("the held item was read before use")
  }
}

/// Wears the held tool or flint and steel by `amount`, breaking it at
/// its durability.
///
/// # Panics
///
/// When the hand holds nothing or the item has no durability.
fn wear_held(
  c: &Content,
  inv: &mut PlayerInventory,
  hand: Hand,
  amount: u16,
) {
  let slot = inv.hand_mut(hand);
  let stack = slot.as_mut().expect("the held item was read before use");
  if stack.wear(amount, c) {
    *slot = None;
  }
}

/// Puts `stack` into the inventory, spilling any remainder at `feet`.
fn give(
  c: &Content,
  inv: &mut PlayerInventory,
  stack: ItemStack,
  feet: Vec3,
  out: &mut Interaction,
) {
  if let Some(rest) = inv.insert(stack, c) {
    let stacks = vec![rest];
    out
      .events
      .push(PlayerEvent::ItemsSpilled { pos: feet, stacks });
  }
}

/// Writes `state` at `pos` with the usual neighbour work.
///
/// # Panics
///
/// When the cell lies outside a loaded chunk.
fn set_block(world: &mut World, pos: BlockPos, state: BlockStateId) {
  world
    .set_block(pos, state, SetBlockFlags::DEFAULT)
    .expect("the cell lies in a loaded chunk");
}

/// The box a placed block must not overlap, for a player at `feet`.
fn player_box(feet: Vec3) -> Aabb {
  let min = Vec3 {
    x: feet.x - PLAYER_HALF_WIDTH,
    y: feet.y,
    z: feet.z - PLAYER_HALF_WIDTH,
  };
  let max = Vec3 {
    x: feet.x + PLAYER_HALF_WIDTH,
    y: feet.y + PLAYER_HEIGHT,
    z: feet.z + PLAYER_HALF_WIDTH,
  };
  Aabb::new(min, max)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::body_params::BodyParams;
  use haiku_content::{RockKind, WoodType};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::MenuKind;
  use haiku_world::Chunk;

  /// A world with one stone block at (0, 10, 0) in a loaded chunk.
  fn floor_world() -> World {
    let content = Content::get();
    let mut w = World::new(0, Rng::new(0), content);
    let chunk = ChunkPos::new(0, 0);
    w.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let stone = BlockKind::Rock(RockKind::Stone);
    let state = content.blocks.default_state(stone);
    let floor = BlockPos::new(0, 10, 0);
    w.set_block(floor, state, SetBlockFlags::RAW)
      .expect("the floor lies in a loaded chunk");
    w
  }

  /// The facing of the stairs placed on the floor by a player whose body
  /// looks along `yaw`, through the use the player makes of the item.
  fn stairs_facing_for_yaw(yaw: f32) -> Direction {
    let c = Content::get();
    let mut w = floor_world();
    let stairs = BlockKind::RockStairs(RockKind::Stone);
    let mut inv = PlayerInventory::new();
    let item = ItemKind::Block(stairs);
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(item, 1, c));
    let mut blocks = BlockEntities::new();
    let feet = Vec3::new(5.5, 11.0, 5.5);
    let mut body = Body::new(feet, BodyParams::player());
    body.yaw = yaw;
    let hit = BlockHit {
      pos: BlockPos::new(0, 10, 0),
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let out = use_on_block(
      hit,
      Hand::Main,
      &mut inv,
      &mut blocks,
      &mut w,
      &body,
      false,
    );
    assert!(out.applied, "the stairs were not placed");
    let cell = BlockPos::new(0, 11, 0);
    let state = w.block(cell).expect("the cell lies in a loaded chunk");
    assert_eq!(c.blocks.kind_of(state), stairs, "the cell is not stairs");
    facing_of(c, state)
  }

  #[test]
  fn stairs_placed_while_looking_north_face_north() {
    assert_eq!(stairs_facing_for_yaw(180.0), Direction::North);
  }

  #[test]
  fn stairs_placed_while_looking_east_face_east() {
    assert_eq!(stairs_facing_for_yaw(-90.0), Direction::East);
  }

  #[test]
  fn stripping_a_log_keeps_its_axis() {
    let c = Content::get();
    let log = c.blocks.default_state(BlockKind::Log(WoodType::Oak));
    let log = c.blocks.with_value(log, PropertyKey::Axis, 0);
    let to = BlockKind::StrippedLog(WoodType::Oak);
    let next = convert(c, log, to);
    assert_eq!(c.blocks.kind_of(next), to);
    assert_eq!(value(c, next, PropertyKey::Axis), 0);
  }

  #[test]
  fn opening_a_furnace_with_no_entity_adds_an_empty_one() {
    let mut blocks = BlockEntities::new();
    let pos = BlockPos::new(1, 64, 1);
    let mut out = Interaction::default();
    furnace_screen(CookingStation::Furnace, pos, &mut blocks, &mut out);
    assert!(matches!(blocks.get(pos), Some(BlockEntity::Furnace(_))));
    assert!(out.menu.is_some(), "the furnace screen did not open");
  }

  #[test]
  fn opening_a_chest_with_no_entity_adds_an_empty_one() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::Chest);
    let mut blocks = BlockEntities::new();
    let pos = BlockPos::new(1, 64, 1);
    let halves = chest_halves(c, state, pos, &mut blocks);
    assert_eq!(halves, vec![pos]);
    assert!(matches!(blocks.get(pos), Some(BlockEntity::Chest(_))));
  }

  #[test]
  fn right_click_on_a_stonecutter_opens_a_stonecutter_menu() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::Stonecutter);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the stonecutter lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let out = use_on_block(
      hit,
      Hand::Main,
      &mut inv,
      &mut blocks,
      &mut w,
      &body,
      false,
    );
    let menu = out.menu.expect("a stonecutter opens a menu");
    assert_eq!(menu.kind, MenuKind::Stonecutter);
  }

  #[test]
  fn ccw_turns_north_into_west() {
    assert_eq!(ccw(Direction::North), Direction::West);
  }
}
