//! BrewingStand: the stand's three bottles, ingredient, and fuel, with its
//! brew timer (Spec 7.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext, ItemKind, PotionForm};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Bottle slots of a brewing stand (Spec 7.6.1).
pub const BOTTLE_SLOTS: usize = 3;

/// Ticks a brew takes, counting the tick it starts (Spec 7.6.1 (L2956)).
pub const BREW_TICKS: u32 = 400;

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
/// APPROX: the fuel is taken at the start of a brew, which is one use per
/// brew as the spec says. A cancelled brew keeps its fuel use.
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

  /// One tick of the stand (Spec 7.6.1).
  ///
  /// A brew that is running is cancelled when the ingredient is no longer
  /// the one it started with. A brew starts when there is a reagent that
  /// some bottle takes and there is fuel. Each tick of a running brew
  /// counts down, and the tick that reaches 0 changes the bottles.
  pub fn tick(&mut self, c: &Content) {
    if self.brew_reagent.is_some() && !self.reagent_unchanged(c) {
      self.brew_reagent = None;
      self.brew_left = 0;
    }
    if self.brew_reagent.is_none() {
      if !self.can_start(c) {
        return;
      }
      self.start(c);
    }
    self.brew_left -= 1;
    if self.brew_left == 0 {
      self.finish(c);
      self.brew_reagent = None;
    }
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

  /// Whether a brew can start now: a reagent that some bottle takes, and
  /// a fuel use left or a powder to burn (Spec 7.6.1).
  fn can_start(&self, c: &Content) -> bool {
    let Some(reagent) = self.ingredient.as_ref() else {
      return false;
    };
    let kind = reagent.def(c).kind;
    if !c.brewing.is_reagent(kind) {
      return false;
    }
    let takes = self.bottles.iter().flatten().any(|bottle| {
      bottle_form_and_type(bottle, c)
        .and_then(|(form, potion)| c.brewing.brew(form, potion, kind))
        .is_some()
    });
    let fuel = self.fuel_uses > 0
      || self
        .fuel
        .as_ref()
        .is_some_and(|f| f.def(c).kind == ItemKind::BlazePowder);
    takes && fuel
  }

  /// Begins a brew: burns one fuel use, taking a powder when none is left,
  /// and records the reagent and the full brew time.
  fn start(&mut self, c: &Content) {
    if self.fuel_uses == 0 {
      let _powder = take_one(&mut self.fuel);
      self.fuel_uses = FUEL_USES_PER_POWDER;
    }
    self.fuel_uses -= 1;
    let kind = match self.ingredient.as_ref() {
      Some(reagent) => reagent.def(c).kind,
      None => panic!("a brew starts only with a reagent"),
    };
    self.brew_reagent = Some(ItemStack::of(kind, 1, c));
    self.brew_left = BREW_TICKS;
  }

  /// Ends a brew: every bottle the reagent changes is changed, and one
  /// reagent is used if any was. A brew that changes nothing uses none.
  fn finish(&mut self, c: &Content) {
    let Some(kind) = self.ingredient.as_ref().map(|s| s.def(c).kind) else {
      return;
    };
    let mut changed = false;
    for slot in &mut self.bottles {
      let made = slot
        .as_ref()
        .and_then(|bottle| bottle_form_and_type(bottle, c))
        .and_then(|(form, potion)| c.brewing.brew(form, potion, kind));
      if let Some((form, potion)) = made {
        let bottle = ItemStack::of(form.item(), 1, c).with_potion(potion, c);
        *slot = Some(bottle);
        changed = true;
      }
    }
    if changed {
      let _reagent = take_one(&mut self.ingredient);
    }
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
/// a potion.
fn bottle_form_and_type(
  bottle: &ItemStack,
  c: &Content,
) -> Option<(PotionForm, haiku_content::PotionType)> {
  let form = PotionForm::of_item(bottle.def(c).kind)?;
  Some((form, bottle.potion?))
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

  #[test]
  fn r402_an_ingredient_stack_brews_the_matching_potion() {
    let mut stand = ready();
    run(&mut stand, BREW_TICKS);
    let made = stand.bottles[0].as_ref().expect("the bottle is kept");
    assert_eq!(made.def(content()).kind, ItemKind::Potion);
    let night = plain(PotionBase::NightVision);
    let note = "Golden Carrot on Awkward (L2964)";
    assert_eq!(made.potion, Some(night), "{note}");
    assert_eq!(stand.ingredient.as_ref().map(|s| s.count), Some(1));
    assert!(stand.brew_reagent.is_none(), "the brew is over");
  }

  #[test]
  fn r402_a_brew_takes_400_ticks_counting_its_first_tick() {
    let mut stand = ready();
    run(&mut stand, BREW_TICKS - 1);
    assert_eq!(stand.progress_ticks(), BREW_TICKS - 1);
    let before = stand.bottles[0].as_ref().and_then(|b| b.potion);
    assert_eq!(before, Some(plain(PotionBase::Awkward)), "not yet");
    run(&mut stand, 1);
    let after = stand.bottles[0].as_ref().and_then(|b| b.potion);
    assert_eq!(after, Some(plain(PotionBase::NightVision)), "at 400");
  }

  #[test]
  fn r402_one_fuel_use_is_spent_per_brew_and_a_powder_gives_twenty() {
    let mut stand = ready();
    run(&mut stand, 1);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER - 1);
    assert!(stand.fuel.is_none(), "the one powder was taken");
    run(&mut stand, BREW_TICKS - 1);
    assert_eq!(stand.fuel_uses, FUEL_USES_PER_POWDER - 1, "no new brew");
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
  fn r402_a_reagent_no_bottle_takes_does_not_brew() {
    let mut stand = ready();
    let water = plain(PotionBase::Water);
    stand.bottles[0] = Some(bottle(ItemKind::Potion, water));
    run(&mut stand, BREW_TICKS);
    assert_eq!(stand.fuel_uses, 0, "no brew started, so no fuel burned");
    assert_eq!(stand.fuel.as_ref().map(|s| s.count), Some(1));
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
    run(&mut stand, BREW_TICKS);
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
    run(&mut stand, BREW_TICKS);
    let splash = stand.bottles[0].as_ref().expect("the bottle");
    assert_eq!(splash.def(content()).kind, ItemKind::SplashPotion);
    assert_eq!(splash.potion, Some(water));
    let breath = ItemKind::DragonBreath;
    stand.ingredient = Some(ItemStack::of(breath, 1, content()));
    run(&mut stand, BREW_TICKS);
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
}
