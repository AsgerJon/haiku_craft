//! Withering: the status effect that a wither skeleton's blow leaves
//! (four-creatures spec 8.3).
//!
//! Function-only file. Until R596 the withering was a state of its own
//! beside the effects. It is the effect Wither since then, so a blow and a
//! stew of a wither rose never run side by side (suspicious stew document,
//! 7.1), the effect has its icon, a totem or a command ends it, and it is
//! saved.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;

use crate::effect_instance::EffectInstance;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a withering lasts, 10 seconds. Each blow renews it to this
/// (four-creatures spec 8.3).
const WITHER_TICKS: u32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The Wither of one blow: level I for `WITHER_TICKS`, so 5 points in all
/// when it is not renewed (four-creatures spec 8.3). Unlike poison it can
/// kill.
pub(crate) fn wither_blow() -> EffectInstance {
  EffectInstance::timed(StatusEffect::Wither, 0, WITHER_TICKS)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::active_effects::ActiveEffects;

  /// The ticks, counted from 1, on which `a` takes a point over `ticks`.
  fn point_ticks(a: &mut ActiveEffects, ticks: u32) -> Vec<u32> {
    (1..=ticks)
      .filter(|_| a.tick(false).wither_damage > 0.0)
      .collect()
  }

  #[test]
  fn four_creatures_a_blow_takes_five_points_in_200_ticks() {
    let mut a = ActiveEffects::new();
    a.add(wither_blow());
    let points = point_ticks(&mut a, 200);
    assert_eq!(points, vec![40, 80, 120, 160, 200], "one point per 2 s");
    assert!(a.all().is_empty(), "the withering ends after 200 ticks");
    assert_eq!(point_ticks(&mut a, 300), Vec::<u32>::new());
  }

  #[test]
  fn four_creatures_a_renewed_withering_runs_its_full_200_ticks_again() {
    let mut a = ActiveEffects::new();
    a.add(wither_blow());
    assert_eq!(point_ticks(&mut a, 100), vec![40, 80]);
    a.add(wither_blow());
    // The points keep their beat of 40 ticks through the renewal (R596).
    let again = point_ticks(&mut a, 200);
    assert_eq!(again, vec![20, 60, 100, 140, 180]);
    assert!(a.all().is_empty());
  }
}
