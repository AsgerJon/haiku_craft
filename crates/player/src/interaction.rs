//! Block use and building rules (Spec 9.16, 6.2.5, 9.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BedPart, BlockKind, BlockStateId, ChestType, Content, CookingStation,
  DamageSource, DamageType, FluidKind, ItemKind, ItemUse, MobKind,
  PropertyKey, ToolKind,
};
use haiku_core::{Aabb, BlockPos, DimensionType, Direction, Rng, Vec3};
use haiku_items::{
  counts_as_shelf, is_clear_middle, shelf_power, BlockEntities, BlockEntity,
  BrewingStand, Container, Furnace, Hand, ItemStack, Menu, PedestalKind,
  PlayerInventory, SignSide,
};
use haiku_world::{
  BlockHit, Explosion, ExplosionInteraction, PlaceContext, SetBlockFlags,
  World,
};

use crate::body::Body;
use crate::player_event::PlayerEvent;
use crate::player_tick_context::PlayerTickContext;
use crate::respawn_anchor::use_anchor;
use crate::respawn_point::RespawnPoint;
use crate::ritual::{ritual_near, start_ritual_after_set};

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

/// Rotation steps of a standing sign in a full turn (L1520, L1667; R374).
const SIGN_STEPS: f64 = 16.0;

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
  /// The slots of a shulker box just placed, for `use_on_block` to keep
  /// as the box's block entity at the placed cell (R247).
  pub placed_contents: Option<Vec<Option<ItemStack>>>,
  /// The sign whose edit screen opens, with the side the player stands in
  /// front of (R424).
  pub sign: Option<(BlockPos, SignSide)>,
  /// The respawn point the use set, for the player to keep (R539).
  pub respawn: Option<RespawnPoint>,
  /// Whether the held item may change no block, since the player may not
  /// build (Spec 9.10; R572). It is set before the rules run.
  pub held_barred: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Applies the block rules to a use on `hit` with the item in `hand`.
///
/// Honeycomb waxes a copper door or trapdoor first (R423). Levers, buttons,
/// repeaters, comparators, and the daylight detector act next (R301, R304,
/// R306), and then a bell rings (L2173; R576). Beds, containers, and the
/// crafting table
/// act after them, since the block takes the use itself (Spec 9.16).
/// Otherwise
/// the held item's use rule applies. `ctx` gives the world, the block
/// entities, and the
/// enchantment seed of the tick. `body` is the player: its feet are
/// where spilled stacks land and where a placed block may not lie, and
/// its yaw and pitch give the facing of a placed block. `infinite` is
/// the infinite materials ability (Spec 9.10): held consumables are then
/// kept. `may_build` is the ability to place and break blocks (L4171):
/// without it the held item changes no block, and only the uses that the
/// block takes itself are left (R572).
///
/// APPROX (R572): the uses a block takes itself are the switches, the
/// doors, the screens, the beds and the signs, and also the frame, the
/// pedestal and the anchor that take an item, as a chest does. The spec
/// says only that Adventure cannot build (L4176, L4535).
///
/// # Panics
///
/// When the hit cell lies in an unloaded chunk.
pub(crate) fn use_on_block(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  ctx: &mut PlayerTickContext<'_>,
  body: &Body,
  infinite: bool,
  may_build: bool,
) -> Interaction {
  let c = ctx.world.content();
  let state = state_at(ctx.world, hit.pos);
  let mut out = Interaction {
    held_barred: !may_build,
    ..Interaction::default()
  };
  // Honeycomb waxes a copper door or trapdoor before a use opens it (R423).
  // Then a lever or button takes the use first (Spec 5.7.2, R301), then a
  // repeater or comparator (R304), the daylight detector (R306), and a
  // bell (R576).
  out.applied = (may_build
    && wax_copper_switch(c, state, hit, hand, inv, ctx.world, infinite))
    || ctx.world.use_switch(hit.pos)
    || ctx.world.use_diode(hit.pos)
    || ctx.world.use_daylight_detector(hit.pos)
    || ctx.world.ring_bell(hit.pos)
    || open_block(
      c,
      ctx.world,
      state,
      hit.pos,
      ctx.block_entities,
      ctx.enchant_seed,
      &mut out,
    )
    || open_sign(c, state, hit.pos, body, ctx.block_entities, &mut out)
    || use_vault(c, state, hit.pos, hand, (&*inv, body), &mut out)
    || use_pedestal(
      c,
      ctx.world,
      state,
      hit.pos,
      (hand, infinite),
      inv,
      ctx.block_entities,
      body,
      &mut out,
    )
    || frame_eye(hit, hand, inv, ctx.world, c, infinite)
    || use_anchor(
      ctx.world,
      (hit.pos, state),
      (hand, infinite),
      inv,
      body,
      &mut out,
    )
    || held_rule(hit, hand, inv, ctx, body, infinite, &mut out);
  keep_placed_contents(hit, ctx.block_entities, &mut out);
  out
}

/// Places the block item in `hand` against `hit` and does nothing else
/// (R562). The block in view takes no use of its own, and a held item
/// that places no block does nothing. This is all that a held use button
/// repeats, so no door flaps and no screen opens again. The arguments
/// are those of `use_on_block`.
///
/// APPROX (R562): a block in view that has a use of its own gets the
/// block set against it on a repeat, as a sneaking player sets one
/// against a vault. The documents give no rule for a held use button.
pub(crate) fn place_on_block(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  ctx: &mut PlayerTickContext<'_>,
  body: &Body,
  infinite: bool,
) -> Interaction {
  let c = ctx.world.content();
  let mut out = Interaction::default();
  let places = inv
    .hand(hand)
    .is_some_and(|stack| stack.def(c).use_kind == ItemUse::Place);
  out.applied =
    places && held_rule(hit, hand, inv, ctx, body, infinite, &mut out);
  keep_placed_contents(hit, ctx.block_entities, &mut out);
  out
}

/// Keeps the slots of a shulker box just placed against `hit` as the
/// box's block entity at the placed cell (R247).
fn keep_placed_contents(
  hit: BlockHit,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if let Some(slots) = out.placed_contents.take() {
    let chest = Container::from_slots(slots);
    blocks.insert(hit.pos.offset(hit.face), BlockEntity::Chest(chest));
  }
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
/// Returns false for blocks that take no use of their own. An Enchanting
/// Table opens with `seed` as its enchantment seed, and with the
/// bookshelves around it counted (Spec 7.9.1, R334).
fn open_block(
  c: &Content,
  world: &World,
  state: BlockStateId,
  pos: BlockPos,
  blocks: &mut BlockEntities,
  seed: u64,
  out: &mut Interaction,
) -> bool {
  match c.blocks.kind_of(state) {
    // The Trapped Chest and the Copper Chests open as the Chest does (R242).
    kind if kind.is_chest() => {
      let halves = chest_halves(c, state, pos, blocks);
      out.menu = Some(Menu::chest(halves));
    }
    BlockKind::Barrel => {
      // A barrel keeps its slots in the chest's container entity (R223).
      if blocks.get(pos).is_none() {
        blocks.insert(pos, BlockEntity::Chest(Container::new(CHEST_SLOTS)));
      }
      out.menu = Some(Menu::barrel(pos));
    }
    BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_) => {
      // A shulker box keeps its slots in the chest's container entity
      // (R237).
      if blocks.get(pos).is_none() {
        blocks.insert(pos, BlockEntity::Chest(Container::new(CHEST_SLOTS)));
      }
      out.menu = Some(Menu::shulker_box(pos));
    }
    // R535: a provision chest opens its own screen; the session fills it
    // with the kit of its place when one is due.
    BlockKind::ProvisionChest => {
      if blocks.get(pos).is_none() {
        let entity = BlockEntity::empty_for(BlockKind::ProvisionChest)
          .expect("a provision chest keeps a container");
        blocks.insert(pos, entity);
      }
      out.menu = Some(Menu::provisions(pos));
      out.events.push(PlayerEvent::ProvisionsOpened { pos });
    }
    // R307: a Dispenser, Dropper, or Crafter opens its 3 by 3 grid.
    kind if kind.is_triggered_block() => {
      grid_screen(kind, pos, blocks, out);
    }
    // R308: a Hopper opens its row of five slots.
    BlockKind::Hopper => {
      hopper_screen(pos, blocks, out);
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
    // R402: a Brewing Stand opens its bottles, ingredient, and fuel.
    BlockKind::BrewingStand => {
      brewing_screen(pos, blocks, out);
    }
    BlockKind::CraftingTable => {
      out.menu = Some(Menu::crafting_table());
    }
    BlockKind::Stonecutter => {
      out.menu = Some(Menu::stonecutter());
    }
    BlockKind::EnchantingTable => {
      let shelves = enchant_shelves(c, world, pos);
      out.menu = Some(Menu::enchanting(shelves, seed));
    }
    BlockKind::Anvil | BlockKind::ChippedAnvil | BlockKind::DamagedAnvil => {
      out.menu = Some(Menu::anvil(pos));
    }
    BlockKind::SmithingTable => {
      out.menu = Some(Menu::smithing_table(pos));
    }
    // R403: a Grindstone and a Cartography Table open their screens.
    BlockKind::Grindstone => {
      out.menu = Some(Menu::grindstone());
    }
    BlockKind::CartographyTable => {
      out.menu = Some(Menu::cartography_table());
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

/// Opens the edit screen of the sign the use lands on (Spec 12.6.2; R424).
///
/// A sign with no text entry gets an empty one. The side is the one the
/// player stands in front of (see `sign_side`). Returns false for blocks
/// that are not signs, so a banner or any other block takes no edit.
fn open_sign(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  body: &Body,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) -> bool {
  let kind = c.blocks.kind_of(state);
  if !kind.is_sign() {
    return false;
  }
  if blocks.get(pos).is_none() {
    let entity =
      BlockEntity::empty_for(kind).expect("a sign keeps its text");
    blocks.insert(pos, entity);
  }
  assert!(
    matches!(blocks.get(pos), Some(BlockEntity::Sign(_))),
    "the sign at {pos:?} holds sign text (R424)"
  );
  out.sign = Some((pos, sign_side(c, state, pos, body.pos)));
  true
}

/// The use of a hand on a Vault block at `pos` (design 12; R536): the
/// event `VaultUsed` goes to the session, which knows whether this is the
/// vault of a stronghold reward room. Returns false for any other block.
///
/// Only the main hand uses it, so one press is one event. A Vault block
/// elsewhere, such as in a trial chamber, gets the event too and the
/// session does nothing with it, as before. A sneaking player holding a
/// block places it against the vault instead (APPROX, as at a pedestal).
fn use_vault(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  hand: Hand,
  (inv, body): (&PlayerInventory, &Body),
  out: &mut Interaction,
) -> bool {
  if c.blocks.kind_of(state) != BlockKind::Vault || hand != Hand::Main {
    return false;
  }
  let holds_block = inv
    .hand(hand)
    .is_some_and(|s| matches!(s.def(c).kind, ItemKind::Block(_)));
  if body.is_sneaking() && holds_block {
    return false;
  }
  out.events.push(PlayerEvent::VaultUsed { pos });
  true
}

/// The use of a hand on the Pedestal or Keystone Pedestal at `pos`
/// (design 6.1, 6.3; R533). Returns false for any other block.
///
/// An item in the hand sets one of it on an empty pedestal, and an empty
/// hand takes the item back from a full one (the stack is split, so a
/// held stack of eyes gives one per use). While a ritual runs on the
/// figure the use is taken and does nothing. A full pedestal takes the
/// use of any item that is not a block, so an eye is not thrown at it.
/// APPROX: the design says only "an item" and "an empty hand". A sneaking
/// player holding a block places it against the pedestal instead, since
/// the pedestals of the figure stand side by side. After an eye is set
/// the ritual starts when the figure is complete.
///
/// `held_by` is the hand and the infinite materials ability (Spec 9.10):
/// under it the set item is a copy, as an eye in an End Portal Frame is.
#[allow(clippy::too_many_arguments)]
fn use_pedestal(
  c: &Content,
  world: &World,
  state: BlockStateId,
  pos: BlockPos,
  held_by: (Hand, bool),
  inv: &mut PlayerInventory,
  blocks: &mut BlockEntities,
  body: &Body,
  out: &mut Interaction,
) -> bool {
  let kind = c.blocks.kind_of(state);
  if PedestalKind::of_block(kind).is_none() {
    return false;
  }
  let (hand, infinite) = held_by;
  let holds_block = inv
    .hand(hand)
    .is_some_and(|s| matches!(s.def(c).kind, ItemKind::Block(_)));
  if body.is_sneaking() && holds_block {
    return false;
  }
  if ritual_near(world, blocks, pos).is_some() {
    return true;
  }
  if blocks.get(pos).is_none() {
    let entity = BlockEntity::empty_for(kind).expect("a pedestal keeps one");
    blocks.insert(pos, entity);
  }
  let Some(BlockEntity::Pedestal(pedestal)) = blocks.get_mut(pos) else {
    panic!("the pedestal at {pos:?} holds a pedestal entity (R533)");
  };
  let full = pedestal.item().is_some();
  let hand_full = inv.hand(hand).is_some();
  match (full, hand_full) {
    (true, false) => {
      let stack = pedestal.take().expect("the pedestal was full");
      give(c, inv, stack, body.pos, out);
      true
    }
    (true, true) => !holds_block,
    (false, true) => {
      let one = if infinite {
        let held = inv.hand(hand).expect("the hand was full");
        ItemStack {
          count: 1,
          ..held.clone()
        }
      } else {
        take_one(inv, hand)
      };
      let eye = one.def(c).kind == ItemKind::EyeOfEnder;
      pedestal.set(one);
      if eye {
        start_ritual_after_set(world, blocks, pos);
      }
      true
    }
    (false, false) => false,
  }
}

/// The side of the sign in `state` at `pos` that a player at `from` stands
/// in front of (APPROX, R424). The front is the half of the cell that its
/// facing points to, so the side is the front when the player is on that
/// half.
fn sign_side(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  from: Vec3,
) -> SignSide {
  let (nx, nz) = sign_front(c, state);
  let dx = from.x - (f64::from(pos.x) + CELL_CENTRE);
  let dz = from.z - (f64::from(pos.z) + CELL_CENTRE);
  if nx * dx + nz * dz >= 0.0 {
    SignSide::Front
  } else {
    SignSide::Back
  }
}

/// The horizontal unit vector `(x, z)` that the front of a sign in `state`
/// faces (APPROX, R424). A standing sign faces its rotation step: step 0
/// is north (R374), and each step turns 22.5 degrees clockwise. A wall
/// sign faces its facing. A ceiling hanging sign has no facing key (R374),
/// so it faces north.
fn sign_front(c: &Content, state: BlockStateId) -> (f64, f64) {
  match c.blocks.kind_of(state) {
    BlockKind::WoodSign(_) => {
      let step = c
        .blocks
        .value(state, PropertyKey::Rotation)
        .expect("a standing sign has a rotation");
      let angle = f64::from(step) * std::f64::consts::TAU / SIGN_STEPS;
      (angle.sin(), -angle.cos())
    }
    BlockKind::WoodWallSign(_) | BlockKind::WoodWallHangingSign(_) => {
      let facing = c
        .blocks
        .value(state, PropertyKey::HorizontalFacing)
        .expect("a wall sign has a facing");
      let (dx, _, dz) = Direction::HORIZONTAL[usize::from(facing)].offset();
      (f64::from(dx), f64::from(dz))
    }
    _ => (0.0, -1.0),
  }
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
    let furnace = Furnace::new(station);
    blocks.insert(pos, BlockEntity::Furnace(Box::new(furnace)));
  }
  out.menu = Some(Menu::furnace(station, pos));
}

/// Opens the screen of the brewing stand at `pos`, adding an empty stand
/// entity when the block has none (R402).
fn brewing_screen(
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if blocks.get(pos).is_none() {
    let stand = BrewingStand::new();
    blocks.insert(pos, BlockEntity::BrewingStand(Box::new(stand)));
  }
  out.menu = Some(Menu::brewing_stand(pos));
}

/// The bookshelf power of the Enchanting Table at `table` (Spec 7.9.1,
/// L3073): the plain bookshelves of its ring whose middle cell is empty
/// or replaceable, capped at 15 (`shelf_power`).
///
/// APPROX: a ring or middle cell in an unloaded chunk counts as no shelf
/// and as no clear middle. The spec does not say what such a cell holds.
/// This follows the explosion rule, which skips unloaded cells, so a
/// table on the edge of the loaded chunks still opens its menu.
fn enchant_shelves(c: &Content, world: &World, table: BlockPos) -> u8 {
  shelf_power(
    table,
    |cell| {
      world
        .block(cell)
        .is_some_and(|s| counts_as_shelf(c.blocks.kind_of(s)))
    },
    |cell| {
      world
        .block(cell)
        .is_some_and(|s| is_clear_middle(c.blocks.info(s).flags))
    },
  )
}

/// Opens the screen of the Dispenser, Dropper, or Crafter `kind` at `pos`,
/// adding its empty grid when the block has none (R307, as R159 does for
/// a furnace).
fn grid_screen(
  kind: BlockKind,
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if blocks.get(pos).is_none() {
    let entity = BlockEntity::empty_for(kind)
      .expect("a Dispenser, Dropper, or Crafter keeps a grid");
    blocks.insert(pos, entity);
  }
  out.menu = Some(Menu::block_grid(kind, pos));
}

/// Opens the screen of the Hopper at `pos`, adding its empty store when the
/// block has none (R308, as R159 does for a furnace).
fn hopper_screen(
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if blocks.get(pos).is_none() {
    let entity = BlockEntity::empty_for(BlockKind::Hopper)
      .expect("a hopper keeps a store");
    blocks.insert(pos, entity);
  }
  out.menu = Some(Menu::hopper(pos));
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

/// Puts a held Eye of Ender into the End Portal Frame at `hit` when the
/// frame is empty (Spec 1.3.6, R392). The eye is used up unless the player
/// has infinite materials. Returns true when the eye went in.
fn frame_eye(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  world: &mut World,
  c: &Content,
  infinite: bool,
) -> bool {
  match inv.hand(hand) {
    Some(stack) if stack.def(c).kind == ItemKind::EyeOfEnder => {}
    _ => return false,
  }
  if !world.place_eye(hit.pos) {
    return false;
  }
  if !infinite {
    consume_held(inv, hand);
  }
  true
}

/// Applies the use rule of the held item to the block at `hit`.
fn held_rule(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  ctx: &mut PlayerTickContext<'_>,
  body: &Body,
  infinite: bool,
  out: &mut Interaction,
) -> bool {
  let world = &mut *ctx.world;
  let rng = &mut *ctx.rng;
  let c = world.content();
  let feet = body.pos;
  let (kind, rule) = match inv.hand(hand) {
    Some(stack) => (stack.def(c).kind, stack.def(c).use_kind),
    None => return false,
  };
  // Every rule below adds, removes or changes a block but the spawn egg,
  // which a player who may not build keeps (L4176; R572, APPROX).
  if out.held_barred && !matches!(rule, ItemUse::SpawnEgg(_)) {
    return false;
  }
  match rule {
    ItemUse::ToolAction => {
      tool_action(world, inv, hand, hit.pos, kind, rng)
    }
    ItemUse::FillBucket => {
      fill_bucket(world, inv, hand, hit.pos, feet, infinite, out)
    }
    ItemUse::EmptyBucket(fluid) => {
      // Water evaporates in an ultrawarm dimension: the bucket empties
      // and no block is placed (Spec 1.2.2 (L99), R249).
      if fluid == FluidKind::Water && world.dimension.ultrawarm {
        swap_bucket(world, inv, hand, infinite, feet, out);
        return true;
      }
      let block = match fluid {
        FluidKind::Water => BlockKind::Water,
        FluidKind::Lava => BlockKind::Lava,
      };
      let placed = place_against(world, hit, block, body).is_some();
      if placed {
        swap_bucket(world, inv, hand, infinite, feet, out);
      }
      placed
    }
    ItemUse::PlacePowderSnow => {
      let placed =
        place_against(world, hit, BlockKind::PowderSnow, body).is_some();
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
      // The contents are read before the stack may be consumed (R247).
      let contents = inv.hand(hand).and_then(|s| s.contents.clone());
      let placed = place_against(world, hit, block, body);
      if let Some(state) = placed {
        out.placed_contents = contents;
        // The kind is read from the placed state (R454).
        out.events.push(PlayerEvent::BlockPlaced {
          pos: hit.pos.offset(hit.face),
          kind: c.blocks.kind_of(state),
          state,
        });
      }
      if placed.is_some() && !infinite {
        consume_held(inv, hand);
      }
      placed.is_some()
    }
    ItemUse::Ignite => ignite(hit, world, inv, hand, body, out, rng),
    ItemUse::BoneMeal => bone_meal(world, inv, hand, hit.pos, infinite),
    ItemUse::WaxOn => wax_on(world, inv, hand, hit.pos, infinite),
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
  rng: &mut Rng,
) -> bool {
  let ItemKind::Tool(tool, _) = kind else {
    return false;
  };
  let c = world.content();
  let state = state_at(world, pos);
  let from = c.blocks.kind_of(state);
  // An axe takes the wax off copper, or else scrapes one stage (R421).
  if tool == ToolKind::Axe && world.scrape_copper(pos) {
    wear_held(c, inv, hand, TOOL_ACTION_WEAR, rng);
    return true;
  }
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
  wear_held(c, inv, hand, TOOL_ACTION_WEAR, rng);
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
/// Returns the state placed, or `None` when the placement is refused.
fn place_against(
  world: &mut World,
  hit: BlockHit,
  block: BlockKind,
  body: &Body,
) -> Option<BlockStateId> {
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
  world.place_block(&ctx).ok()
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

/// Lights TNT, an unlit candle, or the cell in front of the clicked face
/// (Spec 5.6.4, L2277).
fn ignite(
  hit: BlockHit,
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  body: &Body,
  out: &mut Interaction,
  rng: &mut Rng,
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
    wear_held(c, inv, hand, FLINT_WEAR, rng);
    return true;
  }
  // A candle takes the flame on its wick, not a fire in front of it (R235).
  if let Some(kindled) = lit_candle(c, state_at(world, hit.pos)) {
    set_block(world, hit.pos, kindled);
    wear_held(c, inv, hand, FLINT_WEAR, rng);
    return true;
  }
  // The cell in front of the clicked face may be the opening of an
  // Obsidian frame: lighting it needs no fire to stand there first
  // (Spec 1.3.3 (L143), R249).
  let front = hit.pos.offset(hit.face);
  if world.light_portal(front).is_some() {
    wear_held(c, inv, hand, FLINT_WEAR, rng);
    return true;
  }
  let lit = place_against(world, hit, BlockKind::Fire, body).is_some();
  if lit {
    wear_held(c, inv, hand, FLINT_WEAR, rng);
  }
  lit
}

/// The state of `state` with its wick lit, when it is an unlit candle, or
/// None for any other state (L2277, R235). Water and wind putting a
/// candle out are not built.
fn lit_candle(c: &Content, state: BlockStateId) -> Option<BlockStateId> {
  let candle = matches!(
    c.blocks.kind_of(state),
    BlockKind::Candle | BlockKind::DyedCandle(_)
  );
  if candle && c.blocks.value(state, PropertyKey::Lit) == Some(0) {
    Some(c.blocks.with_value(state, PropertyKey::Lit, 1))
  } else {
    None
  }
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

/// Waxes the copper block at `pos` with the honeycomb in hand (L4454;
/// R421). The honeycomb is used up only when the world reports the wax.
fn wax_on(
  world: &mut World,
  inv: &mut PlayerInventory,
  hand: Hand,
  pos: BlockPos,
  infinite: bool,
) -> bool {
  if !world.apply_wax(pos) {
    return false;
  }
  if !infinite {
    consume_held(inv, hand);
  }
  true
}

/// Waxes the copper door or trapdoor at `hit` with the honeycomb in hand,
/// before a use opens it (L2849, L4454; R423). Returns false for any other
/// held item or block, and for a copper kind that is already waxed, so the
/// use goes on to the rules that follow.
fn wax_copper_switch(
  c: &Content,
  state: BlockStateId,
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  world: &mut World,
  infinite: bool,
) -> bool {
  let kind = c.blocks.kind_of(state);
  if !kind.is_copper_door() && !kind.is_copper_trapdoor() {
    return false;
  }
  let honeycomb = inv
    .hand(hand)
    .is_some_and(|stack| stack.def(c).use_kind == ItemUse::WaxOn);
  honeycomb && wax_on(world, inv, hand, hit.pos, infinite)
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
pub(crate) fn consume_held(inv: &mut PlayerInventory, hand: Hand) {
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
  rng: &mut Rng,
) {
  let slot = inv.hand_mut(hand);
  let stack = slot.as_mut().expect("the held item was read before use");
  if stack.wear(amount, c, rng) {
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
  use haiku_content::{CopperStage, DyeColor, RockKind, WoodType};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::MenuKind;
  use haiku_world::{Chunk, WorldEvent};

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
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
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
  fn r454_the_placed_block_event_carries_its_kind() {
    let c = Content::get();
    let mut w = floor_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut inv = PlayerInventory::new();
    let item = ItemKind::Block(stone);
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(item, 1, c));
    let mut blocks = BlockEntities::new();
    let feet = Vec3::new(5.5, 11.0, 5.5);
    let body = Body::new(feet, BodyParams::player());
    let hit = BlockHit {
      pos: BlockPos::new(0, 10, 0),
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    assert!(out.applied, "the stone was not placed");
    assert_eq!(out.events.len(), 1, "one placement is announced");
    let PlayerEvent::BlockPlaced { pos, kind, .. } = &out.events[0] else {
      panic!("the placement emits BlockPlaced");
    };
    assert_eq!(*pos, BlockPos::new(0, 11, 0));
    assert_eq!(*kind, stone);
  }

  #[test]
  fn r576_a_click_on_a_bell_rings_it_and_places_no_block() {
    let c = Content::get();
    let mut w = floor_world();
    let at = BlockPos::new(0, 10, 0);
    let bell = c.blocks.default_state(BlockKind::Bell);
    w.set_block(at, bell, SetBlockFlags::RAW).expect("loaded");
    w.drain_events();
    let mut inv = PlayerInventory::new();
    let item = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(item, 1, c));
    let mut blocks = BlockEntities::new();
    let feet = Vec3::new(5.5, 11.0, 5.5);
    let body = Body::new(feet, BodyParams::player());
    let hit = BlockHit {
      pos: at,
      face: Direction::Up,
      point: Vec3::new(0.5, 10.8, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    assert!(out.applied, "the bell takes the use");
    assert!(out.events.is_empty(), "no block was placed");
    assert_eq!(w.drain_events(), [WorldEvent::BellRung { pos: at }]);
    let above = w.block(BlockPos::new(0, 11, 0));
    assert_eq!(above, Some(BlockStateId::AIR), "nothing on the bell");
    let held = inv.hand(Hand::Main).expect("the stone is still held");
    assert_eq!(held.count, 1);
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
  fn r402_opening_a_brewing_stand_adds_an_empty_stand() {
    let mut blocks = BlockEntities::new();
    let pos = BlockPos::new(2, 64, 2);
    let mut out = Interaction::default();
    brewing_screen(pos, &mut blocks, &mut out);
    assert!(matches!(blocks.get(pos), Some(BlockEntity::BrewingStand(_))));
    let menu = out.menu.expect("the brewing stand screen opens");
    assert_eq!(menu.kind, MenuKind::BrewingStand);
    assert_eq!(menu.targets, vec![pos]);
  }

  #[test]
  fn r535_right_click_on_a_provision_chest_opens_the_provisions_screen() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::ProvisionChest);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the chest lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a provision chest opens a menu");
    assert_eq!(menu.kind, MenuKind::Provisions);
    assert_eq!(menu.targets, vec![pos]);
    assert_eq!(out.events, vec![PlayerEvent::ProvisionsOpened { pos }]);
    assert!(matches!(blocks.get(pos), Some(BlockEntity::Chest(_))));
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
  fn r223_right_click_on_a_barrel_opens_a_barrel_menu_with_its_slots() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::Barrel);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the barrel lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a barrel opens a menu");
    assert_eq!(menu.kind, MenuKind::Barrel);
    assert_eq!(menu.targets, vec![pos]);
    assert!(matches!(blocks.get(pos), Some(BlockEntity::Chest(_))));
  }

  #[test]
  fn r307_right_click_on_a_dispenser_opens_its_grid_and_adds_the_store() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::Dispenser);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the dispenser lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a dispenser opens a menu");
    assert_eq!(menu.kind, MenuKind::Dispenser);
    assert_eq!(menu.targets, vec![pos]);
    let Some(BlockEntity::Dispenser(grid)) = blocks.get(pos) else {
      panic!("the dispenser adds its empty grid");
    };
    assert_eq!(grid.len(), 9, "a 3 by 3 grid");
  }

  #[test]
  fn r308_right_click_on_a_hopper_opens_its_row_and_adds_the_store() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::Hopper);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the hopper lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a hopper opens a menu");
    assert_eq!(menu.kind, MenuKind::Hopper);
    assert_eq!(menu.targets, vec![pos]);
    let Some(BlockEntity::Hopper(hopper)) = blocks.get(pos) else {
      panic!("the hopper adds its empty store");
    };
    assert_eq!(hopper.store().len(), 5, "one row of five");
  }

  #[test]
  fn r237_right_click_on_a_shulker_box_opens_a_shulker_menu() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::ShulkerBox);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the shulker box lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a shulker box opens a menu");
    assert_eq!(menu.kind, MenuKind::ShulkerBox);
    assert_eq!(menu.targets, vec![pos]);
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
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    let menu = out.menu.expect("a stonecutter opens a menu");
    assert_eq!(menu.kind, MenuKind::Stonecutter);
  }

  #[test]
  fn r334_right_click_on_an_enchanting_table_opens_its_menu() {
    // [L5525] the table opens its menu, and takes the session's seed.
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::EnchantingTable);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the table lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 9,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    assert!(out.applied, "the table takes the use itself");
    let menu = out.menu.expect("an enchanting table opens a menu");
    assert_eq!(menu.kind, MenuKind::EnchantingTable);
    assert_eq!(menu.enchant_seed(), Some(9), "the table takes the seed");
  }

  #[test]
  fn r334_only_plain_bookshelves_with_a_clear_middle_are_counted() {
    // [L3073] the ring two blocks out at the table's height or one up,
    // with the middle cell empty. A Chiseled Bookshelf does not count.
    let c = Content::get();
    let mut w = floor_world();
    let shelf = c.blocks.default_state(BlockKind::Bookshelf);
    let chiseled = c.blocks.default_state(BlockKind::ChiseledBookshelf);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let table_state = c.blocks.default_state(BlockKind::EnchantingTable);
    let table = BlockPos::new(4, 11, 4);
    // Counted: the middle cells (5, 11, 4) and (3, 11, 3) are air.
    // Not counted: the chiseled shelf, and the shelf at (4, 11, 2),
    // whose middle cell (4, 11, 3) is stone.
    let cells = [
      (table, table_state),
      (BlockPos::new(6, 11, 4), shelf),
      (BlockPos::new(2, 11, 2), shelf),
      (BlockPos::new(4, 11, 6), chiseled),
      (BlockPos::new(4, 11, 2), shelf),
      (BlockPos::new(4, 11, 3), stone),
    ];
    for (cell, state) in cells {
      w.set_block(cell, state, SetBlockFlags::RAW)
        .expect("the cell lies in a loaded chunk");
    }
    assert_eq!(enchant_shelves(c, &w, table), 2);
  }

  #[test]
  fn r334_ring_cells_in_unloaded_chunks_count_as_no_shelf() {
    // [L3073] with APPROX: the ring cells at x = -2 and x = -1 lie in
    // the unloaded chunk to the west, so they are no shelf. The shelf at
    // (2, 10, 0) lies in the loaded chunk and counts.
    let c = Content::get();
    let mut w = floor_world();
    let shelf = c.blocks.default_state(BlockKind::Bookshelf);
    let table_state = c.blocks.default_state(BlockKind::EnchantingTable);
    let table = BlockPos::new(0, 10, 0);
    w.set_block(table, table_state, SetBlockFlags::RAW)
      .expect("the table lies in a loaded chunk");
    w.set_block(BlockPos::new(2, 10, 0), shelf, SetBlockFlags::RAW)
      .expect("the shelf lies in a loaded chunk");
    assert_eq!(enchant_shelves(c, &w, table), 1);
  }

  /// A shulker box stack holding one bone stack in slot 5.
  fn loaded_box(c: &Content) -> (ItemStack, Vec<Option<ItemStack>>) {
    let mut slots = vec![None; 27];
    slots[5] = Some(ItemStack::of(ItemKind::Bone, 4, c));
    let item = ItemStack::of(ItemKind::Block(BlockKind::ShulkerBox), 1, c);
    (item.with_contents(slots.clone(), c), slots)
  }

  /// A right-click on the floor's top face with the box in the main hand.
  fn place_box(
    inv: &mut PlayerInventory,
    blocks: &mut BlockEntities,
    w: &mut World,
    infinite: bool,
  ) -> bool {
    let hit = BlockHit {
      pos: BlockPos::new(0, 10, 0),
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, inv, &mut ctx, &body, infinite, true);
    out.applied
  }

  #[test]
  fn r247_placing_a_box_with_contents_restores_them() {
    let c = Content::get();
    let mut w = floor_world();
    let mut inv = PlayerInventory::new();
    let (item, slots) = loaded_box(c);
    *inv.hand_mut(Hand::Main) = Some(item);
    let mut blocks = BlockEntities::new();
    assert!(place_box(&mut inv, &mut blocks, &mut w, false));
    let cell = BlockPos::new(0, 11, 0);
    let Some(BlockEntity::Chest(chest)) = blocks.get(cell) else {
      panic!("the placed box has no block entity");
    };
    assert_eq!(chest.clone().into_slots(), slots);
    assert!(inv.hand(Hand::Main).is_none(), "the held box is used up");
  }

  #[test]
  fn r247_infinite_placement_copies_the_contents_and_keeps_the_box() {
    let c = Content::get();
    let mut w = floor_world();
    let mut inv = PlayerInventory::new();
    let (item, slots) = loaded_box(c);
    *inv.hand_mut(Hand::Main) = Some(item.clone());
    let mut blocks = BlockEntities::new();
    assert!(place_box(&mut inv, &mut blocks, &mut w, true));
    assert_eq!(inv.hand(Hand::Main), Some(&item), "the box is kept");
    let cell = BlockPos::new(0, 11, 0);
    let Some(BlockEntity::Chest(chest)) = blocks.get(cell) else {
      panic!("the placed box has no block entity");
    };
    assert_eq!(chest.clone().into_slots(), slots);
  }

  /// A right-click on the frame at (0, 10, 0) with `count` eyes in the
  /// main hand; returns the eyes left in hand and whether one went in.
  fn use_eye(count: u8, infinite: bool) -> (Option<u8>, bool) {
    let c = Content::get();
    let mut w = floor_world();
    let frame = BlockPos::new(0, 10, 0);
    let state = c.blocks.default_state(BlockKind::EndPortalFrame);
    w.set_block(frame, state, SetBlockFlags::RAW)
      .expect("the frame lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let eyes = ItemStack::of(ItemKind::EyeOfEnder, count, c);
    *inv.hand_mut(Hand::Main) = Some(eyes);
    let hit = BlockHit {
      pos: frame,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let went_in = frame_eye(hit, Hand::Main, &mut inv, &mut w, c, infinite);
    let left = inv.hand(Hand::Main).map(|s| s.count);
    (left, went_in)
  }

  #[test]
  fn r392_an_eye_fills_an_end_portal_frame_and_is_used_up() {
    let (left, went_in) = use_eye(2, false);
    assert!(went_in, "the eye goes into the empty frame");
    assert_eq!(left, Some(1), "one eye of two is used up");
  }

  #[test]
  fn r392_infinite_materials_keep_the_eye_in_hand() {
    let (left, went_in) = use_eye(2, true);
    assert!(went_in, "the eye goes into the empty frame");
    assert_eq!(left, Some(2), "the eye stays in hand");
  }

  #[test]
  fn r392_a_held_eye_on_a_stone_block_does_nothing() {
    let c = Content::get();
    let mut w = floor_world();
    let mut inv = PlayerInventory::new();
    let eyes = ItemStack::of(ItemKind::EyeOfEnder, 1, c);
    *inv.hand_mut(Hand::Main) = Some(eyes);
    let hit = BlockHit {
      pos: BlockPos::new(0, 10, 0),
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let went_in = frame_eye(hit, Hand::Main, &mut inv, &mut w, c, false);
    assert!(!went_in, "stone is not a frame");
    let left = inv.hand(Hand::Main).map(|s| s.count);
    assert_eq!(left, Some(1), "the eye is kept");
  }

  #[test]
  fn r423_honeycomb_waxes_a_copper_trapdoor_before_a_use_opens_it() {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 11, 0);
    let plain = BlockKind::CopperTrapdoor(CopperStage::Exposed);
    let state = c.blocks.default_state(plain);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the trapdoor lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let honeycomb = ItemStack::of(ItemKind::Honeycomb, 2, c);
    *inv.hand_mut(Hand::Main) = Some(honeycomb);
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.5, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    assert!(out.applied, "the honeycomb takes the use");
    let s = w.block(pos).expect("loaded");
    let waxed = BlockKind::WaxedCopperTrapdoor(CopperStage::Exposed);
    assert_eq!(c.blocks.kind_of(s), waxed, "waxed, at its stage");
    assert_eq!(c.blocks.value(s, PropertyKey::Open), Some(0), "not opened");
  }

  #[test]
  fn ccw_turns_north_into_west() {
    assert_eq!(ccw(Direction::North), Direction::West);
  }

  /// The use of an empty hand on the sign in `state`, placed at (0, 11, 0)
  /// on the stone floor, by a player whose feet are at `feet`. Returns the
  /// interaction and the block entity the sign cell holds afterwards.
  fn sign_use(
    state: BlockStateId,
    feet: Vec3,
  ) -> (Interaction, Option<BlockEntity>) {
    let mut w = floor_world();
    let pos = BlockPos::new(0, 11, 0);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the sign lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let body = Body::new(feet, BodyParams::player());
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let out =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    (out, blocks.get(pos).cloned())
  }

  #[test]
  fn r424_using_a_standing_sign_opens_its_edit_screen() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::WoodSign(WoodType::Oak));
    let feet = Vec3::new(0.5, 11.0, -4.5);
    let (out, entity) = sign_use(state, feet);
    assert!(out.applied, "a standing sign takes the use");
    let (pos, side) = out.sign.expect("a standing sign opens its screen");
    assert_eq!(pos, BlockPos::new(0, 11, 0));
    assert_eq!(side, SignSide::Front, "the player is in front (APPROX)");
    assert_eq!(entity, Some(BlockEntity::Sign(Box::default())));
  }

  #[test]
  fn r424_using_a_wall_sign_opens_its_edit_screen() {
    let c = Content::get();
    let kind = BlockKind::WoodWallSign(WoodType::Oak);
    let state = c.blocks.default_state(kind);
    let (out, entity) = sign_use(state, Vec3::new(0.5, 11.0, 5.5));
    assert!(out.applied, "a wall sign takes the use");
    assert!(out.sign.is_some(), "a wall sign opens its screen");
    assert!(matches!(entity, Some(BlockEntity::Sign(_))));
  }

  #[test]
  fn r424_using_a_wall_banner_does_not_open_a_sign_screen() {
    let c = Content::get();
    let kind = BlockKind::WallBanner(DyeColor::Red);
    let state = c.blocks.default_state(kind);
    let (out, entity) = sign_use(state, Vec3::new(0.5, 11.0, -4.5));
    assert!(out.sign.is_none(), "a banner is not a sign");
    assert!(entity.is_none(), "a banner keeps no sign text");
  }

  #[test]
  fn r424_the_side_is_the_one_the_player_stands_in_front_of() {
    let c = Content::get();
    let kind = BlockKind::WoodSign(WoodType::Oak);
    let base = c.blocks.default_state(kind);
    // Step 8 faces south, so a player to the north is at the back.
    let south = c.blocks.with_value(base, PropertyKey::Rotation, 8);
    let (out, _) = sign_use(south, Vec3::new(0.5, 11.0, -4.5));
    assert_eq!(out.sign.map(|s| s.1), Some(SignSide::Back));
    let (out, _) = sign_use(south, Vec3::new(0.5, 11.0, 5.5));
    assert_eq!(out.sign.map(|s| s.1), Some(SignSide::Front));
  }

  #[test]
  fn r424_opening_a_sign_keeps_its_existing_text() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::WoodSign(WoodType::Oak));
    let pos = BlockPos::new(3, 64, 3);
    let mut text = haiku_items::SignText::default();
    text.set_line(SignSide::Front, 0, "kept");
    let mut blocks = BlockEntities::new();
    blocks.insert(pos, BlockEntity::Sign(Box::new(text.clone())));
    let body = Body::new(Vec3::new(3.5, 64.0, 1.5), BodyParams::player());
    let mut out = Interaction::default();
    assert!(open_sign(c, state, pos, &body, &mut blocks, &mut out));
    assert_eq!(blocks.get(pos), Some(&BlockEntity::Sign(Box::new(text))));
    assert_eq!(out.sign.map(|s| s.0), Some(pos));
  }
  /// Uses `hand_item` (or an empty hand) on the block of `kind` at the
  /// cell (0, 10, 0) of the floor world, with the player sneaking or not.
  fn use_on(
    kind: BlockKind,
    hand_item: Option<ItemKind>,
    sneak: bool,
    hand: Hand,
  ) -> Interaction {
    let c = Content::get();
    let mut w = floor_world();
    let at = BlockPos::new(0, 10, 0);
    w.set_block(at, c.blocks.default_state(kind), SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(hand) = hand_item.map(|k| ItemStack::of(k, 1, c));
    let mut blocks = BlockEntities::new();
    let mut body =
      Body::new(Vec3::new(0.5, 11.0, 3.5), BodyParams::player());
    body.set_movement(false, sneak);
    let hit = BlockHit {
      pos: at,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    use_on_block(hit, hand, &mut inv, &mut ctx, &body, false, true)
  }

  #[test]
  fn r536_using_a_vault_tells_the_session_and_takes_the_use() {
    let out = use_on(BlockKind::Vault, None, false, Hand::Main);
    assert!(out.applied);
    let at = BlockPos::new(0, 10, 0);
    assert_eq!(out.events, vec![PlayerEvent::VaultUsed { pos: at }]);
  }

  #[test]
  fn r536_a_vault_is_used_by_the_main_hand_once_per_press() {
    let out = use_on(BlockKind::Vault, None, false, Hand::Off);
    assert!(!out.applied);
    assert!(out.events.is_empty());
  }

  #[test]
  fn r536_a_sneaking_player_places_a_block_against_a_vault() {
    let stone = Some(ItemKind::Block(BlockKind::Rock(RockKind::Stone)));
    let out = use_on(BlockKind::Vault, stone, true, Hand::Main);
    assert!(out.applied, "the stone is placed");
    assert!(matches!(out.events[0], PlayerEvent::BlockPlaced { .. }));
  }

  #[test]
  fn r536_an_eye_used_on_a_frame_goes_in_and_is_not_thrown() {
    let eye = Some(ItemKind::EyeOfEnder);
    let out = use_on(BlockKind::EndPortalFrame, eye, false, Hand::Main);
    assert!(out.applied, "the use is the frame's");
  }

  #[test]
  fn r536_an_eye_used_on_a_pedestal_is_set_and_is_not_thrown() {
    let eye = Some(ItemKind::EyeOfEnder);
    let out = use_on(BlockKind::Pedestal, eye, false, Hand::Main);
    assert!(out.applied, "the use is the pedestal's");
  }

  #[test]
  fn r536_an_eye_used_on_plain_stone_is_left_to_be_thrown() {
    let eye = Some(ItemKind::EyeOfEnder);
    let stone = BlockKind::Rock(RockKind::Stone);
    let out = use_on(stone, eye, false, Hand::Main);
    assert!(!out.applied, "no block takes the use");
    assert!(out.events.is_empty());
  }

  /// As `use_on`, through the placing that a held use button repeats
  /// (R562): `hand_item` in the main hand, on the block of `kind`.
  fn place_on(kind: BlockKind, hand_item: Option<ItemKind>) -> Interaction {
    let c = Content::get();
    let mut w = floor_world();
    let at = BlockPos::new(0, 10, 0);
    w.set_block(at, c.blocks.default_state(kind), SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(Hand::Main) = hand_item.map(|k| ItemStack::of(k, 1, c));
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(0.5, 11.0, 3.5), BodyParams::player());
    let hit = BlockHit {
      pos: at,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    place_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false)
  }

  #[test]
  fn r562_a_repeat_places_against_a_table_and_opens_nothing() {
    let stone = Some(ItemKind::Block(BlockKind::Rock(RockKind::Stone)));
    // A press opens the table and places nothing.
    let press = use_on(BlockKind::CraftingTable, stone, false, Hand::Main);
    assert!(press.applied, "the press is the table's");
    assert!(press.menu.is_some(), "the press opens the table");
    assert!(press.events.is_empty(), "the press placed a block");
    // A repeat sets the stone on the table and opens nothing.
    let out = place_on(BlockKind::CraftingTable, stone);
    assert!(out.applied, "the repeat places the stone");
    assert!(out.menu.is_none(), "the repeat opened the table");
    assert!(matches!(out.events[0], PlayerEvent::BlockPlaced { .. }));
  }

  #[test]
  fn r562_a_repeat_uses_no_item_that_is_not_a_block() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let items = [
      ItemKind::FlintAndSteel,
      ItemKind::WaterBucket,
      ItemKind::Bucket,
      ItemKind::EyeOfEnder,
    ];
    for item in items {
      let out = place_on(stone, Some(item));
      assert!(!out.applied, "{item:?} was used on a repeat");
      assert!(out.events.is_empty(), "{item:?} made an event");
    }
    let empty = place_on(stone, None);
    assert!(!empty.applied, "an empty hand placed a block");
  }
}
