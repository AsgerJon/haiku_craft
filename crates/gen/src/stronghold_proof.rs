//! Proofs on blocks written by the real writer into a test world: every
//! flight is walked down and up by a body with the physics of the game,
//! and the central zone of every arena is measured with the light engine
//! (R544).
//!
//! The world is empty but for what the writer writes: no terrain and no
//! caves. A site is written by `StrongholdWriter` chunk by chunk, as the
//! generator does, so the blocks are the blocks of the game; the walk is
//! `World::move_aabb` with the step height of 0.6 of the player and of
//! every creature (a creature cannot jump), and the light is the world's
//! own `process_light`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, DimensionHeights, DimensionType, Direction, Rng,
  Vec3,
};
use haiku_world::{Chunk, SetBlockFlags, World};

use crate::plan_part::PlanPart;
use crate::point_kind::PointKind;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::StrongholdSite;
use crate::stronghold_writer::StrongholdWriter;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the body of the player and of the creatures of the game.
pub(crate) const BODY_WIDTH: f64 = 0.6;

/// The height of the body of the player.
pub(crate) const BODY_HEIGHT: f64 = 1.8;

/// The step height of the player and of the creatures: they climb 0.6 of
/// a block and no more, and a creature cannot jump.
pub(crate) const STEP: f64 = 0.6;

/// The cells a tick of the walk moves the body.
const PACE: f64 = 0.1;

/// The least block light on a standing cell of a central zone (R544).
const ZONE_LIGHT: u8 = 12;

/// The least block light on a standing cell of an arena that is won.
const WON_LIGHT: u8 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One flight: a run of stairs of one facing, each one lower than the one
/// before, from the top cell down.
struct Flight {
  /// The stair cells, the top one first.
  cells: Vec<BlockPos>,
  /// The direction of going down.
  facing: Direction,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The world with `plan` written into it, as the generator writes it:
/// empty chunks that cover the plan's box and one ring more, and the
/// writer's cells of every chunk the box meets.
pub(crate) fn world_of(plan: &StrongholdPlan) -> World {
  let (dimension, heights) = if plan.is_sanctuary() {
    (DimensionType::NETHER, DimensionHeights::NETHER)
  } else {
    (DimensionType::OVERWORLD, DimensionHeights::OVERWORLD)
  };
  let content = Content::get();
  let mut world = World::new_in(dimension, 1, Rng::new(1), content);
  let b = plan.bounds();
  let span = |a: usize| {
    b.lo[a].div_euclid(16)..=b.hi[a].div_euclid(16)
  };
  for cx in span(0).start() - 1..=span(0).end() + 1 {
    for cz in span(2).start() - 1..=span(2).end() + 1 {
      world.insert_chunk(Chunk::new(ChunkPos::new(cx, cz), heights));
    }
  }
  let writer = StrongholdWriter::new(content);
  for cx in span(0) {
    for cz in span(2) {
      let pos = ChunkPos::new(cx, cz);
      let mut region = world.take_region(pos).expect("nine chunks");
      writer.write(&mut region, plan, heights);
      world.put_region(region);
    }
  }
  if plan.is_sanctuary() {
    // The bedrock roof of the Nether under the plinth.
    let bedrock = content.blocks.default_state(BlockKind::Bedrock);
    for x in b.lo[0] - 8..=b.hi[0] + 8 {
      for z in b.lo[2] - 8..=b.hi[2] + 8 {
        let at = BlockPos::new(x, b.lo[1] - 1, z);
        world
          .set_block(at, bedrock, SetBlockFlags::RAW)
          .expect("a loaded cell");
      }
    }
  }
  for cx in span(0) {
    for cz in span(2) {
      world.finish_chunk(ChunkPos::new(cx, cz));
    }
  }
  world
}

/// Opens every ward of `plan` in `world`, as the record does for a
/// holder of every credit.
fn open_wards(world: &mut World, plan: &StrongholdPlan) {
  for b in plan.boxes_of(PlanPart::Ward) {
    for p in b.area.cells() {
      world
        .set_block(p, BlockStateId::AIR, SetBlockFlags::RAW)
        .expect("a loaded cell");
    }
  }
}

/// Every cell of `plan`: its table, and the tower over it (R627).
fn cells_of(plan: &StrongholdPlan) -> impl Iterator<Item = BlockPos> {
  let over = plan.tower_over().into_iter().flat_map(|b| b.cells());
  plan.bounds().cells().chain(over)
}

/// The flights of `plan`: every maximal run of stairs of one facing in
/// which each stair lies one cell ahead of the one before and one lower.
fn flights(plan: &StrongholdPlan) -> Vec<Flight> {
  let stair = |p: BlockPos, facing: Direction| {
    plan.role_at(p) == Some(StrongholdRole::Stair { facing })
  };
  let mut out = Vec::new();
  for p in cells_of(plan) {
    let Some(StrongholdRole::Stair { facing }) = plan.role_at(p) else {
      continue;
    };
    if stair(p.offset(facing.opposite()).add(0, 1, 0), facing) {
      continue;
    }
    let mut cells = vec![p];
    loop {
      let next = cells[cells.len() - 1].offset(facing).add(0, -1, 0);
      if !stair(next, facing) {
        break;
      }
      cells.push(next);
    }
    out.push(Flight { cells, facing });
  }
  out
}

/// The feet level of a body that is let fall from `from` over the middle
/// of the cell `(x, z)`, or `None` when it finds no floor.
fn settle(world: &World, at: (f64, f64, f64)) -> Option<f64> {
  let mut body = Aabb::of_body(
    Vec3::new(at.0, at.1, at.2),
    BODY_WIDTH,
    BODY_HEIGHT,
  );
  for _ in 0..400 {
    let r = world.move_aabb(body, Vec3::new(0.0, -PACE, 0.0), STEP);
    body = body.offset(r.motion);
    if r.on_ground {
      return Some(body.min.y);
    }
  }
  None
}

/// The cell that the middle of the feet of `body` is in.
fn cell_of(body: &Aabb) -> BlockPos {
  BlockPos::new(
    ((body.min.x + body.max.x) / 2.0).floor() as i32,
    (body.min.y + 1e-6).floor() as i32,
    ((body.min.z + body.max.z) / 2.0).floor() as i32,
  )
}

/// What a walk found.
pub(crate) enum Walked {
  /// The body arrived at the end and stands at this feet level, having
  /// climbed no more than this in one tick.
  Arrived(f64, f64),
  /// The body was stopped, at this feet level, after this many cells,
  /// at the cell in front of which it stands.
  Stopped(f64, f64, BlockPos),
}

/// Walks a body from the middle of the cell `from` to the middle of the
/// cell `to` on the same line of cells, `PACE` cells a tick with a fall
/// of `PACE` a tick, with the step height of the game and no jump.
pub(crate) fn walk(
  world: &World,
  from: BlockPos,
  to: BlockPos,
  feet: f64,
) -> Walked {
  let centre = |c: i32| f64::from(c) + 0.5;
  let mut body = Aabb::of_body(
    Vec3::new(centre(from.x), feet, centre(from.z)),
    BODY_WIDTH,
    BODY_HEIGHT,
  );
  let goal = (centre(to.x), centre(to.z));
  let dist = ((goal.0 - centre(from.x)).abs()
    + (goal.1 - centre(from.z)).abs())
    .max(1.0);
  let (mut climbed, mut still) = (0.0_f64, 0);
  let mut done = 0.0;
  for _ in 0..((dist / PACE) as usize * 6 + 200) {
    let here = (
      (body.min.x + body.max.x) / 2.0,
      (body.min.z + body.max.z) / 2.0,
    );
    let (dx, dz) = (goal.0 - here.0, goal.1 - here.1);
    let left = dx.abs() + dz.abs();
    if left < 1e-6 {
      break;
    }
    let scale = PACE.min(left) / left;
    let motion = Vec3::new(dx * scale, -PACE, dz * scale);
    let r = world.move_aabb(body, motion, STEP);
    let before = body.min.y;
    body = body.offset(r.motion);
    climbed = climbed.max(body.min.y - before);
    done += r.motion.x.abs() + r.motion.z.abs();
    if r.motion.x.abs() + r.motion.z.abs() < 1e-9 {
      still += 1;
      if still > 20 {
        return Walked::Stopped(body.min.y, done, cell_of(&body));
      }
    } else {
      still = 0;
    }
  }
  let end = settle(world, (goal.0, body.min.y + 0.05, goal.1))
    .expect("a floor under the end of a walk");
  let here = (
    (body.min.x + body.max.x) / 2.0,
    (body.min.z + body.max.z) / 2.0,
  );
  if (here.0 - goal.0).abs() + (here.1 - goal.1).abs() < 1e-3 {
    Walked::Arrived(end, climbed)
  } else {
    Walked::Stopped(body.min.y, done, cell_of(&body))
  }
}

/// The roles of the cells before a body in `at` that walks toward `to`,
/// for the message of a stopped walk.
fn near(
  plan: &StrongholdPlan,
  at: BlockPos,
  to: Direction,
) -> Vec<Option<StrongholdRole>> {
  let ahead = at.offset(to);
  [-1, 0, 1, 2]
    .iter()
    .map(|&dy| plan.role_at(ahead.add(0, dy, 0)))
    .collect()
}

/// Whether a body may stand in the plan's cell `p`: air, an open gate or
/// ward, or water.
fn free(plan: &StrongholdPlan, p: BlockPos) -> bool {
  matches!(
    plan.role_at(p),
    Some(
      StrongholdRole::Air
        | StrongholdRole::Gate { .. }
        | StrongholdRole::Ward { .. }
        | StrongholdRole::Water
    )
  )
}

/// What `walk_all` did with the flights of a plan.
struct Walks {
  /// The flights walked from the floor above to the floor below and back.
  walked: usize,
  /// The flights that end in a wall or a block of cover: walked from the
  /// floor above to the bottom stair and back.
  dead_ends: usize,
  /// The flights left out, a lane that a pilaster, a fire or a column
  /// of the room closes.
  skipped: usize,
}

/// Walks every flight of `plan` down and up in `world`.
///
/// A flight is walked from the floor beside its top stair to the floor
/// beside its bottom stair and back. A flight whose bottom stair lies
/// against a wall (the ramp of an arena against a ledge; since R629 no
/// other) is walked to the middle of its bottom stair and back. A lane that
/// something of the room stands over, or in front of, is skipped, but every
/// row of lanes must have one lane that is walked.
///
/// # Panics
///
/// When a flight's top stair is not in the layer of the floor beside it,
/// its bottom stair does not stand on the floor below it, or a body of
/// the player's size with the step height of 0.6 cannot walk it in
/// either direction or meets a rise of more than half a block.
fn walk_all(world: &World, plan: &StrongholdPlan) -> Walks {
  let mut out = Walks {
    walked: 0,
    dead_ends: 0,
    skipped: 0,
  };
  // The lanes walked in each row of flights, and the lanes left out for
  // a reason other than a wall at the bottom.
  let mut rows: HashMap<(i32, usize, i32), (usize, usize)> =
    HashMap::new();
  let all = flights(plan);
  let stairs: usize = all.iter().map(|f| f.cells.len()).sum();
  let count = cells_of(plan)
    .filter(|&p| {
      matches!(plan.role_at(p), Some(StrongholdRole::Stair { .. }))
    })
    .count();
  assert_eq!(stairs, count, "every stair belongs to one flight");
  for f in &all {
    let (top, last) = (f.cells[0], f.cells[f.cells.len() - 1]);
    let up_cell = top.offset(f.facing.opposite());
    let down_cell = last.offset(f.facing);
    let open = |p: BlockPos| free(plan, p) && free(plan, p.add(0, 1, 0));
    // The body is 1.8 high and stands on the high half of a stair, so
    // its head is three cells over the stair block as it steps on.
    let room = f
      .cells
      .iter()
      .all(|c| open(c.add(0, 1, 0)) && free(plan, c.add(0, 3, 0)));
    let along = match f.facing {
      Direction::East | Direction::West => top.x,
      _ => top.z,
    };
    let row = rows.entry((top.y, f.facing.index(), along)).or_default();
    let wall = !open(down_cell);
    if !open(up_cell.add(0, 1, 0)) || !room {
      out.skipped += 1;
      row.1 += 1;
      continue;
    }
    let name =
      format!("the flight {top:?} to {last:?} facing {:?}", f.facing);
    let centre = |c: BlockPos| (f64::from(c.x) + 0.5, f64::from(c.z) + 0.5);
    let above = |c: BlockPos, y: i32| {
      let (x, z) = centre(c);
      (x, f64::from(y) + 2.1, z)
    };
    let upper = settle(world, above(up_cell, top.y))
      .unwrap_or_else(|| panic!("{name}: no floor at its top"));
    // The rule of a flight: the top stair lies in the layer of the floor
    // beside it, so that the stair's top is the floor's top.
    assert!(
      (upper - f64::from(top.y + 1)).abs() < 1e-6,
      "{name}: the floor above is at {upper}, the top stair at {}",
      top.y
    );
    // The bottom stair stands on the floor below it: where it ends
    // against a wall there is a block under it, and where there is a
    // floor beside it, that floor's top is the stair's layer. (The
    // flights of the Well hang in its channel, like its landings.)
    if wall {
      let under = last.add(0, -1, 0);
      let solid = match plan.role_at(under) {
        Some(role) => role.is_floor(),
        None => world.block(under) != Some(BlockStateId::AIR),
      };
      assert!(solid, "{name}: nothing under the bottom stair at {under:?}");
    }
    let (end, lower) = if wall {
      (last, f64::from(last.y + 1))
    } else {
      let lower = settle(world, above(down_cell, last.y))
        .unwrap_or_else(|| panic!("{name}: no floor at its bottom"));
      assert!(
        (lower - f64::from(last.y)).abs() < 1e-6,
        "{name}: the floor below is at {lower}, the bottom stair at {}",
        last.y
      );
      (down_cell, lower)
    };
    match walk(world, up_cell, end, upper) {
      Walked::Arrived(y, _) => assert!(
        (y - lower).abs() < 1e-6,
        "{name}: down, the body ends at {y}, not {lower}"
      ),
      Walked::Stopped(y, d, at) => panic!(
        "{name}: down, the body stops at {y} after {d} cells in {at:?}, \
         {:?}",
        near(plan, at, f.facing)
      ),
    }
    match walk(world, end, up_cell, lower) {
      Walked::Arrived(y, climbed) => {
        assert!(
          (y - upper).abs() < 1e-6,
          "{name}: up, the body ends at {y}, not {upper}"
        );
        assert!(
          climbed <= 0.5 + 1e-6,
          "{name}: a rise of {climbed} in one tick"
        );
      }
      Walked::Stopped(y, d, at) => panic!(
        "{name}: up, the body stops at {y} after {d} cells in {at:?}, {:?}",
        near(plan, at, f.facing.opposite())
      ),
    }
    row.0 += 1;
    if wall {
      out.dead_ends += 1;
    } else {
      out.walked += 1;
    }
  }
  // Every row of flights has a lane that was walked, whatever stands in
  // the others.
  let shut: Vec<_> = rows
    .iter()
    .filter(|(_, r)| r.0 == 0 && r.1 > 0)
    .collect();
  assert!(shut.is_empty(), "rows of flights with no lane walked: {shut:?}");
  out
}

/// The sites of the number of levels that `g` gives, one for each seed of
/// a search that adds an interior variant of an arena (0 to 2, of an arena
/// of a level) not yet drawn, at most `limit` of them. With `cover` the
/// search goes on until every variant of every arena of every level is
/// drawn once, whatever the number of sites.
///
/// # Panics
///
/// When `cover` is set and the first 400 seeds do not draw them all.
fn variant_sites(g: i32, limit: usize, cover: bool) -> Vec<StrongholdSite> {
  let mut seen: Vec<(u8, u8, u8)> = Vec::new();
  let mut sites = Vec::new();
  let levels = StrongholdSite::new(1, 0, (0, 0), g).levels;
  let total = usize::from(levels) * 9;
  for seed in 1..400_i64 {
    let site = StrongholdSite::new(seed, 0, (0, 0), g);
    let mut fresh = false;
    for n in 0..levels {
      let level = site.first_number() + n;
      for arena in 0..3_u8 {
        let key = (level, arena, site.arena_variant(level, arena));
        if !seen.contains(&key) {
          seen.push(key);
          fresh = true;
        }
      }
    }
    if fresh {
      sites.push(site);
    }
    let covered = seen.len() == total;
    if (cover && covered) || (!cover && sites.len() == limit) {
      break;
    }
  }
  assert!(!cover || seen.len() == total, "the search draws every variant");
  sites
}

/// The cells of the central zones of `plan` where a body may stand, with
/// the level and the arena: feet on air or in water, air over them, and
/// a floor under.
fn zone_cells(plan: &StrongholdPlan) -> Vec<(u8, u8, BlockPos)> {
  let mut out = Vec::new();
  for (part, arena) in [
    (PlanPart::FirstRank, 0),
    (PlanPart::SecondRank, 1),
    (PlanPart::Champion, 2),
  ] {
    for b in plan.boxes_of(part) {
      let zone = crate::plan_builder::PlanBuilder::central_zone(b);
      for p in zone.cells() {
        let air = |q: BlockPos| {
          matches!(
            plan.role_at(q),
            Some(StrongholdRole::Air | StrongholdRole::Gate { .. })
          )
        };
        let feet = air(p) || plan.role_at(p) == Some(StrongholdRole::Water);
        let floor = plan.role_at(p.add(0, -1, 0));
        let stands = floor.is_some_and(|r| r.is_floor());
        if feet && air(p.add(0, 1, 0)) && stands {
          out.push((b.level, arena, p));
        }
      }
    }
  }
  out
}

/// The cells of every standing place of an arena of `plan`, wherever it
/// lies in the arena.
fn arena_cells(plan: &StrongholdPlan) -> Vec<BlockPos> {
  let mut out = Vec::new();
  for part in [
    PlanPart::FirstRank,
    PlanPart::SecondRank,
    PlanPart::Champion,
  ] {
    for b in plan.boxes_of(part) {
      for p in b.area.cells() {
        let air = |q: BlockPos| {
          matches!(
            plan.role_at(q),
            Some(StrongholdRole::Air | StrongholdRole::Gate { .. })
          )
        };
        let floor = plan.role_at(p.add(0, -1, 0));
        let stands = floor.is_some_and(|r| r.is_floor());
        if air(p) && air(p.add(0, 1, 0)) && stands {
          out.push(p);
        }
      }
    }
  }
  out
}

/// Lights the world after a write: the engine runs to the end.
pub(crate) fn settle_light(world: &mut World) {
  while world.process_light(1 << 20) > 0 {}
}

/// Checks the light of the central zones of `plan` in `world`, which
/// must be at least `ZONE_LIGHT`, and returns the number of cells read.
fn check_zones(world: &World, plan: &StrongholdPlan, when: &str) -> usize {
  let cells = zone_cells(plan);
  let mut dark = Vec::new();
  for &(level, arena, p) in &cells {
    let l = world.block_light(p).expect("a loaded cell");
    if l < ZONE_LIGHT {
      dark.push((level, arena, p, l));
    }
  }
  assert!(
    dark.is_empty(),
    "{when}: {} dark cells of {}, first {:?}",
    dark.len(),
    cells.len(),
    &dark[..dark.len().min(4)]
  );
  cells.len()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use super::*;

  #[test]
  fn r544_every_flight_of_a_stronghold_is_walked_down_and_up() {
    // Five levels and three: the Well stair and its landings, the corner
    // stair rooms, the reward stair and the tunnel, the last flight, the
    // dais steps and the ramps of the arenas, and the stair of the tower
    // (R627).
    for (g, min) in [(70, 400), (20, 200)] {
      let site = StrongholdSite::new(7, 0, (0, 0), g);
      let plan = StrongholdPlan::stronghold(&site);
      let mut world = world_of(&plan);
      open_wards(&mut world, &plan);
      let w = walk_all(&world, &plan);
      println!(
        "g {g}: {} flights walked, {} against a wall, {} skipped",
        w.walked, w.dead_ends, w.skipped
      );
      let met = w.walked + w.dead_ends;
      assert!(met > min, "only {met} flights walked");
      assert!(w.skipped < w.walked / 4, "{} skipped", w.skipped);
    }
  }

  #[test]
  fn r544_the_steps_of_the_sanctuary_are_walked_down_and_up() {
    let plan =
      StrongholdPlan::sanctuary(&StrongholdSite::new(7, 0, (0, 0), 70));
    let world = world_of(&plan);
    let w = walk_all(&world, &plan);
    let (walked, skipped) = (w.walked + w.dead_ends, w.skipped);
    // R629: two rings of steps in the bays between the columns, of 7, 15
    // and 7 lanes, on each side but the west, which lacks the bay behind
    // the anchors, and the four of 9 round the End portal. No column
    // stands before a step any more; before, 16 lanes led to one.
    let plinth = 4 * (7 + 15 + 7) - 7;
    assert_eq!(walked + skipped, plinth + 4 * 9, "every step is met");
    assert_eq!(skipped, 0, "nothing stands before a step");
  }

  #[test]
  fn r544_the_walk_stops_at_a_flight_that_lies_one_block_too_low() {
    // The sentinel: the walk that proves the rule must fail on the fault
    // it was written for. A flight of the Well stair is let down one
    // block, as it was before R544, and a body can no longer climb it.
    let plan =
      StrongholdPlan::stronghold(&StrongholdSite::new(7, 0, (0, 0), 70));
    let mut world = world_of(&plan);
    open_wards(&mut world, &plan);
    let all = flights(&plan);
    let f = all
      .iter()
      .find(|f| f.cells.len() == 4 && f.cells[0].y > 60)
      .expect("a flight of the first turn");
    let up_cell = f.cells[0].offset(f.facing.opposite());
    let down_cell = f.cells[3].offset(f.facing);
    let above = |c: BlockPos, y: i32| {
      (f64::from(c.x) + 0.5, f64::from(y) + 2.1, f64::from(c.z) + 0.5)
    };
    let upper = settle(&world, above(up_cell, f.cells[0].y)).expect("floor");
    let lower =
      settle(&world, above(down_cell, f.cells[3].y)).expect("floor");
    assert!(matches!(
      walk(&world, down_cell, up_cell, lower),
      Walked::Arrived(y, _) if (y - upper).abs() < 1e-6
    ));
    for &c in &f.cells {
      let state = world.block(c).expect("loaded");
      world
        .set_block(c, BlockStateId::AIR, SetBlockFlags::RAW)
        .expect("loaded");
      world
        .set_block(c.add(0, -1, 0), state, SetBlockFlags::RAW)
        .expect("loaded");
    }
    assert!(
      matches!(walk(&world, down_cell, up_cell, lower), Walked::Stopped(..)),
      "a full block is a wall to a creature"
    );
  }

  #[test]
  fn r544_the_centre_of_every_arena_is_lit_to_12_with_any_interior() {
    // The sites of the three numbers of levels that between them draw
    // every variant of every arena. For each, the world is written, and
    // the engine's block light is read in the central zone of every arena
    // before a fight, with the gates closed in a fight, and after the
    // arenas are won (all lamps lit), when every standing cell of every
    // arena has 8.
    let content = Content::get();
    let lamp = content.blocks.default_state(BlockKind::WardedLamp);
    let lit = content.blocks.with_value(lamp, PropertyKey::Lit, 1);
    let grate = content.blocks.default_state(BlockKind::WardedGrate);
    let mut checked = 0;
    let mut worlds = 0;
    for (g, limit, cover) in [(70, 0, true), (32, 2, false), (20, 2, false)]
    {
      for site in variant_sites(g, limit, cover) {
        let plan = StrongholdPlan::stronghold(&site);
        let mut world = world_of(&plan);
        settle_light(&mut world);
        worlds += 1;
        checked += check_zones(&world, &plan, "before a fight");
        // A fight: the gates of every arena are grates.
        let gates: Vec<BlockPos> = plan
          .boxes_of(PlanPart::Gate)
          .flat_map(|b| b.area.cells())
          .collect();
        for &p in &gates {
          world.set_block(p, grate, SetBlockFlags::DEFAULT).expect("loaded");
        }
        settle_light(&mut world);
        check_zones(&world, &plan, "in a fight");
        // Won: the gates open and every arena lamp is lit.
        for &p in &gates {
          world
            .set_block(p, BlockStateId::AIR, SetBlockFlags::DEFAULT)
            .expect("loaded");
        }
        for q in plan.points_of(PointKind::ArenaLamp) {
          world
            .set_block(q.pos, lit, SetBlockFlags::DEFAULT)
            .expect("loaded");
        }
        settle_light(&mut world);
        check_zones(&world, &plan, "after the win");
        let dark: Vec<BlockPos> = arena_cells(&plan)
          .into_iter()
          .filter(|&p| world.block_light(p).expect("loaded") < WON_LIGHT)
          .collect();
        assert!(
          dark.is_empty(),
          "g {g} site {}: {} cells under {WON_LIGHT} after the win, \
           first {:?}",
          site.seed,
          dark.len(),
          &dark[..dark.len().min(4)]
        );
      }
    }
    // The sentinel: the measure is live. In a site of the same kind, the
    // central lamps are taken out, and the zones are dark.
    let site = StrongholdSite::new(7, 0, (0, 0), 70);
    let plan = StrongholdPlan::stronghold(&site);
    let mut world = world_of(&plan);
    let brick = content.blocks.default_state(BlockKind::WardedStoneBricks);
    for q in plan.points_of(PointKind::CentralLamp) {
      world
        .set_block(q.pos, brick, SetBlockFlags::DEFAULT)
        .expect("loaded");
    }
    for q in plan.points_of(PointKind::ArenaLamp) {
      world
        .set_block(q.pos, lit, SetBlockFlags::DEFAULT)
        .expect("loaded");
    }
    settle_light(&mut world);
    let zone = zone_cells(&plan);
    let light = |p: BlockPos| world.block_light(p).expect("loaded");
    let dim = zone.iter().filter(|c| light(c.2) < ZONE_LIGHT).count();
    assert!(dim * 2 > zone.len(), "{dim} of {} cells dim", zone.len());
    println!("{worlds} worlds, {checked} cells of the zones read");
    assert!(checked > 5_000, "only {checked} cells of the zones");
  }

  #[test]
  fn r544_the_central_lamps_are_lit_lamps_named_by_the_plan() {
    let plan =
      StrongholdPlan::stronghold(&StrongholdSite::new(7, 0, (0, 0), 70));
    let content = Content::get();
    let world = world_of(&plan);
    let mut n = 0;
    for q in plan.points_of(PointKind::CentralLamp) {
      n += 1;
      assert_eq!(plan.role_at(q.pos), Some(StrongholdRole::Lamp));
      let state = world.block(q.pos).expect("loaded");
      assert_eq!(content.blocks.kind_of(state), BlockKind::WardedLamp);
      assert_eq!(
        content.blocks.value(state, PropertyKey::Lit),
        Some(1),
        "lit at generation"
      );
      assert!(q.slot / crate::point_kind::CENTRAL_LAMP_SLOTS < 3);
    }
    assert!(n >= 5 * 3 * 4, "{n} central lamps");
  }

  #[test]
  fn r544_the_cost_of_the_lamps_and_of_the_writer() {
    // Before R544 (the figures of stronghold_writer.rs): the worst chunk
    // 30,208 cells, first write 1.70 ms, again 1.40 ms, the plan about 63
    // ms, the sanctuary plan 4 ms. The same tests, run with this one on
    // the same machine, give the figures after.
    let site = StrongholdSite::new(1, 0, (8, 8), 70);
    let start = Instant::now();
    let plan = StrongholdPlan::stronghold(&site);
    let build = start.elapsed().as_micros();
    let central = plan.points_of(PointKind::CentralLamp).count();
    let rim = plan.points_of(PointKind::ArenaLamp).count();
    println!("plan {build} us, {central} central lamps, {rim} rim lamps");
    assert!(build < 2_000_000, "the plan took {build} microseconds");
  }
}
