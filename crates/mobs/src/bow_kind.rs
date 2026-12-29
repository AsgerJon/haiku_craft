//! BowKind: what sets one kind of creature with a bow apart from another
//! (bow document, 4 and 12; R689).
//!
//! All else about the shooting is built once, in `mob/archery.rs`. A new
//! archer needs a row in `BOW_KINDS`, a bow in `Equipment`, and its blow by
//! hand in `Mob::blow_damage` for when it has lost the bow.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, CustomPotion, ItemKind, MobKind, PotionBase, PotionEffect,
  PotionForm, PotionTier, PotionType,
};
use haiku_items::ItemStack;
use haiku_world::Difficulty;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Every kind of creature that shoots with a bow. The document has three
/// more, which this game does not have (12): the stray with 40, 20 and
/// Slowness for 600 ticks, the bogged with 70, 50 and Poison for 80, and the
/// parched with 70, 50 and Weakness for 600.
const BOW_KINDS: [BowKind; 1] = [BowKind {
  kind: MobKind::Skeleton,
  wait: 40,
  hard_wait: 20,
  arrow: None,
}];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The settings of one kind of archer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BowKind {
  /// The creature.
  kind: MobKind,
  /// Ticks from a shot to the next draw on Easy and on Normal.
  wait: i32,
  /// Ticks from a shot to the next draw on Hard.
  hard_wait: i32,
  /// What its arrows give to whom they hurt, for as long as it says, or
  /// `None` for a plain arrow.
  arrow: Option<PotionEffect>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BowKind {
  /// The settings of `kind`, or `None` for one that never shoots.
  pub(crate) fn of(kind: MobKind) -> Option<BowKind> {
    BOW_KINDS.into_iter().find(|row| row.kind == kind)
  }

  /// Ticks from a shot to the next draw on `difficulty`.
  ///
  /// # Panics
  ///
  /// On Peaceful, where nobody shoots.
  pub(crate) fn wait_on(&self, difficulty: Difficulty) -> i32 {
    match difficulty {
      Difficulty::Easy | Difficulty::Normal => self.wait,
      Difficulty::Hard => self.hard_wait,
      Difficulty::Peaceful => panic!("no creature shoots on Peaceful"),
    }
  }

  /// The Tipped Arrow that it shoots, or `None` for a plain one. A tipped
  /// arrow gives an effect for a part of its time only (R548), so the item
  /// has that many times the ticks of the table.
  pub(crate) fn tip(&self, c: &Content) -> Option<ItemStack> {
    let fx = self.arrow?;
    let share = PotionForm::TippedArrow.duration_scale();
    let ticks = (f64::from(fx.ticks) / share).round() as u32;
    let custom = CustomPotion {
      color: None,
      effects: vec![PotionEffect { ticks, ..fx }],
    };
    let plain = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let arrow = ItemStack::of(ItemKind::TippedArrow, 1, c);
    Some(arrow.with_potion(plain, c).with_custom_potion(custom, c))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::bow_rules::DRAW_TICKS;
  use haiku_content::{Dose, StatusEffect};

  #[test]
  fn r689_a_skeleton_shoots_every_3_seconds_and_every_2_on_hard() {
    // Bow document, 4: the draw and the wait make 60 and 40 ticks.
    let kind = BowKind::of(MobKind::Skeleton).expect("it shoots");
    let draw = i32::try_from(DRAW_TICKS).expect("a second");
    let every = |difficulty| draw + kind.wait_on(difficulty);
    assert_eq!(every(Difficulty::Easy), 60);
    assert_eq!(every(Difficulty::Normal), 60);
    assert_eq!(every(Difficulty::Hard), 40);
    assert_eq!(kind.tip(Content::get()), None, "a plain arrow");
    assert_eq!(BowKind::of(MobKind::Zombie), None);
    assert_eq!(BowKind::of(MobKind::WitherSkeleton), None);
  }

  #[test]
  fn r689_a_row_with_an_effect_is_enough_for_an_arrow_with_it() {
    // What a stray would have (bow document, 12): Slowness for 30 seconds.
    let slow = PotionEffect {
      effect: StatusEffect::Slowness,
      amplifier: 0,
      ticks: 600,
    };
    let kind = BowKind {
      kind: MobKind::Skeleton,
      wait: 40,
      hard_wait: 20,
      arrow: Some(slow),
    };
    let tip = kind.tip(Content::get()).expect("an arrow with an effect");
    let doses: Vec<Dose> =
      tip.potion_effects().iter().map(Dose::arrow).collect();
    let want = Dose::Timed {
      effect: StatusEffect::Slowness,
      amplifier: 0,
      ticks: 600,
    };
    assert_eq!(doses, [want], "for the whole of its time");
  }
}
