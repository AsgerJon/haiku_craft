//! CraftingGrid: a 2 by 2 or 3 by 3 grid (7.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, FoodKind, Ingredient, ItemId, ItemKind, Recipe,
  ShapedRecipe, ShapelessRecipe, SmallFlower, StatusEffect,
};
use haiku_content::{mix_dye_colors, DyeRecipe};
use haiku_core::Rgb;

use crate::{CraftMatch, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Side of the player inventory grid (Spec 7.2.1 (L2805)).
const PLAYER_GRID_WIDTH: u8 = 2;

/// Side of the Crafting Table grid (L2805).
const TABLE_GRID_WIDTH: u8 = 3;

/// The effect each v1 stew flower gives, with its duration in ticks
/// (Spec 7.2.3 (L2853); v1 flowers only, R23).
const STEW_FLOWERS: [(SmallFlower, StatusEffect, u32); 3] = [
  (SmallFlower::Allium, StatusEffect::FireResistance, 60),
  (SmallFlower::OxeyeDaisy, StatusEffect::Regeneration, 140),
  (SmallFlower::LilyOfTheValley, StatusEffect::Poison, 220),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A crafting grid, cells row-major from the top left (Spec 7.2.1).
#[derive(Clone, Debug, PartialEq)]
pub struct CraftingGrid {
  /// Cells per side: 2 in the inventory, 3 in the Crafting Table.
  pub width: u8,
  cells: Vec<Option<ItemStack>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CraftingGrid {
  /// An empty grid of `width` by `width` cells.
  ///
  /// # Panics
  ///
  /// When `width` is not 2 or 3 (L2805).
  pub fn new(width: u8) -> CraftingGrid {
    assert!(
      width == PLAYER_GRID_WIDTH || width == TABLE_GRID_WIDTH,
      "a crafting grid is 2 or 3 wide, not {width}"
    );
    let side = usize::from(width);
    CraftingGrid {
      width,
      cells: vec![None; side * side],
    }
  }

  /// The stack in cell `i`.
  ///
  /// # Panics
  ///
  /// When `i` is not below `width * width`.
  pub fn cell(&self, i: usize) -> Option<&ItemStack> {
    self.check(i);
    self.cells[i].as_ref()
  }

  /// Cell `i` for writing.
  ///
  /// # Panics
  ///
  /// When `i` is not below `width * width`.
  pub fn cell_mut(&mut self, i: usize) -> &mut Option<ItemStack> {
    self.check(i);
    &mut self.cells[i]
  }

  /// The first recipe, in book order, that the grid holds exactly.
  ///
  /// Shaped: the filled cells' bounding box has the pattern's size
  /// and every cell fits, directly or mirrored left to right; cells
  /// outside the box are empty by construction. Shapeless: the filled
  /// cells form exactly the ingredient multiset (L2807-L2808). A
  /// Suspicious Stew result carries its flower's effect (R23).
  ///
  /// # Panics
  ///
  /// When a recipe's count exceeds its item's stack size, or a stew
  /// recipe holds no v1 stew flower.
  pub fn find_match(&self, c: &Content) -> Option<CraftMatch> {
    let bounds = self.bounds()?;
    c.recipes.all().iter().find_map(|recipe| {
      self.fits(recipe, bounds).map(|mirrored| CraftMatch {
        recipe: recipe.id(),
        result: self.result_of(recipe, c),
        mirrored,
      })
    })
  }

  /// Takes one item from every filled cell for one craft of `m`
  /// (Spec 7.2.1 (L2809)), returning remainders that found no room.
  ///
  /// A consumed item with a crafting remainder (Spec 6.1.7: Water,
  /// Lava, Milk Bucket leave a Bucket, Honey Bottle a Glass Bottle)
  /// leaves it in its cell when the cell empties; otherwise the
  /// remainder is returned for the caller to give the player.
  ///
  /// # Panics
  ///
  /// When the grid no longer holds `m.recipe`.
  pub fn consume(&mut self, m: &CraftMatch, c: &Content) -> Vec<ItemStack> {
    let recipe = c.recipes.get(m.recipe);
    let held = self.bounds().and_then(|b| self.fits(recipe, b));
    assert!(held.is_some(), "the grid no longer holds {:?}", m.recipe);
    let mut leftovers = Vec::new();
    for cell in self.cells.iter_mut() {
      let Some(stack) = cell.clone() else {
        continue;
      };
      *cell = match stack.count {
        1 => None,
        n => Some(ItemStack {
          count: n - 1,
          ..stack.clone()
        }),
      };
      if let Some(kind) = stack.def(c).craft_remainder {
        let remainder = ItemStack::of(kind, 1, c);
        if cell.is_none() {
          *cell = Some(remainder);
        } else {
          leftovers.push(remainder);
        }
      }
    }
    leftovers
  }

  /// Empties every cell, returning the stacks in cell order.
  pub fn take_all(&mut self) -> Vec<ItemStack> {
    self.cells.iter_mut().filter_map(Option::take).collect()
  }

  /// Panics unless `i` is a cell.
  fn check(&self, i: usize) {
    assert!(
      i < self.cells.len(),
      "grid cell {i} is not below {}",
      self.cells.len()
    );
  }

  /// The bounding box of filled cells: (x, y, width, height).
  fn bounds(&self) -> Option<(usize, usize, usize, usize)> {
    let side = usize::from(self.width);
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for (i, cell) in self.cells.iter().enumerate() {
      if cell.is_none() {
        continue;
      }
      let (x, y) = (i % side, i / side);
      found = Some(match found {
        None => (x, y, x, y),
        Some((x0, y0, x1, y1)) => {
          (x0.min(x), y0.min(y), x1.max(x), y1.max(y))
        }
      });
    }
    found.map(|(x0, y0, x1, y1)| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
  }

  /// Whether the grid holds `recipe`; `Some(true)` when only the
  /// mirrored pattern fits.
  fn fits(
    &self,
    recipe: &Recipe,
    bounds: (usize, usize, usize, usize),
  ) -> Option<bool> {
    match recipe {
      Recipe::Shaped(r) => {
        let (_, _, w, h) = bounds;
        if w != usize::from(r.width) || h != usize::from(r.height) {
          return None;
        }
        if self.shaped_fits(r, bounds, false) {
          Some(false)
        } else if self.shaped_fits(r, bounds, true) {
          Some(true)
        } else {
          None
        }
      }
      Recipe::Shapeless(r) => self.shapeless_fits(r).then_some(false),
      Recipe::Dye(r) => self.dye_fits(r).then_some(false),
    }
  }

  /// Whether every cell of the box fits the pattern, read mirrored
  /// left to right when `mirror` is set.
  fn shaped_fits(
    &self,
    r: &ShapedRecipe,
    bounds: (usize, usize, usize, usize),
    mirror: bool,
  ) -> bool {
    let side = usize::from(self.width);
    let (x0, y0, w, h) = bounds;
    for dy in 0..h {
      for dx in 0..w {
        let px = if mirror { w - 1 - dx } else { dx };
        let want = &r.cells[dy * w + px];
        let have = &self.cells[(y0 + dy) * side + x0 + dx];
        let ok = match (want, have) {
          (None, None) => true,
          (Some(ing), Some(stack)) => ing.matches(stack.item),
          _ => false,
        };
        if !ok {
          return false;
        }
      }
    }
    true
  }

  /// Whether the filled cells are exactly the ingredient multiset.
  fn shapeless_fits(&self, r: &ShapelessRecipe) -> bool {
    let items: Vec<ItemId> =
      self.cells.iter().flatten().map(|s| s.item).collect();
    if items.len() != r.ingredients.len() {
      return false;
    }
    let mut used = vec![false; r.ingredients.len()];
    assign(&items, &r.ingredients, &mut used)
  }

  /// One craft's output; a stew takes the effect of its flower, and a
  /// Tipped Arrow the potion of its Lingering Potion (R547). A dye recipe
  /// gives the item put in, dyed (R565).
  fn result_of(&self, recipe: &Recipe, c: &Content) -> ItemStack {
    if let Recipe::Dye(r) = recipe {
      return self.dyed_result(r, c);
    }
    let (item, count) = recipe.result();
    let mut out = ItemStack::new(item, count, c);
    if out.def(c).kind == ItemKind::Food(FoodKind::SuspiciousStew) {
      out.stew_effect = Some(self.stew_effect(c));
    }
    if out.def(c).kind == ItemKind::TippedArrow {
      // The arrows take the potion of the Lingering Potion between them
      // (L2865, R547).
      let source = self
        .cells
        .iter()
        .flatten()
        .find(|stack| stack.def(c).kind == ItemKind::LingeringPotion)
        .expect("a tipped arrow recipe holds a lingering potion");
      out.potion = source.potion;
      out.custom_potion = source.custom_potion.clone();
    }
    if out.is_shulker_box(c) {
      // Dyeing a shulker box keeps the contents of the box put in (L2862,
      // R247).
      let kept = self
        .cells
        .iter()
        .flatten()
        .find_map(|stack| stack.contents.clone());
      if let Some(slots) = kept {
        out = out.with_contents(slots, c);
      }
    }
    out
  }

  /// The effect the grid's stew flower gives (R23).
  fn stew_effect(&self, c: &Content) -> (StatusEffect, u32) {
    for stack in self.cells.iter().flatten() {
      let kind = stack.def(c).kind;
      for (flower, effect, ticks) in STEW_FLOWERS {
        if kind == ItemKind::Block(BlockKind::Flower(flower)) {
          return (effect, ticks);
        }
      }
    }
    panic!("a Suspicious Stew recipe holds a v1 stew flower (R23)");
  }

  /// Whether the filled cells are exactly one item of the recipe's
  /// target plus one or more dyes, and nothing else (elytra spec, "Recipe
  /// match"; R565). The cells may lie anywhere, in either grid.
  fn dye_fits(&self, r: &DyeRecipe) -> bool {
    let mut targets = 0usize;
    let mut dyes = 0usize;
    for stack in self.cells.iter().flatten() {
      if r.base.matches(stack.item) {
        targets += 1;
      } else if r.dye.matches(stack.item) {
        dyes += 1;
      } else {
        return false;
      }
    }
    targets == 1 && dyes >= 1
  }

  /// One craft of the dye recipe `r`: a single copy of the item put in,
  /// with the mixed colour (elytra spec, "Colour mixing"; R565). The
  /// stored colour of the item takes part when it has one, before the
  /// colour of each dye. Every other property is kept: the damage, also
  /// of wings at their last point, the enchantments, the name, the trim
  /// and the issued mark. APPROX: an issued piece can be dyed, as design
  /// 10.4 bars repair, combining, enchanting and stripping only.
  ///
  /// # Panics
  ///
  /// When the grid does not hold `r`.
  fn dyed_result(&self, r: &DyeRecipe, c: &Content) -> ItemStack {
    let source = self
      .cells
      .iter()
      .flatten()
      .find(|stack| stack.item == r.target)
      .expect("a dye recipe holds its item");
    let mut colors: Vec<Rgb> = source.dyed.into_iter().collect();
    for stack in self.cells.iter().flatten() {
      if stack.item == r.target {
        continue;
      }
      let ItemKind::Dye(dye) = stack.def(c).kind else {
        panic!("{} is in a dye recipe but is no dye", stack.def(c).name);
      };
      colors.push(dye.diffuse());
    }
    let mut out = source.clone();
    out.count = 1;
    out.dyed = Some(mix_dye_colors(&colors));
    out
  }
}

/// Matches `items` one to one with unused ingredients, backtracking.
fn assign(
  items: &[ItemId],
  ingredients: &[Ingredient],
  used: &mut [bool],
) -> bool {
  let Some((&first, rest)) = items.split_first() else {
    return true;
  };
  for (j, ing) in ingredients.iter().enumerate() {
    if used[j] || !ing.matches(first) {
      continue;
    }
    used[j] = true;
    if assign(rest, ingredients, used) {
      return true;
    }
    used[j] = false;
  }
  false
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{DyeColor, ToolKind, ToolMaterial, WoodType};

  fn content() -> &'static Content {
    Content::get()
  }

  fn put(g: &mut CraftingGrid, i: usize, kind: ItemKind, n: u8) {
    *g.cell_mut(i) = Some(ItemStack::of(kind, n, content()));
  }

  fn result_kind(g: &CraftingGrid) -> Option<(ItemKind, u8)> {
    let c = content();
    g.find_match(c)
      .map(|m| (m.result.def(c).kind, m.result.count))
  }

  /// The quartz slab item, a Pedestal ingredient (R528).
  const QUARTZ_SLAB: ItemKind = ItemKind::Block(BlockKind::RockSlab(
    haiku_content::RockKind::QuartzBlock,
  ));

  #[test]
  fn r528_a_column_of_quartz_slab_block_slab_crafts_one_pedestal() {
    let quartz = ItemKind::Block(BlockKind::Rock(
      haiku_content::RockKind::QuartzBlock,
    ));
    let mut g = CraftingGrid::new(3);
    put(&mut g, 0, QUARTZ_SLAB, 1);
    put(&mut g, 3, quartz, 1);
    put(&mut g, 6, QUARTZ_SLAB, 1);
    let want = ItemKind::Block(BlockKind::Pedestal);
    assert_eq!(result_kind(&g), Some((want, 1)));
  }

  #[test]
  fn r528_the_same_column_with_a_diamond_block_crafts_a_keystone_pedestal() {
    let diamond = ItemKind::Block(BlockKind::MineralBlock(
      haiku_content::MineralKind::Diamond,
    ));
    let mut g = CraftingGrid::new(3);
    put(&mut g, 1, QUARTZ_SLAB, 1);
    put(&mut g, 4, diamond, 1);
    put(&mut g, 7, QUARTZ_SLAB, 1);
    let want = ItemKind::Block(BlockKind::KeystonePedestal);
    assert_eq!(result_kind(&g), Some((want, 1)));
  }

  #[test]
  fn r247_dyeing_a_shulker_box_keeps_its_contents() {
    let c = content();
    let mut slots = vec![None; 27];
    slots[0] = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let boxed = ItemStack::of(ItemKind::Block(BlockKind::ShulkerBox), 1, c);
    let mut g = CraftingGrid::new(3);
    *g.cell_mut(0) = Some(boxed.with_contents(slots.clone(), c));
    put(&mut g, 1, ItemKind::Dye(DyeColor::White), 1);
    let found = g.find_match(c).expect("a plain box and white dye dye");
    let kind = found.result.def(c).kind;
    assert_eq!(
      kind,
      ItemKind::Block(BlockKind::DyedShulkerBox(DyeColor::White))
    );
    assert_eq!(found.result.contents, Some(slots));
  }

  /// Oak log item kind, a grid input that crafts to oak planks.
  const OAK_LOG: ItemKind = ItemKind::Block(BlockKind::Log(WoodType::Oak));
  /// Oak planks item kind, a grid input in the crafting tests.
  const OAK_PLANKS: ItemKind =
    ItemKind::Block(BlockKind::Planks(WoodType::Oak));
  /// Birch planks item kind, mixed with oak planks in a grid.
  const BIRCH_PLANKS: ItemKind =
    ItemKind::Block(BlockKind::Planks(WoodType::Birch));

  #[test]
  fn spec_7_2_1_two_grid_sizes() {
    assert_eq!(CraftingGrid::new(2).cells.len(), 4);
    assert_eq!(CraftingGrid::new(3).cells.len(), 9);
    assert!(CraftingGrid::new(3).cell(8).is_none());
  }

  #[test]
  #[should_panic(expected = "2 or 3 wide, not 4")]
  fn spec_7_2_1_no_other_grid_size() {
    CraftingGrid::new(4);
  }

  #[test]
  #[should_panic(expected = "grid cell 4 is not below 4")]
  fn cells_are_bounded() {
    CraftingGrid::new(2).cell(4);
  }

  #[test]
  fn empty_grid_matches_nothing() {
    assert_eq!(CraftingGrid::new(3).find_match(content()), None);
  }

  #[test]
  fn spec_7_2_3_one_log_gives_4_planks_in_any_cell() {
    for i in 0..4 {
      let mut g = CraftingGrid::new(2);
      put(&mut g, i, OAK_LOG, 1);
      assert_eq!(result_kind(&g), Some((OAK_PLANKS, 4)));
    }
  }

  #[test]
  fn spec_7_2_1_shaped_pattern_fits_anywhere_inside_the_grid() {
    for col in 0..3 {
      for top in 0..2 {
        let mut g = CraftingGrid::new(3);
        put(&mut g, top * 3 + col, OAK_PLANKS, 1);
        put(&mut g, (top + 1) * 3 + col, BIRCH_PLANKS, 1);
        assert_eq!(result_kind(&g), Some((ItemKind::Stick, 4)));
      }
    }
  }

  #[test]
  fn spec_7_2_1_relative_layout_must_be_exact() {
    let mut g = CraftingGrid::new(3);
    put(&mut g, 0, OAK_PLANKS, 1);
    put(&mut g, 4, OAK_PLANKS, 1);
    assert_eq!(result_kind(&g), None);
  }

  #[test]
  fn spec_7_2_1_every_other_cell_must_be_empty() {
    let mut g = CraftingGrid::new(3);
    put(&mut g, 1, OAK_PLANKS, 1);
    put(&mut g, 4, OAK_PLANKS, 1);
    put(&mut g, 8, ItemKind::Flint, 1);
    assert_eq!(result_kind(&g), None);
  }

  fn axe_grid(mirror: bool) -> CraftingGrid {
    // XX / XS / .S, read right to left when mirrored.
    let mut g = CraftingGrid::new(3);
    let at =
      |x: usize, y: usize| if mirror { y * 3 + 1 - x } else { y * 3 + x };
    put(&mut g, at(0, 0), OAK_PLANKS, 1);
    put(&mut g, at(1, 0), OAK_PLANKS, 1);
    put(&mut g, at(0, 1), OAK_PLANKS, 1);
    put(&mut g, at(1, 1), ItemKind::Stick, 1);
    put(&mut g, at(1, 2), ItemKind::Stick, 1);
    g
  }

  #[test]
  fn spec_7_2_2_axe_matches_directly_and_mirrored() {
    let c = content();
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood);
    let direct = axe_grid(false).find_match(c).expect("axe");
    assert_eq!(direct.result.def(c).kind, axe);
    assert!(!direct.mirrored);
    let mirrored = axe_grid(true).find_match(c).expect("mirrored axe");
    assert_eq!(mirrored.result.def(c).kind, axe);
    assert!(mirrored.mirrored);
    assert_eq!(mirrored.recipe, direct.recipe);
  }

  #[test]
  fn spec_7_2_1_symmetric_pattern_is_never_reported_mirrored() {
    let mut g = CraftingGrid::new(2);
    put(&mut g, 0, OAK_PLANKS, 1);
    put(&mut g, 2, OAK_PLANKS, 1);
    assert!(!g.find_match(content()).expect("sticks").mirrored);
  }

  #[test]
  fn spec_7_2_1_three_wide_pattern_needs_the_table() {
    let mut g = CraftingGrid::new(3);
    for i in 0..3 {
      put(&mut g, i, OAK_PLANKS, 1);
    }
    put(&mut g, 4, ItemKind::Stick, 1);
    put(&mut g, 7, ItemKind::Stick, 1);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    assert_eq!(result_kind(&g), Some((pick, 1)));
  }

  #[test]
  fn spec_7_2_1_shapeless_takes_any_cells() {
    let mut g = CraftingGrid::new(3);
    put(&mut g, 8, ItemKind::Flint, 1);
    put(&mut g, 1, ItemKind::IronIngot, 1);
    assert_eq!(result_kind(&g), Some((ItemKind::FlintAndSteel, 1)));
    let mut small = CraftingGrid::new(2);
    put(&mut small, 0, ItemKind::Flint, 1);
    put(&mut small, 3, ItemKind::IronIngot, 1);
    assert_eq!(result_kind(&small), Some((ItemKind::FlintAndSteel, 1)));
  }

  #[test]
  fn spec_7_2_1_shapeless_allows_no_extra_items() {
    let mut g = CraftingGrid::new(3);
    put(&mut g, 0, ItemKind::Flint, 1);
    put(&mut g, 1, ItemKind::IronIngot, 1);
    put(&mut g, 2, ItemKind::Flint, 1);
    assert_eq!(result_kind(&g), None);
  }

  #[test]
  fn spec_7_2_1_counts_do_not_change_the_match() {
    let mut g = CraftingGrid::new(2);
    put(&mut g, 0, OAK_LOG, 64);
    assert_eq!(result_kind(&g), Some((OAK_PLANKS, 4)));
  }

  #[test]
  fn spec_7_2_1_each_ingredient_is_consumed_once_per_craft() {
    let c = content();
    let mut g = CraftingGrid::new(3);
    put(&mut g, 1, OAK_PLANKS, 5);
    put(&mut g, 4, OAK_PLANKS, 1);
    let m = g.find_match(c).expect("sticks");
    assert_eq!(g.consume(&m, c), Vec::new());
    assert_eq!(g.cell(1).map(|s| s.count), Some(4));
    assert!(g.cell(4).is_none());
    // The leftover planks fit the one-plank oak button (L2834), not the
    // sticks: cell 4 is empty, so the two-plank pattern no longer fits.
    let button = ItemKind::Block(BlockKind::WoodButton(WoodType::Oak));
    assert_eq!(result_kind(&g), Some((button, 1)));
  }

  #[test]
  #[should_panic(expected = "the grid no longer holds")]
  fn consume_rejects_a_stale_match() {
    let c = content();
    let mut g = CraftingGrid::new(2);
    put(&mut g, 0, OAK_LOG, 1);
    let m = g.find_match(c).expect("planks");
    put(&mut g, 1, ItemKind::Flint, 1);
    g.consume(&m, c);
  }

  #[test]
  fn spec_6_1_7_honey_bottle_leaves_a_glass_bottle_in_its_cell() {
    let c = content();
    let mut g = CraftingGrid::new(2);
    put(&mut g, 2, ItemKind::Food(FoodKind::HoneyBottle), 1);
    let m = g.find_match(c).expect("sugar");
    assert_eq!(m.result.def(c).kind, ItemKind::Sugar);
    assert_eq!(m.result.count, 3);
    assert_eq!(g.consume(&m, c), Vec::new());
    let left = g.cell(2).expect("a glass bottle");
    assert_eq!(left.def(c).kind, ItemKind::GlassBottle);
  }

  #[test]
  fn spec_6_1_7_remainder_is_returned_when_its_cell_is_full() {
    let c = content();
    let mut g = CraftingGrid::new(2);
    put(&mut g, 0, ItemKind::Food(FoodKind::HoneyBottle), 4);
    let m = g.find_match(c).expect("sugar");
    let out = g.consume(&m, c);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].def(c).kind, ItemKind::GlassBottle);
    assert_eq!(g.cell(0).map(|s| s.count), Some(3));
  }

  #[test]
  fn spec_7_2_3_suspicious_stew_takes_its_flower_effect() {
    let c = content();
    for (flower, effect, ticks) in STEW_FLOWERS {
      let mut g = CraftingGrid::new(2);
      put(&mut g, 0, ItemKind::Bowl, 1);
      put(&mut g, 1, ItemKind::Block(BlockKind::BrownMushroom), 1);
      put(&mut g, 2, ItemKind::Block(BlockKind::RedMushroom), 1);
      put(&mut g, 3, ItemKind::Block(BlockKind::Flower(flower)), 1);
      let m = g.find_match(c).expect("stew");
      assert_eq!(
        m.result.def(c).kind,
        ItemKind::Food(FoodKind::SuspiciousStew)
      );
      assert_eq!(m.result.stew_effect, Some((effect, ticks)));
    }
  }

  #[test]
  fn spec_7_2_3_stew_durations_are_60_140_220() {
    assert_eq!(STEW_FLOWERS.map(|(_, _, t)| t), [60, 140, 220]);
  }

  #[test]
  fn plain_results_carry_no_stew_effect() {
    let c = content();
    let mut g = CraftingGrid::new(2);
    put(&mut g, 0, ItemKind::Bowl, 1);
    put(&mut g, 1, ItemKind::Block(BlockKind::BrownMushroom), 1);
    put(&mut g, 2, ItemKind::Block(BlockKind::RedMushroom), 1);
    let m = g.find_match(c).expect("mushroom stew");
    assert_eq!(m.result.def(c).kind, ItemKind::Food(FoodKind::MushroomStew));
    assert_eq!(m.result.stew_effect, None);
  }

  #[test]
  fn take_all_empties_the_grid() {
    let mut g = CraftingGrid::new(3);
    put(&mut g, 0, OAK_LOG, 3);
    put(&mut g, 8, ItemKind::Stick, 1);
    assert_eq!(g.take_all().len(), 2);
    assert_eq!(g, CraftingGrid::new(3));
  }

  #[test]
  fn r547_eight_arrows_around_a_lingering_potion_make_tipped_arrows() {
    let c = content();
    let mut g = CraftingGrid::new(3);
    for i in 0..9 {
      put(&mut g, i, ItemKind::Arrow, 1);
    }
    let poison = haiku_content::PotionType::new(
      haiku_content::PotionBase::Poison,
      haiku_content::PotionTier::Long,
    );
    *g.cell_mut(4) = Some(
      ItemStack::of(ItemKind::LingeringPotion, 1, c).with_potion(poison, c),
    );
    let m = g.find_match(c).expect("a tipped arrow recipe");
    assert_eq!(m.result.def(c).kind, ItemKind::TippedArrow);
    assert_eq!(m.result.count, 8);
    assert_eq!(m.result.potion, Some(poison), "the potion carries over");
  }

  /// What a grid `width` wide makes with one `kind` in each cell of `at`.
  fn made_of(
    width: u8,
    at: &[usize],
    kind: ItemKind,
  ) -> Option<(ItemKind, u8)> {
    let mut g = CraftingGrid::new(width);
    for &i in at {
      put(&mut g, i, kind, 1);
    }
    result_kind(&g)
  }

  #[test]
  fn r572_two_iron_ingots_make_the_plate_in_a_row_and_shears_aslant() {
    let iron = ItemKind::IronIngot;
    let plate = ItemKind::Block(BlockKind::HeavyWeightedPressurePlate);
    assert_eq!(made_of(2, &[0, 1], iron), Some((plate, 1)), "L2847");
    assert_eq!(made_of(3, &[7, 8], iron), Some((plate, 1)), "L2847");
    let shears = Some((ItemKind::Shears, 1));
    assert_eq!(made_of(2, &[1, 2], iron), shears, "L2825");
    assert_eq!(made_of(2, &[0, 3], iron), shears, "L2825, mirrored");
    assert_eq!(made_of(3, &[4, 6], iron), shears, "L2825");
  }

  #[test]
  fn r572_four_bricks_make_bricks_in_a_square_and_a_pot_in_a_diamond() {
    let bricks = ItemKind::Block(BlockKind::Rock(
      haiku_content::RockKind::Bricks,
    ));
    let square = made_of(2, &[0, 1, 2, 3], ItemKind::Brick);
    assert_eq!(square, Some((bricks, 1)), "L2841");
    let corner = made_of(3, &[4, 5, 7, 8], ItemKind::Brick);
    assert_eq!(corner, Some((bricks, 1)), "L2841");
    let diamond = made_of(3, &[1, 3, 5, 7], ItemKind::Brick);
    let pot = ItemKind::Block(BlockKind::DecoratedPot);
    assert_eq!(diamond, Some((pot, 1)), "L2853");
  }

  #[test]
  fn r572_a_stripped_log_gives_the_planks_its_log_gives() {
    for wood in WoodType::ALL {
      let log = ItemKind::Block(BlockKind::Log(wood));
      let stripped = ItemKind::Block(BlockKind::StrippedLog(wood));
      let planks = ItemKind::Block(BlockKind::Planks(wood));
      let count = if wood == WoodType::Bamboo { 2 } else { 4 };
      let want = Some((planks, count));
      assert_eq!(made_of(2, &[0], log), want, "{wood:?}, L2831");
      assert_eq!(made_of(2, &[0], stripped), want, "{wood:?}, L2831");
    }
  }

  #[test]
  fn r572_soul_soil_makes_soul_torches_as_soul_sand_does() {
    let torch = ItemKind::Block(BlockKind::SoulTorch);
    for ground in [BlockKind::SoulSand, BlockKind::SoulSoil] {
      let mut g = CraftingGrid::new(3);
      put(&mut g, 1, ItemKind::Coal, 1);
      put(&mut g, 4, ItemKind::Stick, 1);
      put(&mut g, 7, ItemKind::Block(ground), 1);
      assert_eq!(result_kind(&g), Some((torch, 4)), "{ground:?}, L2847");
    }
  }

  #[test]
  fn r572_a_moss_block_makes_mossy_blocks_as_a_vine_does() {
    use haiku_content::RockKind;
    for (base, mossy) in [
      (RockKind::Cobblestone, RockKind::MossyCobblestone),
      (RockKind::StoneBricks, RockKind::MossyStoneBricks),
    ] {
      let want = ItemKind::Block(BlockKind::Rock(mossy));
      for green in [BlockKind::Vine, BlockKind::MossBlock] {
        let mut g = CraftingGrid::new(2);
        put(&mut g, 0, ItemKind::Block(BlockKind::Rock(base)), 1);
        put(&mut g, 1, ItemKind::Block(green), 1);
        let got = result_kind(&g);
        assert_eq!(got, Some((want, 1)), "{base:?} and {green:?}, L2842");
      }
    }
  }
}
