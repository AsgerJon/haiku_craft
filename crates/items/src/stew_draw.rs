//! StewDraw: the effects of the stews of one source that is no flower,
//! with their durations (suspicious stew document, 6.5; R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, FoodKind, ItemKind, StatusEffect};
use haiku_core::{Rng, TICKS_PER_SECOND};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The unit of every duration but that of Saturation, one second (6.5).
const SECOND: u32 = TICKS_PER_SECOND;

/// The unit of the duration of Saturation, one tick (6.5).
const TICK: u32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One column of the table of durations: what a stew of that source can
/// hold (suspicious stew document, 6.5; R596).
///
/// A loot table holds plain items, so its stews come out of it with no
/// effect. The caller then gives each its own with `season`, from the same
/// stream of random numbers, as it does with the books of a `BookDraw`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StewDraw {
  /// Each effect with the ticks of its unit of time, and the fewest and
  /// the most units it lasts, both included.
  rows: &'static [(StatusEffect, u32, u32, u32)],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StewDraw {
  /// The stew of an Expert farmer (6.3, 6.5).
  pub const FARMER: StewDraw = StewDraw {
    rows: &[
      (StatusEffect::NightVision, SECOND, 5, 5),
      (StatusEffect::JumpBoost, SECOND, 8, 8),
      (StatusEffect::Weakness, SECOND, 7, 7),
      (StatusEffect::Blindness, SECOND, 6, 6),
      (StatusEffect::Poison, SECOND, 14, 14),
      (StatusEffect::Saturation, TICK, 7, 7),
    ],
  };

  /// The stews of a shipwreck's supply chest, and those in the suspicious
  /// sand of a desert well (6.5).
  pub const SHIPWRECK: StewDraw = StewDraw {
    rows: &[
      (StatusEffect::NightVision, SECOND, 7, 10),
      (StatusEffect::JumpBoost, SECOND, 7, 10),
      (StatusEffect::Weakness, SECOND, 6, 8),
      (StatusEffect::Blindness, SECOND, 5, 7),
      (StatusEffect::Poison, SECOND, 10, 20),
      (StatusEffect::Saturation, TICK, 7, 10),
    ],
  };

  /// The stews of the ice box chest of an ancient city (6.5).
  pub const ICE_BOX: StewDraw = StewDraw {
    rows: &[
      (StatusEffect::NightVision, SECOND, 7, 10),
      (StatusEffect::Blindness, SECOND, 5, 7),
    ],
  };

  /// The effect of one stew with its ticks. Every effect of the source is
  /// equally likely, and so is every whole number in its range (6.5).
  pub fn roll(&self, rng: &mut Rng) -> (StatusEffect, u32) {
    let count = u32::try_from(self.rows.len()).expect("a short table");
    let at = usize::try_from(rng.below(count)).expect("an index fits");
    let (effect, unit, low, high) = self.rows[at];
    (effect, unit * (low + rng.below(high - low + 1)))
  }

  /// Gives every suspicious stew among `stacks` one effect.
  ///
  /// APPROX: each stew has a roll of its own, also the 2 to 6 that one
  /// draw of an ice box gives. The document says that each stew stores its
  /// own list (4), and no more.
  pub fn season(
    &self,
    stacks: &mut [ItemStack],
    rng: &mut Rng,
    c: &Content,
  ) {
    let stew = c.items.id(ItemKind::Food(FoodKind::SuspiciousStew));
    for stack in stacks.iter_mut().filter(|s| s.item == stew) {
      stack.stew_effects = vec![self.roll(rng)];
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::BTreeMap;

  /// The ticks that 60,000 rolls of `draw` gave each effect, by its name,
  /// each with how often it came.
  fn rolled(draw: StewDraw) -> BTreeMap<&'static str, BTreeMap<u32, u32>> {
    let mut rng = Rng::new(596);
    let mut seen: BTreeMap<&str, BTreeMap<u32, u32>> = BTreeMap::new();
    for _ in 0..60_000 {
      let (effect, ticks) = draw.roll(&mut rng);
      let times = seen.entry(effect.display_name()).or_default();
      *times.entry(ticks).or_default() += 1;
    }
    seen
  }

  /// Checks that `draw` gives the effects of `want`, all equally often, and
  /// each with every one of its durations in ticks, equally often too.
  fn check(draw: StewDraw, want: &[(&str, &[u32])]) {
    let seen = rolled(draw);
    assert_eq!(seen.len(), want.len(), "the effects: {seen:?}");
    let share = 60_000 / u32::try_from(want.len()).expect("a short list");
    for (name, durations) in want {
      let times = &seen[name];
      let ticks: Vec<u32> = times.keys().copied().collect();
      assert_eq!(ticks, *durations, "{name}");
      // The widest band, for two effects, is 122 to one deviation.
      let total: u32 = times.values().sum();
      assert!(total.abs_diff(share) < 750, "{name}: {total} of {share}");
      let each = share / u32::try_from(ticks.len()).expect("a short list");
      for (at, count) in times {
        let off = count.abs_diff(each);
        assert!(off < each / 5, "{name} for {at}: {count} of {each}");
      }
    }
  }

  #[test]
  fn r596_the_farmer_has_the_six_fixed_durations_of_the_table() {
    let want: [(&str, &[u32]); 6] = [
      ("Night Vision", &[100]),
      ("Jump Boost", &[160]),
      ("Weakness", &[140]),
      ("Blindness", &[120]),
      ("Poison", &[280]),
      ("Saturation", &[7]),
    ];
    check(StewDraw::FARMER, &want);
  }

  #[test]
  fn r596_a_shipwreck_and_a_desert_well_have_the_ranges_of_the_table() {
    let poison: Vec<u32> = (10..=20).map(|s| s * 20).collect();
    let want: [(&str, &[u32]); 6] = [
      ("Night Vision", &[140, 160, 180, 200]),
      ("Jump Boost", &[140, 160, 180, 200]),
      ("Weakness", &[120, 140, 160]),
      ("Blindness", &[100, 120, 140]),
      ("Poison", &poison),
      ("Saturation", &[7, 8, 9, 10]),
    ];
    check(StewDraw::SHIPWRECK, &want);
  }

  #[test]
  fn r596_an_ice_box_has_two_effects_only() {
    let want: [(&str, &[u32]); 2] = [
      ("Night Vision", &[140, 160, 180, 200]),
      ("Blindness", &[100, 120, 140]),
    ];
    check(StewDraw::ICE_BOX, &want);
  }

  #[test]
  fn r596_only_the_stews_of_a_heap_get_an_effect() {
    let c = Content::get();
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let stew = ItemStack::of(kind, 1, c);
    let coal = ItemStack::of(ItemKind::Coal, 3, c);
    let mut heap = vec![stew.clone(), coal.clone(), stew];
    StewDraw::SHIPWRECK.season(&mut heap, &mut Rng::new(1), c);
    assert_eq!(heap[0].stew_effects.len(), 1);
    assert_eq!(heap[1], coal);
    assert_eq!(heap[2].stew_effects.len(), 1);
  }
}
