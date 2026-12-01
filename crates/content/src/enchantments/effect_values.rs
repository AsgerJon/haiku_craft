//! Effect values of the enchantments the game applies (Spec 10.6.1,
//! 10.7, 10.8.3, 10.8.4).
//!
//! Each function takes a level and returns the value the spec gives for
//! it. Level 0 means the enchantment is absent and gives 0. Any other
//! level must lie from 1 to the enchantment's maximum (L3001 to L3043).
//! The effects that name a system the game lacks are not here; they
//! are listed in R335.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{DamageType, Enchantment};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Protection points per level against any type (L4783).
const PROTECTION_PER_LEVEL: f32 = 1.0;

/// Points per level of Fire, Blast, and Projectile Protection (L4784 to
/// L4786, L4818 to L4820).
const CATEGORY_PER_LEVEL: f32 = 2.0;

/// Points per level of Feather Falling against falls (L4787, L4821).
const FALL_PER_LEVEL: f32 = 3.0;

/// Points per level of Smite and Bane of Arthropods (L4840, L4841).
const SMITE_PER_LEVEL: f32 = 2.5;

/// Points per level of Knockback, halved (L4741, L4846). Each level
/// adds 0.5 to the push of a hit.
const KNOCKBACK_PER_LEVEL: f32 = 0.5;

/// The Unbreaking chance that a point of wear is ignored on armour, by
/// level (L4877): 20, 26.7, and 30 percent, as the spec prints them.
const UNBREAKING_ARMOR: [f64; 3] = [0.20, 0.267, 0.30];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The level as a float, after checking it against `e`'s levels.
///
/// Level 0 gives 0, which is how an absent enchantment reads.
///
/// # Panics
///
/// When `level` is not 0 and lies outside 1 to the maximum of `e`.
fn level_of(e: Enchantment, level: u8) -> f32 {
  if level == 0 {
    return 0.0;
  }
  let max = e.max_level();
  assert!(
    (1..=max).contains(&level),
    "{e:?} has levels 1 to {max}, not {level}"
  );
  f32::from(level)
}

/// The Power and Sharpness curve: 1 point at level 1, then 0.5 more
/// for each level above it (L4839, L4854).
fn stepped(level: f32) -> f32 {
  if level == 0.0 {
    0.0
  } else {
    1.0 + 0.5 * (level - 1.0)
  }
}

impl Enchantment {
  /// The protection points that one enchantment on one armour piece
  /// gives against `kind` (L4783 to L4787, L4817 to L4821).
  ///
  /// Protection gives 1 point per level against every type. Fire,
  /// Blast, and Projectile Protection give 2 per level against the
  /// fire, explosion, and projectile categories, and Feather Falling
  /// gives 3 per level against falls. Every other enchantment gives 0.
  /// The sum, its cap, and the bypass of invulnerability belong to the
  /// caller (L4682).
  ///
  /// # Panics
  ///
  /// When `level` is not 0 and lies outside 1 to the maximum of `self`.
  pub fn protection_points(self, level: u8, kind: DamageType) -> f32 {
    let l = level_of(self, level);
    match self {
      Enchantment::Protection => PROTECTION_PER_LEVEL * l,
      Enchantment::FireProtection if kind.is_fire() => {
        CATEGORY_PER_LEVEL * l
      }
      Enchantment::BlastProtection if kind.is_explosion() => {
        CATEGORY_PER_LEVEL * l
      }
      Enchantment::ProjectileProtection if kind.is_projectile() => {
        CATEGORY_PER_LEVEL * l
      }
      Enchantment::FeatherFalling if kind.is_fall() => {
        FALL_PER_LEVEL * l
      }
      _ => 0.0,
    }
  }

  /// The damage Sharpness adds at `level` (L4839, L3013).
  ///
  /// It is 1 at level 1 and 0.5 more for each level above it, so 1,
  /// 1.5, 2, 2.5, 3. It is multiplied by the strength scale (L4703).
  ///
  /// # Panics
  ///
  /// When `level` is above 5.
  pub fn sharpness_points(level: u8) -> f32 {
    stepped(level_of(Enchantment::Sharpness, level))
  }

  /// The damage Smite adds against an undead creature at `level`
  /// (L4840). Each level adds 2.5.
  ///
  /// # Panics
  ///
  /// When `level` is above 5.
  pub fn smite_points(level: u8) -> f32 {
    SMITE_PER_LEVEL * level_of(Enchantment::Smite, level)
  }

  /// The damage Bane of Arthropods adds against an arthropod at `level`
  /// (L4841). Each level adds 2.5. Its Slowness on a direct hit is not
  /// applied (R335).
  ///
  /// # Panics
  ///
  /// When `level` is above 5.
  pub fn bane_points(level: u8) -> f32 {
    SMITE_PER_LEVEL * level_of(Enchantment::BaneOfArthropods, level)
  }

  /// The push a weapon's Knockback adds at `level`, before the sprint
  /// bonus (L4741, L4846). APPROX: the spec gives no item value for the
  /// attack-knockback attribute, so it is taken as 0 and the push is
  /// level / 2.
  ///
  /// # Panics
  ///
  /// When `level` is above 2.
  pub fn knockback_push(level: u8) -> f32 {
    KNOCKBACK_PER_LEVEL * level_of(Enchantment::Knockback, level)
  }

  /// The base damage Power adds to an arrow at `level` (L4854, L4753).
  ///
  /// It is 1 at level 1 and 0.5 more for each level above it.
  ///
  /// # Panics
  ///
  /// When `level` is above 5.
  pub fn power_points(level: u8) -> f32 {
    stepped(level_of(Enchantment::Power, level))
  }

  /// The mining speed Efficiency adds at `level`: level squared plus 1
  /// (L4851). The caller adds it only where the tool already mines
  /// faster than bare hand (L4870).
  ///
  /// # Panics
  ///
  /// When `level` is above 5.
  pub fn efficiency_bonus(level: u8) -> f32 {
    let l = level_of(Enchantment::Efficiency, level);
    if l == 0.0 {
      0.0
    } else {
      l * l + 1.0
    }
  }

  /// The chance that one point of durability loss is ignored at
  /// Unbreaking `level` (L4877). Non-armour items ignore a point with
  /// chance level / (level + 1): 1/2, 2/3, 3/4. Armour ignores 20,
  /// 26.7, or 30 percent. Level 0 ignores nothing.
  ///
  /// # Panics
  ///
  /// When `level` is above 3.
  pub fn unbreaking_ignore_chance(level: u8, armor: bool) -> f64 {
    let l = level_of(Enchantment::Unbreaking, level);
    if l == 0.0 {
      0.0
    } else if armor {
      UNBREAKING_ARMOR[usize::from(level - 1)]
    } else {
      let n = f64::from(l);
      n / (n + 1.0)
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r335_protection_points_follow_spec_10_7() {
    // [L4783] to [L4787]: Protection 1 per level against every type.
    assert_eq!(
      Enchantment::Protection.protection_points(4, DamageType::Generic),
      4.0
    );
    // Fire, Blast, and Projectile Protection: 2 per level, by category.
    assert_eq!(
      Enchantment::FireProtection.protection_points(4, DamageType::InFire),
      8.0
    );
    assert_eq!(
      Enchantment::FireProtection.protection_points(4, DamageType::Arrow),
      0.0
    );
    assert_eq!(
      Enchantment::BlastProtection
        .protection_points(3, DamageType::Explosion),
      6.0
    );
    assert_eq!(
      Enchantment::ProjectileProtection
        .protection_points(2, DamageType::Arrow),
      4.0
    );
    // Feather Falling: 3 per level against falls only.
    assert_eq!(
      Enchantment::FeatherFalling.protection_points(4, DamageType::Fall),
      12.0
    );
    assert_eq!(
      Enchantment::FeatherFalling
        .protection_points(4, DamageType::Generic),
      0.0
    );
  }

  #[test]
  fn r335_absent_enchantments_give_no_protection() {
    assert_eq!(
      Enchantment::Thorns.protection_points(0, DamageType::Fall),
      0.0
    );
    assert_eq!(
      Enchantment::Protection.protection_points(0, DamageType::Fall),
      0.0
    );
  }

  #[test]
  fn r335_sharpness_and_power_add_one_then_half_a_point() {
    // [L4839] Sharpness: 1, 1.5, 2, 2.5, 3. [L4854] Power is the same.
    let steps = [1.0_f32, 1.5, 2.0, 2.5, 3.0];
    for (i, want) in steps.iter().enumerate() {
      let level = u8::try_from(i + 1).expect("levels fit a u8");
      assert_eq!(Enchantment::sharpness_points(level), *want);
      assert_eq!(Enchantment::power_points(level), *want);
    }
    assert_eq!(Enchantment::sharpness_points(0), 0.0);
    assert_eq!(Enchantment::power_points(0), 0.0);
  }

  #[test]
  fn r335_smite_and_bane_add_two_and_a_half_per_level() {
    // [L4840], [L4841]: 2.5 per level.
    assert_eq!(Enchantment::smite_points(2), 5.0);
    assert_eq!(Enchantment::bane_points(5), 12.5);
    assert_eq!(Enchantment::smite_points(0), 0.0);
  }

  #[test]
  fn r335_knockback_adds_half_a_push_per_level() {
    // [L4741]: attribute 0 plus the level, divided by 2.
    assert_eq!(Enchantment::knockback_push(1), 0.5);
    assert_eq!(Enchantment::knockback_push(2), 1.0);
    assert_eq!(Enchantment::knockback_push(0), 0.0);
  }

  #[test]
  fn r335_efficiency_adds_the_square_plus_one() {
    // [L4851]: level squared plus 1.
    assert_eq!(Enchantment::efficiency_bonus(1), 2.0);
    assert_eq!(Enchantment::efficiency_bonus(3), 10.0);
    assert_eq!(Enchantment::efficiency_bonus(5), 26.0);
    assert_eq!(Enchantment::efficiency_bonus(0), 0.0);
  }

  #[test]
  fn r335_unbreaking_ignores_a_share_of_each_point() {
    // [L4877] non-armour: 1/2, 2/3, 3/4.
    let one = Enchantment::unbreaking_ignore_chance(1, false);
    let two = Enchantment::unbreaking_ignore_chance(2, false);
    let three = Enchantment::unbreaking_ignore_chance(3, false);
    assert_eq!(one, 0.5);
    assert!((two - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(three, 0.75);
    // [L4877] armour: 20, 26.7, 30 percent, as printed.
    assert_eq!(Enchantment::unbreaking_ignore_chance(1, true), 0.20);
    assert_eq!(Enchantment::unbreaking_ignore_chance(2, true), 0.267);
    assert_eq!(Enchantment::unbreaking_ignore_chance(3, true), 0.30);
    assert_eq!(Enchantment::unbreaking_ignore_chance(0, false), 0.0);
  }

  #[test]
  #[should_panic(expected = "Sharpness has levels 1 to 5, not 6")]
  fn r335_a_level_above_the_maximum_is_refused() {
    Enchantment::sharpness_points(6);
  }
}
