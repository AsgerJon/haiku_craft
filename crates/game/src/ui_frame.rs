//! UiFrame: the 2D primitives of one frame (12.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ui_prim::UiPrim;
use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a slot icon in canvas units, as the layouts draw it
/// (R113).
const SLOT_HIT: i32 = 16;

/// The width of the handle of a slider in canvas units. The pack that the
/// game is drawn with gives its handle this width, and the painter takes it
/// for a pack that names none (APPROX, R609).
const SLIDER_HANDLE_W: i32 = 8;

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

  /// Takes the turning sky out of the frame of a menu outside a world, and
  /// returns the seconds that it stands at, or None for any other frame
  /// (R592).
  ///
  /// The sky lies under all else, so the renderer can draw it under what
  /// is painted. What is left changes only when the menu does.
  pub fn take_panorama(&mut self) -> Option<f32> {
    let Some(UiPrim::Panorama { seconds }) = self.prims.first() else {
      return None;
    };
    let seconds = *seconds;
    self.prims.remove(0);
    Some(seconds)
  }

  /// The index, among the buttons, of the enabled button under `(x, y)`.
  ///
  /// The index counts every button in draw order, disabled ones too, the
  /// soft ones of the screen of the bath (R620), and those of the Loom that
  /// show a pattern (R652).
  pub fn button_at(&self, x: i32, y: i32) -> Option<usize> {
    self
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, enabled, .. }
        | UiPrim::SoftButton { rect, enabled, .. } => {
          Some((rect, *enabled))
        }
        UiPrim::PatternButton { rect, .. } => Some((rect, true)),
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
      .sliders()
      .enumerate()
      .find(|(_, rect)| rect.contains(x, y))
      .map(|(index, rect)| (index, along(rect, x)))
  }

  /// The fraction, from 0 to 1, that puts the middle of the handle of the
  /// slider `index` at `x`, for a cursor that has hold of it and may have
  /// left it (R609). None when there is no such slider.
  ///
  /// The handle stays inside the slider, so its middle travels less than
  /// the whole width. A press on the middle leaves the slider as it is.
  pub fn slider_along(&self, index: usize, x: i32) -> Option<f32> {
    self.sliders().nth(index).map(|rect| {
      let left = rect.x + SLIDER_HANDLE_W / 2;
      let wide = rect.w - SLIDER_HANDLE_W;
      along(&UiRect::new(left, rect.y, wide, rect.h), x)
    })
  }

  /// Lights the slider `index`, which the mouse has hold of, and no other
  /// slider and no button, wherever the cursor is (R609).
  pub(crate) fn show_held(&mut self, index: usize) {
    let mut place = 0;
    for prim in &mut self.prims {
      match prim {
        UiPrim::Slider { hovered, .. } => {
          *hovered = place == index;
          place += 1;
        }
        UiPrim::Button { hovered, .. }
        | UiPrim::SoftButton { hovered, .. } => *hovered = false,
        _ => {}
      }
    }
  }

  /// The areas of the sliders, in draw order.
  fn sliders(&self) -> impl Iterator<Item = &UiRect> + '_ {
    self.prims.iter().filter_map(|prim| match prim {
      UiPrim::Slider { rect, .. } => Some(rect),
      _ => None,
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

/// The fraction of the width of `rect` that `x` lies at, from 0 at its left
/// edge and to the left of it, to 1.
fn along(rect: &UiRect, x: i32) -> f32 {
  let part = f64::from(x) - f64::from(rect.x);
  (part / f64::from(rect.w.max(1))).clamp(0.0, 1.0) as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::screen_layout::ScreenLayout;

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
  fn r592_the_sky_is_taken_from_under_a_menu_and_from_no_other_place() {
    let sky = UiPrim::Panorama { seconds: 2.5 };
    let panel = UiPrim::Panel {
      rect: UiRect::new(0, 0, 10, 10),
    };
    let mut menu = UiFrame::new();
    assert_eq!(menu.take_panorama(), None, "an empty frame has no sky");
    menu.push(sky.clone());
    menu.push(panel.clone());
    assert_eq!(menu.take_panorama(), Some(2.5));
    assert_eq!(menu.prims, vec![panel.clone()]);
    assert_eq!(menu.take_panorama(), None);
    // A sky over something else would hide it, so it stays where it is.
    menu.push(sky.clone());
    assert_eq!(menu.take_panorama(), None);
    assert_eq!(menu.prims, vec![panel, sky]);
  }

  #[test]
  fn r592_only_the_sky_of_a_menu_changes_with_time() {
    let menu_at = |seconds: f32| {
      let layout = ScreenLayout::new((320, 240), (0, 0), false, seconds);
      let mut menu = layout.title("Hello", "v1");
      (menu.take_panorama(), menu)
    };
    let (sky, menu) = menu_at(0.0);
    let (later_sky, later_menu) = menu_at(5.0);
    assert_eq!((sky, later_sky), (Some(0.0), Some(5.0)));
    assert_eq!(menu, later_menu);
    let in_world = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    assert_eq!(in_world.pause().take_panorama(), None);
  }

  #[test]
  fn r609_a_slider_that_is_held_follows_a_cursor_beside_it() {
    let mut frame = UiFrame::new();
    for y in [0, 30] {
      frame.push(UiPrim::Slider {
        rect: UiRect::new(20, y, 100, 20),
        label: String::new(),
        fraction: 0.0,
        hovered: false,
      });
    }
    assert_eq!(frame.slider_at(45, 35), Some((1, 0.25)));
    assert_eq!(frame.slider_at(45, 25), None, "between the two");
    assert_eq!(frame.slider_at(120, 35), None, "right of them");
    // The middle of the handle goes from 24 to 116.
    assert_eq!(frame.slider_along(1, 47), Some(0.25));
    assert_eq!(frame.slider_along(1, 24), Some(0.0));
    assert_eq!(frame.slider_along(1, 116), Some(1.0));
    assert_eq!(frame.slider_along(1, i32::MIN), Some(0.0));
    assert_eq!(frame.slider_along(0, 500), Some(1.0));
    assert_eq!(frame.slider_along(2, 47), None);
  }

  #[test]
  fn r609_only_the_slider_that_is_held_is_lit() {
    let rect = UiRect::new(0, 0, 100, 20);
    let slider = |hovered: bool| UiPrim::Slider {
      rect,
      label: String::new(),
      fraction: 0.0,
      hovered,
    };
    let button = |hovered: bool| UiPrim::Button {
      rect,
      label: String::new(),
      hovered,
      enabled: true,
    };
    let mut frame = UiFrame::new();
    for prim in [slider(true), button(true), slider(false), slider(false)] {
      frame.push(prim);
    }
    frame.show_held(1);
    let want = [slider(false), button(false), slider(true), slider(false)];
    assert_eq!(frame.prims, want);
  }

  #[test]
  fn r620_a_soft_button_is_hit_as_any_other_and_a_pale_one_is_not() {
    let button = |x: i32, enabled: bool| UiPrim::SoftButton {
      rect: UiRect::new(x, 0, 100, 16),
      label: String::new(),
      hovered: false,
      enabled,
    };
    let mut frame = UiFrame::new();
    frame.push(button(0, false));
    frame.push(button(104, true));
    assert_eq!(frame.button_at(5, 5), None, "the first one is pale");
    assert_eq!(frame.button_at(104, 15), Some(1));
    assert_eq!(frame.button_at(102, 5), None, "between the two");
  }

  #[test]
  fn default_is_the_empty_frame() {
    assert_eq!(UiFrame::default(), UiFrame::new());
    assert!(UiFrame::default().prims.is_empty());
  }
}
