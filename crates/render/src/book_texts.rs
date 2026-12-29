//! BookTexts: the texts of the books that can be read, built in or out of
//! the resource packs (the End ship design, 18; R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::fs;

use haiku_items::{BookId, BookText};

use crate::resource_pack_stack::ResourcePackStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of the texts in a resource pack (the End ship design, 18).
const BOOK_FOLDER: &str = "assets/haiku_craft/books";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The text of every book, for the game, which shows the pages, and what
/// was left out of the resource packs.
#[derive(Clone, Debug)]
pub struct BookTexts {
  /// The text of each book of `BookId::ALL`.
  pub texts: HashMap<BookId, BookText>,
  /// The files of the packs that were left out, each with the reason.
  pub faults: Vec<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BookTexts {
  /// The texts that the game brings itself (`crates/render/books`).
  ///
  /// # Panics
  ///
  /// When one of them does not fit its book, which
  /// `r601_the_built_in_books_fit_and_keep_their_titles` rules out.
  pub fn built_in() -> BookTexts {
    let texts = BookId::ALL.into_iter().map(|book| {
      let text = BookText::parse(built_in_file(book));
      (book, text.expect("a built-in text fits its book"))
    });
    BookTexts {
      texts: texts.collect(),
      faults: Vec::new(),
    }
  }

  /// The texts of the books with the resource packs `stack` in use. The
  /// file `assets/haiku_craft/books/<name>.txt` of a pack goes before the
  /// built-in text, and that of a higher pack before that of a lower one.
  ///
  /// Nothing in a pack stops the game: a file that cannot be read, or that
  /// does not fit its book, is left out with a fault, as if the pack did
  /// not have it.
  pub fn load(stack: &ResourcePackStack) -> BookTexts {
    let mut books = BookTexts::built_in();
    for book in BookId::ALL {
      let file = format!("{BOOK_FOLDER}/{}.txt", book.file_name());
      for layer in stack.layers() {
        let path = layer.join(&file);
        if !path.is_file() {
          continue;
        }
        let read = fs::read_to_string(&path)
          .map_err(|error| format!("it cannot be read: {error}"))
          .and_then(|text| BookText::parse(&text));
        match read {
          Ok(text) => {
            books.texts.insert(book, text);
            break;
          }
          Err(reason) => {
            books.faults.push(format!("{}: {reason}", path.display()));
          }
        }
      }
    }
    books
  }
}

/// The built-in text file of `book`.
fn built_in_file(book: BookId) -> &'static str {
  match book {
    BookId::HarbourLight => include_str!("../books/harbour_light.txt"),
    BookId::WarmWater => include_str!("../books/warm_water.txt"),
    BookId::ToSteerHer => include_str!("../books/to_steer_her.txt"),
    BookId::TheAether => include_str!("../books/the_aether.txt"),
    BookId::HarbourLog => include_str!("../books/the_log.txt"),
    BookId::HarbourLogEnd => include_str!("../books/the_log_end.txt"),
    BookId::TheTally => include_str!("../books/the_tally.txt"),
    BookId::HouseRule => include_str!("../books/the_house_rule.txt"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::PathBuf;

  /// The pages of the log while the dragon lives (R642).
  const LOG_PAGES: usize = 9;

  /// A clean pack folder named after `name` in the temp directory, with
  /// `text` as its text of the book about the bath.
  fn pack(name: &str, text: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_book_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let folder = dir.join(BOOK_FOLDER);
    fs::create_dir_all(&folder).expect("make the folder");
    fs::write(folder.join("warm_water.txt"), text).expect("write the text");
    dir
  }

  /// The texts with the packs `dirs` in use. The folders are removed.
  fn load(dirs: &[PathBuf]) -> BookTexts {
    let stack = ResourcePackStack::new(dirs.to_vec()).expect("the packs");
    let books = BookTexts::load(&stack);
    for dir in dirs {
      fs::remove_dir_all(dir).expect("remove the pack folder");
    }
    books
  }

  /// The title of the book about the bath in `books`.
  fn bath_title(books: &BookTexts) -> &str {
    books.texts[&BookId::WarmWater].title()
  }

  #[test]
  fn r601_the_built_in_books_fit_and_keep_their_titles() {
    let books = BookTexts::built_in();
    assert!(books.faults.is_empty());
    for (book, title, first, last, pages) in [
      (
        BookId::HarbourLight,
        "Harbour Light",
        "You came a long way",
        "Good morning.",
        8,
      ),
      (
        BookId::WarmWater,
        "The Warm Water",
        "This is the house of",
        "still come in for it.",
        7,
      ),
      (
        BookId::ToSteerHer,
        "To Steer Her",
        "For whoever has her",
        "pity about the third.",
        8,
      ),
      (
        BookId::TheAether,
        "The \u{C6}ther",
        "You are asleep.",
        "Go and get it.",
        12,
      ),
      (
        BookId::HarbourLog,
        "The Log",
        "Log of the harbour,",
        "I look up every night.",
        LOG_PAGES,
      ),
      (
        BookId::HarbourLogEnd,
        "The Log",
        "Log of the harbour,",
        "twelfth.",
        LOG_PAGES + 1,
      ),
      (
        BookId::TheTally,
        "The Tally",
        "First tower, third",
        "stairs.",
        5,
      ),
      (
        BookId::HouseRule,
        "The House Rule",
        "Nobody runs on the",
        "The plank.",
        2,
      ),
    ] {
      let text = &books.texts[&book];
      assert_eq!(text.title(), title);
      assert_eq!(text.pages().len(), pages, "{book:?}");
      assert_eq!(text.pages()[0][0], first);
      let end = text.pages().last().and_then(|page| page.last());
      assert_eq!(end.map(String::as_str), Some(last));
    }
  }

  #[test]
  fn r642_the_log_gets_one_page_more_when_she_is_gone() {
    let books = BookTexts::built_in();
    let before = books.texts[&BookId::HarbourLog].pages();
    let after = books.texts[&BookId::HarbourLogEnd].pages();
    assert_eq!(after[..before.len()], before[..], "all that was there");
    assert_eq!(after.len(), before.len() + 1);
    let last = after[before.len()].join(" ");
    assert!(last.contains("You came down, then"), "{last}");
    // It names no place of the harbour that is not there.
    let told = after.iter().map(|page| page.join(" "));
    let told = told.collect::<Vec<String>>().join(" ");
    assert!(told.contains("the north west corner"), "{told}");
    assert!(told.contains("the cloth is always out"), "{told}");
  }

  #[test]
  fn r642_the_house_rule_and_the_tally_say_not_the_stairs() {
    let books = BookTexts::built_in();
    for book in [BookId::HouseRule, BookId::TheTally] {
      let pages = books.texts[&book].pages();
      let last = pages.last().expect("it has pages").join(" ");
      assert!(last.contains("stairs"), "{book:?}: {last}");
    }
  }

  #[test]
  fn r616_the_book_of_the_dream_names_the_way_out_on_its_first_pages() {
    let books = BookTexts::built_in();
    let pages = books.texts[&BookId::TheAether].pages();
    let said = |page: usize| pages[page].join(" ");
    assert!(said(1).contains("step into the bath"), "{}", said(1));
    assert!(said(2).contains("the beds you have slept in"), "{}", said(2));
    assert!(said(3).contains("You wake up there"), "{}", said(3));
    // Nobody wakes in the house at the harbour any more, and its book no
    // longer says so.
    let bath = books.texts[&BookId::WarmWater].pages();
    let told: Vec<String> = bath.iter().map(|page| page.join(" ")).collect();
    let told = told.join(" ");
    assert!(!told.contains("You fell asleep"), "{told}");
    assert!(told.contains("dreams of a house in the clouds"), "{told}");
  }

  #[test]
  fn r601_a_text_of_a_pack_goes_before_the_built_in_one() {
    let high = pack("high", b"High Water\n---\nmine\n");
    let low = pack("low", b"Low Water\n---\nyours\n");
    let books = load(&[high, low]);
    assert!(books.faults.is_empty(), "{:?}", books.faults);
    assert_eq!(bath_title(&books), "High Water", "the higher pack");
    let built_in = BookTexts::built_in();
    for book in [
      BookId::HarbourLight,
      BookId::ToSteerHer,
      BookId::TheAether,
      BookId::HarbourLog,
    ] {
      assert_eq!(books.texts[&book], built_in.texts[&book], "{book:?}");
    }
  }

  #[test]
  fn r601_a_text_that_does_not_fit_is_left_out_with_its_reason() {
    let long = b"A title that is too long\n---\nmine\n";
    let books = load(&[pack("long", long)]);
    assert_eq!(bath_title(&books), "The Warm Water", "the built-in one");
    assert_eq!(books.faults.len(), 1, "{:?}", books.faults);
    let fault = &books.faults[0];
    assert!(fault.contains("warm_water.txt: its title has 24"), "{fault}");
    // The next pack has its turn, and no text that is not UTF-8 is read.
    let low = pack("next", b"Low Water\n---\nyours\n");
    let books = load(&[pack("bytes", &[0xFF, 0xFE]), low]);
    assert_eq!(bath_title(&books), "Low Water");
    assert_eq!(books.faults.len(), 1, "{:?}", books.faults);
    assert!(books.faults[0].contains("it cannot be read"));
  }
}
