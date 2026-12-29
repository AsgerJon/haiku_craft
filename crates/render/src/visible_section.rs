//! VisibleSection: one section that a frame draws.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{SectionPos, Vec3};

use crate::mesh_place::MeshPlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One section with something to draw inside the view (R583).
///
/// It holds what a draw needs, so that nothing is looked up for it: where
/// the section is and where it is seen, how far it has faded in, and its
/// place in the terrain grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VisibleSection {
  /// The place of the section in the terrain grid of its layer, which
  /// gives its mesh without a lookup (`TerrainGrid::mesh`).
  pub(crate) id: usize,
  /// The layer whose grid holds the section: 0 the land, and one more than
  /// the place of an End ship in `Scene::ships` for hers (R603).
  pub(crate) layer: u8,
  /// Where the section is, in the coordinates of its own space.
  pub(crate) pos: SectionPos,
  /// The corner with its smallest coordinates in the coordinates of the
  /// eye: that of `pos`, moved by the shift of the layer (R603).
  pub(crate) corner: Vec3,
  /// How far the section has faded in, from 0 to 1 (L5973).
  pub(crate) fade: f32,
  /// Where its faces lie on the GPU, or None on the CPU path and for a
  /// mesh with no face.
  pub(crate) place: Option<MeshPlace>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
