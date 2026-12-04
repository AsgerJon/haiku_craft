//! AcquireStatus: what the window's surface answered when it was asked
//! for the texture of the next frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the surface answered when it was asked for its next texture (lag
/// stage 27, the present to the window).
///
/// It is the answer of `wgpu::Surface::get_current_texture` without the
/// texture, so the rules that follow from it (`SurfaceState::acquired`)
/// hold no GPU handle and are tested without a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AcquireStatus {
  /// A texture came, and it fits the window.
  Good,
  /// A texture came and can be shown, but the surface no longer matches
  /// the window as well as it could.
  Suboptimal,
  /// No texture came within the time the surface waits for one.
  Timeout,
  /// No texture came because the window is hidden.
  Occluded,
  /// No texture came because the configuration no longer fits the
  /// window, as after a resize.
  Outdated,
  /// No texture came because the surface is lost.
  Lost,
  /// No texture came because the request was not valid.
  Validation,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AcquireStatus {
  /// The status of `current`, and the texture that came with it: one for
  /// `Good` and for `Suboptimal`, none for every other status.
  pub(crate) fn split(
    current: wgpu::CurrentSurfaceTexture,
  ) -> (AcquireStatus, Option<wgpu::SurfaceTexture>) {
    use wgpu::CurrentSurfaceTexture as Current;
    match current {
      Current::Success(texture) => (AcquireStatus::Good, Some(texture)),
      Current::Suboptimal(texture) => {
        (AcquireStatus::Suboptimal, Some(texture))
      }
      Current::Timeout => (AcquireStatus::Timeout, None),
      Current::Occluded => (AcquireStatus::Occluded, None),
      Current::Outdated => (AcquireStatus::Outdated, None),
      Current::Lost => (AcquireStatus::Lost, None),
      Current::Validation => (AcquireStatus::Validation, None),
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
  fn an_answer_without_a_texture_keeps_its_status() {
    // The two answers with a texture need a surface, so only the five
    // without one can be made here.
    use wgpu::CurrentSurfaceTexture as Current;
    let cases = [
      (Current::Timeout, AcquireStatus::Timeout),
      (Current::Occluded, AcquireStatus::Occluded),
      (Current::Outdated, AcquireStatus::Outdated),
      (Current::Lost, AcquireStatus::Lost),
      (Current::Validation, AcquireStatus::Validation),
    ];
    for (current, expected) in cases {
      let (status, texture) = AcquireStatus::split(current);
      assert_eq!(status, expected);
      assert!(texture.is_none(), "{expected:?} came with a texture");
    }
  }
}
