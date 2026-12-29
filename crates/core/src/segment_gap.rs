//! The least distance of two segments, by which every hit on the dragon and
//! by her is asked (docs/dragon_design.md, 6.5 and 20; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The square of a length below which a segment is a point (structural).
const POINT: f64 = 1e-12;

/// The share of its greatest value below which the area between two segments
/// says that they are parallel (structural).
const PARALLEL: f64 = 1e-12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How near the segments `a` and `b` come to each other: the distance in
/// blocks, and the shares of the lengths of `a` and of `b`, 0 to 1, at which
/// it lies. A segment without a length is a point, with the share 0.
///
/// For two points that move within one tick it is asked with the way of the
/// one as seen from the other, and with a point or a segment at rest.
pub fn segment_gap(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> (f64, f64, f64) {
  let (u, v, w) = (a.1 - a.0, b.1 - b.0, a.0 - b.0);
  let (uu, vv, uv) = (u.dot(u), v.dot(v), u.dot(v));
  let (uw, vw) = (u.dot(w), v.dot(w));
  // The share of `a` that is nearest to the point of `b` at the share `t`.
  let on_a = |t: f64| {
    if uu <= POINT {
      return 0.0;
    }
    ((uv * t - uw) / uu).clamp(0.0, 1.0)
  };
  let (s, t) = if vv <= POINT {
    (on_a(0.0), 0.0)
  } else {
    let area = uu * vv - uv * uv;
    let s = if area > PARALLEL * uu * vv {
      ((uv * vw - uw * vv) / area).clamp(0.0, 1.0)
    } else {
      0.0
    };
    let t = (uv * s + vw) / vv;
    if (0.0..=1.0).contains(&t) {
      (s, t)
    } else {
      let end = t.clamp(0.0, 1.0);
      (on_a(end), end)
    }
  };
  ((w + u * s - v * t).length(), s, t)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Rng;

  /// The steps in which a segment is walked along.
  const STEPS: u32 = 1_000;

  /// A point within 10 blocks of the origin on each axis.
  fn point(rng: &mut Rng) -> Vec3 {
    let mut one = || rng.next_f64() * 20.0 - 10.0;
    Vec3::new(one(), one(), one())
  }

  /// The least distance from `b` of the points of `a` at the ends of
  /// `STEPS` steps.
  fn walked(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> f64 {
    let way = b.1 - b.0;
    (0..=STEPS)
      .map(|k| {
        let p = a.0.lerp(a.1, f64::from(k) / f64::from(STEPS));
        let long = way.length_sq();
        let share = if long > 0.0 {
          ((p - b.0).dot(way) / long).clamp(0.0, 1.0)
        } else {
          0.0
        };
        (p - b.0.lerp(b.1, share)).length()
      })
      .fold(f64::INFINITY, f64::min)
  }

  /// Checks `segment_gap` against the walk along `a`.
  fn check(a: (Vec3, Vec3), b: (Vec3, Vec3)) {
    let (gap, s, t) = segment_gap(a, b);
    let near = walked(a, b);
    // The nearest point lies within half a step of one of the walk.
    let step = (a.1 - a.0).length() / f64::from(STEPS);
    assert!(gap <= near + 1e-9, "{a:?} {b:?}: {gap} over {near}");
    assert!(near <= gap + 0.5 * step + 1e-9, "{a:?} {b:?}: {gap}, {near}");
    assert!((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t));
    let there = a.0.lerp(a.1, s) - b.0.lerp(b.1, t);
    assert!((there.length() - gap).abs() < 1e-9, "{a:?} {b:?}: {s} {t}");
  }

  #[test]
  fn r640_the_gap_is_that_of_a_walk_of_1000_steps() {
    let mut rng = Rng::new(640);
    for _ in 0..200 {
      let (p, q) = (point(&mut rng), point(&mut rng));
      let (r, s) = (point(&mut rng), point(&mut rng));
      check((p, q), (r, s));
      // One of them, or both, a point.
      check((p, q), (r, r));
      check((p, p), (r, s));
      check((p, p), (r, r));
      // Parallel, on one line, and crossing in the middle.
      let way = q - p;
      check((p, q), (r, r + way * 0.4));
      check((p, q), (r + way, r));
      check((p, q), (p + way * 1.5, p + way * 2.0));
      let middle = p.lerp(q, 0.5);
      check((p, q), (r, middle + (middle - r)));
    }
  }

  #[test]
  fn r640_the_gap_of_an_arrow_and_the_heart_it_flies_by() {
    // It flies along x, one block over the point 0, and is over it after a
    // quarter of its way.
    let way = (Vec3::new(-1.0, 1.0, 0.0), Vec3::new(3.0, 1.0, 0.0));
    let (gap, share, _) = segment_gap(way, (Vec3::ZERO, Vec3::ZERO));
    assert!((gap - 1.0).abs() < 1e-12, "{gap}");
    assert!((share - 0.25).abs() < 1e-12, "{share}");
  }
}
