//! BookId: the three books of the End ship and of the house at the harbour
//! (the End ship design, 7.6 and 18; R601), that of the dream (R616), and
//! those of the harbour town and of the towers (the dragon design, 9.2;
//! R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A book that can be read. The numbers are written to disk (`Lectern`),
/// so the list is append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BookId {
  /// Harbour Light, the poem on the first lectern of the house.
  HarbourLight = 0,
  /// The Warm Water, on the second lectern of the house.
  WarmWater = 1,
  /// To Steer Her, from the master's cabin of an End ship.
  ToSteerHer = 2,
  /// The Aether, on the second lectern of the house in the dream (APPROX,
  /// R616).
  TheAether = 3,
  /// The Log, in the lookout of the harbour office while the dragon lives
  /// (this and all that follow APPROX, R642).
  HarbourLog = 4,
  /// The Log with its last page, once she is gone.
  HarbourLogEnd = 5,
  /// The Tally, in the first of the four towers.
  TheTally = 6,
  /// The House Rule, in the two towers next to the arrival.
  HouseRule = 7,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BookId {
  /// Every book, in the order of the numbers on disk.
  pub const ALL: [BookId; 8] = [
    BookId::HarbourLight,
    BookId::WarmWater,
    BookId::ToSteerHer,
    BookId::TheAether,
    BookId::HarbourLog,
    BookId::HarbourLogEnd,
    BookId::TheTally,
    BookId::HouseRule,
  ];

  /// The name of its text file, without the ending (design 18).
  pub fn file_name(self) -> &'static str {
    match self {
      BookId::HarbourLight => "harbour_light",
      BookId::WarmWater => "warm_water",
      BookId::ToSteerHer => "to_steer_her",
      BookId::TheAether => "the_aether",
      BookId::HarbourLog => "the_log",
      BookId::HarbourLogEnd => "the_log_end",
      BookId::TheTally => "the_tally",
      BookId::HouseRule => "the_house_rule",
    }
  }

  /// The item of this book, or `None` for a book that belongs to its
  /// lectern and is only read there (design 18).
  pub fn item(self) -> Option<ItemKind> {
    match self {
      BookId::ToSteerHer => Some(ItemKind::ShipBook),
      BookId::HarbourLight
      | BookId::WarmWater
      | BookId::TheAether
      | BookId::HarbourLog
      | BookId::HarbourLogEnd
      | BookId::TheTally
      | BookId::HouseRule => None,
    }
  }

  /// The book that an item of `kind` is, or `None` for any other item.
  pub fn of_item(kind: ItemKind) -> Option<BookId> {
    BookId::ALL.into_iter().find(|book| book.item() == Some(kind))
  }

  /// The number of this book on disk.
  pub(crate) fn code(self) -> u8 {
    self as u8
  }

  /// The book with the number `code`, or `None` when no book has it.
  pub(crate) fn from_code(code: u8) -> Option<BookId> {
    BookId::ALL.into_iter().find(|book| book.code() == code)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r601_the_numbers_of_the_books_on_disk_stay() {
    let codes = BookId::ALL.map(BookId::code);
    assert_eq!(codes, [0, 1, 2, 3, 4, 5, 6, 7], "append-only");
    for book in BookId::ALL {
      assert_eq!(BookId::from_code(book.code()), Some(book));
    }
    assert_eq!(BookId::from_code(8), None);
  }

  #[test]
  fn r616_the_book_of_the_dream_has_the_number_3_and_is_no_item() {
    let book = BookId::TheAether;
    assert_eq!(book.code(), 3);
    assert_eq!(BookId::from_code(3), Some(book), "it is in the list");
    assert_eq!(book.item(), None, "it belongs to its lectern");
    assert_eq!(book.file_name(), "the_aether");
  }

  #[test]
  fn r601_only_the_ships_book_is_an_item() {
    for book in BookId::ALL {
      let ship = book == BookId::ToSteerHer;
      let item = ship.then_some(ItemKind::ShipBook);
      assert_eq!(book.item(), item, "{book:?}");
    }
    let ship = BookId::of_item(ItemKind::ShipBook);
    assert_eq!(ship, Some(BookId::ToSteerHer));
    assert_eq!(BookId::of_item(ItemKind::Book), None, "a plain book");
  }

  #[test]
  fn r642_the_new_books_belong_to_their_lecterns() {
    for (book, code, file) in [
      (BookId::HarbourLog, 4, "the_log"),
      (BookId::HarbourLogEnd, 5, "the_log_end"),
      (BookId::TheTally, 6, "the_tally"),
      (BookId::HouseRule, 7, "the_house_rule"),
    ] {
      assert_eq!(BookId::from_code(code), Some(book));
      assert_eq!(book.file_name(), file);
      assert_eq!(book.item(), None, "{book:?} is read where it lies");
    }
  }
}
