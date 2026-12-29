//! FortuneRule: what Fortune changes about a block's drop (R675).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What Fortune changes about the drop of a block (L1467, L4853; R675).
///
/// The template of every row holds `NoDifference`, and a row names a rule
/// only where the spec or the owner gives the block one. The levels are 1
/// to 3 (L3023); `ItemStack` takes no higher one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FortuneRule {
  /// Fortune changes nothing.
  NoDifference,
  /// The count times 1 to 1 + level, the formula of the ores (L1467).
  /// APPROX: each factor is as likely as the others, since L1467 gives the
  /// range of the bonus and not its odds.
  Multiplies,
  /// 0 to level more of the item, the bonus count of L1467. APPROX: each
  /// bonus is as likely as the others, as for `Multiplies`.
  Adds {
    /// The count that no level passes, or `None` without such a limit.
    most: Option<u8>,
  },
  /// The chance of the rare drop at level 1, 2, and 3 (Gravel, L1609;
  /// Gilded Blackstone, L1581).
  Chances([f32; 3]),
  /// The chances of what leaves drop, from level 1 up (L1677). A part that
  /// a leaf does not drop without Fortune does not drop with it either.
  Leaves {
    /// The sapling at level 1, 2, and 3.
    sapling: [f32; 3],
    /// The Sticks at level 1, 2, 3, and 4 or higher.
    stick: [f32; 4],
    /// The Apple at level 1, 2, 3, and 4 or higher.
    apple: [f32; 4],
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FortuneRule {
  /// The count of a drop of `n` at Fortune `level`, 0 for no Fortune.
  ///
  /// Without Fortune nothing is drawn from `rng`.
  ///
  /// # Panics
  ///
  /// When the count passes 255, which no level of an item reaches.
  pub(crate) fn count(self, n: u8, level: u8, rng: &mut Rng) -> u8 {
    if level == 0 {
      return n;
    }
    match self {
      FortuneRule::Multiplies => n
        .checked_mul(1 + bonus(level, rng))
        .expect("a drop with Fortune is at most 255 items"),
      FortuneRule::Adds { most } => {
        let more = n
          .checked_add(bonus(level, rng))
          .expect("a drop with Fortune is at most 255 items");
        most.map_or(more, |most| more.min(most))
      }
      FortuneRule::NoDifference
      | FortuneRule::Chances(_)
      | FortuneRule::Leaves { .. } => n,
    }
  }

  /// The chance of a rare drop at Fortune `level`, where `base` is the one
  /// without Fortune.
  pub(crate) fn chance(self, base: f32, level: u8) -> f32 {
    match self {
      FortuneRule::Chances(raised) => at_level(base, &raised, level),
      FortuneRule::NoDifference
      | FortuneRule::Multiplies
      | FortuneRule::Adds { .. }
      | FortuneRule::Leaves { .. } => base,
    }
  }

  /// The chances of the sapling, the Sticks, and the Apple of leaves at
  /// Fortune `level`, where `base` holds the three without Fortune.
  pub(crate) fn leaf_chances(self, base: [f32; 3], level: u8) -> [f32; 3] {
    let FortuneRule::Leaves {
      sapling,
      stick,
      apple,
    } = self
    else {
      return base;
    };
    [
      at_level(base[0], &sapling, level),
      at_level(base[1], &stick, level),
      at_level(base[2], &apple, level),
    ]
  }
}

/// 0 to `level`, each as likely as the others (APPROX, L1467).
fn bonus(level: u8, rng: &mut Rng) -> u8 {
  rng.range_i32(0, i32::from(level)) as u8
}

/// The entry of `raised` for `level`, whose first one is level 1 and whose
/// last one holds for every higher level too. A chance of 0 stays 0, and
/// level 0 is `base`.
fn at_level(base: f32, raised: &[f32], level: u8) -> f32 {
  if level == 0 || base <= 0.0 {
    return base;
  }
  raised[usize::from(level).min(raised.len()) - 1]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Which counts `rule` makes of `n` at `level` in 400 drops, by count.
  fn seen(rule: FortuneRule, n: u8, level: u8) -> Vec<u8> {
    let mut rng = Rng::new(675);
    let mut all: Vec<u8> =
      (0..400).map(|_| rule.count(n, level, &mut rng)).collect();
    all.sort_unstable();
    all.dedup();
    all
  }

  #[test]
  fn r675_fortune_multiplies_or_adds_up_to_its_level() {
    let times = FortuneRule::Multiplies;
    assert_eq!(seen(times, 2, 0), [2], "no Fortune");
    assert_eq!(seen(times, 2, 1), [2, 4], "L1467");
    assert_eq!(seen(times, 2, 3), [2, 4, 6, 8], "L1467");
    let adds = FortuneRule::Adds { most: None };
    assert_eq!(seen(adds, 4, 0), [4], "no Fortune");
    assert_eq!(seen(adds, 4, 3), [4, 5, 6, 7], "L1467");
    let few = FortuneRule::Adds { most: Some(5) };
    assert_eq!(seen(few, 4, 3), [4, 5], "never more than its limit");
    assert_eq!(seen(FortuneRule::NoDifference, 4, 3), [4]);
  }

  #[test]
  fn r675_fortune_raises_a_chance_by_its_table() {
    let rule = FortuneRule::Chances([0.14, 0.25, 1.0]);
    let got = [0, 1, 2, 3, 9].map(|level| rule.chance(0.1, level));
    assert_eq!(got, [0.1, 0.14, 0.25, 1.0, 1.0]);
    assert_eq!(FortuneRule::Multiplies.chance(0.1, 3), 0.1);
  }

  #[test]
  fn r675_a_leaf_without_an_apple_has_none_with_fortune_either() {
    let rule = FortuneRule::Leaves {
      sapling: [0.1, 0.2, 0.3],
      stick: [0.4, 0.5, 0.6, 0.7],
      apple: [0.8, 0.85, 0.9, 1.0],
    };
    let base = [0.05, 0.02, 0.0];
    assert_eq!(rule.leaf_chances(base, 0), base);
    assert_eq!(rule.leaf_chances(base, 2), [0.2, 0.5, 0.0]);
    assert_eq!(rule.leaf_chances(base, 4), [0.3, 0.7, 0.0]);
    let oak = [0.05, 0.02, 0.005];
    assert_eq!(rule.leaf_chances(oak, 3), [0.3, 0.6, 0.9]);
  }
}
