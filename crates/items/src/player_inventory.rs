//! PlayerInventory: the 41 player slots.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::{
  ArmorPiece, Content, ContentCodec, DecodeContext, Enchantment, ItemId,
};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{EquipmentSlot, Hand, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hotbar slots, below the main grid (Spec 12.4 (L5516)).
const HOTBAR_SLOTS: usize = 9;

/// Main inventory slots, three rows of nine (L5516).
const MAIN_SLOTS: usize = 27;

/// Armor slots, head to feet (L5518, Spec 6.5.1).
const ARMOR_SLOTS: usize = 4;

/// Every slot: hotbar, main, armor, and the off-hand (L5518).
const SLOT_COUNT: usize = HOTBAR_SLOTS + MAIN_SLOTS + ARMOR_SLOTS + 1;

/// Field name for a selected slot outside the hotbar (crate README,
/// Disk layout; decision R83).
const SELECTED_FIELD: &str = "selected hotbar slot";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The player's slots: hotbar, main, armor, off-hand (Spec 12.4).
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerInventory {
  /// The selected hotbar slot, 0 to 8: the main hand.
  pub selected: u8,
  slots: [Option<ItemStack>; SLOT_COUNT],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlayerInventory {
  /// Hotbar slots 0 to 8 (architecture section 3.5).
  pub const HOTBAR: Range<usize> = 0..HOTBAR_SLOTS;
  /// Main slots 9 to 35 (architecture section 3.5).
  pub const MAIN: Range<usize> = HOTBAR_SLOTS..HOTBAR_SLOTS + MAIN_SLOTS;
  /// Armor slots 36 to 39: head, chest, legs, feet (architecture
  /// section 3.5).
  pub const ARMOR: Range<usize> =
    HOTBAR_SLOTS + MAIN_SLOTS..HOTBAR_SLOTS + MAIN_SLOTS + ARMOR_SLOTS;
  /// The off-hand slot, 40 (architecture section 3.5).
  pub const OFFHAND: usize = SLOT_COUNT - 1;

  /// An empty inventory with hotbar slot 0 selected.
  pub fn new() -> PlayerInventory {
    PlayerInventory {
      selected: 0,
      slots: std::array::from_fn(|_| None),
    }
  }

  /// The stack in slot `i`.
  ///
  /// # Panics
  ///
  /// When `i` is 41 or more.
  pub fn slot(&self, i: usize) -> Option<&ItemStack> {
    self.cell(i).as_ref()
  }

  /// Slot `i` for writing.
  ///
  /// # Panics
  ///
  /// When `i` is 41 or more.
  pub fn slot_mut(&mut self, i: usize) -> &mut Option<ItemStack> {
    assert!(i < SLOT_COUNT, "player slot {i} is not below {SLOT_COUNT}");
    &mut self.slots[i]
  }

  /// The stack in hand `h`.
  ///
  /// # Panics
  ///
  /// When `selected` is not a hotbar slot.
  pub fn hand(&self, h: Hand) -> Option<&ItemStack> {
    self.slot(self.hand_index(h))
  }

  /// Hand `h` for writing.
  ///
  /// # Panics
  ///
  /// When `selected` is not a hotbar slot.
  pub fn hand_mut(&mut self, h: Hand) -> &mut Option<ItemStack> {
    let i = self.hand_index(h);
    self.slot_mut(i)
  }

  /// The slot that armour of `piece` is worn in (R558).
  pub fn worn_mut(&mut self, piece: ArmorPiece) -> &mut Option<ItemStack> {
    self.slot_mut(armor_slot(piece))
  }

  /// Whether what is worn as `piece` is under the Curse of Binding, so that
  /// it cannot be taken off (L4829; R558).
  pub fn is_bound(&self, piece: ArmorPiece) -> bool {
    self
      .slot(armor_slot(piece))
      .is_some_and(|s| s.level_of(Enchantment::CurseOfBinding) > 0)
  }

  /// The stack in equipment slot `s` (Spec 6.5.1).
  ///
  /// # Panics
  ///
  /// When `selected` is not a hotbar slot.
  pub fn equipment(&self, s: EquipmentSlot) -> Option<&ItemStack> {
    match s {
      EquipmentSlot::Mainhand => self.hand(Hand::Main),
      EquipmentSlot::Offhand => self.hand(Hand::Off),
      EquipmentSlot::Head => self.slot(armor_slot(ArmorPiece::Helmet)),
      EquipmentSlot::Chest => self.slot(armor_slot(ArmorPiece::Chestplate)),
      EquipmentSlot::Legs => self.slot(armor_slot(ArmorPiece::Leggings)),
      EquipmentSlot::Feet => self.slot(armor_slot(ArmorPiece::Boots)),
    }
  }

  /// Adds `stack`, returning what did not fit.
  ///
  /// Merges first into matching stacks with room (the selected slot,
  /// then the off-hand, then slots 0 to 35), then fills the first
  /// empty slot of 0 to 35, hotbar first. Armor slots never fill.
  ///
  /// # Panics
  ///
  /// When the item is not registered, or `selected` is not a hotbar
  /// slot.
  pub fn insert(
    &mut self,
    stack: ItemStack,
    c: &Content,
  ) -> Option<ItemStack> {
    let max = stack.max_stack(c);
    let mut rest = stack;
    let first = self.hand_index(Hand::Main);
    let order = [first, PlayerInventory::OFFHAND]
      .into_iter()
      .chain(storage().filter(|&i| i != first));
    for i in order {
      if let Some(held) = &mut self.slots[i] {
        if held.stacks_with(&rest) && held.count < max {
          let moved = (max - held.count).min(rest.count);
          held.count += moved;
          rest.count -= moved;
          if rest.count == 0 {
            return None;
          }
        }
      }
    }
    for i in storage() {
      if self.slots[i].is_none() {
        self.slots[i] = Some(rest);
        return None;
      }
    }
    Some(rest)
  }

  /// How many of `item` the inventory holds, over all 41 slots.
  pub fn count(&self, item: ItemId) -> u32 {
    self
      .slots
      .iter()
      .flatten()
      .filter(|s| s.item == item)
      .map(|s| u32::from(s.count))
      .sum()
  }

  /// The lowest slot index holding `item`.
  pub fn find(&self, item: ItemId) -> Option<usize> {
    self
      .slots
      .iter()
      .position(|s| s.as_ref().is_some_and(|s| s.item == item))
  }

  /// Brings `item` into the selected hotbar slot for a pick (R217). A
  /// hotbar slot holding it is selected. Otherwise a main slot holding it
  /// swaps with the selected slot. Returns false, and changes nothing,
  /// when neither holds it.
  pub fn select_item(&mut self, item: ItemId) -> bool {
    let holds = |inv: &PlayerInventory, i: usize| {
      inv.slot(i).is_some_and(|s| s.item == item)
    };
    if let Some(i) = Self::HOTBAR.clone().find(|&i| holds(self, i)) {
      self.selected = u8::try_from(i).expect("a hotbar index fits in u8");
      return true;
    }
    match Self::MAIN.clone().find(|&i| holds(self, i)) {
      Some(main) => {
        self.slots.swap(usize::from(self.selected), main);
        true
      }
      None => false,
    }
  }

  /// Removes up to `max` items, of `item` or of any item when `None`,
  /// in slot order; returns how many were removed (Spec 9.13 clear).
  ///
  /// # Panics
  ///
  /// Never. The loop stops once `max` items are gone, so `max - removed`
  /// cannot underflow. Each amount taken is at most the stack's count,
  /// so it fits in a `u8` and the count cannot underflow either.
  pub fn remove(&mut self, item: Option<ItemId>, max: u32) -> u32 {
    let mut removed = 0_u32;
    for cell in self.slots.iter_mut() {
      if removed == max {
        break;
      }
      let Some(stack) = cell else {
        continue;
      };
      if item.is_some_and(|id| id != stack.item) {
        continue;
      }
      let take = u32::from(stack.count).min(max - removed);
      removed += take;
      let take = u8::try_from(take).expect("take is at most the count");
      if take == stack.count {
        *cell = None;
      } else {
        stack.count -= take;
      }
    }
    removed
  }

  /// Empties every slot, returning the stacks in slot order.
  pub fn take_all(&mut self) -> Vec<ItemStack> {
    self.slots.iter_mut().filter_map(Option::take).collect()
  }

  /// Destroys every issued stack in every slot: hotbar, main, armor and
  /// off-hand, and the issued stacks inside carried shulker boxes.
  /// Returns how many were destroyed (design 10.4; R535).
  pub fn destroy_issued(&mut self) -> u32 {
    self.slots.iter_mut().map(ItemStack::strike_issued).sum()
  }

  /// The slot index of hand `h`.
  fn hand_index(&self, h: Hand) -> usize {
    match h {
      Hand::Main => {
        let i = usize::from(self.selected);
        assert!(
          PlayerInventory::HOTBAR.contains(&i),
          "selected slot {i} is not a hotbar slot"
        );
        i
      }
      Hand::Off => PlayerInventory::OFFHAND,
    }
  }

  /// Slot `i`, checked.
  fn cell(&self, i: usize) -> &Option<ItemStack> {
    assert!(i < SLOT_COUNT, "player slot {i} is not below {SLOT_COUNT}");
    &self.slots[i]
  }
}

impl Default for PlayerInventory {
  fn default() -> PlayerInventory {
    PlayerInventory::new()
  }
}

impl ContentCodec for PlayerInventory {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    w.u8(self.selected);
    for slot in &self.slots {
      ItemStack::encode_slot(slot, w, content);
    }
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<PlayerInventory, CodecError> {
    let selected = r.u8()?;
    if !PlayerInventory::HOTBAR.contains(&usize::from(selected)) {
      return Err(CodecError::InvalidValue {
        what: SELECTED_FIELD,
        value: u64::from(selected),
      });
    }
    let mut inv = PlayerInventory::new();
    inv.selected = selected;
    for slot in inv.slots.iter_mut() {
      *slot = ItemStack::decode_slot(r, ctx)?;
    }
    Ok(inv)
  }
}

/// The inventory slot armor piece `p` is worn in (head to feet).
pub(crate) fn armor_slot(p: ArmorPiece) -> usize {
  PlayerInventory::ARMOR.start + p.index()
}

/// Hotbar and main slots, 0 to 35, in index order.
fn storage() -> Range<usize> {
  PlayerInventory::HOTBAR.start..PlayerInventory::MAIN.end
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    ArmorMaterial, BlockKind, ItemKind, RockKind, ToolKind, ToolMaterial,
  };

  fn content() -> &'static Content {
    Content::get()
  }

  fn stack(kind: ItemKind, n: u8) -> ItemStack {
    ItemStack::of(kind, n, content())
  }

  fn id(kind: ItemKind) -> ItemId {
    content().items.id(kind)
  }

  #[test]
  fn r217_a_pick_selects_the_hotbar_slot_holding_the_item() {
    let mut inv = PlayerInventory::new();
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    *inv.slot_mut(4) = Some(stack(stone, 3));
    assert!(inv.select_item(id(stone)));
    assert_eq!(inv.selected, 4);
  }

  #[test]
  fn r217_a_pick_swaps_a_main_slot_item_into_the_selected_slot() {
    let mut inv = PlayerInventory::new();
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let hoe = ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood);
    *inv.hand_mut(Hand::Main) = Some(stack(hoe, 1));
    *inv.slot_mut(20) = Some(stack(stone, 9));
    assert!(inv.select_item(id(stone)));
    let held = inv.hand(Hand::Main).map(|s| s.item);
    assert_eq!(held, Some(id(stone)));
    let moved = inv.slot(20).map(|s| s.item);
    assert_eq!(moved, Some(id(hoe)));
  }

  #[test]
  fn r217_a_pick_of_an_absent_item_changes_nothing() {
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(2) = Some(stack(ItemKind::Block(BlockKind::Dirt), 5));
    let before = inv.clone();
    let stone = id(ItemKind::Block(BlockKind::Rock(RockKind::Stone)));
    assert!(!inv.select_item(stone));
    assert_eq!(inv, before);
  }

  #[test]
  fn spec_12_4_inventory_has_41_slots_in_four_groups() {
    assert_eq!(PlayerInventory::HOTBAR, 0..9);
    assert_eq!(PlayerInventory::MAIN, 9..36);
    assert_eq!(PlayerInventory::ARMOR, 36..40);
    assert_eq!(PlayerInventory::OFFHAND, 40);
    let inv = PlayerInventory::new();
    assert!(inv.slot(40).is_none());
    assert_eq!(inv, PlayerInventory::default());
  }

  #[test]
  #[should_panic(expected = "player slot 41 is not below 41")]
  fn slot_41_does_not_exist() {
    PlayerInventory::new().slot(41);
  }

  #[test]
  fn spec_6_5_1_armor_slots_run_head_to_feet() {
    assert_eq!(armor_slot(ArmorPiece::Helmet), 36);
    assert_eq!(armor_slot(ArmorPiece::Chestplate), 37);
    assert_eq!(armor_slot(ArmorPiece::Leggings), 38);
    assert_eq!(armor_slot(ArmorPiece::Boots), 39);
    let mut inv = PlayerInventory::new();
    let boots =
      stack(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 1);
    *inv.slot_mut(39) = Some(boots.clone());
    assert_eq!(inv.equipment(EquipmentSlot::Feet), Some(&boots));
    assert_eq!(inv.equipment(EquipmentSlot::Head), None);
  }

  #[test]
  fn hands_follow_the_selected_slot_and_the_offhand() {
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(4) = Some(stack(ItemKind::Stick, 2));
    *inv.hand_mut(Hand::Off) = Some(stack(ItemKind::Flint, 3));
    assert_eq!(inv.hand(Hand::Main), None);
    inv.selected = 4;
    assert_eq!(inv.hand(Hand::Main).map(|s| s.count), Some(2));
    assert_eq!(inv.slot(40).map(|s| s.count), Some(3));
    assert_eq!(
      inv.equipment(EquipmentSlot::Mainhand).map(|s| s.count),
      Some(2)
    );
    assert_eq!(
      inv.equipment(EquipmentSlot::Offhand).map(|s| s.count),
      Some(3)
    );
  }

  #[test]
  #[should_panic(expected = "selected slot 9 is not a hotbar slot")]
  fn hand_rejects_a_selected_slot_outside_the_hotbar() {
    let mut inv = PlayerInventory::new();
    inv.selected = 9;
    inv.hand(Hand::Main);
  }

  #[test]
  fn insert_merges_before_filling_empty_slots() {
    let c = content();
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(20) = Some(stack(ItemKind::Stick, 60));
    assert_eq!(inv.insert(stack(ItemKind::Stick, 10), c), None);
    assert_eq!(inv.slot(20).map(|s| s.count), Some(64));
    assert_eq!(inv.slot(0).map(|s| s.count), Some(6));
  }

  #[test]
  fn insert_prefers_the_selected_slot_then_the_offhand() {
    let c = content();
    let mut inv = PlayerInventory::new();
    inv.selected = 3;
    *inv.slot_mut(1) = Some(stack(ItemKind::Stick, 1));
    *inv.slot_mut(3) = Some(stack(ItemKind::Stick, 1));
    *inv.slot_mut(40) = Some(stack(ItemKind::Stick, 1));
    assert_eq!(inv.insert(stack(ItemKind::Stick, 63), c), None);
    assert_eq!(inv.slot(3).map(|s| s.count), Some(64));
    assert_eq!(inv.insert(stack(ItemKind::Stick, 63), c), None);
    assert_eq!(inv.slot(40).map(|s| s.count), Some(64));
    assert_eq!(inv.slot(1).map(|s| s.count), Some(1));
  }

  #[test]
  fn insert_fills_the_hotbar_first_and_never_armor() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let helmet = stack(
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
      1,
    );
    assert_eq!(inv.insert(helmet.clone(), c), None);
    assert_eq!(inv.slot(0), Some(&helmet));
    assert!(inv.slot(36).is_none());
  }

  #[test]
  fn insert_returns_the_leftover_when_full() {
    let c = content();
    let mut inv = PlayerInventory::new();
    for i in storage() {
      *inv.slot_mut(i) = Some(stack(ItemKind::Flint, 64));
    }
    *inv.slot_mut(7) = Some(stack(ItemKind::Stick, 60));
    let left = inv.insert(stack(ItemKind::Stick, 10), c);
    assert_eq!(left.map(|s| s.count), Some(6));
    assert_eq!(inv.slot(7).map(|s| s.count), Some(64));
  }

  #[test]
  fn insert_keeps_damaged_tools_apart() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let kind = ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron);
    let mut worn = stack(kind, 1);
    worn.damage = 3;
    assert_eq!(inv.insert(worn.clone(), c), None);
    assert_eq!(inv.insert(stack(kind, 1), c), None);
    assert_eq!(inv.slot(0), Some(&worn));
    assert_eq!(inv.slot(1).map(|s| s.damage), Some(0));
  }

  #[test]
  fn count_find_remove_and_take_all() {
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(5) = Some(stack(ItemKind::Arrow, 10));
    *inv.slot_mut(12) = Some(stack(ItemKind::Arrow, 64));
    *inv.slot_mut(40) = Some(stack(ItemKind::Arrow, 1));
    *inv.slot_mut(2) = Some(stack(ItemKind::Stick, 4));
    let arrow = id(ItemKind::Arrow);
    assert_eq!(inv.count(arrow), 75);
    assert_eq!(inv.find(arrow), Some(5));
    assert_eq!(inv.find(id(ItemKind::Flint)), None);
    assert_eq!(inv.remove(Some(arrow), 20), 20);
    assert!(inv.slot(5).is_none());
    assert_eq!(inv.slot(12).map(|s| s.count), Some(54));
    assert_eq!(inv.remove(Some(arrow), 0), 0);
    assert_eq!(inv.remove(None, u32::MAX), 59);
    assert_eq!(inv.count(arrow), 0);
    *inv.slot_mut(30) = Some(stack(ItemKind::Stick, 4));
    *inv.slot_mut(3) = Some(stack(ItemKind::Flint, 1));
    let all = inv.take_all();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].count, 1);
    assert_eq!(inv, PlayerInventory::new());
  }

  #[test]
  fn codec_round_trips() {
    let c = content();
    let mut inv = PlayerInventory::new();
    inv.selected = 6;
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 9));
    *inv.slot_mut(37) = Some(stack(
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
      1,
    ));
    *inv.slot_mut(40) = Some(stack(ItemKind::Shield, 1));
    let mut w = BinWriter::new();
    inv.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let back = PlayerInventory::decode(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, inv);
  }

  #[test]
  fn decode_rejects_a_selected_slot_outside_the_hotbar() {
    let mut w = BinWriter::new();
    w.u8(9);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    assert_eq!(
      PlayerInventory::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: SELECTED_FIELD,
        value: 9,
      })
    );
  }

  #[test]
  fn r535_destroy_issued_clears_every_slot_form_and_keeps_the_rest() {
    let mut inv = PlayerInventory::new();
    let issued = |kind: ItemKind| stack(kind, 1).with_issued();
    *inv.slot_mut(0) = Some(issued(ItemKind::Bow));
    *inv.slot_mut(12) = Some(issued(ItemKind::Stick));
    let helmet = ItemKind::Armor(
      haiku_content::ArmorPiece::Helmet,
      ArmorMaterial::Iron,
    );
    *inv.slot_mut(PlayerInventory::ARMOR.start) = Some(issued(helmet));
    *inv.slot_mut(PlayerInventory::OFFHAND) = Some(issued(ItemKind::Stick));
    *inv.slot_mut(5) = Some(stack(ItemKind::Coal, 4));
    assert_eq!(inv.destroy_issued(), 4);
    assert_eq!(inv.take_all().len(), 1, "only the coal is left");
  }
}
