//! CraftingGrid: a 2 by 2 or 3 by 3 grid (7.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  stew_effect_of, Content, FoodKind, Ingredient, ItemId, ItemKind, Recipe,
  ShapedRecipe, ShapelessRecipe, StatusEffect,
};
use haiku_content::{mix_dye_colors, ArmsRecipe, BannerArms, DyeRecipe};
use haiku_core::Rgb;

use crate::{CraftMatch, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Side of the player inventory grid (Spec 7.2.1 (L2805)).
const PLAYER_GRID_WIDTH: u8 = 2;

/// Side of the Crafting Table grid (L2805).
const TABLE_GRID_WIDTH: u8 = 3;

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
  /// Suspicious Stew result carries its flower's effect, which nothing on
  /// the item shows (suspicious stew document, 6.1; R596).
  ///
  /// # Panics
  ///
  /// When a recipe's count exceeds its item's stack size, or a stew
  /// recipe holds no flower of the document's table.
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
      Recipe::Arms(r) => self.arms_pair(r).map(|_| false),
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
  /// gives the item put in, dyed (R565). A recipe for arms gives the bare
  /// item put in with those of the banner (R652).
  fn result_of(&self, recipe: &Recipe, c: &Content) -> ItemStack {
    if let Recipe::Dye(r) = recipe {
      return self.dyed_result(r, c);
    }
    if let Recipe::Arms(r) = recipe {
      return self.arms_result(r, c);
    }
    let (item, count) = recipe.result();
    let mut out = ItemStack::new(item, count, c);
    if out.def(c).kind == ItemKind::Food(FoodKind::SuspiciousStew) {
      out.stew_effects = vec![self.stew_effect(c)];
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

  /// The effect the grid's flower gives a stew, with its ticks (suspicious
  /// stew document, 5; R596).
  fn stew_effect(&self, c: &Content) -> (StatusEffect, u32) {
    let of_stack = |stack: &ItemStack| match stack.def(c).kind {
      ItemKind::Block(kind) => stew_effect_of(kind),
      _ => None,
    };
    let found = self.cells.iter().flatten().find_map(of_stack);
    found.expect("a Suspicious Stew recipe holds a flower of the table")
  }

  /// The two stacks of the recipe for arms `r` when the filled cells are
  /// exactly those, in any place: the bare one, and the banner that gives
  /// its arms (L2863, L2864; R652). A shield that has arms is not bare
  /// (APPROX), and a copy is made of a banner with layers only.
  fn arms_pair(&self, r: &ArmsRecipe) -> Option<(&ItemStack, &ItemStack)> {
    let mut filled = self.cells.iter().flatten();
    let pair = (filled.next()?, filled.next()?);
    if filled.next().is_some() {
      return None;
    }
    let fits = |bare: &ItemStack, banner: &ItemStack| {
      r.base.matches(bare.item)
        && bare.arms.is_none()
        && r.banner.matches(banner.item)
        && (banner.arms.is_some() || !r.copies())
    };
    if fits(pair.0, pair.1) {
      Some(pair)
    } else if fits(pair.1, pair.0) {
      Some((pair.1, pair.0))
    } else {
      None
    }
  }

  /// One craft of the recipe for arms `r` (R652). A shield keeps all that
  /// it has, its wear, its enchantments, its name and the mark of a kit,
  /// and takes the field and the layers of the banner. A copy gives two of
  /// the banner with the layers, with its name if it has one: the copy, and
  /// the one that was put in (L2863).
  ///
  /// # Panics
  ///
  /// When the grid does not hold `r`.
  fn arms_result(&self, r: &ArmsRecipe, c: &Content) -> ItemStack {
    let (bare, banner) =
      self.arms_pair(r).expect("the grid holds the recipe for arms");
    if r.copies() {
      return ItemStack {
        count: r.count,
        ..banner.clone()
      };
    }
    let arms: BannerArms =
      banner.shown_arms(c).expect("a banner always shows arms");
    let one = ItemStack {
      count: r.count,
      ..bare.clone()
    };
    one.with_arms(arms, c)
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
  /// of wings at their last point, the enchantments, the name and the trim.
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
  use haiku_content::{
    BlockKind, DyeColor, SmallFlower, ToolKind, ToolMaterial, WoodType,
  };

  fn content() -> &'static Content {
    Content::get()
  }

  fn put(g: &mut CraftingGrid, i: usize, kind: ItemKind, n: u8) {
    *g.cell_mut(i) = Some(ItemStack::of(kind, n, content()));
  }

  /// A red field with a white chevron.
  fn chevron() -> BannerArms {
    use haiku_content::{BannerLayer, BannerPattern};
    BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Chevron,
      dye: DyeColor::White,
    })
  }

  /// `n` red banners, with the layers of `chevron` or plain.
  fn red_banner(n: u8, shown: bool) -> ItemStack {
    let kind = ItemKind::Block(BlockKind::Banner(DyeColor::Red));
    let plain = ItemStack::of(kind, n, content());
    if shown {
      plain.with_arms(chevron(), content())
    } else {
      plain
    }
  }

  /// A 2 by 2 grid with the stacks `held` in its first cells.
  fn grid_of(held: &[&ItemStack]) -> CraftingGrid {
    let mut g = CraftingGrid::new(2);
    for (i, stack) in held.iter().enumerate() {
      *g.cell_mut(i) = Some((*stack).clone());
    }
    g
  }

  #[test]
  fn r652_a_banner_with_layers_and_a_plain_one_give_two_with_layers() {
    let c = content();
    let (shown, plain) = (red_banner(3, true), red_banner(5, false));
    for held in [[&shown, &plain], [&plain, &shown]] {
      let mut g = grid_of(&held);
      let m = g.find_match(c).expect("a copy (L2863)");
      assert_eq!(m.result, red_banner(2, true));
      assert!(g.consume(&m, c).is_empty());
      let left: Vec<u8> =
        (0..2).filter_map(|i| g.cell(i)).map(|s| s.count).collect();
      let want: Vec<u8> = held.iter().map(|s| s.count - 1).collect();
      assert_eq!(left, want, "one of each is used");
    }
  }

  #[test]
  fn r652_a_copy_needs_one_plain_banner_of_the_same_colour() {
    let c = content();
    let (shown, plain) = (red_banner(1, true), red_banner(1, false));
    let blue = ItemKind::Block(BlockKind::Banner(DyeColor::Blue));
    let blue = ItemStack::of(blue, 1, c);
    for held in [
      vec![&shown, &shown],
      vec![&plain, &plain],
      vec![&shown, &blue],
      vec![&shown, &plain, &plain],
      vec![&shown],
    ] {
      assert_eq!(grid_of(&held).find_match(c), None, "{held:?}");
    }
  }

  #[test]
  fn r652_a_shield_takes_the_arms_of_a_banner_and_keeps_all_it_has() {
    use haiku_content::Enchantment;
    let c = content();
    let mut shield = ItemStack::of(ItemKind::Shield, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 3)], c)
      .with_vanishing(c);
    shield.damage = 100;
    shield.name = Some("Wall".to_string());
    let banner = red_banner(2, true);
    let mut g = grid_of(&[&banner, &shield]);
    let m = g.find_match(c).expect("a shield with arms (L2864)");
    let want = ItemStack {
      arms: Some(chevron()),
      ..shield.clone()
    };
    assert_eq!(m.result, want);
    g.consume(&m, c);
    assert_eq!(g.cell(0).map(|s| s.count), Some(1), "one banner is used");
    assert!(g.cell(1).is_none());
    // A plain banner gives its field alone.
    let g = grid_of(&[&shield, &red_banner(1, false)]);
    let plain = g.find_match(c).expect("a red shield").result;
    let field = DyeColor::Red;
    assert_eq!(plain.arms, Some(BannerArms::plain(field)));
  }

  #[test]
  fn r652_a_shield_with_arms_takes_no_second_banner() {
    let c = content();
    let shield =
      ItemStack::of(ItemKind::Shield, 1, c).with_arms(chevron(), c);
    let g = grid_of(&[&shield, &red_banner(1, true)]);
    assert_eq!(g.find_match(c), None);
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

  /// The stew of a bowl, the two `mushrooms` and `flower` in a 2 by 2 grid,
  /// or `None`. They lie, in this order, in the cells `cells` (R596).
  fn stew_of(
    mushrooms: (BlockKind, BlockKind),
    flower: BlockKind,
    cells: [usize; 4],
  ) -> Option<ItemStack> {
    let mut g = CraftingGrid::new(2);
    put(&mut g, cells[0], ItemKind::Bowl, 1);
    put(&mut g, cells[1], ItemKind::Block(mushrooms.0), 1);
    put(&mut g, cells[2], ItemKind::Block(mushrooms.1), 1);
    put(&mut g, cells[3], ItemKind::Block(flower), 1);
    g.find_match(content()).map(|m| m.result)
  }

  #[test]
  fn r596_test_1_two_red_mushrooms_and_an_allium_give_fire_resistance() {
    // Suspicious stew document, 10.1.
    let c = content();
    let red = BlockKind::RedMushroom;
    let allium = BlockKind::Flower(SmallFlower::Allium);
    let stew = stew_of((red, red), allium, [0, 1, 2, 3]).expect("a stew");
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    assert_eq!((stew.def(c).kind, stew.count), (kind, 1));
    let effects = [(StatusEffect::FireResistance, 60)];
    assert_eq!(stew.stew_effects, effects);
  }

  #[test]
  fn r596_any_two_mushrooms_and_any_flower_in_any_cells_give_a_stew() {
    let red = BlockKind::RedMushroom;
    let brown = BlockKind::BrownMushroom;
    let shelf = BlockKind::ShelfMushroom;
    let kinds = [red, brown, shelf];
    let flowers: Vec<BlockKind> = BlockKind::all()
      .into_iter()
      .filter(|&kind| stew_effect_of(kind).is_some())
      .collect();
    assert_eq!(flowers.len(), 17, "the flowers of the document");
    for flower in flowers {
      let effect = stew_effect_of(flower).expect("just filtered");
      for first in kinds {
        for second in kinds {
          for cells in [[0, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2]] {
            let stew = stew_of((first, second), flower, cells);
            let stew = stew.expect("a stew for each");
            assert_eq!(stew.stew_effects, [effect], "{flower:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r596_one_recipe_gives_every_stew_so_the_book_hides_the_flower() {
    let c = content();
    let stew = c.items.id(ItemKind::Food(FoodKind::SuspiciousStew));
    let recipes = c.recipes.all().iter();
    assert_eq!(recipes.filter(|r| r.result().0 == stew).count(), 1);
    // A plant that is no flower of the table gives none.
    let red = BlockKind::RedMushroom;
    assert!(stew_of((red, red), red, [0, 1, 2, 3]).is_none());
  }

  #[test]
  fn r596_test_2_two_stews_have_one_name_and_one_picture() {
    // Suspicious stew document, 10.1: a poppy stew and a lily of the
    // valley stew are the same item, which is all that names it and draws
    // it. They differ in the stored list alone.
    let red = BlockKind::RedMushroom;
    let of = |flower| {
      let kind = BlockKind::Flower(flower);
      stew_of((red, red), kind, [0, 1, 2, 3]).expect("a stew")
    };
    let poppy = of(SmallFlower::Poppy);
    let mut lily = of(SmallFlower::LilyOfTheValley);
    assert_ne!(poppy, lily);
    lily.stew_effects = poppy.stew_effects.clone();
    assert_eq!(poppy, lily);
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
    assert!(m.result.stew_effects.is_empty());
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
