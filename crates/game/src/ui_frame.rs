//! UiFrame: the 2D primitives of one frame (12.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ui_prim::UiPrim;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a slot icon in canvas units, as the layouts draw it
/// (R113).
const SLOT_HIT: i32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The primitives of one frame, drawn in order (12.1.1).
///
/// Later primitives draw over earlier ones, so a background is pushed
/// first and a tooltip last. A layout lists its buttons in the order
/// its labels are given in that layout's code, which is how a click is
/// matched to a button.
#[derive(Clone, Debug, PartialEq)]
pub struct UiFrame {
  /// The primitives, first to last in draw order.
  pub prims: Vec<UiPrim>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UiFrame {
  /// An empty frame with no primitives.
  pub fn new() -> UiFrame {
    UiFrame { prims: Vec::new() }
  }

  /// Appends `prim` on top of the primitives already in the frame.
  pub fn push(&mut self, prim: UiPrim) {
    self.prims.push(prim);
  }

  /// The index, among the buttons, of the enabled button under `(x, y)`.
  ///
  /// The index counts every button in draw order, disabled ones too.
  pub fn button_at(&self, x: i32, y: i32) -> Option<usize> {
    self
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, enabled, .. } => Some((rect, *enabled)),
        _ => None,
      })
      .position(|(rect, enabled)| enabled && rect.contains(x, y))
  }

  /// The index, among the list rows, of the row under `(x, y)`.
  pub fn row_at(&self, x: i32, y: i32) -> Option<usize> {
    self
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::ListRow { rect, .. } => Some(rect),
        _ => None,
      })
      .position(|rect| rect.contains(x, y))
  }

  /// The index of the slider under `(x, y)` and the fraction of its
  /// width the cursor sits at, from 0 to 1.
  pub fn slider_at(&self, x: i32, y: i32) -> Option<(usize, f32)> {
    self
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slider { rect, .. } => Some(rect),
        _ => None,
      })
      .enumerate()
      .find(|(_, rect)| rect.contains(x, y))
      .map(|(index, rect)| {
        let span = f64::from(rect.w.max(1));
        let along = f64::from(x - rect.x) / span;
        (index, along.clamp(0.0, 1.0) as f32)
      })
  }

  /// The index, among the slots, of the slot icon under `(x, y)`.
  ///
  /// A slot icon is `SLOT_HIT` units square, the size of the icons the
  /// layout draws (R113).
  pub fn slot_at(&self, x: i32, y: i32) -> Option<usize> {
    self
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x: sx, y: sy, .. } => Some((*sx, *sy)),
        _ => None,
      })
      .position(|(sx, sy)| {
        x >= sx && x < sx + SLOT_HIT && y >= sy && y < sy + SLOT_HIT
      })
  }
}

impl Default for UiFrame {
  fn default() -> UiFrame {
    UiFrame::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ui_rect::UiRect;

  #[test]
  fn push_keeps_draw_order() {
    let mut frame = UiFrame::new();
    frame.push(UiPrim::Dim);
    frame.push(UiPrim::Panel {
      rect: UiRect::new(0, 0, 10, 10),
    });
    assert_eq!(frame.prims.len(), 2);
    assert_eq!(frame.prims[0], UiPrim::Dim);
    assert!(matches!(frame.prims[1], UiPrim::Panel { .. }));
  }

  #[test]
  fn default_is_the_empty_frame() {
    assert_eq!(UiFrame::default(), UiFrame::new());
    assert!(UiFrame::default().prims.is_empty());
  }
}
