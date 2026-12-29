//! WakeField: where each island lies on the screen of the bath
//! (docs/aether_design.md, 11.1; R620). It answers for the frame and for
//! the clicks alike.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::card_size::CardSize;
use crate::key::Key;
use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height over the field, for the heading, and under it, for the
/// sentence and the buttons (APPROX, R620).
const ENDS: i32 = 36;

/// What stays free at each side of the field (APPROX, R620).
const SIDE: i32 = 16;

/// How much lower every second column hangs (APPROX, R620).
const HANGS: i32 = 10;

/// How far the picked island is lifted (APPROX, R620).
pub(crate) const PICKED_LIFT: i32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cards of all places on one canvas, in canvas units (R620).
///
/// They are as large as the field has room for without scrolling. When it
/// has none for the small ones either, it scrolls. The rows begin at the
/// left, and every second column hangs a little lower.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WakeField {
  /// The size of the canvas.
  canvas: (i32, i32),
  /// How many places there are, 1 at least.
  count: usize,
  /// The size of every card.
  size: CardSize,
  /// The cards of a full row.
  columns: usize,
  /// The rows, of which the last one need not be full.
  rows: usize,
  /// The left edge of the first column.
  left: i32,
  /// The top of the first row when the field is not scrolled.
  top: i32,
  /// How much lower every second column hangs here.
  hangs: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WakeField {
  /// The field for `count` places on a canvas of `canvas` units.
  ///
  /// # Panics
  ///
  /// When there is no place: the spawn of the world is always one.
  pub(crate) fn of(canvas: (i32, i32), count: usize) -> WakeField {
    assert!(count > 0, "the spawn of the world is always a place to wake");
    let room = canvas.1 - 2 * ENDS;
    let tall = |size: CardSize| {
      let rows = count.div_ceil(columns_of(size, canvas.0, count));
      rows as i32 * size.height()
    };
    let size = if tall(CardSize::Large) <= room {
      CardSize::Large
    } else if tall(CardSize::Middle) <= room {
      CardSize::Middle
    } else {
      CardSize::Small
    };
    let columns = columns_of(size, canvas.0, count);
    let tall = tall(size);
    let scrolls = tall > room;
    let hangs = if scrolls || tall + HANGS <= room {
      HANGS
    } else {
      0
    };
    let top = if scrolls {
      ENDS
    } else {
      ENDS + (room - tall - hangs) / 2
    };
    WakeField {
      canvas,
      count,
      size,
      columns,
      rows: count.div_ceil(columns),
      left: (canvas.0 - columns as i32 * size.width()) / 2,
      top,
      hangs,
    }
  }

  /// The rows of the field.
  pub(crate) fn rows(&self) -> usize {
    self.rows
  }

  /// The top and the bottom of the field.
  pub(crate) fn ends(&self) -> (i32, i32) {
    (ENDS, self.canvas.1 - ENDS)
  }

  /// The card of the place `index` when the field is scrolled by `offset`.
  pub(crate) fn card(&self, index: usize, offset: i32) -> UiRect {
    let (width, height) = (self.size.width(), self.size.height());
    let column = index % self.columns;
    let row = (index / self.columns) as i32;
    let hangs = (column % 2) as i32 * self.hangs;
    UiRect::new(
      self.left + column as i32 * width,
      self.top + row * height + hangs - offset,
      width,
      height,
    )
  }

  /// The card on which the picked island `index` is shown: one of middle
  /// size round the middle of its own, held inside the canvas and the field.
  /// `None` where the cards are not small and where the field is too low.
  pub(crate) fn near_card(
    &self,
    index: usize,
    offset: i32,
  ) -> Option<UiRect> {
    let (top, bottom) = self.ends();
    let near = CardSize::Middle;
    let (width, height) = (near.width(), near.height());
    if self.size != CardSize::Small || bottom - top < height {
      return None;
    }
    let own = self.card(index, offset);
    let x = own.x + (own.w - width) / 2;
    let y = own.y + (own.h - height) / 2 - PICKED_LIFT;
    Some(UiRect::new(
      x.clamp(0, self.canvas.0 - width),
      y.clamp(top, bottom - height),
      width,
      height,
    ))
  }

  /// How much of the height of `card` lies in the field, 0 for one that is
  /// out of view.
  pub(crate) fn seen(&self, card: &UiRect) -> i32 {
    let (top, bottom) = self.ends();
    let high = card.y.max(top);
    let low = (card.y + card.h).min(bottom);
    (low - high).max(0)
  }

  /// Whether at least half of the height of the row `row` is in view.
  pub(crate) fn shows_row(&self, row: usize, offset: i32) -> bool {
    let first = self.card(row * self.columns, offset);
    2 * self.seen(&first) >= first.h
  }

  /// The place whose card lies at `(x, y)`. The larger picture of the picked
  /// one does not count, so its neighbours can be picked under it.
  pub(crate) fn place_at(
    &self,
    (x, y): (i32, i32),
    offset: i32,
  ) -> Option<usize> {
    let (top, bottom) = self.ends();
    if y < top || y >= bottom {
      return None;
    }
    (0..self.count).find(|index| self.card(*index, offset).contains(x, y))
  }

  /// How far the field can be scrolled, 0 when all its cards are in view.
  pub(crate) fn last_offset(&self) -> i32 {
    let (top, bottom) = self.ends();
    let tall = self.rows as i32 * self.size.height();
    if tall <= bottom - top {
      return 0;
    }
    tall + HANGS - (bottom - top)
  }

  /// The offset nearest to `offset` at which the whole card of the place
  /// `index` is in view.
  pub(crate) fn offset_showing(&self, index: usize, offset: i32) -> i32 {
    let (top, bottom) = self.ends();
    let card = self.card(index, 0);
    offset
      .clamp(card.y + card.h - bottom, card.y - top)
      .clamp(0, self.last_offset())
  }

  /// The offset after `notches` notches of the wheel, up when they are
  /// positive: one row each, from one that begins at the top of the field to
  /// the next. It stops at both ends.
  pub(crate) fn offset_after(&self, offset: i32, notches: i32) -> i32 {
    let height = self.size.height();
    let rows = self.rows as i32;
    let notches = notches.clamp(-rows, rows);
    let row = if notches > 0 {
      // The row over the field, when one is cut.
      (offset + height - 1).div_euclid(height)
    } else {
      offset.div_euclid(height)
    };
    ((row - notches) * height).clamp(0, self.last_offset())
  }

  /// The place that `key` picks when the place `from` is picked: the one
  /// beside it, over it or under it, one a page away, the first or the last.
  /// It stops at the ends. With none picked an arrow or a page picks the
  /// first. `None` for any other key.
  pub(crate) fn place_after(
    &self,
    from: Option<usize>,
    key: Key,
  ) -> Option<usize> {
    let last = self.count - 1;
    let under = |index: usize| {
      if index / self.columns == last / self.columns {
        index
      } else {
        (index + self.columns).min(last)
      }
    };
    let (top, bottom) = self.ends();
    let page = ((bottom - top) / self.size.height()).max(1) as usize;
    let to = match (key, from) {
      (Key::Home, _) => 0,
      (Key::End, _) => last,
      (
        Key::Left
        | Key::Right
        | Key::Up
        | Key::Down
        | Key::PageUp
        | Key::PageDown,
        None,
      ) => 0,
      (Key::Left, Some(index)) => index.saturating_sub(1),
      (Key::Right, Some(index)) => (index + 1).min(last),
      (Key::Up, Some(index)) if index < self.columns => index,
      (Key::Up, Some(index)) => index - self.columns,
      (Key::Down, Some(index)) => under(index),
      (Key::PageUp, Some(index)) => {
        index - page.min(index / self.columns) * self.columns
      }
      (Key::PageDown, Some(index)) => {
        (0..page).fold(index, |index, _| under(index))
      }
      _ => return None,
    };
    Some(to)
  }
}

/// How many cards of `size` lie in a row on a canvas `width` wide: as many
/// as there is room for, and no more than the `count` places. The least
/// canvas, 320 wide, has room for one of any size.
fn columns_of(size: CardSize, width: i32, count: usize) -> usize {
  let room = (width - 2 * SIDE) / size.width();
  usize::try_from(room)
    .expect("a canvas is at least 320 wide")
    .clamp(1, count)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const OWNERS: (i32, i32) = (960, 540);
  const MEDIUM: (i32, i32) = (640, 360);
  const LEAST: (i32, i32) = (320, 240);

  /// The size of the cards of `count` places on `canvas`, and the corners of
  /// all of them.
  fn laid(
    canvas: (i32, i32),
    count: usize,
  ) -> (CardSize, Vec<(i32, i32)>) {
    let field = WakeField::of(canvas, count);
    let corner = |index: usize| {
      let card = field.card(index, 0);
      (card.x, card.y)
    };
    (field.size, (0..count).map(corner).collect())
  }

  /// The offsets at which the wheel stops on its way down.
  fn stops(field: &WakeField) -> Vec<i32> {
    let mut offsets = vec![0];
    loop {
      let next = field.offset_after(offsets[offsets.len() - 1], -1);
      if next == offsets[offsets.len() - 1] {
        return offsets;
      }
      offsets.push(next);
    }
  }

  #[test]
  fn r620_every_rectangle_of_the_canvas_of_the_owner() {
    let large = CardSize::Large;
    assert_eq!(laid(OWNERS, 1), (large, vec![(342, 105)]));
    let three = vec![(66, 105), (342, 115), (618, 105)];
    assert_eq!(laid(OWNERS, 3), (large, three));
    let middle = CardSize::Middle;
    let four = vec![(60, 149), (270, 159), (480, 149), (690, 159)];
    assert_eq!(laid(OWNERS, 4), (middle, four));
    let eight: Vec<(i32, i32)> = [38, 270]
      .into_iter()
      .flat_map(|y| [60, 270, 480, 690].map(|x| (x, y)))
      .collect();
    assert_eq!(laid(OWNERS, 8), (middle, eight), "they do not hang");
    // From nine on they are small, six in a row.
    let rows = |tops: &[i32], count: usize| -> Vec<(i32, i32)> {
      let row = |y: i32| {
        let lefts = [48, 192, 336, 480, 624, 768].into_iter().enumerate();
        lefts.map(move |(i, x)| (x, y + 10 * (i as i32 % 2)))
      };
      tops.iter().flat_map(|y| row(*y)).take(count).collect()
    };
    for count in 9..=12 {
      let want = (CardSize::Small, rows(&[97, 265], count));
      assert_eq!(laid(OWNERS, count), want, "{count}");
    }
    let want = (CardSize::Small, rows(&[36, 204, 372, 540], 20));
    assert_eq!(laid(OWNERS, 20), want);
    assert_eq!(stops(&WakeField::of(OWNERS, 20)), [0, 168, 214]);
  }

  #[test]
  fn r620_every_rectangle_of_the_smaller_canvases() {
    let middle = CardSize::Middle;
    assert_eq!(laid(MEDIUM, 1), (middle, vec![(215, 59)]));
    let two = vec![(110, 59), (320, 69)];
    assert_eq!(laid(MEDIUM, 2), (middle, two));
    let small = CardSize::Small;
    let three = vec![(104, 91), (248, 101), (392, 91)];
    assert_eq!(laid(MEDIUM, 3), (small, three));
    let (size, twenty) = laid(MEDIUM, 20);
    assert_eq!(size, small);
    let first = [(32, 36), (176, 46), (320, 36), (464, 46)];
    assert_eq!(twenty[..4], first);
    let offsets = stops(&WakeField::of(MEDIUM, 20));
    assert_eq!(offsets, [0, 168, 336, 504, 562]);
    assert_eq!(laid(LEAST, 1), (small, vec![(88, 36)]));
    let two = vec![(16, 36), (160, 36)];
    assert_eq!(laid(LEAST, 2), (small, two), "they do not hang");
    assert_eq!(stops(&WakeField::of(LEAST, 2)), [0]);
  }

  #[test]
  fn r620_the_wheel_stops_at_the_rows_and_at_both_ends() {
    let field = WakeField::of(OWNERS, 20);
    assert_eq!(field.last_offset(), 214);
    for (from, notches, to) in [
      (0, 1, 0),
      (0, -1, 168),
      (168, -1, 214),
      (214, -1, 214),
      (214, 1, 168),
      (168, 1, 0),
      (100, 1, 0),
      (100, -1, 168),
      (0, -2, 214),
      (214, 2, 0),
      (0, i32::MIN, 214),
      (214, i32::MAX, 0),
    ] {
      let offset = field.offset_after(from, notches);
      assert_eq!(offset, to, "{notches} notches from {from}");
    }
    // Nothing scrolls where all of them have room.
    let field = WakeField::of(OWNERS, 12);
    assert_eq!(field.last_offset(), 0);
    assert_eq!(field.offset_after(0, -3), 0);
  }

  #[test]
  fn r620_every_place_can_be_brought_into_view() {
    for canvas in [OWNERS, MEDIUM, LEAST, (480, 270), (1920, 1080)] {
      for count in 1..=65 {
        let field = WakeField::of(canvas, count);
        let last = field.last_offset();
        for index in 0..count {
          for from in [0, last / 2, last] {
            let offset = field.offset_showing(index, from);
            assert!((0..=last).contains(&offset));
            let card = field.card(index, offset);
            let at = format!("{index} of {count} on {canvas:?}");
            assert_eq!(field.seen(&card), card.h, "{at}");
            assert!(card.x >= 0 && card.x + card.w <= canvas.0, "{at}");
            // One that is in view already does not move.
            assert_eq!(field.offset_showing(index, offset), offset);
          }
        }
      }
    }
  }

  #[test]
  fn r620_the_picked_one_of_small_ones_comes_nearer_inside_the_field() {
    let field = WakeField::of(OWNERS, 12);
    // Its own card is (336, 97), 144 by 168.
    let near = field.near_card(2, 0).expect("the field is high enough");
    assert_eq!(near, UiRect::new(303, 60, 210, 232));
    for canvas in [OWNERS, MEDIUM, (480, 304), (1920, 1080)] {
      let field = WakeField::of(canvas, 65);
      let (top, bottom) = field.ends();
      assert_eq!(field.size, CardSize::Small, "{canvas:?}");
      for index in 0..65 {
        let offset = field.offset_showing(index, 0);
        let near = field.near_card(index, offset);
        let near = near.expect("the field is high enough");
        assert!(near.x >= 0 && near.x + near.w <= canvas.0, "{near:?}");
        assert!(near.y >= top && near.y + near.h <= bottom, "{near:?}");
      }
    }
    // A field that is lower than 232 has no room for it, and larger cards
    // stay as they are.
    assert_eq!(WakeField::of((480, 303), 65).near_card(0, 0), None);
    assert_eq!(WakeField::of(LEAST, 5).near_card(0, 0), None);
    assert_eq!(WakeField::of(OWNERS, 8).near_card(0, 0), None);
  }

  #[test]
  fn r620_a_click_goes_by_the_cells_inside_the_field() {
    let field = WakeField::of(OWNERS, 20);
    assert_eq!(field.place_at((48, 36), 0), Some(0));
    assert_eq!(field.place_at((191, 203), 0), Some(0));
    assert_eq!(field.place_at((192, 45), 0), None, "the second one hangs");
    assert_eq!(field.place_at((192, 46), 0), Some(1));
    assert_eq!(field.place_at((48, 204), 0), Some(6));
    assert_eq!(field.place_at((47, 100), 0), None, "beside them");
    assert_eq!(field.place_at((912, 100), 0), None);
    // The rows over and under the field are not hit.
    assert_eq!(field.place_at((48, 35), 100), None);
    assert_eq!(field.place_at((48, 36), 100), Some(0));
    assert_eq!(field.place_at((48, 503), 0), Some(12));
    assert_eq!(field.place_at((48, 504), 0), None);
    // The last row has two of them.
    assert_eq!(field.place_at((60, 480), 214), Some(18));
    assert_eq!(field.place_at((348, 480), 214), None);
  }

  #[test]
  fn r620_the_keys_go_from_place_to_place_and_stop_at_the_ends() {
    // Six in a row, four rows, two in the last; two rows are a page.
    let field = WakeField::of(OWNERS, 20);
    for (key, from, to) in [
      (Key::Right, None, 0),
      (Key::Up, None, 0),
      (Key::PageDown, None, 0),
      (Key::Home, None, 0),
      (Key::End, None, 19),
      (Key::Left, Some(0), 0),
      (Key::Left, Some(6), 5),
      (Key::Right, Some(5), 6),
      (Key::Right, Some(19), 19),
      (Key::Up, Some(3), 3),
      (Key::Up, Some(9), 3),
      (Key::Down, Some(3), 9),
      (Key::Down, Some(13), 19),
      (Key::Down, Some(16), 19),
      (Key::Down, Some(18), 18),
      (Key::PageDown, Some(1), 13),
      (Key::PageDown, Some(9), 19),
      (Key::PageUp, Some(19), 7),
      (Key::PageUp, Some(8), 2),
      (Key::Home, Some(9), 0),
      (Key::End, Some(9), 19),
    ] {
      let place = field.place_after(from, key);
      assert_eq!(place, Some(to), "{key:?} from {from:?}");
    }
    assert_eq!(field.place_after(None, Key::W), None);
    assert_eq!(field.place_after(Some(3), Key::Tab), None);
    // A single place is all there is.
    let one = WakeField::of(LEAST, 1);
    for key in [Key::Left, Key::Right, Key::Down, Key::PageUp, Key::End] {
      assert_eq!(one.place_after(Some(0), key), Some(0), "{key:?}");
    }
  }

  #[test]
  #[should_panic(expected = "always a place")]
  fn r620_a_field_without_a_place_is_refused() {
    WakeField::of(OWNERS, 0);
  }
}
