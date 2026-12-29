//! MeshRange: the hold on the faces of one section mesh on the GPU.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::{Arc, Mutex};

use crate::mesh_place::MeshPlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The panic message when the list of returned places cannot be used: a
/// thread panicked while it held the list, which nothing here does.
pub(crate) const RETURNED_MESSAGE: &str =
  "no thread panics while it holds the returned places";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The places of the meshes that nobody holds any more, which
/// `GpuSections` takes back before it looks for room.
pub(crate) type ReturnedPlaces = Arc<Mutex<Vec<MeshPlace>>>;

/// The faces of one section mesh on the GPU, kept for as long as this
/// lives (R583).
///
/// It is not cloned, and its place comes back when it is dropped. So a
/// place cannot be lost or given back twice, however a mesh goes: with a
/// newer one, with its chunk, with its world, or because it came too late.
/// The GPU takes its work in the order it is given, so a place that is
/// written again does not change a frame that was submitted before.
#[derive(Debug)]
pub(crate) struct MeshRange {
  /// Where the faces lie.
  place: MeshPlace,
  /// The list the place goes to in the end.
  returned: ReturnedPlaces,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshRange {
  /// The hold on `place`, which goes to `returned` in the end.
  pub(crate) fn new(
    place: MeshPlace,
    returned: &ReturnedPlaces,
  ) -> MeshRange {
    MeshRange {
      place,
      returned: Arc::clone(returned),
    }
  }

  /// Where the faces lie.
  pub(crate) fn place(&self) -> MeshPlace {
    self.place
  }
}

impl Drop for MeshRange {
  fn drop(&mut self) {
    let mut returned = self.returned.lock().expect(RETURNED_MESSAGE);
    returned.push(self.place);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r583_a_dropped_mesh_gives_its_place_back() {
    let returned = ReturnedPlaces::default();
    let place = MeshPlace {
      page: 1,
      first: 4,
      units: 2,
      faces: [20, 0, 0],
      order: None,
    };
    let range = MeshRange::new(place, &returned);
    assert_eq!(range.place(), place);
    assert!(returned.lock().expect(RETURNED_MESSAGE).is_empty());
    drop(range);
    let list = returned.lock().expect(RETURNED_MESSAGE);
    assert_eq!(*list, vec![place]);
  }
}
