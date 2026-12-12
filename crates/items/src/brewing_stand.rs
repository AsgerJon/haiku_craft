//! BrewingStand: the stand's three bottles, ingredient, and fuel, with its
//! brew timer (potion spec, Brewing stand; Spec 7.6; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, DecodeContext, ItemKind, PotionForm, PotionType,
};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{HopperFace, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Bottle slots of a brewing stand (Spec 7.6.1).
pub const BOTTLE_SLOTS: usize = 3;

/// Ticks a brew takes at speed 1.0 (potion spec, Brewing stand; Spec
/// 7.6.1 (L2956)).
pub const BREW_TICKS: u32 = 400;

/// The brewing speed, from `context_float_provider/brewing/speed_default`
/// (potion spec, Brewing stand): 1.0. A brew takes `ceil(400 / speed)`
/// ticks.
pub const BREW_SPEED: f64 = 1.0;

/// The slot of the ingredient (potion spec, Brewing stand: slot 3).
pub const INGREDIENT_SLOT: usize = 3;

/// The slot of the fuel (potion spec, Brewing stand: slot 4).
pub const FUEL_SLOT: usize = 4;

/// The slots of the stand: three bottles, the ingredient and the fuel.
pub const STAND_SLOTS: usize = 5;

/// Brew uses one Blaze Powder gives (Spec 7.6.1 (L2956)).
pub const FUEL_USES_PER_POWDER: u8 = 20;

/// Field name for fuel uses above one powder's worth (crate README, Disk
/// layout; decision R83).
const FUEL_FIELD: &str = "brewing stand fuel uses";

/// Field name for a brew timer that disagrees with its brew (R402).
const BREW_FIELD: &str = "brewing stand brew time";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A brewing stand: three bottle slots, an ingredient slot, a fuel slot,
/// the fuel uses left from the last powder, and the brew in progress
/// (Spec 7.6.1).
///
/// The charges are `fuel_uses`: a powder gives 20 whenever the charges
/// are 0 (step 1 of "Each tick"), and a brew uses one when it starts. A
/// cancelled brew has used its charge.
#[derive(Clone, Debug, PartialEq)]
pub struct BrewingStand {
  /// The three bottle slots: potions to brew, and the results.
  pub bottles: [Option<ItemStack>; BOTTLE_SLOTS],
  /// The ingredient slot: one reagent per brew.
  pub ingredient: Option<ItemStack>,
  /// The fuel slot: Blaze Powder only.
  pub fuel: Option<ItemStack>,
  /// Brews left on the powder burning, 0 to 20.
  pub fuel_uses: u8,
  /// The ingredient the brew in progress started with, one item, or None
  /// when no brew is running.
  pub brew_reagent: Option<ItemStack>,
  /// Ticks of the brew in progress left, 0 when none is running.
  pub brew_left: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BrewingStand {
  /// An empty stand with no fuel and no brew.
  pub fn new() -> BrewingStand {
    BrewingStand {
      bottles: [None, None, None],
      ingredient: None,
      fuel: None,
      fuel_uses: 0,
      brew_reagent: None,
      brew_left: 0,
    }
  }

  /// Ticks of the brew in progress already done, 0 when none runs.
  pub fn progress_ticks(&self) -> u32 {
    match self.brew_reagent {
      Some(_) => BREW_TICKS - self.brew_left,
      None => 0,
    }
  }

  /// The ticks a brew takes: `ceil(400 / speed)` (potion spec, Brewing
  /// stand, step 4 of "Each tick").
  pub fn brew_time() -> u32 {
    (f64::from(BREW_TICKS) / BREW_SPEED).ceil() as u32
  }

  /// One tick of the stand, by the five steps of "Each tick" in the
  /// potion spec (R547). Returns the stacks that drop on top of the
  /// stand: the crafting remainder of the fuel or the ingredient that
  /// found its slot taken.
  ///
  /// 1. With no charges and fuel in slot 4, one fuel item is taken and
  ///    the charges become 20 (its remainder takes its place or drops).
  /// 2. The stand can brew when the ingredient is a brewing ingredient and
  ///    some bottle slot has a recipe for it.
  /// 3. A brew that runs counts its timer down; it is cancelled, with the
  ///    timer at 0, if the stand can no longer brew or the ingredient is
  ///    another item.
  /// 4. With no brew running, a stand that can brew and has a charge uses
  ///    one, sets the timer to `brew_time` and remembers the ingredient.
  /// 5. At timer 0 each bottle slot with a recipe becomes its output, and
  ///    one ingredient is used up.
  ///
  /// A brew that started in step 4 does not count down in the same tick,
  /// and a stand that finished a brew starts the next one on the next
  /// tick (the steps read as one if-else chain: step 4 only follows a
  /// tick with no brew running).
  pub fn tick(&mut self, c: &Content) -> Vec<ItemStack> {
    let mut drops = Vec::new();
    self.take_fuel(c, &mut drops);
    let brewable = self.can_brew(c);
    if self.brew_reagent.is_some() {
      self.brew_left = self.brew_left.saturating_sub(1);
      if !brewable || !self.reagent_unchanged(c) {
        self.brew_reagent = None;
        self.brew_left = 0;
      } else if self.brew_left == 0 {
        self.finish(c, &mut drops);
        self.brew_reagent = None;
      }
    } else if brewable && self.fuel_uses > 0 {
      self.start(c);
    }
    drops
  }

  /// Step 1: burns one fuel item for 20 charges when none are left.
  fn take_fuel(&mut self, c: &Content, drops: &mut Vec<ItemStack>) {
    if self.fuel_uses > 0 {
      return;
    }
    let is_fuel = self
      .fuel
      .as_ref()
      .is_some_and(|f| f.def(c).kind == ItemKind::BlazePowder);
    if !is_fuel {
      return;
    }
    let burnt = take_one(&mut self.fuel).expect("the fuel slot holds fuel");
    self.fuel_uses = FUEL_USES_PER_POWDER;
    leave_remainder(&burnt, &mut self.fuel, c, drops);
  }

  /// Whether the ingredient slot still holds the reagent of the brew.
  fn reagent_unchanged(&self, c: &Content) -> bool {
    match (&self.ingredient, &self.brew_reagent) {
      (Some(now), Some(started)) => {
        now.def(c).kind == started.def(c).kind
      }
      _ => false,
    }
  }

  /// Step 2: whether the stand can brew now: the ingredient is a brewing
  /// ingredient and at least one bottle slot has a recipe for it.
  pub fn can_brew(&self, c: &Content) -> bool {
    let Some(reagent) = self.ingredient.as_ref() else {
      return false;
    };
    let kind = reagent.def(c).kind;
    c.brewing.is_reagent(kind)
      && self.bottles.iter().any(|slot| brewed(slot, kind, c).is_some())
  }

  /// Step 4: begins a brew: one charge is used, and the reagent and the
  /// full brew time are recorded.
  fn start(&mut self, c: &Content) {
    self.fuel_uses -= 1;
    let kind = match self.ingredient.as_ref() {
      Some(reagent) => reagent.def(c).kind,
      None => panic!("a brew starts only with a reagent"),
    };
    self.brew_reagent = Some(ItemStack::of(kind, 1, c));
    self.brew_left = BrewingStand::brew_time();
  }

  /// Step 5: every bottle slot with a recipe becomes the recipe's
  /// output, and one ingredient is used up. Its crafting remainder fills
  /// slot 3 if that is empty now, and otherwise drops.
  fn finish(&mut self, c: &Content, drops: &mut Vec<ItemStack>) {
    let Some(kind) = self.ingredient.as_ref().map(|s| s.def(c).kind) else {
      return;
    };
    for slot in &mut self.bottles {
      if let Some((form, potion)) = brewed(slot, kind, c) {
        let bottle = ItemStack::of(form.item(), 1, c);
        *slot = Some(bottle.with_potion(potion, c));
      }
    }
    if let Some(used) = take_one(&mut self.ingredient) {
      leave_remainder(&used, &mut self.ingredient, c, drops);
    }
  }

  /// The stack in slot `i`: 0 to 2 the bottles, 3 the ingredient, 4 the
  /// fuel (potion spec, Brewing stand).
  ///
  /// # Panics
  ///
  /// When `i` is not below 5.
  pub fn slot(&self, i: usize) -> Option<&ItemStack> {
    match i {
      0..=2 => self.bottles[i].as_ref(),
      INGREDIENT_SLOT => self.ingredient.as_ref(),
      FUEL_SLOT => self.fuel.as_ref(),
      _ => panic!("a brewing stand has {STAND_SLOTS} slots, not {i}"),
    }
  }

  /// The slot a hopper at `face` would put one item of `stack` in, or
  /// None when it takes none (potion spec, Brewing stand, hopper access):
  /// from above only the ingredient slot, which takes a brewing
  /// ingredient; from the sides the bottle slots, which take a bottle
  /// into an empty slot, and the fuel slot, which takes fuel.
  pub fn hopper_slot_for(
    &self,
    face: HopperFace,
    stack: &ItemStack,
    c: &Content,
  ) -> Option<usize> {
    let kind = stack.def(c).kind;
    match face {
      HopperFace::Above => (c.brewing.is_reagent(kind)
        && self.has_room(INGREDIENT_SLOT, stack, c))
      .then_some(INGREDIENT_SLOT),
      HopperFace::Side => {
        if PotionForm::is_stand_bottle(kind) {
          (0..BOTTLE_SLOTS).find(|&i| self.bottles[i].is_none())
        } else if kind == ItemKind::BlazePowder
          && self.has_room(FUEL_SLOT, stack, c)
        {
          Some(FUEL_SLOT)
        } else {
          None
        }
      }
    }
  }

  /// Whether slot `i` is empty or holds a stack that `one` joins.
  fn has_room(&self, i: usize, one: &ItemStack, c: &Content) -> bool {
    match self.slot(i) {
      None => true,
      Some(have) => have.stacks_with(one) && have.count < have.max_stack(c),
    }
  }

  /// Puts one item of `stack` into slot `i`, which `hopper_slot_for`
  /// gave.
  ///
  /// # Panics
  ///
  /// When the slot has no room for it.
  pub fn hopper_insert(&mut self, i: usize, stack: &ItemStack, c: &Content) {
    assert!(self.has_room(i, stack, c), "slot {i} has no room");
    let mut one = stack.clone();
    one.count = 1;
    let target = match i {
      0..=2 => &mut self.bottles[i],
      INGREDIENT_SLOT => &mut self.ingredient,
      FUEL_SLOT => &mut self.fuel,
      _ => panic!("a brewing stand has {STAND_SLOTS} slots, not {i}"),
    };
    match target {
      Some(have) => have.count += 1,
      None => *target = Some(one),
    }
  }

  /// The slot a hopper below the stand takes one item from: the first
  /// filled of the bottle slots and the ingredient slot (potion spec,
  /// Brewing stand, hopper access). The fuel slot is never taken from.
  pub fn hopper_slot_below(&self) -> Option<usize> {
    (0..=INGREDIENT_SLOT).find(|&i| self.slot(i).is_some())
  }

  /// Takes one item from slot `i`, which `hopper_slot_below` gave.
  ///
  /// # Panics
  ///
  /// When `i` is not a bottle slot or the ingredient slot, or is empty.
  pub fn hopper_take(&mut self, i: usize) -> ItemStack {
    assert!(i <= INGREDIENT_SLOT, "slot {i} is not taken from below");
    let target = match i {
      0..=2 => &mut self.bottles[i],
      _ => &mut self.ingredient,
    };
    take_one(target).expect("the slot holds an item")
  }

  /// Writes the fields of this stand, in the order `decode` reads them.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    for slot in &self.bottles {
      ItemStack::encode_slot(slot, w, c);
    }
    ItemStack::encode_slot(&self.ingredient, w, c);
    ItemStack::encode_slot(&self.fuel, w, c);
    w.u8(self.fuel_uses);
    ItemStack::encode_slot(&self.brew_reagent, w, c);
    w.u32(self.brew_left);
  }

  /// Reads a stand written by `encode`.
  ///
  /// # Errors
  ///
  /// Any slot or reader error; `InvalidValue` for fuel uses above one
  /// powder's worth, a brew time above the brew's length, or a brew time
  /// that is zero while a brew runs, or positive while none does.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<BrewingStand, CodecError> {
    let b0 = ItemStack::decode_slot(r, ctx)?;
    let b1 = ItemStack::decode_slot(r, ctx)?;
    let b2 = ItemStack::decode_slot(r, ctx)?;
    let ingredient = ItemStack::decode_slot(r, ctx)?;
    let fuel = ItemStack::decode_slot(r, ctx)?;
    let fuel_uses = r.u8()?;
    let brew_reagent = ItemStack::decode_slot(r, ctx)?;
    let brew_left = r.u32()?;
    if fuel_uses > FUEL_USES_PER_POWDER {
      return Err(CodecError::InvalidValue {
        what: FUEL_FIELD,
        value: u64::from(fuel_uses),
      });
    }
    let running = brew_reagent.is_some();
    if brew_left > BREW_TICKS || running != (brew_left > 0) {
      return Err(CodecError::InvalidValue {
        what: BREW_FIELD,
        value: u64::from(brew_left),
      });
    }
    Ok(BrewingStand {
      bottles: [b0, b1, b2],
      ingredient,
      fuel,
      fuel_uses,
      brew_reagent,
      brew_left,
    })
  }
}

impl Default for BrewingStand {
  fn default() -> BrewingStand {
    BrewingStand::new()
  }
}

/// The form and potion type of a bottle, or None for an item that is not
/// a potion bottle. A tipped arrow is no bottle, and a potion with custom
/// data has no recipe (APPROX: the spec says brewing never makes custom
/// potions, and gives no rule for brewing one).
fn bottle_form_and_type(
  bottle: &ItemStack,
  c: &Content,
) -> Option<(PotionForm, PotionType)> {
  let form = PotionForm::of_item(bottle.def(c).kind)?;
  if !form.is_bottle() || bottle.custom_potion.is_some() {
    return None;
  }
  Some((form, bottle.potion?))
}

/// What a brew of `reagent` makes of the bottle in `slot`, or None when
/// the slot is empty or has no recipe for it.
fn brewed(
  slot: &Option<ItemStack>,
  reagent: ItemKind,
  c: &Content,
) -> Option<(PotionForm, PotionType)> {
  let (form, potion) = bottle_form_and_type(slot.as_ref()?, c)?;
  c.brewing.brew(form, potion, reagent)
}

/// Leaves the crafting remainder of the used item `used` in `slot` when
/// the slot is empty, and in `drops` otherwise (potion spec, Brewing
/// stand, steps 1 and 5).
fn leave_remainder(
  used: &ItemStack,
  slot: &mut Option<ItemStack>,
  c: &Content,
  drops: &mut Vec<ItemStack>,
) {
  let Some(kind) = used.def(c).craft_remainder else {
    return;
  };
  let remainder = ItemStack::of(kind, 1, c);
  if slot.is_none() {
    *slot = Some(remainder);
  } else {
    drops.push(remainder);
  }
}

/// Takes one item off `slot`, emptying it at its last item.
fn take_one(slot: &mut Option<ItemStack>) -> Option<ItemStack> {
  let stack = slot.as_mut()?;
  if stack.count > 1 {
    Some(stack.split(1))
  } else {
    slot.take()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{FoodKind, PotionBase, PotionTier, PotionType};

  fn content() -> &'static Content {
    Content::get()
  }

  fn plain(base: PotionBase) -> PotionType {
    PotionType::new(base, PotionTier::Normal)
  }

  fn bottle(kind: ItemKind, potion: PotionType) -> ItemStack {
    ItemStack::of(kind, 1, content()).with_potion(potion, content())
  }

  fn carrot(n: u8) -> ItemStack {
    let kind = ItemKind::Food(FoodKind::GoldenCarrot);
    ItemStack::of(kind, n, content())
  }

  fn powder(n: u8) -> ItemStack {
    ItemStack::of(ItemKind::BlazePowder, n, content())
  }

  /// A stand with one Awkward bottle, a Golden Carrot, and a powder.
  fn ready() -> BrewingStand {
    let mut stand = BrewingStand::new();
    let awkward = plain(PotionBase::Awkward);
    stand.bottles[0] = Some(bottle(ItemKind::Potion, awkward));
    stand.ingredient = Some(carrot(2));
    stand.fuel = Some(powder(1));
    stand
  }

  fn run(stand: &mut BrewingStand, ticks: u32) {
    for _ in 0..ticks {
      stand.tick(content());
    }
  }

  /// The ticks from the first tick of a brew to its end: the starting
  /// tick, then the 400 of the timer (potion spec, Brewing stand).
  const FULL: u32 = BREW_TICKS + 1;

  #[test]
  fn r402_an_ingredient_stack_brews_the_matching_potion() {
    let mut stand = ready();
    run(&mut stand, FULL);
    let made = stand.bottles[0].as_ref().expect("the bottle is kept");
    assert_eq!(made.def(content()).kind, ItemKind::Potion);
    let night = plain(PotionBase::NightVision);
    let note = "Golden Carrot on Awkward (L2964)";
    assert_eq!(made.potion, Some(night), "{note}");
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(1));
    assert!(stand.brew_reagent.is_none(), "the brew is over");
  }

  #[test]
  fn r402_one_fuel_use_is_spent_per_brew_and_a_powder_gives_twenty() {
    let mut stand = ready();
    run(&mut stand, 1);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER - 1);
    assert!(stand.fuel.is_none(), "the one powder was taken");
    run(&mut stand, BREW_TICKS - 1);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER - 1, "no new brew");
    run(&mut stand, 1);
    assert!(stand.brew_reagent.is_none(), "the brew ended at tick 401");
  }

  #[test]
  fn r402_a_stand_with_no_fuel_does_not_brew() {
    let mut stand = ready();
    stand.fuel = None;
    run(&mut stand, BREW_TICKS + 10);
    assert_eq!(
      stand.bottles[0].as_ref().and_then(|b| b.potion),
      Some(plain(PotionBase::Awkward)),
      "no fuel, no brew"
    );
    assert!(stand.brew_reagent.is_none());
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(2));
  }

  #[test]
  fn r402_changing_the_ingredient_cancels_the_brew() {
    let mut stand = ready();
    run(&mut stand, 100);
    stand.ingredient = Some(ItemStack::of(ItemKind::Diamond, 1, content()));
    run(&mut stand, 1);
    assert!(stand.brew_reagent.is_none(), "a non-reagent cancels it");
    assert_eq!(stand.brew_left, 0);
    assert_eq!(
      stand.bottles[0].as_ref().and_then(|b| b.potion),
      Some(plain(PotionBase::Awkward)),
      "a cancelled brew changes no bottle"
    );
  }

  #[test]
  fn r402_one_reagent_serves_every_bottle_in_one_brew() {
    let mut stand = ready();
    let awkward = plain(PotionBase::Awkward);
    stand.bottles[1] = Some(bottle(ItemKind::Potion, awkward));
    stand.bottles[2] = Some(bottle(ItemKind::Potion, awkward));
    run(&mut stand, FULL);
    for slot in &stand.bottles {
      let potion = slot.as_ref().and_then(|b| b.potion);
      assert_eq!(potion, Some(plain(PotionBase::NightVision)));
    }
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(1));
  }

  #[test]
  fn r402_gunpowder_and_dragon_breath_change_the_bottle_form() {
    let mut stand = BrewingStand::new();
    let water = plain(PotionBase::Water);
    stand.bottles[0] = Some(bottle(ItemKind::Potion, water));
    let powder_gun = ItemKind::Gunpowder;
    stand.ingredient = Some(ItemStack::of(powder_gun, 1, content()));
    stand.fuel = Some(powder(1));
    run(&mut stand, FULL);
    let splash = stand.bottles[0].as_ref().expect("the bottle");
    assert_eq!(splash.def(content()).kind, ItemKind::SplashPotion);
    assert_eq!(splash.potion, Some(water));
    let breath = ItemKind::DragonBreath;
    stand.ingredient = Some(ItemStack::of(breath, 1, content()));
    run(&mut stand, FULL);
    let lingering = stand.bottles[0].as_ref().expect("the bottle");
    let kind = lingering.def(content()).kind;
    assert_eq!(kind, ItemKind::LingeringPotion);
    assert_eq!(lingering.potion, Some(water));
  }

  #[test]
  fn r402_a_fresh_stand_is_empty_and_idle() {
    let stand = BrewingStand::default();
    assert_eq!(stand.bottles, [None, None, None]);
    assert_eq!(stand.progress_ticks(), 0);
    assert_eq!(stand.fuel_uses, 0);
  }

  #[test]
  fn r547_a_brew_starts_on_the_first_tick_and_ends_400_ticks_later() {
    let mut stand = ready();
    run(&mut stand, 1);
    assert_eq!(stand.brew_left, BREW_TICKS, "step 4 sets the timer");
    assert_eq!(stand.progress_ticks(), 0);
    run(&mut stand, BREW_TICKS - 1);
    assert_eq!(stand.brew_left, 1);
    let before = stand.bottles[0].as_ref().and_then(|b| b.potion);
    assert_eq!(before, Some(plain(PotionBase::Awkward)), "not yet");
    run(&mut stand, 1);
    let after = stand.bottles[0].as_ref().and_then(|b| b.potion);
    assert_eq!(after, Some(plain(PotionBase::NightVision)), "at 400");
    assert_eq!(BrewingStand::brew_time(), 400, "speed 1.0");
  }

  #[test]
  fn r547_step_one_burns_a_powder_whenever_the_charges_are_out() {
    let mut stand = BrewingStand::new();
    stand.fuel = Some(powder(3));
    run(&mut stand, 1);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER, "20 charges");
    assert_eq!(stand.fuel.as_ref().map(|s| s.count), Some(2));
    run(&mut stand, 5);
    assert_eq!(stand.fuel.as_ref().map(|s| s.count), Some(2), "kept");
  }

  #[test]
  fn r547_a_reagent_no_bottle_takes_burns_no_charge_and_brews_nothing() {
    let mut stand = ready();
    let water = plain(PotionBase::Water);
    stand.bottles[0] = Some(bottle(ItemKind::Potion, water));
    run(&mut stand, FULL);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER, "charged, unused");
    assert!(stand.brew_reagent.is_none());
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(2));
  }

  #[test]
  fn r547_a_cancelled_brew_resets_its_timer_and_keeps_its_spent_charge() {
    let mut stand = ready();
    run(&mut stand, 50);
    let charges = stand.fuel_uses;
    stand.ingredient = Some(ItemStack::of(ItemKind::Sugar, 1, content()));
    run(&mut stand, 1);
    assert_eq!(stand.brew_left, 0, "the timer is reset to 0");
    assert!(stand.brew_reagent.is_none());
    assert_eq!(stand.fuel_uses, charges, "the charge is not given back");
    run(&mut stand, 1);
    assert_eq!(stand.brew_left, BREW_TICKS, "the next tick starts again");
    assert_eq!(stand.fuel_uses, charges - 1);
  }

  #[test]
  fn r547_taking_the_bottle_away_cancels_the_brew() {
    let mut stand = ready();
    run(&mut stand, 10);
    stand.bottles[0] = None;
    run(&mut stand, 1);
    assert_eq!((stand.brew_left, stand.brew_reagent.is_none()), (0, true));
  }

  #[test]
  fn r547_bottles_without_a_recipe_are_left_alone_in_a_mixed_brew() {
    let mut stand = ready();
    let water = plain(PotionBase::Water);
    stand.bottles[1] = Some(bottle(ItemKind::Potion, water));
    let glass = ItemStack::of(ItemKind::GlassBottle, 1, content());
    stand.bottles[2] = Some(glass);
    run(&mut stand, FULL);
    let night = plain(PotionBase::NightVision);
    let potion_of =
      |i: usize| stand.bottles[i].as_ref().and_then(|b| b.potion);
    assert_eq!(potion_of(0), Some(night));
    assert_eq!(potion_of(1), Some(water));
    let glass = stand.bottles[2].as_ref().expect("the glass bottle stays");
    assert_eq!(glass.def(content()).kind, ItemKind::GlassBottle);
  }

  #[test]
  fn r547_a_remainder_fills_the_empty_ingredient_slot_or_drops() {
    let water = plain(PotionBase::Water);
    let mut one = BrewingStand::new();
    one.fuel = Some(powder(1));
    // Dragon Breath leaves a Glass Bottle (Spec 6.1.7).
    one.bottles[0] = Some(bottle(ItemKind::SplashPotion, water));
    let breath = ItemKind::DragonBreath;
    one.ingredient = Some(ItemStack::of(breath, 1, content()));
    let mut drops = Vec::new();
    for _ in 0..FULL {
      drops.extend(one.tick(content()));
    }
    let slot = one.ingredient.as_ref().expect("the remainder");
    assert_eq!(slot.def(content()).kind, ItemKind::GlassBottle);
    assert!(drops.is_empty(), "nothing dropped: the slot was empty");
    let mut two = BrewingStand::new();
    two.bottles[0] = Some(bottle(ItemKind::SplashPotion, water));
    two.ingredient = Some(ItemStack::of(breath, 2, content()));
    two.fuel = Some(powder(1));
    let mut drops = Vec::new();
    for _ in 0..FULL {
      drops.extend(two.tick(content()));
    }
    assert_eq!(two.ingredient.as_ref().map(|s| s.count), Some(1));
    assert_eq!(drops.len(), 1, "the remainder drops on top of the stand");
    assert_eq!(drops[0].def(content()).kind, ItemKind::GlassBottle);
  }

  #[test]
  fn r547_a_tipped_arrow_is_no_bottle_and_a_custom_potion_has_no_recipe() {
    let mut stand = ready();
    let arrows = ItemStack::of(ItemKind::TippedArrow, 1, content());
    stand.bottles[0] = Some(arrows);
    assert!(!stand.can_brew(content()), "an arrow is not brewed");
    let custom = bottle(ItemKind::Potion, plain(PotionBase::Awkward))
      .with_custom_potion(
        haiku_content::CustomPotion {
          color: Some(haiku_core::Rgb::from_hex(0x010203)),
          effects: Vec::new(),
        },
        content(),
      );
    stand.bottles[0] = Some(custom);
    assert!(!stand.can_brew(content()), "custom data has no recipe");
  }

  #[test]
  fn r547_hoppers_fill_from_the_sides_and_from_above_by_the_table() {
    let c = content();
    let stand = BrewingStand::new();
    let water = bottle(ItemKind::Potion, plain(PotionBase::Water));
    let glass = ItemStack::of(ItemKind::GlassBottle, 1, c);
    let blaze = powder(1);
    let sugar = ItemStack::of(ItemKind::Sugar, 1, c);
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    let side = HopperFace::Side;
    let above = HopperFace::Above;
    assert_eq!(stand.hopper_slot_for(side, &water, c), Some(0));
    assert_eq!(stand.hopper_slot_for(side, &glass, c), Some(0));
    assert_eq!(stand.hopper_slot_for(side, &blaze, c), Some(FUEL_SLOT));
    assert_eq!(stand.hopper_slot_for(side, &sugar, c), None, "sides: no");
    assert_eq!(stand.hopper_slot_for(above, &sugar, c), Some(3));
    assert_eq!(stand.hopper_slot_for(above, &water, c), None, "above: no");
    assert_eq!(stand.hopper_slot_for(above, &blaze, c), Some(3), "reagent");
    assert_eq!(stand.hopper_slot_for(side, &stick, c), None);
    let mut busy = BrewingStand::new();
    for i in 0..3 {
      busy.hopper_insert(i, &water, c);
    }
    assert_eq!(busy.hopper_slot_for(side, &water, c), None, "slots full");
    busy.hopper_insert(FUEL_SLOT, &blaze, c);
    busy.hopper_insert(FUEL_SLOT, &blaze, c);
    assert_eq!(busy.fuel.as_ref().map(|s| s.count), Some(2));
  }

  #[test]
  fn r547_a_hopper_below_takes_bottles_then_the_ingredient_not_the_fuel() {
    let c = content();
    let mut stand = ready();
    assert_eq!(stand.hopper_slot_below(), Some(0));
    let taken = stand.hopper_take(0);
    assert_eq!(taken.def(c).kind, ItemKind::Potion);
    assert_eq!(stand.hopper_slot_below(), Some(INGREDIENT_SLOT));
    stand.hopper_take(INGREDIENT_SLOT);
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(1));
    stand.hopper_take(INGREDIENT_SLOT);
    assert_eq!(stand.hopper_slot_below(), None, "the fuel stays");
    assert!(stand.fuel.is_some());
  }
}
