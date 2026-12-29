//! The window of the Loom: the grid of patterns with its scroll bar, and the
//! banner that would come of it (Spec 12.4.1, L5529; R652). Its slots are
//! laid out with those of every window (`slot_offset`).
//!
//! The places are those of the picture that the packs have of the window.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BannerArms, BannerLayer, BannerPattern, DyeColor};
use haiku_items::{WeaveState, WEAVE_COLUMNS, WEAVE_ROWS};

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The place of the banner slot in the window.
pub(super) const WEAVE_BANNER_OFFSET: (i32, i32) = (13, 26);

/// The place of the dye slot in the window.
pub(super) const WEAVE_DYE_OFFSET: (i32, i32) = (33, 26);

/// The place of the slot for a pattern item in the window.
pub(super) const WEAVE_PATTERN_OFFSET: (i32, i32) = (23, 45);

/// The place of the result in the window.
pub(super) const WEAVE_RESULT_OFFSET: (i32, i32) = (143, 57);

/// The place of the first button of the grid.
const GRID: (i32, i32) = (60, 13);

/// The side of a button.
const CELL: i32 = 14;

/// The cloth on a button: its place and its size.
const CELL_CLOTH: (i32, i32, i32, i32) = (4, 1, 6, 12);

/// The place of the scroll bar.
const BAR: (i32, i32) = (119, 13);

/// The width and the height of the scroller on it.
const SCROLLER: (i32, i32) = (12, 15);

/// The cloth of the large preview: its place and its size, one unit of the
/// window to one of the cloth.
const PREVIEW: (i32, i32, i32, i32) = (141, 8, 20, 40);

/// What the grid says over a banner that takes no more layers, a line each
/// (own text, R652).
const FULL_LINES: [&str; 4] =
  ["It bears", "6 layers", "and has", "no room."];

/// The height of a line of it.
const FULL_LINE_H: i32 = 11;

/// The top of the first of them, from that of the grid.
const FULL_TOP: i32 = 7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenLayout {
  /// Draws what a window of the Loom at `origin` has beside its slots.
  /// Returns the name of the pattern under the cursor, for a tooltip.
  ///
  /// Each button shows its pattern in the colour of the dye on the field of
  /// the banner. Where the two are the same it would show nothing, so the
  /// field is then another grey (APPROX).
  pub(super) fn weave_window(
    &self,
    frame: &mut UiFrame,
    origin: (i32, i32),
    state: &WeaveState,
    c: &Content,
  ) -> Option<Vec<(String, Rgb)>> {
    let (x0, y0) = origin;
    let offers = state.offers(c);
    let row = state.first_row(c);
    let mut told = None;
    if let Some(colours) = state.colours(c) {
      let shown = offers.iter().skip(row * WEAVE_COLUMNS);
      for (at, pattern) in shown.take(WEAVE_COLUMNS * WEAVE_ROWS).enumerate()
      {
        let x = x0 + GRID.0 + (at % WEAVE_COLUMNS) as i32 * CELL;
        let y = y0 + GRID.1 + (at / WEAVE_COLUMNS) as i32 * CELL;
        let rect = UiRect::new(x, y, CELL, CELL);
        let hovered = rect.contains(self.cursor_x, self.cursor_y);
        if hovered {
          told = Some(vec![(pattern.display_name().to_string(), TEXT)]);
        }
        frame.push(UiPrim::PatternButton {
          rect,
          hovered,
          chosen: state.choice(c) == Some(*pattern),
        });
        let (dx, dy, w, h) = CELL_CLOTH;
        frame.push(UiPrim::Cloth {
          rect: UiRect::new(x + dx, y + dy, w, h),
          arms: sample(*pattern, colours),
        });
      }
    }
    if state.is_full(c) {
      for (line, text) in FULL_LINES.iter().enumerate() {
        let width = CELL * WEAVE_COLUMNS as i32;
        let x = x0 + GRID.0 + (width - text_width(text)) / 2;
        let y = y0 + GRID.1 + FULL_TOP + line as i32 * FULL_LINE_H;
        self.label(frame, x, y, text, TEXT, 1);
      }
    }
    let last = state.last_row(c);
    let bar = weave_track(origin);
    let along = match last {
      0 => 0,
      _ => (bar.h - SCROLLER.1) * row as i32 / last as i32,
    };
    frame.push(UiPrim::PatternScroller {
      x: bar.x,
      y: bar.y + along,
      enabled: last > 0,
    });
    if let Some(arms) = state.preview(c) {
      let (dx, dy, w, h) = PREVIEW;
      frame.push(UiPrim::Cloth {
        rect: UiRect::new(x0 + dx, y0 + dy, w, h),
        arms,
      });
    }
    told
  }

  /// The row that a press at the cursor asks of the scroll bar of the Loom
  /// whose grid ends at the row `last`: the one whose scroller place is
  /// nearest, as on the Item Selection screen (R561). `None` when the cursor
  /// is off the bar or every row is seen.
  pub(crate) fn weave_bar_row(&self, last: usize) -> Option<usize> {
    let x0 = (self.canvas_w - WINDOW_W) / 2;
    let y0 = (self.canvas_h - window_height(MenuKind::Loom)) / 2;
    let track = weave_track((x0, y0));
    if last == 0 || !track.contains(self.cursor_x, self.cursor_y) {
      return None;
    }
    let span = track.h - SCROLLER.1;
    let along = (self.cursor_y - track.y - SCROLLER.1 / 2).clamp(0, span);
    let row = (along * last as i32 + span / 2) / span;
    Some(usize::try_from(row).expect("a row on the bar is 0 or more"))
  }
}

/// The scroll bar of a window of the Loom at `origin`, as high as the grid.
fn weave_track(origin: (i32, i32)) -> UiRect {
  let (x, y) = (origin.0 + BAR.0, origin.1 + BAR.1);
  UiRect::new(x, y, SCROLLER.0, CELL * WEAVE_ROWS as i32)
}

/// What the button of `pattern` shows: the pattern alone in the colour of
/// the dye on the field, the second and the first of `colours`.
fn sample(
  pattern: BannerPattern,
  colours: (DyeColor, DyeColor),
) -> BannerArms {
  let (mut field, dye) = colours;
  if field == dye {
    field = match dye {
      DyeColor::Gray | DyeColor::Black => DyeColor::LightGray,
      _ => DyeColor::Gray,
    };
  }
  BannerArms::plain(field).with_layer(BannerLayer { pattern, dye })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, ItemKind, PatternItem};
  use haiku_core::Rng;
  use haiku_items::ClickAction;

  use super::*;

  /// The layout of a canvas of 320 by 240 with the cursor at `cursor`.
  fn layout(cursor: (i32, i32)) -> ScreenLayout {
    ScreenLayout::new((320, 240), cursor, true, 0.0)
  }

  /// The corner of the window on that canvas.
  fn corner() -> (i32, i32) {
    let height = window_height(MenuKind::Loom);
    ((320 - WINDOW_W) / 2, (240 - height) / 2)
  }

  /// A Loom that holds `held`, each stack where a shift-click puts it.
  fn loom(held: Vec<ItemStack>) -> (Menu, PlayerInventory) {
    let mut menu = Menu::loom();
    let mut inv = PlayerInventory::new();
    let mut e = BlockEntities::new();
    for stack in held {
      *inv.slot_mut(0) = Some(stack);
      let a = ClickAction::QuickMove(SlotRef::Player(0));
      menu.click(a, &mut inv, &mut e, Content::get(), &mut Rng::new(1));
    }
    (menu, inv)
  }

  /// `kind` as a stack of one.
  fn one(kind: ItemKind) -> ItemStack {
    ItemStack::of(kind, 1, Content::get())
  }

  /// A red banner.
  fn banner() -> ItemStack {
    one(ItemKind::Block(BlockKind::Banner(DyeColor::Red)))
  }

  /// A white dye.
  fn dye() -> ItemStack {
    one(ItemKind::Dye(DyeColor::White))
  }

  /// The window of `loom` with the cursor at `cursor`.
  fn window(
    (menu, inv): &(Menu, PlayerInventory),
    cursor: (i32, i32),
  ) -> UiFrame {
    let e = BlockEntities::new();
    layout(cursor).container(menu, inv, &e, Content::get())
  }

  /// How many buttons with a pattern `frame` has.
  fn buttons(frame: &UiFrame) -> usize {
    let is = |p: &&UiPrim| matches!(p, UiPrim::PatternButton { .. });
    frame.prims.iter().filter(is).count()
  }

  #[test]
  fn r652_the_grid_shows_16_of_the_32_patterns() {
    let state = loom(vec![banner(), dye()]);
    assert_eq!(buttons(&window(&state, (0, 0))), 16);
    assert_eq!(buttons(&window(&loom(vec![banner()]), (0, 0))), 0);
    let sheet = one(ItemKind::BannerPattern(PatternItem::Globe));
    let with_sheet = loom(vec![banner(), dye(), sheet]);
    assert_eq!(buttons(&window(&with_sheet, (0, 0))), 1);
  }

  #[test]
  fn r652_a_press_finds_the_button_and_the_tooltip_its_name() {
    let state = loom(vec![banner(), dye()]);
    // The second button of the second row.
    let (x0, y0) = corner();
    let at = (x0 + 60 + 14 + 7, y0 + 13 + 14 + 7);
    let frame = window(&state, at);
    assert_eq!(frame.button_at(at.0, at.1), Some(5));
    let Some(UiPrim::Tooltip { lines, .. }) = frame.prims.last() else {
      panic!("the pattern is named");
    };
    assert_eq!(lines[0].0, BannerPattern::ALL[5].display_name());
  }

  #[test]
  fn r652_the_preview_shows_the_cloth_and_the_bar_reaches_the_last_row() {
    let mut state = loom(vec![banner(), dye()]);
    let c = Content::get();
    let last = state.0.weave().expect("a loom").last_row(c);
    assert_eq!(last, 4, "8 rows, of which 4 are seen");
    let (x0, y0) = corner();
    let foot = (x0 + 124, y0 + 13 + 55);
    assert_eq!(layout(foot).weave_bar_row(last), Some(4));
    let head = (x0 + 124, y0 + 13);
    assert_eq!(layout(head).weave_bar_row(last), Some(0));
    assert_eq!(layout(foot).weave_bar_row(0), None, "nothing to scroll");
    assert_eq!(layout((0, 0)).weave_bar_row(last), None);
    state.0.scroll_weave(4, c);
    let frame = window(&state, (0, 0));
    let scroller = frame.prims.iter().find_map(|p| match p {
      UiPrim::PatternScroller { y, enabled, .. } => Some((*y, *enabled)),
      _ => None,
    });
    // The scroller ends where the grid does.
    assert_eq!(scroller, Some((y0 + 13 + 56 - 15, true)));
    let large = frame.prims.iter().any(|p| {
      matches!(p, UiPrim::Cloth { rect, arms }
        if (rect.w, rect.h) == (20, 40) && arms.is_plain())
    });
    assert!(large, "no pattern is chosen yet");
  }

  #[test]
  fn r652_a_full_banner_is_told_of() {
    let mut arms = BannerArms::plain(DyeColor::Red);
    for pattern in &BannerPattern::ALL[..6] {
      arms = arms.with_layer(BannerLayer {
        pattern: *pattern,
        dye: DyeColor::White,
      });
    }
    let full = banner().with_arms(arms, Content::get());
    let frame = window(&loom(vec![full, dye()]), (0, 0));
    assert_eq!(buttons(&frame), 0);
    let told = |text: &str| {
      frame.prims.iter().any(
        |p| matches!(p, UiPrim::Label { text: t, .. } if t == text),
      )
    };
    assert!(FULL_LINES.iter().all(|line| told(line)));
    for line in FULL_LINES {
      assert!(text_width(line) <= 56, "{line} fits the grid");
    }
  }

  #[test]
  fn r652_a_pattern_in_the_colour_of_the_field_is_still_seen() {
    for dye in DyeColor::ALL {
      let arms = sample(BannerPattern::Cross, (dye, dye));
      assert_ne!(arms.field, dye);
      assert_eq!(arms.layers().next().map(|l| l.dye), Some(dye));
    }
  }
}
