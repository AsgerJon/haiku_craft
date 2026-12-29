//! CardSize: the three sizes in which the screen of the bath shows the
//! islands (docs/aether_design.md, 11.1; R620).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The size of the card of an island: its picture and under it the name of
/// the place and a line. Every figure is our own, in canvas units (APPROX,
/// R620).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSize {
  /// For three places on the canvas of the owner, 960 by 540.
  Large,
  /// For eight places there, and for the picked island among small ones.
  Middle,
  /// For more, and for every canvas that has no room for the others.
  Small,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CardSize {
  /// The size of `card`, which a `UiPrim::Island` names, by its width.
  ///
  /// # Panics
  ///
  /// When no size has that width.
  pub fn of_card(card: &UiRect) -> CardSize {
    [CardSize::Large, CardSize::Middle, CardSize::Small]
      .into_iter()
      .find(|size| size.width() == card.w)
      .unwrap_or_else(|| panic!("no card is {} wide", card.w))
  }

  /// The width of the card.
  pub(crate) fn width(self) -> i32 {
    match self {
      CardSize::Large => 276,
      CardSize::Middle => 210,
      CardSize::Small => 144,
    }
  }

  /// The height of the card.
  pub(crate) fn height(self) -> i32 {
    match self {
      CardSize::Large => 320,
      CardSize::Middle => 232,
      CardSize::Small => 168,
    }
  }

  /// The place of the picture on the card at `card`. A picture has 129 by
  /// 144 texels.
  pub(crate) fn picture(self, card: &UiRect) -> UiRect {
    let (left, width, height) = match self {
      CardSize::Large => (9, 258, 288),
      CardSize::Middle => (8, 194, 216),
      CardSize::Small => (7, 129, 144),
    };
    UiRect::new(card.x + left, card.y, width, height)
  }

  /// How far under the top of the card the top of the name lies.
  pub fn name_y(self) -> i32 {
    match self {
      CardSize::Large => 290,
      CardSize::Middle => 212,
      CardSize::Small => 146,
    }
  }

  /// How far under the top of the card the top of the line lies.
  pub fn line_y(self) -> i32 {
    match self {
      CardSize::Large => 308,
      CardSize::Middle => 222,
      CardSize::Small => 156,
    }
  }

  /// The scale of the name. The line has scale 1 on every card.
  pub(crate) fn words(self) -> u32 {
    match self {
      CardSize::Large => 2,
      CardSize::Middle | CardSize::Small => 1,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r620_picture_name_and_line_lie_on_their_card() {
    for (size, card, picture, name, line) in [
      (CardSize::Large, (276, 320), (109, 50, 258, 288), 290, 308),
      (CardSize::Middle, (210, 232), (108, 50, 194, 216), 212, 222),
      (CardSize::Small, (144, 168), (107, 50, 129, 144), 146, 156),
    ] {
      let at = UiRect::new(100, 50, size.width(), size.height());
      assert_eq!((at.w, at.h), card);
      assert_eq!(CardSize::of_card(&at), size);
      let (x, y, w, h) = picture;
      assert_eq!(size.picture(&at), UiRect::new(x, y, w, h));
      assert!(x + w <= at.x + at.w && y + h <= at.y + at.h, "{size:?}");
      assert_eq!((size.name_y(), size.line_y()), (name, line));
      // A letter is 8 units high, and the line is under the name.
      assert!(name + 8 * size.words() as i32 <= line, "{size:?}");
      assert!(line + 8 <= at.h, "{size:?}");
    }
  }

  #[test]
  #[should_panic(expected = "no card is 145 wide")]
  fn r620_a_card_of_another_width_is_refused() {
    CardSize::of_card(&UiRect::new(0, 0, 145, 168));
  }
}
