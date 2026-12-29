//! BookText: the title and the pages of a book that can be read (the End
//! ship design, 18; R601).
//!
//! The renderer reads the texts out of its files and the resource packs
//! (`BookTexts`), and the game lays out the pages, so the type lies here,
//! below both.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The line that parts the title from the first page and each page from the
/// next (the End ship design, 18).
const PAGE_MARK: &str = "---";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The text of a book, which fits its title and its pages: it is made by
/// `parse` only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookText {
  /// The title, of 1 to `TITLE_CHARS` characters.
  title: String,
  /// The pages, one at least, each of 1 to `PAGE_LINES` lines of at most
  /// `LINE_CHARS` characters.
  pages: Vec<Vec<String>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BookText {
  /// The most characters of a title (L5635).
  pub const TITLE_CHARS: usize = 15;

  /// The most lines of a page (the End ship design, 18).
  pub const PAGE_LINES: usize = 12;

  /// The most characters of a line of a page (the End ship design, 18).
  pub const LINE_CHARS: usize = 22;

  /// The book that the text file `text` holds: the title in its first line,
  /// then the pages, each after a line `---`.
  ///
  /// # Errors
  ///
  /// The reason, when the text does not have this form, or when a title, a
  /// page or a line is longer than its room.
  pub fn parse(text: &str) -> Result<BookText, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut parts = lines.split(|line| *line == PAGE_MARK);
    let head = parts.next().expect("a split gives one part at least");
    let [title] = head else {
      return Err(format!(
        "the title is one line before the first {PAGE_MARK}, and it has {}",
        head.len()
      ));
    };
    if title.trim().is_empty() {
      return Err("its title is blank".to_string());
    }
    fits(title, BookText::TITLE_CHARS)
      .map_err(|reason| format!("its title {reason}"))?;
    let mut pages = Vec::new();
    for (page, number) in parts.zip(1..) {
      if page.is_empty() {
        return Err(format!("page {number} is empty"));
      }
      if page.len() > BookText::PAGE_LINES {
        return Err(format!(
          "page {number} has {} lines, and {} fit",
          page.len(),
          BookText::PAGE_LINES
        ));
      }
      for (line, row) in page.iter().zip(1..) {
        fits(line, BookText::LINE_CHARS).map_err(|reason| {
          format!("line {row} of page {number} {reason}")
        })?;
      }
      pages.push(page.iter().map(|line| line.to_string()).collect());
    }
    if pages.is_empty() {
      return Err("it has no page".to_string());
    }
    Ok(BookText {
      title: title.to_string(),
      pages,
    })
  }

  /// The title.
  pub fn title(&self) -> &str {
    &self.title
  }

  /// The pages in their order, one at least, each with its lines from the
  /// top down.
  pub fn pages(&self) -> &[Vec<String>] {
    &self.pages
  }
}

/// Whether `line` fits a room of `most` characters.
///
/// # Errors
///
/// The reason, when it is longer, or holds a control character, such as a
/// tab, which has no glyph.
fn fits(line: &str, most: usize) -> Result<(), String> {
  let count = line.chars().count();
  if count > most {
    return Err(format!("has {count} characters, and {most} fit"));
  }
  if line.chars().any(char::is_control) {
    return Err("holds a control character".to_string());
  }
  Ok(())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The reason for which `text` is no book.
  fn refused(text: &str) -> String {
    BookText::parse(text).expect_err("the text does not fit")
  }

  #[test]
  fn r601_a_book_is_its_title_and_its_pages() {
    let text = "A Title\n---\nfirst\n\nthird\n---\nsecond page\n";
    let book = BookText::parse(text).expect("the text fits");
    assert_eq!(book.title(), "A Title");
    let first = vec!["first".to_string(), String::new(), "third".into()];
    let second = vec!["second page".to_string()];
    assert_eq!(book.pages(), [first, second], "a blank line stays");
    // The line ends of another system, and none at the end of the file.
    let other = "A Title\r\n---\r\nfirst\r\n\r\nthird\r\n---\r\nsecond page";
    assert_eq!(BookText::parse(other), Ok(book));
  }

  #[test]
  fn r601_a_text_may_fill_its_room_and_no_more() {
    let title = "t".repeat(BookText::TITLE_CHARS);
    let line = "\u{e9}".repeat(BookText::LINE_CHARS);
    let page = vec![line.clone(); BookText::PAGE_LINES].join("\n");
    let full = BookText::parse(&format!("{title}\n---\n{page}\n"))
      .expect("characters are counted, not bytes");
    assert_eq!(full.pages()[0].len(), 12);
    let reason = refused(&format!("{title}t\n---\n{page}\n"));
    assert_eq!(reason, "its title has 16 characters, and 15 fit");
    let reason = refused(&format!("{title}\n---\n{page}\n{line}\n"));
    assert_eq!(reason, "page 1 has 13 lines, and 12 fit");
    let reason = refused(&format!("{title}\n---\na\n---\nb\n{line}c\n"));
    assert_eq!(reason, "line 2 of page 2 has 23 characters, and 22 fit");
  }

  #[test]
  fn r601_a_text_without_a_title_or_a_page_is_no_book() {
    let title = "the title is one line before the first ---, and it has";
    for (text, reason) in [
      ("", format!("{title} 0")),
      ("---\na page\n", format!("{title} 0")),
      ("A Title\na line\n---\na page\n", format!("{title} 2")),
      (" \n---\na page\n", "its title is blank".to_string()),
      ("A Title\n", "it has no page".to_string()),
      ("A Title\n---\n", "page 1 is empty".to_string()),
      ("A Title\n---\na\n---\n---\nb\n", "page 2 is empty".to_string()),
      (
        "A Title\n---\na\tb\n",
        "line 1 of page 1 holds a control character".to_string(),
      ),
    ] {
      assert_eq!(refused(text), reason, "{text:?}");
    }
  }
}
