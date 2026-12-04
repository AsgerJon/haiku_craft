//! DisplayPose: where an item model is placed for one display context
//! (spec 13.2.5, R161).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Sixteenths of a block per block, to read the spec's translations
/// (spec 13.2.5).
const SIXTEENTHS: f64 = 16.0;

/// The first-person right-hand display of a flat item, which a handheld
/// tool uses too: rotated (0, -90, 25), translated (1.13, 3.2, 1.13)
/// sixteenths, scale 0.68 (spec 13.2.5). Placed about the hand anchor and
/// drawn at the fixed hand field, it matches the reference clip (R215).
pub(crate) const FIRST_PERSON_FLAT: DisplayPose = DisplayPose {
  rotation: [0.0, -90.0, 25.0],
  translation: Vec3::new(
    1.13 / SIXTEENTHS,
    3.2 / SIXTEENTHS,
    1.13 / SIXTEENTHS,
  ),
  scale: 0.68,
};

/// The first-person right-hand display of a block: rotated (0, 45, 0),
/// scale 0.4, no translation (spec 13.2.5). The left hand is drawn as the
/// mirror of the right (R211), so the spec's left-hand (0, 225, 0) is not
/// used.
pub(crate) const FIRST_PERSON_BLOCK: DisplayPose = DisplayPose {
  rotation: [0.0, 45.0, 0.0],
  translation: Vec3::new(0.0, 0.0, 0.0),
  scale: 0.4,
};

/// The ground display of a flat item: scale 0.5, lifted 2 sixteenths
/// (spec 13.2.5).
pub(crate) const GROUND_FLAT: DisplayPose = DisplayPose {
  rotation: [0.0, 0.0, 0.0],
  translation: Vec3::new(0.0, 2.0 / SIXTEENTHS, 0.0),
  scale: 0.5,
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A display transform of an item model: rotation in degrees about x, y,
/// and z, a translation in blocks, and a scale (spec 13.2.5).
///
/// The model is centred on the origin, and a point `p` is placed by
/// scaling it, rotating it, and translating it, in that order. The
/// rotation turns about z first, then y, then x: with the first-person
/// flat display, that order matches the reference clip, and the other
/// order does not (R215). The frame has x to the right, y up, and z toward
/// the viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DisplayPose {
  /// Rotation in degrees about x, y, and z.
  pub(crate) rotation: [f64; 3],
  /// Translation in blocks.
  pub(crate) translation: Vec3,
  /// Scale in blocks per model block.
  pub(crate) scale: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DisplayPose {
  /// The point `p` of the model, placed by this pose. Each call takes
  /// the sines and cosines of the rotation again, so a caller that
  /// places many points of one model uses `placement`.
  pub(crate) fn apply(&self, p: Vec3) -> Vec3 {
    let scaled = p * self.scale;
    let [x, y, z] = self.turns();
    let turned = rot_x(rot_y(rot_z(scaled, z), y), x);
    turned + self.translation
  }

  /// The placement of this pose as a function of the model point. The
  /// sine and cosine of each rotation are taken once, when the function
  /// is made, so each point then costs only products and sums (lag stage
  /// 27). The function returns what `apply` returns for the same point.
  pub(crate) fn placement(&self) -> impl Fn(Vec3) -> Vec3 {
    let (scale, translation) = (self.scale, self.translation);
    let [x, y, z] = self.turns();
    move |p| rot_x(rot_y(rot_z(p * scale, z), y), x) + translation
  }

  /// The sine and the cosine of the rotation about x, y, and z.
  fn turns(&self) -> [(f64, f64); 3] {
    self.rotation.map(|angle| angle.to_radians().sin_cos())
  }
}

/// `v` rotated about x by the angle of sine `s` and cosine `c`.
fn rot_x(v: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(v.x, v.y * c - v.z * s, v.y * s + v.z * c)
}

/// `v` rotated about y by the angle of sine `s` and cosine `c`.
fn rot_y(v: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
}

/// `v` rotated about z by the angle of sine `s` and cosine `c`.
fn rot_z(v: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_identity_pose_keeps_a_point() {
    let pose = DisplayPose {
      rotation: [0.0; 3],
      translation: Vec3::ZERO,
      scale: 1.0,
    };
    let p = Vec3::new(0.2, -0.3, 0.1);
    assert_eq!(pose.apply(p), p);
  }

  #[test]
  fn a_quarter_turn_about_y_moves_x_to_minus_z() {
    let pose = DisplayPose {
      rotation: [0.0, 90.0, 0.0],
      translation: Vec3::ZERO,
      scale: 1.0,
    };
    let q = pose.apply(Vec3::new(1.0, 0.0, 0.0));
    assert!(q.x.abs() < 1e-12 && (q.z + 1.0).abs() < 1e-12, "{q:?}");
  }

  #[test]
  fn scale_then_translation_places_the_centre() {
    let pose = DisplayPose {
      rotation: [0.0; 3],
      translation: Vec3::new(1.0, 2.0, 3.0),
      scale: 0.5,
    };
    assert_eq!(
      pose.apply(Vec3::new(0.5, 0.0, 0.0)),
      Vec3::new(1.25, 2.0, 3.0)
    );
  }

  #[test]
  fn r215_the_roll_about_z_comes_before_the_turn_about_y() {
    // The flat display's roll of 25 then turn of -90: up (0, 1, 0) rolls
    // to (-sin 25, cos 25, 0), and the turn moves its x onto -z. The other
    // order would leave x at -sin 25 and z at 0.
    let pose = DisplayPose {
      rotation: [0.0, -90.0, 25.0],
      translation: Vec3::ZERO,
      scale: 1.0,
    };
    let q = pose.apply(Vec3::new(0.0, 1.0, 0.0));
    let (s, c) = 25.0_f64.to_radians().sin_cos();
    assert!(q.x.abs() < 1e-12, "{q:?}");
    assert!((q.y - c).abs() < 1e-12, "{q:?}");
    assert!((q.z + s).abs() < 1e-12, "{q:?}");
  }

  #[test]
  fn r215_a_placement_made_once_keeps_the_order_of_the_turns() {
    // As the test above, through the function that takes the sines and
    // cosines once: the roll about z still comes before the turn about y.
    let pose = DisplayPose {
      rotation: [0.0, -90.0, 25.0],
      translation: Vec3::ZERO,
      scale: 1.0,
    };
    let place = pose.placement();
    let q = place(Vec3::new(0.0, 1.0, 0.0));
    let (s, c) = 25.0_f64.to_radians().sin_cos();
    assert!(q.x.abs() < 1e-12, "{q:?}");
    assert!((q.y - c).abs() < 1e-12, "{q:?}");
    assert!((q.z + s).abs() < 1e-12, "{q:?}");
  }

  #[test]
  fn a_placement_made_once_places_every_point_as_apply_does() {
    let poses = [
      FIRST_PERSON_FLAT,
      FIRST_PERSON_BLOCK,
      GROUND_FLAT,
      DisplayPose {
        rotation: [33.0, -71.0, 128.0],
        translation: Vec3::new(0.3, -1.2, 2.5),
        scale: 0.37,
      },
    ];
    let points = [
      Vec3::ZERO,
      Vec3::new(0.5, 0.5, 0.03125),
      Vec3::new(-0.5, 0.25, -0.03125),
      Vec3::new(0.1, -0.4, 0.7),
    ];
    for pose in poses {
      // One function for the pose, used for every point.
      let place = pose.placement();
      for p in points {
        let (once, each) = (place(p), pose.apply(p));
        assert!(
          (once - each).length() < 1e-9,
          "{pose:?} at {p:?}: {once:?} is not {each:?}"
        );
      }
    }
  }
}
