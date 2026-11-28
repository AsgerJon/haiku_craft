//! Aabb: an axis-aligned box for collision and hit tests.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Overlap below this many blocks counts as touching in the sweeps.
///
/// Own value under the APPROX rule of architecture section 1, in the
/// `f64` blocks of section 4.4: a box a sweep has stopped at a face
/// may overlap it by a rounding error, which must not block motion
/// along the other axes.
const SWEEP_EPSILON: f64 = 1.0e-7;

/// The face entered through the low and the high side of X, Y, Z.
///
/// Architecture section 4.4: West is -X, Down is -Y, North is -Z.
const AXIS_FACES: [(Direction, Direction); 3] = [
  (Direction::West, Direction::East),
  (Direction::Down, Direction::Up),
  (Direction::North, Direction::South),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An axis-aligned box in blocks, `min` to `max` on each axis.
///
/// Derives `Copy` although it exceeds 32 bytes (architecture section
/// 3.0, R55): it is passed by value on the physics paths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
  /// The corner with the smallest coordinates.
  pub min: Vec3,
  /// The corner with the largest coordinates.
  pub max: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Aabb {
  /// Build a box from its two corners.
  ///
  /// # Panics
  ///
  /// When `min` exceeds `max` on any axis, or a component is NaN.
  pub fn new(min: Vec3, max: Vec3) -> Aabb {
    assert!(
      min.x <= max.x && min.y <= max.y && min.z <= max.z,
      "Aabb min {min:?} exceeds max {max:?}"
    );
    Aabb { min, max }
  }

  /// The box of a body `width` wide and `height` tall standing at
  /// `feet` (the centre of its bottom face).
  ///
  /// # Panics
  ///
  /// When `width` or `height` is negative or NaN.
  pub fn of_body(feet: Vec3, width: f64, height: f64) -> Aabb {
    let half = width / 2.0;
    Aabb::new(
      Vec3::new(feet.x - half, feet.y, feet.z - half),
      Vec3::new(feet.x + half, feet.y + height, feet.z + half),
    )
  }

  /// This box moved by `d`.
  ///
  /// # Panics
  ///
  /// When the moved box is invalid (a component of `d` is NaN).
  pub fn offset(self, d: Vec3) -> Aabb {
    Aabb::new(self.min + d, self.max + d)
  }

  /// This box stretched to cover a sweep by `motion`.
  ///
  /// A negative component moves the low face, a positive one the high
  /// face, so the result covers the box at both ends of the motion.
  ///
  /// # Panics
  ///
  /// When a component of `motion` is NaN.
  pub fn expand_towards(self, motion: Vec3) -> Aabb {
    let (mut min, mut max) = (self.min, self.max);
    stretch(&mut min.x, &mut max.x, motion.x);
    stretch(&mut min.y, &mut max.y, motion.y);
    stretch(&mut min.z, &mut max.z, motion.z);
    Aabb::new(min, max)
  }

  /// This box grown by the given amounts on both sides of each axis.
  ///
  /// Negative amounts shrink it.
  ///
  /// # Panics
  ///
  /// When shrinking would turn the box inside out, or an amount is
  /// NaN.
  pub fn inflate(self, dx: f64, dy: f64, dz: f64) -> Aabb {
    let d = Vec3::new(dx, dy, dz);
    Aabb::new(self.min - d, self.max + d)
  }

  /// Whether the two boxes share volume; touching faces do not count.
  pub fn intersects(&self, o: &Aabb) -> bool {
    self.min.x < o.max.x
      && o.min.x < self.max.x
      && self.min.y < o.max.y
      && o.min.y < self.max.y
      && self.min.z < o.max.z
      && o.min.z < self.max.z
  }

  /// Whether `p` lies inside, with `min` included and `max` excluded.
  ///
  /// This matches the block cube [x, x+1) of Spec 1.1.1.
  pub fn contains(&self, p: Vec3) -> bool {
    (self.min.x..self.max.x).contains(&p.x)
      && (self.min.y..self.max.y).contains(&p.y)
      && (self.min.z..self.max.z).contains(&p.z)
  }

  /// The centre point.
  pub fn center(&self) -> Vec3 {
    (self.min + self.max) * 0.5
  }

  /// The X motion `dx` of the moving box `o`, cut short at `self`.
  ///
  /// `self` is the obstacle. When `o` overlaps it on Y and Z (by more
  /// than a rounding error) and lies on the side `dx` moves away from,
  /// the result stops `o` at the touching face; otherwise `dx` is
  /// returned unchanged. A box that already overlaps by a rounding
  /// error may be nudged back out by at most that error.
  ///
  /// # Panics
  ///
  /// When `dx` is not finite.
  pub fn clip_x(&self, o: &Aabb, dx: f64) -> f64 {
    assert!(dx.is_finite(), "sweep motion {dx} is not finite");
    if overlaps(self.min.y, self.max.y, o.min.y, o.max.y)
      && overlaps(self.min.z, self.max.z, o.min.z, o.max.z)
    {
      clip_axis(self.min.x, self.max.x, o.min.x, o.max.x, dx)
    } else {
      dx
    }
  }

  /// The Y motion `dy` of the moving box `o`, cut short at `self`.
  ///
  /// The Y counterpart of `clip_x`.
  ///
  /// # Panics
  ///
  /// When `dy` is not finite.
  pub fn clip_y(&self, o: &Aabb, dy: f64) -> f64 {
    assert!(dy.is_finite(), "sweep motion {dy} is not finite");
    if overlaps(self.min.x, self.max.x, o.min.x, o.max.x)
      && overlaps(self.min.z, self.max.z, o.min.z, o.max.z)
    {
      clip_axis(self.min.y, self.max.y, o.min.y, o.max.y, dy)
    } else {
      dy
    }
  }

  /// The Z motion `dz` of the moving box `o`, cut short at `self`.
  ///
  /// The Z counterpart of `clip_x`.
  ///
  /// # Panics
  ///
  /// When `dz` is not finite.
  pub fn clip_z(&self, o: &Aabb, dz: f64) -> f64 {
    assert!(dz.is_finite(), "sweep motion {dz} is not finite");
    if overlaps(self.min.x, self.max.x, o.min.x, o.max.x)
      && overlaps(self.min.y, self.max.y, o.min.y, o.max.y)
    {
      clip_axis(self.min.z, self.max.z, o.min.z, o.max.z, dz)
    } else {
      dz
    }
  }

  /// Where the segment from `from` to `to` enters this box.
  ///
  /// Returns the fraction `t` in [0, 1] of the segment at the entry
  /// point and the face crossed there (entering through the low X
  /// side is `West`). Returns `None` when the segment misses the box,
  /// ends before reaching it, starts inside it, or has zero length.
  ///
  /// # Panics
  ///
  /// When a component of `from` or `to` is not finite.
  pub fn ray(&self, from: Vec3, to: Vec3) -> Option<(f64, Direction)> {
    let finite =
      |v: Vec3| v.x.is_finite() && v.y.is_finite() && v.z.is_finite();
    assert!(
      finite(from) && finite(to),
      "ray from {from:?} to {to:?} is not finite"
    );
    let d = to - from;
    let start = [from.x, from.y, from.z];
    let delta = [d.x, d.y, d.z];
    let lo = [self.min.x, self.min.y, self.min.z];
    let hi = [self.max.x, self.max.y, self.max.z];
    let mut t_enter = f64::NEG_INFINITY;
    let mut t_exit = f64::INFINITY;
    let mut face = None;
    for a in 0..3 {
      let (low_face, high_face) = AXIS_FACES[a];
      if delta[a] == 0.0 {
        if start[a] < lo[a] || start[a] > hi[a] {
          return None;
        }
        continue;
      }
      let t_lo = (lo[a] - start[a]) / delta[a];
      let t_hi = (hi[a] - start[a]) / delta[a];
      let (t_near, t_far, near_face) = if delta[a] > 0.0 {
        (t_lo, t_hi, low_face)
      } else {
        (t_hi, t_lo, high_face)
      };
      if t_near > t_enter {
        t_enter = t_near;
        face = Some(near_face);
      }
      t_exit = t_exit.min(t_far);
    }
    let face = face?;
    if (0.0..=1.0).contains(&t_enter) && t_enter <= t_exit {
      Some((t_enter, face))
    } else {
      None
    }
  }
}

/// Move the low or the high bound by `m`, whichever `m` points to.
fn stretch(min: &mut f64, max: &mut f64, m: f64) {
  if m < 0.0 {
    *min += m;
  } else {
    *max += m;
  }
}

/// Whether two intervals overlap by more than `SWEEP_EPSILON`.
fn overlaps(lo: f64, hi: f64, o_lo: f64, o_hi: f64) -> bool {
  o_hi - SWEEP_EPSILON > lo && o_lo + SWEEP_EPSILON < hi
}

/// Motion `d` of the interval `o_lo..o_hi` cut short at `lo..hi`.
fn clip_axis(lo: f64, hi: f64, o_lo: f64, o_hi: f64, d: f64) -> f64 {
  if d > 0.0 && o_hi <= lo + SWEEP_EPSILON {
    d.min(lo - o_hi)
  } else if d < 0.0 && o_lo >= hi - SWEEP_EPSILON {
    d.max(hi - o_lo)
  } else {
    d
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn unit_block(x: f64, y: f64, z: f64) -> Aabb {
    Aabb::new(Vec3::new(x, y, z), Vec3::new(x + 1.0, y + 1.0, z + 1.0))
  }

  #[test]
  #[should_panic(expected = "exceeds max")]
  fn new_panics_when_min_exceeds_max() {
    Aabb::new(Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO);
  }

  #[test]
  fn of_body_centres_the_box_on_the_feet() {
    let b = Aabb::of_body(Vec3::new(10.0, 64.0, -2.0), 0.6, 1.8);
    assert_eq!(b.min, Vec3::new(9.7, 64.0, -2.3));
    assert_eq!(b.max, Vec3::new(10.3, 65.8, -1.7));
    assert_eq!(b.center(), Vec3::new(10.0, 64.9, -2.0));
  }

  #[test]
  #[should_panic(expected = "exceeds max")]
  fn of_body_panics_on_negative_width() {
    Aabb::of_body(Vec3::ZERO, -1.0, 1.0);
  }

  #[test]
  fn offset_inflate_and_expand() {
    let b = unit_block(0.0, 0.0, 0.0);
    let moved = b.offset(Vec3::new(1.0, -2.0, 0.5));
    assert_eq!(moved, unit_block(1.0, -2.0, 0.5));
    let grown = b.inflate(0.5, 1.0, 0.0);
    assert_eq!(grown.min, Vec3::new(-0.5, -1.0, 0.0));
    assert_eq!(grown.max, Vec3::new(1.5, 2.0, 1.0));
    let swept = b.expand_towards(Vec3::new(-2.0, 3.0, 0.0));
    assert_eq!(swept.min, Vec3::new(-2.0, 0.0, 0.0));
    assert_eq!(swept.max, Vec3::new(1.0, 4.0, 1.0));
  }

  #[test]
  #[should_panic(expected = "exceeds max")]
  fn inflate_panics_when_turned_inside_out() {
    unit_block(0.0, 0.0, 0.0).inflate(-0.6, 0.0, 0.0);
  }

  #[test]
  fn touching_faces_do_not_intersect() {
    let a = unit_block(0.0, 0.0, 0.0);
    assert!(a.intersects(&unit_block(0.5, 0.5, 0.5)));
    assert!(!a.intersects(&unit_block(1.0, 0.0, 0.0)));
    assert!(!a.intersects(&unit_block(0.0, -1.0, 0.0)));
  }

  #[test]
  fn spec_1_1_1_contains_is_half_open_like_a_block() {
    let a = unit_block(2.0, 3.0, 4.0);
    assert!(a.contains(Vec3::new(2.0, 3.0, 4.0)));
    assert!(a.contains(Vec3::new(2.999, 3.5, 4.5)));
    assert!(!a.contains(Vec3::new(3.0, 3.5, 4.5)));
    assert!(!a.contains(Vec3::new(2.5, 4.0, 4.5)));
  }

  #[test]
  fn clip_y_lands_a_falling_body_on_a_block() {
    let floor = unit_block(0.0, 63.0, 0.0);
    let body = Aabb::of_body(Vec3::new(0.5, 64.3, 0.5), 0.6, 1.8);
    let dy = floor.clip_y(&body, -1.0);
    assert!((dy - -0.3).abs() < 1.0e-12, "dy {dy}");
    assert_eq!(floor.clip_y(&body, 0.5), 0.5);
  }

  #[test]
  fn clip_x_stops_at_a_wall_and_ignores_other_rows() {
    let wall = unit_block(2.0, 64.0, 0.0);
    let body = Aabb::of_body(Vec3::new(1.0, 64.0, 0.5), 0.6, 1.8);
    let dx = wall.clip_x(&body, 2.0);
    assert!((dx - 0.7).abs() < 1.0e-12, "dx {dx}");
    assert_eq!(wall.clip_x(&body, -2.0), -2.0);
    let elsewhere = Aabb::of_body(Vec3::new(1.0, 64.0, 5.5), 0.6, 1.8);
    assert_eq!(wall.clip_x(&elsewhere, 2.0), 2.0);
  }

  #[test]
  fn clip_z_stops_at_a_wall_to_the_north() {
    let wall = unit_block(0.0, 64.0, -2.0);
    let body = Aabb::of_body(Vec3::new(0.5, 64.0, 0.5), 0.6, 1.8);
    let dz = wall.clip_z(&body, -3.0);
    assert!((dz - -1.2).abs() < 1.0e-12, "dz {dz}");
  }

  #[test]
  fn resting_on_a_floor_does_not_block_walking() {
    let floor = unit_block(0.0, 63.0, 0.0);
    let feet = Vec3::new(-0.5, 64.0 - 1.0e-12, 0.5);
    let body = Aabb::of_body(feet, 0.6, 1.8);
    assert_eq!(floor.clip_x(&body, 0.5), 0.5);
    assert_eq!(floor.clip_z(&body, -0.5), -0.5);
  }

  #[test]
  #[should_panic(expected = "not finite")]
  fn clip_panics_on_nan_motion() {
    let b = unit_block(0.0, 0.0, 0.0);
    b.clip_x(&b, f64::NAN);
  }

  #[test]
  fn ray_enters_through_the_near_face() {
    let b = unit_block(2.0, 0.0, 0.0);
    let from = Vec3::new(0.0, 0.5, 0.5);
    let hit = b.ray(from, Vec3::new(4.0, 0.5, 0.5));
    assert_eq!(hit, Some((0.5, Direction::West)));
    let back = b.ray(Vec3::new(5.0, 0.5, 0.5), from);
    assert_eq!(back, Some((0.4, Direction::East)));
  }

  #[test]
  fn ray_looking_down_hits_the_top_face() {
    let b = unit_block(0.0, 63.0, 0.0);
    let hit = b.ray(Vec3::new(0.5, 65.62, 0.5), Vec3::new(0.5, 60.62, 0.5));
    let (t, face) = hit.expect("the ray points at the block");
    assert_eq!(face, Direction::Up);
    assert!((t - 1.62 / 5.0).abs() < 1.0e-12);
    let up = b.ray(Vec3::new(0.5, 60.0, 0.5), Vec3::new(0.5, 70.0, 0.5));
    assert_eq!(up, Some((0.3, Direction::Down)));
    let north = b.ray(Vec3::new(0.5, 63.5, 3.0), Vec3::new(0.5, 63.5, -1.0));
    assert_eq!(north, Some((0.5, Direction::South)));
  }

  #[test]
  fn ray_misses_short_inside_and_zero_segments() {
    let b = unit_block(2.0, 0.0, 0.0);
    let from = Vec3::new(0.0, 0.5, 0.5);
    assert_eq!(b.ray(from, Vec3::new(1.5, 0.5, 0.5)), None);
    assert_eq!(b.ray(from, Vec3::new(4.0, 3.0, 0.5)), None);
    assert_eq!(b.ray(from, Vec3::new(0.0, 5.0, 0.5)), None);
    let inside = Vec3::new(2.5, 0.5, 0.5);
    assert_eq!(b.ray(inside, Vec3::new(9.0, 0.5, 0.5)), None);
    assert_eq!(b.ray(from, from), None);
  }
}
