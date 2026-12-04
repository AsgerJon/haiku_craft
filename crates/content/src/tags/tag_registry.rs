//! TagRegistry: block and item tag membership (Spec 4.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use crate::tags::block_tag_row::BlockTagRow;
use crate::tags::item_tag_row::ItemTagRow;
use crate::{
  BlockId, BlockRegistry, BlockTag, HarvestTier, ItemId, ItemRegistry,
  ItemTag, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Tag members, sorted by id (architecture 3.2).
#[derive(Clone, Debug, PartialEq)]
pub struct TagRegistry {
  blocks: HashMap<BlockTag, Vec<BlockId>>,
  items: HashMap<ItemTag, Vec<ItemId>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TagRegistry {
  /// Derives the derived block tags and adds the table rows.
  ///
  /// # Panics
  ///
  /// When a row names a derived tag or an unregistered member, or a
  /// member appears twice in one tag.
  pub(crate) fn build(
    blocks: &BlockRegistry,
    items: &ItemRegistry,
    block_tables: &[&[BlockTagRow]],
    item_tables: &[&[ItemTagRow]],
  ) -> TagRegistry {
    let mut reg = TagRegistry {
      blocks: BlockTag::ALL.iter().map(|&t| (t, Vec::new())).collect(),
      items: ItemTag::ALL.iter().map(|&t| (t, Vec::new())).collect(),
    };
    for (i, def) in blocks.defs().iter().enumerate() {
      let id = BlockId(i as u16);
      let flags = blocks.info(def.default_state).flags;
      let mut derived = Vec::new();
      match def.mineable {
        Some(ToolKind::Pickaxe) => derived.push(BlockTag::MineablePickaxe),
        Some(ToolKind::Axe) => derived.push(BlockTag::MineableAxe),
        Some(ToolKind::Shovel) => derived.push(BlockTag::MineableShovel),
        Some(ToolKind::Hoe) => derived.push(BlockTag::MineableHoe),
        Some(ToolKind::Sword) | None => {}
      }
      match def.harvest_tier {
        HarvestTier::Stone => derived.push(BlockTag::NeedsStoneTool),
        HarvestTier::Iron => derived.push(BlockTag::NeedsIronTool),
        HarvestTier::Diamond => derived.push(BlockTag::NeedsDiamondTool),
        HarvestTier::None | HarvestTier::Never => {}
      }
      if flags.contains(StateFlags::REPLACEABLE) {
        derived.push(BlockTag::Replaceable);
      }
      if flags.contains(StateFlags::CLIMBABLE) {
        derived.push(BlockTag::Climbable);
      }
      for tag in derived {
        reg.add_block(tag, id, def.name);
      }
    }
    for row in block_tables.iter().flat_map(|t| t.iter()) {
      assert!(
        !row.tag.is_derived(),
        "{:?} is derived from block rows; no tag row may list it",
        row.tag
      );
      for &kind in row.members {
        let id = blocks.id(kind);
        reg.add_block(row.tag, id, blocks.def(id).name);
      }
    }
    for row in item_tables.iter().flat_map(|t| t.iter()) {
      for &kind in row.members {
        let id = items.id(kind);
        let list = reg.items.get_mut(&row.tag).expect("every tag is listed");
        assert!(
          !list.contains(&id),
          "{} appears twice in {:?}",
          items.def(id).name,
          row.tag
        );
        list.push(id);
      }
    }
    for list in reg.blocks.values_mut() {
      list.sort_by_key(|b| b.0);
    }
    for list in reg.items.values_mut() {
      list.sort_by_key(|i| i.0);
    }
    reg
  }

  /// Adds one block member.
  fn add_block(&mut self, tag: BlockTag, id: BlockId, name: &str) {
    let list = self.blocks.get_mut(&tag).expect("every tag is listed");
    assert!(!list.contains(&id), "{name} appears twice in {tag:?}");
    list.push(id);
  }

  /// Whether block `b` is in tag `t`.
  pub fn block_has(&self, t: BlockTag, b: BlockId) -> bool {
    self.blocks(t).binary_search_by_key(&b.0, |x| x.0).is_ok()
  }

  /// Whether item `i` is in tag `t`.
  pub fn item_has(&self, t: ItemTag, i: ItemId) -> bool {
    self.items(t).binary_search_by_key(&i.0, |x| x.0).is_ok()
  }

  /// The members of block tag `t`, ascending by id.
  ///
  /// # Panics
  ///
  /// Never after `build`, which gives every `BlockTag` a list.
  pub fn blocks(&self, t: BlockTag) -> &[BlockId] {
    self
      .blocks
      .get(&t)
      .expect("build gives every BlockTag in BlockTag::ALL a list")
  }

  /// The members of item tag `t`, ascending by id.
  ///
  /// # Panics
  ///
  /// Never after `build`, which gives every `ItemTag` a list.
  pub fn items(&self, t: ItemTag) -> &[ItemId] {
    self
      .items
      .get(&t)
      .expect("build gives every ItemTag in ItemTag::ALL a list")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
