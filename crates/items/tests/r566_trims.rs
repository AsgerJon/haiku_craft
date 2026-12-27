//! Armour trims on the smithing table, through the menu (elytra spec,
//! "Armor trims" and "Addition: trims on elytra"; Spec 7.5, L2948; R566):
//! what each input slot takes, what the result slot offers, and what a
//! take uses up. The rules of the result itself are tested beside
//! `SmithState`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, ArmorTrim, Content, ItemKind, TrimMaterial,
  TrimPattern,
};
use haiku_core::{BlockPos, Rgb, Rng};
use haiku_items::{
  BlockEntities, ClickAction, ItemStack, Menu, PlayerInventory, SlotRef,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An open smithing table with the player's slots beside it.
struct Bench {
  /// The smithing table screen.
  menu: Menu,
  /// The player's inventory.
  inv: PlayerInventory,
  /// The block entities, of which the screen uses none.
  blocks: BlockEntities,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Bench {
  /// An empty table and an inventory that holds `stacks` from slot 0 on.
  fn with(stacks: Vec<ItemStack>) -> Bench {
    let mut inv = PlayerInventory::new();
    for (i, stack) in stacks.into_iter().enumerate() {
      *inv.slot_mut(i) = Some(stack);
    }
    Bench {
      menu: Menu::smithing_table(BlockPos::new(0, 64, 0)),
      inv,
      blocks: BlockEntities::new(),
    }
  }

  /// Applies one gesture.
  fn click(&mut self, action: ClickAction) {
    let mut rng = Rng::new(1);
    self.menu.click(
      action,
      &mut self.inv,
      &mut self.blocks,
      content(),
      &mut rng,
    );
  }

  /// Shift-clicks each of the first `n` player slots.
  fn shift_in(&mut self, n: usize) {
    for slot in 0..n {
      self.click(ClickAction::QuickMove(SlotRef::Player(slot)));
    }
  }

  /// What slot `s` shows.
  fn shows(&self, s: SlotRef) -> Option<ItemStack> {
    self.menu.stack(s, &self.inv, &self.blocks, content())
  }

  /// How many items slot `s` shows, or None when it is empty.
  fn count(&self, s: SlotRef) -> Option<u8> {
    self.shows(s).map(|stack| stack.count)
  }
}

/// The shared catalog.
fn content() -> &'static Content {
  Content::get()
}

/// `n` items of `kind`.
fn stack(kind: ItemKind, n: u8) -> ItemStack {
  ItemStack::of(kind, n, content())
}

/// `n` smithing templates of `pattern`.
fn templates(pattern: TrimPattern, n: u8) -> ItemStack {
  stack(ItemKind::TrimTemplate(pattern), n)
}

/// One fresh iron chestplate.
fn iron_chestplate() -> ItemStack {
  stack(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron), 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r566_a_shift_click_sends_each_input_to_its_own_slot() {
  let mut bench = Bench::with(vec![
    stack(ItemKind::Redstone, 3),
    iron_chestplate(),
    templates(TrimPattern::Sentry, 2),
  ]);
  bench.shift_in(3);
  assert_eq!(bench.count(SlotRef::SmithTemplate), Some(2), "templates");
  assert_eq!(bench.count(SlotRef::SmithBase), Some(1), "the armour");
  assert_eq!(bench.count(SlotRef::SmithAddition), Some(3), "the dust");
  let offered = bench
    .shows(SlotRef::SmithResult)
    .expect("the three inputs give a trim");
  assert_eq!(
    offered.trim,
    Some(ArmorTrim {
      pattern: TrimPattern::Sentry,
      material: TrimMaterial::Redstone,
    })
  );
  assert_eq!(offered.item, iron_chestplate().item);
}

#[test]
fn r566_taking_the_result_uses_up_one_of_each_input() {
  let mut bench = Bench::with(vec![
    templates(TrimPattern::Sentry, 2),
    iron_chestplate(),
    stack(ItemKind::Redstone, 3),
  ]);
  bench.shift_in(3);
  bench.click(ClickAction::Primary(SlotRef::SmithResult));
  let held = bench.menu.cursor.clone().expect("the trimmed piece");
  assert_eq!(held.count, 1, "a single copy");
  assert_eq!(
    held.trim,
    Some(ArmorTrim {
      pattern: TrimPattern::Sentry,
      material: TrimMaterial::Redstone,
    })
  );
  assert_eq!(bench.count(SlotRef::SmithTemplate), Some(1), "one used");
  assert_eq!(bench.count(SlotRef::SmithBase), None, "the base is used");
  assert_eq!(bench.count(SlotRef::SmithAddition), Some(2), "one used");
  assert_eq!(bench.shows(SlotRef::SmithResult), None, "no base is left");
}

#[test]
fn r566_a_trimmed_piece_put_back_with_the_same_inputs_gives_nothing() {
  let mut bench = Bench::with(vec![
    templates(TrimPattern::Eye, 2),
    iron_chestplate(),
    stack(ItemKind::Diamond, 2),
  ]);
  bench.shift_in(3);
  bench.click(ClickAction::Primary(SlotRef::SmithResult));
  // The piece on the cursor goes back into the base slot.
  bench.click(ClickAction::Primary(SlotRef::SmithBase));
  assert_eq!(bench.count(SlotRef::SmithBase), Some(1), "put back");
  assert_eq!(
    bench.shows(SlotRef::SmithResult),
    None,
    "the base already has exactly that trim"
  );
}

#[test]
fn r566_the_input_slots_refuse_what_is_not_theirs() {
  let mut bench = Bench::with(vec![stack(ItemKind::Stick, 4)]);
  bench.click(ClickAction::Primary(SlotRef::Player(0)));
  bench.click(ClickAction::Primary(SlotRef::SmithTemplate));
  assert_eq!(bench.count(SlotRef::SmithTemplate), None, "no template");
  bench.click(ClickAction::Primary(SlotRef::SmithAddition));
  assert_eq!(bench.count(SlotRef::SmithAddition), None, "no material");
  let held = bench.menu.cursor.clone().expect("the sticks stay held");
  assert_eq!(held.count, 4);
}

#[test]
fn r566_every_template_and_every_material_fit_their_slots() {
  for pattern in TrimPattern::ALL {
    let mut bench = Bench::with(vec![templates(pattern, 1)]);
    bench.click(ClickAction::Primary(SlotRef::Player(0)));
    bench.click(ClickAction::Primary(SlotRef::SmithTemplate));
    assert_eq!(bench.count(SlotRef::SmithTemplate), Some(1), "{pattern:?}");
  }
  for material in TrimMaterial::ALL {
    let mut bench = Bench::with(vec![stack(material.item(), 1)]);
    bench.click(ClickAction::Primary(SlotRef::Player(0)));
    bench.click(ClickAction::Primary(SlotRef::SmithAddition));
    assert_eq!(
      bench.count(SlotRef::SmithAddition),
      Some(1),
      "{material:?}"
    );
  }
  let upgrade = ItemKind::NetheriteUpgradeSmithingTemplate;
  let mut bench = Bench::with(vec![stack(upgrade, 1)]);
  bench.click(ClickAction::Primary(SlotRef::Player(0)));
  bench.click(ClickAction::Primary(SlotRef::SmithTemplate));
  assert_eq!(bench.count(SlotRef::SmithTemplate), Some(1), "as before");
}

#[test]
fn r566_dyed_wings_take_a_trim_and_keep_their_colour() {
  let c = content();
  let colour = Rgb::from_hex(0x3AB3DA);
  let wings = stack(ItemKind::Elytra, 1).with_dyed(colour, c);
  let mut bench = Bench::with(vec![
    templates(TrimPattern::Flow, 1),
    wings,
    stack(ItemKind::ResinBrick, 1),
  ]);
  bench.shift_in(3);
  bench.click(ClickAction::QuickMove(SlotRef::SmithResult));
  let wings_id = stack(ItemKind::Elytra, 1).item;
  let slot = bench.inv.find(wings_id).expect("the wings came back");
  let back = bench.inv.slot(slot).expect("a stack").clone();
  assert_eq!(back.dyed, Some(colour), "the colour is kept");
  assert_eq!(
    back.trim,
    Some(ArmorTrim {
      pattern: TrimPattern::Flow,
      material: TrimMaterial::Resin,
    })
  );
  for input in [
    SlotRef::SmithTemplate,
    SlotRef::SmithBase,
    SlotRef::SmithAddition,
  ] {
    assert_eq!(bench.count(input), None, "{input:?} is used up");
  }
}
