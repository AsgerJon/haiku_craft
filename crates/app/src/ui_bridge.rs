//! Paints a haiku_game UiFrame with the render GuiPainter.
//!
//! Contract: docs/architecture.md section 3.11. Each UiPrim becomes one
//! GuiPainter call, and a UiRect becomes the tuple (x, y, w, h).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_game::{UiFrame, UiPrim, UiRect};
use haiku_player::Player;
use haiku_render::GuiPainter;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Paints every primitive of `frame`, first to last.
///
/// `player` is the player of the open world, which the player preview
/// draws. It is `None` outside a world.
///
/// # Panics
///
/// When the frame holds a `PlayerPreview` and `player` is `None`, since
/// the game shows a preview only in a world.
pub fn paint_frame(
  gui: &mut GuiPainter<'_>,
  frame: &UiFrame,
  player: Option<&Player>,
) {
  for prim in &frame.prims {
    paint_prim(gui, prim, player);
  }
}

/// The painter's tuple form of a UiRect.
fn tuple(rect: UiRect) -> (i32, i32, i32, i32) {
  (rect.x, rect.y, rect.w, rect.h)
}

/// Paints one primitive with one painter call.
///
/// # Panics
///
/// When the primitive is a `PlayerPreview` and `player` is `None`.
fn paint_prim(
  gui: &mut GuiPainter<'_>,
  prim: &UiPrim,
  player: Option<&Player>,
) {
  match prim {
    UiPrim::Fill { rect, argb } => gui.fill(tuple(*rect), *argb),
    UiPrim::Panel { rect } => gui.panel(tuple(*rect)),
    UiPrim::Dim => gui.dim(),
    UiPrim::Panorama { seconds } => gui.panorama(*seconds),
    UiPrim::Label {
      x,
      y,
      text,
      color,
      shadow,
      scale,
    } => gui.text(*x, *y, text, *color, *shadow, *scale),
    UiPrim::Button {
      rect,
      label,
      hovered,
      enabled,
    } => gui.button(tuple(*rect), label, *hovered, *enabled),
    UiPrim::Slider {
      rect,
      label,
      fraction,
      hovered,
    } => gui.slider(tuple(*rect), label, *fraction, *hovered),
    UiPrim::TextField {
      rect,
      text,
      hint,
      focused,
      cursor,
      selection,
    } => {
      let field = tuple(*rect);
      gui.text_field(field, text, hint, *focused, *cursor, *selection);
    }
    UiPrim::ListRow {
      rect,
      lines,
      selected,
    } => gui.list_row(tuple(*rect), lines, *selected),
    UiPrim::Slot {
      x,
      y,
      stack,
      hovered,
    } => gui.slot(*x, *y, stack.as_ref(), *hovered),
    UiPrim::Item { x, y, stack } => gui.item(*x, *y, stack),
    UiPrim::FurnaceArrow { x, y, fraction } => {
      gui.furnace_arrow(*x, *y, *fraction);
    }
    UiPrim::FurnaceFlame { x, y, fraction } => {
      gui.furnace_flame(*x, *y, *fraction);
    }
    UiPrim::BrewProgress { x, y, fraction } => {
      gui.brew_progress(*x, *y, *fraction);
    }
    UiPrim::BrewFuel { x, y, fraction } => {
      gui.brew_fuel(*x, *y, *fraction);
    }
    UiPrim::Tooltip { x, y, lines } => gui.tooltip(*x, *y, lines),
    UiPrim::PlayerPreview {
      rect,
      look_x,
      look_y,
    } => match player {
      Some(player) => {
        gui.player_preview(tuple(*rect), player, *look_x, *look_y);
      }
      None => panic!("a player preview needs an open world"),
    },
    UiPrim::Window { rect, kind } => gui.window(tuple(*rect), *kind),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tuple_keeps_the_four_fields_in_order() {
    let rect = UiRect::new(3, 5, 7, 11);
    assert_eq!(tuple(rect), (3, 5, 7, 11));
  }
}
