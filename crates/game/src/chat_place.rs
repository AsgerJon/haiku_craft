//! ChatPlace: where the chat lies on its canvas, open and closed (12.7.2;
//! R592).
//!
//! The chat may be drawn at a larger scale than the HUD under it, so both
//! are measured in pixels here. The room of the input line stays free while
//! the chat is closed, so that no line moves when it opens.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::GLYPH_ADVANCE;

use crate::chat::Chat;
use crate::chat_row::ChatRow;
use crate::screen_layout::CHAT_INPUT_H;
use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the chat window in canvas units (L5663), with the times of
/// day in it.
const WIDTH: i32 = 320;

/// The height of one row (R113).
const ROW_H: i32 = 10;

/// The rows shown while the chat is closed: the 70 unit unfocused height
/// (L5663) over the height of a row.
const CLOSED_ROWS: usize = (70 / ROW_H) as usize;

/// The rows shown while the chat is open: the 180 unit focused height
/// (L5663) over the height of a row.
const OPEN_ROWS: usize = (180 / ROW_H) as usize;

/// The margin between the chat and the edges of the window (R113).
const MARGIN: i32 = 2;

/// The space beside the text inside its row. The painter of a row
/// (`GuiPainter::chat_row`) keeps the same.
const PAD: i32 = 2;

/// The width of the time of day and the space after it: `[14:07] `.
const STAMP_W: i32 = 8 * GLYPH_ADVANCE;

/// The units of the HUD over the lower edge of the window that the chat
/// leaves free. APPROX, our own layout: the hotbar, the experience bar, the
/// hearts and the food, with a row of armour or air and one of gold hearts
/// over them, are 59 high (`vitals` of hud.rs, whose test holds them to
/// this), and 3 are left between. The name of a selected item fits in while
/// no gold hearts show.
const HUD_RISE: u32 = 62;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place of the chat on a canvas of its own scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ChatPlace {
  /// The input line of the open chat. The rows end at its upper edge, also
  /// while the chat is closed.
  pub(crate) input: UiRect,
  /// The width of the rows and of the suggestions.
  pub(crate) width: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChatPlace {
  /// The place on a canvas of `canvas` units (width, height) at
  /// `chat_scale` pixels a unit, over a HUD at `hud_scale` pixels a unit.
  ///
  /// In a window that has no room for it the chat goes past the right edge
  /// and over the HUD, since the player has to see what he types.
  pub(crate) fn new(
    canvas: (i32, i32),
    hud_scale: u32,
    chat_scale: u32,
  ) -> ChatPlace {
    let rise = (HUD_RISE * hud_scale).div_ceil(chat_scale) as i32;
    let y = (canvas.1 - rise - CHAT_INPUT_H).max(0);
    let least = 2 * PAD + STAMP_W + GLYPH_ADVANCE;
    let wide = (canvas.0 - 2 * MARGIN).max(least);
    ChatPlace {
      input: UiRect::new(MARGIN, y, wide, CHAT_INPUT_H),
      width: wide.min(WIDTH),
    }
  }

  /// The rows of `chat` as they are drawn, the oldest first: as many as the
  /// height of the open or the closed chat and the room over the input line
  /// hold. Each line breaks to the width that is left beside its time of
  /// day (L5663).
  ///
  /// While the chat is `open` they are opaque and end where the wheel
  /// scrolled to. Otherwise a line fades with its age, one that has faded
  /// out has no row, and the rows are the newest whatever the scroll is:
  /// the offset outlives the open chat, and it hid every new line from the
  /// HUD (R564).
  pub(crate) fn rows(&self, chat: &Chat, open: bool) -> Vec<ChatRow> {
    let most = if open { OPEN_ROWS } else { CLOSED_ROWS };
    // The open chat may be scrolled back to the first row of all.
    let lines = chat.newest(if open { usize::MAX } else { most });
    let mut rows = Vec::new();
    for line in lines {
      let alpha = if open { 1.0 } else { line.alpha() };
      if alpha <= 0.0 {
        continue;
      }
      let mut stamp = line.stamp().to_string();
      for text in line.wrap(self.text_width()) {
        rows.push(ChatRow {
          rect: UiRect::new(self.input.x, 0, self.width, ROW_H),
          stamp: std::mem::take(&mut stamp),
          text,
          indent: STAMP_W,
          alpha,
          system: line.is_system(),
        });
      }
    }
    if open {
      let back = chat.scrolled().min(rows.len().saturating_sub(1));
      rows.truncate(rows.len() - back);
    }
    let room = usize::try_from(self.input.y / ROW_H)
      .expect("the input line lies on the canvas");
    let skip = rows.len().saturating_sub(most.min(room));
    let mut rows = rows.split_off(skip);
    let mut y = self.input.y;
    for row in rows.iter_mut().rev() {
      y -= ROW_H;
      row.rect.y = y;
    }
    rows
  }

  /// The count of the rows that all the lines of `chat` take, for the
  /// wheel.
  pub(crate) fn count(&self, chat: &Chat) -> usize {
    let lines = chat.newest(usize::MAX);
    let width = self.text_width();
    lines.iter().map(|line| line.wrap(width).len()).sum()
  }

  /// The width that is left for the text of a row.
  fn text_width(&self) -> i32 {
    self.width - 2 * PAD - STAMP_W
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The place in a window of `width` by `height` pixels.
  fn place(width: i32, height: i32, hud: u32, chat: u32) -> ChatPlace {
    let scale = chat as i32;
    ChatPlace::new((width / scale, height / scale), hud, chat)
  }

  /// A chat with the lines `texts`, which have just come.
  fn chat_of(texts: &[&str]) -> Chat {
    let mut chat = Chat::new();
    for text in texts {
      chat.push_line(text.to_string(), false);
    }
    chat
  }

  #[test]
  fn r592_the_chat_leaves_the_hud_free_at_every_pair_of_scales() {
    for hud in 1..=6_u32 {
      for chat in hud.max(2)..=6 {
        // The least window that the scale of the chat fits.
        for more in [0, 1, 333] {
          let (w, h) = (320 * chat as i32 + more, 240 * chat as i32 + more);
          let input = place(w, h, hud, chat).input;
          let edge = (input.y + input.h) * chat as i32;
          // The HUD lies on whole units of its own from the top.
          let floor = h / hud as i32 * hud as i32;
          let top = floor - HUD_RISE as i32 * hud as i32;
          assert!(edge <= top, "{hud} and {chat}: {edge} over {top}");
          assert!(input.x + input.w <= w / chat as i32);
          assert!(input.y >= 10 * ROW_H, "there is room for rows");
        }
      }
    }
  }

  #[test]
  fn r592_no_line_moves_when_the_chat_opens() {
    let mut chat = chat_of(&["one", "two", "three"]);
    let place = place(1_280, 720, 1, 2);
    let closed = place.rows(&chat, false);
    assert_eq!(closed.len(), 3);
    assert_eq!(place.rows(&chat, true), closed);
    // The lowest row ends at the input line: 62 pixels of the HUD are 31
    // units, and the line has 12.
    assert_eq!(place.input, UiRect::new(2, 360 - 31 - 12, 636, 12));
    assert_eq!(closed[2].rect, UiRect::new(2, 307, 320, 10));
    assert_eq!(closed[0].rect.y, 287);
    // With more lines the open chat has more rows over the same ones.
    for i in 0..30 {
      chat.push_line(i.to_string(), true);
    }
    let (few, many) = (place.rows(&chat, false), place.rows(&chat, true));
    assert_eq!((few.len(), many.len()), (7, 18));
    assert_eq!(many[11..], few[..]);
    assert_eq!(few[6].text, "29");
  }

  #[test]
  fn r592_a_long_line_has_its_time_once_and_wraps_beside_it() {
    // 320 units less 4 beside the text and 48 of the time are 44 glyphs.
    let long = "x".repeat(100);
    let chat = chat_of(&[&long]);
    let rows = place(1_280, 720, 1, 2).rows(&chat, false);
    let glyphs: Vec<usize> = rows.iter().map(|r| r.text.len()).collect();
    assert_eq!(glyphs, [44, 44, 12]);
    let times: Vec<usize> = rows.iter().map(|r| r.stamp.len()).collect();
    assert_eq!(times, [7, 0, 0]);
    assert!(rows.iter().all(|r| r.indent == 48));
    // A narrow window has narrower rows.
    let narrow = ChatPlace::new((150, 240), 1, 1);
    let rows = narrow.rows(&chat, false);
    assert_eq!(rows[0].rect.w, 146);
    // 94 units are 15 glyphs, and the seven rows are all it shows.
    assert_eq!(rows[0].text.len(), 15);
    assert_eq!(rows.len(), 7);
  }

  #[test]
  fn r592_the_wheel_moves_the_open_chat_by_its_rows() {
    let texts: Vec<String> =
      (0..10).map(|i| i.to_string().repeat(100)).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut chat = chat_of(&texts);
    let place = place(1_280, 720, 1, 2);
    assert_eq!(place.count(&chat), 30, "three rows a line");
    let show = |chat: &Chat| -> Vec<(bool, String)> {
      let rows = place.rows(chat, true);
      let first = |r: ChatRow| (!r.stamp.is_empty(), r.text);
      rows.into_iter().map(first).collect()
    };
    let newest = show(&chat);
    chat.scroll_by(7, 30);
    let older = show(&chat);
    assert_eq!((newest.len(), older.len()), (18, 18));
    assert_eq!(older[7..], newest[..11], "seven rows further back");
    let closed = place.rows(&chat, false);
    assert_eq!(closed[6].text, newest[17].1, "the closed chat stays");
    // As far back as it goes, the first row of all is left.
    chat.scroll_by(1_000, 30);
    assert_eq!(show(&chat), [(true, "0".repeat(44))]);
  }

  #[test]
  fn r592_a_line_that_has_faded_out_has_no_row() {
    let mut chat = chat_of(&["old"]);
    for _ in 0..110 {
      chat.tick();
    }
    chat.push_line("new".to_string(), true);
    let place = place(1_280, 720, 1, 2);
    let rows = place.rows(&chat, false);
    assert_eq!((rows[0].alpha, rows[1].alpha), (0.5, 1.0));
    for _ in 0..10 {
      chat.tick();
    }
    let rows = place.rows(&chat, false);
    assert_eq!(rows.len(), 1, "the old line takes no room");
    assert_eq!(rows[0].rect.y, 307);
    // The open chat shows it in full.
    let rows = place.rows(&chat, true);
    assert_eq!((rows.len(), rows[0].alpha), (2, 1.0));
  }

  #[test]
  fn r592_a_window_without_room_still_has_an_input_line() {
    let chat = chat_of(&["hi"]);
    let place = ChatPlace::new((0, 0), 1, 1);
    assert_eq!(place.input, UiRect::new(2, 0, 58, 12));
    assert!(place.rows(&chat, true).is_empty());
    // 35 units over the input line hold three rows.
    let place = ChatPlace::new((320, 62 + 12 + 35), 1, 1);
    let chat = chat_of(&["1", "2", "3", "4", "5"]);
    let rows = place.rows(&chat, true);
    let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["3", "4", "5"]);
    assert_eq!(rows[0].rect.y, 5);
  }
}
