//! Proofs of the tall tower on blocks that the real writer put into a test
//! world (R627): a body with the physics of the game climbs from the door to
//! the crown and back, every place to stand is lit, nobody can step into a
//! long fall, and the blocks are the same in any order of chunks.
//!
//! The world is empty but for what the writer writes, as in
//! `stronghold_proof.rs`, whose walk this uses. The form of the tower is
//! checked without blocks in `tests/r627_tower.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashSet, VecDeque};

use haiku_core::{BlockPos, Direction};
use haiku_world::World;

use crate::gatehouse_tower::{GatehouseTower, EDGE, WALL};
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_proof::{walk, Walked};
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::StrongholdSite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plaza levels of the proofs: a common one, a mountain, and the highest
/// one that the fit of a site allows.
const HEIGHTS: [i32; 3] = [64, 200, 295];

/// The least block light on a place to stand: that of the safe parts of the
/// stronghold (R531). A hostile creature appears at 0 only.
const LIT: u8 = 8;

/// The ring in which the way on the deck goes round.
const WALK: i32 = 12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a site at `g` with its axis at the origin, so that world and
/// local coordinates are the same.
fn plan_at(g: i32) -> StrongholdPlan {
  StrongholdPlan::stronghold(&StrongholdSite::new(5, 0, (0, 0), g))
}

/// The tower of `plan`.
fn tower_of(plan: &StrongholdPlan) -> GatehouseTower {
  *plan.tower().expect("a stronghold has its tower")
}

/// The way from the plaza before the door up to a gap in the parapet of the
/// crown, in ring `lane` of the stair: cells of the feet, each on one line
/// with the one before.
fn way_up(t: &GatehouseTower, lane: i32) -> Vec<BlockPos> {
  let g = t.feet_of(0);
  let mut way = vec![
    BlockPos::new(0, g, EDGE + 1),
    BlockPos::new(0, g, lane),
    BlockPos::new(lane, g, lane),
  ];
  let mut corner = (lane, lane);
  for i in 0..t.flights() {
    corner = match i % 4 {
      0 => (lane, -lane),
      1 => (-lane, -lane),
      2 => (-lane, lane),
      _ => (lane, lane),
    };
    way.push(BlockPos::new(corner.0, t.feet_of(i + 1), corner.1));
  }
  // Out from the head of the stair, round half of the deck, and to the gap.
  let feet = t.deck() + 1;
  let (east, south) = (corner.0.signum(), corner.1.signum());
  for (u, v) in [
    (east * WALK, corner.1),
    (east * WALK, -south * WALK),
    (-east * WALK, -south * WALK),
    (-east * WALK, 7),
    (-east * EDGE, 7),
  ] {
    way.push(BlockPos::new(u, feet, v));
  }
  way
}

/// Walks a body along `way` in `world`, from cell to cell, and fails where
/// it is stopped, does not end on the floor of the next cell, or rises by
/// more than half a block at once.
fn walk_way(world: &World, way: &[BlockPos], name: &str) {
  for step in way.windows(2) {
    let (from, to) = (step[0], step[1]);
    match walk(world, from, to, f64::from(from.y)) {
      Walked::Arrived(y, climbed) => {
        let floor = f64::from(to.y);
        assert!((y - floor).abs() < 1e-6, "{name}: at {y} in {to:?}");
        assert!(climbed <= 0.5 + 1e-6, "{name}: a rise of {climbed}");
      }
      Walked::Stopped(y, far, at) => panic!(
        "{name}: {from:?} to {to:?}: stopped at {y} after {far} in {at:?}"
      ),
    }
  }
}

/// Every cell in the box of the tower in which one stands who walks in from
/// the plaza: level steps, and one up or down over the low side of a stair.
fn places(plan: &StrongholdPlan) -> HashSet<BlockPos> {
  let t = tower_of(plan);
  let whole = t.bounds();
  let air = |p: BlockPos| plan.role_at(p) == Some(StrongholdRole::Air);
  let stands = |p: BlockPos| {
    let floor = plan.role_at(p.add(0, -1, 0));
    air(p) && air(p.add(0, 1, 0)) && floor.is_some_and(|r| r.is_floor())
  };
  let stair = |p: BlockPos, facing: Direction| {
    plan.role_at(p.add(0, -1, 0)) == Some(StrongholdRole::Stair { facing })
  };
  let start = BlockPos::new(0, t.feet_of(0), EDGE + 1);
  let mut seen = HashSet::from([start]);
  let mut queue = VecDeque::from([start]);
  while let Some(p) = queue.pop_front() {
    for d in Direction::HORIZONTAL {
      let q = p.offset(d);
      let (up, down) = (q.add(0, 1, 0), q.add(0, -1, 0));
      for (next, open) in [
        (q, true),
        (up, stair(up, d.opposite())),
        (down, stair(p, d)),
      ] {
        let inside = whole.contains(next);
        if open && inside && stands(next) && seen.insert(next) {
          queue.push_back(next);
        }
      }
    }
  }
  seen
}

/// Whether the place `p` belongs to the tower: within its walls, in the
/// doorway, or on the deck.
fn within(t: &GatehouseTower, p: BlockPos) -> bool {
  let ring = p.x.abs().max(p.z.abs());
  if p.y > t.deck() {
    ring < EDGE
  } else {
    ring <= WALL
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{
    Aabb, ChunkPos, DimensionHeights, DimensionType, Rng, Vec3,
  };
  use haiku_world::{Chunk, SetBlockFlags};

  use super::*;
  use crate::stronghold_proof::{
    settle_light, world_of, BODY_HEIGHT, BODY_WIDTH, STEP,
  };
  use crate::stronghold_writer::StrongholdWriter;

  #[test]
  fn r627_a_body_climbs_from_the_door_to_the_crown_and_back_on_foot() {
    for g in HEIGHTS {
      let plan = plan_at(g);
      let world = world_of(&plan);
      let t = tower_of(&plan);
      for lane in 6..=9 {
        let mut way = way_up(&t, lane);
        walk_way(&world, &way, &format!("g {g}, lane {lane}, up"));
        way.reverse();
        walk_way(&world, &way, &format!("g {g}, lane {lane}, down"));
      }
    }
  }

  #[test]
  fn r627_who_leans_on_the_parapet_on_the_way_down_stays_on_the_stair() {
    // A body comes down every flight in the lane beside the open shaft and
    // is drawn against the parapet. On the low half of a stair it stands
    // half a block over the stair before it, from where a parapet of one
    // block is only a step of half a block. The way along is the longer one,
    // as it is moved first: so the body leaves the high part of the parapet
    // in the tick in which it still stands on the low half.
    let plan = plan_at(64);
    let world = world_of(&plan);
    let t = tower_of(&plan);
    let mut walked = 0;
    // The two ends of each flight, the lower one first.
    let way = way_up(&t, 6);
    for ends in way.windows(2).filter(|w| w[0].y < w[1].y) {
      let (foot, head) = (ends[0], ends[1]);
      let (dx, dz) =
        ((foot.x - head.x).signum(), (foot.z - head.z).signum());
      // The top stair. The shaft lies on the right of who comes down.
      let start = head.add(dx, 0, dz).center() - Vec3::new(0.0, 0.5, 0.0);
      let along = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
      let aside = Vec3::new(f64::from(-dz), 0.0, f64::from(dx));
      for draw in [0.02, 0.04] {
        let motion = along * 0.06 + aside * draw - Vec3::new(0.0, 0.1, 0.0);
        let from = Aabb::of_body(start, BODY_WIDTH, BODY_HEIGHT);
        let mut body = from;
        // Ten cells, the length of a flight from its top stair on.
        for _ in 0..166 {
          body = body.offset(world.move_aabb(body, motion, STEP).motion);
          let off = (body.min - from.min).dot(aside);
          assert!(off < 0.2 + 1e-6, "{head:?}: {off} aside at {body:?}");
        }
        let far = (body.min - from.min).dot(along);
        assert!(far > 9.9, "{head:?}: stopped after {far} cells");
      }
      walked += 1;
    }
    assert_eq!(walked, t.flights());
  }

  #[test]
  fn r627_every_place_to_stand_in_the_tower_is_lit() {
    for g in HEIGHTS {
      let plan = plan_at(g);
      let mut world = world_of(&plan);
      settle_light(&mut world);
      let t = tower_of(&plan);
      let found = places(&plan);
      let deck = found.iter().filter(|p| p.y == t.deck() + 1).count();
      assert!(deck > 500, "g {g}: only {deck} places on the deck");
      for &p in found.iter().filter(|&&p| within(&t, p)) {
        let light = world.block_light(p).expect("a loaded cell");
        assert!(light >= LIT, "g {g}: light {light} at {p:?}");
      }
    }
  }

  #[test]
  fn r627_no_place_to_stand_lies_beside_a_drop_but_the_sills() {
    // A walker who steps aside anywhere in the tower falls one cell at most.
    // The gaps of the parapet, in ring 16, are there to leap from.
    for g in HEIGHTS {
      let plan = plan_at(g);
      let t = tower_of(&plan);
      let air = |p: BlockPos| plan.role_at(p) == Some(StrongholdRole::Air);
      for &p in places(&plan).iter().filter(|&&p| within(&t, p)) {
        for d in Direction::HORIZONTAL {
          let aside = p.offset(d);
          let free = air(aside) && air(aside.add(0, 1, 0));
          let drop = [-1, -2].iter().all(|&dy| air(aside.add(0, dy, 0)));
          assert!(!(free && drop), "g {g}: a fall beside {p:?}: {aside:?}");
        }
      }
    }
  }

  #[test]
  fn r627_the_blocks_are_the_same_in_any_order_of_chunks() {
    // The second world gets its chunks in the other order, and stone in the
    // box of the tower before that, which the writer has to clear.
    let plan = plan_at(200);
    let first = world_of(&plan);
    let content = Content::get();
    let heights = DimensionHeights::OVERWORLD;
    let mut second =
      World::new_in(DimensionType::OVERWORLD, 1, Rng::new(1), content);
    for x in -4..=4 {
      for z in -4..=4 {
        second.insert_chunk(Chunk::new(ChunkPos::new(x, z), heights));
      }
    }
    let rock = BlockKind::Rock(RockKind::Granite);
    let stone = content.blocks.default_state(rock);
    let whole = tower_of(&plan).bounds();
    for p in whole.cells().filter(|p| (p.x + p.y + p.z) % 5 == 0) {
      second
        .set_block(p, stone, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    }
    let writer = StrongholdWriter::new(content);
    for x in (-3..=3).rev() {
      for z in (-3..=3).rev() {
        let pos = ChunkPos::new(x, z);
        let mut region = second.take_region(pos).expect("nine chunks");
        writer.write(&mut region, &plan, heights);
        second.put_region(region);
      }
    }
    let mut blocks = 0;
    for p in whole.cells() {
      assert_eq!(first.block(p), second.block(p), "{p:?}");
      blocks += usize::from(plan.role_at(p) != Some(StrongholdRole::Air));
    }
    assert!(blocks > 20_000, "only {blocks} blocks");
  }

  #[test]
  fn r627_the_cost_of_the_tall_rows() {
    // What the rows over the plan's table cost, for stronghold_writer.rs:
    // the roles of the whole tower, and the first write of its worst chunk.
    let plan =
      StrongholdPlan::stronghold(&StrongholdSite::new(1, 0, (8, 8), 64));
    let over = plan.tower_over().expect("a tall tower");
    let start = Instant::now();
    let solid = over
      .cells()
      .filter(|&p| plan.role_at(p) != Some(StrongholdRole::Air))
      .count();
    let roles = start.elapsed().as_micros();
    println!("{} roles, {solid} blocks: {roles} us", over.volume());
    assert!(roles < 2_000_000, "{roles} microseconds");
    let content = Content::get();
    let heights = DimensionHeights::OVERWORLD;
    let mut world =
      World::new_in(DimensionType::OVERWORLD, 1, Rng::new(1), content);
    for x in -1..=1 {
      for z in -1..=1 {
        world.insert_chunk(Chunk::new(ChunkPos::new(x, z), heights));
      }
    }
    let writer = StrongholdWriter::new(content);
    let mut region =
      world.take_region(ChunkPos::new(0, 0)).expect("nine chunks");
    let start = Instant::now();
    let written = writer.write(&mut region, &plan, heights);
    let whole = start.elapsed().as_micros();
    println!("the worst chunk: {written} cells in {whole} us");
    assert!(whole < 60_000, "{whole} microseconds");
  }
}
