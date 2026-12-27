//! The hidden inventory of a villager and the food in it: its points, a
//! meal, what it gives away, and the baking of a farmer (villager document,
//! 8.1 to 8.4; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  villager_food_points, BlockKind, Content, FoodKind, ItemKind, MEAL_POINTS,
};
use haiku_items::ItemStack;

use super::{Villager, PACK_SLOTS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The items that a villager keeps of a stack that is not more than half
/// full, when it gives of it (villager document, 8.3).
const KEEP_ITEMS: u8 = 24;

/// A farmer bakes while it holds this much bread or less (villager document,
/// 8.2, marked (V) there).
const BREAD_ENOUGH: u32 = 36;

/// The wheat in one bread (villager document, 8.2).
const WHEAT_PER_BREAD: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Villager {
  /// The items of `item` in its inventory.
  pub fn count_of(&self, item: ItemKind, c: &Content) -> u32 {
    self
      .stacks()
      .filter(|stack| stack.def(c).kind == item)
      .map(|stack| u32::from(stack.count))
      .sum()
  }

  /// Its food points: those of the food in its inventory and those left over
  /// from earlier meals (villager document, 8.3).
  pub fn food_points(&self, c: &Content) -> u32 {
    let held: u32 = self
      .stacks()
      .filter_map(|stack| {
        let points = villager_food_points(stack.def(c).kind)?;
        Some(u32::from(points) * u32::from(stack.count))
      })
      .sum();
    held + u32::from(self.food)
  }

  /// Puts `stack` into its inventory and returns what does not fit.
  pub(crate) fn stow(
    &mut self,
    stack: ItemStack,
    c: &Content,
  ) -> Option<ItemStack> {
    self.pack.insert(stack, c)
  }

  /// Takes `n` items of `item` out of its inventory, for good. Takes nothing
  /// and returns false when it has fewer.
  pub(crate) fn use_up(
    &mut self,
    item: ItemKind,
    n: u32,
    c: &Content,
  ) -> bool {
    if self.count_of(item, c) < n {
      return false;
    }
    for _ in 0..n {
      let at = self
        .slot_with(|stack| stack.def(c).kind == item)
        .expect("the items were counted");
      self.pack.take_one(at).expect("the slot holds the item");
    }
    true
  }

  /// Eats until it has 12 food points and spends them, one meal of the
  /// breeding rule (villager document, 8.4, step 2). It eats from the first
  /// slot on that holds food (APPROX), and what it eats too much stays for
  /// the next meal. Changes nothing and returns false when its points are
  /// too few.
  pub fn eat_meal(&mut self, c: &Content) -> bool {
    if self.food_points(c) < u32::from(MEAL_POINTS) {
      return false;
    }
    while self.food < MEAL_POINTS {
      let at = self
        .slot_with(|stack| is_food(stack, c))
        .expect("the points that lack are in the inventory");
      let eaten = self.pack.take_one(at).expect("the slot holds food");
      self.food += villager_food_points(eaten.def(c).kind)
        .expect("the slot holds food");
    }
    self.food -= MEAL_POINTS;
    true
  }

  /// Takes out the food that it gives to a hungry villager: of the first
  /// stack of food that it gives of at all (villager document, 8.3; which
  /// stack is APPROX). `None` when it keeps everything.
  pub fn spare_food(&mut self, c: &Content) -> Option<ItemStack> {
    (0..PACK_SLOTS).find_map(|i| self.spare(i, |s| is_food(s, c), c))
  }

  /// Takes out the wheat that a farmer gives to another farmer, once it
  /// holds more than half a stack (villager document, 8.3). `None` when it
  /// keeps everything.
  pub fn spare_wheat(&mut self, c: &Content) -> Option<ItemStack> {
    let wheat = |s: &ItemStack| s.def(c).kind == ItemKind::Wheat;
    let id = c.items.id(ItemKind::Wheat);
    let stack = u32::from(c.items.def(id).max_stack);
    if self.count_of(ItemKind::Wheat, c) <= stack / 2 {
      return None;
    }
    (0..PACK_SLOTS).find_map(|i| self.spare(i, wheat, c))
  }

  /// The first slot whose item can be planted on farmland, with the crop it
  /// grows into (villager document, 8.2; which of several is APPROX).
  pub(crate) fn plantable(&self, c: &Content) -> Option<(usize, BlockKind)> {
    (0..PACK_SLOTS).find_map(|i| {
      let crop = self.pack.slot(i)?.def(c).places?;
      matches!(crop, BlockKind::Crop(_)).then_some((i, crop))
    })
  }

  /// Bakes 3 wheat into 1 bread as often as it can while it holds 36 bread
  /// or fewer (villager document, 8.2). Returns the bread that it made. It
  /// stops when a bread has no room.
  pub(crate) fn bake(&mut self, c: &Content) -> u32 {
    let bread = ItemKind::Food(FoodKind::Bread);
    let mut made = 0;
    while self.count_of(bread, c) <= BREAD_ENOUGH {
      let before = self.pack.clone();
      if !self.use_up(ItemKind::Wheat, WHEAT_PER_BREAD, c) {
        break;
      }
      if self.stow(ItemStack::of(bread, 1, c), c).is_some() {
        self.pack = before;
        break;
      }
      made += 1;
    }
    made
  }

  /// The stacks of its inventory, in slot order.
  fn stacks(&self) -> impl Iterator<Item = &ItemStack> {
    (0..PACK_SLOTS).filter_map(move |i| self.pack.slot(i))
  }

  /// The first slot that holds a stack which `wanted` names.
  fn slot_with(&self, wanted: impl Fn(&ItemStack) -> bool) -> Option<usize> {
    (0..PACK_SLOTS).find(|&i| self.pack.slot(i).is_some_and(&wanted))
  }

  /// Takes out what the slot `i` gives away when `wanted` names its stack:
  /// half of a stack that is more than half full, else what exceeds 24
  /// items (villager document, 8.3). It never gives its last item.
  fn spare(
    &mut self,
    i: usize,
    wanted: impl Fn(&ItemStack) -> bool,
    c: &Content,
  ) -> Option<ItemStack> {
    if !self.pack.slot(i).is_some_and(wanted) {
      return None;
    }
    let slot = self.pack.slot_mut(i).as_mut();
    let stack = slot.expect("the slot holds the stack that was named");
    let given = if stack.count > stack.max_stack(c) / 2 {
      stack.count / 2
    } else {
      stack.count.saturating_sub(KEEP_ITEMS)
    };
    (given > 0).then(|| stack.split(given))
  }
}

/// Whether `stack` is food to a villager.
fn is_food(stack: &ItemStack, c: &Content) -> bool {
  villager_food_points(stack.def(c).kind).is_some()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{CropKind, SeedKind};

  /// Bread, the food of 4 points.
  const BREAD: ItemKind = ItemKind::Food(FoodKind::Bread);

  /// Carrots, a food of 1 point.
  const CARROT: ItemKind = ItemKind::Food(FoodKind::Carrot);

  /// A villager with the stacks `items` in its first slots.
  fn holding(items: &[(ItemKind, u8)]) -> Villager {
    let c = Content::get();
    let mut villager = Villager::unsettled();
    for (i, &(kind, count)) in items.iter().enumerate() {
      *villager.pack.slot_mut(i) = Some(ItemStack::of(kind, count, c));
    }
    villager
  }

  /// The kind and the count of `stack`.
  fn part(stack: Option<ItemStack>) -> Option<(ItemKind, u8)> {
    stack.map(|s| (s.def(Content::get()).kind, s.count))
  }

  #[test]
  fn r575_three_bread_make_one_meal() {
    // Villager document 8.3 and 8.4, and test 4 of section 14.1.
    let c = Content::get();
    let mut villager = holding(&[(BREAD, 3)]);
    assert_eq!(villager.food_points(c), 12);
    assert!(villager.eat_meal(c));
    assert_eq!(villager.food_points(c), 0);
    assert_eq!(villager.count_of(BREAD, c), 0);
    assert!(!villager.eat_meal(c));
  }

  #[test]
  fn r575_what_is_eaten_too_much_stays_for_the_next_meal() {
    let c = Content::get();
    let mut villager = holding(&[(CARROT, 10), (BREAD, 1)]);
    assert_eq!(villager.food_points(c), 14);
    assert!(villager.eat_meal(c), "10 carrots, then the bread");
    assert_eq!(villager.food, 2);
    assert_eq!(villager.food_points(c), 2);
    // With 11 points there is no meal, and nothing is eaten.
    let mut hungry = holding(&[(CARROT, 3), (BREAD, 2)]);
    assert!(!hungry.eat_meal(c));
    assert_eq!(hungry, holding(&[(CARROT, 3), (BREAD, 2)]));
  }

  #[test]
  fn r575_a_villager_gives_half_a_stack_or_what_exceeds_24() {
    // Villager document 8.3.
    let c = Content::get();
    for (count, given) in
      [(64, 32), (33, 16), (32, 8), (25, 1), (24, 0), (1, 0)]
    {
      let mut villager = holding(&[(ItemKind::Wheat, 5), (BREAD, count)]);
      let want = (given > 0).then_some((BREAD, given));
      assert_eq!(part(villager.spare_food(c)), want, "of {count}");
      let left = u32::from(count - given);
      assert_eq!(villager.count_of(BREAD, c), left);
    }
    // The first stack that gives anything does.
    let mut villager = holding(&[(CARROT, 20), (BREAD, 40)]);
    assert_eq!(part(villager.spare_food(c)), Some((BREAD, 20)));
  }

  #[test]
  fn r575_a_farmer_gives_wheat_from_more_than_half_a_stack() {
    let c = Content::get();
    let mut rich = holding(&[(BREAD, 64), (ItemKind::Wheat, 33)]);
    let given = part(rich.spare_wheat(c));
    assert_eq!(given, Some((ItemKind::Wheat, 16)));
    let mut poor = holding(&[(BREAD, 64), (ItemKind::Wheat, 32)]);
    assert_eq!(poor.spare_wheat(c), None);
  }

  #[test]
  fn r575_three_wheat_make_a_bread_up_to_37() {
    // Villager document 8.2: "as long as it holds 36 bread or fewer".
    let c = Content::get();
    let mut villager = holding(&[(ItemKind::Wheat, 8)]);
    assert_eq!(villager.bake(c), 2);
    assert_eq!(villager.count_of(ItemKind::Wheat, c), 2);
    assert_eq!(villager.count_of(BREAD, c), 2);
    let mut full = holding(&[(BREAD, 35), (ItemKind::Wheat, 64)]);
    assert_eq!(full.bake(c), 2);
    assert_eq!(full.count_of(BREAD, c), 37);
    assert_eq!(full.count_of(ItemKind::Wheat, c), 58);
  }

  #[test]
  fn r575_a_bread_without_room_costs_no_wheat() {
    let c = Content::get();
    let mut items = [(ItemKind::BoneMeal, 64); PACK_SLOTS];
    items[3] = (ItemKind::Wheat, 7);
    let mut crowded = holding(&items);
    assert_eq!(crowded.bake(c), 0);
    assert_eq!(crowded, holding(&items));
    // The last three free their own slot.
    items[3] = (ItemKind::Wheat, 3);
    let mut crowded = holding(&items);
    assert_eq!(crowded.bake(c), 1);
    assert_eq!(part(crowded.pack.take_one(3)), Some((BREAD, 1)));
  }

  #[test]
  fn r575_the_first_slot_with_a_seed_is_planted() {
    // Villager document 8.2: wheat grows from its seeds, a carrot from
    // itself, and bread from nothing.
    let c = Content::get();
    let seeds = ItemKind::Seeds(SeedKind::Beetroot);
    let villager = holding(&[(BREAD, 1), (CARROT, 1), (seeds, 1)]);
    let carrots = BlockKind::Crop(CropKind::Carrots);
    assert_eq!(villager.plantable(c), Some((1, carrots)));
    let villager = holding(&[(ItemKind::Wheat, 1), (seeds, 1)]);
    let beetroots = BlockKind::Crop(CropKind::Beetroots);
    assert_eq!(villager.plantable(c), Some((1, beetroots)));
    assert_eq!(holding(&[(BREAD, 1)]).plantable(c), None);
  }

  #[test]
  fn r575_items_are_used_up_all_or_none() {
    let c = Content::get();
    let mut villager = holding(&[(CARROT, 2), (BREAD, 1), (CARROT, 2)]);
    assert!(!villager.use_up(CARROT, 5, c));
    assert_eq!(villager.count_of(CARROT, c), 4);
    assert!(villager.use_up(CARROT, 3, c));
    assert_eq!(villager.count_of(CARROT, c), 1);
    assert_eq!(villager.count_of(BREAD, c), 1);
  }
}
