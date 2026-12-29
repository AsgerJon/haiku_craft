//! The Respawn Anchor in play (Spec 9.9.3 (L4150 to L4156), 5.6.1
//! (L2083); stronghold design 4, 13.5; R539): glowstone charges it, a
//! use in the Nether sets the respawn point, a use elsewhere makes it
//! explode, and a respawn at it spends a charge.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, ItemKind,
  PropertyKey,
};
use haiku_core::{BlockPos, DimensionType, Direction, Vec3};
use haiku_items::{Hand, PlayerInventory};
use haiku_world::{
  Explosion, ExplosionInteraction, SetBlockFlags, World,
};

use crate::body::Body;
use crate::interaction::{consume_held, Interaction};
use crate::player::stand_spot;
use crate::respawn_point::RespawnPoint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most charges an anchor holds (Spec L1520, L4156: 0 to 4).
pub(crate) const MAX_CHARGES: u8 = 4;

/// The power of an anchor used outside the Nether (Spec 5.6.1 (L2083)).
const ANCHOR_BLAST_POWER: f32 = 5.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The charges the anchor of state `s` holds.
///
/// # Panics
///
/// When the block of `s` has no `Charges` property.
pub(crate) fn charges_of(c: &Content, s: BlockStateId) -> u8 {
  c.blocks
    .value(s, PropertyKey::Charges)
    .expect("a respawn anchor carries the Charges property")
}

/// The use of a hand on the Respawn Anchor at `pos`. Returns false for
/// any other block, and for a use that leaves the block to the held
/// item.
///
/// - A glowstone block adds one charge, up to 4 (L4156), and is used up
///   unless `infinite`. At 4 charges the use does nothing (L4156), and
///   the glowstone is kept. APPROX: the spec says "glowstone block use"
///   and does not say that charging works outside the Nether; it does
///   here, in any dimension, and only another use explodes there.
/// - Any other use outside the Nether makes the anchor explode with
///   power 5, fire, and the anchor removed first (L4156, L2083). APPROX:
///   the spec gives the power and the fire flag and not the damage type;
///   the plain explosion type is used.
/// - A use in the Nether sets the respawn point to the anchor when it
///   holds a charge (L4150, L4152). An empty anchor takes no use.
/// - In the dream it takes no use but glowstone, and does not explode
///   (APPROX, R616).
///
/// A sneaking player holding a block places it against the anchor
/// instead (APPROX, as at a pedestal and a vault).
pub(crate) fn use_anchor(
  world: &mut World,
  (pos, state): (BlockPos, BlockStateId),
  (hand, infinite): (Hand, bool),
  inv: &mut PlayerInventory,
  body: &Body,
  out: &mut Interaction,
) -> bool {
  let c = world.content();
  if c.blocks.kind_of(state) != BlockKind::RespawnAnchor {
    return false;
  }
  let held = inv.hand(hand).map(|s| s.def(c).kind);
  let holds_block = matches!(held, Some(ItemKind::Block(_)));
  if body.is_sneaking() && holds_block {
    return false;
  }
  let charges = charges_of(c, state);
  if held == Some(ItemKind::Block(BlockKind::Glowstone)) {
    if charges < MAX_CHARGES {
      set_charges(world, pos, state, charges + 1);
      if !infinite {
        consume_held(inv, hand);
      }
    }
    return true;
  }
  if world.dimension.dream {
    return false;
  }
  if world.dimension != DimensionType::NETHER {
    explode(world, pos, out);
    return true;
  }
  if charges == 0 {
    return false;
  }
  out.respawn = Some(RespawnPoint::anchor(pos, body.yaw));
  true
}

/// Removes the anchor at `pos` and leaves its blast in `out` (L2083).
fn explode(world: &mut World, pos: BlockPos, out: &mut Interaction) {
  let air = world.content().blocks.default_state(BlockKind::Air);
  world
    .set_block(pos, air, SetBlockFlags::DEFAULT)
    .expect("the anchor's chunk is loaded while it is used");
  out.blast = Some(Explosion {
    center: pos.center(),
    radius: ANCHOR_BLAST_POWER,
    fire: true,
    interaction: ExplosionInteraction::Destroy,
    source: DamageSource::new(DamageType::Explosion),
  });
}

/// Gives the anchor at `pos`, of state `state`, `charges` charges. The
/// block state carries the light, so the world relights the cell.
fn set_charges(
  world: &mut World,
  pos: BlockPos,
  state: BlockStateId,
  charges: u8,
) {
  let next = world.content().blocks.with_value(
    state,
    PropertyKey::Charges,
    charges,
  );
  world
    .set_block(pos, next, SetBlockFlags::DEFAULT)
    .expect("the anchor's chunk is loaded while it is used");
}

/// The feet position beside the respawn anchor at `pos`, or `None` when
/// the block is no anchor, holds no charge (L4152), or has no standing
/// spot next to it (L4152). The four sides are tried first and then the
/// cell above (APPROX: the spec says only "a free standing spot").
///
/// # Panics
///
/// When the anchor's chunk is not loaded.
pub(crate) fn anchor_feet(w: &World, pos: BlockPos) -> Option<Vec3> {
  let state = w
    .block(pos)
    .expect("the respawn anchor's chunk is loaded before respawn");
  let c = w.content();
  if c.blocks.kind_of(state) != BlockKind::RespawnAnchor
    || charges_of(c, state) == 0
  {
    return None;
  }
  Direction::HORIZONTAL
    .iter()
    .chain(&[Direction::Up])
    .find_map(|d| stand_spot(w, pos.offset(*d)))
}

/// Takes one charge from the anchor at `pos`, which holds one (L4152).
///
/// # Panics
///
/// When the block is no anchor or holds no charge.
pub(crate) fn spend_charge(w: &mut World, pos: BlockPos) {
  let state = w
    .block(pos)
    .expect("the respawn anchor's chunk is loaded before respawn");
  let charges = charges_of(w.content(), state);
  assert!(charges > 0, "a respawn spends a charge the anchor holds");
  set_charges(w, pos, state, charges - 1);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::body_params::BodyParams;
  use haiku_content::RockKind;
  use haiku_core::{ChunkPos, Rng};
  use haiku_items::ItemStack;
  use haiku_world::Chunk;

  const AT: BlockPos = BlockPos::new(3, 10, 3);

  /// A world of `dimension` with a stone floor at y 9 near the origin
  /// and an anchor of `charges` charges at `AT`.
  fn anchor_world(dimension: DimensionType, charges: u8) -> World {
    let c = Content::get();
    let mut w = World::new_in(dimension, 0, Rng::new(0), c);
    let heights = w.dimension.heights;
    w.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..=6 {
      for z in 0..=6 {
        w.set_block(BlockPos::new(x, 9, z), stone, SetBlockFlags::RAW)
          .expect("the floor lies in a loaded chunk");
      }
    }
    let base = c.blocks.default_state(BlockKind::RespawnAnchor);
    let state = c.blocks.with_value(base, PropertyKey::Charges, charges);
    w.set_block(AT, state, SetBlockFlags::RAW)
      .expect("the anchor lies in a loaded chunk");
    w
  }

  fn charges_at(w: &World) -> u8 {
    let s = w.block(AT).expect("loaded");
    charges_of(w.content(), s)
  }

  /// Uses `item` (or an empty hand) on the anchor.
  fn use_with(
    w: &mut World,
    item: Option<ItemKind>,
    sneak: bool,
    infinite: bool,
    count: u8,
  ) -> (bool, Interaction, PlayerInventory) {
    let c = Content::get();
    let mut inv = PlayerInventory::new();
    *inv.hand_mut(Hand::Main) = item.map(|k| ItemStack::of(k, count, c));
    let mut body =
      Body::new(Vec3::new(3.5, 10.0, 6.5), BodyParams::player());
    body.set_movement(false, sneak);
    body.yaw = 30.0;
    let state = w.block(AT).expect("loaded");
    let mut out = Interaction::default();
    let used = use_anchor(
      w,
      (AT, state),
      (Hand::Main, infinite),
      &mut inv,
      &body,
      &mut out,
    );
    (used, out, inv)
  }

  fn glowstone() -> Option<ItemKind> {
    Some(ItemKind::Block(BlockKind::Glowstone))
  }

  #[test]
  fn r539_glowstone_adds_a_charge_up_to_four_and_no_further() {
    let mut w = anchor_world(DimensionType::NETHER, 0);
    for want in 1..=4 {
      let (used, out, _) = use_with(&mut w, glowstone(), false, false, 2);
      assert!(used && out.blast.is_none() && out.respawn.is_none());
      assert_eq!(charges_at(&w), want);
    }
    let (used, _, inv) = use_with(&mut w, glowstone(), false, false, 2);
    assert!(used, "the use is taken");
    assert_eq!(charges_at(&w), 4, "no fifth charge");
    assert_eq!(inv.hand(Hand::Main).map(|s| s.count), Some(2), "kept");
  }

  #[test]
  fn r539_a_glowstone_is_used_up_unless_materials_are_infinite() {
    let mut w = anchor_world(DimensionType::NETHER, 0);
    let (_, _, inv) = use_with(&mut w, glowstone(), false, false, 1);
    assert!(inv.hand(Hand::Main).is_none(), "the last one is used up");
    let (_, _, inv) = use_with(&mut w, glowstone(), false, true, 1);
    assert_eq!(inv.hand(Hand::Main).map(|s| s.count), Some(1));
    assert_eq!(charges_at(&w), 2);
  }

  #[test]
  fn r539_the_light_follows_the_charges() {
    let c = Content::get();
    let mut w = anchor_world(DimensionType::NETHER, 0);
    let mut got = vec![];
    for _ in 0..4 {
      use_with(&mut w, glowstone(), false, true, 1);
      let s = w.block(AT).expect("loaded");
      got.push(c.blocks.info(s).emission);
    }
    assert_eq!(got, vec![3, 7, 11, 15]);
  }

  #[test]
  fn r539_a_use_in_the_nether_sets_the_point_when_charged() {
    let mut w = anchor_world(DimensionType::NETHER, 2);
    let (used, out, _) = use_with(&mut w, None, false, false, 1);
    assert!(used);
    assert_eq!(out.respawn, Some(RespawnPoint::anchor(AT, 30.0)));
    assert_eq!(charges_at(&w), 2, "setting the point costs nothing");
  }

  #[test]
  fn r539_an_empty_anchor_takes_no_use_in_the_nether() {
    let mut w = anchor_world(DimensionType::NETHER, 0);
    let (used, out, _) = use_with(&mut w, None, false, false, 1);
    assert!(!used && out.respawn.is_none() && out.blast.is_none());
  }

  #[test]
  fn r539_a_use_outside_the_nether_explodes_with_power_5() {
    for dimension in [DimensionType::OVERWORLD, DimensionType::END] {
      let mut w = anchor_world(dimension, 3);
      let (used, out, _) = use_with(&mut w, None, false, false, 1);
      assert!(used && out.respawn.is_none());
      let blast = out.blast.expect("the anchor explodes");
      assert_eq!(blast.radius, 5.0);
      assert!(blast.fire, "L2083: fire is created");
      assert_eq!(blast.center, AT.center());
      let s = w.block(AT).expect("loaded");
      assert_eq!(w.content().blocks.kind_of(s), BlockKind::Air);
    }
  }

  #[test]
  fn r539_glowstone_charges_outside_the_nether_without_a_blast() {
    let mut w = anchor_world(DimensionType::OVERWORLD, 0);
    let (used, out, _) = use_with(&mut w, glowstone(), false, false, 1);
    assert!(used && out.blast.is_none());
    assert_eq!(charges_at(&w), 1);
  }

  #[test]
  fn r539_a_sneaking_player_with_a_block_places_it_instead() {
    let mut w = anchor_world(DimensionType::OVERWORLD, 1);
    let stone = Some(ItemKind::Block(BlockKind::Rock(RockKind::Stone)));
    let (used, out, _) = use_with(&mut w, stone, true, false, 1);
    assert!(!used && out.blast.is_none());
    assert_eq!(charges_at(&w), 1);
  }

  #[test]
  fn r539_another_block_is_no_anchor() {
    let mut w = anchor_world(DimensionType::NETHER, 1);
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let mut inv = PlayerInventory::new();
    let body = Body::new(Vec3::new(3.5, 10.0, 6.5), BodyParams::player());
    let mut out = Interaction::default();
    let used = use_anchor(
      &mut w,
      (AT, stone),
      (Hand::Main, false),
      &mut inv,
      &body,
      &mut out,
    );
    assert!(!used);
  }

  #[test]
  fn r539_a_charged_anchor_has_a_spot_and_spending_takes_one_charge() {
    let mut w = anchor_world(DimensionType::NETHER, 2);
    let feet = anchor_feet(&w, AT).expect("a spot lies beside it");
    assert_eq!(feet.y, 10.0);
    spend_charge(&mut w, AT);
    assert_eq!(charges_at(&w), 1);
    spend_charge(&mut w, AT);
    assert_eq!(charges_at(&w), 0);
    assert_eq!(anchor_feet(&w, AT), None, "no charge, no spawn");
  }

  #[test]
  fn r539_a_walled_in_anchor_has_no_spot() {
    let mut w = anchor_world(DimensionType::NETHER, 2);
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for d in Direction::HORIZONTAL.iter().chain(&[Direction::Up]) {
      let cell = AT.offset(*d);
      w.set_block(cell, stone, SetBlockFlags::RAW).expect("loaded");
      w.set_block(cell.offset(Direction::Up), stone, SetBlockFlags::RAW)
        .expect("loaded");
    }
    assert_eq!(anchor_feet(&w, AT), None);
  }

  /// A survival player standing at the origin of `w`, who has an anchor
  /// point at `AT`.
  fn player_with_anchor_point() -> crate::player::Player {
    let c = Content::get();
    let mut p = crate::player::Player::new(
      Vec3::new(0.5, 10.0, 0.5),
      crate::game_mode::GameMode::Survival,
      c,
    );
    p.respawn = Some(RespawnPoint::anchor(AT, 90.0));
    p
  }

  #[test]
  fn r539_a_respawn_at_an_anchor_spends_one_charge_each_time() {
    let mut w = anchor_world(DimensionType::NETHER, 2);
    let mut p = player_with_anchor_point();
    p.body.pos = Vec3::new(50.5, 10.0, 50.5);
    assert_eq!(p.respawn_dimension(), haiku_core::DimensionId::Nether);
    let spot = p.respawn_spot(&w).expect("a charged anchor has a spot");
    assert_eq!(charges_at(&w), 2, "asking spends nothing");
    let out = p.respawn(&mut w);
    assert!(out.used_anchor && !out.used_bed && !out.bed_missing);
    assert_eq!(out.feet, spot);
    assert_eq!(p.body.pos, spot);
    assert_eq!(p.body.yaw, 90.0, "he faces the angle of the point");
    assert_eq!(charges_at(&w), 1);
    p.respawn(&mut w);
    assert_eq!(charges_at(&w), 0);
    assert!(p.respawn.is_some(), "the point stays until it fails");
    assert_eq!(p.respawn_spot(&w), None, "no charge is left");
  }

  #[test]
  fn r539_a_gone_anchor_has_no_spot() {
    let mut w = anchor_world(DimensionType::NETHER, 3);
    let air = Content::get().blocks.default_state(BlockKind::Air);
    w.set_block(AT, air, SetBlockFlags::RAW).expect("loaded");
    let p = player_with_anchor_point();
    assert_eq!(p.respawn_spot(&w), None, "an anchor that is gone");
  }

  #[test]
  #[should_panic(expected = "dimension of the respawn point")]
  fn r539_a_respawn_in_the_wrong_dimension_is_refused_loudly() {
    let mut w = anchor_world(DimensionType::OVERWORLD, 3);
    let mut p = player_with_anchor_point();
    p.respawn(&mut w);
  }

  #[test]
  fn r539_with_no_point_the_respawn_dimension_is_the_overworld() {
    let mut p = player_with_anchor_point();
    p.respawn = None;
    assert_eq!(p.respawn_dimension(), haiku_core::DimensionId::Overworld);
    let w = anchor_world(DimensionType::NETHER, 3);
    assert_eq!(p.respawn_spot(&w), None);
  }

  #[test]
  fn r616_an_anchor_in_the_dream_takes_a_charge_and_does_nothing_else() {
    let mut w = anchor_world(DimensionType::AETHER, 2);
    for _ in 0..3 {
      let (used, out, _) = use_with(&mut w, None, false, false, 1);
      assert!(!used && out.blast.is_none() && out.respawn.is_none());
    }
    assert_eq!(charges_at(&w), 2, "it stands, with what it had");
    let (used, out, _) = use_with(&mut w, glowstone(), false, false, 1);
    assert!(used && out.blast.is_none());
    assert_eq!(charges_at(&w), 3);
  }
}
