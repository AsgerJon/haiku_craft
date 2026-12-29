//! SurfaceState: when the window's surface is configured, and what
//! follows from each answer to the request for its next texture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::acquire_status::AcquireStatus;
use crate::surface_step::SurfaceStep;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rules of the window's surface, with no GPU handle in them (lag
/// stage 27, the present to the window). `GpuSurface` asks them what to
/// do and carries it out.
///
/// The surface is configured lazily. A resize only marks it stale, and
/// the one configuration is made when the next frame is shown, so a
/// window that is dragged to a new size is not configured for every size
/// on the way. A size with a zero side, as of a minimised window, is
/// never configured.
///
/// A suboptimal texture is shown, and the surface is configured again
/// before the next frame. Our own rule on top of that: when the frame
/// right after that configuration is suboptimal as well, the
/// configuration did not help, and it is kept until a good texture comes
/// or the window is resized. Without the rule a surface that stays
/// suboptimal would be configured for every frame, and each
/// configuration waits for the GPU.
///
/// A lost surface is made again once. When the new surface is lost
/// before it gave a texture, the run ends with an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SurfaceState {
  /// The size of the window in pixels, width then height, as last told.
  size: (u32, u32),
  /// Whether the surface must be configured before it is asked for a
  /// texture again: it is new, the window was resized, or an answer
  /// asked for it.
  stale: bool,
  /// Whether a suboptimal texture asked for a new configuration and no
  /// good texture has come since. While it is set, a suboptimal texture
  /// asks for no further configuration.
  settling: bool,
  /// Whether the surface was made again after a loss and has given no
  /// texture since.
  remade: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SurfaceState {
  /// The state of a new surface in a window of `size` (width, height)
  /// pixels: it is stale, since nothing has configured it.
  pub(crate) fn new(size: (u32, u32)) -> SurfaceState {
    SurfaceState {
      size,
      stale: true,
      settling: false,
      remade: false,
    }
  }

  /// Notes that the window is now `size` (width, height) pixels. The
  /// surface is stale from here on, whatever the size was before, and a
  /// suboptimal texture may ask for a configuration again.
  pub(crate) fn resize(&mut self, size: (u32, u32)) {
    self.size = size;
    self.stale = true;
    self.settling = false;
  }

  /// Notes that the surface is to be configured in another way, of the
  /// same size, before the next frame (R586).
  pub(crate) fn change(&mut self) {
    self.stale = true;
  }

  /// Whether the window has pixels to show a frame in: no side is zero.
  pub(crate) fn has_area(&self) -> bool {
    self.size.0 > 0 && self.size.1 > 0
  }

  /// The size to configure the surface with now, or None when it needs
  /// no configuration or the window has a zero side.
  pub(crate) fn pending_size(&self) -> Option<(u32, u32)> {
    (self.stale && self.has_area()).then_some(self.size)
  }

  /// Notes that the surface was configured with the size that
  /// `pending_size` gave.
  ///
  /// # Panics
  ///
  /// When `pending_size` gives no size: a surface is configured only
  /// while it is stale and its window has an area.
  pub(crate) fn configured(&mut self) {
    assert!(
      self.pending_size().is_some(),
      "the surface was configured while it was not stale or its window \
       had a zero side: {self:?}"
    );
    self.stale = false;
  }

  /// What follows from `status`, the answer of the surface to the
  /// request for its next texture. The state takes note of it: the
  /// surface is stale after a first suboptimal texture, after an
  /// outdated answer, and after a loss.
  pub(crate) fn acquired(&mut self, status: AcquireStatus) -> SurfaceStep {
    match status {
      AcquireStatus::Good => {
        self.settling = false;
        self.remade = false;
        SurfaceStep::Present
      }
      AcquireStatus::Suboptimal => {
        if !self.settling {
          self.stale = true;
          self.settling = true;
        }
        self.remade = false;
        SurfaceStep::Present
      }
      AcquireStatus::Timeout | AcquireStatus::Occluded => SurfaceStep::Skip,
      AcquireStatus::Outdated => {
        self.stale = true;
        SurfaceStep::Reconfigure
      }
      AcquireStatus::Lost if self.remade => SurfaceStep::FailLost,
      AcquireStatus::Lost => {
        self.stale = true;
        self.settling = false;
        self.remade = true;
        SurfaceStep::Recreate
      }
      AcquireStatus::Validation => SurfaceStep::FailInvalid,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The window size of the tests, in pixels. Own value.
  const SIZE: (u32, u32) = (854, 480);

  /// A state whose surface was configured for `SIZE`.
  fn configured() -> SurfaceState {
    let mut state = SurfaceState::new(SIZE);
    state.configured();
    state
  }

  #[test]
  fn a_new_surface_is_configured_before_its_first_texture() {
    let state = SurfaceState::new(SIZE);
    assert!(state.has_area());
    assert_eq!(state.pending_size(), Some(SIZE));
  }

  #[test]
  fn a_configured_surface_is_not_configured_again() {
    let state = configured();
    assert_eq!(state.pending_size(), None);
  }

  #[test]
  fn r586_a_change_of_the_options_configures_once_at_the_same_size() {
    let mut state = configured();
    state.change();
    assert_eq!(state.pending_size(), Some(SIZE));
    state.configured();
    assert_eq!(state.pending_size(), None);
  }

  #[test]
  fn a_zero_side_never_configures() {
    for size in [(0, 480), (854, 0), (0, 0)] {
      let state = SurfaceState::new(size);
      assert!(!state.has_area(), "{size:?}");
      assert_eq!(state.pending_size(), None, "{size:?}");
      // A surface that was configured does not follow a window to a
      // zero side either.
      let mut state = configured();
      state.resize(size);
      assert_eq!(state.pending_size(), None, "{size:?}");
      // It is configured once the window has an area again.
      state.resize((640, 360));
      assert_eq!(state.pending_size(), Some((640, 360)), "{size:?}");
    }
  }

  #[test]
  #[should_panic(expected = "had a zero side")]
  fn configuring_a_zero_side_is_refused() {
    let mut state = SurfaceState::new((0, 480));
    state.configured();
  }

  #[test]
  #[should_panic(expected = "was not stale")]
  fn configuring_twice_is_refused() {
    let mut state = configured();
    state.configured();
  }

  #[test]
  fn many_resizes_give_one_configuration_with_the_last_size() {
    let mut state = configured();
    for width in 855..900 {
      state.resize((width, 480));
    }
    assert_eq!(state.pending_size(), Some((899, 480)));
    state.configured();
    assert_eq!(state.pending_size(), None);
  }

  #[test]
  fn a_resize_to_the_same_size_configures_again() {
    let mut state = configured();
    state.resize(SIZE);
    assert_eq!(state.pending_size(), Some(SIZE));
  }

  #[test]
  fn every_answer_has_its_step() {
    let cases = [
      (AcquireStatus::Good, SurfaceStep::Present),
      (AcquireStatus::Suboptimal, SurfaceStep::Present),
      (AcquireStatus::Timeout, SurfaceStep::Skip),
      (AcquireStatus::Occluded, SurfaceStep::Skip),
      (AcquireStatus::Outdated, SurfaceStep::Reconfigure),
      (AcquireStatus::Lost, SurfaceStep::Recreate),
      (AcquireStatus::Validation, SurfaceStep::FailInvalid),
    ];
    for (status, step) in cases {
      assert_eq!(configured().acquired(status), step, "{status:?}");
    }
  }

  #[test]
  fn a_good_texture_and_a_skipped_frame_leave_the_configuration() {
    let quiet = [
      AcquireStatus::Good,
      AcquireStatus::Timeout,
      AcquireStatus::Occluded,
      AcquireStatus::Validation,
    ];
    for status in quiet {
      let mut state = configured();
      state.acquired(status);
      assert_eq!(state.pending_size(), None, "{status:?}");
    }
  }

  #[test]
  fn a_suboptimal_texture_is_shown_and_then_the_surface_is_configured() {
    let mut state = configured();
    assert_eq!(
      state.acquired(AcquireStatus::Suboptimal),
      SurfaceStep::Present
    );
    assert_eq!(state.pending_size(), Some(SIZE));
    state.configured();
    assert_eq!(state.acquired(AcquireStatus::Good), SurfaceStep::Present);
    assert_eq!(state.pending_size(), None);
    // A later suboptimal texture asks again.
    state.acquired(AcquireStatus::Suboptimal);
    assert_eq!(state.pending_size(), Some(SIZE));
  }

  #[test]
  fn a_surface_that_stays_suboptimal_is_configured_once() {
    let mut state = configured();
    state.acquired(AcquireStatus::Suboptimal);
    state.configured();
    // The configuration did not help: every frame is still shown, and
    // none asks for another configuration.
    for _ in 0..3 {
      assert_eq!(
        state.acquired(AcquireStatus::Suboptimal),
        SurfaceStep::Present
      );
      assert_eq!(state.pending_size(), None);
    }
    // A resize is a new reason, and what follows it is judged afresh.
    state.resize((640, 360));
    state.configured();
    state.acquired(AcquireStatus::Suboptimal);
    assert_eq!(state.pending_size(), Some((640, 360)));
  }

  #[test]
  fn an_outdated_surface_is_configured_before_the_next_frame() {
    let mut state = configured();
    assert_eq!(
      state.acquired(AcquireStatus::Outdated),
      SurfaceStep::Reconfigure
    );
    assert_eq!(state.pending_size(), Some(SIZE));
    // The app reads the window's size again and tells it.
    state.resize((1280, 720));
    assert_eq!(state.pending_size(), Some((1280, 720)));
  }

  #[test]
  fn a_lost_surface_is_made_again_once() {
    let mut state = configured();
    assert_eq!(state.acquired(AcquireStatus::Lost), SurfaceStep::Recreate);
    // The new surface has no configuration yet.
    assert_eq!(state.pending_size(), Some(SIZE));
    state.configured();
    assert_eq!(state.acquired(AcquireStatus::Lost), SurfaceStep::FailLost);
  }

  #[test]
  fn a_second_loss_is_an_error_until_a_texture_came() {
    // A frame without a texture between the two losses changes nothing.
    for between in [
      AcquireStatus::Timeout,
      AcquireStatus::Occluded,
      AcquireStatus::Outdated,
    ] {
      let mut state = configured();
      state.acquired(AcquireStatus::Lost);
      state.configured();
      state.acquired(between);
      assert_eq!(
        state.acquired(AcquireStatus::Lost),
        SurfaceStep::FailLost,
        "{between:?}"
      );
    }
    // Once the new surface gave a texture, a later loss is a first loss
    // again.
    for shown in [AcquireStatus::Good, AcquireStatus::Suboptimal] {
      let mut state = configured();
      state.acquired(AcquireStatus::Lost);
      state.configured();
      assert_eq!(state.acquired(shown), SurfaceStep::Present);
      assert_eq!(
        state.acquired(AcquireStatus::Lost),
        SurfaceStep::Recreate,
        "{shown:?}"
      );
    }
  }

  #[test]
  fn a_request_that_is_not_valid_ends_the_run() {
    let mut state = configured();
    let before = state;
    assert_eq!(
      state.acquired(AcquireStatus::Validation),
      SurfaceStep::FailInvalid
    );
    assert_eq!(state, before, "the state is left as it was");
  }
}
