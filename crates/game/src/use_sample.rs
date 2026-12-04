//! UseSample: the use button and the eating state of one tick, as the
//! `USE` line holds them (stage 13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemUse};
use haiku_items::Hand;
use haiku_player::PlayerInput;

use crate::session::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The highest hunger, which a food can be eaten below unless it is
/// always edible (Spec 9.3.1).
const HUNGER_MAX: i32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The use button and the eating state of one tick (stage 13).
///
/// `held_use` and `pressed_use` are the values the game builds into the
/// tick's `PlayerInput`. The rest is read from the open session after the
/// tick ran, so a meal that began on this tick shows its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseSample {
  /// The use button as the input carries it (`use_held`).
  pub held_use: bool,
  /// The use press of the tick (`use_item`).
  pub pressed_use: bool,
  /// The number of open screens.
  pub open_screens: usize,
  /// The kind of the item use in progress, or `None`.
  pub using: Option<ItemUse>,
  /// The ticks the item use in progress has run, or zero.
  pub using_ticks: u32,
  /// The name of the main-hand item, or empty when the hand is empty.
  pub hand: &'static str,
  /// The hunger of the player, the food level.
  pub food_level: i32,
  /// Whether the main hand holds a meal that can be started now.
  pub eat_able: bool,
  /// The eating time of the main-hand food, or -1 with no food.
  pub eat_ticks: i64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UseSample {
  /// Whether a meal can be started: the item has food data, its use is
  /// eating, and the hunger is below the maximum or the food is always
  /// edible (Spec 9.3.5). Mirrors the rule that starts a meal.
  pub fn can_start_meal(
    has_food: bool,
    kind: ItemUse,
    always_edible: bool,
    level: i32,
  ) -> bool {
    has_food && kind == ItemUse::Eat && (level < HUNGER_MAX || always_edible)
  }

  /// Reads the sample of the open session for `input`, with
  /// `open_screens` menus open. Nothing is changed.
  pub fn read(
    session: &Session,
    c: &'static Content,
    input: &PlayerInput,
    open_screens: usize,
  ) -> UseSample {
    let (using, using_ticks) = match session.player.using {
      Some(state) => (Some(state.kind), state.ticks),
      None => (None, 0),
    };
    let level = session.player.food.level;
    let (hand, eat_able, eat_ticks) =
      match session.player.inventory.hand(Hand::Main) {
        Some(stack) => {
          let def = stack.def(c);
          let (has_food, always, ticks) = match def.food.as_ref() {
            Some(food) => {
              (true, food.always_edible, i64::from(food.eat_ticks))
            }
            None => (false, false, -1),
          };
          let eat_able =
            UseSample::can_start_meal(has_food, def.use_kind, always, level);
          (def.name, eat_able, ticks)
        }
        None => ("", false, -1),
      };
    UseSample {
      held_use: input.use_held,
      pressed_use: input.use_item,
      open_screens,
      using,
      using_ticks,
      hand,
      food_level: level,
      eat_able,
      eat_ticks,
    }
  }

  /// Whether `other` holds the same use button state and eating state as
  /// this sample. The ticks of an item use change on every tick of a
  /// meal, and the press lasts one tick, so neither counts.
  pub fn same_state(&self, other: &UseSample) -> bool {
    self.held_use == other.held_use
      && self.open_screens == other.open_screens
      && self.using == other.using
      && self.hand == other.hand
      && self.food_level == other.food_level
      && self.eat_able == other.eat_able
      && self.eat_ticks == other.eat_ticks
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A sample with the given use button, press, and item use ticks.
  fn sample(held: bool, pressed: bool, using_ticks: u32) -> UseSample {
    UseSample {
      held_use: held,
      pressed_use: pressed,
      open_screens: 0,
      using: (using_ticks > 0).then_some(ItemUse::Eat),
      using_ticks,
      hand: "bread",
      food_level: 19,
      eat_able: true,
      eat_ticks: 32,
    }
  }

  #[test]
  fn a_food_below_full_hunger_can_be_eaten() {
    assert!(UseSample::can_start_meal(true, ItemUse::Eat, false, 19));
    assert!(UseSample::can_start_meal(true, ItemUse::Eat, false, 0));
  }

  #[test]
  fn a_food_at_full_hunger_cannot_be_eaten_unless_always_edible() {
    assert!(!UseSample::can_start_meal(true, ItemUse::Eat, false, 20));
    assert!(UseSample::can_start_meal(true, ItemUse::Eat, true, 20));
  }

  #[test]
  fn only_food_with_the_eat_use_can_start_a_meal() {
    assert!(!UseSample::can_start_meal(false, ItemUse::Eat, true, 5));
    assert!(!UseSample::can_start_meal(true, ItemUse::Block, false, 5));
  }

  #[test]
  fn same_state_ignores_the_ticks_of_an_item_use() {
    let first = sample(true, false, 3);
    let later = sample(true, false, 4);
    assert!(first.same_state(&later));
    assert!(!first.same_state(&sample(false, false, 3)));
  }

  #[test]
  fn same_state_ignores_the_press_that_lasts_one_tick() {
    let pressed = sample(true, true, 0);
    assert!(pressed.same_state(&sample(true, false, 0)));
    let mut other_hand = sample(true, false, 0);
    other_hand.hand = "";
    assert!(!pressed.same_state(&other_hand));
  }
}
