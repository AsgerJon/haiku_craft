//! RecipeBookState: the recipes a player has unlocked, and the recipe
//! book listing (Spec 7.10, 9.14.6, 12.4.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, Ingredient, ItemId, ItemKind};

use crate::recipe_book_page::RecipeBookPage;
use crate::{BookRecipe, PlayerInventory, RecipeFilter, RecipeStation};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The unlocked recipes of one player, and the book listing (L3096).
///
/// Crafting recipes come first in `entries`, then cooking recipes, so a
/// slot is the crafting id or the crafting count plus the cooking index.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeBookState {
  /// Every recipe the book can list, in table order.
  entries: Vec<BookRecipe>,
  /// The number of crafting entries at the front of `entries`.
  crafting: usize,
  /// Whether each entry is unlocked, parallel to `entries`.
  unlocked: Vec<bool>,
  /// The slots of the entries that take each item, by item index.
  by_item: Vec<Vec<usize>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RecipeBookState {
  /// A state with nothing held: only the Crafting Table recipe is
  /// unlocked, at once (L3096).
  pub fn new(c: &Content) -> RecipeBookState {
    let mut entries: Vec<BookRecipe> = c
      .recipes
      .all()
      .iter()
      .map(|r| BookRecipe::Crafting(r.id()))
      .collect();
    let crafting = entries.len();
    entries.extend((0..c.cooking.all().len()).map(BookRecipe::Cooking));
    let mut state = RecipeBookState {
      unlocked: vec![false; entries.len()],
      by_item: vec![Vec::new(); c.items.len()],
      entries,
      crafting,
    };
    for (slot, &entry) in state.entries.iter().enumerate() {
      for ingredient in entry.ingredients(c) {
        for &item in &ingredient.items {
          let list = &mut state.by_item[item.index()];
          if list.last() != Some(&slot) {
            list.push(slot);
          }
        }
      }
    }
    let table = c.items.id(ItemKind::Block(BlockKind::CraftingTable));
    for (slot, &entry) in state.entries.iter().enumerate() {
      if matches!(entry, BookRecipe::Crafting(_)) && entry.result(c) == table
      {
        state.unlocked[slot] = true;
      }
    }
    state
  }

  /// Unlocks every recipe that takes `item` as an ingredient (L3096).
  ///
  /// # Panics
  ///
  /// When `item` is not an item of the catalog.
  pub fn unlock_item(&mut self, item: ItemId) {
    for &slot in &self.by_item[item.index()] {
      self.unlocked[slot] = true;
    }
  }

  /// Unlocks what the inventory holds now, worn items included (L3096).
  ///
  /// The trigger is the first time the player holds an ingredient
  /// (L4515). This runs once per tick, so an unlock lands on the tick
  /// after the item arrives (APPROX: the spec gives no delay).
  pub fn sync(&mut self, inv: &PlayerInventory) {
    for i in held_slots() {
      if let Some(stack) = inv.slot(i) {
        self.unlock_item(stack.item);
      }
    }
  }

  /// Whether `entry` is unlocked.
  pub fn is_unlocked(&self, entry: BookRecipe) -> bool {
    self.unlocked[self.slot_of(entry)]
  }

  /// One page of the listing for `station` (L3095, L5555).
  ///
  /// Lists the unlocked recipes of `station` whose result name holds
  /// `query` without regard to case (APPROX: the spec names the search
  /// box but not what it matches). `RecipeFilter::Craftable` keeps a
  /// recipe only when `inv` can supply every ingredient slot, one item
  /// each, from its hotbar, main, and off-hand slots (APPROX: the spec
  /// does not say which slots feed the recipe book, and worn armor is
  /// left out).
  ///
  /// # Panics
  ///
  /// When `page` is not below the page count of the listing.
  pub fn page(
    &self,
    c: &Content,
    inv: &PlayerInventory,
    station: RecipeStation,
    filter: RecipeFilter,
    query: &str,
    page: usize,
  ) -> RecipeBookPage {
    let needle = query.to_lowercase();
    let supply = grid_supply(inv);
    let listed: Vec<BookRecipe> = self
      .entries
      .iter()
      .enumerate()
      .filter(|(slot, _)| self.unlocked[*slot])
      .map(|(_, &entry)| entry)
      .filter(|entry| entry.station(c) == station && entry.is_listed(c))
      .filter(|entry| {
        let name = c.items.def(entry.result(c)).display_name;
        name.to_lowercase().contains(&needle)
      })
      .filter(|entry| {
        filter == RecipeFilter::All
          || can_supply(&entry.ingredients(c), &supply)
      })
      .collect();
    RecipeBookPage::new(&listed, page)
  }

  /// The entry at `entry`'s slot in `entries`.
  fn slot_of(&self, entry: BookRecipe) -> usize {
    match entry {
      BookRecipe::Crafting(id) => id.index(),
      BookRecipe::Cooking(j) => self.crafting + j,
    }
  }
}

/// The slots a recipe may draw from: hotbar, main, and off-hand
/// (APPROX, see `RecipeBookState::page`).
fn grid_slots() -> impl Iterator<Item = usize> {
  PlayerInventory::HOTBAR
    .chain(PlayerInventory::MAIN)
    .chain(std::iter::once(PlayerInventory::OFFHAND))
}

/// Every slot, worn armor included, for possession (L3096).
fn held_slots() -> impl Iterator<Item = usize> {
  grid_slots().chain(PlayerInventory::ARMOR)
}

/// The stacks a recipe may draw from, as item and count.
fn grid_supply(inv: &PlayerInventory) -> Vec<(ItemId, usize)> {
  grid_slots()
    .filter_map(|i| inv.slot(i))
    .map(|s| (s.item, usize::from(s.count)))
    .collect()
}

/// Whether each ingredient can take its own item from `stacks`.
///
/// Each stack gives as many items as its count. The search is an
/// augmenting-path match, so a later ingredient can move an earlier
/// one to another stack, and a stack that holds one item for each
/// ingredient is never overfilled.
fn can_supply(needs: &[&Ingredient], stacks: &[(ItemId, usize)]) -> bool {
  let mut holders: Vec<Vec<usize>> = vec![Vec::new(); stacks.len()];
  (0..needs.len()).all(|need| {
    let mut seen = vec![false; stacks.len()];
    assign(need, needs, stacks, &mut holders, &mut seen)
  })
}

/// Gives ingredient `need` a unit from a stack, moving an earlier
/// holder if that is the only way. `seen` marks the stacks already
/// tried in this search.
fn assign(
  need: usize,
  needs: &[&Ingredient],
  stacks: &[(ItemId, usize)],
  holders: &mut [Vec<usize>],
  seen: &mut [bool],
) -> bool {
  for s in 0..stacks.len() {
    let (item, count) = stacks[s];
    if seen[s] || !needs[need].matches(item) {
      continue;
    }
    seen[s] = true;
    if holders[s].len() < count {
      holders[s].push(need);
      return true;
    }
    for k in 0..holders[s].len() {
      let other = holders[s][k];
      if assign(other, needs, stacks, holders, seen) {
        holders[s][k] = need;
        return true;
      }
    }
  }
  false
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::recipe_book_page::PAGE_SIZE;
  use crate::ItemStack;
  use haiku_content::{BlockKind, CookingKind, ItemKind};

  fn content() -> &'static Content {
    Content::get()
  }

  /// The four-dust Glowstone recipe (L2843), as a book entry.
  fn glowstone(c: &Content) -> BookRecipe {
    let glow = c.items.id(ItemKind::Block(BlockKind::Glowstone));
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result() == (glow, 1))
      .expect("a four-dust Glowstone recipe (L2843)");
    BookRecipe::Crafting(recipe.id())
  }

  fn dust(c: &Content, n: u8) -> ItemStack {
    ItemStack::of(ItemKind::GlowstoneDust, n, c)
  }

  #[test]
  fn r404_picking_up_an_ingredient_unlocks_its_recipe() {
    let c = content();
    let mut state = RecipeBookState::new(c);
    let mut inv = PlayerInventory::new();
    let glow = glowstone(c);
    assert!(!state.is_unlocked(glow), "locked before the dust (L3096)");
    assert_eq!(inv.insert(dust(c, 1), c), None, "the dust fits");
    state.sync(&inv);
    assert!(state.is_unlocked(glow), "the dust unlocks it (L3096)");
  }

  #[test]
  fn r404_a_recipe_that_is_not_unlocked_is_not_listed() {
    let c = content();
    let mut state = RecipeBookState::new(c);
    let mut inv = PlayerInventory::new();
    let glow = glowstone(c);
    let before = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(!before.entries.contains(&glow), "locked, so not listed");
    assert_eq!(inv.insert(dust(c, 1), c), None, "the dust fits");
    state.sync(&inv);
    let after = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(after.entries.contains(&glow), "unlocked, so listed");
  }

  #[test]
  fn r404_the_crafting_table_recipe_is_unlocked_at_once() {
    let c = content();
    let state = RecipeBookState::new(c);
    let table = c.items.id(ItemKind::Block(BlockKind::CraftingTable));
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result().0 == table)
      .expect("a Crafting Table recipe (L3096)");
    let entry = BookRecipe::Crafting(recipe.id());
    assert!(state.is_unlocked(entry), "at once, with nothing held");
  }

  #[test]
  fn r404_the_craftable_filter_needs_one_item_per_ingredient() {
    let c = content();
    let mut state = RecipeBookState::new(c);
    let mut inv = PlayerInventory::new();
    let glow = glowstone(c);
    assert_eq!(inv.insert(dust(c, 3), c), None, "three dust fit");
    state.sync(&inv);
    let short = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::Craftable,
      "",
      0,
    );
    assert!(!short.entries.contains(&glow), "three dust are not four");
    let all = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(all.entries.contains(&glow), "All shows it anyway");
    assert_eq!(inv.insert(dust(c, 1), c), None, "one more dust fits");
    let full = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::Craftable,
      "",
      0,
    );
    assert!(full.entries.contains(&glow), "four dust are enough");
  }

  #[test]
  fn r404_a_cooking_recipe_lists_on_its_own_station_only() {
    let c = content();
    let wet_kind = ItemKind::Block(BlockKind::WetSponge);
    let wet = c.items.id(wet_kind);
    let j = c
      .cooking
      .all()
      .iter()
      .position(|r| r.kind == CookingKind::Smelting && r.input.matches(wet))
      .expect("a wet sponge smelt (L2935)");
    let entry = BookRecipe::Cooking(j);
    let mut state = RecipeBookState::new(c);
    let mut inv = PlayerInventory::new();
    assert_eq!(inv.insert(ItemStack::of(wet_kind, 1, c), c), None);
    state.sync(&inv);
    let furnace = state.page(
      c,
      &inv,
      RecipeStation::Furnace,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(furnace.entries.contains(&entry), "the furnace tab lists it");
    let blast = state.page(
      c,
      &inv,
      RecipeStation::BlastFurnace,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(!blast.entries.contains(&entry), "not on the blast tab");
  }

  #[test]
  fn r404_the_search_matches_the_result_name_without_case() {
    let c = content();
    let mut state = RecipeBookState::new(c);
    let mut inv = PlayerInventory::new();
    assert_eq!(inv.insert(dust(c, 1), c), None, "the dust fits");
    state.sync(&inv);
    let glow = glowstone(c);
    let hit = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "GLOWSTONE",
      0,
    );
    assert!(hit.entries.contains(&glow), "the name matches");
    let miss = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "no such recipe",
      0,
    );
    assert!(miss.entries.is_empty(), "no name matches");
  }

  #[test]
  fn r404_the_listing_is_paged_once_many_recipes_are_unlocked() {
    let c = content();
    let mut state = RecipeBookState::new(c);
    for unlocked in state.unlocked.iter_mut() {
      *unlocked = true;
    }
    let inv = PlayerInventory::new();
    let first = state.page(
      c,
      &inv,
      RecipeStation::Crafting,
      RecipeFilter::All,
      "",
      0,
    );
    assert!(first.pages > 1, "more crafting recipes than one page");
    assert_eq!(first.entries.len(), PAGE_SIZE, "a full first page");
  }
}
