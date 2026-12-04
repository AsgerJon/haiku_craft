//! Shown: what `Renderer::show` did with the frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `Renderer::show` did with the frame (lag stage 27, the present
/// to the window). A failure is not among the outcomes: `show` returns
/// it as an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
  /// The frame was drawn into the window's surface and presented.
  Presented {
    /// The time the call spent sending the changed rows of the overlay
    /// and the tables of the screen effects to the GPU queue. The lag
    /// log counts it as an upload. The rest of the call is the present:
    /// the wait for the surface's texture, the composite pass with its
    /// submit, and the present itself.
    upload: Duration,
  },
  /// The surface gave no texture in time, or the window is hidden.
  /// Nothing was shown, and nothing is wrong: the next frame asks again.
  Skipped,
  /// The surface no longer fits the window, as after a resize. Nothing
  /// was shown, and the surface is configured again before the next
  /// frame. The caller reads the window's size again and gives it to
  /// `Renderer::resize`, so that the new configuration has that size.
  Outdated,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Shown {
  /// The time the call spent on its upload: that of a presented frame,
  /// and zero for a frame that was not shown, which uploads nothing.
  pub fn upload(self) -> Duration {
    match self {
      Shown::Presented { upload } => upload,
      Shown::Skipped | Shown::Outdated => Duration::ZERO,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn only_a_presented_frame_has_an_upload() {
    let upload = Duration::from_micros(360);
    assert_eq!(Shown::Presented { upload }.upload(), upload);
    assert_eq!(Shown::Skipped.upload(), Duration::ZERO);
    assert_eq!(Shown::Outdated.upload(), Duration::ZERO);
  }
}
