//! A crystal of the towers as it is drawn: a core with ten points like those
//! of an amethyst cluster, and two frames that turn against each other round
//! it (docs/dragon_design.md, 7.1; R641).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Placement, Rgb, Turn, Vec3};
use haiku_mobs::CrystalPose;

use crate::dragon_net::DragonNet;
use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::net_piece::NetPiece;
use crate::sight_pen::SightPen;
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The net of a frame in the sheet, of 16 units to each side.
const FRAME: DragonNet = DragonNet::new((0, 0), [16, 16, 16]);

/// The net of the core.
const CORE: DragonNet = DragonNet::new((64, 0), [16, 16, 16]);

/// The units of a frame and of the core to each side.
const NET_SIDE: f64 = 16.0;

/// The side of the core in blocks (APPROX, R641).
const CORE_SIDE: f64 = 1.6;

/// The two frames: the side in blocks, how many times as fast as the
/// crystal it turns, and how far it stands askew, nodding and leaning, in
/// degrees, so that the two are never one box in another (APPROX, R641).
const FRAMES: [(f64, f64, (f64, f64)); 2] =
  [(2.2, 3.0, (9.0, 0.0)), (2.9, -2.0, (0.0, 6.0))];

/// The ten points of the core: their way in degrees round it and upward, and
/// how far they reach from its middle in blocks. The two that stand upright
/// make it 3.9 high (APPROX, R641).
const POINTS: [(f64, f64, f64); 10] = [
  (20.0, 90.0, 1.95),
  (65.0, -90.0, 1.95),
  (12.0, 38.0, 1.65),
  (101.0, 30.0, 1.55),
  (196.0, 44.0, 1.7),
  (283.0, 26.0, 1.5),
  (55.0, -24.0, 1.5),
  (150.0, -40.0, 1.65),
  (238.0, -30.0, 1.55),
  (330.0, -46.0, 1.6),
];

/// How far each point is turned about its own way against the one before
/// it, in degrees (own art).
const TWIST: f64 = 17.0;

/// The thickness of a point and that of its tip in blocks (APPROX, R641).
const THICK: (f64, f64) = (0.4, 0.24);

/// The length of the tip of a point in blocks (APPROX, R641).
const TIP: f64 = 0.45;

/// Where a point begins, in blocks from the middle: inside of the core.
const ROOT: f64 = 0.5;

/// White.
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// How far the core shines by itself, and the frames in its light: the way
/// of the light of the frame toward white (APPROX, R641).
const CORE_SHINES: f32 = 0.8;

/// See `CORE_SHINES`.
const FRAMES_SHINE: f32 = 0.5;

/// What lies over a crystal whose time runs down (APPROX, R641).
const HURRY: Rgb = Rgb::from_hex(0xFF_30_20);

/// How much of it at the last tick (APPROX, R641).
const HURRY_SHARE: f32 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records a crystal in the pose `pose` as an eye at `eye` sees it, in the
/// light `lit`. One that is farther than `near` blocks away is drawn nearer
/// and smaller, as the dragon is.
pub(crate) fn push_crystal(
  batch: &mut FlatBatch,
  models: &EntityModel,
  lit: Rgb,
  pose: &CrystalPose,
  eye: Vec3,
  near: f64,
) {
  let mut pen = SightPen::new(batch, models, SkinKey::Crystal, eye)
    .within(pose.at, near);
  let hurry = pose.glow.clamp(0.0, 1.0) as f32;
  pen.overlay = (hurry > 0.0).then_some((HURRY, HURRY_SHARE * hurry));
  // It leans toward the south, and turns about its own axis.
  let south = Vec3::new(0.0, 0.0, 1.0);
  let stands = Placement::facing(pose.at, south, 0.0, 1.0)
    .turned(Vec3::ZERO, Turn::nod(pose.lean));

  let start = pen.mark();
  let spin = Turn {
    yaw: pose.turn,
    ..Turn::default()
  };
  let core = stands.turned(Vec3::ZERO, spin);
  pen.piece(&cube(&core, CORE, CORE_SIDE));
  for (number, &(round, up, long)) in (0_u8..).zip(&POINTS) {
    let way = Turn {
      yaw: round.to_radians(),
      pitch: -up.to_radians(),
      roll: (TWIST * f64::from(number)).to_radians(),
    };
    let point = core.turned(Vec3::ZERO, way);
    let neck = long - TIP;
    pen.piece(&needle(&point, THICK.0, 4, (ROOT, neck)));
    pen.piece(&needle(&point, THICK.1, 2, (neck, long)));
  }
  pen.darken_since(start, lit.lerp(WHITE, CORE_SHINES));

  // One sees the far sides of a frame through the near ones.
  pen.see_through = true;
  let start = pen.mark();
  for (side, speed, (nods, leans)) in FRAMES {
    let turn = Turn {
      yaw: speed * pose.turn,
      pitch: nods.to_radians(),
      roll: leans.to_radians(),
    };
    pen.piece(&cube(&stands.turned(Vec3::ZERO, turn), FRAME, side));
  }
  pen.darken_since(start, lit.lerp(WHITE, FRAMES_SHINE));
}

/// `joint` with units that are `size` of its own to the left, up and ahead.
fn sized(joint: &Placement, size: [f64; 3]) -> Placement {
  let [left, up, ahead] = size;
  Placement {
    origin: joint.origin,
    left: joint.left * left,
    up: joint.up * up,
    ahead: joint.ahead * ahead,
  }
}

/// The box of `net` round the origin of `joint`, `side` blocks to each side.
fn cube(joint: &Placement, net: DragonNet, side: f64) -> NetPiece {
  let unit = side / NET_SIDE;
  NetPiece::whole(&sized(joint, [unit; 3]), net, [-0.5 * NET_SIDE; 3])
}

/// A part of a point of the core, `thick` blocks to each side, along the way
/// that `joint` looks from the first to the second of `reach` in blocks. It
/// is cut out of the net of the core, `texels` wide.
fn needle(
  joint: &Placement,
  thick: f64,
  texels: u32,
  reach: (f64, f64),
) -> NetPiece {
  // It is cut from the middle of the box, in its whole depth.
  let from = (16 - texels) / 2;
  let across = thick / f64::from(texels);
  let along = (reach.1 - reach.0) / NET_SIDE;
  let base = [-0.5 * NET_SIDE, -0.5 * NET_SIDE, reach.0 / along];
  NetPiece::whole(&sized(joint, [across, across, along]), CORE, base)
    .part([from, from, 0], [from + texels, from + texels, 16])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;

  use super::*;

  /// What the light of a frame leaves of a colour in these tests.
  const LIT: Rgb = Rgb::from_hex(0x40_40_40);

  /// A crystal at (0, 10, 0) that has turned by `turn`.
  fn floating(turn: f64) -> CrystalPose {
    CrystalPose {
      at: Vec3::new(0.0, 10.0, 0.0),
      turn,
      lean: 0.0,
      glow: 0.0,
    }
  }

  /// The crystal `pose` as an eye 9 blocks north of it sees it, up to
  /// `near` blocks away where it is.
  fn drawn(pose: &CrystalPose, near: f64) -> FlatBatch {
    let models = EntityModel::new(Content::get());
    let mut batch = FlatBatch::new();
    let eye = Vec3::new(0.5, 10.0, -9.0);
    push_crystal(&mut batch, &models, LIT, pose, eye, near);
    batch
  }

  /// The least and the greatest height of the corners of `batch`.
  fn heights(batch: &FlatBatch) -> (f64, f64) {
    let corners = batch.faces().iter().flat_map(|f| f.corners);
    corners.fold((f64::MAX, f64::MIN), |(low, high), corner| {
      (low.min(corner.y), high.max(corner.y))
    })
  }

  #[test]
  fn r641_a_crystal_is_as_large_as_a_hut_and_fits_its_well() {
    for step in 0..60 {
      let batch = drawn(&floating(f64::from(step) * 0.1), 1e9);
      let (low, high) = heights(&batch);
      assert!((high - low - 3.9).abs() < 0.01, "{low} to {high}");
      for corner in batch.faces().iter().flat_map(|f| f.corners) {
        // The well is 5 blocks wide.
        assert!(corner.horizontal_length() < 2.3, "{corner:?}");
      }
    }
    // The two frames are seen from all sides, and the core and its points
    // from those that face the eye.
    let batch = drawn(&floating(0.4), 1e9);
    let faces = batch.faces();
    assert!(faces.iter().all(|f| f.key == SkinKey::Crystal));
    let of_frame = faces.iter().filter(|f| f.rect.0 < 64).count();
    assert_eq!(of_frame, 12);
    assert!((30..126).contains(&(faces.len() - of_frame)));
  }

  #[test]
  fn r641_a_point_is_cut_out_of_the_core_and_ends_in_a_tip() {
    let south = Vec3::new(0.0, 0.0, 1.0);
    let joint = Placement::facing(Vec3::ZERO, south, 0.0, 1.0);
    let sides = needle(&joint, 0.24, 2, (1.5, 1.95)).sides();
    let (front, texels) = sides[0];
    assert_eq!(texels, (64 + 16 + 7, 16 + 7, 2, 2));
    for corner in front {
      let one = Vec3::new(corner.x.abs(), corner.y.abs(), corner.z);
      let off = one - Vec3::new(0.12, 0.12, 1.95);
      assert!(off.length() < 1e-9, "{corner:?}");
    }
    assert_eq!(sides[2].1, (64, 16 + 7, 16, 2));
  }

  #[test]
  fn r641_a_crystal_turns_whole_and_reddens_as_its_time_runs_down() {
    let turned = |turn: f64| -> Vec<Vec3> {
      let batch = drawn(&floating(turn), 1e9);
      batch.faces().iter().flat_map(|f| f.corners).collect()
    };
    // The frames turn 3 and -2 times as fast, so nothing jumps when the
    // turn begins anew.
    let (begun, ended) = (turned(0.0), turned(std::f64::consts::TAU));
    assert_eq!(begun.len(), ended.len());
    for (a, b) in begun.into_iter().zip(ended) {
      assert!((a - b).length() < 1e-9, "{a:?}, {b:?}");
    }
    let mut pose = floating(0.0);
    assert_eq!(drawn(&pose, 1e9).faces()[0].overlay, None);
    pose.glow = 0.5;
    let half = drawn(&pose, 1e9).faces()[0].overlay;
    assert_eq!(half, Some((HURRY, 0.5 * HURRY_SHARE)));
    // It lies on its side with the top toward the south.
    pose.lean = std::f64::consts::FRAC_PI_2;
    let (low, high) = heights(&drawn(&pose, 1e9));
    assert!(high - low < 3.6, "{low} to {high}");
  }

  #[test]
  fn r641_a_far_crystal_is_drawn_nearer() {
    // It is 9 blocks away, and its corners are up to 11.3.
    let near = drawn(&floating(0.4), 4.0);
    let eye = Vec3::new(0.5, 10.0, -9.0);
    for corner in near.faces().iter().flat_map(|f| f.corners) {
      assert!((corner - eye).length() < 5.2, "{corner:?}");
    }
  }
}
