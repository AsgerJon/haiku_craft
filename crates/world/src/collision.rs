//! Collision boxes, sweeps, raycasts, and explosion exposure (Spec
//! 5.3.1, 5.6.2, 9.4); free functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockHit, FluidMode, MoveResult, World};
use haiku_content::{ShapeId, StateFlags, StateInfo};
use haiku_core::{Aabb, BlockPos, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shapes may rise this far above their cell (fence and wall
/// collision is 24 pixels, Spec 4.3 (L1555)), so the cells below an
/// area are searched too.
const TALL_SHAPE_REACH: i32 = 1;

/// Shrinks boxes before listing the cells they cover, so a box that
/// only touches a face does not reach into the next cell. Our own
/// tunable (R84).
const CELL_EPS: f64 = 1e-7;

/// A fully opaque cell suffocates (Spec 9.4 (L4034)); opacity 15, Spec
/// 1.7.1 (L293).
pub(crate) const OPAQUE: u8 = 15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The collision boxes meeting `area` (R27: unloaded chunks are full
/// cubes; outside the height range there is nothing).
pub(crate) fn collisions(w: &World, area: Aabb) -> Vec<Aabb> {
  let mut out = Vec::new();
  let (lo, hi) = cells(area);
  for x in lo.x..=hi.x {
    for z in lo.z..=hi.z {
      for y in (lo.y - TALL_SHAPE_REACH)..=hi.y {
        let p = BlockPos::new(x, y, z);
        let Some(s) = w.block(p) else {
          let cube = unit(p);
          if cube.intersects(&area) {
            out.push(cube);
          }
          continue;
        };
        let info = w.content().blocks.info(s);
        for b in shapes(w, info.collision, p) {
          if b.intersects(&area) {
            out.push(b);
          }
        }
      }
    }
  }
  out
}

/// Sweeps `aabb` by `motion`: Y first, then the larger horizontal
/// axis; on a horizontal hit while landing, tries stepping up by
/// `step_height`, cut by any box met along the motion, and keeps the
/// longer horizontal move (Spec 5.3.1 (L1938)).
pub(crate) fn move_aabb(
  w: &World,
  aabb: Aabb,
  motion: Vec3,
  step_height: f64,
) -> MoveResult {
  let boxes = collisions(w, aabb.expand_towards(motion));
  let flat = sweep(&boxes, aabb, motion);
  let landing = flat.hit_y && motion.y < 0.0;
  if step_height <= 0.0 || !(flat.hit_x || flat.hit_z) || !landing {
    return flat;
  }
  let reach = Vec3::new(motion.x, step_height, motion.z);
  let boxes = collisions(w, aabb.expand_towards(reach));
  // The raise is cut by every box the body passes under on the way
  // across, not only by boxes already over its footprint. Otherwise a
  // ceiling one cell ahead stops the step (Spec 4.3 (L1560), 9.1.2
  // (L3938)).
  let ahead = aabb.expand_towards(Vec3::new(motion.x, 0.0, motion.z));
  let up = boxes.iter().fold(step_height, |dy, b| b.clip_y(&ahead, dy));
  let raised = aabb.offset(Vec3::new(0.0, up, 0.0));
  let across = sweep(&boxes, raised, Vec3::new(motion.x, 0.0, motion.z));
  let moved = raised.offset(across.motion);
  let down = boxes.iter().fold(-up, |dy, b| b.clip_y(&moved, dy));
  let stepped = Vec3::new(across.motion.x, up + down, across.motion.z);
  if stepped.horizontal_length() > flat.motion.horizontal_length() {
    MoveResult {
      motion: stepped,
      on_ground: true,
      hit_x: across.hit_x,
      hit_y: true,
      hit_z: across.hit_z,
    }
  } else {
    flat
  }
}

/// One sweep through `boxes` without stepping.
fn sweep(boxes: &[Aabb], aabb: Aabb, motion: Vec3) -> MoveResult {
  let dy = boxes.iter().fold(motion.y, |d, b| b.clip_y(&aabb, d));
  let mut moved = aabb.offset(Vec3::new(0.0, dy, 0.0));
  let mut dx = motion.x;
  let mut dz = motion.z;
  if motion.x.abs() >= motion.z.abs() {
    dx = boxes.iter().fold(dx, |d, b| b.clip_x(&moved, d));
    moved = moved.offset(Vec3::new(dx, 0.0, 0.0));
    dz = boxes.iter().fold(dz, |d, b| b.clip_z(&moved, d));
  } else {
    dz = boxes.iter().fold(dz, |d, b| b.clip_z(&moved, d));
    moved = moved.offset(Vec3::new(0.0, 0.0, dz));
    dx = boxes.iter().fold(dx, |d, b| b.clip_x(&moved, d));
  }
  MoveResult {
    motion: Vec3::new(dx, dy, dz),
    on_ground: dy != motion.y && motion.y < 0.0,
    hit_x: dx != motion.x,
    hit_y: dy != motion.y,
    hit_z: dz != motion.z,
  }
}

/// The first outline or fluid met from `from` to `to`; a ray reaching
/// an unloaded chunk stops there without a hit.
pub(crate) fn raycast(
  w: &World,
  from: Vec3,
  to: Vec3,
  fluids: FluidMode,
) -> Option<BlockHit> {
  let mut found = None;
  traverse(from, to, |p| {
    let Some(s) = w.block(p) else {
      return true;
    };
    let info = w.content().blocks.info(s);
    let mut boxes = shapes(w, info.outline, p);
    if let Some(f) = fluid_box(info, fluids, p) {
      boxes.push(f);
    }
    let best = boxes
      .iter()
      .filter_map(|b| b.ray(from, to))
      .min_by(|a, b| a.0.total_cmp(&b.0));
    match best {
      Some((t, face)) => {
        found = Some(BlockHit {
          pos: p,
          face,
          point: from + (to - from) * t,
        });
        true
      }
      None => false,
    }
  });
  found
}

/// Whether `aabb` overlaps an opaque full cube (Spec 9.4).
pub(crate) fn is_in_wall(w: &World, aabb: Aabb) -> bool {
  let (lo, hi) = cells(aabb);
  for x in lo.x..=hi.x {
    for y in lo.y..=hi.y {
      for z in lo.z..=hi.z {
        let p = BlockPos::new(x, y, z);
        let Some(info) = w.info_at(p) else {
          continue;
        };
        let wall = info.flags.contains(StateFlags::FULL_CUBE)
          && info.opacity >= OPAQUE;
        if wall && unit(p).intersects(&aabb) {
          return true;
        }
      }
    }
  }
  false
}

/// The fraction of rays from points spread over `target` to `center`
/// that no collision box blocks (Spec 5.6.2 step 3 (L2094)); the grid
/// step on each axis is 1 / (2 x size + 1) of the box (APPROX).
pub(crate) fn exposure(w: &World, center: Vec3, target: Aabb) -> f32 {
  let size = target.max - target.min;
  let step = |s: f64| 1.0 / (s * 2.0 + 1.0);
  let (sx, sy, sz) = (step(size.x), step(size.y), step(size.z));
  let count = |s: f64| (1.0 / s).floor() as u32;
  let (nx, ny, nz) = (count(sx), count(sy), count(sz));
  let mut clear = 0_u32;
  let mut total = 0_u32;
  for i in 0..=nx {
    for j in 0..=ny {
      for k in 0..=nz {
        let p = Vec3::new(
          target.min.x + size.x * (f64::from(i) * sx).min(1.0),
          target.min.y + size.y * (f64::from(j) * sy).min(1.0),
          target.min.z + size.z * (f64::from(k) * sz).min(1.0),
        );
        total += 1;
        if !blocked(w, p, center) {
          clear += 1;
        }
      }
    }
  }
  clear as f32 / total as f32
}

/// Whether a collision box (or an unloaded chunk) lies between `from`
/// and `to`.
fn blocked(w: &World, from: Vec3, to: Vec3) -> bool {
  let mut hit = false;
  traverse(from, to, |p| {
    let Some(s) = w.block(p) else {
      hit = true;
      return true;
    };
    let info = w.content().blocks.info(s);
    hit = shapes(w, info.collision, p)
      .iter()
      .any(|b| b.ray(from, to).is_some() || b.contains(from));
    hit
  });
  hit
}

/// Visits the cells the segment from `from` to `to` passes, in order,
/// until `stop` returns true.
fn traverse(from: Vec3, to: Vec3, mut stop: impl FnMut(BlockPos) -> bool) {
  let d = to - from;
  let mut cell = BlockPos::containing(from);
  let end = BlockPos::containing(to);
  let axis = |o: f64, dv: f64, c: i32| -> (i32, f64, f64) {
    if dv > 0.0 {
      (1, (f64::from(c) + 1.0 - o) / dv, 1.0 / dv)
    } else if dv < 0.0 {
      (-1, (f64::from(c) - o) / dv, -1.0 / dv)
    } else {
      (0, f64::INFINITY, f64::INFINITY)
    }
  };
  let (sx, mut tx, dx) = axis(from.x, d.x, cell.x);
  let (sy, mut ty, dy) = axis(from.y, d.y, cell.y);
  let (sz, mut tz, dz) = axis(from.z, d.z, cell.z);
  let limit = (end.x - cell.x).abs()
    + (end.y - cell.y).abs()
    + (end.z - cell.z).abs()
    + 1;
  for _ in 0..=limit {
    if stop(cell) || cell == end {
      return;
    }
    let t = tx.min(ty).min(tz);
    if t > 1.0 {
      return;
    }
    if t == tx {
      cell = cell.add(sx, 0, 0);
      tx += dx;
    } else if t == ty {
      cell = cell.add(0, sy, 0);
      ty += dy;
    } else {
      cell = cell.add(0, 0, sz);
      tz += dz;
    }
  }
}

/// The world boxes of shape `id` at cell `p`.
fn shapes(w: &World, id: ShapeId, p: BlockPos) -> Vec<Aabb> {
  let o = corner(p);
  w.content()
    .blocks
    .shape(id)
    .iter()
    .map(|b| b.offset(o))
    .collect()
}

/// The fluid box of a cell when `mode` stops at it.
fn fluid_box(
  info: &StateInfo,
  mode: FluidMode,
  p: BlockPos,
) -> Option<Aabb> {
  let f = info.fluid?;
  let hit = match mode {
    FluidMode::Ignore => false,
    FluidMode::SourcesOnly => f.is_source(),
    FluidMode::Any => true,
  };
  if !hit {
    return None;
  }
  let o = corner(p);
  Some(Aabb::new(o, o + Vec3::new(1.0, f64::from(f.height()), 1.0)))
}

/// The low corner of cell `p`.
fn corner(p: BlockPos) -> Vec3 {
  Vec3::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
}

/// The unit cube of cell `p`.
fn unit(p: BlockPos) -> Aabb {
  let o = corner(p);
  Aabb::new(o, o + Vec3::new(1.0, 1.0, 1.0))
}

/// The first and last cells a box covers.
fn cells(b: Aabb) -> (BlockPos, BlockPos) {
  let eps = Vec3::new(CELL_EPS, CELL_EPS, CELL_EPS);
  (
    BlockPos::containing(b.min + eps),
    BlockPos::containing(b.max - eps),
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use haiku_content::{BlockKind, RockKind};
  use haiku_core::Direction;

  fn top() -> f64 {
    f64::from(SURFACE + 1)
  }

  fn body(x: f64, y: f64, z: f64) -> Aabb {
    Aabb::of_body(Vec3::new(x, y, z), 0.6, 1.8)
  }

  #[test]
  fn spec_5_3_1_a_falling_body_lands_on_the_ground() {
    let w = flat_world();
    let b = body(0.5, top() + 0.05, 0.5);
    let r = w.move_aabb(b, Vec3::new(0.0, -0.5, 0.0), 0.6);
    assert!(r.on_ground && r.hit_y);
    assert!((r.motion.y + 0.05).abs() < 1e-9, "{:?}", r.motion);
  }

  #[test]
  fn spec_5_3_1_step_height_climbs_a_slab_but_not_a_block() {
    let mut w = flat_world();
    put_kind(
      &mut w,
      BlockPos::new(1, SURFACE + 1, 0),
      BlockKind::RockSlab(RockKind::Stone),
    );
    let b = body(0.5, top(), 0.5);
    let r = w.move_aabb(b, Vec3::new(0.5, -0.08, 0.0), 0.6);
    assert!(r.motion.x > 0.49, "{:?}", r.motion);
    assert!((r.motion.y - 0.5).abs() < 1e-9);
    put_kind(
      &mut w,
      BlockPos::new(1, SURFACE + 1, 0),
      BlockKind::Rock(RockKind::Stone),
    );
    let r = w.move_aabb(b, Vec3::new(0.5, -0.08, 0.0), 0.6);
    assert!(r.hit_x);
    assert!(r.motion.x < 0.21, "{:?}", r.motion);
  }

  #[test]
  fn issue_collision_farmland_steps_into_a_two_block_room() {
    // Farmland (15 high, Spec 4.3 L1560) beside a full block, with two
    // blocks of air above the block and a ceiling after them.
    let mut w = flat_world();
    let base = SURFACE + 1;
    put_kind(&mut w, BlockPos::new(0, base, 0), BlockKind::Farmland);
    put_kind(
      &mut w,
      BlockPos::new(1, base, 0),
      BlockKind::Rock(RockKind::Stone),
    );
    put_kind(
      &mut w,
      BlockPos::new(1, base + 3, 0),
      BlockKind::Rock(RockKind::Stone),
    );
    let feet = top() + 15.0 / 16.0;
    let b = body(0.7, feet, 0.5);
    let r = w.move_aabb(b, Vec3::new(0.1, -0.08, 0.0), 0.6);
    assert!(!r.hit_x, "{:?}", r.motion);
    assert!((r.motion.x - 0.1).abs() < 1e-9, "{:?}", r.motion);
    assert!((r.motion.y - 1.0 / 16.0).abs() < 1e-9, "{:?}", r.motion);
    assert!(r.on_ground);
  }

  #[test]
  fn r27_unloaded_chunks_collide_as_solid() {
    let w = flat_world();
    let far = Aabb::new(
      Vec3::new(1_000.0, 100.0, 0.0),
      Vec3::new(1_001.0, 101.0, 1.0),
    );
    assert!(!w.collisions(far).is_empty());
    let sky =
      Aabb::new(Vec3::new(0.0, 100.0, 0.0), Vec3::new(1.0, 101.0, 1.0));
    assert!(w.collisions(sky).is_empty());
  }

  #[test]
  fn raycast_hits_the_top_face_and_fluids_by_mode() {
    let mut w = flat_world();
    let from = Vec3::new(0.5, top() + 3.0, 0.5);
    let to = Vec3::new(0.5, top() - 3.0, 0.5);
    let hit = w.raycast(from, to, FluidMode::Ignore).expect("ground");
    assert_eq!(hit.pos, BlockPos::new(0, SURFACE, 0));
    assert_eq!(hit.face, Direction::Up);
    assert!((hit.point.y - top()).abs() < 1e-9);
    put_kind(&mut w, BlockPos::new(0, SURFACE + 1, 0), BlockKind::Water);
    let through = w.raycast(from, to, FluidMode::Ignore).expect("ground");
    assert_eq!(through.pos, BlockPos::new(0, SURFACE, 0));
    let water = w.raycast(from, to, FluidMode::SourcesOnly).expect("water");
    assert_eq!(water.pos, BlockPos::new(0, SURFACE + 1, 0));
  }

  #[test]
  fn raycast_misses_in_open_air() {
    let w = flat_world();
    let from = Vec3::new(0.5, top() + 3.0, 0.5);
    let to = Vec3::new(8.5, top() + 3.0, 0.5);
    assert_eq!(w.raycast(from, to, FluidMode::Any), None);
  }

  #[test]
  fn spec_9_4_inside_stone_is_in_a_wall() {
    let w = flat_world();
    let eyes = Aabb::new(
      Vec3::new(0.4, top() - 2.0, 0.4),
      Vec3::new(0.6, top() - 1.8, 0.6),
    );
    assert!(w.is_in_wall(eyes));
    let air = eyes.offset(Vec3::new(0.0, 5.0, 0.0));
    assert!(!w.is_in_wall(air));
  }

  #[test]
  fn spec_5_6_2_exposure_is_the_clear_ray_fraction() {
    let mut w = flat_world();
    let center = Vec3::new(0.5, top() + 0.5, 0.5);
    let target = body(5.5, top(), 0.5);
    assert_eq!(w.explosion_exposure(center, target), 1.0);
    for y in 0..4 {
      for z in -2..=2 {
        put_kind(
          &mut w,
          BlockPos::new(3, SURFACE + 1 + y, z),
          BlockKind::Rock(RockKind::Stone),
        );
      }
    }
    assert_eq!(w.explosion_exposure(center, target), 0.0);
  }
}
