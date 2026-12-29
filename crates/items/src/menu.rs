//! Menu: an open container screen and its slots.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, CookingStation, ItemKind};
use haiku_core::{BlockPos, EntityId, Rng};

use crate::hopper::HOPPER_SLOTS;
use crate::menu_click;
use crate::player_inventory::armor_slot;
use crate::anvil_plan::plan_anvil;
use crate::cart_plan::{plan_cartography, CartPlan};
use crate::grind_plan::{plan_grindstone, GrindPlan};
use crate::{
  AnvilPlan, AnvilState, BlockEntities, BlockEntity, BrewingStand,
  ClickAction, ClickResult, Container, CraftMatch, CraftingGrid,
  EnchantState, Furnace, ItemStack, MenuKind, OfferPlan, PairState,
  PlayerInventory, SlotRef, SmithState, StonecutState, TradeList,
  TradeTerms, TradeVisit, WeaveState, WingLoom,
};
use haiku_content::PotionForm;
use haiku_content::TrimMaterial;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slots of one chest (Spec 12.4 (L5521)).
const CHEST_SLOTS: usize = 27;

/// Slots per container row (L5516).
const ROW_SLOTS: usize = 9;

/// Chests one menu shows: a large chest is two (L5521).
const MAX_CHESTS: usize = 2;

/// Slots of a Dispenser, Dropper, or Crafter: a 3 by 3 grid (Spec 5.10,
/// 5.8.11; R307).
const GRID_BLOCK_SLOTS: usize = 9;

/// Side of the inventory crafting grid (Spec 7.2.1 (L2805)).
const INVENTORY_GRID: u8 = 2;

/// Side of the Crafting Table grid (L2805).
const TABLE_GRID: u8 = 3;

/// An armor slot holds one piece (L5518, Spec 6.5.1).
const ARMOR_SLOT_LIMIT: u8 = 1;

/// The enchanting table's item slot holds one item (Spec 7.9.2). APPROX:
/// the spec does not say how many, so one, a decision of R333.
const ENCHANT_ITEM_LIMIT: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An open container screen: its kind, the blocks it shows, the
/// stack on the cursor, any crafting grid, any stonecutter state, any
/// enchanting table state, and any villager's trades (Spec 12.4).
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
  enchant: Option<EnchantState>,
  anvil: Option<AnvilState>,
  smith: Option<SmithState>,
  /// The two inputs of a Grindstone or a Cartography Table (R403).
  pair: Option<PairState>,
  trade: Option<TradeVisit>,
  /// The slots of a Loom and the pattern chosen in it (R652).
  weave: Option<WeaveState>,
  /// The boat whose chest the screen shows, with a working copy of its
  /// slots (R568). The game writes the copy back to the boat after each
  /// click. `None` on every other menu.
  boat: Option<(EntityId, Container)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Menu {
  /// The Anvil screen for the anvil at `pos`, with both inputs empty and
  /// the name box untouched (Spec 7.7, L5526; R401). The anvil at `pos`
  /// wears on each take (L3059).
  pub fn anvil(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Anvil,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: Some(AnvilState::default()),
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The Smithing Table screen for the table at `pos`, with its three
  /// inputs empty (Spec 7.5, L5528; R401).
  pub fn smithing_table(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::SmithingTable,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: Some(SmithState::default()),
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The Grindstone screen with two empty inputs and no result (Spec 7.8,
  /// L5527; R403).
  pub fn grindstone() -> Menu {
    Menu {
      kind: MenuKind::Grindstone,
      targets: Vec::new(),
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: Some(PairState::default()),
      trade: None,
      weave: None,
    }
  }

  /// The Cartography Table screen with two empty inputs and no result
  /// (Spec L5530; R403).
  pub fn cartography_table() -> Menu {
    Menu {
      kind: MenuKind::CartographyTable,
      targets: Vec::new(),
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: Some(PairState::default()),
      trade: None,
      weave: None,
    }
  }

  /// The player inventory with its 2 by 2 grid (L5518).
  pub fn inventory() -> Menu {
    Menu::with_grid(MenuKind::Inventory, INVENTORY_GRID)
  }

  /// The Item Selection screen of Creative mode: the hotbar row under
  /// the catalogue, with nothing on the cursor (Spec 12.4.2, L5546;
  /// R561).
  pub fn creative() -> Menu {
    Menu {
      kind: MenuKind::Creative,
      targets: Vec::new(),
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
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
      boat: None,
      grid: None,
      result: None,
      stonecut: Some(StonecutState::default()),
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The Loom screen with its three slots empty (L5529; R652).
  pub fn loom() -> Menu {
    Menu {
      kind: MenuKind::Loom,
      weave: Some(WeaveState::default()),
      ..Menu::creative()
    }
  }

  /// The Brewing Stand screen of the stand at `pos`, with its slots as the
  /// stand holds them (Spec 7.6.1, L5520; R402).
  pub fn brewing_stand(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::BrewingStand,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The Wing Loom screen of the loom at `pos`, with its slots as the loom
  /// holds them (the End ship design, 7.6; R601).
  pub fn wing_loom(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::WingLoom,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The Enchanting Table screen: an empty item and Lapis slot, with
  /// `shelves` bookshelves counted and the offers drawn from `seed`
  /// (Spec 7.9, L5525).
  ///
  /// # Panics
  ///
  /// When `shelves` is above 15 (L3073).
  pub fn enchanting(shelves: u8, seed: u64) -> Menu {
    Menu {
      kind: MenuKind::EnchantingTable,
      targets: Vec::new(),
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: Some(EnchantState::new(shelves, seed)),
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The trading screen of the villager `trader`, with its trades
  /// (Spec 7.11.5, 12.4.1), at the prices of `terms`, which hold as long
  /// as the screen is open (villager document, section 10; R573). The game
  /// writes the list back to the villager when the screen closes
  /// (`take_trade`).
  pub fn trading(
    trader: EntityId,
    list: TradeList,
    terms: TradeTerms,
  ) -> Menu {
    Menu {
      kind: MenuKind::Trading,
      targets: Vec::new(),
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: Some(TradeVisit::new(trader, list, terms)),
      weave: None,
    }
  }

  /// The screen of the furnace-style block at `pos` (L5520).
  pub fn furnace(station: CookingStation, pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Furnace(station),
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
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
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// A barrel's screen: one barrel at `pos`, with its 27 slots (R223).
  pub fn barrel(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Barrel,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The screen of the provision chest at `pos`: its 27 slots, titled
  /// "Provisions" (design 10.2; R535). The chest keeps them in the
  /// chest's container entity.
  pub fn provisions(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Provisions,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// A shulker box's screen: one shulker box at `pos`, with its 27 slots
  /// (R237).
  pub fn shulker_box(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::ShulkerBox,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The screen of the Dispenser, Dropper, or Crafter of `kind` at `pos`,
  /// with its 3 by 3 container (Spec 5.10, 5.8.11; R307).
  ///
  /// # Panics
  ///
  /// When `kind` is none of those three blocks.
  pub fn block_grid(kind: BlockKind, pos: BlockPos) -> Menu {
    let menu_kind = match kind {
      BlockKind::Dispenser => MenuKind::Dispenser,
      BlockKind::Dropper => MenuKind::Dropper,
      BlockKind::Crafter => MenuKind::Crafter,
      other => panic!("{other:?} has no 3 by 3 screen"),
    };
    Menu {
      kind: menu_kind,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The screen of the Hopper at `pos`, with its row of five slots
  /// (Spec 5.11, L5522; R308).
  pub fn hopper(pos: BlockPos) -> Menu {
    Menu {
      kind: MenuKind::Hopper,
      targets: vec![pos],
      cursor: None,
      boat: None,
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The screen of the chest of the boat `boat`: the 27 slots of `chest`,
  /// a working copy that the game writes back to the boat after each
  /// click (Spec 8.10.4 (L3828); R568). It is a chest's screen of three
  /// rows with no block behind it. APPROX: the spec gives the boat's 27
  /// slots and no screen for them, so it is laid out and titled as a
  /// chest's.
  ///
  /// # Panics
  ///
  /// When `chest` does not hold 27 slots.
  pub fn boat_chest(boat: EntityId, chest: Container) -> Menu {
    assert!(
      chest.len() == CHEST_SLOTS,
      "the chest of a boat has {CHEST_SLOTS} slots, not {}",
      chest.len()
    );
    let rows = CHEST_SLOTS / ROW_SLOTS;
    Menu {
      kind: MenuKind::Chest {
        rows: u8::try_from(rows).expect("3 rows"),
      },
      targets: Vec::new(),
      cursor: None,
      boat: Some((boat, chest)),
      grid: None,
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// The boat whose chest the screen shows, and the slots as the screen
  /// has them now, or `None` on another menu (R568).
  pub fn boat_chest_view(&self) -> Option<(EntityId, &Container)> {
    self.boat.as_ref().map(|(boat, chest)| (*boat, chest))
  }

  /// How many containers the screen shows: its block targets, or the one
  /// chest of a boat (R568).
  fn container_count(&self) -> usize {
    if self.boat.is_some() {
      1
    } else {
      self.targets.len()
    }
  }

  /// Every slot in screen order: the block's slots (crafting output
  /// first; then armor in the inventory; the stonecutter's input and
  /// output; the enchanting table's item and Lapis), the 27 main
  /// slots, the 9 hotbar slots, and last the inventory's off-hand
  /// (L5516) and the slot of the Super Ender Pearl beside it, which no
  /// other menu has (R694). The Item Selection screen has the 9 hotbar
  /// slots only (R561).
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
      MenuKind::EnchantingTable => out.extend([
        SlotRef::EnchantItem,
        SlotRef::EnchantLapis,
      ]),
      MenuKind::Furnace(_) => out.extend([
        SlotRef::FurnaceInput,
        SlotRef::FurnaceFuel,
        SlotRef::FurnaceOutput,
      ]),
      MenuKind::BrewingStand => out.extend([
        SlotRef::BrewBottle(0),
        SlotRef::BrewBottle(1),
        SlotRef::BrewBottle(2),
        SlotRef::BrewIngredient,
        SlotRef::BrewFuel,
      ]),
      MenuKind::WingLoom => {
        out.extend([SlotRef::LoomFruit, SlotRef::LoomWings]);
      }
      MenuKind::Loom => out.extend([
        SlotRef::WeaveBanner,
        SlotRef::WeaveDye,
        SlotRef::WeavePattern,
        SlotRef::WeaveResult,
      ]),
      MenuKind::Grindstone => out.extend([
        SlotRef::GrindTop,
        SlotRef::GrindBottom,
        SlotRef::GrindResult,
      ]),
      MenuKind::CartographyTable => out.extend([
        SlotRef::CartMap,
        SlotRef::CartOther,
        SlotRef::CartResult,
      ]),
      MenuKind::Anvil => out.extend([
        SlotRef::AnvilLeft,
        SlotRef::AnvilRight,
        SlotRef::AnvilResult,
      ]),
      MenuKind::SmithingTable => out.extend([
        SlotRef::SmithTemplate,
        SlotRef::SmithBase,
        SlotRef::SmithAddition,
        SlotRef::SmithResult,
      ]),
      MenuKind::Chest { .. }
      | MenuKind::Barrel
      | MenuKind::Provisions
      | MenuKind::ShulkerBox => {
        for target in 0..self.container_count() {
          out.extend(
            (0..CHEST_SLOTS)
              .map(|index| SlotRef::Container { target, index }),
          );
        }
      }
      MenuKind::Dispenser | MenuKind::Dropper | MenuKind::Crafter => {
        out.extend(
          (0..GRID_BLOCK_SLOTS)
            .map(|index| SlotRef::Container { target: 0, index }),
        );
      }
      MenuKind::Hopper => {
        out.extend(
          (0..HOPPER_SLOTS).map(|index| SlotRef::Container {
            target: 0,
            index,
          }),
        );
      }
      MenuKind::Trading | MenuKind::Creative => {}
    }
    // R561: the Item Selection screen shows the hotbar row only (L5546).
    if self.kind != MenuKind::Creative {
      out.extend(PlayerInventory::MAIN.map(SlotRef::Player));
    }
    out.extend(PlayerInventory::HOTBAR.map(SlotRef::Player));
    if self.kind == MenuKind::Inventory {
      out.push(SlotRef::Player(PlayerInventory::OFFHAND));
      out.push(SlotRef::Player(PlayerInventory::PEARL));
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

  /// What releasing a drag over `slots` would give, without doing it:
  /// each slot that takes part with the stack it would then hold, and
  /// what would stay on the cursor (R551). `one` is the right button's
  /// drag, one item a slot; otherwise the cursor is spread evenly. The
  /// release uses the same plan (`ClickAction::SpreadOne` and
  /// `ClickAction::SpreadEven`).
  ///
  /// A drag over one slot is released as a click (`ClickAction::Primary`
  /// or `ClickAction::Secondary`, R174), so its plan is the click's: what
  /// the click puts down, or its swap with a stack that does not merge.
  /// What the click takes from an output slot is not in the plan (R564).
  ///
  /// # Panics
  ///
  /// When a named slot is not a slot of this menu, or a target lacks its
  /// block entity.
  pub fn drag_preview(
    &self,
    slots: &[SlotRef],
    one: bool,
    inv: &PlayerInventory,
    e: &BlockEntities,
    c: &Content,
  ) -> (Vec<(SlotRef, ItemStack)>, Option<ItemStack>) {
    if let [s] = slots {
      return menu_click::press_plan(self, *s, one, inv, e, c);
    }
    menu_click::spread_plan(self, slots, one, inv, e, c)
  }

  /// Applies one gesture under the slot rules of Spec 12.4 (L5516).
  ///
  /// The slot rules: armor slots take one piece of their own kind,
  /// the fuel slot takes fuel only, and the crafting and furnace
  /// outputs are take only. The Super Ender Pearl does not leave the
  /// player (`accepts`), and no gesture throws it out (R693). Taking
  /// furnace output releases the furnace's experience (Spec 7.4.1);
  /// clicking the crafting output crafts once, and shift-clicking it
  /// repeats the craft while the whole result fits in the player slots
  /// (Spec 7.2.1 (L2809)). crates/items/README.md lists where each gesture
  /// moves stacks.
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

  /// Closes the menu: the cursor stack, the grid contents, the
  /// stonecutter input, and the enchanting table's item and Lapis go
  /// back into the inventory; returns what did not fit, for dropping. The
  /// Super Ender Pearl on the cursor always fits (R693).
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
    if let Some(enchant) = &mut self.enchant {
      back.extend(enchant.take_item());
      back.extend(enchant.take_lapis());
    }
    if let Some(anvil) = &mut self.anvil {
      back.extend(anvil.take_inputs());
    }
    if let Some(smith) = &mut self.smith {
      back.extend(smith.take_inputs());
    }
    if let Some(pair) = &mut self.pair {
      back.extend(pair.take_all());
    }
    if let Some(weave) = &mut self.weave {
      back.extend(weave.take_inputs());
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
      boat: None,
      grid: Some(CraftingGrid::new(width)),
      result: None,
      stonecut: None,
      enchant: None,
      anvil: None,
      smith: None,
      pair: None,
      trade: None,
      weave: None,
    }
  }

  /// Cells of the crafting grid, 0 without one.
  fn grid_cells(&self) -> usize {
    match &self.grid {
      None => 0,
      Some(g) => usize::from(g.width) * usize::from(g.width),
    }
  }

  /// The slots of each container target: 27 for a chest, barrel, or
  /// shulker box, 9 for a Dispenser, Dropper, or Crafter, 5 for a Hopper
  /// (R308), and none for any other screen (R307).
  fn container_slots(&self) -> usize {
    match self.kind {
      MenuKind::Chest { .. }
      | MenuKind::Barrel
      | MenuKind::Provisions
      | MenuKind::ShulkerBox => CHEST_SLOTS,
      MenuKind::Dispenser | MenuKind::Dropper | MenuKind::Crafter => {
        GRID_BLOCK_SLOTS
      }
      MenuKind::Hopper => HOPPER_SLOTS,
      _ => 0,
    }
  }

  /// Panics unless `s` is a slot of this menu.
  pub(crate) fn check(&self, s: SlotRef) {
    let player_slots = match self.kind {
      MenuKind::Inventory => PlayerInventory::PEARL + 1,
      // R561: a main slot is no slot of the Item Selection screen.
      MenuKind::Creative => PlayerInventory::HOTBAR.end,
      _ => PlayerInventory::MAIN.end,
    };
    let ok = match s {
      SlotRef::Player(i) => i < player_slots,
      SlotRef::Grid(i) => i < self.grid_cells(),
      SlotRef::GridResult => self.grid.is_some(),
      SlotRef::Container { target, index } => {
        target < self.container_count() && index < self.container_slots()
      }
      SlotRef::StonecutterInput | SlotRef::StonecutterOutput => {
        self.kind == MenuKind::Stonecutter
      }
      SlotRef::EnchantItem | SlotRef::EnchantLapis => {
        self.kind == MenuKind::EnchantingTable
      }
      SlotRef::FurnaceInput
      | SlotRef::FurnaceFuel
      | SlotRef::FurnaceOutput => matches!(self.kind, MenuKind::Furnace(_)),
      SlotRef::BrewBottle(i) => {
        self.kind == MenuKind::BrewingStand
          && i < crate::brewing_stand::BOTTLE_SLOTS
      }
      SlotRef::BrewIngredient | SlotRef::BrewFuel => {
        self.kind == MenuKind::BrewingStand
      }
      SlotRef::LoomFruit | SlotRef::LoomWings => {
        self.kind == MenuKind::WingLoom
      }
      SlotRef::WeaveBanner
      | SlotRef::WeaveDye
      | SlotRef::WeavePattern
      | SlotRef::WeaveResult => self.kind == MenuKind::Loom,
      SlotRef::AnvilLeft | SlotRef::AnvilRight | SlotRef::AnvilResult => {
        self.kind == MenuKind::Anvil
      }
      SlotRef::SmithTemplate
      | SlotRef::SmithBase
      | SlotRef::SmithAddition
      | SlotRef::SmithResult => self.kind == MenuKind::SmithingTable,
      SlotRef::GrindTop | SlotRef::GrindBottom | SlotRef::GrindResult => {
        self.kind == MenuKind::Grindstone
      }
      SlotRef::CartMap | SlotRef::CartOther | SlotRef::CartResult => {
        self.kind == MenuKind::CartographyTable
      }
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
      SlotRef::Player(i) => inv.slot(i).cloned(),
      SlotRef::Grid(i) => self.grid().cell(i).cloned(),
      SlotRef::GridResult => self.result.as_ref().map(|m| m.result.clone()),
      SlotRef::StonecutterInput => self.stonecut().input(),
      SlotRef::StonecutterOutput => self.stonecut_result(c),
      SlotRef::EnchantItem => self.enchant().item(),
      SlotRef::EnchantLapis => self.enchant().lapis(),
      SlotRef::GrindTop => self.pair().first().cloned(),
      SlotRef::GrindBottom => self.pair().second().cloned(),
      SlotRef::GrindResult => self.grind_result(c),
      SlotRef::CartMap => self.pair().first().cloned(),
      SlotRef::CartOther => self.pair().second().cloned(),
      SlotRef::CartResult => self.cart_result(c),
      // The chest of a boat is the menu's own copy (R568).
      SlotRef::Container { target, index } => match &self.boat {
        Some((_, chest)) => chest.slot(index).cloned(),
        None => self.container_ref(e, target).slot(index).cloned(),
      },
      SlotRef::FurnaceInput => self.furnace_ref(e).input.clone(),
      SlotRef::FurnaceFuel => self.furnace_ref(e).fuel.clone(),
      SlotRef::FurnaceOutput => self.furnace_ref(e).output.clone(),
      SlotRef::BrewBottle(i) => self.brewing_ref(e).bottles[i].clone(),
      SlotRef::BrewIngredient => self.brewing_ref(e).ingredient.clone(),
      SlotRef::BrewFuel => self.brewing_ref(e).fuel.clone(),
      SlotRef::LoomFruit => self.loom_ref(e).fruit.clone(),
      SlotRef::LoomWings => self.loom_ref(e).wings.clone(),
      SlotRef::WeaveBanner | SlotRef::WeaveDye | SlotRef::WeavePattern => {
        self.weave_ref().slot(s).cloned()
      }
      SlotRef::WeaveResult => self.weave_ref().result(c),
      SlotRef::AnvilLeft => self.anvil_ref().left().cloned(),
      SlotRef::AnvilRight => self.anvil_ref().right().cloned(),
      SlotRef::AnvilResult => self.anvil_result(c),
      SlotRef::SmithTemplate
      | SlotRef::SmithBase
      | SlotRef::SmithAddition => {
        self.smith().slot(s).cloned()
      }
      SlotRef::SmithResult => self.smith().result(c),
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
      SlotRef::EnchantItem => self.enchant_mut().set_item(v),
      SlotRef::EnchantLapis => self.enchant_mut().set_lapis(v),
      SlotRef::GrindTop | SlotRef::CartMap => {
        *self.pair_mut().first_mut() = v;
      }
      SlotRef::GrindBottom | SlotRef::CartOther => {
        *self.pair_mut().second_mut() = v;
      }
      SlotRef::GrindResult | SlotRef::CartResult => {
        panic!("the result is changed only by taking it")
      }
      SlotRef::Container { target, index } => {
        // The chest of a boat is the menu's own copy (R568).
        if let Some((_, chest)) = &mut self.boat {
          *chest.slot_mut(index) = v;
        } else {
          *self.container_mut(e, target).slot_mut(index) = v;
        }
      }
      SlotRef::FurnaceInput => self.furnace_mut(e).input = v,
      SlotRef::FurnaceFuel => self.furnace_mut(e).fuel = v,
      SlotRef::FurnaceOutput => self.furnace_mut(e).output = v,
      SlotRef::BrewBottle(i) => self.brewing_mut(e).bottles[i] = v,
      SlotRef::BrewIngredient => self.brewing_mut(e).ingredient = v,
      SlotRef::BrewFuel => self.brewing_mut(e).fuel = v,
      SlotRef::LoomFruit => self.loom_mut(e).fruit = v,
      SlotRef::LoomWings => self.loom_mut(e).wings = v,
      SlotRef::WeaveBanner | SlotRef::WeaveDye | SlotRef::WeavePattern => {
        *self.weave_mut().slot_mut(s) = v;
      }
      SlotRef::WeaveResult => {
        panic!("the result of the Loom is changed only by taking it")
      }
      SlotRef::AnvilLeft => *self.anvil_mut().left_mut() = v,
      SlotRef::AnvilRight => *self.anvil_mut().right_mut() = v,
      SlotRef::AnvilResult => {
        panic!("the anvil result is changed only by taking it")
      }
      SlotRef::SmithTemplate
      | SlotRef::SmithBase
      | SlotRef::SmithAddition => {
        *self.smith_mut().slot_mut(s) = v;
      }
      SlotRef::SmithResult => {
        panic!("the smithing result is changed only by taking it")
      }
    }
  }

  /// Whether `stack` may be put into slot `s` (Spec 12.4 slot rules).
  ///
  /// The Super Ender Pearl goes into every slot of the player but those of
  /// his armour, and into no slot of a block or a station, since what lies
  /// there has left him. Its own slot takes nothing else (R693, R694).
  pub(crate) fn accepts(
    &self,
    s: SlotRef,
    stack: &ItemStack,
    c: &Content,
  ) -> bool {
    if stack.is_super_pearl(c) {
      return matches!(
        s,
        SlotRef::Player(i) if !PlayerInventory::ARMOR.contains(&i)
      );
    }
    match s {
      // R733: no shulker box in a shulker box.
      SlotRef::Container { .. } if self.kind == MenuKind::ShulkerBox => {
        stack.may_lie_in(BlockKind::ShulkerBox, c)
      }
      SlotRef::Player(PlayerInventory::PEARL) => false,
      // A creature's head is worn in the head slot (R530).
      SlotRef::Player(i) if PlayerInventory::ARMOR.contains(&i) => stack
        .def(c)
        .worn_piece()
        .is_some_and(|piece| armor_slot(piece) == i),
      SlotRef::StonecutterInput => {
        !c.stonecutting_options(stack.item).is_empty()
      }
      SlotRef::EnchantItem => stack.takes_enchants(c),
      SlotRef::EnchantLapis => stack.def(c).kind == ItemKind::LapisLazuli,
      SlotRef::GridResult
      | SlotRef::FurnaceOutput
      | SlotRef::StonecutterOutput
      | SlotRef::AnvilResult
      | SlotRef::SmithResult
      | SlotRef::GrindResult
      | SlotRef::CartResult
      | SlotRef::LoomWings
      | SlotRef::WeaveResult => false,
      SlotRef::LoomFruit => WingLoom::is_fruit(stack, c),
      SlotRef::WeaveBanner => stack.banner_field(c).is_some(),
      SlotRef::WeaveDye => matches!(stack.def(c).kind, ItemKind::Dye(_)),
      SlotRef::WeavePattern => {
        matches!(stack.def(c).kind, ItemKind::BannerPattern(_))
      }
      SlotRef::CartMap => stack.def(c).kind == ItemKind::FilledMap,
      SlotRef::FurnaceFuel => stack.def(c).fuel_ticks > 0,
      SlotRef::BrewBottle(_) => {
        PotionForm::is_stand_bottle(stack.def(c).kind)
      }
      SlotRef::BrewIngredient => c.brewing.is_reagent(stack.def(c).kind),
      SlotRef::BrewFuel => stack.def(c).kind == ItemKind::BlazePowder,
      // The trim templates and the trim materials go in too (R566). The
      // Netherite Ingot is itself a trim material.
      SlotRef::SmithTemplate => matches!(
        stack.def(c).kind,
        ItemKind::NetheriteUpgradeSmithingTemplate
          | ItemKind::TrimTemplate(_)
      ),
      SlotRef::SmithAddition => {
        TrimMaterial::of_item(stack.def(c).kind).is_some()
      }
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
      SlotRef::EnchantItem => max.min(ENCHANT_ITEM_LIMIT),
      // A bottle slot holds one bottle, a glass bottle included (potion
      // spec, Brewing stand; R547).
      SlotRef::BrewBottle(_) => max.min(1),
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
        | SlotRef::AnvilResult
        | SlotRef::SmithResult
        | SlotRef::GrindResult
        | SlotRef::CartResult
        | SlotRef::LoomWings
        | SlotRef::WeaveResult
    )
  }

  /// What lies in the Loom and the pattern chosen in it, or None on another
  /// menu (R652).
  pub fn weave(&self) -> Option<&WeaveState> {
    self.weave.as_ref()
  }

  /// Has the window of a Loom begin with the row `row` of its patterns, or
  /// with the last that it can. Another menu stays as it is (R652).
  pub fn scroll_weave(&mut self, row: usize, c: &Content) {
    if let Some(weave) = &mut self.weave {
      weave.scroll_to(row, c);
    }
  }

  /// What lies in the Loom.
  ///
  /// # Panics
  ///
  /// When the menu is not a Loom.
  fn weave_ref(&self) -> &WeaveState {
    match &self.weave {
      Some(state) => state,
      None => panic!("a {:?} menu weaves nothing", self.kind),
    }
  }

  /// What lies in the Loom, for writing.
  ///
  /// # Panics
  ///
  /// When the menu is not a Loom.
  pub(crate) fn weave_mut(&mut self) -> &mut WeaveState {
    let kind = self.kind;
    match &mut self.weave {
      Some(state) => state,
      None => panic!("a {kind:?} menu weaves nothing"),
    }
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

  /// The offer `slot` (1 to 3) of the enchanting table, or `None` when
  /// it is blank, out of range, or the menu is not the table (Spec 7.9.2).
  pub fn enchant_offer(&self, slot: u8) -> Option<OfferPlan> {
    self.enchant.as_ref().and_then(|state| state.offer(slot))
  }

  /// The enchantment seed of the table, or `None` on another menu. A
  /// purchase moves it (Spec 7.9.2).
  pub fn enchant_seed(&self) -> Option<u64> {
    self.enchant.as_ref().map(EnchantState::seed)
  }

  /// The villager's trades shown by the trading screen, or `None` on
  /// another menu (Spec 7.11.5).
  pub fn trade_list(&self) -> Option<&TradeList> {
    self.trade.as_ref().map(|visit| &visit.list)
  }

  /// The visit to the villager of the trading screen, with the terms its
  /// prices come from, or `None` on another menu (R573).
  pub fn trade_visit(&self) -> Option<&TradeVisit> {
    self.trade.as_ref()
  }

  /// The visit of the trading screen, for writing.
  pub(crate) fn trade_mut(&mut self) -> Option<&mut TradeVisit> {
    self.trade.as_mut()
  }

  /// Takes the visit to the villager out of the menu, so the game can end
  /// it and write the trades back when the screen closes. `None` on another
  /// menu.
  pub fn take_trade(&mut self) -> Option<TradeVisit> {
    self.trade.take()
  }

  /// The enchanting table state, read only.
  ///
  /// # Panics
  ///
  /// When the menu is not the Enchanting Table.
  fn enchant(&self) -> &EnchantState {
    match &self.enchant {
      Some(state) => state,
      None => panic!("a {:?} menu has no enchanting state", self.kind),
    }
  }

  /// The enchanting table state, for writing.
  ///
  /// # Panics
  ///
  /// When the menu is not the Enchanting Table.
  pub(crate) fn enchant_mut(&mut self) -> &mut EnchantState {
    let kind = self.kind;
    match &mut self.enchant {
      Some(state) => state,
      None => panic!("a {kind:?} menu has no enchanting state"),
    }
  }

  /// The anvil's result for this menu: the plan's result stack, or `None`
  /// when nothing is offered or the menu is not an Anvil (Spec 7.7; R401).
  pub fn anvil_result(&self, c: &Content) -> Option<ItemStack> {
    self.anvil_plan(c).and_then(|plan| plan.result().cloned())
  }

  /// The anvil operation this menu offers: its cost and result (Spec
  /// 7.7.2, 7.7.3), or `None` when nothing is in the left slot or the
  /// menu is not an Anvil (R401). The game shows the cost (L5526) and
  /// pays it on the take (`ClickResult::levels`).
  pub fn anvil_plan(&self, c: &Content) -> Option<AnvilPlan> {
    let state = self.anvil.as_ref()?;
    let left = state.left()?;
    let name = state.name_for(left);
    plan_anvil(left, state.right(), &name, c)
  }

  /// The Grindstone's result for its two inputs, or `None` (Spec 7.8;
  /// R403).
  ///
  /// # Panics
  ///
  /// When the menu is neither a Grindstone nor a Cartography Table.
  pub(crate) fn grind_plan(&self, c: &Content) -> Option<GrindPlan> {
    let pair = self.pair();
    plan_grindstone(pair.first(), pair.second(), c)
  }

  /// The Grindstone's result item, or `None` (Spec 7.8; R403).
  fn grind_result(&self, c: &Content) -> Option<ItemStack> {
    self.grind_plan(c).map(|plan| plan.result().clone())
  }

  /// The copy a Cartography Table offers for its two inputs, or `None`
  /// (Spec L2867; R403).
  pub(crate) fn cart_plan(&self, c: &Content) -> Option<CartPlan> {
    let pair = self.pair();
    plan_cartography(pair.first(), pair.second(), c)
  }

  /// The Cartography Table's result item, or `None` (Spec L2867; R403).
  fn cart_result(&self, c: &Content) -> Option<ItemStack> {
    self.cart_plan(c).map(|plan| plan.result().clone())
  }

  /// The two inputs of a Grindstone or a Cartography Table, read only
  /// (R403).
  ///
  /// # Panics
  ///
  /// When the menu is neither a Grindstone nor a Cartography Table.
  fn pair(&self) -> &PairState {
    match &self.pair {
      Some(pair) => pair,
      None => panic!("a {:?} menu has no two inputs", self.kind),
    }
  }

  /// The two inputs of a Grindstone or a Cartography Table, for writing
  /// (R403).
  ///
  /// # Panics
  ///
  /// When the menu is neither a Grindstone nor a Cartography Table.
  pub(crate) fn pair_mut(&mut self) -> &mut PairState {
    let kind = self.kind;
    match &mut self.pair {
      Some(pair) => pair,
      None => panic!("a {kind:?} menu has no two inputs"),
    }
  }

  /// Types `name` into the anvil's name box (Spec 7.7.1; R401). The box
  /// reads the item's own name until this is called.
  ///
  /// # Panics
  ///
  /// When the menu is not an Anvil, or `name` is longer than 50
  /// characters (L5526).
  pub fn set_anvil_name(&mut self, name: &str) {
    self.anvil_mut().set_name(name);
  }

  /// The anvil state, read only.
  ///
  /// # Panics
  ///
  /// When the menu is not an Anvil.
  fn anvil_ref(&self) -> &AnvilState {
    match &self.anvil {
      Some(state) => state,
      None => panic!("a {:?} menu has no anvil state", self.kind),
    }
  }

  /// The anvil state, for writing.
  ///
  /// # Panics
  ///
  /// When the menu is not an Anvil.
  pub(crate) fn anvil_mut(&mut self) -> &mut AnvilState {
    let kind = self.kind;
    match &mut self.anvil {
      Some(state) => state,
      None => panic!("a {kind:?} menu has no anvil state"),
    }
  }

  /// The smithing table state, read only.
  ///
  /// # Panics
  ///
  /// When the menu is not a Smithing Table.
  fn smith(&self) -> &SmithState {
    match &self.smith {
      Some(state) => state,
      None => panic!("a {:?} menu has no smithing state", self.kind),
    }
  }

  /// The smithing table state, for writing.
  ///
  /// # Panics
  ///
  /// When the menu is not a Smithing Table.
  pub(crate) fn smith_mut(&mut self) -> &mut SmithState {
    let kind = self.kind;
    match &mut self.smith {
      Some(state) => state,
      None => panic!("a {kind:?} menu has no smithing state"),
    }
  }

  /// The upgrade a Smithing Table menu offers, or `None` on another menu
  /// (Spec 7.5; R401).
  pub(crate) fn smith_result(&self, c: &Content) -> Option<ItemStack> {
    self.smith.as_ref().and_then(|state| state.result(c))
  }

  /// The current crafting match.
  pub(crate) fn result(&self) -> Option<CraftMatch> {
    self.result.clone()
  }

  /// Recomputes the crafting output from the grid.
  pub(crate) fn refresh(&mut self, c: &Content) {
    self.result = self.grid.as_ref().and_then(|g| g.find_match(c));
    if let Some(enchant) = &mut self.enchant {
      enchant.refresh(c);
    }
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
        self.furnace_ref(e).output.as_ref().map_or(0, |o| o.count)
      }
      _ => 0,
    }
  }

  /// The brewing stand this menu shows, for writing (R402).
  ///
  /// # Panics
  ///
  /// When this is not a brewing stand menu or its block holds no stand.
  pub(crate) fn brewing_mut<'e>(
    &self,
    e: &'e mut BlockEntities,
  ) -> &'e mut BrewingStand {
    let pos = self.brewing_target();
    match e.get_mut(pos) {
      Some(BlockEntity::BrewingStand(stand)) => stand,
      _ => panic!("no brewing stand block entity at {pos:?}"),
    }
  }

  /// The brewing stand this menu shows, read only (R402).
  ///
  /// # Panics
  ///
  /// When this is not a brewing stand menu or its block holds no stand.
  fn brewing_ref<'e>(&self, e: &'e BlockEntities) -> &'e BrewingStand {
    let pos = self.brewing_target();
    match e.get(pos) {
      Some(BlockEntity::BrewingStand(stand)) => stand,
      _ => panic!("no brewing stand block entity at {pos:?}"),
    }
  }

  /// The position of the brewing stand this menu shows (R402).
  ///
  /// # Panics
  ///
  /// When this is not a brewing stand menu.
  fn brewing_target(&self) -> BlockPos {
    match self.kind {
      MenuKind::BrewingStand => self.targets[0],
      kind => panic!("a {kind:?} menu shows no brewing stand"),
    }
  }

  /// The Wing Loom this menu shows, for writing (R601).
  ///
  /// # Panics
  ///
  /// When this is not a Wing Loom menu or its block holds no loom.
  fn loom_mut<'e>(&self, e: &'e mut BlockEntities) -> &'e mut WingLoom {
    let pos = self.loom_target();
    match e.get_mut(pos) {
      Some(BlockEntity::WingLoom(loom)) => loom,
      _ => panic!("no wing loom block entity at {pos:?}"),
    }
  }

  /// The Wing Loom this menu shows, read only (R601).
  ///
  /// # Panics
  ///
  /// When this is not a Wing Loom menu or its block holds no loom.
  fn loom_ref<'e>(&self, e: &'e BlockEntities) -> &'e WingLoom {
    let pos = self.loom_target();
    match e.get(pos) {
      Some(BlockEntity::WingLoom(loom)) => loom,
      _ => panic!("no wing loom block entity at {pos:?}"),
    }
  }

  /// The position of the Wing Loom this menu shows (R601).
  ///
  /// # Panics
  ///
  /// When this is not a Wing Loom menu.
  fn loom_target(&self) -> BlockPos {
    match self.kind {
      MenuKind::WingLoom => self.targets[0],
      kind => panic!("a {kind:?} menu shows no wing loom"),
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

  /// The container of target `target` of this menu: a chest's, or a
  /// Dispenser's, Dropper's, or Crafter's grid (R307).
  fn container_ref<'e>(
    &self,
    e: &'e BlockEntities,
    target: usize,
  ) -> &'e Container {
    let pos = self.targets[target];
    match e.get(pos).and_then(BlockEntity::container) {
      Some(container) => container,
      None => panic!("no container block entity at {pos:?}"),
    }
  }

  /// The container of target `target` of this menu, for writing (R307).
  fn container_mut<'e>(
    &self,
    e: &'e mut BlockEntities,
    target: usize,
  ) -> &'e mut Container {
    let pos = self.targets[target];
    match e.get_mut(pos).and_then(BlockEntity::container_mut) {
      Some(container) => container,
      None => panic!("no container block entity at {pos:?}"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Profession;
  use haiku_content::{TradeSwitches, VillagerType};
  use haiku_core::EntityId;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, Enchantment, ItemKind, ToolKind, ToolMaterial,
  };

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn spec_12_4_inventory_menu_slots() {
    let slots = Menu::inventory().slots();
    assert_eq!(slots.len(), 1 + 4 + 4 + 27 + 9 + 2);
    assert_eq!(slots[0], SlotRef::GridResult);
    assert_eq!(slots[1], SlotRef::Grid(0));
    assert_eq!(slots[5], SlotRef::Player(36));
    assert_eq!(slots[9], SlotRef::Player(9));
    assert_eq!(slots[36], SlotRef::Player(0));
    assert_eq!(slots[45], SlotRef::Player(40));
    assert_eq!(slots[46], SlotRef::Player(41), "beside it (R694)");
  }

  /// The Super Ender Pearl.
  fn super_pearl() -> ItemStack {
    ItemStack::of(ItemKind::SuperEnderPearl, 1, content())
  }

  #[test]
  fn r694_only_the_inventory_has_the_slot_of_the_super_pearl() {
    let own = SlotRef::Player(PlayerInventory::PEARL);
    let at = BlockPos::new(0, 64, 0);
    assert!(Menu::inventory().slots().contains(&own));
    let others = [
      Menu::creative(),
      Menu::crafting_table(),
      Menu::chest(vec![at]),
      Menu::shulker_box(at),
      Menu::anvil(at),
      Menu::hopper(at),
    ];
    for menu in others {
      assert!(!menu.slots().contains(&own), "{:?}", menu.kind);
    }
  }

  #[test]
  fn r694_its_slot_takes_the_super_pearl_and_nothing_else() {
    let c = content();
    let m = Menu::inventory();
    let own = SlotRef::Player(PlayerInventory::PEARL);
    assert!(m.accepts(own, &super_pearl(), c));
    assert_eq!(m.limit(own, &super_pearl(), c), 1);
    for kind in [ItemKind::EnderPearl, ItemKind::Stick, ItemKind::Shield] {
      assert!(!m.accepts(own, &ItemStack::of(kind, 1, c), c), "{kind:?}");
    }
  }

  #[test]
  fn r693_no_slot_but_those_of_the_player_takes_the_super_pearl() {
    let c = content();
    let at = BlockPos::new(0, 64, 0);
    let pearl = super_pearl();
    let menus = [
      Menu::inventory(),
      Menu::creative(),
      Menu::crafting_table(),
      Menu::stonecutter(),
      Menu::loom(),
      Menu::brewing_stand(at),
      Menu::wing_loom(at),
      Menu::enchanting(15, 1),
      Menu::furnace(CookingStation::Furnace, at),
      Menu::chest(vec![at, at]),
      Menu::barrel(at),
      Menu::provisions(at),
      Menu::shulker_box(at),
      Menu::boat_chest(EntityId(7), Container::new(CHEST_SLOTS)),
      Menu::block_grid(BlockKind::Dispenser, at),
      Menu::block_grid(BlockKind::Dropper, at),
      Menu::block_grid(BlockKind::Crafter, at),
      Menu::hopper(at),
      Menu::anvil(at),
      Menu::smithing_table(at),
      Menu::grindstone(),
      Menu::cartography_table(),
    ];
    for menu in menus {
      for slot in menu.slots() {
        let his = match slot {
          SlotRef::Player(i) => !PlayerInventory::ARMOR.contains(&i),
          _ => false,
        };
        let takes = menu.accepts(slot, &pearl, c);
        assert_eq!(takes, his, "{slot:?} of {:?}", menu.kind);
      }
    }
  }

  #[test]
  fn r693_closing_a_screen_never_drops_the_super_pearl() {
    let c = content();
    let mut inv = PlayerInventory::new();
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(ItemStack::of(ItemKind::Bone, 64, c));
    }
    let mut m = Menu::crafting_table();
    m.cursor = Some(super_pearl());
    assert!(m.close(&mut inv, c).is_empty());
    assert_eq!(inv.slot(PlayerInventory::PEARL), Some(&super_pearl()));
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
  fn r237_a_shulker_box_screen_has_27_slots_and_three_rows() {
    let p = BlockPos::new(0, 64, 0);
    let menu = Menu::shulker_box(p);
    assert_eq!(menu.kind, MenuKind::ShulkerBox);
    assert_eq!(menu.targets, vec![p]);
    let slots = menu.slots();
    assert_eq!(slots.len(), 27 + 36);
    assert_eq!(slots[0], SlotRef::Container { target: 0, index: 0 });
    assert_eq!(slots[26], SlotRef::Container { target: 0, index: 26 });
  }

  #[test]
  fn r733_a_shulker_box_takes_no_shulker_box() {
    let c = Content::get();
    let at = BlockPos::new(0, 64, 0);
    let plain = ItemKind::Block(BlockKind::ShulkerBox);
    let dyed = BlockKind::DyedShulkerBox(haiku_content::DyeColor::Lime);
    let inside = SlotRef::Container { target: 0, index: 3 };
    let of = |kind: ItemKind| ItemStack::of(kind, 1, c);
    for kind in [plain, ItemKind::Block(dyed)] {
      let menu = Menu::shulker_box(at);
      assert!(!menu.accepts(inside, &of(kind), c), "{kind:?}");
      // His own slots take it, and so does a chest.
      assert!(menu.accepts(SlotRef::Player(4), &of(kind), c));
      assert!(Menu::chest(vec![at]).accepts(inside, &of(kind), c));
    }
    let stick = of(ItemKind::Stick);
    assert!(Menu::shulker_box(at).accepts(inside, &stick, c));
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
  #[should_panic(expected = "no container block entity")]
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

  #[test]
  fn r402_the_brewing_stand_has_five_slots_and_its_own_accept_rules() {
    use haiku_content::{PotionBase, PotionTier, PotionType};
    let c = content();
    let mut e = BlockEntities::new();
    let pos = BlockPos::new(3, 64, 3);
    e.insert(pos, BlockEntity::BrewingStand(Box::default()));
    let m = Menu::brewing_stand(pos);
    let slots = m.slots();
    assert_eq!(slots.len(), 5 + 36, "three bottles, reagent, fuel");
    assert_eq!(slots[0], SlotRef::BrewBottle(0));
    assert_eq!(slots[3], SlotRef::BrewIngredient);
    assert_eq!(slots[4], SlotRef::BrewFuel);
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let potion = ItemStack::of(ItemKind::Potion, 1, c).with_potion(water, c);
    assert!(m.accepts(SlotRef::BrewBottle(1), &potion, c));
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert!(!m.accepts(SlotRef::BrewBottle(1), &stick, c), "no potion");
    let sugar = ItemStack::of(ItemKind::Sugar, 4, c);
    assert!(m.accepts(SlotRef::BrewIngredient, &sugar, c));
    assert!(!m.accepts(SlotRef::BrewIngredient, &stick, c), "no reagent");
    let powder = ItemStack::of(ItemKind::BlazePowder, 1, c);
    assert!(m.accepts(SlotRef::BrewFuel, &powder, c));
    assert!(!m.accepts(SlotRef::BrewFuel, &sugar, c), "fuel is powder");
  }

  #[test]
  fn r601_the_loom_has_a_fruit_slot_and_a_wings_slot_that_only_gives() {
    use haiku_content::FoodKind;
    let c = content();
    let pos = BlockPos::new(3, 64, 3);
    let m = Menu::wing_loom(pos);
    assert_eq!(m.kind, MenuKind::WingLoom);
    assert_eq!(m.targets, vec![pos]);
    let slots = m.slots();
    assert_eq!(slots.len(), 2 + 36, "the fruit, the wings");
    assert_eq!(slots[..2], [SlotRef::LoomFruit, SlotRef::LoomWings]);
    let fruit =
      ItemStack::of(ItemKind::Food(FoodKind::ChorusFruit), 64, c);
    assert!(m.accepts(SlotRef::LoomFruit, &fruit, c));
    assert_eq!(m.limit(SlotRef::LoomFruit, &fruit, c), 64);
    let wings = ItemStack::of(ItemKind::Elytra, 1, c);
    assert!(!m.accepts(SlotRef::LoomFruit, &wings, c), "fruit only");
    assert!(!m.accepts(SlotRef::LoomWings, &wings, c), "it only gives");
    assert!(!m.accepts(SlotRef::LoomWings, &fruit, c));
    assert!(m.is_output(SlotRef::LoomWings));
    assert!(!m.is_output(SlotRef::LoomFruit));
  }

  #[test]
  fn r547_a_bottle_slot_takes_a_glass_bottle_and_no_arrow() {
    let c = content();
    let pos = BlockPos::new(3, 64, 3);
    let m = Menu::brewing_stand(pos);
    let glass = ItemStack::of(ItemKind::GlassBottle, 4, c);
    assert!(m.accepts(SlotRef::BrewBottle(0), &glass, c), "spec slots 0-2");
    assert_eq!(m.limit(SlotRef::BrewBottle(0), &glass, c), 1, "one bottle");
    let arrow = ItemStack::of(ItemKind::TippedArrow, 8, c);
    assert!(!m.accepts(SlotRef::BrewBottle(0), &arrow, c), "no arrows");
  }

  #[test]
  fn r333_the_table_slots_are_the_item_and_the_lapis() {
    // [L5525] the table has an item slot and a Lapis Lazuli slot.
    let slots = Menu::enchanting(0, 1).slots();
    assert_eq!(slots.len(), 2 + 36);
    assert_eq!(slots[0], SlotRef::EnchantItem);
    assert_eq!(slots[1], SlotRef::EnchantLapis);
    assert!(!slots.contains(&SlotRef::StonecutterInput));
  }

  #[test]
  fn r333_the_item_slot_takes_one_enchantable_item() {
    // [L2378][L3080] an item with an enchantability rating, one of them.
    let c = content();
    let m = Menu::enchanting(15, 1);
    let sword = ItemStack::of(
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      1,
      c,
    );
    assert!(m.accepts(SlotRef::EnchantItem, &sword, c));
    let pair = ItemStack { count: 2, ..sword.clone() };
    assert!(!m.accepts(SlotRef::EnchantItem, &pair, c), "a stack of two");
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert!(!m.accepts(SlotRef::EnchantItem, &stick, c), "no rating");
    // [L2378] the shield has no enchantability value (its own note).
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    assert!(!m.accepts(SlotRef::EnchantItem, &shield, c), "no rating");
    let enchanted =
      sword.clone().with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    assert!(!m.accepts(SlotRef::EnchantItem, &enchanted, c));
    assert_eq!(m.limit(SlotRef::EnchantItem, &sword, c), 1);
  }

  #[test]
  fn r333_the_lapis_slot_takes_lapis_only() {
    // [L3086] the lapis slot takes Lapis Lazuli and nothing else.
    let c = content();
    let m = Menu::enchanting(0, 1);
    let lapis = ItemStack::of(ItemKind::LapisLazuli, 3, c);
    assert!(m.accepts(SlotRef::EnchantLapis, &lapis, c));
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert!(!m.accepts(SlotRef::EnchantLapis, &stick, c));
    let sword = ItemStack::of(
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      1,
      c,
    );
    assert!(!m.accepts(SlotRef::EnchantLapis, &sword, c));
  }

  #[test]
  fn r333_the_table_is_not_an_output() {
    let m = Menu::enchanting(0, 1);
    assert!(!m.is_output(SlotRef::EnchantItem));
    assert!(!m.is_output(SlotRef::EnchantLapis));
  }

  #[test]
  fn r333_closing_returns_the_item_and_the_lapis() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let mut m = Menu::enchanting(0, 1);
    m.write(
      SlotRef::EnchantItem,
      &mut inv,
      &mut BlockEntities::new(),
      Some(ItemStack::of(ItemKind::Book, 1, c)),
    );
    m.write(
      SlotRef::EnchantLapis,
      &mut inv,
      &mut BlockEntities::new(),
      Some(ItemStack::of(ItemKind::LapisLazuli, 2, c)),
    );
    assert!(m.close(&mut inv, c).is_empty());
    assert_eq!(inv.count(c.items.id(ItemKind::Book)), 1);
    assert_eq!(inv.count(c.items.id(ItemKind::LapisLazuli)), 2);
  }

  #[test]
  fn r333_a_menu_without_a_table_has_no_offers() {
    assert_eq!(Menu::crafting_table().enchant_offer(1), None);
    assert_eq!(Menu::crafting_table().enchant_seed(), None);
    assert_eq!(Menu::enchanting(0, 1).enchant_seed(), Some(1));
  }

  #[test]
  fn r307_a_dispenser_dropper_and_crafter_screen_has_a_nine_slot_grid() {
    let p = BlockPos::new(0, 64, 0);
    for (block, kind) in [
      (BlockKind::Dispenser, MenuKind::Dispenser),
      (BlockKind::Dropper, MenuKind::Dropper),
      (BlockKind::Crafter, MenuKind::Crafter),
    ] {
      let m = Menu::block_grid(block, p);
      assert_eq!(m.kind, kind, "{block:?}");
      let slots = m.slots();
      let grid = SlotRef::Container { target: 0, index: 8 };
      assert!(slots.contains(&grid), "{block:?} has a ninth slot");
      let beyond = SlotRef::Container { target: 0, index: 9 };
      assert!(!slots.contains(&beyond), "{block:?} has nine slots only");
      // Nine grid slots, then the 27 main and 9 hotbar player slots.
      assert_eq!(slots.len(), 9 + 27 + 9, "{block:?}");
    }
  }

  #[test]
  fn r307_a_crafter_screen_reads_and_writes_its_grid() {
    let c = content();
    let p = BlockPos::new(2, 64, 2);
    let mut e = BlockEntities::new();
    e.insert(p, BlockEntity::empty_for(BlockKind::Crafter).expect("grid"));
    let mut m = Menu::block_grid(BlockKind::Crafter, p);
    let mut inv = PlayerInventory::new();
    let slot = SlotRef::Container { target: 0, index: 4 };
    let three = ItemStack::of(ItemKind::Stick, 3, c);
    m.write(slot, &mut inv, &mut e, Some(three));
    assert_eq!(m.read(slot, &inv, &e, c).map(|s| s.count), Some(3));
    let Some(BlockEntity::Crafter(grid)) = e.get(p) else {
      panic!("the crafter's grid");
    };
    assert_eq!(grid.slot(4).map(|s| s.count), Some(3));
  }

  #[test]
  #[should_panic(expected = "has no 3 by 3 screen")]
  fn r307_a_chest_has_no_block_grid_screen() {
    Menu::block_grid(BlockKind::Chest, BlockPos::new(0, 0, 0));
  }

  #[test]
  fn r308_a_hopper_screen_has_one_row_of_five_slots() {
    let m = Menu::hopper(BlockPos::new(1, 64, 1));
    assert_eq!(m.kind, MenuKind::Hopper);
    assert_eq!(m.targets, vec![BlockPos::new(1, 64, 1)]);
    let slots = m.slots();
    assert!(slots.contains(&SlotRef::Container { target: 0, index: 4 }));
    let beyond = SlotRef::Container { target: 0, index: 5 };
    assert!(!slots.contains(&beyond), "a hopper has five slots only");
    // Five hopper slots, then the 27 main and 9 hotbar player slots.
    assert_eq!(slots.len(), 5 + 27 + 9);
  }

  #[test]
  fn r308_a_hopper_screen_reads_and_writes_its_store() {
    let c = content();
    let p = BlockPos::new(3, 64, 3);
    let mut e = BlockEntities::new();
    e.insert(p, BlockEntity::empty_for(BlockKind::Hopper).expect("store"));
    let m = Menu::hopper(p);
    let inv = PlayerInventory::new();
    let slot = SlotRef::Container { target: 0, index: 2 };
    let stick = ItemStack::of(haiku_content::ItemKind::Stick, 4, c);
    assert_eq!(m.stack(slot, &inv, &e, c), None);
    let Some(BlockEntity::Hopper(hopper)) = e.get_mut(p) else {
      panic!("the hopper keeps its store");
    };
    *hopper.store_mut().slot_mut(2) = Some(stick.clone());
    assert_eq!(m.stack(slot, &inv, &e, c), Some(stick));
  }

  /// The terms of a stranger in the plains, and a new Armorer there.
  fn armorer() -> (TradeList, TradeTerms) {
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    let list = TradeList::new(
      Profession::Armorer,
      terms.home,
      terms.switches,
      content(),
      &mut Rng::new(1),
    );
    (list, terms)
  }

  #[test]
  fn r431_the_trading_menu_shows_only_the_player_slots() {
    // [L5539] The offers are not slots, so only the player's slots show.
    let (list, terms) = armorer();
    let menu = Menu::trading(EntityId(3), list, terms);
    assert_eq!(menu.kind, MenuKind::Trading);
    assert!(menu.slots().iter().all(|s| matches!(s, SlotRef::Player(_))));
    assert_eq!(menu.trade_list().map(TradeList::level), Some(1));
    assert_eq!(menu.trade_visit().map(|visit| visit.terms), Some(terms));
  }

  #[test]
  fn r431_taking_the_trades_gives_back_the_villager() {
    // The game writes the trades back when the screen closes (R431).
    let (list, terms) = armorer();
    let mut menu = Menu::trading(EntityId(3), list.clone(), terms);
    let visit = TradeVisit::new(EntityId(3), list, terms);
    assert_eq!(menu.take_trade(), Some(visit));
    assert!(menu.trade_list().is_none());
    assert_eq!(menu.take_trade(), None);
  }

  #[test]
  fn r535_the_provisions_screen_has_27_slots_and_its_own_kind() {
    let p = BlockPos::new(3, 20, 4);
    let menu = Menu::provisions(p);
    assert_eq!(menu.kind, MenuKind::Provisions);
    assert_eq!(menu.targets, vec![p]);
    assert_eq!(menu.slots().len(), 27 + 36);
    assert_eq!(
      menu.slots()[26],
      SlotRef::Container { target: 0, index: 26 }
    );
  }

  #[test]
  fn r561_the_creative_menu_shows_the_nine_hotbar_slots_only() {
    let menu = Menu::creative();
    assert_eq!(menu.kind, MenuKind::Creative);
    assert_eq!(menu.cursor, None);
    assert!(menu.targets.is_empty(), "it shows no block");
    let hotbar: Vec<SlotRef> =
      PlayerInventory::HOTBAR.map(SlotRef::Player).collect();
    assert_eq!(hotbar.len(), 9);
    assert_eq!(menu.slots(), hotbar);
  }

  #[test]
  fn r561_the_hotbar_slots_of_the_creative_menu_read_the_inventory() {
    let c = content();
    let menu = Menu::creative();
    let mut inv = PlayerInventory::new();
    let e = BlockEntities::new();
    *inv.slot_mut(8) = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let last = menu.stack(SlotRef::Player(8), &inv, &e, c);
    assert_eq!(last.map(|s| s.count), Some(5));
    assert_eq!(menu.stack(SlotRef::Player(0), &inv, &e, c), None);
  }

  #[test]
  #[should_panic(expected = "is not a slot of the Creative menu")]
  fn r561_a_main_slot_is_no_slot_of_the_creative_menu() {
    let menu = Menu::creative();
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    menu.stack(SlotRef::Player(9), &inv, &e, content());
  }

  #[test]
  fn r561_closing_the_creative_menu_returns_the_carried_stack() {
    let c = content();
    let mut menu = Menu::creative();
    let mut inv = PlayerInventory::new();
    menu.cursor = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let rest = menu.close(&mut inv, c);
    assert!(rest.is_empty(), "the stack fits the empty inventory");
    assert_eq!(menu.cursor, None);
    assert_eq!(inv.slot(0).map(|s| s.count), Some(5));
  }

  #[test]
  fn r568_the_chest_of_a_boat_is_a_chest_screen_the_menu_holds() {
    let c = content();
    let boat = EntityId(7);
    let mut chest = Container::new(27);
    *chest.slot_mut(3) = Some(ItemStack::of(ItemKind::Diamond, 5, c));
    let mut menu = Menu::boat_chest(boat, chest);
    assert_eq!(menu.kind, MenuKind::Chest { rows: 3 });
    assert!(menu.targets.is_empty(), "no block is behind it");
    let slots = menu.slots();
    assert_eq!(slots.len(), 27 + 36);
    assert_eq!(slots[26], SlotRef::Container { target: 0, index: 26 });
    // The store of block entities stays empty: nothing is read from it.
    let mut inv = PlayerInventory::new();
    let mut e = BlockEntities::new();
    let mut rng = Rng::new(1);
    let from = SlotRef::Container {
      target: 0,
      index: 3,
    };
    let held = menu.stack(from, &inv, &e, c).expect("the diamonds");
    assert_eq!(held.count, 5);
    menu.click(ClickAction::QuickMove(from), &mut inv, &mut e, c, &mut rng);
    let moved: u32 = (0..PlayerInventory::MAIN.end)
      .filter_map(|i| inv.slot(i))
      .map(|stack| u32::from(stack.count))
      .sum();
    assert_eq!(moved, 5, "a shift-click moves them to the player");
    // A stack put down from the cursor lands in the menu's copy.
    menu.cursor = Some(ItemStack::of(ItemKind::Stick, 2, c));
    let to = SlotRef::Container {
      target: 0,
      index: 0,
    };
    menu.click(ClickAction::Primary(to), &mut inv, &mut e, c, &mut rng);
    assert!(menu.cursor.is_none());
    let (id, copy) = menu.boat_chest_view().expect("a boat's chest");
    assert_eq!(id, boat);
    assert!(copy.slot(3).is_none(), "the diamonds left the chest");
    assert_eq!(copy.slot(0).map(|stack| stack.count), Some(2));
    let block = Menu::chest(vec![BlockPos::new(0, 64, 0)]);
    assert!(block.boat_chest_view().is_none(), "a chest block has none");
  }
}
