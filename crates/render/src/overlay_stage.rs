//! OverlayStage: where the overlay of a frame stands, from the start of
//! the frame to its reading or its showing.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the overlay of a frame stands (lag stage 27).
///
/// The painters draw the HUD and the screens into the overlay, and
/// `Renderer::compose` lays it over the frame. The renderer keeps the
/// stage so that a frame is never read between the two, which would show
/// a frame without its HUD, and so that the overlay is emptied only on a
/// frame that paints. `Renderer::show` lays the overlay over the world
/// on the GPU and reads nothing back, so a frame it has shown is not
/// read either until `compose` has run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverlayStage {
  /// A frame has begun and no painter has been handed out in it. The
  /// overlay may still hold the picture of the frame before, so it is
  /// emptied before the first painter paints, or by `Renderer::compose`
  /// when the frame ends with no painter.
  Fresh,
  /// A painter was handed out, and the overlay has not been laid over
  /// the frame since. The frame must not be read.
  Painted,
  /// The frame shows what the frame before it showed, so the overlay
  /// keeps its picture and nothing is painted (R586). It has not been laid
  /// over the frame, which must not be read.
  Kept,
  /// The overlay was laid over the frame. The frame may be read, and no
  /// painter is handed out until the next frame begins.
  Composed,
  /// The overlay was sent to a picture that is not read back: the
  /// window's surface, or the offscreen target that stands in for it.
  /// No painter is handed out until the next frame begins. The
  /// framebuffer does not hold the picture, so the frame must not be
  /// read unless `Renderer::compose` reads it back after all.
  Shown,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
