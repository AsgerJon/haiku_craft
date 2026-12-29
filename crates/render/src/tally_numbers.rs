//! What of the gates before the challenge rooms is no part of the art but is
//! drawn by numbers: the chain that catches the door of gate 1, the bubbles
//! behind the glass of gate 4, and the light in the cut of gate 5
//! (docs/challenge_gates_design.md, 4; R696).
//!
//! All places are those of the art, in texels (`tally_pose.rs`), and all
//! numbers are our own (APPROX, R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_1_SQRT_2;

use haiku_core::Vec3;

use crate::tally_group::TallyGroup;
use crate::tally_marks::tally_strokes;
use crate::tally_paint::{CUT_SPOTS, LINK_SPOT, RIM_SPOTS, SHEET_SPOT};
use crate::tally_pose::{door_pose, TallyPose};
use crate::tally_quad::TallyQuad;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ends of the chain: the eye in the beam and the one in the door, which
/// goes with it.
const CHAIN: [Vec3; 2] =
  [Vec3::new(36.0, 2.0, 20.5), Vec3::new(12.0, 17.0, 3.0)];

/// How many links it has.
const LINKS: usize = 9;

/// The degrees by which the door is open and leans when the chain is tight,
/// and the texels by which it is longer than its way then.
const TIGHT: (f64, f64) = (100.0, 1.6);
const SLACK: f64 = 0.2;

/// The part of the length that is too much which goes into the bow: it gives
/// a bow of four times its depth over the length.
const BOW: f64 = 0.375;

/// Half the width of a link, and how far it goes into the next one.
const LINK: (f64, f64) = (1.8, 0.7);

/// How many bubbles a window has.
const BUBBLES: u32 = 3;

/// The way of a bubble up its window, from its lower end, and its length.
const BUBBLE_WAY: (f64, f64) = (89.0, 48.0);

/// The side of the first bubble of a window, and of the others.
const BUBBLE_SIDES: (f64, f64) = (1.4, 2.0);

/// The two ends of the cut, at the left and at the right.
const CUT_ENDS: [Vec3; 2] =
  [Vec3::new(0.0, 112.0, 0.0), Vec3::new(96.0, 16.0, 0.0)];

/// Half the depth of the plane in the cut, and the width of the strips on
/// its two sides, in x and in y.
const CUT_DEPTH: f64 = 5.0;
const CUT_STRIP: f64 = 1.5;

/// How far the plane of the lower half stands out, in x and in y: its steps
/// end that much before the cut.
const LOW_STEPS: f64 = -0.5;

/// How much wider than the gap the sheet of light is on each side.
const SHEET_MORE: f64 = 0.7;

/// How far into the stone and the floor something is still drawn, in texels.
pub(crate) const LAP: f64 = 2.0;

/// The opening with `LAP` round it, as left, top, right and bottom.
pub(crate) const OPENING: [f64; 4] =
  [-LAP, -LAP, 96.0 + LAP, 128.0 + LAP];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The links of the chain of gate 1 while its door is at `door`. What the
/// chain is too long hangs down in a bow.
pub(crate) fn tally_chain(door: &TallyPose) -> Vec<TallyQuad> {
  let [from, on_door] = CHAIN;
  let tight = door_pose(TIGHT.0, TIGHT.1).point(on_door);
  let long = (tight - from).length() + SLACK;
  let way = door.point(on_door) - from;
  let straight = way.length();
  let sag = (BOW * straight * (long - straight)).max(0.0).sqrt();
  let place = |link: usize| {
    let part = link as f64 / LINKS as f64;
    let down = 4.0 * sag * part * (1.0 - part);
    from + way * part + Vec3::new(0.0, down, 0.0)
  };
  let (half, into) = LINK;
  (0..LINKS)
    .map(|link| {
      let (begins, ends) = (place(link), place(link + 1));
      let along = (ends - begins).normalized();
      let (begins, ends) = (begins - along * into, ends + along * into);
      // Each link is turned to the last one. None of them hangs upright.
      let side = along.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
      let across = if link % 2 == 1 {
        side * half
      } else {
        along.cross(side) * half
      };
      TallyQuad {
        corners: [
          ends - across,
          ends + across,
          begins + across,
          begins - across,
        ],
        spot: LINK_SPOT,
      }
    })
    .collect()
}

/// The bubbles of gate 4 at the time `time` in ticks: what each moves with,
/// its middle in the opening and its side.
pub(crate) fn tally_bubbles(
  time: f64,
) -> Vec<(TallyGroup, [f64; 2], f64)> {
  let (low, long) = BUBBLE_WAY;
  let mut out = Vec::new();
  for (window, &x) in (0_u32..).zip(tally_strokes(4)) {
    let group = if window == 1 || window == 2 {
      TallyGroup::Mid
    } else {
      TallyGroup::Side
    };
    for bubble in 0..BUBBLES {
      let speed = 0.22 + 0.05 * f64::from((3 * window + 2 * bubble) % 4);
      let begins = f64::from(17 * bubble + 9 * window);
      let y = low - (time * speed + begins).rem_euclid(long);
      let turn = 0.33 * y + f64::from(2 * window) + 1.7 * f64::from(bubble);
      let (first, others) = BUBBLE_SIDES;
      let side = if bubble == 0 { first } else { others };
      out.push((group, [x + 1.7 * turn.sin(), y], side));
    }
  }
  out
}

/// The light in the cut of gate 5 when each half has gone `gap` texels from
/// it and the sheet of light fills `sheet` of the gap: a plane and two
/// strips on each half, and the sheet. `red` is whether a fight runs.
///
/// The halves end in steps, so a smooth plane lies through the outer corners
/// of the steps, and before them, in front and at the back, a strip in the
/// same light. So no dark step is ever seen.
pub(crate) fn tally_cut(gap: f64, sheet: f64, red: bool) -> Vec<TallyQuad> {
  let mut out = Vec::new();
  if gap <= 0.0 {
    return out;
  }
  let way = usize::from(red);
  let aside = gap * FRAC_1_SQRT_2;
  for (shift, inward) in
    [(-aside, -CUT_STRIP), (aside + LOW_STEPS, CUT_STRIP)]
  {
    let Some(ends) = cut_ends(shift) else {
      continue;
    };
    let at = |k: usize, by: f64, z: f64| ends[k] + Vec3::new(by, by, z);
    let deep = CUT_DEPTH;
    out.push(TallyQuad {
      corners: [
        at(0, 0.0, -deep),
        at(0, 0.0, deep),
        at(1, 0.0, deep),
        at(1, 0.0, -deep),
      ],
      spot: CUT_SPOTS[way],
    });
    for z in [deep, -deep] {
      let corners =
        [at(0, 0.0, z), at(1, 0.0, z), at(1, inward, z), at(0, inward, z)];
      let spot = RIM_SPOTS[way];
      out.push(TallyQuad { corners, spot });
    }
  }
  if sheet > 0.0 {
    let half = (gap + SHEET_MORE) * sheet * FRAC_1_SQRT_2;
    let [left, right] = CUT_ENDS;
    let across = Vec3::new(half, half, 0.0);
    out.push(TallyQuad {
      corners: [
        left + across,
        right + across,
        right - across,
        left - across,
      ],
      spot: SHEET_SPOT,
    });
  }
  out
}

/// The ends of the cut on a half that has gone `shift` to the right and as
/// much down, no further than `LAP` into the stone, or None when none of it
/// is in the opening any more.
fn cut_ends(shift: f64) -> Option<[Vec3; 2]> {
  let [from, to] = CUT_ENDS;
  let way = to - from;
  let [left, top, right, bottom] = OPENING;
  let begins = from + Vec3::new(shift, shift, 0.0);
  // The parts of the way at which it comes in at the left or over the floor,
  // and goes out at the right or under the lintel.
  let first = ((left - begins.x) / way.x).max((bottom - begins.y) / way.y);
  let last = ((right - begins.x) / way.x).min((top - begins.y) / way.y);
  let (first, last) = (first.max(0.0), last.min(1.0));
  (first < last).then(|| [begins + way * first, begins + way * last])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_the_chain_goes_from_the_beam_to_the_door_and_is_tight_once() {
    // The lowest point of the chain under the straight way of its ends.
    let bow = |degrees: f64, lean: f64| {
      let door = door_pose(degrees, lean);
      let links = tally_chain(&door);
      assert_eq!(links.len(), 9);
      let middle = |quad: &TallyQuad| {
        let [a, b, c, d] = quad.corners;
        (a + b + c + d) * 0.25
      };
      let [from, to] = [CHAIN[0], door.point(CHAIN[1])];
      let first = middle(&links[0]);
      assert!((first - from).length() < 7.0, "it hangs on the beam");
      assert!((middle(&links[8]) - to).length() < 7.0, "and on the door");
      let half = middle(&links[4]);
      half.y - (from.y + to.y) * 0.5
    };
    let shut = bow(0.0, 0.0);
    let rests = bow(92.0, 1.4);
    let tight = bow(100.0, 1.6);
    assert!(shut > 8.0, "shut it hangs: {shut}");
    assert!(tight < rests && tight < 2.0, "{tight}, {rests}");
  }

  #[test]
  fn r696_the_bubbles_rise_in_their_windows() {
    let at = |time: f64| tally_bubbles(time);
    assert_eq!(at(0.0).len(), 12);
    let mut rose = 0;
    for tick in 0..400 {
      let time = f64::from(tick);
      let pairs = at(time).into_iter().zip(at(time + 0.5));
      for (number, (now, next)) in pairs.enumerate() {
        let x = tally_strokes(4)[number / 3];
        let ([across, y], side) = (now.1, now.2);
        let half = side / 2.0;
        assert!((across - x).abs() + half < 4.0, "beside its glass");
        assert!((41.0..=89.0).contains(&y), "{y}");
        assert_eq!(now.0 == TallyGroup::Mid, (30.0..66.0).contains(&x));
        rose += usize::from(next.1[1] < y);
      }
    }
    assert!(rose > 12 * 400 * 98 / 100, "{rose}: one starts anew at times");
  }

  #[test]
  fn r696_the_light_in_the_cut_lies_on_both_halves_until_they_are_gone() {
    assert!(tally_cut(0.0, 1.0, false).is_empty(), "shut there is no gap");
    let quads = tally_cut(3.0, 1.0, false);
    assert_eq!(quads.len(), 7);
    // The planes stand 3 texels from the cut on both sides, but for the
    // half texel of the steps, and the sheet lies between them.
    let off = |at: Vec3| (at.x + at.y - 112.0) * FRAC_1_SQRT_2;
    assert!((off(quads[0].corners[0]) + 3.0).abs() < 1e-9);
    let low = off(quads[3].corners[0]);
    assert!((low - 3.0 + FRAC_1_SQRT_2).abs() < 1e-9, "{low}");
    let sheet = quads[6].corners.map(off);
    assert!(sheet.iter().all(|at| (at.abs() - 3.7).abs() < 1e-9));
    assert!(quads[6].corners.iter().all(|corner| corner.z == 0.0));
    // The strips go away from the cut, over the stone of their half.
    assert!(off(quads[1].corners[2]) < off(quads[1].corners[1]));
    assert!(off(quads[4].corners[2]) > off(quads[4].corners[1]));
    for gap in [8.0, 24.0, 56.0, 70.0] {
      for quad in tally_cut(gap, 0.0, true) {
        for corner in quad.corners {
          let [left, top, right, bottom] = OPENING;
          let more = CUT_STRIP + 1e-9;
          assert!((left - more..=right + more).contains(&corner.x));
          assert!((top - more..=bottom + more).contains(&corner.y));
        }
        assert_ne!(quad.spot, RIM_SPOTS[0], "it is red");
      }
    }
    assert!(tally_cut(84.0, 0.0, false).is_empty(), "in the wall");
  }
}
