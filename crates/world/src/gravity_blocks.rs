//! Gravity blocks and concrete powder (Spec 4.1.7, 5.4.1, 5.4.2); free
//! functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{World, WorldEvent};
use haiku_content::{
  BlockKind, BlockStateId, DyeColor, FluidKind, StateFlags,
};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between a placement or neighbour change and the fall check
/// (Spec 4.1.7 (L1504), 5.4.2 (L1986)).
pub(crate) const FALL_DELAY: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Schedules the fall check of the gravity block `s` at `pos`.
pub(crate) fn schedule(w: &mut World, pos: BlockPos, s: BlockStateId) {
  w.schedule_state(pos, s, FALL_DELAY);
}

/// The fall check (Spec 5.4.2 (L1987)): above the lowest layer and
/// over a free cell, the block leaves as a falling block.
pub(crate) fn gravity_tick(w: &mut World, pos: BlockPos) {
  if pos.y <= w.dimension.heights.min_y {
    return;
  }
  let below = pos.offset(Direction::Down);
  if !w.is_loaded(below) || !free(w, below) {
    return;
  }
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  w.put(pos, BlockStateId::AIR);
  w.emit(WorldEvent::BlockFalling { pos, state: s });
}

/// Whether a falling block passes through `p`: air, fire, a fluid, or
/// a replaceable block such as a snow layer (Spec 5.4.2 (L1987)).
pub(crate) fn free(w: &World, p: BlockPos) -> bool {
  let Some(s) = w.block(p) else {
    return false;
  };
  let flags = w.content().blocks.info(s).flags;
  let fluid_block =
    matches!(w.kind_of(s), BlockKind::Water | BlockKind::Lava);
  fluid_block
    || w.kind_of(s) == BlockKind::Fire
    || flags.intersects(StateFlags::AIR.union(StateFlags::REPLACEABLE))
}

/// Concrete powder touching water on a side or the top turns into
/// concrete (Spec 4.1.7 (L1504), 5.4.2 (L1993)); true when it did.
pub(crate) fn concrete_check(
  w: &mut World,
  pos: BlockPos,
  color: DyeColor,
) -> bool {
  let wet = Direction::ALL
    .iter()
    .filter(|&&d| d != Direction::Down)
    .any(|&d| {
      w.fluid(pos.offset(d))
        .is_some_and(|f| f.kind == FluidKind::Water)
    });
  if wet {
    let s = w.state_of(BlockKind::Concrete(color));
    w.put(pos, s);
  }
  wet
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind, SURFACE};

  fn run(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    w.rules.random_tick_speed = 0;
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  #[test]
  fn spec_5_4_2_sand_falls_2_ticks_after_its_support_goes() {
    let mut w = flat_world();
    let p = BlockPos::new(0, SURFACE + 3, 0);
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Dirt);
    put_kind(&mut w, p, BlockKind::Sand);
    run(&mut w, 5);
    assert_eq!(w.kind_at(p), Some(BlockKind::Sand));
    w.drain_events();
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Air);
    run(&mut w, 1);
    assert_eq!(w.kind_at(p), Some(BlockKind::Sand));
    run(&mut w, 1);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
    let sand = w.state_of(BlockKind::Sand);
    assert_eq!(
      w.drain_events(),
      vec![WorldEvent::BlockFalling {
        pos: p,
        state: sand
      }]
    );
  }

  #[test]
  fn r240_a_dragon_egg_falls_one_check_after_its_support_goes() {
    let mut w = flat_world();
    let p = BlockPos::new(0, SURFACE + 3, 0);
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Dirt);
    put_kind(&mut w, p, BlockKind::DragonEgg);
    run(&mut w, 5);
    assert_eq!(w.kind_at(p), Some(BlockKind::DragonEgg));
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Air);
    run(&mut w, 1);
    assert_eq!(w.kind_at(p), Some(BlockKind::DragonEgg));
    run(&mut w, 1);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
  }

  #[test]
  fn r243_the_anvils_fall_one_check_after_their_support_goes() {
    for kind in [
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
    ] {
      let mut w = flat_world();
      let p = BlockPos::new(0, SURFACE + 3, 0);
      put_kind(&mut w, p.offset(Direction::Down), BlockKind::Dirt);
      put_kind(&mut w, p, kind);
      run(&mut w, 5);
      assert_eq!(w.kind_at(p), Some(kind), "{kind:?} rests on dirt");
      put_kind(&mut w, p.offset(Direction::Down), BlockKind::Air);
      run(&mut w, 1);
      assert_eq!(w.kind_at(p), Some(kind), "{kind:?} waits one check");
      run(&mut w, 1);
      assert_eq!(w.kind_at(p), Some(BlockKind::Air), "{kind:?} falls");
    }
  }

  #[test]
  fn r241_suspicious_sand_and_gravel_fall_like_sand() {
    for kind in [BlockKind::SuspiciousSand, BlockKind::SuspiciousGravel] {
      let mut w = flat_world();
      let p = BlockPos::new(0, SURFACE + 3, 0);
      put_kind(&mut w, p.offset(Direction::Down), BlockKind::Dirt);
      put_kind(&mut w, p, kind);
      run(&mut w, 5);
      assert_eq!(w.kind_at(p), Some(kind), "{kind:?} rests on dirt");
      put_kind(&mut w, p.offset(Direction::Down), BlockKind::Air);
      run(&mut w, 1);
      assert_eq!(w.kind_at(p), Some(kind), "{kind:?} waits one check");
      run(&mut w, 1);
      assert_eq!(w.kind_at(p), Some(BlockKind::Air), "{kind:?} falls");
    }
  }

  #[test]
  fn spec_5_4_2_snow_layers_and_fluids_are_free() {
    let mut w = flat_world();
    let p = BlockPos::new(0, SURFACE + 1, 0);
    put_kind(&mut w, p, BlockKind::SnowLayer);
    assert!(free(&w, p));
    put_kind(&mut w, p, BlockKind::Water);
    assert!(free(&w, p));
    assert!(!free(&w, p.offset(Direction::Down)));
  }

  #[test]
  fn spec_4_1_7_concrete_powder_hardens_beside_water() {
    let mut w = flat_world();
    let p = BlockPos::new(0, SURFACE + 1, 0);
    put_kind(&mut w, p.add(1, 0, 0), BlockKind::Water);
    put_kind(&mut w, p, BlockKind::ConcretePowder(DyeColor::Red));
    assert_eq!(w.kind_at(p), Some(BlockKind::Concrete(DyeColor::Red)));
  }

  #[test]
  fn spec_4_1_7_water_below_does_not_harden_powder() {
    let mut w = flat_world();
    let p = BlockPos::new(0, SURFACE + 1, 0);
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Water);
    let powder = BlockKind::ConcretePowder(DyeColor::Blue);
    let s = w.state_of(powder);
    w.set_block(p, s, crate::SetBlockFlags::NEIGHBORS)
      .expect("loaded");
    assert_eq!(w.kind_at(p), Some(powder));
  }
}
