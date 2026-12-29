//! TotemFlight: the flight of the totem at the viewer, as a pure function
//! of the time (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f32::consts::{PI, TAU};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest height of the picture, as a share of the height of the
/// screen (the README, the field `size_scale`).
const PEAK: f32 = 0.57;

/// The turns that the picture makes on its way (the README: "up to two
/// and a half turns").
const TURNS: f32 = 2.5;

/// How much farther off the flight starts than it ends, in distances of
/// the end: the picture starts at a nineteenth of its largest size.
/// APPROX.
const FAR: f32 = 18.0;

/// The share of the time after which the picture has arrived. APPROX.
const ARRIVED: f32 = 0.55;

/// The share of the time after which the picture no longer turns, so that
/// it can be looked at while it is near. APPROX.
const STEADY: f32 = 0.7;

/// The share of the time after which the picture falls away again, so
/// that it does not end at its largest. APPROX.
const LEAVES: f32 = 0.85;

/// How far the picture swings out to its side, as a share of the shorter
/// side of the screen. APPROX.
const SWING: f32 = 0.2;

/// How far the picture bobs up and down, as a share of the shorter side
/// of the screen. APPROX.
const BOB: f32 = 0.03;

/// The bobs in the time of the flight. APPROX.
const BOBS: f32 = 2.0;

/// How far the picture leans to a side as it wobbles, in degrees. APPROX.
const LEAN: f32 = 14.0;

/// The wobbles in the time of the flight. APPROX.
const WOBBLES: f32 = 3.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the totem is on its flight at the viewer (the README, the motion
/// `vanilla_totem`): it comes from the distance, turns up to two and a
/// half times and shows its mirrored back while it faces away, swings out
/// to one side, wobbles, and is at its largest 57 percent as high as the
/// screen.
///
/// The README gives the motion in these words only. Every curve is our
/// own (APPROX).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TotemFlight {
  /// The height of the picture as a share of the height of the screen.
  pub size: f32,
  /// How far the picture faces the viewer: 1 when it is seen straight on,
  /// 0 when it is seen from its edge, and -1 when it is turned away.
  pub facing: f32,
  /// How far the centre is to the right of the centre of the screen, as a
  /// share of the shorter side of the screen.
  pub aside: f32,
  /// How far the centre is below the centre of the screen, as a share of
  /// the shorter side of the screen.
  pub below: f32,
  /// The lean of the picture, in degrees clockwise.
  pub lean: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemFlight {
  /// The flight at `time`, from 0 at its start to 1 at its end. `side` is
  /// 1 for a flight that swings out to the right and -1 for one to the
  /// left.
  pub fn at(time: f32, side: f32) -> TotemFlight {
    let time = time.clamp(0.0, 1.0);
    // The way that is left falls with its cube, so that the picture slows
    // down as it comes near, and the size is one over the distance.
    let way = 1.0 - (time / ARRIVED).min(1.0);
    let near = 1.0 / (1.0 + FAR * way * way * way);
    let gone = ((time - LEAVES) / (1.0 - LEAVES)).max(0.0);
    let unturned = 1.0 - (time / STEADY).min(1.0);
    TotemFlight {
      size: PEAK * near * (1.0 - gone * gone),
      facing: (TURNS * unturned * unturned * TAU).cos(),
      aside: side * SWING * (time * PI).sin(),
      below: BOB * (time * BOBS * TAU).sin(),
      lean: side * LEAN * (time * WOBBLES * TAU).sin(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The flight at every hundredth of its time, to the right.
  fn flight() -> Vec<TotemFlight> {
    (0..=100)
      .map(|step| TotemFlight::at(step as f32 / 100.0, 1.0))
      .collect()
  }

  #[test]
  fn r580_the_totem_comes_from_afar_and_peaks_at_57_percent() {
    let flight = flight();
    assert!((flight[0].size - 0.03).abs() < 1e-3, "{}", flight[0].size);
    for pair in flight[..=55].windows(2) {
      assert!(pair[1].size > pair[0].size, "{pair:?}");
    }
    let largest = flight.iter().map(|f| f.size).fold(0.0, f32::max);
    assert!((largest - 0.57).abs() < 1e-6, "{largest}");
    assert_eq!(flight[70].size, largest, "it stays near for a while");
    assert_eq!(flight[100].size, 0.0, "and is gone at the end");
  }

  #[test]
  fn r580_the_totem_turns_two_and_a_half_times() {
    let flight = flight();
    assert!(flight[0].facing < -0.999, "it starts turned away");
    assert_eq!(flight[100].facing, 1.0, "it ends facing the viewer");
    // Two and a half turns pass the edge five times.
    let edges = flight
      .windows(2)
      .filter(|pair| (pair[0].facing < 0.0) != (pair[1].facing < 0.0))
      .count();
    assert_eq!(edges, 5);
  }

  #[test]
  fn r580_the_totem_swings_to_its_side_and_comes_back() {
    let right = TotemFlight::at(0.5, 1.0);
    let left = TotemFlight::at(0.5, -1.0);
    assert!((right.aside - 0.2).abs() < 1e-6, "{}", right.aside);
    assert_eq!(left.aside, -right.aside);
    for time in [0.0, 1.0] {
      let at = TotemFlight::at(time, 1.0);
      assert!(at.aside.abs() < 1e-5, "{time}: {}", at.aside);
    }
    let leans = flight();
    assert!(leans.iter().any(|f| f.lean > 13.0), "it wobbles");
    assert!(leans.iter().any(|f| f.lean < -13.0), "to both sides");
  }
}
