//! ViewFrustum: the part of the world a camera can see, as six planes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::camera::Camera;
use crate::entity_range::far_coord;
use crate::renderer::view_basis;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The planes of a view: near, far, left, right, lower, and upper
/// (structural, R583).
const PLANES: usize = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The six planes that bound what a camera sees, for boxes of terrain
/// (R22, R583).
///
/// Each plane is a direction and a number: a point `p` lies on the seen
/// side when the dot product of `p` minus the eye with the direction,
/// plus the number, is not below 0. The directions have no unit length,
/// since only the sign counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewFrustum {
  /// Where the camera is.
  eye: Vec3,
  /// The planes, each with the direction that points into the view.
  planes: [(Vec3, f64); PLANES],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ViewFrustum {
  /// The view of `cam`. `tangents` are the tangents of half the
  /// horizontal and vertical field of the frame (`half_tangents`).
  pub(crate) fn new(cam: &Camera, tangents: (f64, f64)) -> ViewFrustum {
    let (forward, right, up) = view_basis(cam);
    let (tx, ty) = tangents;
    ViewFrustum {
      eye: cam.eye,
      planes: [
        (forward, -f64::from(cam.near)),
        (-forward, f64::from(cam.far)),
        (forward * tx + right, 0.0),
        (forward * tx - right, 0.0),
        (forward * ty + up, 0.0),
        (forward * ty - up, 0.0),
      ],
    }
  }

  /// Where the camera is.
  pub(crate) fn eye(&self) -> Vec3 {
    self.eye
  }

  /// Whether the box from `min` to `max` may reach the view.
  ///
  /// The box is left out when it lies wholly beyond one plane, which is
  /// when its corner that lies farthest along the direction of the plane
  /// does. The planes are linear, so this is the test of all eight
  /// corners with one corner a plane (R22, R583).
  pub(crate) fn reaches(&self, min: Vec3, max: Vec3) -> bool {
    let (low, high) = (min - self.eye, max - self.eye);
    self.planes.iter().all(|&(inward, offset)| {
      let corner = Vec3::new(
        far_coord(inward.x, low.x, high.x),
        far_coord(inward.y, low.y, high.y),
        far_coord(inward.z, low.z, high.z),
      );
      corner.dot(inward) + offset >= 0.0
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::renderer::half_tangents;
  use haiku_core::Rng;

  /// A camera at `eye` with the view angles `turn`: yaw, pitch and roll.
  fn camera(eye: Vec3, turn: (f32, f32, f32)) -> Camera {
    Camera {
      eye,
      yaw: turn.0,
      pitch: turn.1,
      roll: turn.2,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 256.0,
    }
  }

  /// The test the renderer made before R583: whether not all of the eight
  /// corners of the box lie beyond the same plane, in camera space.
  fn reaches_by_corners(
    cam: &Camera,
    tangents: (f64, f64),
    min: Vec3,
    max: Vec3,
  ) -> bool {
    let (forward, right, up) = view_basis(cam);
    let mut beyond = [true; PLANES];
    for corner in 0..8 {
      let pick = |bit: usize, low: f64, high: f64| {
        if corner & bit == 0 { low } else { high }
      };
      let d = Vec3::new(
        pick(1, min.x, max.x),
        pick(2, min.y, max.y),
        pick(4, min.z, max.z),
      ) - cam.eye;
      let (x, y, z) = (d.dot(right), d.dot(up), d.dot(forward));
      let sides = [
        z < f64::from(cam.near),
        z > f64::from(cam.far),
        x < -z * tangents.0,
        x > z * tangents.0,
        y < -z * tangents.1,
        y > z * tangents.1,
      ];
      for (all, side) in beyond.iter_mut().zip(sides) {
        *all &= side;
      }
    }
    !beyond.into_iter().any(|all| all)
  }

  #[test]
  fn frustum_keeps_a_section_ahead_and_culls_one_behind() {
    let cam = camera(Vec3::ZERO, (0.0, 0.0, 0.0));
    let view = ViewFrustum::new(&cam, half_tangents(&cam, 64, 64));
    let side = Vec3::new(16.0, 16.0, 16.0);
    let ahead = Vec3::new(-8.0, -8.0, 20.0);
    let behind = Vec3::new(-8.0, -8.0, -40.0);
    assert!(view.reaches(ahead, ahead + side));
    assert!(!view.reaches(behind, behind + side));
    assert_eq!(view.eye(), Vec3::ZERO);
  }

  #[test]
  fn r583_one_corner_a_plane_decides_as_all_eight_corners_do() {
    let mut rng = Rng::new(583);
    let mut kept = 0;
    let rounds = 4_000;
    for _ in 0..rounds {
      let eye = Vec3::new(
        rng.next_f64() * 200.0 - 100.0,
        rng.next_f64() * 200.0 - 100.0,
        rng.next_f64() * 200.0 - 100.0,
      );
      let turn = (
        rng.next_f32() * 360.0,
        rng.next_f32() * 180.0 - 90.0,
        rng.next_f32() * 60.0 - 30.0,
      );
      let cam = camera(eye, turn);
      let tangents = half_tangents(&cam, 160, 90);
      let view = ViewFrustum::new(&cam, tangents);
      let min = Vec3::new(
        rng.next_f64() * 600.0 - 300.0,
        rng.next_f64() * 600.0 - 300.0,
        rng.next_f64() * 600.0 - 300.0,
      );
      let max = min + Vec3::new(16.0, 16.0 + rng.next_f64() * 200.0, 16.0);
      let expected = reaches_by_corners(&cam, tangents, min, max);
      assert_eq!(view.reaches(min, max), expected, "{cam:?} {min:?}");
      kept += usize::from(expected);
    }
    assert!(kept > 0 && kept < rounds, "{kept} of {rounds} boxes kept");
  }
}
