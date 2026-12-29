//! Dyeing leather armour and the Elytra in a crafting grid (elytra spec,
//! "Leather armor dyeing (vanilla)" and "Addition: dyeable elytra"; R565):
//! the recipe match and its refusals, the colour mix, what the craft keeps
//! and what it uses up, in the grid and through the menu.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  mix_dye_colors, ArmorMaterial, ArmorPiece, ArmorTrim, Content, DyeColor,
  Enchantment, ItemKind, Recipe, TrimMaterial, TrimPattern,
};
use haiku_core::{Rgb, Rng};
use haiku_items::{
  BlockEntities, ClickAction, CraftingGrid, ItemStack, Menu,
  PlayerInventory, SlotRef,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The mix of red and blue dye, worked out by hand in
/// `haiku_content`'s `r565_red_and_blue_mix_to_ad5398_by_the_rescale`.
const RED_AND_BLUE: u32 = 0xAD5398;

/// That colour mixed with white dye, worked out by hand in
/// `r565_a_dye_onto_a_stored_colour_counts_the_stored_one`.
const RED_BLUE_THEN_WHITE: u32 = 0xD6ABCD;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The shared catalog.
fn content() -> &'static Content {
  Content::get()
}

/// One fresh leather piece.
fn leather(piece: ArmorPiece) -> ItemStack {
  let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
  ItemStack::of(kind, 1, content())
}

/// `n` dyes of `colour`.
fn dye(colour: DyeColor, n: u8) -> ItemStack {
  ItemStack::of(ItemKind::Dye(colour), n, content())
}

/// A grid `width` wide with each stack in its cell.
fn grid(width: u8, cells: &[(usize, ItemStack)]) -> CraftingGrid {
  let mut g = CraftingGrid::new(width);
  for (i, stack) in cells {
    *g.cell_mut(*i) = Some(stack.clone());
  }
  g
}

/// What one craft of the grid gives, or None when nothing matches.
fn crafted(g: &CraftingGrid) -> Option<ItemStack> {
  g.find_match(content()).map(|m| m.result)
}

/// Moves the stack in player slot `from` onto `to` by two left clicks.
fn move_to(
  m: &mut Menu,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  from: usize,
  to: SlotRef,
) {
  let c = content();
  let mut rng = Rng::new(1);
  m.click(ClickAction::Primary(SlotRef::Player(from)), inv, e, c, &mut rng);
  m.click(ClickAction::Primary(to), inv, e, c, &mut rng);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r565_one_dye_gives_each_dyeable_item_the_colour_of_the_dye() {
  let c = content();
  let mut items: Vec<ItemStack> =
    ArmorPiece::ALL.into_iter().map(leather).collect();
  items.push(ItemStack::of(ItemKind::Elytra, 1, c));
  for item in items {
    let g = grid(2, &[(0, item.clone()), (1, dye(DyeColor::Red, 1))]);
    let out = crafted(&g).expect("the item and a dye match");
    assert_eq!(out.item, item.item, "the same item comes back");
    assert_eq!(out.count, 1, "a single item");
    assert_eq!(out.dyed, Some(Rgb::from_hex(0xB02E26)), "red dye");
  }
}

#[test]
fn r565_two_dyes_in_any_cells_mix_by_the_formula() {
  let g = grid(
    3,
    &[
      (8, leather(ArmorPiece::Chestplate)),
      (0, dye(DyeColor::Red, 1)),
      (4, dye(DyeColor::Blue, 1)),
    ],
  );
  let out = crafted(&g).expect("one item and two dyes match");
  assert_eq!(out.dyed, Some(Rgb::from_hex(RED_AND_BLUE)));
  // The small grid of the inventory takes the recipe too, in any order.
  let small = grid(
    2,
    &[
      (0, dye(DyeColor::Blue, 1)),
      (3, leather(ArmorPiece::Chestplate)),
      (2, dye(DyeColor::Red, 1)),
    ],
  );
  let out = crafted(&small).expect("any grid size");
  assert_eq!(out.dyed, Some(Rgb::from_hex(RED_AND_BLUE)));
}

#[test]
fn r565_a_dye_onto_a_stored_colour_mixes_with_it() {
  let c = content();
  let stored = Rgb::from_hex(RED_AND_BLUE);
  let helmet = leather(ArmorPiece::Helmet).with_dyed(stored, c);
  let g = grid(2, &[(0, helmet), (1, dye(DyeColor::White, 1))]);
  let out = crafted(&g).expect("a dyed item is dyed again");
  assert_eq!(out.dyed, Some(Rgb::from_hex(RED_BLUE_THEN_WHITE)));
  // Two crafts in a row give the same as the stored colour did.
  let first = grid(
    2,
    &[
      (0, leather(ArmorPiece::Helmet)),
      (1, dye(DyeColor::Red, 1)),
      (2, dye(DyeColor::Blue, 1)),
    ],
  );
  let once = crafted(&first).expect("the first craft");
  let second = grid(2, &[(0, once), (1, dye(DyeColor::White, 1))]);
  let twice = crafted(&second).expect("the second craft");
  assert_eq!(twice.dyed, Some(Rgb::from_hex(RED_BLUE_THEN_WHITE)));
}

#[test]
fn r565_eight_dyes_around_one_item_all_take_part() {
  let dyes = [
    DyeColor::White,
    DyeColor::Orange,
    DyeColor::Magenta,
    DyeColor::LightBlue,
    DyeColor::Yellow,
    DyeColor::Lime,
    DyeColor::Pink,
    DyeColor::Gray,
  ];
  let mut cells = vec![(4, leather(ArmorPiece::Boots))];
  let free = [0usize, 1, 2, 3, 5, 6, 7, 8];
  for (cell, colour) in free.into_iter().zip(dyes) {
    cells.push((cell, dye(colour, 1)));
  }
  let out = crafted(&grid(3, &cells)).expect("one item and eight dyes");
  let colours: Vec<Rgb> = dyes.iter().map(|d| d.diffuse()).collect();
  assert_eq!(out.dyed, Some(mix_dye_colors(&colours)));
}

#[test]
fn r565_the_craft_keeps_every_other_property_of_the_item() {
  let c = content();
  let trim = ArmorTrim {
    pattern: TrimPattern::Tide,
    material: TrimMaterial::Lapis,
  };
  let mut coat = leather(ArmorPiece::Chestplate)
    .with_enchants(vec![(Enchantment::Protection, 3)], c)
    .with_trim(trim, c);
  coat.damage = 12;
  coat.name = Some("Coat".to_string());
  coat.prior_work = 3;
  let g = grid(2, &[(0, coat.clone()), (1, dye(DyeColor::Green, 1))]);
  let out = crafted(&g).expect("the coat is dyed");
  let mut want = coat;
  want.dyed = Some(DyeColor::Green.diffuse());
  assert_eq!(out, want, "only the colour differs");
  assert_eq!(out.trim, Some(trim), "the trim is kept");
  assert_eq!(out.level_of(Enchantment::Protection), 3);
}

#[test]
fn r666_a_piece_of_a_kit_is_dyed_and_keeps_its_curse() {
  let piece = leather(ArmorPiece::Leggings).with_vanishing(content());
  let g = grid(2, &[(0, piece), (1, dye(DyeColor::Cyan, 1))]);
  let out = crafted(&g).expect("it is dyed as any other");
  assert!(out.vanishes_on_death(), "the curse is kept");
  assert_eq!(out.dyed, Some(DyeColor::Cyan.diffuse()));
}

#[test]
fn r565_wings_at_their_last_point_can_still_be_dyed() {
  let c = content();
  let mut wings = ItemStack::of(ItemKind::Elytra, 1, c);
  wings.damage = 431;
  assert!(wings.is_worn_out(c), "431 of 432: the wings carry no more");
  let g = grid(2, &[(1, wings), (2, dye(DyeColor::Purple, 1))]);
  let out = crafted(&g).expect("broken wings are dyed all the same");
  assert_eq!(out.damage, 431, "the damage is kept");
  assert_eq!(out.dyed, Some(DyeColor::Purple.diffuse()));
}

#[test]
fn r565_the_recipe_needs_exactly_one_item_and_nothing_but_dyes() {
  let c = content();
  let helmet = leather(ArmorPiece::Helmet);
  let boots = leather(ArmorPiece::Boots);
  let red = dye(DyeColor::Red, 1);
  let iron = ItemStack::of(
    ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
    1,
    c,
  );
  let stick = ItemStack::of(ItemKind::Stick, 1, c);
  let alone = grid(3, &[(0, helmet.clone())]);
  assert_eq!(crafted(&alone), None, "no dye, no craft");
  let two = grid(
    3,
    &[(0, helmet.clone()), (1, helmet.clone()), (2, red.clone())],
  );
  assert_eq!(crafted(&two), None, "two of the item");
  let mixed =
    grid(3, &[(0, helmet.clone()), (1, boots), (2, red.clone())]);
  assert_eq!(crafted(&mixed), None, "two dyeable items");
  let extra =
    grid(3, &[(0, helmet.clone()), (1, red.clone()), (2, stick)]);
  assert_eq!(crafted(&extra), None, "something that is no dye");
  let beside = grid(
    3,
    &[(0, helmet), (1, red.clone()), (2, iron.clone())],
  );
  assert_eq!(crafted(&beside), None, "an item that cannot be dyed");
  let undyeable = grid(3, &[(0, iron), (1, red.clone())]);
  assert_eq!(crafted(&undyeable), None, "iron takes no dye");
  // Dyes alone may be another recipe, but never a dyed item.
  let dyes = grid(3, &[(0, red.clone()), (1, red)]);
  assert!(crafted(&dyes).is_none_or(|out| out.dyed.is_none()));
}

#[test]
fn r565_a_craft_uses_up_the_item_and_one_dye_of_each_cell() {
  let c = content();
  let mut g = grid(
    3,
    &[
      (0, leather(ArmorPiece::Helmet)),
      (1, dye(DyeColor::Red, 3)),
      (5, dye(DyeColor::Blue, 2)),
    ],
  );
  let found = g.find_match(c).expect("the recipe matches");
  assert!(matches!(c.recipes.get(found.recipe), Recipe::Dye(_)));
  assert_eq!(found.result.dyed, Some(Rgb::from_hex(RED_AND_BLUE)));
  let leftovers = g.consume(&found, c);
  assert!(leftovers.is_empty(), "a dye leaves nothing behind");
  assert_eq!(g.cell(0), None, "the item is used up");
  assert_eq!(g.cell(1).map(|s| s.count), Some(2), "one red dye");
  assert_eq!(g.cell(5).map(|s| s.count), Some(1), "one blue dye");
}

#[test]
fn r565_a_click_on_the_output_crafts_the_dyed_item_once() {
  let c = content();
  let mut m = Menu::crafting_table();
  let mut inv = PlayerInventory::new();
  let mut e = BlockEntities::new();
  *inv.slot_mut(0) = Some(leather(ArmorPiece::Helmet));
  *inv.slot_mut(1) = Some(dye(DyeColor::Yellow, 2));
  move_to(&mut m, &mut inv, &mut e, 0, SlotRef::Grid(0));
  move_to(&mut m, &mut inv, &mut e, 1, SlotRef::Grid(1));
  let shown = m
    .stack(SlotRef::GridResult, &inv, &e, c)
    .expect("the output shows the dyed helmet");
  assert_eq!(shown.dyed, Some(DyeColor::Yellow.diffuse()));
  let mut rng = Rng::new(1);
  let take = ClickAction::Primary(SlotRef::GridResult);
  let result = m.click(take, &mut inv, &mut e, c, &mut rng);
  let id = result.crafted.expect("the click crafted");
  assert!(matches!(c.recipes.get(id), Recipe::Dye(_)));
  let held = m.cursor.clone().expect("the helmet is on the cursor");
  assert_eq!(held.dyed, Some(DyeColor::Yellow.diffuse()));
  assert_eq!(m.stack(SlotRef::Grid(0), &inv, &e, c), None);
  let dyes = m.stack(SlotRef::Grid(1), &inv, &e, c);
  assert_eq!(dyes.map(|s| s.count), Some(1), "one dye is left");
}

#[test]
fn r565_a_shift_click_on_the_output_crafts_once_into_the_inventory() {
  let c = content();
  let mut m = Menu::crafting_table();
  let mut inv = PlayerInventory::new();
  let mut e = BlockEntities::new();
  *inv.slot_mut(0) = Some(leather(ArmorPiece::Boots));
  *inv.slot_mut(1) = Some(dye(DyeColor::Lime, 5));
  move_to(&mut m, &mut inv, &mut e, 0, SlotRef::Grid(4));
  move_to(&mut m, &mut inv, &mut e, 1, SlotRef::Grid(8));
  let mut rng = Rng::new(1);
  let all = ClickAction::QuickMove(SlotRef::GridResult);
  m.click(all, &mut inv, &mut e, c, &mut rng);
  let boots = leather(ArmorPiece::Boots).item;
  let slot = inv.find(boots).expect("the boots are in the inventory");
  let moved = inv.slot(slot).expect("a stack").clone();
  assert_eq!(moved.dyed, Some(DyeColor::Lime.diffuse()));
  let dyes = m.stack(SlotRef::Grid(8), &inv, &e, c);
  assert_eq!(dyes.map(|s| s.count), Some(4), "one craft, one dye");
}
