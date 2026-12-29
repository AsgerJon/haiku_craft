//! CreativeList: the items the Item Selection screen lists, filtered by
//! the search text, and the rows of them in view (12.4.2; R561).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemId, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The slots across the item area (L5546).
pub(crate) const CREATIVE_COLUMNS: usize = 9;

/// The rows of the item area in view (L5546).
pub(crate) const CREATIVE_ROWS: usize = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The catalogue of the Item Selection screen (12.4.2; R561).
///
/// It lists every registered item once, in registry order: the block
/// items in block order, then the catalog rows (APPROX: the spec gives
/// no list and no order). The Super Ender Pearl is not in it, since there
/// is one for a player and the End gives it to him (R693). A search text
/// keeps the items whose display name holds it, without regard to case, as
/// the recipe book's search does (R404; APPROX: L5548 says "filters by name"
/// only, and the tag search with a hash sign is not built). The scroll is
/// the first row in view and is kept within the rows there are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CreativeList {
  /// The items listed, in registry order.
  items: Vec<ItemId>,
  /// The first row in view, at most `max_scroll`.
  scroll: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CreativeList {
  /// The items of `c` whose display name holds `query`, scrolled to row
  /// `scroll`, or to the last scroll there is when that is less.
  pub(crate) fn new(
    c: &Content,
    query: &str,
    scroll: usize,
  ) -> CreativeList {
    let needle = query.to_lowercase();
    let items: Vec<ItemId> = c
      .items
      .all()
      .iter()
      .filter(|def| def.kind != ItemKind::SuperEnderPearl)
      .filter(|def| {
        needle.is_empty()
          || def.display_name.to_lowercase().contains(&needle)
      })
      .map(|def| c.items.id(def.kind))
      .collect();
    let mut list = CreativeList { items, scroll: 0 };
    list.scroll = scroll.min(list.max_scroll());
    list
  }

  /// The rows the list fills, the last one perhaps in part.
  pub(crate) fn rows(&self) -> usize {
    self.items.len().div_ceil(CREATIVE_COLUMNS)
  }

  /// The largest scroll: the rows that do not fit the item area.
  pub(crate) fn max_scroll(&self) -> usize {
    self.rows().saturating_sub(CREATIVE_ROWS)
  }

  /// The first row in view.
  pub(crate) fn scroll(&self) -> usize {
    self.scroll
  }

  /// The items in view, row by row: at most 45.
  pub(crate) fn shown(&self) -> &[ItemId] {
    let start = self.scroll * CREATIVE_COLUMNS;
    let end =
      (start + CREATIVE_COLUMNS * CREATIVE_ROWS).min(self.items.len());
    &self.items[start..end]
  }

  /// The item in cell `cell` of the item area, counted row by row from
  /// the top left, or `None` for a cell past the end of the list.
  pub(crate) fn item_at(&self, cell: usize) -> Option<ItemId> {
    self.shown().get(cell).copied()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r561_the_list_holds_every_registered_item_in_registry_order() {
    let c = Content::get();
    let top = CreativeList::new(c, "", 0);
    // All but the last one, the Super Ender Pearl (R693).
    let listed = c.items.len() - 1;
    assert_eq!(top.rows(), listed.div_ceil(CREATIVE_COLUMNS));
    assert_eq!(top.shown().len(), CREATIVE_COLUMNS * CREATIVE_ROWS);
    assert_eq!(top.item_at(0), Some(ItemId(0)));
    assert_eq!(top.item_at(44), Some(ItemId(44)));
    assert_eq!(top.item_at(45), None, "the sixth row is out of view");
    let end = CreativeList::new(c, "", usize::MAX);
    assert_eq!(end.scroll(), end.max_scroll(), "the scroll is clamped");
    let last = end.shown().last().copied().expect("the last row has items");
    assert_eq!(last.index(), listed - 1, "the last item is listed");
  }

  #[test]
  fn r693_the_catalogue_does_not_offer_the_super_ender_pearl() {
    let c = Content::get();
    let own = c.items.id(ItemKind::SuperEnderPearl);
    assert_eq!(own.index(), c.items.len() - 1, "the last of all");
    let found = CreativeList::new(c, "ender pearl", 0);
    let plain = c.items.id(ItemKind::EnderPearl);
    assert_eq!(found.shown(), [plain]);
  }

  #[test]
  fn r561_each_scroll_step_moves_the_view_by_one_row() {
    let c = Content::get();
    let second = CreativeList::new(c, "", 2);
    assert_eq!(second.scroll(), 2);
    assert_eq!(second.item_at(0), Some(ItemId(18)), "two rows of nine down");
    // Every item but the Super Ender Pearl is in view at some scroll.
    let mut seen = vec![false; c.items.len()];
    seen[c.items.id(ItemKind::SuperEnderPearl).index()] = true;
    for scroll in 0..=second.max_scroll() {
      for item in CreativeList::new(c, "", scroll).shown() {
        seen[item.index()] = true;
      }
    }
    assert!(seen.iter().all(|&shown| shown), "an item is never in view");
  }

  #[test]
  fn r561_the_search_matches_the_display_name_without_case() {
    let c = Content::get();
    let found = CreativeList::new(c, "DIAMOND", 0);
    assert_eq!(found, CreativeList::new(c, "diamond", 0));
    assert_eq!(found.max_scroll(), 0, "every match is in view");
    let diamond = c.items.id(ItemKind::Diamond);
    assert!(found.shown().contains(&diamond), "the Diamond is listed");
    for &item in found.shown() {
      let name = c.items.def(item).display_name.to_lowercase();
      assert!(name.contains("diamond"), "{name} does not match");
    }
    // A scroll past the short list is brought back to its top.
    assert_eq!(CreativeList::new(c, "diamond", 9).scroll(), 0);
  }

  #[test]
  fn r561_a_search_with_no_match_lists_nothing() {
    let c = Content::get();
    let none = CreativeList::new(c, "no such item zz", 7);
    assert!(none.shown().is_empty());
    assert_eq!((none.rows(), none.max_scroll(), none.scroll()), (0, 0, 0));
    assert_eq!(none.item_at(0), None);
  }
}
