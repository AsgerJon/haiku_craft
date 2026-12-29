//! Block use and building rules (Spec 9.16, 6.2.5, 9.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BannerArms, BedPart, BlockKind, BlockStateId, ChestType, Content,
  CookingStation, DamageSource, DamageType, FluidKind, ItemKind, ItemUse,
  MobKind, PropertyKey, ToolKind,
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
use crate::ritual::{eyes_beside, ritual_near, start_ritual_after_set};
use crate::sign_work::SignWork;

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

/// Message shown at the use of a bed on warded ground. APPROX (R602, and
/// R616 for the words): the text and the rule are our own. The only such bed
/// stands at the harbour of the End, and he who comes there is awake.
const WARDED_BED_TEXT: &str =
  "It is made, and it is cold. You sleep in this one elsewhere.";

/// What the great wings on the wall of an End ship say on a use (the End
/// ship design, 18; R601).
const WINGS_TEXT: &str = "They are carved. They were never meant to fly.";

/// What a wing gate that sleeps says on a use. APPROX (R632): the text is
/// our own. It tells him that a hand is not what it waits for.
const GATE_TEXT: &str = "It has no handle. It is waiting for a light.";

/// What the Helm says to a player who has the ship's book (the End ship
/// design, 18; R601).
const HELM_TEXT_WITH_BOOK: &str =
  "It gives a hand's breadth and comes back. Not yet.";

/// What the Helm says to a player without the ship's book (the End ship
/// design, 18; R601).
const HELM_TEXT_WITHOUT_BOOK: &str = "The wheel does not know you.";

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
  /// The arms of a banner with layers just placed, for `use_on_block` to
  /// keep at the placed cell in the same way (R652).
  pub placed_arms: Option<BannerArms>,
  /// The sign whose edit screen opens, with the side the player stands in
  /// front of (R424).
  pub sign: Option<(BlockPos, SignSide)>,
  /// The respawn point the use set, for the player to keep (R539).
  pub respawn: Option<RespawnPoint>,
  /// Whether the held item may change no block, since the player may not
  /// build (Spec 9.10; R572) or the ground is warded (R602). It is set
  /// before the rules run.
  pub held_barred: bool,
  /// Whether the use falls on warded ground, where a spawn egg is barred
  /// too (R602).
  pub warded: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Applies the block rules to a use on `hit` with the item in `hand`.
///
/// Honeycomb waxes a copper door or trapdoor first (R423). Levers, buttons,
/// doors, trapdoors, fence gates (R625), repeaters, comparators, and the
/// daylight detector act next (R301, R304, R306), and then a bell rings
/// (L2173; R576). Beds, containers, and the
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
/// doors, the fence gates (R625), the screens, the beds and the signs, and
/// also the frame, the pedestal and the anchor that take an item, as a
/// chest does. The spec says only that Adventure cannot build (L4176,
/// L4535). The loom, the helm, the wings on the wall and the lecterns of an
/// End ship are among them, so no ward bars their use (R601).
///
/// A player who sneaks with a block in a hand sets that block against the
/// one in view, which then takes no use itself: no screen opens, no switch
/// moves and no text is told (the owner, R681; `sets_block_instead`).
///
/// On warded ground nobody builds, whatever the mode, and no creature
/// comes out of an egg (R602). Ink, a dye and wax on a sign count as
/// building (R668, R686).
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
  let seat = seat_of(ctx.world, hit, inv, hand);
  let warded = on_warded_ground(ctx.world, hit);
  let may_build = may_build && !warded;
  let gives_way = may_build && sets_block_instead(c, inv, body);
  let mut out = Interaction {
    held_barred: !may_build,
    warded,
    ..Interaction::default()
  };
  // Honeycomb waxes a copper door or trapdoor before a use opens it (R423).
  // Then a lever or button takes the use first (Spec 5.7.2, R301), then a
  // fence gate, whose leaves swing away from the player (R625), a repeater
  // or comparator (R304), the daylight detector (R306), and a bell (R576).
  out.applied = (may_build
    && wax_copper_switch(c, state, hit, hand, inv, ctx.world, infinite))
    || (!gives_way && takes_use(c, state, hit.pos, inv, ctx, body, &mut out))
    || (!gives_way
      && use_lectern(
        c,
        state,
        hit.pos,
        hand,
        inv,
        ctx.block_entities,
        &mut out,
      ))
    || (may_build
      && treat_sign(
        c,
        (hit.pos, state),
        (hand, infinite),
        inv,
        body,
        ctx.block_entities,
        &mut out.events,
      ))
    || (!gives_way
      && open_sign(c, state, hit.pos, body, ctx.block_entities, &mut out))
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
    || held_rule(seat, hand, inv, ctx, body, infinite, &mut out);
  keep_placed_contents(seat, ctx.block_entities, &mut out);
  out
}

/// Whether the player sets a block instead of using the one in view: he
/// sneaks, and a hand of his holds an item that places a block (the owner,
/// R681). It is asked of both hands, so that the empty main hand of one with
/// a block in the off hand opens nothing before the off hand has its turn.
fn sets_block_instead(
  c: &Content,
  inv: &PlayerInventory,
  body: &Body,
) -> bool {
  let places = |hand: Hand| {
    inv
      .hand(hand)
      .is_some_and(|stack| stack.def(c).use_kind == ItemUse::Place)
  };
  body.is_sneaking() && (places(Hand::Main) || places(Hand::Off))
}

/// The use of a block that asks for no item: a switch, a door, a gate, a
/// diode, a detector, a bell, the screen of a container or a table, a bed,
/// the helm of an End ship, and the gate before a challenge room, in this
/// order. Returns whether the block in `state` at `pos` took the use.
fn takes_use(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  inv: &PlayerInventory,
  ctx: &mut PlayerTickContext<'_>,
  body: &Body,
  out: &mut Interaction,
) -> bool {
  ctx.world.use_switch(pos)
    || ctx.world.use_fence_gate(pos, body.pos)
    || ctx.world.use_diode(pos)
    || ctx.world.use_daylight_detector(pos)
    || ctx.world.ring_bell(pos)
    || open_block(
      c,
      ctx.world,
      state,
      pos,
      ctx.block_entities,
      ctx.enchant_seed,
      out,
    )
    || use_helm(c, state, inv, out)
    || touch_tally(c, state, pos, inv, out)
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
///
/// Nothing is placed on warded ground (R602).
pub(crate) fn place_on_block(
  hit: BlockHit,
  hand: Hand,
  inv: &mut PlayerInventory,
  ctx: &mut PlayerTickContext<'_>,
  body: &Body,
  infinite: bool,
) -> Interaction {
  let c = ctx.world.content();
  let seat = seat_of(ctx.world, hit, inv, hand);
  let warded = on_warded_ground(ctx.world, hit);
  let mut out = Interaction {
    held_barred: warded,
    warded,
    ..Interaction::default()
  };
  let places = inv
    .hand(hand)
    .is_some_and(|stack| stack.def(c).use_kind == ItemUse::Place);
  out.applied =
    places && held_rule(seat, hand, inv, ctx, body, infinite, &mut out);
  keep_placed_contents(seat, ctx.block_entities, &mut out);
  out
}

/// The hit that a block in `hand` is set against. A sculk vein gives way to
/// a block (R680), and it is only a sixteenth thick, so a click on one is a
/// click on what lies behind it. Set against the vein itself, the block
/// would hang one cell over the floor that a sculk catalyst has overgrown.
/// Any other block, and any item that places none, keeps `hit` as it is.
fn seat_of(
  world: &World,
  hit: BlockHit,
  inv: &PlayerInventory,
  hand: Hand,
) -> BlockHit {
  let c = world.content();
  let clicked = c.blocks.kind_of(state_at(world, hit.pos));
  let places = inv
    .hand(hand)
    .is_some_and(|stack| stack.def(c).use_kind == ItemUse::Place);
  if clicked != BlockKind::SculkVein || !places {
    return hit;
  }
  BlockHit {
    pos: hit.pos.offset(hit.face.opposite()),
    ..hit
  }
}

/// Whether the cell that was hit, or the one before the hit face, is
/// warded (R602).
fn on_warded_ground(world: &World, hit: BlockHit) -> bool {
  world.is_warded(hit.pos) || world.is_warded(hit.pos.offset(hit.face))
}

/// Keeps the slots of a shulker box just placed against `hit` as the
/// box's block entity at the placed cell (R247), and the arms of a banner
/// with layers as the banner's (R652).
fn keep_placed_contents(
  hit: BlockHit,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if let Some(slots) = out.placed_contents.take() {
    let chest = Container::from_slots(slots);
    blocks.insert(hit.pos.offset(hit.face), BlockEntity::Chest(chest));
  }
  if let Some(arms) = out.placed_arms.take() {
    let at = hit.pos.offset(hit.face);
    // A banner that fell in this very tick still has its entry, which the
    // session takes out when the tick ends.
    blocks.remove(at);
    blocks.insert(at, BlockEntity::Banner(arms));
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
/// bookshelves around it counted (Spec 7.9.1, R334). A container whose lid
/// a block keeps shut takes the use and opens no screen (R682); the session
/// looks for a boat in the way of a lid, since none is known here.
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
    // R682: something is in the way of the lid. The use is spent.
    kind
      if (kind.is_chest() || kind.is_shulker_box())
        && world.container_is_held_shut(pos) => {}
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
    // R601: a Wing Loom opens its fruit and its wings.
    BlockKind::WingLoom => {
      loom_screen(pos, blocks, out);
    }
    // R601: the wings on the wall are no item, and they say so.
    BlockKind::WingMount => {
      out.events.push(PlayerEvent::Message(WINGS_TEXT.to_string()));
    }
    // R632: no hand opens a wing gate. An awake one opens by itself, so only
    // one that sleeps says so.
    BlockKind::WingGate
      if c.blocks.value(state, PropertyKey::Lit) == Some(0) =>
    {
      out.events.push(PlayerEvent::Message(GATE_TEXT.to_string()));
    }
    BlockKind::CraftingTable => {
      out.menu = Some(Menu::crafting_table());
    }
    BlockKind::Stonecutter => {
      out.menu = Some(Menu::stonecutter());
    }
    // R652: a Loom opens the screen that weaves patterns (L5529).
    BlockKind::Loom => {
      out.menu = Some(Menu::loom());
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
      if world.dimension.dream {
        // R616: in the dream every bed is one to lie down in, the warded
        // one of the house too, and none explodes. What comes of it is
        // the session's.
        let bed = bed_head(c, state, pos);
        out.events.push(PlayerEvent::SleepRequested { bed });
      } else if world.is_warded(pos) {
        // R602: it neither explodes nor sets a respawn point.
        let text = WARDED_BED_TEXT.to_string();
        out.events.push(PlayerEvent::Message(text));
      } else if world.dimension == DimensionType::OVERWORLD {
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
/// that are not signs, so a banner or any other block takes no edit. A sign
/// that is locked with wax takes the use and opens nothing (R686).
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
  let Some(BlockEntity::Sign(text)) = sign_text(c, state, pos, blocks)
  else {
    panic!("the sign at {pos:?} holds sign text (R424)");
  };
  if text.is_waxed() {
    let work = SignWork::Refused;
    out.events.push(PlayerEvent::SignTreated { pos, work });
  } else {
    out.sign = Some((pos, sign_side(c, state, pos, body.pos)));
  }
  true
}

/// What the sign of `state` at `pos` keeps. One without an entry gets an
/// empty one (R424).
fn sign_text<'a>(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  blocks: &'a mut BlockEntities,
) -> Option<&'a mut BlockEntity> {
  if blocks.get(pos).is_none() {
    let kind = c.blocks.kind_of(state);
    let entity =
      BlockEntity::empty_for(kind).expect("a sign keeps its text");
    blocks.insert(pos, entity);
  }
  blocks.get_mut(pos)
}

/// The use of ink, a dye or honeycomb on the sign at `pos` (L1667, L5728;
/// the owner, R668, R686): a Glow Ink Sac makes the text of the side before
/// the player glow, an Ink Sac takes the glow away, and a dye gives it its
/// colour. Honeycomb locks the whole sign for good. One of the item is used
/// up, unless `held_by`, the hand and the infinite materials ability (Spec
/// 9.10), keeps it.
///
/// Such an item comes before the writing (the owner: "changing the sign
/// takes precedence"): the sign never opens for it. So an empty side is
/// changed as well, and what is written on it later has the colour. Where
/// nothing is left to change, nothing happens and the item is kept. Returns
/// false when the block is no sign or the hand holds no such item. What was
/// done goes to `events`, for the sound (R692).
fn treat_sign(
  c: &Content,
  (pos, state): (BlockPos, BlockStateId),
  held_by: (Hand, bool),
  inv: &mut PlayerInventory,
  body: &Body,
  blocks: &mut BlockEntities,
  events: &mut Vec<PlayerEvent>,
) -> bool {
  if !c.blocks.kind_of(state).is_sign() {
    return false;
  }
  let (hand, infinite) = held_by;
  let Some(kind) = inv.hand(hand).map(|stack| stack.def(c).kind) else {
    return false;
  };
  let treats = matches!(
    kind,
    ItemKind::GlowInkSac
      | ItemKind::InkSac
      | ItemKind::Dye(_)
      | ItemKind::Honeycomb
  );
  if !treats {
    return false;
  }
  let side = sign_side(c, state, pos, body.pos);
  let Some(BlockEntity::Sign(text)) = sign_text(c, state, pos, blocks)
  else {
    panic!("the sign at {pos:?} holds sign text (R424)");
  };
  let (changed, work) = if text.is_waxed() {
    (false, SignWork::Refused)
  } else {
    match kind {
      ItemKind::GlowInkSac => (text.set_glow(side, true), SignWork::Inked),
      ItemKind::InkSac => (text.set_glow(side, false), SignWork::Inked),
      ItemKind::Dye(dye) => (text.set_dye(side, dye), SignWork::Dyed),
      _ => (text.wax(), SignWork::Waxed),
    }
  };
  if changed && !infinite {
    consume_held(inv, hand);
  }
  if changed || work == SignWork::Refused {
    events.push(PlayerEvent::SignTreated { pos, work });
  }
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
/// the ritual starts when the figure is complete. An item that is set or
/// taken is told in an event, for its sound (R610). A pedestal does not know
/// the Super Ender Pearl, which cannot leave the player: it is thrown there
/// as at any other block (R693).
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
  if inv.hand(hand).is_some_and(|s| s.is_super_pearl(c)) {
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
      out.events.push(PlayerEvent::PedestalTaken { pos });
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
      let eyes = eye.then(|| eyes_beside(world, blocks, pos));
      out.events.push(PlayerEvent::PedestalSet { pos, eyes });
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

/// Opens the screen of the Wing Loom at `pos`, adding an empty loom entity
/// when the block has none (R601).
fn loom_screen(
  pos: BlockPos,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) {
  if blocks.get(pos).is_none() {
    let entity = BlockEntity::empty_for(BlockKind::WingLoom)
      .expect("a wing loom keeps its slots");
    blocks.insert(pos, entity);
  }
  out.menu = Some(Menu::wing_loom(pos));
}

/// The use of the Helm of an End ship, which cannot be steered yet: one
/// line of text, by whether the ship's book is in the inventory (the End
/// ship design, 18; R601). Returns false for any other block.
fn use_helm(
  c: &Content,
  state: BlockStateId,
  inv: &PlayerInventory,
  out: &mut Interaction,
) -> bool {
  if c.blocks.kind_of(state) != BlockKind::Helm {
    return false;
  }
  let has_book = inv.count(c.items.id(ItemKind::ShipBook)) > 0;
  let text = if has_book {
    HELM_TEXT_WITH_BOOK
  } else {
    HELM_TEXT_WITHOUT_BOOK
  };
  out.events.push(PlayerEvent::Message(text.to_string()));
  true
}

/// The use of a gate before a challenge room that is shut (R695): the event
/// `TallyTouched` goes to the session, which knows whether the gate is
/// barred. Returns false for any other block and for a gate that is open.
///
/// Only two empty hands touch it. With something in either one the gate
/// takes nothing, so that a shield is raised, a bow is drawn and food is
/// eaten while he looks at it. The main hand is asked first and takes the
/// press then, so one press is one event.
fn touch_tally(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  inv: &PlayerInventory,
  out: &mut Interaction,
) -> bool {
  let is_shut = c.blocks.kind_of(state) == BlockKind::TallyGate
    && c.blocks.value(state, PropertyKey::Open) == Some(0);
  let holds = [Hand::Main, Hand::Off]
    .into_iter()
    .any(|hand| inv.hand(hand).is_some());
  if !is_shut || holds {
    return false;
  }
  out.events.push(PlayerEvent::TallyTouched { pos });
  true
}

/// The use of a hand on the lectern at `pos` (the End ship design, 7.6 and
/// 17.3; R601). A book on it opens to be read, whatever the hand holds. A
/// bare one that is not fixed takes the ship's book out of the hand.
///
/// Returns false for any other block, for a bare lectern that takes
/// nothing, and for a lectern with no entity, which is one that a player
/// or a villager set down: it behaves as before.
fn use_lectern(
  c: &Content,
  state: BlockStateId,
  pos: BlockPos,
  hand: Hand,
  inv: &mut PlayerInventory,
  blocks: &mut BlockEntities,
  out: &mut Interaction,
) -> bool {
  if c.blocks.kind_of(state) != BlockKind::Lectern {
    return false;
  }
  let Some(BlockEntity::Lectern(lectern)) = blocks.get_mut(pos) else {
    return false;
  };
  if let Some(book) = lectern.book {
    let lectern = Some(pos);
    out.events.push(PlayerEvent::BookOpened { book, lectern });
    return true;
  }
  if !lectern.lay(inv.hand_mut(hand), c) {
    return false;
  }
  out.events.push(PlayerEvent::BookLaid { lectern: pos });
  true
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
  // which a player who may not build keeps (L4176; R572, APPROX), but not
  // on warded ground (R602).
  let egg = matches!(rule, ItemUse::SpawnEgg(_)) && !out.warded;
  if out.held_barred && !egg {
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
      let arms = inv.hand(hand).and_then(|s| s.arms);
      let placed = place_against(world, hit, block, body);
      if let Some(state) = placed {
        out.placed_contents = contents;
        out.placed_arms = arms;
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
  use haiku_content::{
    CopperStage, DyeColor, RockKind, ToolMaterial, WoodType,
  };
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::{BookId, Lectern, MenuKind};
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
  fn r625_a_use_on_a_gate_opens_it_away_from_the_player() {
    let c = Content::get();
    let mut w = floor_world();
    let at = BlockPos::new(0, 10, 0);
    let gate = BlockKind::FenceGate(WoodType::Oak);
    let shut = c.blocks.default_state(gate);
    w.set_block(at, shut, SetBlockFlags::RAW).expect("loaded");
    let mut inv = PlayerInventory::new();
    let item = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(item, 1, c));
    let mut blocks = BlockEntities::new();
    // The gate faces north, where the player stands.
    let feet = Vec3::new(0.5, 10.0, -1.5);
    let body = Body::new(feet, BodyParams::player());
    let hit = BlockHit {
      pos: at,
      face: Direction::North,
      point: Vec3::new(0.5, 10.5, 0.375),
    };
    let mut rng = Rng::new(0);
    // A player who may not build opens and shuts it too (R572).
    for (may_build, open) in [(true, 1), (false, 0)] {
      let mut ctx = PlayerTickContext {
        world: &mut w,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      let main = Hand::Main;
      let out =
        use_on_block(hit, main, &mut inv, &mut ctx, &body, false, may_build);
      assert!(out.applied, "the gate takes the use");
      assert!(out.events.is_empty(), "no block was placed");
      let s = state_at(&w, at);
      assert_eq!(value(c, s, PropertyKey::Open), open);
      assert_eq!(facing_of(c, s), Direction::South, "turned round");
    }
    let held = inv.hand(Hand::Main).expect("the stone is still held");
    assert_eq!(held.count, 1);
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

  /// The cell of the block that `r601_use` uses.
  const R601_AT: BlockPos = BlockPos::new(0, 10, 0);

  /// What a use of `hand` on a block of `kind` does (R601). Without
  /// `may_build` the held item is barred, as it is on warded ground.
  fn r601_use(
    kind: BlockKind,
    hand: Hand,
    inv: &mut PlayerInventory,
    blocks: &mut BlockEntities,
    may_build: bool,
  ) -> Interaction {
    let mut w = floor_world();
    let state = Content::get().blocks.default_state(kind);
    w.set_block(R601_AT, state, SetBlockFlags::RAW)
      .expect("the block lies in a loaded chunk");
    let body = Body::new(Vec3::new(5.5, 11.0, 5.5), BodyParams::player());
    let hit = BlockHit {
      pos: R601_AT,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    use_on_block(hit, hand, inv, &mut ctx, &body, false, may_build)
  }

  /// One item of `kind` as a stack (R601).
  fn r601_one(kind: ItemKind) -> ItemStack {
    ItemStack::of(kind, 1, Content::get())
  }

  /// The block entities of a world whose only one is `stand` (R601).
  fn r601_stand(stand: Lectern) -> BlockEntities {
    let mut blocks = BlockEntities::new();
    blocks.insert(R601_AT, BlockEntity::Lectern(stand));
    blocks
  }

  #[test]
  fn r601_a_loom_opens_its_screen_also_where_nobody_builds() {
    let fruit = ItemKind::Food(haiku_content::FoodKind::ChorusFruit);
    for may_build in [true, false] {
      let mut inv = PlayerInventory::new();
      *inv.hand_mut(Hand::Main) = Some(r601_one(fruit));
      let mut blocks = BlockEntities::new();
      let loom = BlockKind::WingLoom;
      for _ in 0..2 {
        // The second use finds the entity that the first one made.
        let out =
          r601_use(loom, Hand::Main, &mut inv, &mut blocks, may_build);
        assert!(out.applied && out.events.is_empty());
        let menu = out.menu.expect("the loom's screen opens");
        assert_eq!(menu.kind, MenuKind::WingLoom);
        assert_eq!(menu.targets, vec![R601_AT]);
        let made = BlockEntity::empty_for(loom);
        assert_eq!(blocks.get(R601_AT), made.as_ref());
      }
      assert_eq!(inv.hand(Hand::Main), Some(&r601_one(fruit)));
    }
  }

  #[test]
  fn r601_the_helm_and_the_wings_on_the_wall_say_one_line() {
    let line = |kind: BlockKind, inv: &mut PlayerInventory| {
      let mut blocks = BlockEntities::new();
      let out = r601_use(kind, Hand::Main, inv, &mut blocks, false);
      assert!(out.applied && out.menu.is_none());
      out.events
    };
    let says = |text: &str| vec![PlayerEvent::Message(text.to_string())];
    let mut inv = PlayerInventory::new();
    assert_eq!(
      line(BlockKind::WingMount, &mut inv),
      says("They are carved. They were never meant to fly.")
    );
    assert_eq!(
      line(BlockKind::Helm, &mut inv),
      says("The wheel does not know you.")
    );
    *inv.slot_mut(20) = Some(r601_one(ItemKind::ShipBook));
    assert_eq!(
      line(BlockKind::Helm, &mut inv),
      says("It gives a hand's breadth and comes back. Not yet.")
    );
  }

  #[test]
  fn r632_a_hand_does_not_open_a_wing_gate_and_is_told_so() {
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let gate = BlockKind::WingGate;
    let out = r601_use(gate, Hand::Main, &mut inv, &mut blocks, false);
    assert!(out.applied && out.menu.is_none());
    let line = "It has no handle. It is waiting for a light.";
    assert_eq!(out.events, [PlayerEvent::Message(line.to_string())]);
  }

  #[test]
  fn r695_two_empty_hands_touch_a_shut_tally_gate_and_open_nothing() {
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let gate = BlockKind::TallyGate;
    for may_build in [true, false] {
      let out = r601_use(gate, Hand::Main, &mut inv, &mut blocks, may_build);
      assert!(out.applied && out.menu.is_none());
      let touched = PlayerEvent::TallyTouched { pos: R601_AT };
      assert_eq!(out.events, [touched]);
    }
    let c = Content::get();
    let shut = c.blocks.default_state(gate);
    let open = c.blocks.with_value(shut, PropertyKey::Open, 1);
    let mut out = Interaction::default();
    assert!(!touch_tally(c, open, R601_AT, &inv, &mut out));
    assert!(out.events.is_empty(), "nobody touches an open one");
  }

  #[test]
  fn r695_an_item_in_either_hand_does_its_work_before_a_tally_gate() {
    let gate = BlockKind::TallyGate;
    for item in [ItemKind::Shield, ItemKind::Bow, ItemKind::ShipBook] {
      for holds in [Hand::Main, Hand::Off] {
        let mut inv = PlayerInventory::new();
        *inv.hand_mut(holds) = Some(r601_one(item));
        for hand in [Hand::Main, Hand::Off] {
          let mut blocks = BlockEntities::new();
          let out = r601_use(gate, hand, &mut inv, &mut blocks, false);
          assert!(!out.applied, "{item:?}: {hand:?} goes on to the item");
          assert!(out.events.is_empty(), "{item:?}, {hand:?}");
        }
        assert_eq!(inv.hand(holds), Some(&r601_one(item)));
      }
    }
  }

  #[test]
  fn r601_a_lectern_without_an_entity_behaves_as_before() {
    let mut inv = PlayerInventory::new();
    let mut blocks = BlockEntities::new();
    let lectern = BlockKind::Lectern;
    *inv.hand_mut(Hand::Main) = Some(r601_one(ItemKind::ShipBook));
    let out = r601_use(lectern, Hand::Main, &mut inv, &mut blocks, true);
    assert!(!out.applied && out.events.is_empty() && out.menu.is_none());
    assert!(inv.hand(Hand::Main).is_some(), "the book stays in the hand");
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    *inv.hand_mut(Hand::Main) = Some(r601_one(stone));
    let out = r601_use(lectern, Hand::Main, &mut inv, &mut blocks, true);
    assert!(out.applied, "a block is set against it");
    assert!(inv.hand(Hand::Main).is_none());
    assert!(blocks.get(R601_AT).is_none(), "it gets no entity");
  }

  #[test]
  fn r601_a_book_on_a_stand_opens_whatever_the_hand_holds() {
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let hands = [None, Some(stone), Some(ItemKind::ShipBook)];
    for (book, fixed) in [
      (BookId::HarbourLight, true),
      (BookId::WarmWater, true),
      (BookId::ToSteerHer, false),
    ] {
      let stand = Lectern {
        book: Some(book),
        fixed,
      };
      for held in hands {
        let mut inv = PlayerInventory::new();
        *inv.hand_mut(Hand::Main) = held.map(r601_one);
        let before = inv.clone();
        let mut blocks = r601_stand(stand);
        let out = r601_use(
          BlockKind::Lectern,
          Hand::Main,
          &mut inv,
          &mut blocks,
          false,
        );
        let opened = PlayerEvent::BookOpened {
          book,
          lectern: Some(R601_AT),
        };
        assert!(out.applied, "{book:?} with {held:?}");
        assert_eq!(out.events, vec![opened], "one event a use");
        assert_eq!(inv, before, "nothing changes hands");
        let kept = blocks.get(R601_AT);
        assert_eq!(kept, Some(&BlockEntity::Lectern(stand)));
      }
    }
  }

  #[test]
  fn r601_the_bare_stand_takes_the_ships_book_out_of_either_hand() {
    for hand in [Hand::Main, Hand::Off] {
      let mut inv = PlayerInventory::new();
      *inv.hand_mut(hand) = Some(r601_one(ItemKind::ShipBook));
      let mut blocks = r601_stand(Lectern::default());
      let lectern = BlockKind::Lectern;
      let out = r601_use(lectern, hand, &mut inv, &mut blocks, false);
      assert!(out.applied, "{hand:?}");
      let laid = PlayerEvent::BookLaid { lectern: R601_AT };
      assert_eq!(out.events, vec![laid]);
      assert!(inv.hand(hand).is_none(), "it left the hand");
      let full = Lectern {
        book: Some(BookId::ToSteerHer),
        fixed: false,
      };
      let kept = blocks.get(R601_AT);
      assert_eq!(kept, Some(&BlockEntity::Lectern(full)));
    }
  }

  #[test]
  fn r601_the_bare_stand_leaves_every_other_item_in_the_hand() {
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    for held in [None, Some(stone), Some(ItemKind::Book)] {
      let mut inv = PlayerInventory::new();
      *inv.hand_mut(Hand::Main) = held.map(r601_one);
      let before = inv.clone();
      let mut blocks = r601_stand(Lectern::default());
      let lectern = BlockKind::Lectern;
      let out =
        r601_use(lectern, Hand::Main, &mut inv, &mut blocks, false);
      assert!(!out.applied && out.events.is_empty(), "{held:?}");
      assert_eq!(inv, before, "{held:?}");
      let bare = BlockEntity::Lectern(Lectern::default());
      assert_eq!(blocks.get(R601_AT), Some(&bare));
    }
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
  fn r652_a_use_on_a_loom_opens_its_screen() {
    let c = Content::get();
    let w = floor_world();
    let state = c.blocks.default_state(BlockKind::Loom);
    let mut blocks = BlockEntities::new();
    let mut out = Interaction::default();
    let pos = BlockPos::new(0, 10, 0);
    assert!(open_block(c, &w, state, pos, &mut blocks, 0, &mut out));
    let menu = out.menu.expect("a loom opens a menu");
    assert_eq!(menu.kind, MenuKind::Loom);
    assert!(blocks.get(pos).is_none(), "it keeps nothing in its block");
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

  #[test]
  fn r652_a_banner_is_placed_with_its_layers() {
    use haiku_content::{BannerLayer, BannerPattern};
    let c = Content::get();
    let red = BlockKind::Banner(DyeColor::Red);
    let plain = ItemStack::of(ItemKind::Block(red), 2, c);
    let arms = BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Chevron,
      dye: DyeColor::White,
    });
    let cell = BlockPos::new(0, 11, 0);
    let shown = plain.clone().with_arms(arms, c);
    for (item, want) in
      [(plain, None), (shown, Some(&BlockEntity::Banner(arms)))]
    {
      let mut w = floor_world();
      let mut inv = PlayerInventory::new();
      *inv.hand_mut(Hand::Main) = Some(item);
      let mut blocks = BlockEntities::new();
      assert!(place_box(&mut inv, &mut blocks, &mut w, false));
      let state = w.block(cell).expect("a loaded cell");
      assert_eq!(c.blocks.kind_of(state), red);
      assert_eq!(blocks.get(cell), want, "a plain one has no entity");
      let left = inv.hand(Hand::Main).map(|s| s.count);
      assert_eq!(left, Some(1));
    }
  }

  #[test]
  fn r652_a_banner_that_stands_where_one_just_fell_takes_its_place() {
    use haiku_content::{BannerLayer, BannerPattern};
    let c = Content::get();
    let layer = |pattern| BannerLayer {
      pattern,
      dye: DyeColor::White,
    };
    let field = BannerArms::plain(DyeColor::Red);
    let new = field.with_layer(layer(BannerPattern::Chevron));
    let old = field.with_layer(layer(BannerPattern::Cross));
    let cell = BlockPos::new(0, 11, 0);
    let mut blocks = BlockEntities::new();
    blocks.insert(cell, BlockEntity::Banner(old));
    let kind = ItemKind::Block(BlockKind::Banner(DyeColor::Red));
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 1, c).with_arms(new, c));
    let mut w = floor_world();
    assert!(place_box(&mut inv, &mut blocks, &mut w, false));
    assert_eq!(blocks.get(cell), Some(&BlockEntity::Banner(new)));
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

  /// The use of two sacs of `ink` on the standing sign `text`, which faces
  /// north, by a player who stands `dz` south of it. Returns whether the
  /// edit screen opened, the text afterwards and the sacs that are left.
  fn ink_use(
    ink: ItemKind,
    text: &haiku_items::SignText,
    dz: f64,
    (infinite, may_build): (bool, bool),
  ) -> (bool, haiku_items::SignText, u8) {
    let c = Content::get();
    let mut w = floor_world();
    let pos = BlockPos::new(0, 11, 0);
    let state = c.blocks.default_state(BlockKind::WoodSign(WoodType::Oak));
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the sign lies in a loaded chunk");
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(ink, 2, c));
    let mut blocks = BlockEntities::new();
    blocks.insert(pos, BlockEntity::Sign(Box::new(text.clone())));
    let feet = Vec3::new(0.5, 11.0, 0.5 + dz);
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
    let (main, build) = (Hand::Main, may_build);
    let out =
      use_on_block(hit, main, &mut inv, &mut ctx, &body, infinite, build);
    assert!(out.applied, "the sign takes the use either way");
    let Some(BlockEntity::Sign(after)) = blocks.get(pos) else {
      panic!("the sign keeps its text");
    };
    let left = inv.hand(main).map_or(0, |s| s.count);
    (out.sign.is_some(), (**after).clone(), left)
  }

  #[test]
  fn r668_glow_ink_makes_the_side_before_him_glow_and_ink_undoes_it() {
    let mut text = haiku_items::SignText::default();
    text.set_line(SignSide::Front, 0, "front");
    text.set_line(SignSide::Back, 0, "back");
    let survival = (false, true);
    for (dz, side) in [(-3.0, SignSide::Front), (3.0, SignSide::Back)] {
      let glow = ItemKind::GlowInkSac;
      let (opened, lit, left) = ink_use(glow, &text, dz, survival);
      assert!(!opened, "the ink takes the use");
      assert_eq!(left, 1, "one sac is used up");
      let mut want = text.clone();
      want.set_glow(side, true);
      assert_eq!(lit, want, "the lines and the other side stay");
      let (opened, dark, left) =
        ink_use(ItemKind::InkSac, &lit, dz, survival);
      assert!(!opened && left == 1);
      assert_eq!(dark, text);
      // Nothing to do: the sac is kept, and the sign stays shut (the owner:
      // "changing the sign takes precedence").
      assert_eq!(ink_use(glow, &lit, dz, survival), (false, lit, 2));
    }
  }

  #[test]
  fn r668_ink_needs_the_right_to_build_and_no_text() {
    let mut text = haiku_items::SignText::default();
    let glow = ItemKind::GlowInkSac;
    let (opened, empty, left) = ink_use(glow, &text, -3.0, (false, true));
    assert!(!opened && left == 1 && empty.glows(SignSide::Front));
    text.set_line(SignSide::Front, 0, "front");
    let adventure = ink_use(glow, &text, -3.0, (false, false));
    assert_eq!(adventure, (true, text.clone(), 2));
    let (opened, lit, left) = ink_use(glow, &text, -3.0, (true, true));
    assert!(!opened && lit.glows(SignSide::Front));
    assert_eq!(left, 2, "Creative keeps the sac");
  }

  #[test]
  fn r686_a_dye_colours_the_side_before_him_and_wax_locks_the_sign() {
    let mut text = haiku_items::SignText::default();
    let survival = (false, true);
    let cyan = ItemKind::Dye(DyeColor::Cyan);
    let (opened, empty, left) = ink_use(cyan, &text, -3.0, survival);
    assert!(!opened && left == 1, "an empty side is dyed as well");
    assert_eq!(empty.dye(SignSide::Front), DyeColor::Cyan);
    text.set_line(SignSide::Front, 0, "front");
    text.set_line(SignSide::Back, 0, "back");
    for (dz, side) in [(-3.0, SignSide::Front), (3.0, SignSide::Back)] {
      let (opened, dyed, left) = ink_use(cyan, &text, dz, survival);
      assert!(!opened && left == 1, "the dye takes the use");
      let mut want = text.clone();
      want.set_dye(side, DyeColor::Cyan);
      assert_eq!(dyed, want, "the lines and the other side stay");
      // It is cyan already: the dye is kept, and the sign stays shut.
      assert_eq!(ink_use(cyan, &dyed, dz, survival), (false, dyed, 2));
    }
    let comb = ItemKind::Honeycomb;
    let (opened, waxed, left) = ink_use(comb, &text, -3.0, survival);
    assert!(!opened && left == 1 && waxed.is_waxed());
    // Nothing changes it any more, and it does not open.
    for kind in [comb, cyan, ItemKind::GlowInkSac, ItemKind::Stick] {
      let got = ink_use(kind, &waxed, -3.0, survival);
      assert_eq!(got, (false, waxed.clone(), 2), "{kind:?}");
    }
    // On warded ground, or without the right to build, wax does nothing.
    let barred = ink_use(comb, &text, -3.0, (false, false));
    assert_eq!(barred, (true, text, 2));
  }

  #[test]
  fn r692_a_sign_tells_what_was_done_to_it() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::WoodSign(WoodType::Oak));
    let pos = BlockPos::new(3, 64, 3);
    let body = Body::new(Vec3::new(3.5, 64.0, 1.5), BodyParams::player());
    let mut blocks = BlockEntities::new();
    let mut told = |kind: ItemKind| {
      let mut inv = PlayerInventory::new();
      *inv.hand_mut(Hand::Main) = Some(ItemStack::of(kind, 1, c));
      let (at, by) = ((pos, state), (Hand::Main, false));
      let mut events = Vec::new();
      let used =
        treat_sign(c, at, by, &mut inv, &body, &mut blocks, &mut events);
      assert!(used, "{kind:?} takes the use");
      events
    };
    let done = |work| vec![PlayerEvent::SignTreated { pos, work }];
    let red = ItemKind::Dye(DyeColor::Red);
    assert_eq!(told(red), done(SignWork::Dyed));
    assert!(told(red).is_empty(), "it is red already");
    assert_eq!(told(ItemKind::GlowInkSac), done(SignWork::Inked));
    assert_eq!(told(ItemKind::InkSac), done(SignWork::Inked));
    assert_eq!(told(ItemKind::Honeycomb), done(SignWork::Waxed));
    assert_eq!(told(red), done(SignWork::Refused));
    let mut out = Interaction::default();
    assert!(open_sign(c, state, pos, &body, &mut blocks, &mut out));
    assert!(out.sign.is_none(), "a locked sign does not open");
    assert_eq!(out.events, done(SignWork::Refused));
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

  /// The cell of the container in the tests of its faces, with a loaded
  /// cell on every side.
  const BOX_AT: BlockPos = BlockPos { x: 4, y: 10, z: 4 };

  /// A world with `state` at `BOX_AT`.
  fn world_of_box(state: BlockStateId) -> World {
    let mut w = floor_world();
    w.set_block(BOX_AT, state, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    w
  }

  /// One press of the use button on `face` of the block at `BOX_AT`, with
  /// `held` in the main hand and in the off hand, which have their turns in
  /// this order as in the player's tick.
  fn press_on(
    w: &mut World,
    face: Direction,
    held: [Option<ItemKind>; 2],
    sneaks: bool,
  ) -> Interaction {
    let c = Content::get();
    let mut inv = PlayerInventory::new();
    for (hand, item) in [Hand::Main, Hand::Off].into_iter().zip(held) {
      *inv.hand_mut(hand) = item.map(|kind| ItemStack::of(kind, 1, c));
    }
    let mut blocks = BlockEntities::new();
    let mut body =
      Body::new(Vec3::new(9.5, 11.0, 9.5), BodyParams::player());
    body.set_movement(false, sneaks);
    let hit = BlockHit {
      pos: BOX_AT,
      face,
      point: BOX_AT.center(),
    };
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let main =
      use_on_block(hit, Hand::Main, &mut inv, &mut ctx, &body, false, true);
    if main.applied {
      return main;
    }
    use_on_block(hit, Hand::Off, &mut inv, &mut ctx, &body, false, true)
  }

  /// A stone to hold.
  const STONE: ItemKind =
    ItemKind::Block(BlockKind::Rock(RockKind::Stone));

  #[test]
  fn r681_a_click_on_any_face_opens_a_shulker_box_whatever_is_held() {
    let c = Content::get();
    let tool = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    for kind in [
      BlockKind::ShulkerBox,
      BlockKind::DyedShulkerBox(DyeColor::Pink),
    ] {
      for way in 0..6_u8 {
        let state = c.blocks.with_value(
          c.blocks.default_state(kind),
          PropertyKey::Facing,
          way,
        );
        let mut w = world_of_box(state);
        for face in Direction::ALL {
          for item in [None, Some(STONE), Some(tool)] {
            let out = press_on(&mut w, face, [item, None], false);
            assert!(out.applied, "{kind:?} {way} on {face:?}");
            let menu = out.menu.expect("the box opens");
            assert_eq!(menu.kind, MenuKind::ShulkerBox);
            assert_eq!(menu.targets, vec![BOX_AT]);
            assert!(out.events.is_empty(), "nothing is placed");
          }
        }
        assert_eq!(w.block(BOX_AT), Some(state), "it stays as it is");
      }
    }
  }

  #[test]
  fn r681_a_click_on_any_face_opens_every_other_container() {
    let c = Content::get();
    for kind in [
      BlockKind::Chest,
      BlockKind::TrappedChest,
      BlockKind::CopperChest(CopperStage::Unaffected),
      BlockKind::Barrel,
      BlockKind::ProvisionChest,
      BlockKind::Hopper,
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Furnace,
    ] {
      let mut w = world_of_box(c.blocks.default_state(kind));
      for face in Direction::ALL {
        let out = press_on(&mut w, face, [Some(STONE), None], false);
        assert!(out.menu.is_some(), "{kind:?} on {face:?}");
      }
    }
  }

  #[test]
  fn r681_one_who_sneaks_with_a_block_sets_it_against_the_container() {
    let c = Content::get();
    for kind in [
      BlockKind::ShulkerBox,
      BlockKind::Chest,
      BlockKind::Barrel,
      BlockKind::Hopper,
      BlockKind::Furnace,
      BlockKind::CraftingTable,
    ] {
      for face in Direction::ALL {
        for held in [[Some(STONE), None], [None, Some(STONE)]] {
          let mut w = world_of_box(c.blocks.default_state(kind));
          let out = press_on(&mut w, face, held, true);
          assert!(out.applied && out.menu.is_none(), "{kind:?}, {face:?}");
          let stone = w.block(BOX_AT.offset(face)).expect("loaded");
          let rock = BlockKind::Rock(RockKind::Stone);
          assert_eq!(c.blocks.kind_of(stone), rock, "{kind:?}, {face:?}");
        }
      }
      // With no block in his hands he opens it all the same.
      let mut w = world_of_box(c.blocks.default_state(kind));
      let out = press_on(&mut w, Direction::Up, [None, None], true);
      assert!(out.menu.is_some(), "{kind:?}");
    }
  }

  #[test]
  fn r681_where_he_may_not_build_a_sneaking_player_opens_the_box() {
    let c = Content::get();
    let mut w = world_of_box(c.blocks.default_state(BlockKind::ShulkerBox));
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(Hand::Main) = Some(ItemStack::of(STONE, 1, c));
    let mut blocks = BlockEntities::new();
    let mut body =
      Body::new(Vec3::new(9.5, 11.0, 9.5), BodyParams::player());
    body.set_movement(false, true);
    let hit = BlockHit {
      pos: BOX_AT,
      face: Direction::Up,
      point: BOX_AT.center(),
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
    let main = Hand::Main;
    let out =
      use_on_block(hit, main, &mut inv, &mut ctx, &body, false, false);
    assert!(out.menu.is_some(), "no block could be set, so it opens");
  }

  #[test]
  fn r682_a_container_that_is_held_shut_spends_the_use_and_no_more() {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let over = BOX_AT.offset(Direction::Up);
    for kind in [
      BlockKind::ShulkerBox,
      BlockKind::Chest,
      BlockKind::CopperChest(CopperStage::Exposed),
    ] {
      let mut w = world_of_box(c.blocks.default_state(kind));
      w.set_block(over, stone, SetBlockFlags::RAW).expect("loaded");
      for held in [None, Some(STONE)] {
        let out = press_on(&mut w, Direction::East, [held, None], false);
        assert!(out.applied, "{kind:?}: the use is spent");
        assert!(out.menu.is_none(), "{kind:?} stays shut");
        assert!(out.events.is_empty(), "{kind:?}: nothing is placed");
      }
      w.set_block(over, BlockStateId::AIR, SetBlockFlags::RAW)
        .expect("loaded");
      let out = press_on(&mut w, Direction::East, [None, None], false);
      assert!(out.menu.is_some(), "{kind:?} opens when it is free");
    }
    // A barrel has no lid that needs room.
    let mut w = world_of_box(c.blocks.default_state(BlockKind::Barrel));
    w.set_block(over, stone, SetBlockFlags::RAW).expect("loaded");
    let out = press_on(&mut w, Direction::East, [None, None], false);
    assert!(out.menu.is_some(), "a barrel opens under a stone");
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

  #[test]
  fn r680_a_block_set_on_a_sculk_vein_takes_its_place() {
    let c = Content::get();
    let (vein, dirt) = (BlockKind::SculkVein, BlockKind::Dirt);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let bare = c.blocks.default_state(vein);
    let lying = c.blocks.with_value(bare, PropertyKey::Down, 1);
    let at = top_hit().pos;
    for again in [false, true] {
      let mut w = floor_world();
      for (cell, state) in [(at.add(0, -1, 0), stone), (at, lying)] {
        w.set_block(cell, state, SetBlockFlags::RAW)
          .expect("the cell lies in a loaded chunk");
      }
      // Another vein finds its face taken.
      let more = Some(ItemKind::Block(vein));
      let (out, held) = use_top(&mut w, more, false, again);
      assert!(!out.applied && held.is_some(), "it is there already");
      assert_eq!(w.block(at), Some(lying));
      let block = Some(ItemKind::Block(dirt));
      let (out, held) = use_top(&mut w, block, false, again);
      assert!(out.applied && held.is_none(), "again: {again}");
      assert_eq!(c.blocks.kind_of(state_at(&w, at)), dirt);
      let over = state_at(&w, at.add(0, 1, 0));
      assert_eq!(over, BlockStateId::AIR, "nothing hangs over it");
      let PlayerEvent::BlockPlaced { pos, .. } = &out.events[0] else {
        panic!("the placement emits BlockPlaced");
      };
      assert_eq!(*pos, at);
    }
  }

  /// The hit on the top of the block at (0, 10, 0) (R602).
  fn top_hit() -> BlockHit {
    BlockHit {
      pos: BlockPos::new(0, 10, 0),
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    }
  }

  /// What the main hand with `held` does in `w` at `top_hit`, on a press,
  /// or on the repeat of a held button when `again` is set, and what it
  /// holds afterwards (R602).
  fn use_top(
    w: &mut World,
    held: Option<ItemKind>,
    infinite: bool,
    again: bool,
  ) -> (Interaction, Option<ItemStack>) {
    let c = Content::get();
    let main = Hand::Main;
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(main) = held.map(|kind| ItemStack::of(kind, 1, c));
    let mut blocks = BlockEntities::new();
    let body = Body::new(Vec3::new(0.5, 11.0, 3.5), BodyParams::player());
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let hit = top_hit();
    let out = if again {
      place_on_block(hit, main, &mut inv, &mut ctx, &body, infinite)
    } else {
      use_on_block(hit, main, &mut inv, &mut ctx, &body, infinite, true)
    };
    (out, inv.hand(main).cloned())
  }

  /// The floor world with the block of `kind` at (0, 10, 0) (R602).
  fn world_with(kind: BlockKind) -> World {
    let mut w = floor_world();
    let state = Content::get().blocks.default_state(kind);
    w.set_block(top_hit().pos, state, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    w
  }

  #[test]
  fn r602_no_held_item_changes_a_cell_of_warded_ground() {
    let c = Content::get();
    let at = top_hit().pos;
    let above = at.offset(Direction::Up);
    let stone = BlockKind::Rock(RockKind::Stone);
    let copper = BlockKind::CopperBlock(CopperStage::Unaffected);
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron);
    let uses = [
      (stone, ItemKind::Block(stone)),
      (stone, ItemKind::WaterBucket),
      (stone, ItemKind::LavaBucket),
      (stone, ItemKind::PowderSnowBucket),
      (stone, ItemKind::FlintAndSteel),
      (stone, ItemKind::SpawnEgg(MobKind::Cow)),
      (BlockKind::Water, ItemKind::Bucket),
      (BlockKind::Tnt, ItemKind::FlintAndSteel),
      (BlockKind::GrassBlock, ItemKind::BoneMeal),
      (BlockKind::Log(WoodType::Oak), axe),
      (copper, ItemKind::Honeycomb),
    ];
    for (kind, item) in uses {
      let mut w = world_with(kind);
      let (free, _) = use_top(&mut w, Some(item), false, false);
      assert!(free.applied, "{item:?} on {kind:?} works on free ground");
      for ward in [at, above] {
        for infinite in [false, true] {
          let mut w = world_with(kind);
          let before = w.block(at);
          w.set_wards(vec![(ward, ward)]);
          let (out, held) = use_top(&mut w, Some(item), infinite, false);
          assert!(!out.applied, "{item:?} on {kind:?}, ward at {ward:?}");
          assert!(out.events.is_empty(), "{item:?}: {:?}", out.events);
          assert_eq!(w.block(at), before, "{item:?} on {kind:?}");
          assert_eq!(w.block(above), Some(BlockStateId::AIR), "{item:?}");
          assert_eq!(held, Some(ItemStack::of(item, 1, c)), "{item:?}");
        }
      }
    }
  }

  #[test]
  fn r602_a_held_button_places_nothing_on_warded_ground() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let held = Some(ItemKind::Block(stone));
    let above = top_hit().pos.offset(Direction::Up);
    let mut w = world_with(stone);
    w.set_wards(vec![(above, above)]);
    let (out, _) = use_top(&mut w, held, true, true);
    assert!(!out.applied && out.events.is_empty());
    assert_eq!(w.block(above), Some(BlockStateId::AIR));
    w.set_wards(Vec::new());
    let (out, _) = use_top(&mut w, held, true, true);
    assert!(out.applied, "on free ground it does");
  }

  #[test]
  fn r602_what_a_block_does_itself_works_on_warded_ground() {
    let at = top_hit().pos;
    let held = Some(ItemKind::Block(BlockKind::Rock(RockKind::Stone)));
    for kind in [
      BlockKind::Chest,
      BlockKind::Furnace,
      BlockKind::CraftingTable,
    ] {
      let mut w = world_with(kind);
      w.set_wards(vec![(at, at.offset(Direction::Up))]);
      let (out, _) = use_top(&mut w, held, false, false);
      assert!(out.applied && out.menu.is_some(), "{kind:?} opens");
    }
  }

  #[test]
  fn r602_a_bed_on_warded_ground_gives_a_line_and_nothing_else() {
    let c = Content::get();
    let at = top_hit().pos;
    let bed = c.blocks.default_state(BlockKind::Bed(DyeColor::Red));
    for dimension in [DimensionType::OVERWORLD, DimensionType::END] {
      let chunk = Chunk::new(ChunkPos::new(0, 0), dimension.heights);
      let mut w = World::new_in(dimension, 0, Rng::new(0), c);
      w.insert_chunk(chunk);
      w.set_block(at, bed, SetBlockFlags::RAW).expect("loaded");
      let (free, _) = use_top(&mut w, None, false, false);
      let line =
        vec![PlayerEvent::Message(WARDED_BED_TEXT.to_string())];
      assert_ne!(free.events, line, "on free ground it is a bed");
      w.set_wards(vec![(at, at)]);
      let (out, _) = use_top(&mut w, None, false, false);
      assert!(out.applied);
      assert!(out.blast.is_none(), "it does not explode");
      assert!(out.respawn.is_none(), "it sets no point");
      assert_eq!(out.events, line);
    }
  }

  #[test]
  fn r616_every_bed_of_the_dream_is_one_to_lie_down_in() {
    let c = Content::get();
    let at = top_hit().pos;
    let state = c.blocks.default_state(BlockKind::Bed(DyeColor::Red));
    let bed = bed_head(c, state, at);
    let dimension = DimensionType::AETHER;
    let chunk = Chunk::new(ChunkPos::new(0, 0), dimension.heights);
    let mut w = World::new_in(dimension, 0, Rng::new(0), c);
    w.insert_chunk(chunk);
    w.set_block(at, state, SetBlockFlags::RAW).expect("loaded");
    for wards in [Vec::new(), vec![(at, at)]] {
      let warded = !wards.is_empty();
      w.set_wards(wards);
      let (out, _) = use_top(&mut w, None, false, false);
      assert!(out.applied && out.blast.is_none(), "warded {warded}");
      assert!(out.respawn.is_none(), "it is no place to come back to");
      let asked = vec![PlayerEvent::SleepRequested { bed }];
      assert_eq!(out.events, asked, "warded {warded}");
    }
  }
}
