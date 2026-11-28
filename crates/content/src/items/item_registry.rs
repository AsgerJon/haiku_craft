//! ItemRegistry: every item, block items first.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};

use crate::items::item_row::ItemRow;
use crate::{
  BlockId, BlockRegistry, ItemDef, ItemId, ItemKind, ItemUse, Rarity,
  UnknownItemName,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The item catalog (architecture 3.2).
///
/// Ids run over block items in block order, then the catalog/items
/// rows in table order.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemRegistry {
  defs: Vec<ItemDef>,
  by_kind: HashMap<ItemKind, ItemId>,
  by_name: HashMap<&'static str, ItemId>,
  block_items: Vec<Option<ItemId>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemRegistry {
  /// Registers one item per block with an `item_stack`, then `tables`.
  ///
  /// # Panics
  ///
  /// When a row fails `ItemRow::validate`, names a kind outside
  /// `ItemKind::all_without_blocks`, repeats a kind or a name, or places
  /// a block that has no row.
  pub(crate) fn build(
    blocks: &BlockRegistry,
    tables: &[&[ItemRow]],
  ) -> ItemRegistry {
    let mut reg = ItemRegistry {
      defs: Vec::new(),
      by_kind: HashMap::new(),
      by_name: HashMap::new(),
      block_items: vec![None; blocks.len()],
    };
    for (i, def) in blocks.defs().iter().enumerate() {
      let Some(stack) = def.item_stack else {
        continue;
      };
      let id = reg.push(ItemDef {
        kind: ItemKind::Block(def.kind),
        name: def.name,
        display_name: def.display_name,
        max_stack: stack,
        max_damage: 0,
        rarity: Rarity::Common,
        fire_resistant: false,
        places: Some(def.kind),
        fuel_ticks: 0,
        craft_remainder: None,
        food: None,
        tool: None,
        armor: None,
        use_kind: ItemUse::Place,
      });
      reg.block_items[i] = Some(id);
    }
    let valid: HashSet<ItemKind> =
      ItemKind::all_without_blocks().into_iter().collect();
    for table in tables {
      for row in table.iter() {
        row.validate();
        assert!(
          valid.contains(&row.kind),
          "{:?} is not a v1 item (ItemKind::all_without_blocks)",
          row.kind
        );
        if let Some(b) = row.places {
          assert!(
            blocks.try_id(b).is_some(),
            "{:?} places {b:?}, which has no block row",
            row.kind
          );
        }
        let armor = match row.kind {
          ItemKind::Armor(piece, material) => Some((piece, material)),
          _ => None,
        };
        reg.push(ItemDef {
          kind: row.kind,
          name: row.name,
          display_name: row.display_name,
          max_stack: row.max_stack,
          max_damage: row.max_damage,
          rarity: row.rarity,
          fire_resistant: row.fire_resistant,
          places: row.places,
          fuel_ticks: 0,
          craft_remainder: row.craft_remainder,
          food: row.food.clone(),
          tool: row.tool,
          armor,
          use_kind: row.use_kind,
        });
      }
    }
    reg
  }

  /// Adds one definition and returns its id.
  fn push(&mut self, def: ItemDef) -> ItemId {
    let id = ItemId(
      u16::try_from(self.defs.len()).expect("fewer than 65,536 items"),
    );
    assert!(
      self.by_kind.insert(def.kind, id).is_none(),
      "{:?} is registered twice",
      def.kind
    );
    assert!(
      self.by_name.insert(def.name, id).is_none(),
      "{:?}: name {} is taken",
      def.kind,
      def.name
    );
    self.defs.push(def);
    id
  }

  /// Sets the furnace burn time of `item` (Spec 7.4.2).
  ///
  /// # Panics
  ///
  /// When `ticks` is 0 or the item already has a burn time.
  pub(crate) fn set_fuel(&mut self, item: ItemId, ticks: u32) {
    assert!(ticks > 0, "{item:?}: a fuel burns for at least one tick");
    let def = &mut self.defs[item.index()];
    assert!(
      def.fuel_ticks == 0,
      "{}: two fuel rows name this item",
      def.name
    );
    def.fuel_ticks = ticks;
  }

  /// The number of items.
  pub fn len(&self) -> usize {
    self.defs.len()
  }

  /// Whether no item is registered.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Every definition; the index is the `ItemId`.
  pub fn all(&self) -> &[ItemDef] {
    &self.defs
  }

  /// The definition of item `id`.
  ///
  /// # Panics
  ///
  /// When `id` is not a registered item.
  pub fn def(&self, id: ItemId) -> &ItemDef {
    self
      .defs
      .get(id.index())
      .unwrap_or_else(|| panic!("{id:?} is not a registered item"))
  }

  /// The id of `kind`.
  ///
  /// # Panics
  ///
  /// When `kind` has no row.
  pub fn id(&self, kind: ItemKind) -> ItemId {
    match self.try_id(kind) {
      Some(id) => id,
      None => panic!("{kind:?} is not registered"),
    }
  }

  /// The id of `kind`, or `None`.
  pub fn try_id(&self, kind: ItemKind) -> Option<ItemId> {
    self.by_kind.get(&kind).copied()
  }

  /// The item named `n` ("iron_ingot").
  ///
  /// # Errors
  ///
  /// An `UnknownItemName` carrying `n` when no item has that name; the
  /// text comes from outside the code, so it may be wrong (C6).
  pub fn by_name(&self, n: &str) -> Result<ItemId, UnknownItemName> {
    match self.by_name.get(n) {
      Some(&id) => Ok(id),
      None => Err(UnknownItemName {
        name: n.to_string(),
      }),
    }
  }

  /// The item form of `block`, or `None` for blocks without one.
  ///
  /// # Panics
  ///
  /// When `block` is not a registered block.
  pub fn block_item(&self, block: BlockId) -> Option<ItemId> {
    self.block_items[block.index()]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{BlockKind, Content, RockKind};

  #[test]
  fn by_name_returns_the_id_or_the_rejected_text() {
    let items = &Content::get().items;
    assert_eq!(
      items.by_name("iron_ingot"),
      Ok(items.id(ItemKind::IronIngot))
    );
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    assert_eq!(items.by_name("stone"), Ok(items.id(stone)));
    assert_eq!(
      items.by_name("Iron Ingot"),
      Err(UnknownItemName {
        name: "Iron Ingot".to_string(),
      })
    );
  }
}
