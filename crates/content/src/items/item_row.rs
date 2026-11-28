//! ItemRow: one catalog row, the source of an `ItemDef`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, FoodDef, ItemKind, ItemUse, Rarity, ToolDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Default stack size (Spec 6.1.2 (L2364)).
const DEFAULT_STACK: u8 = 64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One non-block item of a catalog/items table.
///
/// A row starts from `ItemRow::BASE`, which leaves `name` and
/// `display_name` empty so `ItemRegistry::build` rejects a row that
/// forgets them. Fuel comes from catalog/recipes/fuels.rs, armour from
/// the kind, so neither is a row field.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ItemRow {
  /// The item; never `ItemKind::Block`.
  pub kind: ItemKind,
  /// Snake_case name from the display name ("iron_ingot").
  pub name: &'static str,
  /// English display name ("Iron Ingot").
  pub display_name: &'static str,
  /// Stack size (L2364-L2368).
  pub max_stack: u8,
  /// Durability, 0 for none; nonzero forces `max_stack` 1 (L2365).
  pub max_damage: u16,
  /// Tooltip rank (L2371-L2375).
  pub rarity: Rarity,
  /// Survives fire when dropped (L2381).
  pub fire_resistant: bool,
  /// The block it places (Wheat Seeds place `Crop(Wheat)`).
  pub places: Option<BlockKind>,
  /// What crafting leaves behind (L2389).
  pub craft_remainder: Option<ItemKind>,
  /// Food values; set exactly for `ItemKind::Food`.
  pub food: Option<FoodDef>,
  /// Tool values; set exactly for `ItemKind::Tool`.
  pub tool: Option<ToolDef>,
  /// The use action.
  pub use_kind: ItemUse,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemRow {
  /// A plain stackable item without use; rows override what differs.
  pub const BASE: ItemRow = ItemRow {
    kind: ItemKind::Stick,
    name: "",
    display_name: "",
    max_stack: DEFAULT_STACK,
    max_damage: 0,
    rarity: Rarity::Common,
    fire_resistant: false,
    places: None,
    craft_remainder: None,
    food: None,
    tool: None,
    use_kind: ItemUse::None,
  };

  /// Checks the row on its own.
  ///
  /// # Panics
  ///
  /// When a name is empty or not snake_case, the kind is a block
  /// item, the stack size is outside 1..=64 or above 1 with
  /// durability, or food or tool values do not match the kind.
  pub fn validate(&self) {
    let kind = self.kind;
    assert!(!self.name.is_empty(), "{kind:?}: name is not set");
    assert!(
      self
        .name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
      "{kind:?}: name {:?} is not snake_case",
      self.name
    );
    assert!(
      !self.display_name.is_empty(),
      "{kind:?}: display name is not set"
    );
    assert!(
      !matches!(kind, ItemKind::Block(_)),
      "{kind:?}: block items come from block rows"
    );
    assert!(
      (1..=DEFAULT_STACK).contains(&self.max_stack),
      "{kind:?}: stack size {} is outside 1..=64",
      self.max_stack
    );
    assert!(
      self.max_damage == 0 || self.max_stack == 1,
      "{kind:?}: an item with durability stacks to 1 [L2365]"
    );
    assert!(
      matches!(kind, ItemKind::Food(_)) == self.food.is_some(),
      "{kind:?}: food values must be set exactly for Food kinds"
    );
    match (kind, self.tool) {
      (ItemKind::Tool(k, m), Some(t)) => assert!(
        t.kind == k && t.material == m,
        "{kind:?}: tool values name {:?} {:?}",
        t.kind,
        t.material
      ),
      (ItemKind::Tool(..), None) => {
        panic!("{kind:?}: a tool needs its tool values")
      }
      (_, Some(_)) => panic!("{kind:?}: only Tool kinds have tool values"),
      (_, None) => {}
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
  #[should_panic(expected = "stacks to 1")]
  fn spec_6_1_2_durable_items_stack_to_one() {
    ItemRow {
      kind: ItemKind::Shears,
      name: "shears",
      display_name: "Shears",
      max_damage: 238,
      ..ItemRow::BASE
    }
    .validate();
  }

  #[test]
  fn a_complete_row_validates() {
    ItemRow {
      kind: ItemKind::Stick,
      name: "stick",
      display_name: "Stick",
      ..ItemRow::BASE
    }
    .validate();
  }
}
