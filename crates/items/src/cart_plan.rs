//! CartPlan: the Cartography Table's copy of a filled map (Spec 7.2,
//! L2867; L5530; R403).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most blank maps one copy takes: "1 to 8 empty maps" (L2867).
pub const COPY_MAX_BLANKS: u8 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the table offers for a filled map and blank maps: the copies and
/// the number of blank maps the copy uses (Spec L2867; R403).
#[derive(Clone, Debug, PartialEq)]
pub struct CartPlan {
  result: ItemStack,
  blanks: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CartPlan {
  /// The filled maps the output slot offers.
  pub fn result(&self) -> &ItemStack {
    &self.result
  }

  /// The blank maps the copy uses.
  pub fn blanks(&self) -> u8 {
    self.blanks
  }
}

/// Plans the copy of a filled map for the table's two inputs (Spec
/// L2867; R403).
///
/// A single filled map and 1 to 8 blank maps give the filled map
/// repeated, 1 plus the number of blank maps (L2867). Paper, which
/// zooms the map out (L2867, inferred), gives no result: the map keeps
/// no scale in this build, so the zoom is a gap (R403).
pub fn plan_cartography(
  map: Option<&ItemStack>,
  other: Option<&ItemStack>,
  c: &Content,
) -> Option<CartPlan> {
  let map = map?;
  let other = other?;
  if map.count != 1 || map.def(c).kind != ItemKind::FilledMap {
    return None;
  }
  let blank = other.def(c).kind == ItemKind::EmptyMap;
  if !blank || other.count > COPY_MAX_BLANKS {
    return None;
  }
  let result = ItemStack::of(ItemKind::FilledMap, 1 + other.count, c);
  Some(CartPlan {
    result,
    blanks: other.count,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn r403_the_cartography_table_copies_a_filled_map() {
    let c = content();
    let map = ItemStack::of(ItemKind::FilledMap, 1, c);
    let blanks = ItemStack::of(ItemKind::EmptyMap, 2, c);
    let plan = plan_cartography(Some(&map), Some(&blanks), c)
      .expect("a copy is offered");
    assert_eq!(plan.result().item, map.item, "the copy is a filled map");
    assert_eq!(plan.result().count, 3, "1 plus 2 blanks (L2867)");
    assert_eq!(plan.blanks(), 2);
  }

  #[test]
  fn r403_a_copy_takes_one_to_eight_blank_maps_and_no_paper() {
    let c = content();
    let map = ItemStack::of(ItemKind::FilledMap, 1, c);
    let nine = ItemStack::of(ItemKind::EmptyMap, 9, c);
    assert!(plan_cartography(Some(&map), Some(&nine), c).is_none());
    let eight = ItemStack::of(ItemKind::EmptyMap, 8, c);
    assert!(plan_cartography(Some(&map), Some(&eight), c).is_some());
    let paper = ItemStack::of(ItemKind::Paper, 1, c);
    assert!(plan_cartography(Some(&map), Some(&paper), c).is_none());
    assert!(plan_cartography(None, Some(&eight), c).is_none());
  }
}
