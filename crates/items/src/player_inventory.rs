//! PlayerInventory: the 41 player slots, and the one that is made for the
//! Super Ender Pearl (R694).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::{
  ArmorPiece, Content, ContentCodec, DecodeContext, Enchantment, ItemId,
  ItemKind,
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

/// The slots of the record on the disk: hotbar, main, armor, and the
/// off-hand (L5518).
const RECORD_SLOTS: usize = HOTBAR_SLOTS + MAIN_SLOTS + ARMOR_SLOTS + 1;

/// Every slot: those of the record, and the one of the Super Ender Pearl
/// (the owner: "a special new storage slot next to the off hand slot that is
/// made for it"; R694).
const SLOT_COUNT: usize = RECORD_SLOTS + 1;

/// Field name for a selected slot outside the hotbar (crate README,
/// Disk layout; decision R83).
const SELECTED_FIELD: &str = "selected hotbar slot";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The player's slots: hotbar, main, armor, off-hand (Spec 12.4), and that
/// of the Super Ender Pearl (R694).
///
/// The `ContentCodec` writes the 41 slots of old. What lies in the 42nd is
/// not among them: it stands in the tail of the player's record
/// (`player_codec.rs` of haiku_player), which older records lack.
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
  pub const OFFHAND: usize = RECORD_SLOTS - 1;
  /// The slot made for the Super Ender Pearl, 41, which takes nothing else
  /// (R694). It is storage: what lies in it is in no hand.
  pub const PEARL: usize = RECORD_SLOTS;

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
  /// When `i` is 42 or more.
  pub fn slot(&self, i: usize) -> Option<&ItemStack> {
    self.cell(i).as_ref()
  }

  /// Slot `i` for writing.
  ///
  /// # Panics
  ///
  /// When `i` is 42 or more.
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
  /// The Super Ender Pearl goes into its own slot when there is no other
  /// room. As there is one for a player, that slot is empty while the pearl
  /// is on its way, so it never comes back from here (R693).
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
    let own = &mut self.slots[PlayerInventory::PEARL];
    if own.is_none() && rest.is_super_pearl(c) {
      *own = Some(rest);
      return None;
    }
    Some(rest)
  }

  /// The gift of the End (the owner: a special pearl that "replaces all
  /// ender pearls in the player's hotbar"; R693): every Ender Pearl in the
  /// hotbar goes, and the Super Ender Pearl takes the first of their places.
  /// Without one there it is laid into the hotbar as `ready_super_pearl` has
  /// it. Ender Pearls elsewhere stay.
  ///
  /// # Panics
  ///
  /// When he has a Super Ender Pearl already: there is one for a player.
  pub fn receive_super_pearl(&mut self, c: &Content) {
    let plain = c.items.id(ItemKind::EnderPearl);
    let pearl = ItemStack::of(ItemKind::SuperEnderPearl, 1, c);
    assert!(
      self.count(pearl.item) == 0,
      "there is one Super Ender Pearl for a player"
    );
    let mut place = None;
    for i in PlayerInventory::HOTBAR {
      let goes = self.slots[i].as_ref().is_some_and(|s| s.item == plain);
      if goes {
        self.slots[i] = None;
        place.get_or_insert(i);
      }
    }
    let place = place.unwrap_or(PlayerInventory::PEARL);
    self.slots[place] = Some(pearl);
    self.ready_super_pearl(c);
  }

  /// Lays the Super Ender Pearl into the hotbar when it is in no hand and
  /// not there yet (the owner: "it must be placed in the hotbar"; R725),
  /// since from its own slot and from the bag it cannot be thrown.
  ///
  /// It takes the first empty place. In a full hotbar it takes the place of
  /// what he holds there farthest to the right and not in his hand: of a
  /// stack of blocks or the like rather than of a tool. That goes to where
  /// the pearl was in the bag, or into the first empty place of the bag.
  /// Nothing is lost: when his bag is full too, the pearl stays where it is.
  /// Returns whether it is at hand now; false too when he has none.
  pub fn ready_super_pearl(&mut self, c: &Content) -> bool {
    let item = c.items.id(ItemKind::SuperEnderPearl);
    let Some(lies) = self.find(item) else {
      return false;
    };
    let hotbar = PlayerInventory::HOTBAR;
    if hotbar.contains(&lies) || lies == PlayerInventory::OFFHAND {
      return true;
    }
    let free = hotbar.clone().find(|&i| self.slots[i].is_none());
    if let Some(place) = free {
      self.slots.swap(place, lies);
      return true;
    }
    let held = usize::from(self.selected);
    let stacks = |i: &usize| {
      self.slots[*i].as_ref().is_some_and(|s| s.def(c).max_stack > 1)
    };
    let place = hotbar
      .clone()
      .rev()
      .filter(|i| *i != held)
      .find(stacks)
      .or(hotbar.rev().find(|i| *i != held))
      .expect("the hotbar has more places than the one in his hand");
    let room = if PlayerInventory::MAIN.contains(&lies) {
      Some(lies)
    } else {
      let mut main = PlayerInventory::MAIN;
      main.find(|&i| self.slots[i].is_none())
    };
    let Some(room) = room else {
      return false;
    };
    let pearl = self.slots[lies].take();
    self.slots[room] = std::mem::replace(&mut self.slots[place], pearl);
    true
  }

  /// How many of `item` the inventory holds, over all 42 slots.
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

  /// Brings the first stack that `wanted` picks into the selected hotbar
  /// slot, for a pick (R217). A hotbar slot holding one is selected.
  /// Otherwise a main slot holding one swaps with the selected slot. Returns
  /// false, and changes nothing, when neither holds one.
  pub fn select_where(
    &mut self,
    wanted: impl Fn(&ItemStack) -> bool,
  ) -> bool {
    let holds =
      |inv: &PlayerInventory, i: usize| inv.slot(i).is_some_and(&wanted);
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

  /// Takes out what a death takes from the player, in slot order: every
  /// stack but the Super Ender Pearl, which stays where it lies (the owner:
  /// "You keep it forever"; R693).
  ///
  /// # Panics
  ///
  /// When an item is not registered.
  pub fn take_drops(&mut self, c: &Content) -> Vec<ItemStack> {
    let mut drops = Vec::new();
    for slot in self.slots.iter_mut() {
      let stays = slot.as_ref().is_some_and(|s| s.is_super_pearl(c));
      if !stays {
        drops.extend(slot.take());
      }
    }
    drops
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
    for slot in &self.slots[..RECORD_SLOTS] {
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
    for slot in &mut inv.slots[..RECORD_SLOTS] {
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
    ArmorMaterial, BlockKind, RockKind, ToolKind, ToolMaterial,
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
    assert!(inv.select_where(|s| s.item == id(stone)));
    assert_eq!(inv.selected, 4);
  }

  #[test]
  fn r217_a_pick_swaps_a_main_slot_item_into_the_selected_slot() {
    let mut inv = PlayerInventory::new();
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let hoe = ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood);
    *inv.hand_mut(Hand::Main) = Some(stack(hoe, 1));
    *inv.slot_mut(20) = Some(stack(stone, 9));
    assert!(inv.select_where(|s| s.item == id(stone)));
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
    assert!(!inv.select_where(|s| s.item == stone));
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
  #[should_panic(expected = "player slot 42 is not below 42")]
  fn slot_42_does_not_exist() {
    PlayerInventory::new().slot(42);
  }

  /// The Super Ender Pearl.
  fn super_pearl() -> ItemStack {
    stack(ItemKind::SuperEnderPearl, 1)
  }

  /// The slots in which a Super Ender Pearl lies.
  fn pearl_places(inv: &PlayerInventory) -> Vec<usize> {
    let c = content();
    (0..SLOT_COUNT)
      .filter(|&i| inv.slot(i).is_some_and(|s| s.is_super_pearl(c)))
      .collect()
  }

  #[test]
  fn r693_the_gift_takes_the_first_place_of_the_pearls_in_the_hotbar() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let pearls = |n: u8| Some(stack(ItemKind::EnderPearl, n));
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 3));
    *inv.slot_mut(2) = pearls(16);
    *inv.slot_mut(7) = pearls(1);
    // Those outside of the hotbar stay, in the off hand too.
    *inv.slot_mut(9) = pearls(5);
    *inv.slot_mut(40) = pearls(4);
    inv.receive_super_pearl(c);
    assert_eq!(pearl_places(&inv), [2]);
    assert_eq!(inv.slot(2), Some(&super_pearl()));
    assert!(inv.slot(7).is_none(), "the second stack goes as well");
    assert_eq!(inv.slot(0).map(|s| s.count), Some(3));
    assert_eq!(inv.count(id(ItemKind::EnderPearl)), 9);
  }

  #[test]
  fn r725_the_gift_without_pearls_always_goes_into_the_hotbar() {
    let c = content();
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 3));
    inv.receive_super_pearl(c);
    assert_eq!(pearl_places(&inv), [1], "the first free place");
    let mut full = PlayerInventory::new();
    for i in PlayerInventory::HOTBAR {
      *full.slot_mut(i) = Some(stack(ItemKind::Flint, 64));
    }
    full.receive_super_pearl(c);
    // The last stack makes room and goes into the bag.
    assert_eq!(pearl_places(&full), [8]);
    assert_eq!(full.slot(9).map(|s| s.count), Some(64));
    assert_eq!(full.count(id(ItemKind::Flint)), 9 * 64, "nothing is lost");
  }

  #[test]
  fn r725_a_pearl_out_of_reach_comes_into_the_hotbar() {
    let c = content();
    let own = PlayerInventory::PEARL;
    let mut none = PlayerInventory::new();
    assert!(!none.ready_super_pearl(c), "he has none");
    // Out of its own slot and out of the bag, into the first free place.
    for lies in [own, 20] {
      let mut inv = PlayerInventory::new();
      *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 3));
      *inv.slot_mut(lies) = Some(super_pearl());
      assert!(inv.ready_super_pearl(c));
      assert_eq!(pearl_places(&inv), [1]);
    }
    // In the hotbar and in the off hand it stays.
    for lies in [6, PlayerInventory::OFFHAND] {
      let mut inv = PlayerInventory::new();
      *inv.slot_mut(lies) = Some(super_pearl());
      assert!(inv.ready_super_pearl(c));
      assert_eq!(pearl_places(&inv), [lies]);
    }
    // A full hotbar: neither what is in his hand nor a tool goes, as long
    // as there is something else.
    let full = |lies: usize| {
      let mut inv = PlayerInventory::new();
      for i in PlayerInventory::HOTBAR {
        *inv.slot_mut(i) = Some(stack(ItemKind::Flint, 64));
      }
      *inv.slot_mut(8) = Some(stack(ItemKind::Bow, 1));
      *inv.slot_mut(6) = Some(stack(ItemKind::Stick, 5));
      inv.selected = 7;
      *inv.slot_mut(lies) = Some(super_pearl());
      inv
    };
    let sticks = Some(stack(ItemKind::Stick, 5));
    let mut inv = full(20);
    assert!(inv.ready_super_pearl(c));
    assert_eq!(pearl_places(&inv), [6]);
    assert_eq!(inv.slot(20), sticks.as_ref(), "where the pearl was");
    let mut inv = full(own);
    *inv.slot_mut(9) = Some(stack(ItemKind::Stick, 1));
    assert!(inv.ready_super_pearl(c));
    assert_eq!(pearl_places(&inv), [6]);
    assert_eq!(inv.slot(10), sticks.as_ref(), "the first free place");
    // A bag that is full too: nothing moves and nothing is lost.
    let mut inv = full(own);
    for i in PlayerInventory::MAIN {
      *inv.slot_mut(i) = Some(stack(ItemKind::Flint, 64));
    }
    let before = inv.clone();
    assert!(!inv.ready_super_pearl(c));
    assert_eq!(inv, before);
  }

  #[test]
  #[should_panic(expected = "there is one Super Ender Pearl for a player")]
  fn r693_there_is_no_second_gift() {
    let mut inv = PlayerInventory::new();
    inv.receive_super_pearl(content());
    inv.receive_super_pearl(content());
  }

  #[test]
  fn r693_the_super_pearl_finds_room_in_a_full_inventory() {
    let c = content();
    let mut inv = PlayerInventory::new();
    for i in storage() {
      *inv.slot_mut(i) = Some(stack(ItemKind::Flint, 64));
    }
    assert_eq!(inv.insert(super_pearl(), c), None);
    assert_eq!(pearl_places(&inv), [PlayerInventory::PEARL]);
    // Nothing else goes there.
    *inv.slot_mut(PlayerInventory::PEARL) = None;
    let plain = stack(ItemKind::EnderPearl, 1);
    assert_eq!(inv.insert(plain.clone(), c), Some(plain));
  }

  #[test]
  fn r693_a_death_takes_all_but_the_super_pearl_from_any_slot() {
    let c = content();
    for place in [0, 20, PlayerInventory::OFFHAND, PlayerInventory::PEARL] {
      let mut inv = PlayerInventory::new();
      *inv.slot_mut(5) = Some(stack(ItemKind::EnderPearl, 3));
      *inv.slot_mut(place) = Some(super_pearl());
      let drops = inv.take_drops(c);
      assert_eq!(drops, [stack(ItemKind::EnderPearl, 3)], "slot {place}");
      assert_eq!(pearl_places(&inv), [place]);
      assert_eq!(inv.count(id(ItemKind::EnderPearl)), 0);
    }
  }

  #[test]
  fn r694_the_record_has_the_41_slots_of_old() {
    // What lies in the 42nd is up to the tail of the player's record.
    let c = content();
    let written = |inv: &PlayerInventory| {
      let mut w = BinWriter::new();
      inv.encode(&mut w, c);
      w.into_bytes()
    };
    let empty = written(&PlayerInventory::new());
    assert_eq!(empty.len(), 1 + 41, "the selection, and a tag for each");
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(PlayerInventory::PEARL) = Some(super_pearl());
    assert_eq!(written(&inv), empty);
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
}
