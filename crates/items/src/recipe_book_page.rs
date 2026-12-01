//! RecipeBookPage: one page of a recipe book listing (Spec 12.4.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::BookRecipe;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Recipes to a page. APPROX: the spec pages the list (L5555) but gives
/// no page size, so 20 is chosen here.
pub(crate) const PAGE_SIZE: usize = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One page of a station's listing, with the "N/M" indicator (L5555).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeBookPage {
  /// The recipes on this page, in table order.
  pub entries: Vec<BookRecipe>,
  /// This page, counted from 0.
  pub page: usize,
  /// The page count: at least 1, so an empty list shows one page.
  pub pages: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RecipeBookPage {
  /// Page `page` of `all`, with `PAGE_SIZE` recipes to a page.
  ///
  /// # Panics
  ///
  /// When `page` is not below the page count.
  pub fn new(all: &[BookRecipe], page: usize) -> RecipeBookPage {
    let pages = all.len().div_ceil(PAGE_SIZE).max(1);
    assert!(page < pages, "page {page} is not below {pages}");
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(all.len());
    RecipeBookPage {
      entries: all[start..end].to_vec(),
      page,
      pages,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn entries(n: usize) -> Vec<BookRecipe> {
    (0..n).map(BookRecipe::Cooking).collect()
  }

  #[test]
  fn r404_pages_split_the_list_and_an_empty_list_has_one_page() {
    let empty = RecipeBookPage::new(&[], 0);
    assert_eq!((empty.page, empty.pages), (0, 1), "one empty page");
    assert!(empty.entries.is_empty(), "no entries");
    let all = entries(PAGE_SIZE * 2 + 5);
    let last = RecipeBookPage::new(&all, 2);
    assert_eq!(last.pages, 3, "pages of 20, 20, and 5");
    assert_eq!(last.entries.len(), 5, "the short last page");
    assert_eq!(last.entries[0], BookRecipe::Cooking(PAGE_SIZE * 2));
  }

  #[test]
  #[should_panic(expected = "is not below")]
  fn r404_a_page_past_the_last_panics() {
    RecipeBookPage::new(&entries(3), 1);
  }
}
