//! The screen of the bath of the dream: his lands as islands in the evening
//! sky, and the pick that wakes him there (docs/aether_design.md, 11;
//! R620).
//!
//! It has no panel and no ground of its own: the window draws the sky of the
//! dream under it (`Game::dream_sky`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;
use crate::card_size::CardSize;
use crate::wake_card::WakeCard;
use crate::wake_field::{WakeField, PICKED_LIFT};
use crate::wake_view::WakeView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour of all words, dark blue (APPROX, R620).
const INK: Rgb = Rgb::from_hex(0x26_304F);

/// The heading (own text, APPROX, R620).
const QUESTION: &str = "Where will you wake?";

/// What one is told whose file comes from an older version, which knew only
/// the last of his beds (own text, APPROX, R620).
const OLD_BEDS: &str =
  "Beds you slept in long ago hang here once you touch them again.";

/// The top of that line, under the heading (APPROX, R620).
const OLD_BEDS_Y: i32 = 27;

/// What that line leaves free of the width of the canvas (APPROX, R620).
const OLD_BEDS_FREE: i32 = 16;

/// How far over the bottom of the canvas the sentence begins (APPROX, R620).
const TOLD_UP: i32 = 34;

/// What the sentence leaves free of the width of the canvas (APPROX, R620).
const TOLD_FREE: i32 = 8;

/// How far over the bottom of the canvas the two buttons begin (APPROX,
/// R620).
const SOFT_UP: i32 = 20;

/// The width of a button (APPROX, R620).
const SOFT_W: i32 = 100;

/// The height of a button (APPROX, R620).
const SOFT_H: i32 = 16;

/// Half the gap between the two buttons (APPROX, R620).
const SOFT_GAP: i32 = 2;

/// From how much lower an island comes, in canvas units (APPROX, R620).
const COMES_FROM: f32 = 10.0;

/// How far the island under the pointer is lifted (APPROX, R620).
const POINTED_LIFT: i32 = 3;

/// The way over which an island fades out at an edge of the field (APPROX,
/// R620).
const FADES_OVER: f32 = 24.0;

/// How white the strip behind the words of the picked island is, over the
/// pictures of its neighbours (APPROX, R620).
const STRIP_WHITE: f32 = 0.6;

/// How far that strip reaches beyond the words at each side, and over them
/// and under them half as far (APPROX, R620).
const STRIP_EDGE: i32 = 4;

/// The side of a dot, one for each row of a field that scrolls (APPROX,
/// R620).
const DOT: i32 = 3;

/// How far from the right edge of the canvas the dots begin (APPROX, R620).
const DOTS_IN: i32 = 9;

/// The way from a dot to the next, where the field is high enough for all
/// of them (APPROX, R620).
const DOT_PITCH: i32 = 8;

/// The ink of the dot of a row that is in view (APPROX, R620).
const DOT_ARGB: u32 = 0xFF26_304F;

/// The ink of the dot of a row that is not (APPROX, R620).
const DOT_OFF_ARGB: u32 = 0x5026_304F;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenLayout {
  /// The screen of the bath as `view` has it, with an island for each of
  /// `cards` that is in view. `older` says whether he is told of the beds
  /// that his file does not know.
  ///
  /// The prims come in this order: the islands, the picked one of small
  /// ones last and with its strip of white before it; the words; the buttons
  /// "Wake here" and "Dream on"; the dots; and over everything the white,
  /// while there is any. After 1.7 seconds two frames are equal.
  ///
  /// # Panics
  ///
  /// When there is no card: the spawn of the world always has one.
  pub(crate) fn wake(
    &self,
    view: &WakeView,
    cards: &[WakeCard],
    older: bool,
  ) -> UiFrame {
    let canvas = (self.canvas_w, self.canvas_h);
    let field = WakeField::of(canvas, cards.len());
    let offset = view.offset_on(&field, self.seconds);
    let cursor = (self.cursor_x, self.cursor_y);
    // A pointer that has not moved since a key picked points at nothing.
    let pointed = field
      .place_at(cursor, offset)
      .filter(|_| view.rests.is_none());
    let picked = view.place_in(cards);
    let mut frame = UiFrame::new();
    self.islands(&mut frame, view, cards, &field, (pointed, picked));
    self.ink(&mut frame, HEADING_Y, QUESTION, LARGE_SCALE);
    let room = self.canvas_w - OLD_BEDS_FREE;
    if older && text_width(OLD_BEDS) <= room {
      self.ink(&mut frame, OLD_BEDS_Y, OLD_BEDS, 1);
    }
    if let Some(index) = pointed.or(picked) {
      let told = cards[index].told_in(self.canvas_w - TOLD_FREE);
      self.ink(&mut frame, self.canvas_h - TOLD_UP, &told, 1);
    }
    let middle = self.canvas_w / 2;
    let may_wake = picked.is_some_and(|index| cards[index].open);
    self.soft(&mut frame, middle - SOFT_GAP - SOFT_W, "Wake here", may_wake);
    self.soft(&mut frame, middle + SOFT_GAP, "Dream on", true);
    self.dots(&mut frame, &field, offset);
    let white = white_argb(view.white(self.seconds));
    if white > white_argb(0.0) {
      frame.push(UiPrim::Fill {
        rect: UiRect::new(0, 0, self.canvas_w, self.canvas_h),
        argb: white,
      });
    }
    frame
  }

  /// The islands that are in view, of which `pointed` lies under the pointer
  /// and `picked` is picked.
  fn islands(
    &self,
    frame: &mut UiFrame,
    view: &WakeView,
    cards: &[WakeCard],
    field: &WakeField,
    (pointed, picked): (Option<usize>, Option<usize>),
  ) {
    let now = self.seconds;
    let offset = view.offset_on(field, now);
    let mut nearer = None;
    let in_view = (0..cards.len())
      .map(|index| (index, field.card(index, offset)))
      .filter(|(_, cell)| field.seen(cell) > 0);
    for (place, (index, cell)) in in_view.enumerate() {
      let come = view.comes(place, now);
      if come == 0.0 {
        continue;
      }
      let lower = (COMES_FROM * (1.0 - come)).round() as i32;
      let is_picked = picked == Some(index);
      let near = field.near_card(index, offset).filter(|_| is_picked);
      if let Some(near) = near {
        // It fades with its own card, which may be partly out of view.
        let seen = (field.seen(&cell) as f32 / FADES_OVER).min(1.0);
        nearer = Some((index, moved(near, lower), come * seen));
        continue;
      }
      let lift = if is_picked {
        PICKED_LIFT
      } else if pointed == Some(index) {
        POINTED_LIFT
      } else {
        0
      };
      let cut = (field.seen(&cell) < cell.h).then(|| field.ends());
      let at = moved(cell, lower - lift);
      frame.push(self.island(&cards[index], at, come, is_picked, cut));
    }
    let Some((index, at, alpha)) = nearer else {
      return;
    };
    let island = self.island(&cards[index], at, alpha, true, None);
    frame.push(strip(&cards[index], &at, alpha));
    frame.push(island);
  }

  /// The island of `card` on the card at `at`, `alpha` of it there. `cut`
  /// are the ends of the field when one of them lies across it: it fades out
  /// there and has no words.
  fn island(
    &self,
    card: &WakeCard,
    at: UiRect,
    alpha: f32,
    picked: bool,
    cut: Option<(i32, i32)>,
  ) -> UiPrim {
    let size = CardSize::of_card(&at);
    let (name, line, shown) = match cut {
      Some(ends) => (String::new(), String::new(), ends),
      None => (
        card.name_in(at.w, size.words()),
        card.line_in(at.w),
        (0, self.canvas_h),
      ),
    };
    UiPrim::Island {
      rect: size.picture(&at),
      card: at,
      at: card.at,
      light: card.light,
      name,
      line,
      words: size.words(),
      alpha,
      picked,
      open: card.open,
      shown,
    }
  }

  /// Dark ink in the middle of the canvas, without the shadow that the
  /// labels of the other screens have.
  fn ink(&self, frame: &mut UiFrame, y: i32, text: &str, scale: u32) {
    frame.push(UiPrim::Label {
      x: self.column_x(text_width(text) * scale as i32),
      y,
      text: text.to_owned(),
      color: INK,
      shadow: false,
      scale,
    });
  }

  /// A soft button at the foot of the canvas, whose left edge is `x`.
  fn soft(&self, frame: &mut UiFrame, x: i32, label: &str, enabled: bool) {
    let rect = UiRect::new(x, self.canvas_h - SOFT_UP, SOFT_W, SOFT_H);
    frame.push(UiPrim::SoftButton {
      rect,
      label: label.to_owned(),
      hovered: rect.contains(self.cursor_x, self.cursor_y),
      enabled,
    });
  }

  /// A dot for each row of `field`, dark for those that are in view at
  /// `offset`. A field that does not scroll has none.
  fn dots(&self, frame: &mut UiFrame, field: &WakeField, offset: i32) {
    if field.last_offset() == 0 {
      return;
    }
    let rows = field.rows() as i32;
    let (top, bottom) = field.ends();
    let pitch = DOT_PITCH.min((bottom - top) / rows);
    let first = (self.canvas_h - (rows - 1) * pitch - DOT) / 2;
    for row in 0..field.rows() {
      let y = first + row as i32 * pitch;
      frame.push(UiPrim::Fill {
        rect: UiRect::new(self.canvas_w - DOTS_IN, y, DOT, DOT),
        argb: if field.shows_row(row, offset) {
          DOT_ARGB
        } else {
          DOT_OFF_ARGB
        },
      });
    }
  }
}

/// The strip of white behind the words of the picked island on the card at
/// `at`, when `alpha` of that island is there.
fn strip(card: &WakeCard, at: &UiRect, alpha: f32) -> UiPrim {
  let size = CardSize::of_card(at);
  let name = card.name_in(at.w, size.words());
  let name = text_width(&name) * size.words() as i32;
  let line = text_width(&card.line_in(at.w));
  let width = (name.max(line) + 2 * STRIP_EDGE).min(at.w);
  let top = size.name_y() - STRIP_EDGE / 2;
  // A letter is 8 units high.
  let height = size.line_y() + 8 + STRIP_EDGE / 2 - top;
  UiPrim::Fill {
    rect: UiRect::new(
      at.x + (at.w - width) / 2,
      at.y + top,
      width,
      height,
    ),
    argb: white_argb(STRIP_WHITE * alpha),
  }
}

/// `card`, so many units lower.
fn moved(card: UiRect, lower: i32) -> UiRect {
  UiRect::new(card.x, card.y + lower, card.w, card.h)
}

/// White of which the part `share` covers what lies under it.
fn white_argb(share: f32) -> u32 {
  let alpha = (share.clamp(0.0, 1.0) * 255.0).round() as u32;
  (alpha << 24) | 0x00FF_FFFF
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::wake_at::WakeAt;
  use haiku_content::Biome;
  use haiku_core::{BlockPos, DimensionId};

  const OWNERS: (i32, i32) = (960, 540);
  const LEAST: (i32, i32) = (320, 240);

  /// The canvases the screen is tried on.
  const CANVASES: [(i32, i32); 5] =
    [LEAST, (480, 270), (640, 360), OWNERS, (1920, 1080)];

  /// A cursor that lies on nothing.
  const NOWHERE: (i32, i32) = (0, 0);

  /// The place of the card `index`.
  fn at(index: usize) -> WakeAt {
    let pos = BlockPos::new(100 * index as i32, 64, 0);
    WakeAt::Home(DimensionId::Overworld, pos)
  }

  /// `count` cards of places that stand.
  fn cards(count: usize) -> Vec<WakeCard> {
    let card = |index: usize| WakeCard {
      at: at(index),
      name: "Plains".to_owned(),
      line: format!("{} blocks east", 100 * index),
      told: format!("The place {index}."),
      light: 0xFF_E7A0,
      open: true,
    };
    (0..count).map(card).collect()
  }

  /// A view that opened at 0, with the place `picked` picked.
  fn view(picked: Option<usize>) -> WakeView {
    WakeView::opened(0.0, false, picked.map(at))
  }

  /// The frame of `view` after `seconds` seconds.
  fn frame(
    canvas: (i32, i32),
    cursor: (i32, i32),
    seconds: f32,
    view: &WakeView,
    cards: &[WakeCard],
  ) -> UiFrame {
    let layout = ScreenLayout::new(canvas, cursor, true, seconds);
    layout.wake(view, cards, true)
  }

  /// The card, the name and the alpha of each island of `frame`, with its
  /// place.
  fn islands(frame: &UiFrame) -> Vec<(WakeAt, UiRect, String, f32)> {
    let prims = frame.prims.iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::Island {
          at,
          card,
          name,
          alpha,
          ..
        } => Some((*at, *card, name.clone(), *alpha)),
        _ => None,
      })
      .collect()
  }

  /// The texts of the labels of `frame`, each with its corner.
  fn labels(frame: &UiFrame) -> Vec<(i32, i32, String)> {
    let prims = frame.prims.iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::Label { x, y, text, .. } => Some((*x, *y, text.clone())),
        _ => None,
      })
      .collect()
  }

  /// The whole canvas in white, `alpha` of 255.
  fn sheet(canvas: (i32, i32), alpha: u32) -> UiPrim {
    UiPrim::Fill {
      rect: UiRect::new(0, 0, canvas.0, canvas.1),
      argb: (alpha << 24) | 0x00FF_FFFF,
    }
  }

  #[test]
  fn r620_the_white_covers_everything_on_opening_and_on_leaving() {
    let many = cards(20);
    for canvas in CANVASES {
      let mut view = view(Some(0));
      let opens = frame(canvas, NOWHERE, 0.0, &view, &many);
      assert_eq!(opens.prims.last(), Some(&sheet(canvas, 255)));
      // Half its time later a quarter of it is left, over all the rest.
      let clears = frame(canvas, NOWHERE, 0.6, &view, &many);
      assert_eq!(clears.prims.last(), Some(&sheet(canvas, 64)));
      assert!(!islands(&clears).is_empty() && !labels(&clears).is_empty());
      let clear = frame(canvas, NOWHERE, 1.3, &view, &many);
      let covers = |prim: &UiPrim| {
        matches!(prim, UiPrim::Fill { rect, .. } if rect.w == canvas.0)
      };
      assert!(!clear.prims.iter().any(covers), "it is left out");
      assert!(view.choose(&many[0], 5.0));
      let goes = frame(canvas, NOWHERE, 5.5, &view, &many);
      assert_eq!(goes.prims.last(), Some(&sheet(canvas, 255)));
      assert_eq!(goes.prims.iter().filter(|prim| covers(prim)).count(), 1);
    }
  }

  #[test]
  fn r620_after_1_7_seconds_every_frame_is_the_same() {
    for canvas in CANVASES {
      for picked in [None, Some(0), Some(11)] {
        let (view, many) = (view(picked), cards(12));
        let still = frame(canvas, NOWHERE, 1.8, &view, &many);
        for seconds in [1.7, 3.0, 60.0, 9_000.5] {
          let later = frame(canvas, NOWHERE, seconds, &view, &many);
          assert_eq!(later, still, "{seconds} on {canvas:?}");
        }
      }
    }
    let (view, many) = (view(None), cards(12));
    let moves = frame(OWNERS, NOWHERE, 1.5, &view, &many);
    assert_ne!(moves, frame(OWNERS, NOWHERE, 1.8, &view, &many));
  }

  #[test]
  fn r620_heading_sentence_and_buttons_have_their_places() {
    let two = cards(2);
    let shown = frame(OWNERS, NOWHERE, 9.0, &view(Some(1)), &two);
    let old = (960 - 63 * 6) / 2;
    // The sentence has 12 letters, 72 units.
    let want = [
      (360, 8, QUESTION.to_owned()),
      (old, 27, OLD_BEDS.to_owned()),
      (444, 506, "The place 1.".to_owned()),
    ];
    assert_eq!(labels(&shown), want);
    let ink = |prim: &UiPrim| match prim {
      UiPrim::Label { color, shadow, .. } => *color == INK && !shadow,
      _ => true,
    };
    assert!(shown.prims.iter().all(ink), "dark, and without a shadow");
    let soft = |x: i32, label: &str| UiPrim::SoftButton {
      rect: UiRect::new(x, 520, 100, 16),
      label: label.to_owned(),
      hovered: false,
      enabled: true,
    };
    let wake = soft(378, "Wake here");
    let on = soft(482, "Dream on");
    assert_eq!(shown.prims[shown.prims.len() - 2..], [wake, on]);
    assert_eq!(shown.button_at(400, 530), Some(0));
    assert_eq!(shown.button_at(500, 530), Some(1));
    // The line about old beds has no room on the least canvas.
    let least = frame(LEAST, NOWHERE, 9.0, &view(None), &two);
    let heading = (40, 8, QUESTION.to_owned());
    assert_eq!(labels(&least), [heading], "and nothing is picked");
  }

  #[test]
  fn r620_wake_here_is_pale_without_a_pick_and_where_nothing_is_left() {
    let mut two = cards(2);
    two[1].open = false;
    two[1].told = "The bed is gone. You cannot wake here.".to_owned();
    for (picked, lit) in [(None, false), (Some(0), true), (Some(1), false)] {
      let shown = frame(OWNERS, NOWHERE, 9.0, &view(picked), &two);
      let hit = shown.button_at(400, 530);
      assert_eq!(hit, lit.then_some(0), "{picked:?}");
      assert_eq!(shown.button_at(500, 530), Some(1), "he may stay");
      let told = labels(&shown).into_iter().map(|label| label.2);
      let gone = told.filter(|told| *told == two[1].told).count();
      assert_eq!(gone, usize::from(picked == Some(1)));
    }
  }

  #[test]
  fn r620_no_island_lies_outside_for_1_to_60_places() {
    for canvas in CANVASES {
      for count in 1..=60 {
        let many = cards(count);
        let field = WakeField::of(canvas, count);
        for index in [0, count / 2, count - 1] {
          let mut view = view(Some(index));
          view.begin_at(field.offset_showing(index, 0));
          let shown = frame(canvas, NOWHERE, 9.0, &view, &many);
          let mut seen_picked = false;
          for prim in &shown.prims {
            let UiPrim::Island {
              rect,
              card,
              at: place,
              name,
              shown,
              alpha,
              picked,
              ..
            } = prim
            else {
              continue;
            };
            let what = format!("{card:?} of {count} on {canvas:?}");
            assert!(card.x >= 0 && card.x + card.w <= canvas.0, "{what}");
            assert!(rect.x >= card.x && rect.w <= card.w, "{what}");
            assert_eq!(*alpha, 1.0, "{what}");
            // One with words lies whole on the canvas, over the sentence.
            if name.is_empty() {
              assert_eq!(*shown, (36, canvas.1 - 36), "{what}");
            } else {
              let low = card.y + card.h;
              assert!(card.y >= 31 && low <= canvas.1 - 36, "{what}");
              assert_eq!(*shown, (0, canvas.1), "{what}");
            }
            assert_eq!(*picked, *place == at(index), "{what}");
            seen_picked |= *picked && !name.is_empty();
          }
          assert!(seen_picked, "{index} of {count} on {canvas:?}");
        }
      }
    }
  }

  #[test]
  fn r620_an_island_lifts_under_the_pointer_and_more_when_it_is_picked() {
    let four = cards(4);
    // The cards are (60, 149), (270, 159), (480, 149) and (690, 159).
    let shown = frame(OWNERS, (300, 200), 9.0, &view(Some(2)), &four);
    let tops: Vec<i32> = islands(&shown).iter().map(|i| i.1.y).collect();
    assert_eq!(tops, [149, 156, 144, 159]);
    let told = labels(&shown).pop().expect("there is a sentence");
    assert_eq!(told.2, "The place 1.", "it speaks of the one he points at");
    let shown = frame(OWNERS, (500, 200), 9.0, &view(Some(2)), &four);
    let tops: Vec<i32> = islands(&shown).iter().map(|i| i.1.y).collect();
    assert_eq!(tops, [149, 159, 144, 159], "not both at once");
    // A pointer that lies still since a key picked says nothing: the
    // sentence speaks of the place where that key wakes him.
    let mut keyed = view(Some(2));
    keyed.rests = Some((300, 200));
    let shown = frame(OWNERS, (300, 200), 9.0, &keyed, &four);
    let tops: Vec<i32> = islands(&shown).iter().map(|i| i.1.y).collect();
    assert_eq!(tops, [149, 159, 144, 159]);
    let told = labels(&shown).pop().expect("there is a sentence");
    assert_eq!(told.2, "The place 2.");
  }

  #[test]
  fn r620_the_islands_come_from_below_one_after_the_other() {
    let four = cards(4);
    let shown = frame(OWNERS, NOWHERE, 0.2, &view(None), &four);
    assert!(islands(&shown).is_empty(), "the white is still full");
    // After 0.55 seconds the first has three quarters of its way, and the
    // others follow at 0.07 seconds each.
    let shown = frame(OWNERS, NOWHERE, 0.55, &view(None), &four);
    let come = islands(&shown);
    assert_eq!(come.len(), 4);
    // 2.5 of its 10 units are left, rounded.
    assert!((151..=152).contains(&come[0].1.y), "{:?}", come[0]);
    assert!((come[0].3 - 0.75).abs() < 1e-4);
    for (one, next) in come.iter().zip(&come[1..]) {
      assert!(one.3 > next.3, "{one:?}, {next:?}");
    }
  }

  #[test]
  fn r620_the_picked_one_of_small_ones_is_drawn_last_on_its_white_strip() {
    let many = cards(12);
    let shown = frame(OWNERS, NOWHERE, 9.0, &view(Some(2)), &many);
    let drawn = islands(&shown);
    assert_eq!(drawn.len(), 12, "each once");
    assert_eq!((drawn[11].0, &drawn[11].2[..]), (at(2), "Plains"));
    assert_eq!(drawn[11].1, UiRect::new(303, 60, 210, 232));
    assert!(drawn[..11].iter().all(|island| island.1.w == 144));
    let is_near = |prim: &UiPrim| {
      matches!(prim, UiPrim::Island { picked: true, .. })
    };
    let near = shown.prims.iter().position(is_near).expect("it is there");
    // "200 blocks east", 15 letters, is the wider line: 90 and 8 units.
    let strip = UiPrim::Fill {
      rect: UiRect::new(303 + 56, 60 + 210, 98, 22),
      argb: 0x99FF_FFFF,
    };
    assert_eq!(shown.prims[near - 1], strip);
    // A click on a neighbour under it is a click on that neighbour.
    let field = WakeField::of(OWNERS, 12);
    let under = drawn[11].1;
    assert!(under.contains(320, 200));
    assert_eq!(field.place_at((320, 200), 0), Some(1));
  }

  #[test]
  fn r620_a_field_that_scrolls_fades_at_its_ends_and_has_a_dot_a_row() {
    let many = cards(20);
    let shown = frame(OWNERS, NOWHERE, 9.0, &view(None), &many);
    let drawn = islands(&shown);
    assert_eq!(drawn.len(), 18, "the fourth row is out of view");
    for (index, island) in drawn.iter().enumerate() {
      let cut = index >= 12;
      assert_eq!(island.2.is_empty(), cut, "{island:?}");
    }
    let dots: Vec<(UiRect, u32)> = shown
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Fill { rect, argb } => Some((*rect, *argb)),
        _ => None,
      })
      .collect();
    // 27 units high round 270. The third row is seen for the most part.
    let dot = |y: i32, argb: u32| (UiRect::new(951, y, 3, 3), argb);
    let want = [
      dot(256, DOT_ARGB),
      dot(264, DOT_ARGB),
      dot(272, DOT_ARGB),
      dot(280, DOT_OFF_ARGB),
    ];
    assert_eq!(dots, want);
    // The most that there can be stay on the least canvas.
    let shown = frame(LEAST, NOWHERE, 9.0, &view(None), &cards(65));
    for prim in &shown.prims {
      if let UiPrim::Fill { rect, .. } = prim {
        assert!(rect.y >= 0 && rect.y + rect.h <= 240, "{rect:?}");
      }
    }
  }

  #[test]
  fn r620_all_words_fit_and_are_plain() {
    let c = Content::get();
    let long: Vec<WakeCard> = Biome::ALL
      .into_iter()
      .enumerate()
      .map(|(index, biome)| {
        let land = c.biome(biome).display_name;
        WakeCard {
          name: land.to_owned(),
          line: format!("{} blocks north-east", 12_400_000 + index),
          told: format!(
            "A bed in the {land}, 1240 blocks north-east of where you \
             began. You last lay here 312 nights ago."
          ),
          ..cards(index + 1).remove(index)
        }
      })
      .collect();
    for canvas in CANVASES {
      // As many as there are, and so few that the cards are large.
      for few in long.chunks(3).chain([&long[..]]) {
        let field = WakeField::of(canvas, few.len());
        for (index, card) in few.iter().enumerate() {
          let mut view = WakeView::opened(0.0, false, Some(card.at));
          view.begin_at(field.offset_showing(index, 0));
          let shown = frame(canvas, NOWHERE, 9.0, &view, few);
          for prim in &shown.prims {
            match prim {
              UiPrim::Label { x, text, scale, .. } => {
                let width = text_width(text) * *scale as i32;
                assert!(*x >= 0 && x + width <= canvas.0, "{text}");
                assert!(text.is_ascii(), "{text}");
              }
              UiPrim::Island {
                card,
                name,
                line,
                words,
                ..
              } => {
                let width = text_width(name) * *words as i32;
                assert!(width <= card.w, "{name} on {card:?}");
                assert!(text_width(line) <= card.w, "{line} on {card:?}");
                assert!(name.is_ascii() && line.is_ascii(), "{name}");
              }
              UiPrim::SoftButton { rect, label, .. } => {
                assert!(text_width(label) < rect.w && label.is_ascii());
              }
              _ => {}
            }
          }
        }
      }
    }
  }
}
