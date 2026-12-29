//! Paints a haiku_game UiFrame with the render GuiPainter.
//!
//! Contract: docs/architecture.md section 3.11. Each UiPrim becomes one
//! GuiPainter call, and a UiRect becomes the tuple (x, y, w, h). An island
//! of the screen of the bath becomes three: its picture and its two lines
//! (R620).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_game::{CardSize, UiFrame, UiPrim, UiRect};
use haiku_player::Player;
use haiku_render::{EffectIcon, EffectLook, GuiPainter, IslandLook};

use crate::island_pictures::IslandPictures;
use crate::world_pictures::WorldPictures;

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
/// draws. It is `None` outside a world. `pictures` holds the pictures of
/// the worlds, for the rows of the list of worlds (R606), and `islands`
/// those of the islands of the screen of the bath (R620).
///
/// # Panics
///
/// When the frame holds a `PlayerPreview` and `player` is `None`, since
/// the game shows a preview only in a world.
pub fn paint_frame(
  gui: &mut GuiPainter<'_>,
  frame: &UiFrame,
  player: Option<&Player>,
  pictures: &WorldPictures,
  islands: &IslandPictures,
) {
  for prim in &frame.prims {
    paint_prim(gui, prim, player, pictures, islands);
  }
}

/// The painter's tuple form of a UiRect.
pub(crate) fn tuple(rect: UiRect) -> (i32, i32, i32, i32) {
  (rect.x, rect.y, rect.w, rect.h)
}

/// Paints one primitive with one painter call, or an island with three. An
/// island whose picture is not painted yet shows its words alone (R620).
///
/// # Panics
///
/// When the primitive is a `PlayerPreview` and `player` is `None`.
fn paint_prim(
  gui: &mut GuiPainter<'_>,
  prim: &UiPrim,
  player: Option<&Player>,
  pictures: &WorldPictures,
  islands: &IslandPictures,
) {
  match prim {
    UiPrim::Fill { rect, argb } => gui.fill(tuple(*rect), *argb),
    UiPrim::Panel { rect } => gui.panel(tuple(*rect)),
    UiPrim::SolidPanel { rect } => gui.solid_panel(tuple(*rect)),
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
      picture,
      folder,
      lines,
      selected,
    } => gui.list_row(
      tuple(*rect),
      tuple(*picture),
      pictures.of(folder),
      lines,
      *selected,
    ),
    UiPrim::ChatRow(row) => {
      let strip = tuple(row.rect);
      gui.chat_row(strip, &row.stamp, &row.text, row.indent, row.alpha);
    }
    UiPrim::Slot {
      x,
      y,
      stack,
      hovered,
    } => gui.slot(*x, *y, stack.as_ref(), *hovered),
    UiPrim::PearlPlace { x, y } => gui.pearl_place(*x, *y),
    UiPrim::SlotVeil { x, y, share } => gui.slot_veil(*x, *y, *share),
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
    UiPrim::EffectIcon {
      x,
      y,
      side,
      effect,
      ambient,
      ended,
    } => {
      let look = if *ended {
        EffectLook::Ended
      } else {
        EffectLook::Lit
      };
      let icon = EffectIcon {
        effect: *effect,
        ambient: *ambient,
        look,
      };
      gui.effect_icon(*x, *y, *side, icon);
    }
    UiPrim::Island {
      rect,
      card,
      at,
      name,
      line,
      words,
      alpha,
      picked,
      open,
      shown,
      ..
    } => {
      if let Some(picture) = islands.of(*at) {
        gui.island(&IslandLook {
          picture,
          place: tuple(*rect),
          alpha: *alpha,
          lit: *picked,
          open: *open,
          shown: *shown,
        });
      }
      let size = CardSize::of_card(card);
      let strip = |under: i32| (card.x, card.y + under, card.w);
      gui.ink(strip(size.name_y()), name, *words, *alpha);
      gui.ink(strip(size.line_y()), line, 1, *alpha);
    }
    UiPrim::SoftButton {
      rect,
      label,
      hovered,
      enabled,
    } => gui.soft_button(tuple(*rect), label, *hovered, *enabled),
    UiPrim::PatternButton {
      rect,
      hovered,
      chosen,
    } => gui.pattern_button(tuple(*rect), *hovered, *chosen),
    UiPrim::PatternScroller { x, y, enabled } => {
      gui.pattern_scroller(*x, *y, *enabled);
    }
    UiPrim::Cloth { rect, arms } => gui.cloth(tuple(*rect), *arms),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::{BlockPos, DimensionId, Rgb};
  use haiku_game::WakeAt;
  use haiku_render::{HudState, RenderSettings, Renderer};

  #[test]
  fn tuple_keeps_the_four_fields_in_order() {
    let rect = UiRect::new(3, 5, 7, 11);
    assert_eq!(tuple(rect), (3, 5, 7, 11));
  }

  /// The screen of the bath at rest on the least canvas: a small island at
  /// `at` whose card begins at `x`, for each of `places`, and a button.
  fn bath(places: &[(WakeAt, i32)]) -> UiFrame {
    let mut frame = UiFrame::new();
    for &(at, x) in places {
      frame.push(UiPrim::Island {
        rect: UiRect::new(x + 7, 36, 129, 144),
        card: UiRect::new(x, 36, 144, 168),
        at,
        light: 0xFF_E7_A0,
        name: "Taiga".to_string(),
        line: "your bed".to_string(),
        words: 1,
        alpha: 1.0,
        picked: x == 16,
        open: true,
        shown: (0, 240),
      });
    }
    frame.push(UiPrim::SoftButton {
      rect: UiRect::new(162, 220, 100, 16),
      label: "Dream on".to_string(),
      hovered: false,
      enabled: true,
    });
    frame
  }

  #[test]
  fn r620_a_picture_that_comes_is_seen_and_then_nothing_is_painted() {
    let settings = RenderSettings {
      render_scale: 1,
      ..RenderSettings::default()
    };
    let mut renderer = Renderer::new(Content::get(), settings, 320, 240);
    let bed = WakeAt::Home(DimensionId::Overworld, BlockPos::new(5, 64, 5));
    // The primitives are the same in every frame.
    let ui = bath(&[(bed, 16), (WakeAt::WorldSpawn, 160)]);
    let mut worlds = WorldPictures::start();
    let mut islands = IslandPictures::default();
    let hud = HudState::default();
    let sky = Rgb::from_hex(0x5C_66_AC);
    let mut paints = Vec::new();
    let mut frames = Vec::new();
    for index in 0..5 {
      let new = islands.follow(
        &ui,
        |_| None,
        |map, light| renderer.island(map, light),
      );
      renderer.clear_gui_background(sky);
      let paint = renderer.paint_needed(None, &hud, 1, new || index == 0);
      if paint {
        let mut gui = renderer.gui(1);
        paint_frame(&mut gui, &ui, None, &worlds, &islands);
      }
      renderer.compose();
      paints.push(paint);
      frames.push(renderer.framebuffer().color.clone());
    }
    worlds.finish();
    assert_eq!(paints, [true, true, false, false, false]);
    // How many pixels of the picture at `left` do not show the sky.
    let covered = |frame: &[u32], left: usize| {
      let rows = frame.chunks(320).skip(36).take(144);
      let of_row = |row: &[u32]| {
        let picture = &row[left..left + 129];
        picture.iter().filter(|&&pixel| pixel != sky.to_u32()).count()
      };
      rows.map(of_row).sum::<usize>()
    };
    assert!(covered(&frames[0], 23) > 5_000, "the first has come");
    assert_eq!(covered(&frames[0], 167), 0, "the other has only its words");
    assert!(covered(&frames[1], 167) > 5_000, "a frame later it is there");
    assert!(frames[2..].iter().all(|frame| *frame == frames[1]));
    // The words of the other one were there from the beginning: from the row
    // 182 on, in the middle of its card.
    let words = |frame: &[u32]| {
      let rows = frame.chunks(320).skip(182).take(17);
      let ink = |row: &[u32]| row[160..304].contains(&0x26_30_4F);
      rows.filter(|row| ink(row)).count()
    };
    assert!(words(&frames[0]) >= 14, "two lines of 7 rows");
  }
}
