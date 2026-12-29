//! FaceOrder: the order in which the GPU draws the translucent faces of one
//! section mesh (R684).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::clear_faces::ClearFaces;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The translucent faces of one section mesh, with the cell of the eye that
/// their list on the GPU was made for (R684).
///
/// `GpuSections` keeps one for each mesh on the GPU whose faces need an
/// order, for as long as the mesh is there.
#[derive(Debug)]
pub(crate) struct FaceOrder {
  /// Where the faces lie.
  faces: ClearFaces,
  /// The cell of the eye that the list is right for, or None before the
  /// first list.
  eye: Option<[i8; 3]>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FaceOrder {
  /// The order of `faces`, for which there is no list yet.
  pub(crate) fn new(faces: ClearFaces) -> FaceOrder {
    FaceOrder { faces, eye: None }
  }

  /// Whether there is a list. Until then the faces are drawn in the order of
  /// the mesh.
  pub(crate) fn is_listed(&self) -> bool {
    self.eye.is_some()
  }

  /// The new list for an eye at `eye` and a section whose lowest corner is
  /// at `corner`, which the caller puts in the place of the last one, or
  /// None when that one is still right.
  pub(crate) fn renewed(
    &mut self,
    corner: Vec3,
    eye: Vec3,
  ) -> Option<Vec<u32>> {
    let cell = self.faces.eye_cell(corner, eye);
    if self.eye.replace(cell) == Some(cell) {
      return None;
    }
    Some(self.faces.back_to_front(cell))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::clear_faces::two_planes;
  use crate::lod::Lod;

  #[test]
  fn r684_a_list_is_made_anew_when_the_eye_enters_another_cell() {
    // The faces lie in the planes y 4 and y 9.
    let faces = ClearFaces::of(&two_planes(1), Lod::Near);
    let mut order = FaceOrder::new(faces.expect("two planes"));
    assert!(!order.is_listed());
    let corner = Vec3::new(16.0, 0.0, 0.0);
    let mut list = |x: f64, y: f64| {
      order.renewed(corner, corner + Vec3::new(x, y, 0.5))
    };
    assert_eq!(list(0.5, 12.0), Some(vec![0, 1]), "from above");
    assert_eq!(list(0.9, 90.0), None, "still over both");
    assert_eq!(list(0.9, -5.0), Some(vec![1, 0]), "from below");
    assert_eq!(list(0.1, -7.0), None);
    assert!(order.is_listed());
  }
}
