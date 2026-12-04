//! SurfaceStep: what the renderer does with the answer of the window's
//! surface to the request for its next texture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What follows from one answer of the surface (lag stage 27, the present
/// to the window). `SurfaceState::acquired` gives it for each
/// `AcquireStatus`, and `GpuSurface::show` carries it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceStep {
  /// A texture came: the frame is drawn into it and presented.
  Present,
  /// No texture came and nothing is wrong with the surface: this frame
  /// is not shown, and the next frame asks again.
  Skip,
  /// The configuration no longer fits the window: this frame is not
  /// shown, and the surface is configured again before the next one.
  Reconfigure,
  /// The surface is lost: it is made again from the window, configured,
  /// and asked once more in the same frame.
  Recreate,
  /// The surface was lost again before it showed a frame: the run ends
  /// with an error.
  FailLost,
  /// The request for the texture was not valid: the run ends with an
  /// error.
  FailInvalid,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
