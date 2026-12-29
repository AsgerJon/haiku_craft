//! The transfers of a Hopper (Spec 5.11, L2280 to L2287; R308).
//!
//! The session ticks each hopper in the ticking chunks (`session.rs`). A
//! hopper that is not powered, and whose wait is over, runs one cycle. It
//! pushes one item from its own five slots into the store of the container
//! it faces, then takes one item from the container above it. With no
//! container above, it takes one item from the item entities in the box of
//! its own cell and the cell above (L2284). A cycle that moves an item
//! starts the 8 tick wait (L2283).
//!
//! APPROX: the first filled slot gives the item that moves, and the first
//! filled slot of a container above gives the item taken. The push and the
//! take both run in one cycle, and one wait follows them (our reading of
//! L2284). The wait counts down while the hopper is powered. A hopper takes
//! an item only once its pickup delay has run out (L3816): the spec gives
//! the delay for items, and we apply it to hoppers too.
//!
//! Gaps (R308): the tag that lets items pass through Beehives and Bee Nests
//! (L2284) is not in the catalog, so no block above stops the pickup; a
//! furnace in front or above takes and gives nothing (its input, fuel, and
//! output choice is not built); a double chest moves items through the half
//! in front or above only; and the Hopper Minecart (L2285). The comparator's
//! reading of a hopper's fullness (L2153) is built in R364, through the
//! `ContainerReadings` view.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{Aabb, BlockPos, Direction, Vec3};
use haiku_items::{
  BlockEntities, BlockEntity, BrewingStand, Container, HopperFace,
  ItemStack, WingLoom,
};
use haiku_mobs::{EntityKind, EntityStore};
use haiku_world::World;

use crate::triggered::{keeps_store, store_at};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Height of the pickup box a hopper reads, in blocks: its own cell and the
/// cell above it (L2284; R308).
const PICKUP_HEIGHT: f64 = 2.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Runs the tick of the hopper at `pos` (Spec 5.11; R308). The wait counts
/// down first. A hopper that is still waiting, or that is powered, does
/// nothing. Otherwise it runs one cycle, and a cycle that moves an item
/// starts the wait.
///
/// Nothing happens for a cell that is not a hopper, or one with no store
/// entry of a hopper, since the session makes the entry before it ticks.
///
/// # Panics
///
/// When the cell of a hopper lies outside a loaded chunk, which the session
/// never ticks.
pub(crate) fn tick(
  pos: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
) {
  let content = world.content();
  let is_hopper = world
    .block(pos)
    .is_some_and(|s| content.blocks.kind_of(s) == BlockKind::Hopper);
  if !is_hopper {
    return;
  }
  let Some(BlockEntity::Hopper(hopper)) = blocks.get_mut(pos) else {
    return;
  };
  hopper.count_down();
  if hopper.cooldown() > 0 || world.power_at(pos) > 0 {
    return;
  }
  if cycle(pos, world, blocks, entities) {
    if let Some(BlockEntity::Hopper(hopper)) = blocks.get_mut(pos) {
      hopper.start_cooldown();
    }
  }
}

/// One cycle of the hopper at `pos`: a push into the container it faces,
/// then a take from above (L2284). Returns whether an item moved.
fn cycle(
  pos: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
) -> bool {
  let front = pos.offset(facing(pos, world));
  let pushed = push(pos, front, world, blocks);
  let above = pos.offset(Direction::Up);
  let pulled = pull(pos, above, world, blocks, entities);
  pushed || pulled
}

/// The direction the hopper at `pos` faces (L2282; R246, R308).
///
/// # Panics
///
/// When `pos` lies outside a loaded chunk, or its state has no facing.
fn facing(pos: BlockPos, world: &World) -> Direction {
  let content = world.content();
  let state = world.block(pos).expect("a hopper lies in a loaded chunk");
  let value = content
    .blocks
    .value(state, PropertyKey::HopperFacing)
    .expect("a hopper has a facing");
  facing_direction(value)
}

/// The direction of a `HopperFacing` value: 0 is down, then north, south,
/// west, and east, as the key's names are ordered (R246, R308).
///
/// # Panics
///
/// When `value` is above 4, which the key never gives.
fn facing_direction(value: u8) -> Direction {
  match value {
    0 => Direction::Down,
    1 => Direction::North,
    2 => Direction::South,
    3 => Direction::West,
    4 => Direction::East,
    other => panic!("a hopper faces 0 to 4, not {other}"),
  }
}

/// Whether a block of `kind` is a container the hopper can read from or
/// write to, or one it blocks: a store (R308), or a furnace, whose store is
/// a gap.
fn is_container(kind: BlockKind) -> bool {
  keeps_store(kind)
    || matches!(
      kind,
      BlockKind::Furnace | BlockKind::BlastFurnace | BlockKind::Smoker
    )
}

/// Pushes one item from the hopper's slots into the store of `front`, the
/// container it faces (L2284). A front block with no store, a furnace (a
/// gap), or a store with no room takes nothing. Before a shulker box the
/// hopper passes over the shulker boxes in it, so that they stop nothing
/// else (R733). Returns whether an item moved.
fn push(
  pos: BlockPos,
  front: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let kind = match world.block(front) {
    Some(state) => content.blocks.kind_of(state),
    None => return false,
  };
  if kind == BlockKind::BrewingStand {
    return push_to_stand(pos, front, world, blocks);
  }
  if kind == BlockKind::WingLoom {
    return push_to_loom(pos, front, world, blocks);
  }
  if !keeps_store(kind) {
    return false;
  }
  let store = hopper_store(blocks, pos);
  let goes = |slot: &usize| {
    let stack = store.slot(*slot);
    stack.is_some_and(|stack| stack.may_lie_in(kind, content))
  };
  let Some(slot) = (0..store.len()).find(goes) else {
    return false;
  };
  let one = one_of(store, slot);
  let room = match blocks.get(front) {
    None => true,
    Some(entity) => {
      entity.container().is_some_and(|c| c.fits(&one, content))
    }
  };
  if !room {
    return false;
  }
  let taken = hopper_store_mut(blocks, pos)
    .take_one(slot)
    .expect("the slot holds an item");
  let rest = store_at(front, kind, blocks).insert(taken, content);
  assert!(rest.is_none(), "the store in front has room for the item");
  true
}

/// Takes one item from the container at `above`, or, when no container is
/// above, from the item entities in the hopper's pickup box (L2284). Returns
/// whether an item moved.
fn pull(
  pos: BlockPos,
  above: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
) -> bool {
  let content = world.content();
  match world.block(above).map(|s| content.blocks.kind_of(s)) {
    Some(BlockKind::BrewingStand) => {
      take_from_stand(pos, above, world, blocks)
    }
    Some(BlockKind::WingLoom) => take_from_loom(pos, above, world, blocks),
    Some(kind) if is_container(kind) => {
      keeps_store(kind) && take_from_store(pos, above, world, blocks)
    }
    _ => pick_up(pos, world, blocks, entities),
  }
}

/// Takes one item from the store at `above` into the hopper at `pos`, from
/// its first filled slot. The hopper must have room for it. Returns whether
/// an item moved.
fn take_from_store(
  pos: BlockPos,
  above: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let source = match blocks.get(above).and_then(BlockEntity::container) {
    Some(store) => store,
    None => return false,
  };
  let Some(slot) = first_filled(source) else {
    return false;
  };
  let one = one_of(source, slot);
  if !hopper_store(blocks, pos).fits(&one, content) {
    return false;
  }
  let taken = blocks
    .get_mut(above)
    .and_then(BlockEntity::container_mut)
    .expect("the source keeps a store")
    .take_one(slot)
    .expect("the slot holds an item");
  let rest = hopper_store_mut(blocks, pos).insert(taken, content);
  assert!(rest.is_none(), "the hopper has room for the item");
  true
}

/// Pushes one item from the hopper at `pos` into the brewing stand at
/// `front`, by the table "Hopper access" of the potion spec (R547): a
/// hopper above fills the ingredient slot, a hopper beside fills the
/// bottle slots and the fuel slot. A stand with no entry yet is asked as
/// an empty stand, and gets its entry only when it takes the item, so a
/// refused item leaves no entry behind (R549). Returns whether an item
/// moved.
///
/// APPROX: the documents say nothing of block entities. An empty entry
/// that an older save already holds is left alone: it is a valid state
/// (a stand whose screen was opened has one too), and nothing tells the
/// two apart.
fn push_to_stand(
  pos: BlockPos,
  front: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let face = if front.y < pos.y {
    HopperFace::Above
  } else {
    HopperFace::Side
  };
  let store = hopper_store(blocks, pos);
  let Some(slot) = first_filled(store) else {
    return false;
  };
  let one = one_of(store, slot);
  // R549: the stand is asked before its entry is made. A stand with no
  // entry answers as the empty stand that `empty_for` would make.
  // APPROX: a stand cell that holds an entry of another kind takes
  // nothing, as before.
  let target = match blocks.get(front) {
    Some(BlockEntity::BrewingStand(stand)) => {
      stand.hopper_slot_for(face, &one, content)
    }
    Some(_) => None,
    None => BrewingStand::new().hopper_slot_for(face, &one, content),
  };
  let Some(target) = target else {
    return false;
  };
  if blocks.get(front).is_none() {
    let stand = BlockEntity::empty_for(BlockKind::BrewingStand)
      .expect("a brewing stand keeps an entry");
    blocks.insert(front, stand);
  }
  hopper_store_mut(blocks, pos)
    .take_one(slot)
    .expect("the slot holds an item");
  let Some(BlockEntity::BrewingStand(stand)) = blocks.get_mut(front) else {
    panic!("the stand was found above");
  };
  stand.hopper_insert(target, &one, content);
  true
}

/// Takes one item from the brewing stand at `above` into the hopper at
/// `pos` below it: the first filled bottle slot, then the ingredient slot
/// (potion spec, Brewing stand, "Hopper access"; R547). The hopper must
/// have room. Returns whether an item moved.
fn take_from_stand(
  pos: BlockPos,
  above: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let Some(BlockEntity::BrewingStand(stand)) = blocks.get(above) else {
    return false;
  };
  let Some(slot) = stand.hopper_slot_below() else {
    return false;
  };
  let mut one = stand.slot(slot).cloned().expect("the slot holds an item");
  one.count = 1;
  if !hopper_store(blocks, pos).fits(&one, content) {
    return false;
  }
  let Some(BlockEntity::BrewingStand(stand)) = blocks.get_mut(above) else {
    panic!("the stand was found above");
  };
  let taken = stand.hopper_take(slot);
  let rest = hopper_store_mut(blocks, pos).insert(taken, content);
  assert!(rest.is_none(), "the hopper has room for the item");
  true
}

/// Pushes one Chorus Fruit from the hopper at `pos` into the fruit slot of
/// the Wing Loom at `front`, from above or from a side (APPROX, R601:
/// `WingLoom::has_room_for`). A loom with no entry yet is asked as an empty
/// loom, and gets its entry only when it takes the fruit, as a stand does.
/// Returns whether an item moved.
fn push_to_loom(
  pos: BlockPos,
  front: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let store = hopper_store(blocks, pos);
  let Some(slot) = first_filled(store) else {
    return false;
  };
  let one = one_of(store, slot);
  let room = match blocks.get(front) {
    Some(BlockEntity::WingLoom(loom)) => loom.has_room_for(&one, content),
    Some(_) => false,
    None => WingLoom::new().has_room_for(&one, content),
  };
  if !room {
    return false;
  }
  if blocks.get(front).is_none() {
    let loom = BlockEntity::empty_for(BlockKind::WingLoom)
      .expect("a wing loom keeps an entry");
    blocks.insert(front, loom);
  }
  hopper_store_mut(blocks, pos)
    .take_one(slot)
    .expect("the slot holds an item");
  let Some(BlockEntity::WingLoom(loom)) = blocks.get_mut(front) else {
    panic!("the loom was found above");
  };
  loom.hopper_insert(&one, content);
  true
}

/// Takes the finished wings from the Wing Loom at `above` into the hopper
/// at `pos` below it (R601). APPROX: the fruit stays, so a hopper below
/// never starves the loom. The hopper must have room. Returns whether an
/// item moved.
fn take_from_loom(
  pos: BlockPos,
  above: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
) -> bool {
  let content = world.content();
  let Some(BlockEntity::WingLoom(loom)) = blocks.get(above) else {
    return false;
  };
  let Some(wings) = loom.wings.clone() else {
    return false;
  };
  if !hopper_store(blocks, pos).fits(&wings, content) {
    return false;
  }
  let Some(BlockEntity::WingLoom(loom)) = blocks.get_mut(above) else {
    panic!("the loom was found above");
  };
  loom.wings = None;
  let rest = hopper_store_mut(blocks, pos).insert(wings, content);
  assert!(rest.is_none(), "the hopper has room for the item");
  true
}

/// Takes one item from the first item entity in the pickup box whose pickup
/// delay has run out and whose item fits the hopper (L3816, L2284). Returns
/// whether an item moved.
fn pick_up(
  pos: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
) -> bool {
  let content = world.content();
  for id in entities.item_ids_in(pickup_box(pos)) {
    let Some(entity) = entities.get(id) else {
      continue;
    };
    let EntityKind::Item(item) = &entity.kind else {
      continue;
    };
    if item.pickup_delay > 0 {
      continue;
    }
    let mut one = item.stack.clone();
    one.count = 1;
    if !hopper_store(blocks, pos).fits(&one, content) {
      continue;
    }
    let taken = entities
      .take_one_item(id)
      .expect("the id names an item entity");
    let rest = hopper_store_mut(blocks, pos).insert(taken, content);
    assert!(rest.is_none(), "the hopper has room for the item");
    return true;
  }
  false
}

/// The box a hopper at `pos` picks items up from: its own cell and the cell
/// above (L2284; R308).
fn pickup_box(pos: BlockPos) -> Aabb {
  let x = f64::from(pos.x);
  let y = f64::from(pos.y);
  let z = f64::from(pos.z);
  Aabb::new(
    Vec3::new(x, y, z),
    Vec3::new(x + 1.0, y + PICKUP_HEIGHT, z + 1.0),
  )
}

/// The index of the first filled slot of `store`, if any.
fn first_filled(store: &Container) -> Option<usize> {
  (0..store.len()).find(|&i| store.slot(i).is_some())
}

/// One item of the filled slot `slot` of `store`, as a stack of one.
///
/// # Panics
///
/// When `slot` is empty, so `first_filled` was not used.
fn one_of(store: &Container, slot: usize) -> ItemStack {
  let mut one = store
    .slot(slot)
    .cloned()
    .expect("the slot holds an item");
  one.count = 1;
  one
}

/// The store of the hopper at `pos`.
///
/// # Panics
///
/// When `pos` holds no hopper store, which `tick` checks first.
fn hopper_store(blocks: &BlockEntities, pos: BlockPos) -> &Container {
  blocks
    .get(pos)
    .and_then(BlockEntity::container)
    .expect("a hopper keeps its store")
}

/// The store of the hopper at `pos`, for writing.
///
/// # Panics
///
/// When `pos` holds no hopper store, which `tick` checks first.
fn hopper_store_mut(
  blocks: &mut BlockEntities,
  pos: BlockPos,
) -> &mut Container {
  blocks
    .get_mut(pos)
    .and_then(BlockEntity::container_mut)
    .expect("a hopper keeps its store")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, FoodKind, ItemKind};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::Hopper;
  use haiku_world::{Chunk, SetBlockFlags};

  /// The cell of the hopper in the tests of the Wing Loom (R601).
  const HOP: BlockPos = BlockPos::new(4, 65, 4);

  #[test]
  fn r733_a_hopper_puts_no_shulker_box_into_a_shulker_box() {
    let c = Content::get();
    let front = BlockPos::new(HOP.x, HOP.y - 1, HOP.z);
    let mut world = World::new(0, Rng::new(0), c);
    let chunk = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let kinds =
      [(HOP, BlockKind::Hopper), (front, BlockKind::ShulkerBox)];
    for (at, kind) in kinds {
      let state = c.blocks.default_state(kind);
      world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the cell lies in a loaded chunk");
    }
    let mut blocks = BlockEntities::new();
    blocks.insert(HOP, BlockEntity::Hopper(Hopper::new()));
    let boxed = ItemKind::Block(BlockKind::ShulkerBox);
    for kind in [boxed, ItemKind::Stick] {
      let one = ItemStack::of(kind, 1, c);
      let rest = hopper_store_mut(&mut blocks, HOP).insert(one, c);
      assert!(rest.is_none());
    }
    assert!(push(HOP, front, &world, &mut blocks), "the stick goes");
    assert!(!push(HOP, front, &world, &mut blocks), "the box stays");
    let kept = hopper_store(&blocks, HOP);
    let left = kept.slot(0).expect("the box is still in the hopper");
    assert!(left.is_shulker_box(c));
    let inside = blocks.get(front).and_then(BlockEntity::container);
    let inside = inside.expect("the shulker box has a store");
    let stick = inside.slot(0).expect("the stick lies in it");
    assert_eq!(stick.def(c).kind, ItemKind::Stick);
  }

  /// One chunk with a hopper of the facing `facing` at `HOP` and a Wing
  /// Loom at `loom` (R601).
  fn r601_world(facing: u8, loom: BlockPos) -> World {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let chunk = ChunkPos::new(0, 0);
    w.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let hopper = c.blocks.default_state(BlockKind::Hopper);
    let key = PropertyKey::HopperFacing;
    let hopper = c.blocks.with_value(hopper, key, facing);
    let machine = c.blocks.default_state(BlockKind::WingLoom);
    for (at, state) in [(HOP, hopper), (loom, machine)] {
      w.set_block(at, state, SetBlockFlags::RAW)
        .expect("the cell lies in a loaded chunk");
    }
    w
  }

  /// `n` items of `kind` (R601).
  fn r601_stack(kind: ItemKind, n: u8) -> ItemStack {
    ItemStack::of(kind, n, Content::get())
  }

  /// `n` Chorus Fruit (R601).
  fn r601_fruit(n: u8) -> ItemStack {
    r601_stack(ItemKind::Food(FoodKind::ChorusFruit), n)
  }

  /// A hopper entity that holds `slots`, from the first slot on (R601).
  fn r601_hopper(slots: &[ItemStack]) -> BlockEntity {
    let mut hopper = Hopper::new();
    for (i, stack) in slots.iter().enumerate() {
      *hopper.store_mut().slot_mut(i) = Some(stack.clone());
    }
    BlockEntity::Hopper(hopper)
  }

  /// The loom at `at` (R601).
  fn r601_loom(blocks: &BlockEntities, at: BlockPos) -> WingLoom {
    match blocks.get(at) {
      Some(BlockEntity::WingLoom(loom)) => (**loom).clone(),
      other => panic!("no loom at {at:?}, but {other:?}"),
    }
  }

  #[test]
  fn r601_a_hopper_feeds_the_loom_from_above_and_from_a_side() {
    let ways = [(0, Direction::Down), (1, Direction::North)];
    for (facing, way) in ways {
      let at = HOP.offset(way);
      let w = r601_world(facing, at);
      let mut entities = EntityStore::new(w.content());
      let mut blocks = BlockEntities::new();
      blocks.insert(HOP, r601_hopper(&[r601_fruit(3)]));
      tick(HOP, &w, &mut blocks, &mut entities);
      assert_eq!(r601_loom(&blocks, at).fruit, Some(r601_fruit(1)));
      assert_eq!(hopper_store(&blocks, HOP).slot(0), Some(&r601_fruit(2)));
      for _ in 0..16 {
        tick(HOP, &w, &mut blocks, &mut entities);
      }
      assert_eq!(r601_loom(&blocks, at).fruit, Some(r601_fruit(3)));
      assert_eq!(hopper_store(&blocks, HOP).slot(0), None, "{way:?}");
    }
  }

  #[test]
  fn r601_the_loom_takes_no_other_item_and_no_more_than_a_stack() {
    let at = HOP.offset(Direction::Down);
    let w = r601_world(0, at);
    let mut entities = EntityStore::new(w.content());
    let wings = r601_stack(ItemKind::Elytra, 1);
    let mut blocks = BlockEntities::new();
    blocks.insert(HOP, r601_hopper(std::slice::from_ref(&wings)));
    tick(HOP, &w, &mut blocks, &mut entities);
    assert!(blocks.get(at).is_none(), "a refused item leaves no entry");
    assert_eq!(hopper_store(&blocks, HOP).slot(0), Some(&wings));
    let full = WingLoom {
      fruit: Some(r601_fruit(64)),
      ..WingLoom::new()
    };
    let mut blocks = BlockEntities::new();
    blocks.insert(HOP, r601_hopper(&[r601_fruit(1)]));
    blocks.insert(at, BlockEntity::WingLoom(Box::new(full.clone())));
    tick(HOP, &w, &mut blocks, &mut entities);
    assert_eq!(r601_loom(&blocks, at), full);
    assert_eq!(hopper_store(&blocks, HOP).slot(0), Some(&r601_fruit(1)));
  }

  #[test]
  fn r601_a_hopper_below_takes_the_wings_once_and_leaves_the_fruit() {
    let c = Content::get();
    let at = HOP.offset(Direction::Up);
    let w = r601_world(0, at);
    let mut entities = EntityStore::new(c);
    let mut blocks = BlockEntities::new();
    let stocked = WingLoom {
      fruit: Some(r601_fruit(64)),
      ..WingLoom::new()
    };
    blocks.insert(HOP, r601_hopper(&[]));
    blocks.insert(at, BlockEntity::WingLoom(Box::new(stocked)));
    // As the session does: the loom ticks, and then the hopper. The first
    // pair is made at tick 400 and the second at tick 801.
    for now in 0..810 {
      if let Some(BlockEntity::WingLoom(loom)) = blocks.get_mut(at) {
        loom.tick(c);
      }
      tick(HOP, &w, &mut blocks, &mut entities);
      let store = hopper_store(&blocks, HOP);
      let made = (0..5).filter(|&i| store.slot(i).is_some()).count();
      let due = usize::from(now >= 400) + usize::from(now >= 801);
      assert_eq!(made, due, "at tick {now}");
      let loom = r601_loom(&blocks, at);
      assert!(loom.wings.is_none(), "taken in the tick it is made");
      let fruit = loom.fruit.map_or(0, |s| s.count);
      assert_eq!(fruit, if now < 401 { 32 } else { 0 }, "at tick {now}");
    }
  }

  #[test]
  fn r601_a_full_hopper_leaves_the_wings_in_the_loom() {
    let at = HOP.offset(Direction::Up);
    let w = r601_world(0, at);
    let mut entities = EntityStore::new(w.content());
    let mut blocks = BlockEntities::new();
    let done = WingLoom {
      wings: Some(r601_stack(ItemKind::Elytra, 1)),
      ..WingLoom::new()
    };
    let sticks = r601_stack(ItemKind::Stick, 64);
    let slots: [ItemStack; 5] = std::array::from_fn(|_| sticks.clone());
    blocks.insert(HOP, r601_hopper(&slots));
    blocks.insert(at, BlockEntity::WingLoom(Box::new(done.clone())));
    tick(HOP, &w, &mut blocks, &mut entities);
    assert_eq!(r601_loom(&blocks, at), done);
  }

  #[test]
  fn r308_a_hopper_faces_down_then_north_south_west_and_east() {
    assert_eq!(facing_direction(0), Direction::Down);
    assert_eq!(facing_direction(1), Direction::North);
    assert_eq!(facing_direction(2), Direction::South);
    assert_eq!(facing_direction(3), Direction::West);
    assert_eq!(facing_direction(4), Direction::East);
  }

  #[test]
  #[should_panic(expected = "a hopper faces 0 to 4")]
  fn r308_a_hopper_facing_above_4_is_refused() {
    facing_direction(5);
  }

  #[test]
  fn r308_the_pickup_box_is_the_own_cell_and_the_cell_above() {
    let b = pickup_box(BlockPos::new(3, 64, -2));
    assert_eq!((b.min.x, b.min.y, b.min.z), (3.0, 64.0, -2.0));
    assert_eq!((b.max.x, b.max.y, b.max.z), (4.0, 66.0, -1.0));
  }

  #[test]
  fn r308_the_stores_and_the_furnaces_are_containers() {
    for kind in [
      BlockKind::Chest,
      BlockKind::Barrel,
      BlockKind::Dispenser,
      BlockKind::Hopper,
      BlockKind::Furnace,
      BlockKind::Smoker,
    ] {
      assert!(is_container(kind), "{kind:?} is a container");
    }
    assert!(!is_container(BlockKind::Air), "air is no container");
    assert!(keeps_store(BlockKind::Hopper), "a hopper keeps a store");
    assert!(!keeps_store(BlockKind::Furnace), "a furnace keeps none");
  }
}
