//! DragonPose: where the dragon is and how she holds herself
//! (docs/dragon_design.md, 6.1, 20, 23 and 24.1; R640, R649, R700).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Turn, Vec3};

use crate::dragon_face::DragonFace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far her jaw opens, in degrees (APPROX).
pub(crate) const JAW: f64 = 35.0;

/// The links of her tail (`DragonFrame::tail`), each of which has its share
/// of the bend of the whole.
const LINKS: f64 = 12.0;

/// How far the ribs stand apart when she cries, in degrees (APPROX, R641).
const CRY_DOORS: f64 = 16.0;

/// The length of what is left between two directions below which they look
/// opposite ways (structural).
const OPPOSITE: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every angle of her body in radians, her place in the land, and what of
/// her shines. In a pair the right one comes first, then the left one. Each
/// `Turn` is that of the joint itself, so the two of a pair have opposite
/// yaws and rolls.
///
/// The poses named here stand at the origin and look south. Who flies her
/// sets `heart`, `ahead` and `roll`.
#[derive(Clone, Debug, PartialEq)]
pub struct DragonPose {
  /// The place of her heart, which is what her flight steers.
  pub heart: Vec3,
  /// The way she looks, of any length but 0.
  pub ahead: Vec3,
  /// How far her left side is raised, in radians.
  pub roll: f64,
  /// How far her breast stands open before her heart, in radians: the skin
  /// parts there and the ribs swing aside.
  pub doors: f64,
  /// The five joints of her neck, from the breast on.
  pub neck: [Turn; 5],
  /// The joint of her head, without what her face adds to it.
  pub head: Turn,
  /// The joints of her wings at the shoulders.
  pub arm: [Turn; 2],
  /// The joints in the middle of her wings.
  pub hand: [Turn; 2],
  /// How far her fore legs stand outward, in radians. Since R649 she has
  /// none that are drawn.
  pub fore_out: f64,
  /// The three joints of a fore leg, nose down, in radians. See `fore_out`.
  pub fore: [f64; 3],
  /// The three joints of a hind leg, nose down, in radians. With the first
  /// at a right angle the leg lies level, outward and back, and spreads its
  /// skin like a second pair of wings.
  pub hind: [f64; 3],
  /// The joint of each of the first four links of her tail, and of each of
  /// the eight behind them.
  pub tail: [Turn; 2],
  /// Her face.
  pub face: DragonFace,
  /// How far a beat has swollen her heart, 0 to 1.
  pub beat: f64,
  /// How bright her heart shines, 0 to 1.
  pub shine: f64,
  /// How far the night has come over her, 0 to 1 (section 23.3 of the
  /// design). It runs from her heart to snout, wing tips and tail.
  pub anger: f64,
  /// How white she is before her end, 0 to 1.
  pub white: f64,
  /// How bright her wounds light up from inside when she cries, 0 to 1.
  pub glow: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonPose {
  /// She glides, with her wings spread. This one and the eight others are
  /// our own, and `look/poses.py` drew them first (APPROX, R649).
  pub const GLIDE: DragonPose = DragonPose {
    heart: Vec3::ZERO,
    ahead: Vec3::new(0.0, 0.0, 1.0),
    roll: 0.0,
    doors: 0.0,
    neck: nods([-16.0, -8.0, 2.0, 12.0, 14.0]),
    head: nod(0.0),
    arm: pair(0.0, 13.0, 0.0),
    hand: pair(0.0, -5.0, 0.0),
    fore_out: 8.0_f64.to_radians(),
    fore: radians([75.0, 20.0, -10.0]),
    hind: radians([90.0, 0.0, 0.0]),
    tail: tail(0.0, -2.0, 1.0),
    face: open(2.0),
    beat: 0.0,
    shine: 0.0,
    anger: 0.0,
    white: 0.0,
    glow: 0.0,
  };

  /// Her wings are up, at the top of a beat.
  pub const UP: DragonPose = DragonPose {
    neck: nods([-12.0, -6.0, 2.0, 10.0, 12.0]),
    arm: pair(-4.0, 40.0, 0.0),
    hand: pair(-6.0, -4.0, 0.0),
    ..DragonPose::GLIDE
  };

  /// Her wings are down, at the bottom of a beat.
  pub const DOWN: DragonPose = DragonPose {
    neck: nods([-19.0, -10.0, 2.0, 14.0, 16.0]),
    arm: pair(6.0, -24.0, 0.0),
    hand: pair(4.0, -10.0, 0.0),
    ..DragonPose::GLIDE
  };

  /// A pass: her breast stands open, her neck is drawn back over it in an
  /// S, and the heart comes first. The skin of her wings hangs toward him.
  pub const DIVE: DragonPose = DragonPose {
    doors: 112.0_f64.to_radians(),
    neck: nods([-92.0, -10.0, 40.0, 42.0, 26.0]),
    head: nod(14.0),
    arm: pair(10.0, 32.0, 24.0),
    hand: pair(8.0, -22.0, 0.0),
    fore_out: 26.0_f64.to_radians(),
    fore: radians([72.0, 24.0, -30.0]),
    hind: radians([84.0, 8.0, 0.0]),
    tail: tail(0.0, -1.0, 1.0),
    face: open(36.0),
    ..DragonPose::GLIDE
  };

  /// Her wings and her legs are raised steeply, close to her body: so she
  /// comes past what stands beside her way, and nothing of her drags over
  /// the ground (APPROX, R701). `Dragon` takes from it what it needs.
  pub const RAISED: DragonPose = DragonPose {
    arm: pair(4.0, 66.0, 6.0),
    hand: pair(-6.0, -34.0, 0.0),
    hind: radians([140.0, 0.0, 0.0]),
    ..DragonPose::DIVE
  };

  /// She lies on the ground, on her belly and on her wings, which are swept
  /// back. Her neck lies in an S, and her head is level.
  pub const LIE: DragonPose = DragonPose {
    neck: [
      bend(49.6, 3.0),
      bend(-29.6, 3.0),
      bend(-65.0, -2.0),
      bend(-15.0, -2.0),
      bend(88.0, -2.0),
    ],
    // The turns of the neck lean her head to one side; this levels it.
    head: Turn {
      roll: 5.5_f64.to_radians(),
      ..bend(-28.0, 0.0)
    },
    arm: pair(-8.0, -16.0, 0.0),
    hand: pair(-32.0, 18.0, 0.0),
    fore_out: 14.0_f64.to_radians(),
    fore: radians([-82.0, -6.0, 0.0]),
    hind: radians([74.0, 14.0, 3.0]),
    tail: tail(70.0, -3.2, 1.6),
    ..DragonPose::GLIDE
  };

  /// She has lost: her head is sunk to the ground.
  pub const DEFEAT: DragonPose = DragonPose {
    face: DragonFace {
      jaw: 0.05,
      bow: 1.0,
      ..open(0.0)
    },
    ..DragonPose::LIE
  };

  /// She smiles. A long snout seen from before it hides both eyes and the
  /// mouth, so she lays her head aside, to her right, and looks at him with
  /// her left eye alone, as a bird or a lizard does. So he sees the whole
  /// long face from its side, and the corner of the mouth that rises. Her
  /// head lies nearly on the ground: large as she is, the eye that looks at
  /// him would be far over his else (R700).
  pub const SMILE: DragonPose = DragonPose {
    neck: [
      bend(14.0, 14.0),
      bend(12.0, 2.0),
      bend(-6.0, -4.0),
      bend(-20.0, -9.0),
      bend(-26.0, -5.0),
    ],
    head: bend(-26.0, 5.0),
    face: DragonFace {
      jaw: 0.03,
      corners: 1.0,
      lids: 1.0,
      bow: 0.0,
      tilt: 1.0,
    },
    ..DragonPose::LIE
  };

  /// She cries as she lies. Her neck stands up and her head comes down
  /// toward him, so that he sees into her throat, and her wings stand up
  /// with their skin toward him, so that he sees the light break through it.
  /// Her head is 10 blocks over him, so it comes down farther (R700).
  pub const LYING_CRY: DragonPose = DragonPose {
    neck: nods([-38.0, -18.0, 18.0, 36.0, 20.0]),
    head: nod(12.0),
    arm: pair(-6.0, 48.0, 26.0),
    hand: pair(2.0, -30.0, 0.0),
    doors: CRY_DOORS.to_radians(),
    face: open(JAW),
    shine: 1.0,
    glow: 1.0,
    ..DragonPose::LIE
  };

  /// She cries in the air: neck and head thrown back, she hangs from her
  /// raised wings, and legs and tail hang from her. It is the end by arrows,
  /// so the night is still in her.
  pub const HANGING_CRY: DragonPose = DragonPose {
    neck: nods([-44.0, -20.0, 4.0, 10.0, 8.0]),
    head: nod(-24.0),
    arm: pair(6.0, 34.0, 0.0),
    hand: pair(8.0, -10.0, 0.0),
    hind: radians([60.0, 14.0, 4.0]),
    tail: tail(0.0, -6.0, -3.0),
    doors: CRY_DOORS.to_radians(),
    face: open(JAW),
    shine: 1.0,
    anger: 1.0,
    glow: 1.0,
    ..DragonPose::GLIDE
  };

  /// This pose `share` of the way to `to`, number by number. Of two that
  /// look opposite ways, between which no way is the middle one, it looks
  /// as the nearer one does.
  pub fn mix(&self, to: &DragonPose, share: f64) -> DragonPose {
    let part = |a: f64, b: f64| a + (b - a) * share;
    let ahead = self.ahead.lerp(to.ahead, share);
    let ahead = if ahead.length() > OPPOSITE {
      ahead
    } else if share < 0.5 {
      self.ahead
    } else {
      to.ahead
    };
    DragonPose {
      heart: self.heart.lerp(to.heart, share),
      ahead,
      roll: part(self.roll, to.roll),
      doors: part(self.doors, to.doors),
      neck: turns(self.neck, to.neck, share),
      head: self.head.mix(to.head, share),
      arm: turns(self.arm, to.arm, share),
      hand: turns(self.hand, to.hand, share),
      fore_out: part(self.fore_out, to.fore_out),
      fore: parts(self.fore, to.fore, share),
      hind: parts(self.hind, to.hind, share),
      tail: turns(self.tail, to.tail, share),
      face: self.face.mix(to.face, share as f32),
      beat: part(self.beat, to.beat),
      shine: part(self.shine, to.shine),
      anger: part(self.anger, to.anger),
      white: part(self.white, to.white),
      glow: part(self.glow, to.glow),
    }
  }
}

/// The turns of one row of joints on the way to those of another.
fn turns<const N: usize>(
  from: [Turn; N],
  to: [Turn; N],
  share: f64,
) -> [Turn; N] {
  std::array::from_fn(|k| from[k].mix(to[k], share))
}

/// The angles of a leg on the way to those of another.
fn parts(from: [f64; 3], to: [f64; 3], share: f64) -> [f64; 3] {
  std::array::from_fn(|k| from[k] + (to[k] - from[k]) * share)
}

/// A joint that nods by `degrees`, nose down.
const fn nod(degrees: f64) -> Turn {
  Turn::nod(degrees.to_radians())
}

/// A joint that turns to her left by `aside` degrees and nods by `down`.
const fn bend(aside: f64, down: f64) -> Turn {
  Turn {
    yaw: aside.to_radians(),
    pitch: down.to_radians(),
    roll: 0.0,
  }
}

/// The joints of the neck, which nod by these degrees.
const fn nods(neck: [f64; 5]) -> [Turn; 5] {
  let [a, b, c, d, e] = neck;
  [nod(a), nod(b), nod(c), nod(d), nod(e)]
}

/// The joints of a leg, of these degrees.
const fn radians(leg: [f64; 3]) -> [f64; 3] {
  let [a, b, c] = leg;
  [a.to_radians(), b.to_radians(), c.to_radians()]
}

/// The two joints of the wings that are swept ahead by `ahead` degrees, or
/// back when it is below 0, raised by `lift`, and whose skin hangs down
/// behind the bone by `hang`, the right one first.
const fn pair(ahead: f64, lift: f64, hang: f64) -> [Turn; 2] {
  let (yaw, roll) = (ahead.to_radians(), lift.to_radians());
  let pitch = -hang.to_radians();
  [
    Turn {
      yaw,
      pitch,
      roll: -roll,
    },
    Turn {
      yaw: -yaw,
      pitch,
      roll,
    },
  ]
}

/// The joints of a tail that is bent by `aside` degrees to the side in all,
/// and by `first` and `then` downward at each of its first and of its other
/// links.
const fn tail(aside: f64, first: f64, then: f64) -> [Turn; 2] {
  let yaw = (aside / LINKS).to_radians();
  [
    Turn {
      yaw,
      pitch: first.to_radians(),
      roll: 0.0,
    },
    Turn {
      yaw,
      pitch: then.to_radians(),
      roll: 0.0,
    },
  ]
}

/// A calm face with the jaw open by `degrees`.
const fn open(degrees: f64) -> DragonFace {
  DragonFace {
    jaw: (degrees / JAW) as f32,
    corners: 0.0,
    lids: 0.0,
    bow: 0.0,
    tilt: 0.0,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_a_pose_goes_over_into_another() {
    let (from, to) = (&DragonPose::DIVE, &DragonPose::LIE);
    assert_eq!(&from.mix(to, 0.0), from);
    let half = from.mix(to, 0.5);
    assert!((half.doors.to_degrees() - 56.0).abs() < 1e-9);
    assert!((half.arm[1].roll.to_degrees() - 8.0).abs() < 1e-9);
    assert!((half.neck[4].pitch.to_degrees() - 12.0).abs() < 1e-9);
    assert!((half.hind[2].to_degrees() - 1.5).abs() < 1e-9);
    assert!((half.face.jaw - 19.0 / 35.0).abs() < 1e-6);
    let there = DragonPose {
      heart: Vec3::new(4.0, 8.0, -2.0),
      ahead: Vec3::new(1.0, 0.0, 0.0),
      ..DragonPose::LIE
    };
    let quarter = from.mix(&there, 0.25);
    assert_eq!(quarter.heart, Vec3::new(1.0, 2.0, -0.5));
    assert_eq!(quarter.ahead, Vec3::new(0.25, 0.0, 0.75));
  }

  #[test]
  fn r640_between_two_opposite_ways_she_looks_the_nearer_one() {
    let north = Vec3::new(0.0, 0.0, -1.0);
    let back = DragonPose {
      ahead: north,
      ..DragonPose::GLIDE
    };
    let half = DragonPose::GLIDE.mix(&back, 0.5);
    assert_eq!(half.ahead, north);
    let less = DragonPose::GLIDE.mix(&back, 0.4);
    assert!(less.ahead.z > 0.0, "{:?}", less.ahead);
  }
}
