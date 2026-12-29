//! FallingBlock: a block that fell out of its place (Spec 5.4.2,
//! 5.4.3, 8.10.3).
//!
//! The store removes the block from the world, creates the entity with
//! `new`, and calls `tick` each tick. `tick` returns true when the
//! entity is gone: it landed (and became a block or dropped its item)
//! or it timed out. After a true return the store reads `landing_damage`
//! and hurts the living entities inside the entity's box. Pistons are
//! absent from the catalog, so the piston bounce is not implemented
//! (R96).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, FluidKind, PropertyKey, StateFlags,
};
use haiku_core::{BlockPos, Vec3};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams};
use haiku_world::{SetBlockFlags, World};

use crate::item_entity::step_fall;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity per tick, in blocks per tick squared (L1988).
const GRAVITY: f64 = 0.04;

/// Air drag per tick (L1988).
const AIR_DRAG: f64 = 0.98;

/// Ticks after which the entity is discarded in any case (L1991).
const MAX_TICKS: u32 = 600;

/// Ticks outside the world's vertical range after which the entity is
/// discarded (L1991).
const OUTSIDE_TICKS: u32 = 100;

/// Damage per block fallen, for entities that hurt (L1997).
const DAMAGE_PER_BLOCK: f64 = 2.0;

/// Largest fall damage a falling block deals (L1997).
const MAX_DAMAGE: f64 = 40.0;

/// Width and height of the falling block box, in blocks (R97).
const FALL_SIZE: f64 = 0.98;

/// Eye height of the falling block, in blocks (R97).
const FALL_EYE: f64 = 0.49;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block state in flight.
///
/// `hurts_entities` marks the Anvil family, which deals `impact_damage`
/// on landing (L1997). `outside_ticks` and `impact` are kept by the
/// entity itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallingBlock {
  /// The block state the entity carries.
  pub state: BlockStateId,
  /// Ticks since the entity was created (L1991).
  pub time: u32,
  /// Whether a landing hurts living entities (L1997).
  pub hurts_entities: bool,
  /// Ticks spent outside the world's vertical range (L1991).
  outside_ticks: u32,
  /// Damage dealt on landing, set by `tick` (L1998).
  impact: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FallingBlock {
  /// A falling entity for `state`, at rest and not yet landed.
  pub fn new(state: BlockStateId, hurts_entities: bool) -> FallingBlock {
    FallingBlock {
      state,
      time: 0,
      hurts_entities,
      outside_ticks: 0,
      impact: 0.0,
    }
  }

  /// The body parameters of a falling block (L1988, R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: FALL_SIZE,
      height: FALL_SIZE,
      eye_height: FALL_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: false,
      fire_immune: false,
    }
  }

  /// The damage of a landing after `fall_distance` blocks (L1998).
  ///
  /// The distance less one, rounded up, times 2 and rounded down, capped
  /// at 40 (L1997, L3824). A fall of one block or less does nothing.
  pub fn impact_damage(fall_distance: f64) -> f32 {
    let blocks = fall_distance - 1.0;
    if blocks <= 0.0 {
      return 0.0;
    }
    let raw = (blocks.ceil() * DAMAGE_PER_BLOCK).floor();
    raw.min(MAX_DAMAGE) as f32
  }

  /// The damage dealt by the last landing (L1998).
  ///
  /// Zero until the entity lands, and zero for entities that do not
  /// hurt.
  pub fn landing_damage(&self) -> f32 {
    self.impact
  }

  /// Takes one tick of the falling block and returns true when it is
  /// gone.
  ///
  /// A landing places the block when its space is replaceable, the state
  /// can survive there (L1989) and no ward lies on it (R602). Otherwise
  /// the item drops when the block-drops rule is on (L1989). Landing in
  /// water turns concrete powder into concrete and waterlogs the state
  /// where it can (L1990, L1993). A timeout drops the item (L1991).
  ///
  /// # Panics
  ///
  /// When the entity stands in an unloaded chunk, which the store never
  /// ticks.
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &mut World,
    drops: &mut Vec<ItemStack>,
  ) -> bool {
    self.time += 1;
    if !w
      .dimension
      .heights
      .contains_y(BlockPos::containing(body.pos).y)
    {
      self.outside_ticks += 1;
    }
    if self.time > MAX_TICKS || self.outside_ticks > OUTSIDE_TICKS {
      self.drop_item(w, drops);
      return true;
    }
    step_fall(body, w, GRAVITY, AIR_DRAG, Vec3::new(1.0, 1.0, 1.0));
    if !body.on_ground {
      return false;
    }
    self.impact = if self.hurts_entities {
      FallingBlock::impact_damage(body.fall_distance)
    } else {
      0.0
    };
    let cell = BlockPos::containing(body.pos);
    let c = w.content();
    let here = w
      .block(cell)
      .expect("a falling block lands in a loaded chunk");
    let flags = c.blocks.info(here).flags;
    let replaceable = flags.contains(StateFlags::REPLACEABLE);
    if !replaceable
      || !w.can_survive(self.state, cell)
      || w.is_warded(cell)
    {
      self.drop_item(w, drops);
      return true;
    }
    let placed = self.landing_state(w, cell);
    w.set_block(cell, placed, SetBlockFlags::DEFAULT)
      .expect("a landing cell in a loaded chunk accepts a block");
    true
  }

  /// The state placed on landing at `cell` (L1990, L1993).
  fn landing_state(&self, w: &World, cell: BlockPos) -> BlockStateId {
    let c = w.content();
    let in_water = matches!(
      w.fluid(cell),
      Some(f) if f.kind == FluidKind::Water
    );
    let mut state = self.state;
    if in_water {
      if let BlockKind::ConcretePowder(color) = c.blocks.kind_of(state) {
        state = c.blocks.default_state(BlockKind::Concrete(color));
      }
      if c.blocks.value(state, PropertyKey::Waterlogged).is_some() {
        state = c.blocks.with_value(state, PropertyKey::Waterlogged, 1);
      }
    }
    state
  }

  /// Drops the item of the carried block, when the rule allows it.
  ///
  /// Nothing drops when the block has no item (L1989).
  fn drop_item(&self, w: &World, drops: &mut Vec<ItemStack>) {
    if !w.rules.block_drops {
      return;
    }
    let c = w.content();
    let block = c.blocks.block_of(self.state);
    if let Some(item) = c.items.block_item(block) {
      drops.push(ItemStack::new(item, 1, c));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::FallingBlock;

  #[test]
  fn a_short_fall_does_no_damage() {
    assert_eq!(FallingBlock::impact_damage(1.0), 0.0);
    assert_eq!(FallingBlock::impact_damage(0.5), 0.0);
  }

  #[test]
  fn damage_is_two_per_block_after_the_first() {
    assert_eq!(FallingBlock::impact_damage(4.0), 6.0);
    assert_eq!(FallingBlock::impact_damage(4.5), 8.0);
  }

  #[test]
  fn damage_is_capped_at_forty() {
    assert_eq!(FallingBlock::impact_damage(500.0), 40.0);
  }
}
