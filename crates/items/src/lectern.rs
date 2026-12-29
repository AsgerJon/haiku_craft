//! Lectern: the stand of an End ship or of the house at the harbour, with
//! the book on it (the End ship design, 7.6, 14 and 17.3; R601).
//!
//! Only the session makes one, for the stands that the design names. A
//! lectern that a player or a villager sets down has none, and takes no
//! use.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{BookId, ItemStack, PlayerInventory};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Field name for a book number that no book has (R601).
const BOOK_FIELD: &str = "lectern book";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What lies on a lectern, and whether it is fixed there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lectern {
  /// The book on the stand, `None` for a bare one.
  pub book: Option<BookId>,
  /// Whether the stand keeps what it has: a fixed one gives no book and
  /// takes none.
  pub fixed: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lectern {
  /// The item that can be taken off the stand, or `None` for a bare one,
  /// a fixed one, and one whose book is no item.
  pub fn loose_book(&self) -> Option<ItemKind> {
    if self.fixed {
      return None;
    }
    self.book.and_then(BookId::item)
  }

  /// Lays the book in `hand` on a bare stand that is not fixed. Returns
  /// whether it did. Every item but the ship's book stays in the hand.
  ///
  /// APPROX (R601): the book leaves the hand in Creative too. It is laid
  /// down and not used up, and it can be taken back.
  ///
  /// # Panics
  ///
  /// When the hand holds a stack of books, which stack to one.
  pub fn lay(&mut self, hand: &mut Option<ItemStack>, c: &Content) -> bool {
    if self.fixed || self.book.is_some() {
      return false;
    }
    let held = hand.as_ref().map(|s| (s.def(c).kind, s.count));
    let Some((kind, count)) = held else {
      return false;
    };
    let Some(book) = BookId::of_item(kind) else {
      return false;
    };
    assert!(count == 1, "a book stacks to one, not {count}");
    self.book = Some(book);
    *hand = None;
    true
  }

  /// Takes the book off the stand into `inv`. Returns whether it did: it
  /// stays where it is when it cannot be taken (`loose_book`), or when the
  /// inventory has no room for it.
  pub fn give(&mut self, inv: &mut PlayerInventory, c: &Content) -> bool {
    let Some(kind) = self.loose_book() else {
      return false;
    };
    // A book stacks to one, so it goes in whole or not at all.
    if inv.insert(ItemStack::of(kind, 1, c), c).is_some() {
      return false;
    }
    self.book = None;
    true
  }

  /// The book that spills when the stand's block goes, if it could have
  /// been taken. What is fixed goes with its stand.
  pub fn into_stack(self, c: &Content) -> Option<ItemStack> {
    self.loose_book().map(|kind| ItemStack::of(kind, 1, c))
  }

  /// Writes the book as its number plus 1, 0 for none, then `fixed`.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.u8(self.book.map_or(0, |book| book.code() + 1));
    w.bool(self.fixed);
  }

  /// Reads a lectern written by `encode`.
  ///
  /// # Errors
  ///
  /// `InvalidValue` for a number that no book has, or a short record.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<Lectern, CodecError> {
    let number = r.u8()?;
    let book = match number.checked_sub(1) {
      None => None,
      Some(code) => {
        let book = BookId::from_code(code);
        Some(book.ok_or(CodecError::InvalidValue {
          what: BOOK_FIELD,
          value: u64::from(number),
        })?)
      }
    };
    let fixed = r.bool()?;
    Ok(Lectern { book, fixed })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn c() -> &'static Content {
    Content::get()
  }

  /// The ship's book as an item.
  fn ship_book() -> ItemStack {
    ItemStack::of(ItemKind::ShipBook, 1, c())
  }

  /// The bytes of `l`.
  fn bytes_of(l: &Lectern) -> Vec<u8> {
    let mut w = BinWriter::new();
    l.encode(&mut w);
    w.into_bytes()
  }

  /// The lectern that `bytes` hold.
  fn read(bytes: &[u8]) -> Result<Lectern, CodecError> {
    let mut r = BinReader::new(bytes);
    let out = Lectern::decode(&mut r)?;
    r.finish().expect("no trailing bytes");
    Ok(out)
  }

  /// The fixed stands and the bare one of the house, and the one aboard.
  fn stands() -> [Lectern; 4] {
    let stand = |book, fixed| Lectern { book, fixed };
    [
      stand(Some(BookId::HarbourLight), true),
      stand(Some(BookId::WarmWater), true),
      stand(None, false),
      stand(Some(BookId::ToSteerHer), false),
    ]
  }

  #[test]
  fn r601_a_lectern_survives_saving_at_every_state() {
    let records = stands().map(|l| bytes_of(&l));
    let expected: [Vec<u8>; 4] =
      [vec![1, 1], vec![2, 1], vec![0, 0], vec![3, 0]];
    assert_eq!(records, expected, "book + 1, fixed");
    for l in stands() {
      assert_eq!(read(&bytes_of(&l)), Ok(l));
    }
  }

  #[test]
  fn r601_a_book_number_without_a_book_is_an_error() {
    let unknown = CodecError::InvalidValue {
      what: BOOK_FIELD,
      value: 9,
    };
    assert_eq!(read(&[9, 0]), Err(unknown));
    assert!(read(&[1]).is_err(), "a short record");
  }

  #[test]
  fn r601_the_bare_stand_takes_the_ships_book_and_gives_it_back() {
    let mut stand = Lectern::default();
    let mut hand = Some(ship_book());
    assert!(stand.lay(&mut hand, c()));
    assert_eq!(hand, None, "it lies on the stand");
    assert_eq!(stand.book, Some(BookId::ToSteerHer));
    let mut second = Some(ship_book());
    assert!(!stand.lay(&mut second, c()), "the stand is full");
    assert_eq!(second, Some(ship_book()));
    let mut inv = PlayerInventory::new();
    assert!(stand.give(&mut inv, c()));
    assert_eq!(inv.slot(0), Some(&ship_book()));
    assert_eq!(stand, Lectern::default(), "bare again");
    assert!(!stand.give(&mut inv, c()), "it gives one book once");
  }

  #[test]
  fn r601_the_bare_stand_takes_no_other_item() {
    let mut stand = Lectern::default();
    for kind in [ItemKind::Book, ItemKind::EnchantedBook, ItemKind::Paper] {
      let mut hand = Some(ItemStack::of(kind, 1, c()));
      assert!(!stand.lay(&mut hand, c()), "{kind:?}");
      assert_eq!(hand, Some(ItemStack::of(kind, 1, c())), "{kind:?}");
    }
    assert!(!stand.lay(&mut None, c()), "an empty hand");
    assert_eq!(stand, Lectern::default());
  }

  #[test]
  fn r601_a_fixed_stand_gives_nothing_and_takes_nothing() {
    let mut inv = PlayerInventory::new();
    for book in [None, Some(BookId::WarmWater), Some(BookId::ToSteerHer)] {
      let fixed = Lectern { book, fixed: true };
      let mut stand = fixed;
      assert!(!stand.give(&mut inv, c()), "{book:?}");
      let mut hand = Some(ship_book());
      assert!(!stand.lay(&mut hand, c()), "{book:?}");
      assert_eq!(hand, Some(ship_book()));
      assert_eq!(stand.into_stack(c()), None);
      assert_eq!(stand, fixed, "nothing changed");
    }
    assert_eq!(inv, PlayerInventory::new());
  }

  #[test]
  fn r601_a_full_inventory_leaves_the_book_on_the_stand() {
    let mut inv = PlayerInventory::new();
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(ItemStack::of(ItemKind::Bone, 64, c()));
    }
    let full = inv.clone();
    let mut stand = Lectern {
      book: Some(BookId::ToSteerHer),
      fixed: false,
    };
    assert!(!stand.give(&mut inv, c()));
    assert_eq!(stand.book, Some(BookId::ToSteerHer), "it stays");
    assert_eq!(inv, full);
    assert_eq!(stand.into_stack(c()), Some(ship_book()), "it spills once");
  }
}
