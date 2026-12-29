//! The actions of triggered blocks, run by the session (Spec 5.10, 5.8.11;
//! R307).
//!
//! The world emits `DispenserTriggered` and `CrafterTriggered` when a
//! block's action is due, 4 ticks after its rising signal (`triggered.rs`
//! in the world crate). The block entities and the item entities are held
//! by the session, so the action runs here.
//!
//! A Dispenser or Dropper picks a random non-empty slot and ejects one of
//! its items in front. A Crafter crafts from its 3 by 3 grid and ejects the
//! result from its front. An ejected stack goes into the store of the block
//! in front when that block keeps one, and what does not fit is thrown out
//! as an item entity at the front cell (L2276).
//!
//! APPROX: a Dispenser takes the Dropper's rule, as the spec's "drops it
//! like a dropper" (L2277) says. The spec's last bullet (L2278) can be read
//! as an item thrown out in front, so a chest in front of a dispenser may
//! take nothing (a reading to check).
//! A hopper in front keeps a store (R308), so the item goes into it.
//!
//! A Dispenser sets a shulker box down as a block (L2277; R681), with what
//! it holds. The box is set against the dispenser, so its lid opens away
//! from it, as that of any box does from what it was set against.
//!
//! Gaps
//! (R307): a furnace in front (its input and fuel choice is not built, so
//! the item is thrown out), the other special behaviours of a Dispenser's
//! items (L2277), and the sounds, including the click of an empty dispenser
//! (L2275, L6276) and that of a box it sets down.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{Aabb, BlockPos, Direction, Rng, Vec3};
use haiku_items::{
  BlockEntities, BlockEntity, Container, CraftingGrid, ItemStack,
};
use haiku_mobs::EntityStore;
use haiku_world::{PlaceContext, World};

use crate::session::block_centre;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Side of the grid a Crafter reads: 3 by 3 (Spec 5.8.11, L5523; R307).
const GRID_WIDTH: u8 = 3;

/// Cells of the grid a Crafter reads (R307).
const GRID_CELLS: usize = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Runs the action of the Dispenser or Dropper at `pos` (Spec 5.10, L2275
/// to L2277; R307): a random non-empty slot gives one item, which is
/// ejected in front. When every slot is empty the block clicks and nothing
/// moves; the click is a sound, a gap. A cell that holds no Dispenser or
/// Dropper any more does nothing (`triggered_cell`).
///
/// A shulker box from a Dispenser becomes a block in front, where the cell
/// is free and neither a creature nor the player, whose box is `player`,
/// stands in it (R681). Else it is ejected as any other item.
///
/// # Panics
///
/// When `pos` lies outside a loaded chunk, which a triggered tick never
/// does.
pub(crate) fn dispense(
  pos: BlockPos,
  world: &mut World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
  rng: &mut Rng,
  player: Aabb,
) {
  let Some((kind, facing)) = triggered_cell(pos, world) else {
    return;
  };
  if kind == BlockKind::Crafter {
    return;
  }
  let item = {
    let grid = store_at(pos, kind, blocks);
    let filled: Vec<usize> =
      (0..grid.len()).filter(|&i| grid.slot(i).is_some()).collect();
    if filled.is_empty() {
      return;
    }
    let n = u32::try_from(filled.len()).expect("at most 9 slots");
    let pick = filled[rng.below(n) as usize];
    grid.take_one(pick).expect("the slot holds an item")
  };
  let front = pos.offset(facing);
  if kind == BlockKind::Dispenser {
    let corner =
      Vec3::new(f64::from(front.x), f64::from(front.y), f64::from(front.z));
    let cell = Aabb::new(corner, corner + Vec3::new(1.0, 1.0, 1.0));
    let mut standing = entities.boxes_in(cell);
    standing.push(player);
    if set_box(&item, (pos, facing), world, blocks, standing) {
      return;
    }
  }
  eject(front, item, world, blocks, entities, rng);
}

/// Sets the shulker box `item` down as a block, with what it holds, in the
/// cell before the Dispenser that `from` tells, its cell and its facing
/// (L2277; R681). Returns false, and changes nothing, for any other item,
/// and when the block cannot be placed: the cell is taken or warded, or one
/// of `standing` is in it.
fn set_box(
  item: &ItemStack,
  from: (BlockPos, Direction),
  world: &mut World,
  blocks: &mut BlockEntities,
  standing: Vec<Aabb>,
) -> bool {
  let content = world.content();
  let places = item.def(content).places;
  let Some(block) = places.filter(|kind| kind.is_shulker_box()) else {
    return false;
  };
  let (pos, face) = from;
  let front = pos.offset(face);
  // A container that went in this very tick still has its entry, which the
  // session empties when it hears of the loss.
  if blocks.get(front).is_some() {
    return false;
  }
  // A box goes by the face it is set against and not by a look.
  let placing = PlaceContext {
    block,
    pos: front,
    against: pos,
    face,
    hit: front.center(),
    yaw: 0.0,
    pitch: 0.0,
    sneaking: false,
    blockers: standing,
  };
  if world.place_block(&placing).is_err() {
    return false;
  }
  if let Some(slots) = &item.contents {
    let store = Container::from_slots(slots.clone());
    blocks.insert(front, BlockEntity::Chest(store));
  }
  true
}

/// Runs the check of the Crafter at `pos` (Spec 5.8.11, L2241; R307): its
/// 3 by 3 grid is matched to a recipe, one of each ingredient is taken, and
/// the result leaves from the front. A grid that matches no recipe does
/// nothing, and neither does a cell that holds no Crafter any more
/// (`triggered_cell`).
///
/// # Panics
///
/// When `pos` lies outside a loaded chunk, which a triggered tick never
/// does.
pub(crate) fn craft(
  pos: BlockPos,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
  rng: &mut Rng,
) {
  let content = world.content();
  let Some((kind, facing)) = triggered_cell(pos, world) else {
    return;
  };
  if kind != BlockKind::Crafter {
    return;
  }
  let front = pos.offset(facing);
  let (result, leftovers) = {
    let store = store_at(pos, BlockKind::Crafter, blocks);
    let mut grid = CraftingGrid::new(GRID_WIDTH);
    for i in 0..GRID_CELLS {
      *grid.cell_mut(i) = store.slot(i).cloned();
    }
    let Some(found) = grid.find_match(content) else {
      return;
    };
    let leftovers = grid.consume(&found, content);
    for i in 0..GRID_CELLS {
      *store.slot_mut(i) = grid.cell(i).cloned();
    }
    (found.result, leftovers)
  };
  eject(front, result, world, blocks, entities, rng);
  for stack in leftovers {
    eject(front, stack, world, blocks, entities, rng);
  }
}

/// The kind of the triggered block at `pos`, and its six-way facing, which
/// points to the cell in front of it (L2276). `None` when the cell
/// holds no triggered block any more: the trigger fires in the block ticks,
/// and the player or a blast can take the block away before the session
/// routes the event in the same tick (R572).
///
/// # Panics
///
/// When the cell lies outside a loaded chunk, or a triggered block has no
/// facing.
fn triggered_cell(
  pos: BlockPos,
  world: &World,
) -> Option<(BlockKind, Direction)> {
  let content = world.content();
  let state = world.block(pos).expect("a triggered block is loaded");
  let kind = content.blocks.kind_of(state);
  if !kind.is_triggered_block() {
    return None;
  }
  let facing = content
    .blocks
    .value(state, PropertyKey::Facing)
    .expect("a triggered block has a six-way facing");
  Some((kind, Direction::from_index(usize::from(facing))))
}

/// Whether a block of `kind` keeps the container an ejected stack goes
/// into: a chest, barrel, shulker box, dispenser, dropper, crafter (R307),
/// or hopper (R308). A furnace does not, since its slots are chosen by
/// recipe (a gap).
pub(crate) fn keeps_store(kind: BlockKind) -> bool {
  kind.is_triggered_block()
    || kind.is_chest()
    || kind == BlockKind::Hopper
    || matches!(
      kind,
      BlockKind::Barrel
        | BlockKind::ShulkerBox
        | BlockKind::DyedShulkerBox(_)
    )
}

/// The container of the block at `pos` of `kind`, made empty when the block
/// has none yet, as a furnace's screen does (R159, R307).
///
/// # Panics
///
/// When `kind` keeps no container, so `keeps_store` was not checked first.
pub(crate) fn store_at(
  pos: BlockPos,
  kind: BlockKind,
  blocks: &mut BlockEntities,
) -> &mut Container {
  if blocks.get(pos).is_none() {
    let entity =
      BlockEntity::empty_for(kind).expect("the block keeps a container");
    blocks.insert(pos, entity);
  }
  blocks
    .get_mut(pos)
    .and_then(BlockEntity::container_mut)
    .expect("the block keeps a container")
}

/// Puts `stack` into the store of the block at `front` when that block keeps
/// one, and throws what does not fit out as an item entity at the front
/// cell (L2276; R307). A block with no store takes nothing, so the stack is
/// thrown out, and so is a shulker box before a shulker box (R733).
fn eject(
  front: BlockPos,
  stack: ItemStack,
  world: &World,
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
  rng: &mut Rng,
) {
  let content = world.content();
  let kind = world
    .block(front)
    .map(|state| content.blocks.kind_of(state));
  let rest = match kind {
    Some(kind)
      if keeps_store(kind) && stack.may_lie_in(kind, content) =>
    {
      store_at(front, kind, blocks).insert(stack, content)
    }
    _ => Some(stack),
  };
  if let Some(rest) = rest {
    entities.drop_stacks(block_centre(front), vec![rest], rng);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// The actions run through the session, and are tested in `session.rs`
// (R307), where a session holds the block entities and the entities.
