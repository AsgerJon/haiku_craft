//! OfferPlan: one enchanting-table offer and its result (Spec 7.9.2,
//! 7.9.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Enchantment;

use crate::enchant_table::OFFER_SLOTS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of one enchanting-table offer (Spec 7.9.2, 7.9.3).
///
/// Built by `plan_offer` when the offer is shown, so the clue and the
/// paid result are the same (L3091). Holds the slot (1 to 3), which is
/// also the lapis and level cost (L3086), the offered level that the
/// player must reach (L3086), and the enchantments with their levels in
/// pick order. The list is never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferPlan {
  /// The offer slot, 1 to 3 (L3078, L3086).
  slot: u8,
  /// The offer level before the modifier (L3086, "Level Requirement").
  offered_level: u32,
  /// The enchantments of the result with their levels, never empty.
  enchantments: Vec<(Enchantment, u8)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OfferPlan {
  /// A plan for `slot`, with the offered level and the result.
  ///
  /// # Panics
  ///
  /// When `slot` is outside 1 to 3, or `enchantments` is empty.
  pub(crate) fn new(
    slot: u8,
    offered_level: u32,
    enchantments: Vec<(Enchantment, u8)>,
  ) -> OfferPlan {
    assert!(
      (1..=OFFER_SLOTS).contains(&usize::from(slot)),
      "offer slots are 1 to {OFFER_SLOTS}, not {slot}"
    );
    assert!(!enchantments.is_empty(), "a result has an enchantment");
    OfferPlan {
      slot,
      offered_level,
      enchantments,
    }
  }

  /// The offer slot, 1 to 3. Also the lapis and level cost (L3086).
  pub fn slot(&self) -> u8 {
    self.slot
  }

  /// The offered level the player must reach (L3086).
  pub fn offered_level(&self) -> u32 {
    self.offered_level
  }

  /// The enchantments of the result with their levels, in pick order.
  pub fn enchantments(&self) -> &[(Enchantment, u8)] {
    &self.enchantments
  }

  /// The clue: the first enchantment of the result and its level
  /// (L3091).
  pub fn clue(&self) -> (Enchantment, u8) {
    self.enchantments[0]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r332_the_clue_is_the_first_enchantment() {
    // [L3091] the clue is one enchantment and level of the result.
    let plan = OfferPlan::new(
      2,
      9,
      vec![(Enchantment::Sharpness, 3), (Enchantment::Smite, 1)],
    );
    assert_eq!(plan.clue(), (Enchantment::Sharpness, 3));
    assert_eq!(plan.slot(), 2);
    assert_eq!(plan.offered_level(), 9);
    assert_eq!(plan.enchantments().len(), 2);
  }

  #[test]
  #[should_panic(expected = "offer slots are 1 to 3, not 4")]
  fn r332_a_slot_above_three_is_refused() {
    OfferPlan::new(4, 5, vec![(Enchantment::Power, 1)]);
  }

  #[test]
  #[should_panic(expected = "a result has an enchantment")]
  fn r332_an_empty_result_is_refused() {
    OfferPlan::new(1, 5, Vec::new());
  }
}
