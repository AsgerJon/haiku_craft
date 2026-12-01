//! The layout of a village: its meeting point, four streets, the lots
//! beside them, and the lamp posts and verge decoration (Spec 3.4.1 and
//! 3.4.3, R357).
//!
//! APPROX: the spec's streets are jigsaw pieces (corners, straights,
//! crossroads, turns) that the layout does not reproduce. The layout has
//! four straight arms from the meeting point, each of 3 to 6 segments of
//! 12 blocks, so the chain depth is at most 6 [L1076] and the distance at
//! most 80 blocks [L1077]. Each segment has one lot on either side. The
//! terminators [L1141] are not built, so an arm ends bare.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::Rng;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;
use crate::village::CENTRE;
use crate::village_building;
use crate::village_style::{Palette, VillageStyle};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The half width of the meeting point, so it is 9 by 9 blocks (APPROX).
const PLAZA_HALF: i32 = 4;

/// The half width of a street, so a street is 3 blocks wide (APPROX).
const STREET_HALF: i32 = 1;

/// The distance of the first street block from the centre, in blocks
/// (APPROX: the meeting point's edge plus one block).
const FIRST: i32 = PLAZA_HALF + 1;

/// The length of a street segment, in blocks (APPROX). A segment holds one
/// lot on each side.
pub(crate) const SEGMENT: i32 = 12;

/// The fewest segments in an arm (APPROX).
const MIN_SEGMENTS: i32 = 3;

/// The most segments in an arm, which is the chain depth of 3.4.1 (L1076).
const MAX_SEGMENTS: i32 = 6;

/// The distance of a lot's near edge from the street's centre line, in
/// blocks (APPROX). It leaves the street's own width and one verge block.
pub(crate) const VERGE: i32 = STREET_HALF + 1;

/// The chance of a decoration on a verge (APPROX: the spec gives no odds).
const DECOR_ODDS: f64 = 0.25;

/// The height of a lamp post's fence, from the floor layer (APPROX).
const LAMP_FENCE_TOP: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the four arms of a village's streets (Spec 3.4.1, L1156).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arm {
  /// The arm that runs east from the centre.
  East,
  /// The arm that runs west from the centre.
  West,
  /// The arm that runs north from the centre.
  North,
  /// The arm that runs south from the centre.
  South,
}

/// One lot beside a street segment, which is the frame a building is
/// painted in (R357).
///
/// The lot's local `ul` runs along the arm from `start`, and its local
/// `vl` runs away from the street from the verge, so `vl` 0 is the wall
/// nearest the street.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lot {
  /// The arm the lot lies beside.
  pub(crate) arm: Arm,
  /// The distance along the arm, in blocks, of the lot's first column.
  pub(crate) start: i32,
  /// `1` for the side of the street that is east or south of its centre
  /// line, `-1` for the other side.
  pub(crate) side: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Arm {
  /// Every arm, in the order the layout paints them.
  pub(crate) const ALL: [Arm; 4] =
    [Arm::East, Arm::West, Arm::North, Arm::South];

  /// The grid column and row of the point `d` blocks along the arm and `v`
  /// blocks across it (R357). A negative `v` is the side of the street
  /// that is north or west of its centre line.
  pub(crate) const fn point(self, d: i32, v: i32) -> (i32, i32) {
    match self {
      Arm::East => (CENTRE + d, CENTRE + v),
      Arm::West => (CENTRE - d, CENTRE + v),
      Arm::North => (CENTRE + v, CENTRE - d),
      Arm::South => (CENTRE + v, CENTRE + d),
    }
  }
}

impl Lot {
  /// The grid column and row of local `ul` along the street and `vl`
  /// across it (R357).
  pub(crate) fn point(&self, ul: i32, vl: i32) -> (i32, i32) {
    self.arm.point(self.start + ul, self.side * (VERGE + vl))
  }

  /// Puts `cell` at local `ul`, `vl` and height `y` of the lot.
  ///
  /// # Panics
  ///
  /// When the cell lies outside the grid, which the layout rules out.
  pub(crate) fn put(
    &self,
    grid: &mut PlanGrid,
    ul: i32,
    vl: i32,
    y: i32,
    cell: PlannedCell,
  ) {
    let (x, z) = self.point(ul, vl);
    grid.set(x, y, z, cell);
  }

  /// Whether every cell of a box of `size` at the lot is still empty, so a
  /// building can be painted there without covering another (R357).
  pub(crate) fn is_clear(&self, grid: &PlanGrid, size: [i32; 3]) -> bool {
    let [len, depth, height] = size;
    for y in 0..height {
      for vl in 0..depth {
        for ul in 0..len {
          let (x, z) = self.point(ul, vl);
          if grid.get(x, y, z).is_some() {
            return false;
          }
        }
      }
    }
    true
  }
}

/// Lays out the village of `style` into `grid`, drawing from `rng` (R357).
///
/// The order is fixed: the meeting point, the four arms, the lots of each
/// arm in turn, then the lamp posts and the verge decoration. A lot whose
/// building would cover an earlier one is left empty.
pub(crate) fn lay_out(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  style: VillageStyle,
) {
  let palette = style.palette();
  paint_plaza(grid, palette.plaza);
  let mut arms = Vec::with_capacity(Arm::ALL.len());
  for arm in Arm::ALL {
    let segments = rng.range_i32(MIN_SEGMENTS, MAX_SEGMENTS);
    paint_street(grid, arm, segments, palette.street);
    arms.push((arm, segments));
  }
  for &(arm, segments) in &arms {
    for s in 0..segments {
      for side in [1, -1] {
        let building = village_building::pick(style, rng);
        let Some(size) = building.footprint() else {
          continue;
        };
        let lot = Lot {
          arm,
          start: segment_start(s) + (SEGMENT - size[0]) / 2,
          side,
        };
        village_building::paint(grid, rng, style, building, &lot);
      }
    }
  }
  for &(arm, segments) in &arms {
    for s in 0..segments {
      for side in [1, -1] {
        paint_lamp(grid, arm, segment_start(s), side, palette);
        let verge = segment_start(s) + SEGMENT - 1;
        paint_decor(grid, rng, arm, verge, side, palette);
      }
    }
  }
}

/// The distance along an arm of the first block of segment `s`.
const fn segment_start(s: i32) -> i32 {
  FIRST + SEGMENT * s
}

/// Paints the meeting point: a plaza of the palette's paving with a bell
/// at its centre (Spec 3.4.1, L1141; the bell is named in L1141).
fn paint_plaza(grid: &mut PlanGrid, plaza: BlockKind) {
  for z in CENTRE - PLAZA_HALF..=CENTRE + PLAZA_HALF {
    for x in CENTRE - PLAZA_HALF..=CENTRE + PLAZA_HALF {
      grid.set(x, 0, z, PlannedCell::block(plaza));
    }
  }
  grid.set(CENTRE, 1, CENTRE, PlannedCell::block(BlockKind::Bell));
}

/// Paints an arm's street: `segments` segments of path, `STREET_HALF`
/// blocks either side of the arm's centre line.
fn paint_street(
  grid: &mut PlanGrid,
  arm: Arm,
  segments: i32,
  street: BlockKind,
) {
  for d in FIRST..segment_start(segments) {
    for v in -STREET_HALF..=STREET_HALF {
      let (x, z) = arm.point(d, v);
      grid.set(x, 0, z, PlannedCell::block(street));
    }
  }
}

/// Paints a lamp post at the verge beside a segment's first block: fence
/// posts from the floor layer up to `LAMP_FENCE_TOP`, and a lantern above
/// them (APPROX: the spec names the lamp posts [L1157] and no heights).
/// A post is skipped where a building or another post stands.
fn paint_lamp(
  grid: &mut PlanGrid,
  arm: Arm,
  d: i32,
  side: i32,
  palette: Palette,
) {
  let (x, z) = arm.point(d, side * VERGE);
  if (0..=LAMP_FENCE_TOP + 1).any(|y| grid.get(x, y, z).is_some()) {
    return;
  }
  for y in 0..=LAMP_FENCE_TOP {
    grid.set(x, y, z, PlannedCell::block(palette.fence));
  }
  grid.set(
    x,
    LAMP_FENCE_TOP + 1,
    z,
    PlannedCell::block(BlockKind::Lantern),
  );
}

/// Paints one decoration of the style on a verge block of the floor layer,
/// with odds `DECOR_ODDS` (APPROX). The block must be empty.
fn paint_decor(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  arm: Arm,
  d: i32,
  side: i32,
  palette: Palette,
) {
  if palette.decor.is_empty() || !rng.chance(DECOR_ODDS) {
    return;
  }
  let count = u32::try_from(palette.decor.len())
    .expect("a palette holds a few decorations");
  let pick = usize::try_from(rng.below(count))
    .expect("a decoration index fits usize");
  let (x, z) = arm.point(d, side * VERGE);
  if grid.get(x, 0, z).is_none() {
    grid.set(x, 0, z, PlannedCell::block(palette.decor[pick]));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{lay_out, Arm, Lot, FIRST, SEGMENT, VERGE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use crate::village::{CENTRE, SIZE};
  use crate::village_style::VillageStyle;
  use haiku_content::{BlockKind, WoodType};
  use haiku_core::Rng;

  /// A plains village of `seed`, laid out with no abandonment.
  fn laid_out(seed: u64) -> PlanGrid {
    let mut grid = PlanGrid::new(SIZE);
    let mut rng = Rng::new(seed);
    lay_out(&mut grid, &mut rng, VillageStyle::Plains);
    grid
  }

  /// The number of cells of the grid that hold `kind`.
  fn count_of(grid: &PlanGrid, kind: BlockKind) -> usize {
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if grid.get(x, y, z).map(|c| c.kind) == Some(kind) {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r357_the_meeting_point_holds_a_bell_at_the_centre() {
    let grid = laid_out(3);
    let bell = grid.get(CENTRE, 1, CENTRE).map(|c| c.kind);
    assert_eq!(bell, Some(BlockKind::Bell), "a bell at the centre");
    let corner = grid.get(CENTRE - 4, 0, CENTRE - 4).map(|c| c.kind);
    assert!(corner.is_some(), "the plaza reaches its corner");
  }

  #[test]
  fn r357_the_arms_reach_at_most_six_segments() {
    let grid = laid_out(3);
    let reach = FIRST + SEGMENT * 6 - 1;
    let [w, _, d] = SIZE;
    for z in 0..d {
      for x in 0..w {
        let street = grid.get(x, 0, z).map(|c| c.kind);
        if street == Some(BlockKind::DirtPath) {
          let far = (x - CENTRE).abs().max((z - CENTRE).abs());
          assert!(far <= reach, "a street block at {far} blocks");
        }
      }
    }
  }

  #[test]
  fn r357_every_cell_lies_within_80_blocks_of_the_centre() {
    let grid = laid_out(3);
    let [w, h, d] = SIZE;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if grid.get(x, y, z).is_some() {
            assert!((x - CENTRE).abs() <= 80, "x {x} is past 80 blocks");
            assert!((z - CENTRE).abs() <= 80, "z {z} is past 80 blocks");
          }
        }
      }
    }
  }

  #[test]
  fn r357_lamp_posts_stand_on_the_verge_with_lanterns() {
    let grid = laid_out(3);
    assert!(count_of(&grid, BlockKind::Lantern) > 0, "some lamp posts");
    let fence = count_of(&grid, BlockKind::Fence(WoodType::Oak));
    assert!(fence > 0, "lamp posts and pens use the fence");
  }

  #[test]
  fn r357_a_lot_point_is_offset_from_its_street() {
    let lot = Lot {
      arm: Arm::East,
      start: FIRST,
      side: 1,
    };
    let (x, z) = lot.point(0, 0);
    assert_eq!((x, z), (CENTRE + FIRST, CENTRE + VERGE));
    let far = Lot { side: -1, ..lot };
    assert_eq!(far.point(0, 0), (CENTRE + FIRST, CENTRE - VERGE));
  }

  #[test]
  fn r357_a_put_cell_reads_back_at_its_lot_point() {
    let mut grid = PlanGrid::new(SIZE);
    let lot = Lot {
      arm: Arm::South,
      start: FIRST,
      side: -1,
    };
    let cell = PlannedCell::block(BlockKind::Rock(
      haiku_content::RockKind::Cobblestone,
    ));
    lot.put(&mut grid, 2, 1, 0, cell);
    let (x, z) = lot.point(2, 1);
    assert_eq!(grid.get(x, 0, z), Some(cell));
  }

  #[test]
  fn r357_the_same_seed_lays_out_the_same_village() {
    assert_eq!(laid_out(9), laid_out(9), "the same seed, the same layout");
  }
}
