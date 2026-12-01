//! ArmorStats: worn armor totals (Spec 6.5.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorPiece, Content, DamageType};

use crate::{EquipmentSlot, PlayerInventory};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Highest total armor the attribute holds (Spec 6.5.2 (L2556)).
const MAX_ARMOR: f32 = 30.0;

/// Highest total toughness the attribute holds (L2556).
const MAX_TOUGHNESS: f32 = 20.0;

/// Effective armor never exceeds 20 points (L2556, L4675).
const EFFECTIVE_ARMOR_CAP: f32 = 20.0;

/// Effective armor never drops below 20 percent of the total
/// (L2556, L4675).
const EFFECTIVE_ARMOR_FLOOR: f32 = 0.2;

/// The toughness divisor is 2 plus toughness / 4 (L2556).
const DIVISOR_BASE: f32 = 2.0;

/// Toughness points per unit of the divisor (L2556).
const TOUGHNESS_PER_UNIT: f32 = 4.0;

/// Damage falls by effective armor / 25 (L2556, L4676).
const ARMOR_SCALE: f32 = 25.0;

/// Each worn piece wears the damage / 4 (Spec 10.2.3 (L4672)).
const WEAR_DIVISOR: f32 = 4.0;

/// At least 1 point of wear per piece (L4672).
const MIN_WEAR: u16 = 1;

/// Most protection points the worn armour counts (L4682, 10.7).
const PROTECTION_CAP: f32 = 20.0;

/// Protection points over which the damage is scaled: the damage is
/// multiplied by 1 minus points / 25 (L4682).
const PROTECTION_SCALE: f32 = 25.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The armor attributes of the worn pieces (Spec 6.5.2, 6.5.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorStats {
  /// Total armor points, at most 30.
  pub armor: f32,
  /// Total toughness, at most 20.
  pub toughness: f32,
  /// Total knockback resistance.
  pub knockback_resistance: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmorStats {
  /// Sums the armor pieces in their matching slots; a piece counts
  /// only where it is worn (L2553).
  ///
  /// # Panics
  ///
  /// When a worn item is not registered.
  pub fn of(inv: &PlayerInventory, c: &Content) -> ArmorStats {
    let mut armor = 0.0_f32;
    let mut toughness = 0.0_f32;
    let mut knockback_resistance = 0.0_f32;
    for piece in ArmorPiece::ALL {
      let slot = EquipmentSlot::for_piece(piece);
      let Some(stack) = inv.equipment(slot) else {
        continue;
      };
      let Some((worn, material)) = stack.def(c).armor else {
        continue;
      };
      if worn != piece {
        continue;
      }
      armor += f32::from(material.defense(piece));
      toughness += material.toughness();
      knockback_resistance += material.knockback_resistance();
    }
    capped(armor, toughness, knockback_resistance)
  }

  /// The damage left after armor (Spec 6.5.2, 10.2.3 step A).
  ///
  /// Effective armor = armor - amount / (2 + toughness / 4), kept
  /// between 20 percent of the armor and 20; the amount is multiplied
  /// by 1 - effective / 25.
  ///
  /// # Panics
  ///
  /// When `amount` is negative or NaN.
  pub fn reduce(&self, amount: f32) -> f32 {
    assert!(amount >= 0.0, "damage to reduce is {amount}, not >= 0");
    let divisor = DIVISOR_BASE + self.toughness / TOUGHNESS_PER_UNIT;
    let effective = (self.armor - amount / divisor)
      .max(self.armor * EFFECTIVE_ARMOR_FLOOR)
      .min(EFFECTIVE_ARMOR_CAP);
    amount * (1.0 - effective / ARMOR_SCALE)
  }

  /// The enchantment protection the worn armour gives against `kind`,
  /// capped at 20 (Spec 10.7, L4682).
  ///
  /// Each worn piece counts only in its own slot (L2553), and each
  /// enchantment on it adds its points for `kind` (`protection_points`).
  /// The points are summed over the pieces before the cap.
  ///
  /// # Panics
  ///
  /// When a worn item is not registered, or an enchantment on a worn
  /// piece has a level outside its range.
  pub fn protection(
    inv: &PlayerInventory,
    kind: DamageType,
    c: &Content,
  ) -> f32 {
    let mut points = 0.0_f32;
    for piece in ArmorPiece::ALL {
      let slot = EquipmentSlot::for_piece(piece);
      let Some(stack) = inv.equipment(slot) else {
        continue;
      };
      let Some((worn, _)) = stack.def(c).armor else {
        continue;
      };
      if worn != piece {
        continue;
      }
      for &(e, level) in &stack.enchants {
        points += e.protection_points(level, kind);
      }
    }
    points.min(PROTECTION_CAP)
  }

  /// The damage left after enchantment protection of `points` (Spec
  /// 10.2.3 step C): the amount multiplied by 1 - points / 25.
  ///
  /// # Panics
  ///
  /// When `amount` is negative or NaN, or `points` is outside 0 to 20.
  pub fn protect(amount: f32, points: f32) -> f32 {
    assert!(amount >= 0.0, "damage to protect is {amount}, not >= 0");
    assert!(
      (0.0..=PROTECTION_CAP).contains(&points),
      "protection is {points}, not 0 to {PROTECTION_CAP}"
    );
    amount * (1.0 - points / PROTECTION_SCALE)
  }

  /// Durability each worn piece loses from a hit of `amount`: the
  /// amount / 4, rounded down, at least 1 (Spec 10.2.3 (L4672); the
  /// rounding is inferred there).
  ///
  /// # Panics
  ///
  /// When `amount` is not above 0.
  pub fn wear(amount: f32) -> u16 {
    assert!(
      amount > 0.0,
      "armor wears only from damage above 0, not {amount}"
    );
    let points = (amount / WEAR_DIVISOR).floor() as u16;
    points.max(MIN_WEAR)
  }
}

/// Totals limited to the attribute maxima of (L2556).
fn capped(
  armor: f32,
  toughness: f32,
  knockback_resistance: f32,
) -> ArmorStats {
  ArmorStats {
    armor: armor.min(MAX_ARMOR),
    toughness: toughness.min(MAX_TOUGHNESS),
    knockback_resistance,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ItemStack;
  use haiku_content::{ArmorMaterial, Enchantment, ItemKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn stats(armor: f32, toughness: f32) -> ArmorStats {
    ArmorStats {
      armor,
      toughness,
      knockback_resistance: 0.0,
    }
  }

  fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
  }

  fn full_set(material: ArmorMaterial) -> PlayerInventory {
    let c = content();
    let mut inv = PlayerInventory::new();
    for (i, piece) in ArmorPiece::ALL.into_iter().enumerate() {
      if material.has_piece(piece) {
        let kind = ItemKind::Armor(piece, material);
        *inv.slot_mut(PlayerInventory::ARMOR.start + i) =
          Some(ItemStack::of(kind, 1, c));
      }
    }
    inv
  }

  #[test]
  fn r335_protect_scales_the_damage_by_points_over_25() {
    // [L4682]: 16 points leave 9/25 of the damage; 20 leave 1/5.
    assert!(close(ArmorStats::protect(10.0, 16.0), 3.6));
    assert!(close(ArmorStats::protect(10.0, 20.0), 2.0));
    assert!(close(ArmorStats::protect(10.0, 0.0), 10.0));
  }

  #[test]
  #[should_panic(expected = "not 0 to 20")]
  fn r335_protect_refuses_points_above_the_cap() {
    ArmorStats::protect(10.0, 21.0);
  }

  #[test]
  fn r335_protection_sums_the_worn_pieces_then_caps_at_20() {
    // [L4682]: Fire Protection IV is 8 points per piece against fire.
    let c = content();
    let mut inv = PlayerInventory::new();
    let pieces = [
      ArmorPiece::Helmet,
      ArmorPiece::Chestplate,
      ArmorPiece::Leggings,
    ];
    for (i, piece) in pieces.into_iter().enumerate() {
      let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
      let stack = ItemStack::of(kind, 1, c)
        .with_enchants(vec![(Enchantment::FireProtection, 4)], c);
      *inv.slot_mut(PlayerInventory::ARMOR.start + i) = Some(stack);
    }
    // Three pieces give 24 points, which the cap holds at 20.
    let fire = ArmorStats::protection(&inv, DamageType::InFire, c);
    assert!(close(fire, 20.0));
    // Fire Protection is only for the fire category (L4784).
    assert_eq!(ArmorStats::protection(&inv, DamageType::Arrow, c), 0.0);
  }

  #[test]
  fn r335_protection_below_the_cap_is_the_plain_sum() {
    // [L4783]: Protection IV on two pieces gives 8 against any type.
    let c = content();
    let mut inv = PlayerInventory::new();
    // Each piece sits in the slot at its index in ArmorPiece::ALL.
    for (i, piece) in ArmorPiece::ALL.into_iter().enumerate() {
      if !matches!(piece, ArmorPiece::Helmet | ArmorPiece::Boots) {
        continue;
      }
      let kind = ItemKind::Armor(piece, ArmorMaterial::Iron);
      let stack = ItemStack::of(kind, 1, c)
        .with_enchants(vec![(Enchantment::Protection, 4)], c);
      *inv.slot_mut(PlayerInventory::ARMOR.start + i) = Some(stack);
    }
    assert!(close(ArmorStats::protection(&inv, DamageType::Arrow, c), 8.0));
    assert!(close(ArmorStats::protection(&inv, DamageType::Fall, c), 8.0));
  }

  #[test]
  fn spec_6_5_2_no_armor_reduces_nothing() {
    assert_eq!(stats(0.0, 0.0).reduce(7.0), 7.0);
    assert_eq!(stats(0.0, 0.0).reduce(0.0), 0.0);
  }

  #[test]
  fn spec_6_5_2_armor_20_takes_10_down_to_4() {
    // Divisor 2; effective 20 - 5 = 15; 10 x (1 - 15 / 25) = 4.
    assert!(close(stats(20.0, 0.0).reduce(10.0), 4.0));
  }

  #[test]
  fn spec_6_5_2_toughness_raises_the_divisor() {
    // Full diamond: armor 20, toughness 8, divisor 4; effective 17.5.
    assert!(close(stats(20.0, 8.0).reduce(10.0), 3.0));
    // Netherite: toughness 12, divisor 5; effective 20 - 4 = 16.
    assert!(close(stats(20.0, 12.0).reduce(20.0), 7.2));
  }

  #[test]
  fn spec_6_5_2_effective_armor_floor_is_20_percent() {
    // Armor 10, damage 100: 10 - 50 < 2, so effective 2: x 0.92.
    assert!(close(stats(10.0, 0.0).reduce(100.0), 92.0));
  }

  #[test]
  fn spec_6_5_2_effective_armor_cap_20_removes_at_most_80_percent() {
    // Armor 30 against 1 damage: 29.5 is capped at 20.
    assert!(close(stats(30.0, 0.0).reduce(1.0), 0.2));
  }

  #[test]
  #[should_panic(expected = "not >= 0")]
  fn reduce_rejects_negative_damage() {
    stats(5.0, 0.0).reduce(-1.0);
  }

  #[test]
  fn spec_6_5_3_full_set_totals() {
    let c = content();
    let cases = [
      (ArmorMaterial::Leather, 7.0, 0.0, 0.0),
      (ArmorMaterial::Copper, 10.0, 0.0, 0.0),
      (ArmorMaterial::Chainmail, 12.0, 0.0, 0.0),
      (ArmorMaterial::Iron, 15.0, 0.0, 0.0),
      (ArmorMaterial::Golden, 11.0, 0.0, 0.0),
      (ArmorMaterial::Diamond, 20.0, 8.0, 0.0),
      (ArmorMaterial::TurtleShell, 2.0, 0.0, 0.0),
      (ArmorMaterial::Netherite, 20.0, 12.0, 0.4),
    ];
    for (material, armor, toughness, kb) in cases {
      let s = ArmorStats::of(&full_set(material), c);
      assert!(close(s.armor, armor), "{material:?} armor {}", s.armor);
      assert!(close(s.toughness, toughness), "{material:?}");
      assert!(close(s.knockback_resistance, kb), "{material:?}");
    }
  }

  #[test]
  fn spec_6_5_1_armor_counts_only_in_its_own_slot() {
    let c = content();
    let mut inv = PlayerInventory::new();
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    *inv.slot_mut(0) = Some(ItemStack::of(helmet, 1, c));
    *inv.slot_mut(PlayerInventory::OFFHAND) =
      Some(ItemStack::of(helmet, 1, c));
    *inv.slot_mut(39) = Some(ItemStack::of(helmet, 1, c));
    assert_eq!(ArmorStats::of(&inv, c), stats(0.0, 0.0));
    *inv.slot_mut(36) = Some(ItemStack::of(helmet, 1, c));
    assert_eq!(ArmorStats::of(&inv, c), stats(3.0, 2.0));
  }

  #[test]
  fn spec_6_5_2_attribute_caps_30_armor_20_toughness() {
    assert_eq!(
      capped(35.0, 25.0, 0.1),
      ArmorStats {
        armor: 30.0,
        toughness: 20.0,
        knockback_resistance: 0.1,
      }
    );
    assert_eq!(capped(12.0, 3.0, 0.0), stats(12.0, 3.0));
  }

  #[test]
  fn spec_6_5_4_durability_per_piece() {
    let c = content();
    let table: [(ArmorMaterial, [u16; 4]); 8] = [
      (ArmorMaterial::Leather, [55, 80, 75, 65]),
      (ArmorMaterial::Copper, [121, 176, 165, 143]),
      (ArmorMaterial::Chainmail, [165, 240, 225, 195]),
      (ArmorMaterial::Iron, [165, 240, 225, 195]),
      (ArmorMaterial::Golden, [77, 112, 105, 91]),
      (ArmorMaterial::Diamond, [363, 528, 495, 429]),
      (ArmorMaterial::TurtleShell, [275, 0, 0, 0]),
      (ArmorMaterial::Netherite, [407, 592, 555, 481]),
    ];
    for (material, row) in table {
      for piece in ArmorPiece::ALL {
        let kind = ItemKind::Armor(piece, material);
        let want = row[piece.index()];
        match c.items.try_id(kind) {
          Some(id) => {
            assert_eq!(c.items.def(id).max_damage, want, "{kind:?}")
          }
          None => assert_eq!(want, 0, "{kind:?} is missing"),
        }
      }
    }
  }

  #[test]
  fn spec_10_2_3_armor_wear_is_a_quarter_at_least_1() {
    assert_eq!(ArmorStats::wear(0.5), 1);
    assert_eq!(ArmorStats::wear(4.0), 1);
    assert_eq!(ArmorStats::wear(7.9), 1);
    assert_eq!(ArmorStats::wear(8.0), 2);
    assert_eq!(ArmorStats::wear(10.0), 2);
    assert_eq!(ArmorStats::wear(40.0), 10);
  }

  #[test]
  #[should_panic(expected = "armor wears only from damage above 0")]
  fn wear_rejects_zero_damage() {
    ArmorStats::wear(0.0);
  }
}
