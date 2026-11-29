//! Menu: an open container screen and its slots.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, CookingStation};
use haiku_core::{BlockPos, Rng};

use crate::menu_click;
use crate::player_inventory::armor_slot;
use crate::{
  BlockEntities, BlockEntity, ClickAction, ClickResult, Container,
  CraftMatch, CraftingGrid, Furnace, ItemStack, MenuKind, PlayerInventory,
  SlotRef, StonecutState,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slots of one chest (Spec 12.4 (L5521)).
const CHEST_SLOTS: usize = 27;

/// Slots per container row (L5516).
const ROW_SLOTS: usize = 9;

/// Chests one menu shows: a large chest is two (L5521).
const MAX_CHESTS: usize = 2;

/// Side of the inventory crafting grid (Spec 7.2.1 (L2805)).
const INVENTORY_GRID: u8 = 2;

/// Side of the Crafting Table grid (L2805).
const TABLE_GRID: u8 = 3;

/// An armor slot holds one piece (L5518, Spec 6.5.1).
const ARMOR_SLOT_LIMIT: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An open container screen: its kind, the blocks it shows, the
/// stack on the cursor, any crafting grid, and any stonecutter state
/// (Spec 12.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
  /// Which screen this is.
  pub kind: MenuKind,
  /// The block entities shown: one furnace, or one or two chests
  /// (the first is the top half of a large chest).
  pub targets: Vec<BlockPos>,
  /// The stack held on the mouse cursor.
  pub cursor: Option<ItemStack>,
  grid: Option<CraftingGrid>,
  result: Option<CraftMatch>,
  stonecut: Option<StonecutState>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Menu {
  /// The player inventory with its 2 by 2 grid (L5518).
  pub fn inventory() -> Menu {
    Menu::with_grid(MenuKind::Inventory, INVENTORY_GRID)
  }

  /// The Crafting Table screen with its 3 by 3 grid (L5519).
  pub fn crafting_table() -> Menu {
    Menu::with_grid(MenuKind::Crafting, TABLE_GRID)
  }

  /// The Stonecutter screen with an empty input and no choice
  /// (Spec 7.3, L5531).
  pub fn stonecutter() -> Menu {
    Menu {
      kind: MenuKind::Stonecutter,
      targets: Vec::new(),
      cursor: None,
      grid: None,
      result: None,
      stonecut: Some(StonecutState::default()),
    }
  }

  /// The screen of the furnace-style block at `pos` (L5520).
  pub fn furnace(station: CookingStation, pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Furnace(station),
      targets: vec![pos],
      cursor: None,
      grid: None,
      result: None,
      stonecut: None,
    }
  }

  /// A chest (one position) or large chest (two) screen (L5521).
  ///
  /// # Panics
  ///
  /// When `positions` holds no chest or more than two.
  pub fn chest(positions: Vec<BlockPos>) -> Menu {
    assert!(
      (1..=MAX_CHESTS).contains(&positions.len()),
      "a chest menu shows 1 or 2 chests, not {}",
      positions.len()
    );
    let rows = positions.len() * CHEST_SLOTS / ROW_SLOTS;
    Menu {
      kind: MenuKind::Chest {
        rows: u8::try_from(rows).expect("at most 6 rows"),
      },
      targets: positions,
      cursor: None,
      grid: None,
      result: None,
      stonecut: None,
    }
  }

  /// Every slot in screen order: the block's slots (crafting output
  /// first; then armor in the inventory; the stonecutter's input and
  /// output), the 27 main slots, the 9 hotbar slots, and last the
  /// inventory's off-hand (L5516).
  pub fn slots(&self) -> Vec<SlotRef> {
    let mut out = Vec::new();
    match self.kind {
      MenuKind::Inventory | MenuKind::Crafting => {
        out.push(SlotRef::GridResult);
        out.extend((0..self.grid_cells()).map(SlotRef::Grid));
        if self.kind == MenuKind::Inventory {
          out.extend(PlayerInventory::ARMOR.map(SlotRef::Player));
        }
      }
      MenuKind::Stonecutter => out.extend([
        SlotRef::StonecutterInput,
        SlotRef::StonecutterOutput,
      ]),
      MenuKind::Furnace(_) => out.extend([
        SlotRef::FurnaceInput,
        SlotRef::FurnaceFuel,
        SlotRef::FurnaceOutput,
      ]),
      MenuKind::Chest { .. } => {
        for target in 0..self.targets.len() {
          out.extend(
            (0..CHEST_SLOTS)
              .map(|index| SlotRef::Container { target, index }),
          );
        }
      }
    }
    out.extend(PlayerInventory::MAIN.map(SlotRef::Player));
    out.extend(PlayerInventory::HOTBAR.map(SlotRef::Player));
    if self.kind == MenuKind::Inventory {
      out.push(SlotRef::Player(PlayerInventory::OFFHAND));
    }
    out
  }

  /// What slot `s` shows; the crafting output is the current match,
  /// and the stonecutter output is the chosen conversion's result.
  ///
  /// # Panics
  ///
  /// When `s` is not a slot of this menu, or a target lacks its block
  /// entity (the game closes a menu whose block entity goes).
  pub fn stack(
    &self,
    s: SlotRef,
    inv: &PlayerInventory,
    e: &BlockEntities,
    c: &Content,
  ) -> Option<ItemStack> {
    self.check(s);
    self.read(s, inv, e, c)
  }

  /// Applies one gesture under the slot rules of Spec 12.4 (L5516).
  ///
  /// The slot rules: armor slots take one piece of their own kind,
  /// the fuel slot takes fuel only, and the crafting and furnace
  /// outputs are take only. Taking furnace output releases the
  /// furnace's experience (Spec 7.4.1); clicking the crafting output
  /// crafts once, and shift-clicking it repeats the craft while the
  /// whole result fits in the player slots (Spec 7.2.1 (L2809)).
  /// crates/items/README.md lists where each gesture moves stacks.
  ///
  /// # Panics
  ///
  /// When a named slot is not a slot of this menu, `hotbar` is above
  /// 8, or a target lacks its block entity.
  pub fn click(
    &mut self,
    a: ClickAction,
    inv: &mut PlayerInventory,
    e: &mut BlockEntities,
    c: &Content,
    rng: &mut Rng,
  ) -> ClickResult {
    menu_click::click(self, a, inv, e, c, rng)
  }

  /// Closes the menu: the cursor stack, the grid contents, and the
  /// stonecutter input go back into the inventory; returns what did
  /// not fit, for dropping.
  ///
  /// # Panics
  ///
  /// When an item is not registered.
  pub fn close(
    &mut self,
    inv: &mut PlayerInventory,
    c: &Content,
  ) -> Vec<ItemStack> {
    let mut back: Vec<ItemStack> = self.cursor.take().into_iter().collect();
    if let Some(grid) = &mut self.grid {
      back.extend(grid.take_all());
    }
    if let Some(stonecut) = &mut self.stonecut {
      back.extend(stonecut.take_input());
    }
    self.result = None;
    back
      .into_iter()
      .filter_map(|stack| inv.insert(stack, c))
      .collect()
  }

  /// A crafting menu with an empty grid of side `width`.
  fn with_grid(kind: MenuKind, width: u8) -> Menu {
    Menu {
      kind,
      targets: Vec::new(),
      cursor: None,
      grid: Some(CraftingGrid::new(width)),
      result: None,
      stonecut: None,
    }
  }

  /// Cells of the crafting grid, 0 without one.
  fn grid_cells(&self) -> usize {
    match &self.grid {
      None => 0,
      Some(g) => usize::from(g.width) * usize::from(g.width),
    }
  }

  /// Panics unless `s` is a slot of this menu.
  pub(crate) fn check(&self, s: SlotRef) {
    let player_slots = match self.kind {
      MenuKind::Inventory => PlayerInventory::OFFHAND + 1,
      _ => PlayerInventory::MAIN.end,
    };
    let ok = match s {
      SlotRef::Player(i) => i < player_slots,
      SlotRef::Grid(i) => i < self.grid_cells(),
      SlotRef::GridResult => self.grid.is_some(),
      SlotRef::Container { target, index } => {
        matches!(self.kind, MenuKind::Chest { .. })
          && target < self.targets.len()
          && index < CHEST_SLOTS
      }
      SlotRef::StonecutterInput | SlotRef::StonecutterOutput => {
        self.kind == MenuKind::Stonecutter
      }
      SlotRef::FurnaceInput
      | SlotRef::FurnaceFuel
      | SlotRef::FurnaceOutput => matches!(self.kind, MenuKind::Furnace(_)),
    };
    assert!(ok, "{s:?} is not a slot of the {:?} menu", self.kind);
  }

  /// The stack in slot `s`.
  pub(crate) fn read(
    &self,
    s: SlotRef,
    inv: &PlayerInventory,
    e: &BlockEntities,
    c: &Content,
  ) -> Option<ItemStack> {
    match s {
      SlotRef::Player(i) => inv.slot(i).copied(),
      SlotRef::Grid(i) => self.grid().cell(i).copied(),
      SlotRef::GridResult => self.result.map(|m| m.result),
      SlotRef::StonecutterInput => self.stonecut().input(),
      SlotRef::StonecutterOutput => self.stonecut_result(c),
      SlotRef::Container { target, index } => {
        self.chest_ref(e, target).slot(index).copied()
      }
      SlotRef::FurnaceInput => self.furnace_ref(e).input,
      SlotRef::FurnaceFuel => self.furnace_ref(e).fuel,
      SlotRef::FurnaceOutput => self.furnace_ref(e).output,
    }
  }

  /// Sets slot `s` to `v`. Setting the stonecutter input to another
  /// item clears its choice (Spec 7.3).
  ///
  /// # Panics
  ///
  /// For the crafting and stonecutter outputs, which only crafting
  /// and taking the output change.
  pub(crate) fn write(
    &mut self,
    s: SlotRef,
    inv: &mut PlayerInventory,
    e: &mut BlockEntities,
    v: Option<ItemStack>,
  ) {
    match s {
      SlotRef::Player(i) => *inv.slot_mut(i) = v,
      SlotRef::Grid(i) => *self.grid_mut().cell_mut(i) = v,
      SlotRef::GridResult => {
        panic!("the crafting output is changed only by crafting")
      }
      SlotRef::StonecutterInput => self.stonecut_mut().set_input(v),
      SlotRef::StonecutterOutput => {
        panic!("the stonecutter output is changed only by taking it")
      }
      SlotRef::Container { target, index } => {
        *self.chest_mut(e, target).slot_mut(index) = v;
      }
      SlotRef::FurnaceInput => self.furnace_mut(e).input = v,
      SlotRef::FurnaceFuel => self.furnace_mut(e).fuel = v,
      SlotRef::FurnaceOutput => self.furnace_mut(e).output = v,
    }
  }

  /// Whether `stack` may be put into slot `s` (Spec 12.4 slot rules).
  pub(crate) fn accepts(
    &self,
    s: SlotRef,
    stack: &ItemStack,
    c: &Content,
  ) -> bool {
    match s {
      SlotRef::Player(i) if PlayerInventory::ARMOR.contains(&i) => stack
        .def(c)
        .armor
        .is_some_and(|(piece, _)| armor_slot(piece) == i),
      SlotRef::StonecutterInput => {
        !c.stonecutting_options(stack.item).is_empty()
      }
      SlotRef::GridResult
      | SlotRef::FurnaceOutput
      | SlotRef::StonecutterOutput => false,
      SlotRef::FurnaceFuel => stack.def(c).fuel_ticks > 0,
      _ => true,
    }
  }

  /// The most items of `stack`'s kind slot `s` holds.
  pub(crate) fn limit(
    &self,
    s: SlotRef,
    stack: &ItemStack,
    c: &Content,
  ) -> u8 {
    let max = stack.max_stack(c);
    match s {
      SlotRef::Player(i) if PlayerInventory::ARMOR.contains(&i) => {
        max.min(ARMOR_SLOT_LIMIT)
      }
      _ => max,
    }
  }

  /// Whether `s` is a take-only output slot.
  pub(crate) fn is_output(&self, s: SlotRef) -> bool {
    matches!(
      s,
      SlotRef::GridResult
        | SlotRef::FurnaceOutput
        | SlotRef::StonecutterOutput
    )
  }

  /// The conversion the stonecutter offers: one use of the chosen
  /// option yields its result; none without an input or a choice.
  ///
  /// # Panics
  ///
  /// When the choice is not an option of the input. The choice is
  /// cleared whenever the input changes, so this is a broken
  /// invariant.
  fn stonecut_result(&self, c: &Content) -> Option<ItemStack> {
    let state = self.stonecut();
    let input = state.input()?;
    let index = state.choice()?;
    let options = c.stonecutting_options(input.item);
    let Some(option) = options.get(index) else {
      panic!("choice {index} is not an option of {:?}", input.item);
    };
    Some(ItemStack::new(option.result, option.count, c))
  }

  /// The option the stonecutter has chosen, or `None` when none is
  /// chosen or the menu is not a Stonecutter (Spec 7.3).
  pub fn stonecut_choice(&self) -> Option<usize> {
    self.stonecut.as_ref().and_then(StonecutState::choice)
  }

  /// The stonecutter state, read only.
  ///
  /// # Panics
  ///
  /// When the menu is not a Stonecutter.
  fn stonecut(&self) -> &StonecutState {
    match &self.stonecut {
      Some(state) => state,
      None => panic!("a {:?} menu has no stonecutter state", self.kind),
    }
  }

  /// The stonecutter state, for writing.
  ///
  /// # Panics
  ///
  /// When the menu is not a Stonecutter.
  pub(crate) fn stonecut_mut(&mut self) -> &mut StonecutState {
    let kind = self.kind;
    match &mut self.stonecut {
      Some(state) => state,
      None => panic!("a {kind:?} menu has no stonecutter state"),
    }
  }

  /// The current crafting match.
  pub(crate) fn result(&self) -> Option<CraftMatch> {
    self.result
  }

  /// Recomputes the crafting output from the grid.
  pub(crate) fn refresh(&mut self, c: &Content) {
    self.result = self.grid.as_ref().and_then(|g| g.find_match(c));
  }

  /// The crafting grid.
  ///
  /// # Panics
  ///
  /// When the menu has no grid.
  pub(crate) fn grid_mut(&mut self) -> &mut CraftingGrid {
    let kind = self.kind;
    match &mut self.grid {
      Some(grid) => grid,
      None => panic!("a {kind:?} menu has no crafting grid"),
    }
  }

  /// Items in the furnace output, 0 for other menus.
  pub(crate) fn output_count(&self, e: &BlockEntities) -> u8 {
    match self.kind {
      MenuKind::Furnace(_) => {
        self.furnace_ref(e).output.map_or(0, |o| o.count)
      }
      _ => 0,
    }
  }

  /// The furnace this menu shows, for writing.
  ///
  /// # Panics
  ///
  /// When this is not a furnace menu or the target holds no furnace
  /// of the menu's station.
  pub(crate) fn furnace_mut<'e>(
    &self,
    e: &'e mut BlockEntities,
  ) -> &'e mut Furnace {
    let (station, pos) = self.furnace_target();
    match e.get_mut(pos) {
      Some(BlockEntity::Furnace(f)) if f.station == station => f,
      _ => panic!("no {station:?} block entity at {pos:?}"),
    }
  }

  /// The crafting grid, read only.
  fn grid(&self) -> &CraftingGrid {
    match &self.grid {
      Some(grid) => grid,
      None => panic!("a {:?} menu has no crafting grid", self.kind),
    }
  }

  /// The station and position of a furnace menu.
  fn furnace_target(&self) -> (CookingStation, BlockPos) {
    match self.kind {
      MenuKind::Furnace(station) => (station, self.targets[0]),
      kind => panic!("a {kind:?} menu shows no furnace"),
    }
  }

  /// The furnace this menu shows.
  fn furnace_ref<'e>(&self, e: &'e BlockEntities) -> &'e Furnace {
    let (station, pos) = self.furnace_target();
    match e.get(pos) {
      Some(BlockEntity::Furnace(f)) if f.station == station => f,
      _ => panic!("no {station:?} block entity at {pos:?}"),
    }
  }

  /// Chest `target` of this menu.
  fn chest_ref<'e>(
    &self,
    e: &'e BlockEntities,
    target: usize,
  ) -> &'e Container {
    let pos = self.targets[target];
    match e.get(pos) {
      Some(BlockEntity::Chest(chest)) => chest,
      _ => panic!("no chest block entity at {pos:?}"),
    }
  }

  /// Chest `target` of this menu, for writing.
  fn chest_mut<'e>(
    &self,
    e: &'e mut BlockEntities,
    target: usize,
  ) -> &'e mut Container {
    let pos = self.targets[target];
    match e.get_mut(pos) {
      Some(BlockEntity::Chest(chest)) => chest,
      _ => panic!("no chest block entity at {pos:?}"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{ArmorMaterial, ArmorPiece, ItemKind};

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn spec_12_4_inventory_menu_slots() {
    let slots = Menu::inventory().slots();
    assert_eq!(slots.len(), 1 + 4 + 4 + 27 + 9 + 1);
    assert_eq!(slots[0], SlotRef::GridResult);
    assert_eq!(slots[1], SlotRef::Grid(0));
    assert_eq!(slots[5], SlotRef::Player(36));
    assert_eq!(slots[9], SlotRef::Player(9));
    assert_eq!(slots[36], SlotRef::Player(0));
    assert_eq!(slots[45], SlotRef::Player(40));
  }

  #[test]
  fn spec_12_4_crafting_table_menu_slots() {
    let m = Menu::crafting_table();
    assert_eq!(m.kind, MenuKind::Crafting);
    let slots = m.slots();
    assert_eq!(slots.len(), 1 + 9 + 36);
    assert_eq!(slots[9], SlotRef::Grid(8));
    assert!(!slots.contains(&SlotRef::Player(36)));
  }

  #[test]
  fn spec_12_4_furnace_menu_slots() {
    let pos = BlockPos::new(1, 2, 3);
    let m = Menu::furnace(CookingStation::Smoker, pos);
    assert_eq!(m.kind, MenuKind::Furnace(CookingStation::Smoker));
    assert_eq!(m.targets, vec![pos]);
    let slots = m.slots();
    assert_eq!(slots.len(), 3 + 36);
    assert_eq!(
      &slots[..3],
      &[
        SlotRef::FurnaceInput,
        SlotRef::FurnaceFuel,
        SlotRef::FurnaceOutput,
      ]
    );
  }

  #[test]
  fn spec_12_4_chest_27_and_large_chest_54_slots() {
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(1, 64, 0);
    let small = Menu::chest(vec![a]);
    assert_eq!(small.kind, MenuKind::Chest { rows: 3 });
    assert_eq!(small.slots().len(), 27 + 36);
    let large = Menu::chest(vec![a, b]);
    assert_eq!(large.kind, MenuKind::Chest { rows: 6 });
    let slots = large.slots();
    assert_eq!(slots.len(), 54 + 36);
    assert_eq!(
      slots[27],
      SlotRef::Container {
        target: 1,
        index: 0,
      }
    );
  }

  #[test]
  #[should_panic(expected = "1 or 2 chests, not 3")]
  fn chest_menu_holds_at_most_two_chests() {
    let p = BlockPos::new(0, 0, 0);
    Menu::chest(vec![p, p, p]);
  }

  #[test]
  #[should_panic(expected = "is not a slot of the Crafting menu")]
  fn armor_slots_are_only_in_the_inventory_menu() {
    let m = Menu::crafting_table();
    m.stack(
      SlotRef::Player(36),
      &PlayerInventory::new(),
      &BlockEntities::new(),
      content(),
    );
  }

  #[test]
  #[should_panic(expected = "no chest block entity")]
  fn a_missing_chest_is_a_broken_invariant() {
    let m = Menu::chest(vec![BlockPos::new(0, 0, 0)]);
    let slot = SlotRef::Container {
      target: 0,
      index: 0,
    };
    m.stack(
      slot,
      &PlayerInventory::new(),
      &BlockEntities::new(),
      content(),
    );
  }

  #[test]
  fn spec_12_4_armor_slots_take_their_own_piece_only() {
    let c = content();
    let m = Menu::inventory();
    let helmet = ItemStack::of(
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
      1,
      c,
    );
    assert!(m.accepts(SlotRef::Player(36), &helmet, c));
    assert!(!m.accepts(SlotRef::Player(37), &helmet, c));
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert!(!m.accepts(SlotRef::Player(36), &stick, c));
    assert!(m.accepts(SlotRef::Player(40), &stick, c));
    assert_eq!(m.limit(SlotRef::Player(36), &helmet, c), 1);
    assert_eq!(m.limit(SlotRef::Player(3), &stick, c), 64);
  }

  #[test]
  fn spec_7_4_2_fuel_slot_takes_fuel_only() {
    let c = content();
    let m = Menu::furnace(CookingStation::Furnace, BlockPos::new(0, 0, 0));
    let coal = ItemStack::of(ItemKind::Coal, 1, c);
    let ingot = ItemStack::of(ItemKind::IronIngot, 1, c);
    assert!(m.accepts(SlotRef::FurnaceFuel, &coal, c));
    assert!(!m.accepts(SlotRef::FurnaceFuel, &ingot, c));
    assert!(m.accepts(SlotRef::FurnaceInput, &ingot, c));
    assert!(!m.accepts(SlotRef::FurnaceOutput, &ingot, c));
  }

  #[test]
  fn close_returns_cursor_and_grid_and_drops_the_rest() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let mut m = Menu::inventory();
    m.cursor = Some(ItemStack::of(ItemKind::Stick, 5, c));
    *m.grid_mut().cell_mut(3) = Some(ItemStack::of(ItemKind::Flint, 2, c));
    assert!(m.close(&mut inv, c).is_empty());
    assert_eq!(inv.slot(0).map(|s| s.count), Some(5));
    assert_eq!(inv.slot(1).map(|s| s.count), Some(2));
    assert!(m.cursor.is_none());
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(ItemStack::of(ItemKind::Bone, 64, c));
    }
    m.cursor = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let dropped = m.close(&mut inv, c);
    assert_eq!(dropped, vec![ItemStack::of(ItemKind::Stick, 5, c)]);
  }
}
