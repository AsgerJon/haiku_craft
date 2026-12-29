//! RenderCounts: the counts of one drawn world (stage 13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The counts of one drawn world, for the lag log (stage 13).
///
/// `draws` counts the draw calls of the section layers and of the
/// batches. `sections_drawn` counts the section meshes in view, and
/// `sections_culled` the meshed sections outside the view frustum.
/// `meshes_held` is the number of meshes cached when the call ends; a
/// section of air has none (R583). It is plain data: it holds no handle
/// and does no I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderCounts {
  /// The draw calls of the section layers and the batches.
  pub draws: u32,
  /// The section meshes in view and drawn.
  pub sections_drawn: u32,
  /// The meshed sections outside the view frustum.
  pub sections_culled: u32,
  /// The section meshes cached when the call ends.
  pub meshes_held: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RenderCounts {
  /// The counts of a world with the given draw calls, sections drawn,
  /// sections culled, and meshes held.
  pub fn new(
    draws: u32,
    sections_drawn: u32,
    sections_culled: u32,
    meshes_held: u32,
  ) -> RenderCounts {
    RenderCounts {
      draws,
      sections_drawn,
      sections_culled,
      meshes_held,
    }
  }

  /// The meshed sections that the frame looked at: the drawn ones and
  /// the culled ones, which together are every non-empty section mesh
  /// in range that has a current level.
  pub fn sections_seen(&self) -> u32 {
    self.sections_drawn + self.sections_culled
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_sections_seen_are_the_drawn_plus_the_culled() {
    let counts = RenderCounts::new(40, 7, 5, 30);
    assert_eq!(counts.sections_seen(), 12);
    assert!(counts.sections_seen() <= counts.meshes_held);
  }

  #[test]
  fn an_empty_frame_counts_zero_everywhere() {
    let counts = RenderCounts::default();
    assert_eq!(counts.draws, 0);
    assert_eq!(counts.sections_seen(), 0);
    assert_eq!(counts.meshes_held, 0);
  }
}
