//! Nether Portal frames: lighting, survival, and building one at an
//! arrival point (Spec 1.3.2, 1.3.3, 1.3.5, R249).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{Axis, BlockPos, DimensionType, Direction, PosSet};

use crate::block_updates::solid_face;
use crate::portal_frame::{along_of, offset, PortalFrame};
use crate::world::World;
use crate::world_event::WorldEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The narrowest opening, 2 cells (Spec 1.3.2 (L137)).
const MIN_WIDTH: i32 = 2;

/// The shortest opening, 3 cells (Spec 1.3.2 (L137)).
const MIN_HEIGHT: i32 = 3;

/// The widest and tallest opening, 21 cells (Spec 1.3.2 (L137)).
const MAX_SIDE: i32 = 21;

/// The most portal cells `is_warded_portal` walks: the largest opening,
/// 21 by 21 (Spec 1.3.2 (L137)).
const SURFACE_WALK: usize = (MAX_SIDE * MAX_SIDE) as usize;

/// How far from the arrival point a new portal's site is searched, in
/// blocks (Spec 1.3.5 (L158)).
const SITE_RADIUS: i32 = 16;

/// The lowest layer a forced portal stands on (Spec 1.3.5 (L158), the
/// minimum height 70 of L402; its use is inferred, APPROX R249).
const FORCED_MIN_Y: i32 = 70;

/// How far below the top of the travel layer a forced portal stays (Spec
/// 1.3.5 (L158), "kept below the top by a margin"; the value 10 is
/// APPROX, R249).
const FORCED_TOP_MARGIN: i32 = 10;

/// The interior of a built portal: 2 wide and 3 high, the smallest
/// (Spec 1.3.5 (L158)).
const BUILT_WIDTH: i32 = 2;

/// The interior height of a built portal (Spec 1.3.5 (L158)).
const BUILT_HEIGHT: i32 = 3;

/// The blocks of clear air over the platform of a built portal, 3 (the
/// playtest report of 2026-12-28, issue 7; R660).
const FOOTING_CLEARANCE: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Lights the frame around the empty cell `pos`, if it is a complete
/// Obsidian frame in a dimension that allows portals (Spec 1.3.2, 1.3.3).
/// The whole opening becomes Nether Portal blocks in one step, and a
/// `PortalLit` event names it.
pub(crate) fn light(w: &mut World, pos: BlockPos) -> Option<PortalFrame> {
  if !portals_allowed(&w.dimension) {
    return None;
  }
  let frame = [Axis::X, Axis::Z]
    .into_iter()
    .find_map(|axis| find_frame(w, pos, axis))?;
  fill(w, &frame);
  w.emit(WorldEvent::PortalLit { frame });
  Some(frame)
}

/// Whether frames light in dimension `d`: the Overworld and the Nether
/// only (Spec 1.3.2 (L140)).
fn portals_allowed(d: &DimensionType) -> bool {
  *d == DimensionType::OVERWORLD || *d == DimensionType::NETHER
}

/// The complete frame along `axis` whose opening holds `start`, or None.
///
/// The opening must hold only air and fire; an opening that already holds
/// portal blocks is not lit again (Spec 1.3.2 (L138, L139)). Every side,
/// the top, and the bottom must be Obsidian; the corners are not needed
/// (L137, inferred).
fn find_frame(
  w: &World,
  start: BlockPos,
  axis: Axis,
) -> Option<PortalFrame> {
  if !empty(w, start) {
    return None;
  }
  let along = along_of(axis);
  let back = along.opposite();
  let mut bottom = start;
  for _ in 0..MAX_SIDE {
    let below = bottom.offset(Direction::Down);
    if !empty(w, below) {
      break;
    }
    bottom = below;
  }
  if !obsidian(w, bottom.offset(Direction::Down)) {
    return None;
  }
  let mut left = bottom;
  for _ in 0..MAX_SIDE {
    let next = left.offset(back);
    if !(empty(w, next) && obsidian(w, next.offset(Direction::Down))) {
      break;
    }
    left = next;
  }
  if !obsidian(w, left.offset(back)) {
    return None;
  }
  let mut width = 1;
  while width <= MAX_SIDE {
    let next = offset(left, along, width);
    if !(empty(w, next) && obsidian(w, next.offset(Direction::Down))) {
      break;
    }
    width += 1;
  }
  if !(MIN_WIDTH..=MAX_SIDE).contains(&width)
    || !obsidian(w, offset(left, along, width))
  {
    return None;
  }
  let mut height = 0;
  while height <= MAX_SIDE {
    let row = offset(left, Direction::Up, height);
    if !(0..width).all(|i| empty(w, offset(row, along, i))) {
      break;
    }
    let sides = obsidian(w, row.offset(back))
      && obsidian(w, offset(row, along, width));
    if !sides {
      return None;
    }
    height += 1;
  }
  if !(MIN_HEIGHT..=MAX_SIDE).contains(&height) {
    return None;
  }
  let top = offset(left, Direction::Up, height);
  if !(0..width).all(|i| obsidian(w, offset(top, along, i))) {
    return None;
  }
  Some(PortalFrame {
    corner: left,
    axis,
    width,
    height,
  })
}

/// Whether the cell may lie in an opening being lit: air or fire.
fn empty(w: &World, pos: BlockPos) -> bool {
  matches!(w.kind_at(pos), Some(BlockKind::Air | BlockKind::Fire))
}

/// Whether the cell holds Obsidian, the only frame block (L135).
fn obsidian(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::Obsidian)
}

/// Writes portal blocks into every cell of `frame`'s opening, then runs
/// the neighbour updates once all of them stand.
fn fill(w: &mut World, frame: &PortalFrame) {
  let portal = w.state_of(BlockKind::NetherPortal);
  let s = w.with(portal, PropertyKey::HorizontalAxis, frame.axis_value());
  let cells = frame.cells();
  for &p in &cells {
    w.put_quiet(p, s);
  }
  w.notify(&cells);
}

/// Whether the portal block `s` at `pos` still stands: the cells above,
/// below, and to both sides along its axis hold a portal block, Obsidian
/// or Warded Obsidian (R531: the frame of the stronghold's portals, which
/// no tool breaks). A broken frame takes the whole surface with it, one
/// block after another (Spec 1.3.3 (L144)). Unloaded cells count as
/// standing.
pub(crate) fn portal_supported(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> bool {
  let axis = axis_of(w.value(s, PropertyKey::HorizontalAxis));
  let along = along_of(axis);
  [Direction::Up, Direction::Down, along, along.opposite()]
    .into_iter()
    .all(|d| match w.kind_at(pos.offset(d)) {
      None => true,
      Some(BlockKind::Obsidian | BlockKind::WardedObsidian) => true,
      Some(BlockKind::NetherPortal) => {
        let n = w.block(pos.offset(d)).expect("the kind was read");
        w.value(n, PropertyKey::HorizontalAxis) == axis_value(axis)
      }
      Some(_) => false,
    })
}

/// Whether the cell `pos` holds a portal block whose surface is framed
/// by Warded Obsidian anywhere, so that a blast leaves it standing (R531).
///
/// The stronghold's two portals are lit when the world is made and "can
/// not be put out" (design 13.3). A blast reads the resistance of a Nether
/// Portal block, -1 (L1763, R572), as 0, so without this rule a blast
/// would clear it, and the
/// portal block rule of `portal_supported` would then see a gap only
/// in a neighbour update. The surface is walked along the cells of the
/// same axis, at most `SURFACE_WALK` cells, and counts as warded when any
/// cell around it is Warded Obsidian. APPROX: the design asks only that
/// both portals cannot be put out; sparing the whole surface of a warded
/// frame, and no other portal, is the smallest change that does so.
pub(crate) fn is_warded_portal(w: &World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::NetherPortal {
    return false;
  }
  let axis = axis_of(w.value(s, PropertyKey::HorizontalAxis));
  let along = along_of(axis);
  // The queue keeps the walk in order; the set answers "seen before"
  // in constant time, so a large surface costs one visit per cell.
  let mut queue = vec![pos];
  let mut seen = PosSet::from_iter([pos]);
  let mut next = 0;
  while next < queue.len() && queue.len() <= SURFACE_WALK {
    let at = queue[next];
    next += 1;
    for d in [Direction::Up, Direction::Down, along, along.opposite()] {
      let n = at.offset(d);
      match w.kind_at(n) {
        Some(BlockKind::WardedObsidian) => return true,
        Some(BlockKind::NetherPortal) if seen.insert(n) => {
          queue.push(n);
        }
        _ => {}
      }
    }
  }
  false
}

/// The opening of the portal surface that holds `pos`, or None when no
/// portal block stands there (Spec 1.3.5: a found portal).
pub(crate) fn frame_at(w: &World, pos: BlockPos) -> Option<PortalFrame> {
  let s = w.block(pos)?;
  if w.kind_of(s) != BlockKind::NetherPortal {
    return None;
  }
  let axis = axis_of(w.value(s, PropertyKey::HorizontalAxis));
  let along = along_of(axis);
  let is_portal =
    |p: BlockPos| w.kind_at(p) == Some(BlockKind::NetherPortal);
  let mut corner = pos;
  while is_portal(corner.offset(Direction::Down)) {
    corner = corner.offset(Direction::Down);
  }
  while is_portal(corner.offset(along.opposite())) {
    corner = corner.offset(along.opposite());
  }
  let mut width = 1;
  while is_portal(offset(corner, along, width)) {
    width += 1;
  }
  let mut height = 1;
  while is_portal(offset(corner, Direction::Up, height)) {
    height += 1;
  }
  Some(PortalFrame {
    corner,
    axis,
    width,
    height,
  })
}

/// Builds a new 2 by 3 portal near `target` and returns its opening
/// (Spec 1.3.5 (L158)).
///
/// The search runs in square rings out to 16 blocks, and in each column
/// from the top of the travel layer down. A site first needs solid ground
/// and clear air three cells deep, so there is ground before the portal and
/// behind it. Then the portal's own plane is enough, and with no site at
/// all the frame is forced in at a clamped height, in the middle of the air
/// or of the rock (APPROX, R249). In these two cases the portal gets a
/// platform to step out on (`lay_footing`; R660).
///
/// # Panics
///
/// When a cell the forced portal writes is not loaded, which a caller
/// that waits for the chunks around `target` never sees.
pub(crate) fn create(
  w: &mut World,
  target: BlockPos,
  axis: Axis,
) -> PortalFrame {
  if let Some(corner) = find_site(w, target, axis, true) {
    return build(w, corner, axis);
  }
  let corner = find_site(w, target, axis, false)
    .unwrap_or_else(|| forced_corner(w, target));
  lay_footing(w, corner, axis);
  build(w, corner, axis)
}

/// The first site in the search order, as the opening's corner.
fn find_site(
  w: &World,
  target: BlockPos,
  axis: Axis,
  strict: bool,
) -> Option<BlockPos> {
  let (low, top) = travel_span(&w.dimension);
  for r in 0..=SITE_RADIUS {
    for (dx, dz) in ring(r) {
      for y in (low + 1..=top - BUILT_HEIGHT).rev() {
        let at = BlockPos::new(target.x + dx, y, target.z + dz);
        if site_ok(w, at, axis, strict) {
          return Some(at);
        }
      }
    }
  }
  None
}

/// The lowest layer and the top of the travel layer (Spec 1.1.2 (L68),
/// 1.3.5 (L158)).
fn travel_span(d: &DimensionType) -> (i32, i32) {
  let h = d.heights;
  let top = h.max_y().min(h.min_y + h.logical_height - 1);
  (h.min_y, top)
}

/// Whether a portal with its opening's corner at `corner` fits: solid
/// ground under the 4 wide footprint and air in the 4 by 4 cells above
/// it, in the portal's plane and, when `strict`, one cell to each side.
///
/// The bottom of the frame takes the place of the ground, so ground that
/// nobody may change is no site (`is_kept`; R660).
fn site_ok(w: &World, corner: BlockPos, axis: Axis, strict: bool) -> bool {
  let along = along_of(axis);
  let side = side_of(axis);
  let depth = if strict { 1 } else { 0 };
  for d in -depth..=depth {
    for a in -1..=BUILT_WIDTH {
      let column = offset(offset(corner, along, a), side, d);
      let floor = column.offset(Direction::Down);
      let ground = w.is_loaded(floor)
        && w.content().blocks.info(state(w, floor)).fluid.is_none()
        && solid_face(w, floor, Direction::Up)
        && !is_kept(w, floor);
      if !ground {
        return false;
      }
      for up in 0..=BUILT_HEIGHT {
        let cell = offset(column, Direction::Up, up);
        if w.kind_at(cell) != Some(BlockKind::Air) {
          return false;
        }
      }
    }
  }
  true
}

/// The corner of a forced portal: `target` with its height clamped into
/// the safe band (Spec 1.3.5 (L158), APPROX R249).
fn forced_corner(w: &World, target: BlockPos) -> BlockPos {
  let (low, top) = travel_span(&w.dimension);
  let high = top - FORCED_TOP_MARGIN;
  let floor = FORCED_MIN_Y.max(low + 1).min(high);
  BlockPos::new(target.x, target.y.clamp(floor, high), target.z)
}

/// Lays the platform of a portal whose site has no ground on both sides:
/// Obsidian level with the bottom of the frame, as wide as the opening and
/// three deep, with one row before the portal, one in line with it and one
/// behind, and three blocks of clear air over all of it (the playtest report
/// of 2026-12-28, issue 7; R660).
///
/// What nobody may change stays as it is (`is_kept`).
fn lay_footing(w: &mut World, corner: BlockPos, axis: Axis) {
  let along = along_of(axis);
  let side = side_of(axis);
  let obsidian = w.state_of(BlockKind::Obsidian);
  let mut cells = Vec::new();
  for d in -1..=1 {
    for a in 0..BUILT_WIDTH {
      let column = offset(offset(corner, along, a), side, d);
      for up in -1..FOOTING_CLEARANCE {
        let cell = offset(column, Direction::Up, up);
        if is_kept(w, cell) {
          continue;
        }
        let s = if up < 0 { obsidian } else { BlockStateId::AIR };
        w.put_quiet(cell, s);
        cells.push(cell);
      }
    }
  }
  w.notify(&cells);
}

/// Whether nobody may change the block at the loaded `pos`: it is in a ward
/// (`World::set_wards`), or it is one that no tool breaks, such as Bedrock
/// and the warded blocks of a stronghold (R660).
fn is_kept(w: &World, pos: BlockPos) -> bool {
  let blocks = &w.content().blocks;
  blocks.def(blocks.block_of(state(w, pos))).hardness < 0.0
    || w.is_warded(pos)
}

/// Writes a minimal portal, frame and opening, with its opening's corner
/// at `corner`, and returns the opening.
fn build(w: &mut World, corner: BlockPos, axis: Axis) -> PortalFrame {
  let frame = PortalFrame {
    corner,
    axis,
    width: BUILT_WIDTH,
    height: BUILT_HEIGHT,
  };
  let along = along_of(axis);
  let obsidian = w.state_of(BlockKind::Obsidian);
  let mut cells = Vec::new();
  for a in -1..=BUILT_WIDTH {
    for up in -1..=BUILT_HEIGHT {
      let edge =
        a == -1 || a == BUILT_WIDTH || up == -1 || up == BUILT_HEIGHT;
      if edge {
        let cell = offset(offset(corner, along, a), Direction::Up, up);
        w.put_quiet(cell, obsidian);
        cells.push(cell);
      }
    }
  }
  w.notify(&cells);
  fill(w, &frame);
  frame
}

/// The state at a loaded `pos`.
///
/// # Panics
///
/// When `pos` is not loaded.
fn state(w: &World, pos: BlockPos) -> BlockStateId {
  w.block(pos).expect("the cell was checked to be loaded")
}

/// The horizontal direction across a portal along `axis`.
fn side_of(axis: Axis) -> Direction {
  match axis {
    Axis::X => Direction::South,
    _ => Direction::East,
  }
}

/// The axis a `HorizontalAxis` value names: 0 is X, 1 is Z.
fn axis_of(value: u8) -> Axis {
  if value == 0 {
    Axis::X
  } else {
    Axis::Z
  }
}

/// The `HorizontalAxis` value of `axis`.
fn axis_value(axis: Axis) -> u8 {
  if axis == Axis::X {
    0
  } else {
    1
  }
}

/// The column offsets of square ring `r` around the centre.
fn ring(r: i32) -> Vec<(i32, i32)> {
  if r == 0 {
    return vec![(0, 0)];
  }
  let mut out = Vec::new();
  for i in -r..=r {
    out.push((i, -r));
    out.push((i, r));
  }
  for i in -r + 1..r {
    out.push((-r, i));
    out.push((r, i));
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use crate::Chunk;
  use haiku_content::Content;
  use haiku_core::{ChunkPos, DimensionHeights, Rng};

  /// Builds the Obsidian of a frame with an opening of `width` by
  /// `height` along `axis`, its corner at `corner`.
  fn frame(w: &mut World, corner: BlockPos, axis: Axis, size: (i32, i32)) {
    let along = along_of(axis);
    let (width, height) = size;
    for a in -1..=width {
      for up in -1..=height {
        let edge = a == -1 || a == width || up == -1 || up == height;
        if edge {
          let p = offset(offset(corner, along, a), Direction::Up, up);
          put_kind(w, p, BlockKind::Obsidian);
        }
      }
    }
  }

  fn corner() -> BlockPos {
    BlockPos::new(2, SURFACE + 2, 3)
  }

  #[test]
  fn spec_1_3_3_fire_in_a_complete_frame_fills_it_with_portal() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::X, (2, 3));
    let lit = light(&mut w, corner()).expect("a complete frame lights");
    assert_eq!(lit.width, 2);
    assert_eq!(lit.height, 3);
    for p in lit.cells() {
      assert_eq!(w.kind_at(p), Some(BlockKind::NetherPortal), "{p:?}");
    }
    assert!(w
      .drain_events()
      .iter()
      .any(|e| matches!(e, WorldEvent::PortalLit { .. })));
  }

  #[test]
  fn spec_1_3_2_a_frame_along_z_and_a_large_one_light() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::Z, (5, 7));
    let inside = BlockPos::new(2, SURFACE + 5, 6);
    let lit = light(&mut w, inside).expect("a 5 by 7 frame lights");
    assert_eq!((lit.axis, lit.width, lit.height), (Axis::Z, 5, 7));
  }

  #[test]
  fn spec_1_3_2_a_frame_with_a_gap_or_a_block_inside_does_not_light() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::X, (2, 3));
    let top = offset(corner(), Direction::Up, 3);
    put_kind(&mut w, top, BlockKind::Air);
    assert!(light(&mut w, corner()).is_none());
    put_kind(&mut w, top, BlockKind::Obsidian);
    let inside = offset(corner(), Direction::Up, 1);
    put_kind(&mut w, inside, BlockKind::Dirt);
    assert!(light(&mut w, corner()).is_none());
  }

  #[test]
  fn spec_1_3_2_a_one_wide_opening_is_too_narrow() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::X, (1, 3));
    assert!(light(&mut w, corner()).is_none());
  }

  #[test]
  fn spec_1_3_3_breaking_the_frame_removes_the_whole_surface() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::X, (2, 3));
    let lit = light(&mut w, corner()).expect("lights");
    let side = offset(corner(), Direction::West, 1);
    put_kind(&mut w, side, BlockKind::Air);
    for p in lit.cells() {
      assert_ne!(w.kind_at(p), Some(BlockKind::NetherPortal), "{p:?}");
    }
  }

  #[test]
  fn r249_a_lit_portal_reports_its_opening() {
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::Z, (3, 4));
    let lit = light(&mut w, corner()).expect("lights");
    let top = BlockPos::new(2, SURFACE + 5, 5);
    assert_eq!(frame_at(&w, top), Some(lit));
  }

  #[test]
  fn spec_1_3_5_a_new_portal_stands_on_ground_near_the_target() {
    let mut w = flat_world();
    let target = BlockPos::new(8, SURFACE + 30, 8);
    let built = create(&mut w, target, Axis::X);
    assert_eq!(built.corner.y, SURFACE + 1);
    for p in built.cells() {
      assert_eq!(w.kind_at(p), Some(BlockKind::NetherPortal));
    }
    let below = built.corner.offset(Direction::Down);
    assert_eq!(w.kind_at(below), Some(BlockKind::Obsidian));
  }

  /// The cells before and behind the opening of `frame` with the one in
  /// line, `up` over its bottom row; -1 is the floor.
  fn footing(frame: &PortalFrame, up: i32) -> Vec<BlockPos> {
    let side = side_of(frame.axis);
    (-1..=1)
      .flat_map(|d| (0..frame.width).map(move |a| (d, a)))
      .map(|(d, a)| {
        let column = offset(offset(frame.corner, frame.along(), a), side, d);
        offset(column, Direction::Up, up)
      })
      .collect()
  }

  /// Checks that a player can step out of `frame` on both sides: Obsidian
  /// to stand on, and three cells of room over it.
  fn assert_footing(w: &World, frame: &PortalFrame) {
    for p in footing(frame, -1) {
      assert_eq!(w.kind_at(p), Some(BlockKind::Obsidian), "{p:?}");
    }
    for up in 0..3 {
      for p in footing(frame, up) {
        let kind = w.kind_at(p);
        let free =
          matches!(kind, Some(BlockKind::Air | BlockKind::NetherPortal));
        assert!(free, "no room at {p:?}: {kind:?}");
      }
    }
  }

  /// A world of 5 by 5 lit chunks around the origin with nothing in them.
  fn empty_world() -> World {
    let mut w = World::new(1, Rng::new(1), Content::get());
    for cz in -2..=2 {
      for cx in -2..=2 {
        let pos = ChunkPos::new(cx, cz);
        w.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    for pos in w.chunk_positions() {
      w.finish_chunk(pos);
    }
    w.process_light(usize::MAX);
    w
  }

  #[test]
  fn r660_a_portal_in_the_middle_of_the_air_gets_a_platform() {
    for axis in [Axis::X, Axis::Z] {
      let mut w = empty_world();
      let target = BlockPos::new(8, 90, 8);
      let built = create(&mut w, target, axis);
      assert_eq!(built.corner, target, "it is forced in at the target");
      assert_footing(&w, &built);
      // Two wide and three deep, and no more.
      let side = side_of(axis);
      for d in [-1, 1] {
        for a in [-1, built.width] {
          let column = offset(offset(target, built.along(), a), side, d);
          let floor = column.offset(Direction::Down);
          assert_eq!(w.kind_at(floor), Some(BlockKind::Air), "{floor:?}");
        }
      }
      for p in built.cells() {
        assert_eq!(w.kind_at(p), Some(BlockKind::NetherPortal), "{p:?}");
      }
    }
  }

  #[test]
  fn r660_a_portal_on_a_narrow_ledge_gets_a_platform() {
    // A wall one block thick is a site for the frame alone. Before R660
    // the player stepped out into the air on both sides.
    let mut w = empty_world();
    for x in 4..=12 {
      put_kind(&mut w, BlockPos::new(x, 80, 8), BlockKind::Dirt);
    }
    let built = create(&mut w, BlockPos::new(8, 90, 8), Axis::X);
    assert_eq!((built.corner.y, built.corner.z), (81, 8), "on the wall");
    assert_footing(&w, &built);
  }

  #[test]
  fn r660_a_portal_on_open_ground_gets_no_platform() {
    let mut w = flat_world();
    let target = BlockPos::new(8, SURFACE + 30, 8);
    let before = w.kind_at(BlockPos::new(8, SURFACE, 9));
    assert_ne!(before, Some(BlockKind::Obsidian));
    let built = create(&mut w, target, Axis::X);
    let side = side_of(Axis::X);
    for d in [-1, 1] {
      let floor = offset(built.corner.offset(Direction::Down), side, d);
      assert_eq!(w.kind_at(floor), before, "the ground stays: {floor:?}");
    }
  }

  #[test]
  fn r660_a_platform_leaves_alone_what_nobody_may_change() {
    let mut w = empty_world();
    let target = BlockPos::new(8, 90, 8);
    // Before the portal lies a block that no tool breaks, and behind it is
    // a ward with a block in it.
    let hard = BlockPos::new(8, 89, 7);
    let warded = BlockPos::new(9, 90, 9);
    put_kind(&mut w, hard, BlockKind::Bedrock);
    put_kind(&mut w, warded, BlockKind::Dirt);
    w.set_wards(vec![(warded, warded)]);
    create(&mut w, target, Axis::X);
    assert_eq!(w.kind_at(hard), Some(BlockKind::Bedrock));
    assert_eq!(w.kind_at(warded), Some(BlockKind::Dirt));
    let other = BlockPos::new(9, 89, 7);
    assert_eq!(w.kind_at(other), Some(BlockKind::Obsidian));
  }

  #[test]
  fn r660_no_frame_takes_the_place_of_ground_that_nobody_may_change() {
    // Ground of Bedrock, and a floor of dirt further off: the portal goes
    // to the dirt.
    let mut w = empty_world();
    for z in 4..=16 {
      for x in 4..=16 {
        let kind = if z < 12 {
          BlockKind::Bedrock
        } else {
          BlockKind::Dirt
        };
        put_kind(&mut w, BlockPos::new(x, 80, z), kind);
      }
    }
    let built = create(&mut w, BlockPos::new(8, 81, 8), Axis::X);
    assert_eq!(built.corner.y, 81);
    assert!(built.corner.z >= 13, "{:?}", built.corner);
    let floor = built.corner.offset(Direction::Down);
    assert_eq!(w.kind_at(floor), Some(BlockKind::Obsidian));
  }

  /// Builds a frame of `kind` and fills its opening with portal blocks
  /// written straight, as generation does (no neighbour update).
  fn warded_portal(w: &mut World, corner: BlockPos, size: (i32, i32)) {
    let along = along_of(Axis::X);
    let portal = w.state_of(BlockKind::NetherPortal);
    // The frame first, with its updates, then the opening with none, as
    // generation writes a portal.
    for pass in [true, false] {
      for a in -1..=size.0 {
        for up in -1..=size.1 {
          let p = offset(offset(corner, along, a), Direction::Up, up);
          let edge = a == -1 || a == size.0 || up == -1 || up == size.1;
          if edge && pass {
            put_kind(w, p, BlockKind::WardedObsidian);
          } else if !edge && !pass {
            w.put_quiet(p, portal);
          }
        }
      }
    }
  }

  #[test]
  fn r531_a_portal_in_a_warded_obsidian_frame_survives_its_updates() {
    let mut w = flat_world();
    let size = (3, 3);
    warded_portal(&mut w, corner(), size);
    let cells: Vec<BlockPos> = (0..size.0)
      .flat_map(|a| {
        (0..size.1).map(move |up| {
          offset(offset(corner(), Direction::East, a), Direction::Up, up)
        })
      })
      .collect();
    w.notify(&cells);
    w.process_light(usize::MAX);
    for p in &cells {
      assert_eq!(w.kind_at(*p), Some(BlockKind::NetherPortal), "{p:?}");
    }
    // The same frame in plain stone does not hold the portal.
    let mut w = flat_world();
    warded_portal(&mut w, corner(), size);
    let side = offset(corner(), Direction::West, 1);
    put_kind(&mut w, side, BlockKind::Dirt);
    w.notify(&cells);
    assert_ne!(
      w.kind_at(corner()),
      Some(BlockKind::NetherPortal),
      "a stone gap in the frame removes the surface"
    );
  }

  #[test]
  fn r531_only_a_portal_with_a_warded_frame_counts_as_warded() {
    let mut w = flat_world();
    warded_portal(&mut w, corner(), (3, 3));
    let middle = offset(
      offset(corner(), Direction::East, 1),
      Direction::Up,
      1,
    );
    assert!(is_warded_portal(&w, middle), "the middle cell is warded");
    assert!(!is_warded_portal(&w, corner().add(0, -1, 0)), "the frame");
    let mut w = flat_world();
    frame(&mut w, corner(), Axis::X, (2, 3));
    light(&mut w, corner()).expect("lights");
    assert!(!is_warded_portal(&w, corner()), "an obsidian portal");
  }
}
