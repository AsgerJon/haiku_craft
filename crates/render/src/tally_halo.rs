//! TallyHalo: the light round the marks of a gate before the challenge
//! rooms, as triangles that are added to the picture
//! (docs/challenge_gates_design.md, 4; R696).
//!
//! Round each stroke lies a skirt: it is as bright as it gets at the edge of
//! the stroke, nothing at its own rim, and leaves out the stroke, which has
//! its own light. On the floor lies a fan of the same light. The triangles
//! are made once for each gate, with a light of 1, and a frame moves and
//! dims them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::LazyLock;

use haiku_core::{tally_of, TALLY_FLOOR, TALLY_LEVELS, TALLY_SKIRT};

use crate::tally_group::TallyGroup;
use crate::tally_marks::tally_strokes;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The middle of the marks, down from the top of the opening, and that of
/// the opening from its left side, in texels (APPROX, R696, as all numbers
/// here).
const MIDDLE: (f64, f64) = (48.0, 64.0);

/// Half the width and half the height of a stroke within its skirt.
const STROKE: [f64; 2] = [4.0, 26.0];

/// The same of the cut of gate 5, across it and along it.
const CUT: [f64; 2] = [4.0, 48.0];

/// How far the skirt of the cut reaches, and how much brighter it is.
const CUT_SKIRT: (f64, f32) = (17.0, 1.5);

/// The place of the cut among the strokes of gate 5.
pub(crate) const CUT_PLACE: usize = 4;

/// The sum of x and y along the cut.
const CUT_SUM: f64 = 112.0;

/// The steps of the skirt round a corner, and the degrees of each.
const STEPS: usize = 3;
const STEP: f64 = 30.0;

/// The light on the floor: half the width of its bright edge before the
/// gate, how far it reaches beside that, and how far before the middle of
/// the wall it begins.
const FLOOR: (f64, f64, f64) = (34.0, 46.0, 4.0);

/// The texels of a block.
const BLOCK: f64 = 32.0;

/// The skirts of each gate.
static HALOS: LazyLock<[Vec<TallyHalo>; TALLY_LEVELS]> =
  LazyLock::new(|| [1, 2, 3, 4, 5].map(halos_of));

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A corner of a triangle of light: two places in texels, and its part of
/// the light, 1 for all of it.
pub(crate) type HaloCorner = ([f64; 2], f32);

/// One triangle of the skirt of a stroke, right and down in the opening.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyHalo {
  /// What it moves with.
  pub(crate) group: TallyGroup,
  /// The number of its stroke, from 0. The cut of gate 5 is 4.
  pub(crate) stroke: usize,
  /// Its corners.
  pub(crate) corners: [HaloCorner; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The skirts of gate `level`. All triangles of a stroke that move together
/// follow each other.
///
/// # Panics
///
/// When there is no such gate.
pub(crate) fn tally_halos(level: u8) -> &'static [TallyHalo] {
  tally_of(HALOS.each_ref(), level).as_slice()
}

/// Where the upright stroke number `stroke` of gate `level` is, as left,
/// top, right and bottom in the opening: the box that its skirt goes round.
///
/// # Panics
///
/// When the gate has no such stroke.
pub(crate) fn stroke_area(level: u8, stroke: usize) -> [f64; 4] {
  let x = tally_strokes(level)[stroke];
  let [wide, high] = STROKE;
  [x - wide, MIDDLE.1 - high, x + wide, MIDDLE.1 + high]
}

/// The light on the floor on one side of a gate, as triangles whose places
/// are to the right in the opening and away from the middle of the wall. It
/// is brightest at the gate, and gone `TALLY_FLOOR` blocks before it.
pub(crate) fn tally_floor() -> Vec<[HaloCorner; 3]> {
  let (half, beside, from) = FLOOR;
  let before = TALLY_FLOOR * BLOCK;
  let (left, right) = (MIDDLE.0 - half, MIDDLE.0 + half);
  let bright = [([left, from], 1.0), ([right, from], 1.0)];
  let far = [([left, from + before], 0.0), ([right, from + before], 0.0)];
  let mut out = vec![
    [bright[0], bright[1], far[1]],
    [bright[0], far[1], far[0]],
  ];
  for (corner, sign) in bright.into_iter().zip([-1.0, 1.0]) {
    let rim = |step: usize| {
      let (sin, cos) = (step as f64 * STEP).to_radians().sin_cos();
      let [x, z] = corner.0;
      ([x + sign * beside * cos, z + before * sin], 0.0)
    };
    for step in 0..STEPS {
      out.push([corner, rim(step), rim(step + 1)]);
    }
  }
  out
}

impl TallyHalo {
  /// What of it lies in `area`, given as left, top, right and bottom in the
  /// art.
  pub(crate) fn within(&self, area: [f64; 4]) -> Vec<TallyHalo> {
    let [left, top, right, bottom] = area;
    let mut shape = self.corners.to_vec();
    shape = kept(&shape, |[x, _]| x - left);
    shape = kept(&shape, |[_, y]| y - top);
    shape = kept(&shape, |[x, _]| right - x);
    shape = kept(&shape, |[_, y]| bottom - y);
    let fan = fan(&shape).into_iter();
    fan.map(|corners| TallyHalo { corners, ..*self }).collect()
  }
}

/// The skirts of gate `level`.
fn halos_of(level: u8) -> Vec<TallyHalo> {
  let mut out = Vec::new();
  for (stroke, &x) in tally_strokes(level).iter().enumerate() {
    let groups: &[TallyGroup] = match level {
      1 => &[TallyGroup::Door],
      5 => &[TallyGroup::High, TallyGroup::Low],
      4 if (x - MIDDLE.0).abs() < 18.0 => &[TallyGroup::Mid],
      4 => &[TallyGroup::Side],
      _ if x < MIDDLE.0 => &[TallyGroup::Left],
      _ if x > MIDDLE.0 => &[TallyGroup::Right],
      _ => &[TallyGroup::Bolt],
    };
    let place = |[across, along]: [f64; 2]| [x + across, MIDDLE.1 + along];
    add_skirt(&mut out, groups, stroke, skirt(STROKE, TALLY_SKIRT, place));
  }
  if level == 5 {
    let (reach, more) = CUT_SKIRT;
    // Along the cut is up to the right, and across it down to the right.
    let place = |[across, along]: [f64; 2]| {
      let (down, up) = (across * FRAC_1_SQRT_2, along * FRAC_1_SQRT_2);
      [MIDDLE.0 + down + up, MIDDLE.1 + down - up]
    };
    let mut shapes = skirt(CUT, reach, place);
    for (_, light) in shapes.iter_mut().flatten() {
      *light *= more;
    }
    let groups = [TallyGroup::High, TallyGroup::Low];
    add_skirt(&mut out, &groups, CUT_PLACE, shapes);
  }
  out
}

/// Adds the triangles `shapes` of the skirt of the stroke `stroke` to `out`,
/// for the one group that it moves with, or cut in two along the cut of gate
/// 5 for the halves over and under it.
fn add_skirt(
  out: &mut Vec<TallyHalo>,
  groups: &[TallyGroup],
  stroke: usize,
  shapes: Vec<[HaloCorner; 3]>,
) {
  for &group in groups {
    for shape in &shapes {
      let beyond = |[x, y]: [f64; 2]| x + y - CUT_SUM;
      let part = match group {
        TallyGroup::High => kept(shape, |at| -beyond(at)),
        TallyGroup::Low => kept(shape, beyond),
        _ => shape.to_vec(),
      };
      for corners in fan(&part) {
        out.push(TallyHalo {
          group,
          stroke,
          corners,
        });
      }
    }
  }
}

/// The skirt that reaches `reach` texels round a box whose half width and
/// half height are `half`. Its places are across and along the box, from its
/// middle, and `place` puts them into the opening.
fn skirt(
  half: [f64; 2],
  reach: f64,
  place: impl Fn([f64; 2]) -> [f64; 2],
) -> Vec<[HaloCorner; 3]> {
  let signs = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
  let corner = |quarter: usize| {
    let (across, along) = signs[quarter % signs.len()];
    [across * half[0], along * half[1]]
  };
  // The place `reach` texels from the corner of `quarter`, `step` steps on
  // from where that quarter of the circle begins.
  let rim = |quarter: usize, step: usize| {
    let degrees = (quarter * STEPS + step) as f64 * STEP;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [across, along] = corner(quarter);
    (place([across + reach * cos, along + reach * sin]), 0.0)
  };
  let edge = |quarter: usize| (place(corner(quarter)), 1.0);
  let mut out = Vec::new();
  for quarter in 0..signs.len() {
    for step in 0..STEPS {
      out.push([
        edge(quarter),
        rim(quarter, step),
        rim(quarter, step + 1),
      ]);
    }
    // The side from this corner to the next one.
    let (here, next) = (edge(quarter), edge(quarter + 1));
    let (near, far) = (rim(quarter, STEPS), rim(quarter + 1, 0));
    out.push([here, near, far]);
    out.push([here, far, next]);
  }
  out
}

/// What of the shape `corners` lies where `depth` is not below 0. A corner
/// that this makes has the light that the shape has there.
fn kept(
  corners: &[HaloCorner],
  depth: impl Fn([f64; 2]) -> f64,
) -> Vec<HaloCorner> {
  let mut out = Vec::with_capacity(corners.len() + 1);
  for (k, &(to, light)) in corners.iter().enumerate() {
    let (from, before) = corners[(k + corners.len() - 1) % corners.len()];
    let (a, b) = (depth(from), depth(to));
    if (a < 0.0) != (b < 0.0) {
      let part = a / (a - b);
      let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
      out.push((at, before + (light - before) * part as f32));
    }
    if b >= 0.0 {
      out.push((to, light));
    }
  }
  out
}

/// The triangles of the shape `corners`, which bulges nowhere inward.
fn fan(corners: &[HaloCorner]) -> Vec<[HaloCorner; 3]> {
  (2..corners.len())
    .map(|k| [corners[0], corners[k - 1], corners[k]])
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The light of `halos` at `at`, all of them together.
  fn light_at(halos: &[TallyHalo], at: [f64; 2]) -> f64 {
    let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
      (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut sum = 0.0;
    for halo in halos {
      let [(a, la), (b, lb), (c, lc)] = halo.corners;
      let area = side(a, b, c);
      if area.abs() < 1e-9 {
        continue;
      }
      let parts = [side(b, c, at), side(c, a, at), side(a, b, at)]
        .map(|part| part / area);
      if parts.iter().all(|&part| part > 0.0) {
        let lights = [la, lb, lc].map(f64::from);
        sum += parts.iter().zip(lights).map(|(p, l)| p * l).sum::<f64>();
      }
    }
    sum
  }

  #[test]
  fn r696_a_skirt_sinks_from_its_stroke_and_leaves_it_out() {
    let halos = tally_halos(1);
    assert_eq!(halos.len(), 20, "four sides and four corners");
    assert_eq!(light_at(halos, [48.3, 64.1]), 0.0, "on the stroke");
    for off in [0.5, 3.1, 7.7, 12.5] {
      let want = 1.0 - off / 13.0;
      for at in [[52.0 + off, 60.3], [44.0 - off, 80.2]] {
        assert!((light_at(halos, at) - want).abs() < 1e-6, "{off}");
      }
      let over = light_at(halos, [47.1, 38.0 - off]);
      assert!((over - want).abs() < 1e-6, "{off} over it");
      // Round the corner it is a cone of three flat sides.
      let part = off * std::f64::consts::FRAC_1_SQRT_2;
      let beside = light_at(halos, [52.0 + part, 90.0 + part]);
      assert!((beside - want).abs() < 0.04, "{off}: {beside}");
    }
    assert_eq!(light_at(halos, [66.0, 64.0]), 0.0, "beyond its reach");
  }

  #[test]
  fn r696_the_skirts_of_gate_5_part_along_the_cut() {
    let halos = tally_halos(5);
    let mut areas = [0.0; 2];
    for halo in halos {
      let half = match halo.group {
        TallyGroup::High => 0,
        TallyGroup::Low => 1,
        other => panic!("{other:?} is no half of the gate"),
      };
      let sign = if half == 0 { -1.0 } else { 1.0 };
      let [a, b, c] = halo.corners.map(|(at, _)| at);
      for [x, y] in [a, b, c] {
        assert!((x + y - 112.0) * sign > -1e-9, "{x}, {y}");
      }
      let twice = (b[0] - a[0]) * (c[1] - a[1])
        - (b[1] - a[1]) * (c[0] - a[0]);
      areas[half] += twice.abs() / 2.0;
    }
    assert!((areas[0] - areas[1]).abs() < 1e-6, "{areas:?}: as much");
    // The cut has more light than a stroke, and none on itself.
    let cut: Vec<TallyHalo> =
      halos.iter().filter(|halo| halo.stroke == 4).copied().collect();
    assert_eq!(light_at(&cut, [48.0, 64.5]), 0.0);
    let off = 8.5 * std::f64::consts::FRAC_1_SQRT_2;
    let beside = light_at(&cut, [48.0 + off, 64.0 + off]);
    assert!((beside - 1.5 * (1.0 - 4.5 / 17.0)).abs() < 1e-6, "{beside}");
  }

  #[test]
  fn r696_a_skirt_ends_at_the_floor_that_its_panel_sinks_into() {
    let area = [-2.0, -2.0, 98.0, 66.0];
    let cut: Vec<TallyHalo> =
      tally_halos(4).iter().flat_map(|halo| halo.within(area)).collect();
    assert!(!cut.is_empty());
    let corners = || cut.iter().flat_map(|halo| halo.corners);
    assert!(corners().all(|([_, y], _)| y <= 66.0 + 1e-9));
    let at = [30.3, 59.1];
    let whole = light_at(tally_halos(4), at);
    assert!((light_at(&cut, at) - whole).abs() < 1e-6, "as bright");
    assert_eq!(light_at(&cut, [30.0, 70.0]), 0.0);
    let beyond = [-2.0, 200.0, 98.0, 300.0];
    let none = tally_halos(4).iter().all(|h| h.within(beyond).is_empty());
    assert!(none, "nothing of it is left");
  }

  #[test]
  fn r696_the_light_on_the_floor_is_brightest_at_the_gate() {
    let floor = tally_floor();
    assert_eq!(floor.len(), 8);
    let corners = || floor.iter().flatten();
    let most = |of: fn(&HaloCorner) -> f64| {
      corners().map(of).fold(f64::NEG_INFINITY, f64::max)
    };
    assert_eq!(most(|corner| corner.0[1]), 4.0 + 2.25 * 32.0);
    assert!((most(|corner| corner.0[0]) - 128.0).abs() < 1e-9);
    assert!((most(|corner| -corner.0[0]) - 32.0).abs() < 1e-9);
    for ([_, z], light) in corners() {
      assert_eq!(*light > 0.0, *z == 4.0 && *light == 1.0);
    }
  }
}
