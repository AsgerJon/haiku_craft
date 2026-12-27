//! UiPrim: one 2D drawing primitive of a frame (12.1.1, 12.4, 12.8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;
use haiku_items::{ItemStack, MenuKind};

use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One 2D primitive, drawn in canvas units (12.1.1).
///
/// The model says what to draw; haiku_render decides how, through
/// `GuiPainter`. Hover and focus flags are set by the layout from the
/// cursor and the focused widget.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPrim {
  /// A solid rectangle.
  Fill {
    /// The area to fill.
    rect: UiRect,
    /// The colour as `0xAARRGGBB`.
    argb: u32,
  },
  /// The tiled panel behind a list or a dialog (12.1.4).
  Panel {
    /// The area of the panel.
    rect: UiRect,
  },
  /// Darkens the canvas behind an in-world menu (12.1.4).
  Dim,
  /// The rotating panorama behind an out-of-world menu (12.1.4).
  Panorama {
    /// Seconds into the panorama's rotation.
    seconds: f32,
  },
  /// A line of text in the built-in font (12.8).
  Label {
    /// Left edge of the text.
    x: i32,
    /// Top edge of the text.
    y: i32,
    /// The text to draw.
    text: String,
    /// The colour of the text.
    color: Rgb,
    /// Whether a shadow is drawn beside the text.
    shadow: bool,
    /// The multiplier of the glyph size; at least 1.
    scale: u32,
  },
  /// A button with a centred label (12.1.3).
  Button {
    /// The area of the button.
    rect: UiRect,
    /// The label drawn on the button.
    label: String,
    /// Whether the cursor is over the button.
    hovered: bool,
    /// Whether the button reacts to clicks.
    enabled: bool,
  },
  /// A slider filled to `fraction` of its width (12.1.3).
  Slider {
    /// The area of the slider.
    rect: UiRect,
    /// The label, with the value shown.
    label: String,
    /// The position from 0 to 1.
    fraction: f32,
    /// Whether the cursor is over the slider.
    hovered: bool,
  },
  /// A single-line text box (12.1.3).
  TextField {
    /// The area of the text box.
    rect: UiRect,
    /// The text entered so far.
    text: String,
    /// The text shown while the box is empty.
    hint: String,
    /// Whether the box takes typed text.
    focused: bool,
    /// The cursor position, in characters from the start.
    cursor: usize,
    /// The selected characters, as a start and an end (exclusive), or
    /// `None` (issue cua).
    selection: Option<(usize, usize)>,
  },
  /// One row of a scrolling list, one line of text per entry (12.1.3).
  ListRow {
    /// The area of the row.
    rect: UiRect,
    /// The lines of text in the row.
    lines: Vec<String>,
    /// Whether the row is the selected one.
    selected: bool,
  },
  /// An inventory slot and the item shown in it (12.4).
  Slot {
    /// Left edge of the item in canvas units.
    x: i32,
    /// Top edge of the item in canvas units.
    y: i32,
    /// The item in the slot, if any.
    stack: Option<ItemStack>,
    /// Whether the cursor is over the slot.
    hovered: bool,
  },
  /// An item drawn without a slot, such as the stack on the cursor.
  Item {
    /// Left edge of the item in canvas units.
    x: i32,
    /// Top edge of the item in canvas units.
    y: i32,
    /// The item to draw.
    stack: ItemStack,
  },
  /// The furnace arrow, filled to `fraction` as cooking progresses (12.4).
  FurnaceArrow {
    /// Left edge of the arrow in canvas units.
    x: i32,
    /// Top edge of the arrow in canvas units.
    y: i32,
    /// The progress from 0 to 1.
    fraction: f32,
  },
  /// The furnace flame, `fraction` of the burn left (12.4).
  FurnaceFlame {
    /// Left edge of the flame in canvas units.
    x: i32,
    /// Top edge of the flame in canvas units.
    y: i32,
    /// The fuel left from 0 to 1.
    fraction: f32,
  },
  /// The brewing progress bar, filled as the brew runs (Spec 12.4; R402).
  BrewProgress {
    /// Left edge of the bar in canvas units.
    x: i32,
    /// Top edge of the bar in canvas units.
    y: i32,
    /// The brew done, from 0 to 1.
    fraction: f32,
  },
  /// The brewing fuel gauge: the fuel uses left (Spec 12.4; R402).
  BrewFuel {
    /// Left edge of the gauge in canvas units.
    x: i32,
    /// Top edge of the gauge in canvas units.
    y: i32,
    /// The fuel uses left, from 0 to 1.
    fraction: f32,
  },
  /// A tooltip; each line has its own colour (12.4, 12.5.7).
  Tooltip {
    /// Left edge of the tooltip in canvas units.
    x: i32,
    /// Top edge of the tooltip in canvas units.
    y: i32,
    /// The lines of text and their colours.
    lines: Vec<(String, Rgb)>,
  },
  /// The live model of the player (12.4).
  PlayerPreview {
    /// The area the model is drawn in.
    rect: UiRect,
    /// Cursor offset from the model centre along x, in canvas units.
    look_x: f32,
    /// Cursor offset from the model centre along y, in canvas units.
    look_y: f32,
  },
  /// The window of a container screen (12.4): the picture that the
  /// resource pack has for a container of this kind, or the panel where
  /// it has none. The slots and gauges of the screen follow it (R569).
  Window {
    /// The area of the window.
    rect: UiRect,
    /// The kind of the container, which names its picture.
    kind: MenuKind,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_1_3_button_equality_follows_every_field() {
    let rect = UiRect::new(0, 0, 200, 20);
    let first = UiPrim::Button {
      rect,
      label: "Quit Game".to_string(),
      hovered: false,
      enabled: true,
    };
    let mut second = first.clone();
    assert_eq!(first, second);
    if let UiPrim::Button { hovered, .. } = &mut second {
      *hovered = true;
    }
    assert_ne!(first, second);
  }

  #[test]
  fn r569_a_window_keeps_its_area_and_the_kind_of_its_container() {
    let rect = UiRect::new(72, 36, 176, 167);
    let window = UiPrim::Window {
      rect,
      kind: MenuKind::Inventory,
    };
    assert_eq!(window.clone(), window);
    let other = UiPrim::Window {
      rect,
      kind: MenuKind::Crafting,
    };
    assert_ne!(window, other);
    assert_ne!(window, UiPrim::Panel { rect });
  }

  #[test]
  fn spec_12_8_label_keeps_its_text_and_scale() {
    let label = UiPrim::Label {
      x: 4,
      y: 8,
      text: "Score: 3".to_string(),
      color: Rgb::from_hex(0xFFFF55),
      shadow: true,
      scale: 2,
    };
    match label {
      UiPrim::Label { text, scale, .. } => {
        assert_eq!(text, "Score: 3");
        assert_eq!(scale, 2);
      }
      _ => panic!("the label must stay a label"),
    }
  }
}
