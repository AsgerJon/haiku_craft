//! Tunnel: the carved path of one cave or ravine start (Spec 2.9.2, R368).
//!
//! A tunnel is a walk of one-block steps from the start. Each step leaves
//! one ellipsoid behind. The spec gives the thickness, the multipliers,
//! the floor level, the room, and the ravine's shape, but not the walk
//! itself, so the heading, the length and the base radii are ours.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{PI, TAU};

use haiku_core::{DimensionHeights, Rng};

use crate::ellipsoid::Ellipsoid;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Base horizontal radius of a cave tunnel, in blocks (APPROX: the spec
/// gives the thickness and the multipliers [L779], not the base radius).
const CAVE_BASE_RADIUS: f64 = 1.5;

/// Fewest steps, one block each, of a cave tunnel (APPROX: the spec gives
/// no length).
const CAVE_STEPS_MIN: i32 = 56;

/// Most steps, one block each, of a cave tunnel (APPROX: 7 chunks of 16
/// blocks, the reach of the carver search [L778]).
const CAVE_STEPS_MAX: i32 = 112;

/// Thickness of a cave tunnel as (low, plateau, high) [L779].
///
/// The spec says "triangular (0 to 3, plateau 1)". We read the plateau as
/// the mode of a triangular draw (APPROX).
const CAVE_THICKNESS: (f64, f64, f64) = (0.0, 1.0, 3.0);

/// Horizontal radius multiplier range of a cave tunnel [L779].
const CAVE_HORIZONTAL: (f64, f64) = (0.7, 1.4);

/// Vertical radius multiplier range of a cave tunnel [L779].
///
/// The draw is uniform over the range (APPROX: the spec gives the range
/// only).
const CAVE_VERTICAL: (f64, f64) = (0.8, 1.3);

/// Floor level range of a cave tunnel [L779].
///
/// The draw is uniform over the range (APPROX: the spec gives the range
/// only).
const CAVE_FLOOR: (f64, f64) = (-1.0, -0.4);

/// Vertical radius multiplier range of a cave room [L779].
///
/// The draw is uniform over the range (APPROX: the spec gives the range
/// only).
const CAVE_ROOM_VERTICAL: (f64, f64) = (0.1, 0.9);

/// Horizontal radius of a cave room, in blocks (APPROX: the spec names
/// the room but gives no radius).
const ROOM_RADIUS: f64 = 3.5;

/// One cave in this many has a room at its start (APPROX: the spec names
/// the room but gives no chance).
const ROOM_ONE_IN: u32 = 4;

/// One cave tunnel in this many takes the odd-thickness bias [L779].
///
/// The spec names the bias without its size, so the chance is ours
/// (APPROX).
const ODD_THICKNESS_ONE_IN: u32 = 10;

/// Largest extra factor of the odd-thickness bias, minus one (APPROX).
///
/// A tunnel that takes the bias has its thickness times 1 plus this times
/// the product of two uniform draws.
const ODD_THICKNESS_GAIN: f64 = 3.0;

/// Largest pitch of a cave tunnel, in radians (APPROX: the spec gives no
/// pitch for caves, only for ravines [L781]).
const CAVE_PITCH: f64 = 0.125;

/// Largest heading change per step of a cave tunnel, in radians (APPROX).
const CAVE_WANDER: f64 = 0.2;

/// Fewest steps of a ravine (APPROX: the spec gives no length).
const RAVINE_STEPS_MIN: i32 = 56;

/// Most steps of a ravine (APPROX: 7 chunks of 16 blocks [L778]).
const RAVINE_STEPS_MAX: i32 = 112;

/// Largest pitch of a ravine in radians [L781].
///
/// The spec gives the vertical rotation as -0.125 to 0.125, which we read
/// as radians, so the ravine lies nearly horizontal.
const RAVINE_PITCH: f64 = 0.125;

/// Base horizontal radius of a ravine, in blocks (APPROX: the spec gives
/// the width factor and the thickness only [L781]).
const RAVINE_BASE_RADIUS: f64 = 1.0;

/// Thickness of a ravine as (low, plateau, high) [L781].
///
/// The spec says "triangular (0 to 6, plateau 2)". We read the plateau as
/// the mode of a triangular draw (APPROX).
const RAVINE_THICKNESS: (f64, f64, f64) = (0.0, 2.0, 6.0);

/// Horizontal width factor range of a ravine [L781].
const RAVINE_WIDTH: (f64, f64) = (0.75, 1.0);

/// Distance factor range of a ravine [L781].
///
/// The spec gives it as a width "in distance" without a formula. We apply
/// one draw from this range to the whole ravine (APPROX).
const RAVINE_DISTANCE: (f64, f64) = (0.75, 1.0);

/// Vertical radius of a ravine as a multiple of its horizontal radius
/// [L781].
const RAVINE_VERTICAL_SCALE: f64 = 3.0;

/// Range of the raw per-height width draws of a ravine (APPROX: the spec
/// names the smoothness but not the raw spread).
const RAVINE_RAW_WIDTH: (f64, f64) = (0.75, 1.25);

/// Window, in heights, of the smoothing of the raw widths [L781].
///
/// The spec gives "width smoothness 3". We read it as a mean over three
/// neighbouring heights (APPROX).
const RAVINE_SMOOTHING: usize = 3;

/// Largest heading change per step of a ravine, in radians (APPROX).
const RAVINE_WANDER: f64 = 0.05;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ellipsoids one start carves, in the order of its steps.
///
/// The gap (Spec 2.9.2, L782 and L783): the spec's thinning near the
/// surface is applied by the carver's water rule, not by the tunnel. The
/// noise caves of 2.9.1 (cheese, spaghetti, pillar, noodle) are not built.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tunnel {
  /// One ellipsoid per step, and one for the room when there is one.
  shapes: Vec<Ellipsoid>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Tunnel {
  /// The cave tunnel that starts at `start`, with its room when drawn.
  ///
  /// The room comes first in the shapes, so it is carved first.
  pub(crate) fn cave(rng: &mut Rng, start: [f64; 3]) -> Tunnel {
    let room = rng.below(ROOM_ONE_IN) == 0;
    let mut thickness = triangular(rng, CAVE_THICKNESS);
    if rng.below(ODD_THICKNESS_ONE_IN) == 0 {
      let gain = rng.next_f64() * rng.next_f64() * ODD_THICKNESS_GAIN;
      thickness *= 1.0 + gain;
    }
    let horizontal = uniform(rng, CAVE_HORIZONTAL);
    let vertical = uniform(rng, CAVE_VERTICAL);
    let floor = uniform(rng, CAVE_FLOOR);
    let yaw = rng.next_f64() * TAU;
    let pitch = (rng.next_f64() * 2.0 - 1.0) * CAVE_PITCH;
    let steps = rng.range_i32(CAVE_STEPS_MIN, CAVE_STEPS_MAX);
    let radius = |progress: f64, _height: f64| {
      let base = CAVE_BASE_RADIUS + (PI * progress).sin() * thickness;
      let h = base * horizontal;
      (h, h * vertical)
    };
    let mut shapes = walk(
      rng,
      start,
      (yaw, pitch),
      steps,
      CAVE_WANDER,
      floor,
      &radius,
    );
    if room {
      let room_vertical = uniform(rng, CAVE_ROOM_VERTICAL);
      let room_shape = Ellipsoid::new(
        start,
        ROOM_RADIUS,
        ROOM_RADIUS * room_vertical,
        floor,
      );
      shapes.insert(0, room_shape);
    }
    Tunnel { shapes }
  }

  /// The ravine that starts at `start` [L781].
  ///
  /// Its width varies with the height of each step, from one smoothed
  /// draw per height of the world.
  pub(crate) fn ravine(rng: &mut Rng, start: [f64; 3]) -> Tunnel {
    let yaw = rng.next_f64() * TAU;
    let pitch = (rng.next_f64() * 2.0 - 1.0) * RAVINE_PITCH;
    let steps = rng.range_i32(RAVINE_STEPS_MIN, RAVINE_STEPS_MAX);
    let thickness = triangular(rng, RAVINE_THICKNESS);
    let width = uniform(rng, RAVINE_WIDTH);
    let distance = uniform(rng, RAVINE_DISTANCE);
    let widths = smoothed_widths(rng);
    let last = widths.len() - 1;
    let min_y = f64::from(DimensionHeights::OVERWORLD.min_y);
    let radius = |progress: f64, height: f64| {
      let index = (height.floor() - min_y).clamp(0.0, last as f64);
      let base = RAVINE_BASE_RADIUS + (PI * progress).sin() * thickness;
      let h = base * width * distance * widths[index as usize];
      (h, h * RAVINE_VERTICAL_SCALE)
    };
    let shapes = walk(
      rng,
      start,
      (yaw, pitch),
      steps,
      RAVINE_WANDER,
      f64::NEG_INFINITY,
      &radius,
    );
    Tunnel { shapes }
  }

  /// The ellipsoids of this tunnel, in carving order.
  pub(crate) fn shapes(&self) -> &[Ellipsoid] {
    &self.shapes
  }
}

/// Walks `steps` blocks from `start` and returns one ellipsoid per step.
///
/// `heading` is the yaw and the pitch in radians. Each step moves one
/// block along the heading, then the yaw turns by up to `wander` either
/// way. `radius` gives the horizontal and vertical radii at a progress
/// from 0 to 1 and a height.
fn walk(
  rng: &mut Rng,
  start: [f64; 3],
  heading: (f64, f64),
  steps: i32,
  wander: f64,
  floor: f64,
  radius: &dyn Fn(f64, f64) -> (f64, f64),
) -> Vec<Ellipsoid> {
  let (mut yaw, pitch) = heading;
  let mut pos = start;
  let mut shapes = Vec::with_capacity(steps.max(0) as usize);
  for i in 0..steps {
    let progress = f64::from(i) / f64::from(steps);
    let (h, v) = radius(progress, pos[1]);
    shapes.push(Ellipsoid::new(pos, h, v, floor));
    let flat = pitch.cos();
    pos[0] += yaw.cos() * flat;
    pos[1] += pitch.sin();
    pos[2] += yaw.sin() * flat;
    yaw += (rng.next_f64() - 0.5) * wander;
  }
  shapes
}

/// A uniform draw from the closed range `range`.
fn uniform(rng: &mut Rng, range: (f64, f64)) -> f64 {
  let (lo, hi) = range;
  lo + rng.next_f64() * (hi - lo)
}

/// A triangular draw from (low, mode, high), by inverting its CDF.
///
/// The draw is most likely at `mode`, and never leaves the range.
fn triangular(rng: &mut Rng, shape: (f64, f64, f64)) -> f64 {
  let (lo, mode, hi) = shape;
  let u = rng.next_f64();
  let cut = (mode - lo) / (hi - lo);
  if u < cut {
    lo + (u * (hi - lo) * (mode - lo)).sqrt()
  } else {
    hi - ((1.0 - u) * (hi - lo) * (hi - mode)).sqrt()
  }
}

/// One width factor per height of the world, smoothed over a window.
///
/// Each height takes a raw draw, and the widths are the means of the raw
/// draws in a window of `RAVINE_SMOOTHING` heights, clamped at the ends.
fn smoothed_widths(rng: &mut Rng) -> Vec<f64> {
  let heights = DimensionHeights::OVERWORLD;
  let count = (heights.max_y() - heights.min_y + 1) as usize;
  let raw: Vec<f64> =
    (0..count).map(|_| uniform(rng, RAVINE_RAW_WIDTH)).collect();
  let half = RAVINE_SMOOTHING / 2;
  (0..count)
    .map(|i| {
      let lo = i.saturating_sub(half);
      let hi = (i + half).min(count - 1);
      let window = &raw[lo..=hi];
      window.iter().sum::<f64>() / window.len() as f64
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{smoothed_widths, triangular, Tunnel, CAVE_THICKNESS};
  use haiku_core::{DimensionHeights, Rng};

  #[test]
  fn r368_a_cave_has_one_shape_per_step_and_maybe_a_room() {
    let mut rng = Rng::new(21);
    let tunnel = Tunnel::cave(&mut rng, [0.5, 40.5, 0.5]);
    let n = tunnel.shapes().len();
    assert!((56..=113).contains(&n), "a cave has {n} shapes");
  }

  #[test]
  fn r368_a_cave_carves_the_start_block_of_its_first_step() {
    let mut rng = Rng::new(22);
    let tunnel = Tunnel::cave(&mut rng, [0.5, 40.5, 0.5]);
    assert!(tunnel.shapes().iter().any(|s| s.contains(0, 40, 0)));
  }

  #[test]
  fn r368_a_ravine_is_three_times_as_tall_as_it_is_wide() {
    let mut rng = Rng::new(23);
    let tunnel = Tunnel::ravine(&mut rng, [0.5, 30.5, 0.5]);
    for shape in tunnel.shapes() {
      let (lo, hi) = shape.bounds();
      let wide = hi[0] - lo[0];
      let tall = hi[1] - lo[1];
      assert!(tall > wide, "a ravine step is not tall: {wide} {tall}");
    }
  }

  #[test]
  fn r368_the_same_stream_gives_the_same_tunnel() {
    let a = Tunnel::cave(&mut Rng::new(31), [8.5, 12.5, -3.5]);
    let b = Tunnel::cave(&mut Rng::new(31), [8.5, 12.5, -3.5]);
    assert_eq!(a, b);
    let c = Tunnel::ravine(&mut Rng::new(32), [8.5, 12.5, -3.5]);
    let d = Tunnel::ravine(&mut Rng::new(32), [8.5, 12.5, -3.5]);
    assert_eq!(c, d);
  }

  #[test]
  fn r368_the_triangular_draw_stays_in_range() {
    let mut rng = Rng::new(41);
    for _ in 0..1_000 {
      let t = triangular(&mut rng, CAVE_THICKNESS);
      assert!((0.0..=3.0).contains(&t), "thickness {t} left 0 to 3");
    }
  }

  #[test]
  fn r368_there_is_one_smoothed_width_per_height() {
    let mut rng = Rng::new(51);
    let widths = smoothed_widths(&mut rng);
    let heights = DimensionHeights::OVERWORLD;
    assert_eq!(widths.len(), (heights.max_y() - heights.min_y + 1) as usize);
    assert!(widths.iter().all(|w| (0.75..=1.25).contains(w)));
  }
}
