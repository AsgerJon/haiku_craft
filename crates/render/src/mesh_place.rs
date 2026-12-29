//! MeshPlace: where the faces of one section mesh lie on the GPU.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::packed_faces::FACE_BYTES;
use crate::section_mesh::LAYERS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The faces of one unit of a page, the least that a mesh takes. APPROX:
/// our own choice. A mesh leaves half a unit empty on average, 640 bytes,
/// and pages that are cut in units keep fewer holes too small to use.
pub(crate) const UNIT_FACES: u32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The units that a section mesh takes in a page of `GpuSections` (R583).
///
/// The faces of its layers follow each other from the first unit on, in
/// the order of the draws (`layer_index`). Behind them lies the list of the
/// corners of the translucent faces, when these need an order (R684).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MeshPlace {
  /// The page, by its place in the list of pages.
  pub(crate) page: u32,
  /// The first unit.
  pub(crate) first: u32,
  /// The number of units.
  pub(crate) units: u32,
  /// The faces of each layer.
  pub(crate) faces: [u32; LAYERS],
  /// The place in `GpuSections` of the order of the translucent faces, or
  /// None when any order will do (R684).
  pub(crate) order: Option<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshPlace {
  /// The faces of layer `layer`: how many faces lie before them in the
  /// page, and their number.
  pub(crate) fn span(&self, layer: usize) -> (u32, u32) {
    let before: u32 = self.faces[..layer].iter().sum();
    (self.first * UNIT_FACES + before, self.faces[layer])
  }

  /// The bytes of the page that lie before the list of the mesh, which
  /// follows its last face (R684).
  pub(crate) fn list_offset(&self) -> u64 {
    let faces: u32 = self.faces.iter().sum();
    u64::from(self.first * UNIT_FACES + faces) * FACE_BYTES
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r583_the_layers_of_a_mesh_follow_each_other() {
    let place = MeshPlace {
      page: 0,
      first: 3,
      units: 2,
      faces: [10, 0, 7],
      order: None,
    };
    assert_eq!(place.span(0), (48, 10));
    assert_eq!(place.span(1), (58, 0));
    assert_eq!(place.span(2), (58, 7));
    assert_eq!(place.list_offset(), 65 * 80, "behind the last face");
  }
}
