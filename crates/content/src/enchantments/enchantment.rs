//! Enchantment: the 43 enchantments of Spec 7.7 and 10.8.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::enchantments::ENCHANTMENTS;
use crate::{
  ArmorPiece, EnchantmentDef, ExclusivityGroup, ItemKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The namespace that may stand before the name of an enchantment in a
/// command (R590), as in the ids of the owner's documents.
const NAMESPACE: &str = "minecraft:";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the 43 enchantments (Spec 7.7 L3001-L3043, 10.8 L4817-L4881).
///
/// Declared in the 7.7 table order. The values the game applies are in
/// effect_values (R335).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enchantment {
  /// Protection (L3001, L4817).
  Protection,
  /// Fire Protection (L3002, L4818).
  FireProtection,
  /// Feather Falling (L3003, L4821).
  FeatherFalling,
  /// Blast Protection (L3004, L4819).
  BlastProtection,
  /// Projectile Protection (L3005, L4820).
  ProjectileProtection,
  /// Respiration (L3006, L4822).
  Respiration,
  /// Aqua Affinity (L3007, L4823).
  AquaAffinity,
  /// Thorns (L3008, L4824).
  Thorns,
  /// Depth Strider (L3009, L4825).
  DepthStrider,
  /// Frost Walker, a treasure enchantment (L3010, L4826).
  FrostWalker,
  /// Soul Speed, a treasure enchantment (L3011, L4827).
  SoulSpeed,
  /// Swift Sneak, a treasure enchantment (L3012, L4828).
  SwiftSneak,
  /// Sharpness (L3013, L4839).
  Sharpness,
  /// Smite (L3014, L4840).
  Smite,
  /// Bane of Arthropods (L3015, L4841).
  BaneOfArthropods,
  /// Knockback (L3016, L4846).
  Knockback,
  /// Fire Aspect (L3017, L4847).
  FireAspect,
  /// Looting (L3018, L4848).
  Looting,
  /// Sweeping Edge (L3019, L4849).
  SweepingEdge,
  /// Efficiency (L3020, L4851).
  Efficiency,
  /// Silk Touch (L3021, L4852).
  SilkTouch,
  /// Unbreaking (L3022, L4877).
  Unbreaking,
  /// Fortune (L3023, L4853).
  Fortune,
  /// Power (L3024, L4854).
  Power,
  /// Punch (L3025, L4855).
  Punch,
  /// Flame (L3026, L4856).
  Flame,
  /// Infinity (L3027, L4857).
  Infinity,
  /// Luck of the Sea (L3028, L4880).
  LuckOfTheSea,
  /// Lure (L3029, L4881).
  Lure,
  /// Loyalty (L3030, L4861).
  Loyalty,
  /// Impaling (L3031, L4842).
  Impaling,
  /// Riptide (L3032, L4862).
  Riptide,
  /// Channeling (L3033, L4863).
  Channeling,
  /// Multishot (L3034, L4858).
  Multishot,
  /// Quick Charge (L3035, L4860).
  QuickCharge,
  /// Piercing (L3036, L4859).
  Piercing,
  /// Density (L3037, L4843).
  Density,
  /// Breach (L3038, L4844).
  Breach,
  /// Wind Burst, a treasure enchantment (L3039, L4845).
  WindBurst,
  /// Lunge (L3040, L4850).
  Lunge,
  /// Mending, a treasure enchantment (L3041, L4878).
  Mending,
  /// Curse of Binding, a treasure curse (L3042, L4829).
  CurseOfBinding,
  /// Curse of Vanishing, a treasure curse (L3043, L4879).
  CurseOfVanishing,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Enchantment {
  /// Every enchantment in declaration order.
  pub const ALL: [Enchantment; 43] = [
    Enchantment::Protection,
    Enchantment::FireProtection,
    Enchantment::FeatherFalling,
    Enchantment::BlastProtection,
    Enchantment::ProjectileProtection,
    Enchantment::Respiration,
    Enchantment::AquaAffinity,
    Enchantment::Thorns,
    Enchantment::DepthStrider,
    Enchantment::FrostWalker,
    Enchantment::SoulSpeed,
    Enchantment::SwiftSneak,
    Enchantment::Sharpness,
    Enchantment::Smite,
    Enchantment::BaneOfArthropods,
    Enchantment::Knockback,
    Enchantment::FireAspect,
    Enchantment::Looting,
    Enchantment::SweepingEdge,
    Enchantment::Efficiency,
    Enchantment::SilkTouch,
    Enchantment::Unbreaking,
    Enchantment::Fortune,
    Enchantment::Power,
    Enchantment::Punch,
    Enchantment::Flame,
    Enchantment::Infinity,
    Enchantment::LuckOfTheSea,
    Enchantment::Lure,
    Enchantment::Loyalty,
    Enchantment::Impaling,
    Enchantment::Riptide,
    Enchantment::Channeling,
    Enchantment::Multishot,
    Enchantment::QuickCharge,
    Enchantment::Piercing,
    Enchantment::Density,
    Enchantment::Breach,
    Enchantment::WindBurst,
    Enchantment::Lunge,
    Enchantment::Mending,
    Enchantment::CurseOfBinding,
    Enchantment::CurseOfVanishing,
  ];

  /// Every enchantment in the order that a tooltip lists them (L4890).
  pub const TOOLTIP_ORDER: [Enchantment; 43] = [
    Enchantment::CurseOfBinding,
    Enchantment::CurseOfVanishing,
    Enchantment::Riptide,
    Enchantment::Channeling,
    Enchantment::WindBurst,
    Enchantment::FrostWalker,
    Enchantment::Lunge,
    Enchantment::Sharpness,
    Enchantment::Smite,
    Enchantment::BaneOfArthropods,
    Enchantment::Impaling,
    Enchantment::Power,
    Enchantment::Density,
    Enchantment::Breach,
    Enchantment::Piercing,
    Enchantment::SweepingEdge,
    Enchantment::Multishot,
    Enchantment::FireAspect,
    Enchantment::Flame,
    Enchantment::Knockback,
    Enchantment::Punch,
    Enchantment::Protection,
    Enchantment::BlastProtection,
    Enchantment::FireProtection,
    Enchantment::ProjectileProtection,
    Enchantment::FeatherFalling,
    Enchantment::Fortune,
    Enchantment::Looting,
    Enchantment::SilkTouch,
    Enchantment::LuckOfTheSea,
    Enchantment::Efficiency,
    Enchantment::QuickCharge,
    Enchantment::Lure,
    Enchantment::Respiration,
    Enchantment::AquaAffinity,
    Enchantment::SoulSpeed,
    Enchantment::SwiftSneak,
    Enchantment::DepthStrider,
    Enchantment::Thorns,
    Enchantment::Loyalty,
    Enchantment::Unbreaking,
    Enchantment::Infinity,
    Enchantment::Mending,
  ];

  /// The enchantment's row of catalog/enchantments.rs.
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn def(self) -> &'static EnchantmentDef {
    ENCHANTMENTS
      .iter()
      .find(|d| d.enchantment == self)
      .unwrap_or_else(|| panic!("no enchantment row for {self:?}"))
  }

  /// English display name.
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn display_name(self) -> &'static str {
    self.def().display_name
  }

  /// The word that names the enchantment in a command: its display name in
  /// lowercase with underscores, as `bane_of_arthropods` (R590).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn command_name(self) -> String {
    self.display_name().to_ascii_lowercase().replace(' ', "_")
  }

  /// The enchantment that `name` names in a command, with or without the
  /// namespace `minecraft:` before it, or None when there is none of that
  /// name (R590).
  pub fn from_command_name(name: &str) -> Option<Enchantment> {
    let word = name.strip_prefix(NAMESPACE).unwrap_or(name);
    Enchantment::ALL
      .into_iter()
      .find(|e| e.command_name() == word)
  }

  /// Anvil cost: 1, 2, 4, or 8 (L3001-L3043).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn anvil_cost(self) -> u8 {
    self.def().anvil_cost
  }

  /// Draw weight (L3001-L3043, L4817-L4881).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn weight(self) -> u8 {
    self.def().weight
  }

  /// Highest level (L3001-L3043, L4817-L4881).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn max_level(self) -> u8 {
    self.def().max_level
  }

  /// The lowest enchanting-table power of `level` (L3001-L3043).
  ///
  /// # Panics
  ///
  /// When `level` is outside 1 to `max_level`, or the table has no row
  /// for the enchantment.
  pub fn min_cost(self, level: u8) -> u32 {
    self.def().min_cost.at_level(self.checked_level(level))
  }

  /// The highest enchanting-table power of `level` (L3001-L3043).
  ///
  /// # Panics
  ///
  /// When `level` is outside 1 to `max_level`, or the table has no row
  /// for the enchantment.
  pub fn max_cost(self, level: u8) -> u32 {
    self.def().max_cost.at_level(self.checked_level(level))
  }

  /// Whether an item of `kind` can take the enchantment (L4811,
  /// L4817-L4881).
  ///
  /// An Enchanted Book takes every enchantment (R331; inferred from
  /// L2993 and L3065, which merge enchantments held by a book). A plain
  /// Book takes none, since it becomes an Enchanted Book first (L3090).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn applies_to(self, kind: ItemKind) -> bool {
    if kind == ItemKind::EnchantedBook {
      return true;
    }
    self.def().targets.iter().any(|t| t.matches(kind))
  }

  /// Whether the enchanting table picks the enchantment for an item of
  /// `kind`: the smaller, primary set of L4795.
  ///
  /// It is what `applies_to` gives, with two exceptions. An Axe is a tool
  /// at the table, so it gets no enchantment of the Damage group there
  /// (the owner's ruling of 27 December 2026, R591); a book on the Anvil
  /// still gives it one. Thorns comes to chestplates alone (L4824).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn is_primary_for(self, kind: ItemKind) -> bool {
    let weapon = self.group() == Some(ExclusivityGroup::Damage);
    let left_out = match kind {
      ItemKind::Tool(ToolKind::Axe, _) => weapon,
      ItemKind::Armor(piece, _) => {
        self == Enchantment::Thorns && piece != ArmorPiece::Chestplate
      }
      _ => false,
    };
    !left_out && self.applies_to(kind)
  }

  /// The exclusivity group, if any (L4803-L4809).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn group(self) -> Option<ExclusivityGroup> {
    self.def().group
  }

  /// Whether the two enchantments cannot be on one item (L4803-L4809).
  ///
  /// The relation is symmetric and false for an enchantment with itself.
  ///
  /// # Panics
  ///
  /// When the table has no row for either enchantment.
  pub fn conflicts_with(self, other: Enchantment) -> bool {
    if self == other {
      return false;
    }
    match (self.group(), other.group()) {
      (Some(a), Some(b)) if a == b => a.excludes(self, other),
      _ => false,
    }
  }

  /// Whether the enchantment is a treasure enchantment (L4799).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn is_treasure(self) -> bool {
    self.def().treasure
  }

  /// Whether the enchantment is a curse (L4799).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn is_curse(self) -> bool {
    self.def().curse
  }

  /// Whether the enchanting table can offer the enchantment (L3088).
  ///
  /// The table offers every non-treasure enchantment, so the curses and
  /// the treasure enchantments are never offered (L3091).
  ///
  /// # Panics
  ///
  /// When the table has no row for the enchantment.
  pub fn offered_by_table(self) -> bool {
    !self.is_treasure()
  }

  /// Checks `level` against the enchantment's range of levels.
  ///
  /// # Panics
  ///
  /// When `level` is outside 1 to `max_level`.
  fn checked_level(self, level: u8) -> u8 {
    let max = self.max_level();
    assert!(
      (1..=max).contains(&level),
      "{self:?} has levels 1 to {max}, not {level}"
    );
    level
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ArmorMaterial, ToolMaterial};

  /// Checks the weight, the maximum level, and the cost formula at level
  /// 1 and at the maximum level. Each cost is `(base, step)`.
  fn check_row(
    e: Enchantment,
    weight: u8,
    max: u8,
    min: (u32, u32),
    hi: (u32, u32),
  ) {
    assert_eq!(e.weight(), weight, "{e:?} weight");
    assert_eq!(e.max_level(), max, "{e:?} max level");
    let top = u32::from(max - 1);
    assert_eq!(e.min_cost(1), min.0, "{e:?} min cost at level 1");
    assert_eq!(e.min_cost(max), min.0 + min.1 * top, "{e:?} min at max");
    assert_eq!(e.max_cost(1), hi.0, "{e:?} max cost at level 1");
    assert_eq!(e.max_cost(max), hi.0 + hi.1 * top, "{e:?} max at max");
  }

  #[test]
  fn r330_there_are_43_enchantments_with_one_row_each() {
    assert_eq!(Enchantment::ALL.len(), 43, "7.7 table and 10.8 (L4797)");
    assert_eq!(ENCHANTMENTS.len(), 43, "one row per enchantment");
    for e in Enchantment::ALL {
      let rows = ENCHANTMENTS.iter().filter(|d| d.enchantment == e).count();
      assert_eq!(rows, 1, "{e:?} has one row");
    }
  }

  #[test]
  fn r590_the_tooltip_order_holds_each_enchantment_once() {
    // [L4890] The curses come first and Mending last.
    for e in Enchantment::ALL {
      let times = Enchantment::TOOLTIP_ORDER.iter().filter(|x| **x == e);
      assert_eq!(times.count(), 1, "{e:?}");
    }
    let first = Enchantment::TOOLTIP_ORDER[0];
    assert_eq!(first, Enchantment::CurseOfBinding);
    assert_eq!(Enchantment::TOOLTIP_ORDER[42], Enchantment::Mending);
  }

  #[test]
  fn r590_a_command_names_each_enchantment_with_and_without_namespace() {
    for e in Enchantment::ALL {
      let name = e.command_name();
      assert!(!name.contains(' '), "{name} is one word");
      assert_eq!(Enchantment::from_command_name(&name), Some(e));
      let long = format!("minecraft:{name}");
      assert_eq!(Enchantment::from_command_name(&long), Some(e));
    }
    let bane = Enchantment::BaneOfArthropods;
    assert_eq!(bane.command_name(), "bane_of_arthropods");
    for bad in ["", "sharp", "Sharpness", "other:sharpness", "minecraft:"] {
      assert_eq!(Enchantment::from_command_name(bad), None, "{bad}");
    }
  }

  #[test]
  fn r330_armor_group_matches_spec_10_8_2() {
    // [L4817] to [L4829]: weight, max level, min and max power.
    check_row(Enchantment::Protection, 10, 4, (1, 11), (12, 11));
    check_row(Enchantment::FireProtection, 5, 4, (10, 8), (18, 8));
    check_row(Enchantment::BlastProtection, 2, 4, (5, 8), (13, 8));
    check_row(Enchantment::ProjectileProtection, 5, 4, (3, 6), (9, 6));
    check_row(Enchantment::FeatherFalling, 5, 4, (5, 6), (11, 6));
    check_row(Enchantment::Respiration, 2, 3, (10, 10), (40, 10));
    check_row(Enchantment::AquaAffinity, 2, 1, (1, 0), (41, 0));
    check_row(Enchantment::Thorns, 1, 3, (10, 20), (60, 20));
    check_row(Enchantment::DepthStrider, 2, 3, (10, 10), (25, 10));
    check_row(Enchantment::FrostWalker, 2, 2, (10, 10), (25, 10));
    check_row(Enchantment::SoulSpeed, 1, 3, (10, 10), (25, 10));
    check_row(Enchantment::SwiftSneak, 1, 3, (25, 25), (75, 25));
    check_row(Enchantment::CurseOfBinding, 1, 1, (25, 0), (50, 0));
  }

  #[test]
  fn r330_weapon_tool_and_bow_group_matches_spec_10_8_3() {
    // [L4839] to [L4863]: weight, max level, min and max power.
    check_row(Enchantment::Sharpness, 10, 5, (1, 11), (21, 11));
    check_row(Enchantment::Smite, 5, 5, (5, 8), (25, 8));
    check_row(Enchantment::BaneOfArthropods, 5, 5, (5, 8), (25, 8));
    check_row(Enchantment::Impaling, 2, 5, (1, 8), (21, 8));
    check_row(Enchantment::Density, 5, 5, (5, 8), (25, 8));
    check_row(Enchantment::Breach, 2, 4, (15, 9), (65, 9));
    check_row(Enchantment::WindBurst, 2, 3, (15, 9), (65, 9));
    check_row(Enchantment::Knockback, 5, 2, (5, 20), (55, 20));
    check_row(Enchantment::FireAspect, 2, 2, (10, 20), (60, 20));
    check_row(Enchantment::Looting, 2, 3, (15, 9), (65, 9));
    check_row(Enchantment::SweepingEdge, 2, 3, (5, 9), (20, 9));
    check_row(Enchantment::Lunge, 5, 3, (5, 8), (25, 8));
    check_row(Enchantment::Efficiency, 10, 5, (1, 10), (51, 10));
    check_row(Enchantment::SilkTouch, 1, 1, (15, 0), (65, 0));
    check_row(Enchantment::Fortune, 2, 3, (15, 9), (65, 9));
    check_row(Enchantment::Power, 10, 5, (1, 10), (16, 10));
    check_row(Enchantment::Punch, 2, 2, (12, 20), (37, 20));
    check_row(Enchantment::Flame, 2, 1, (20, 0), (50, 0));
    check_row(Enchantment::Infinity, 1, 1, (20, 0), (50, 0));
    check_row(Enchantment::Multishot, 2, 1, (20, 0), (50, 0));
    check_row(Enchantment::Piercing, 10, 4, (1, 10), (50, 0));
    check_row(Enchantment::QuickCharge, 5, 3, (12, 20), (50, 0));
    check_row(Enchantment::Loyalty, 5, 3, (12, 7), (50, 0));
    check_row(Enchantment::Riptide, 2, 3, (17, 7), (50, 0));
    check_row(Enchantment::Channeling, 1, 1, (25, 0), (50, 0));
  }

  #[test]
  fn r330_utility_group_matches_spec_10_8_4() {
    // [L4877] to [L4881]: weight, max level, min and max power. The
    // single-level rows print 25 and 75 with no step (L4878).
    check_row(Enchantment::Unbreaking, 5, 3, (5, 8), (55, 8));
    check_row(Enchantment::Mending, 2, 1, (25, 0), (75, 0));
    check_row(Enchantment::CurseOfVanishing, 1, 1, (25, 0), (50, 0));
    check_row(Enchantment::LuckOfTheSea, 2, 3, (15, 9), (65, 9));
    check_row(Enchantment::Lure, 2, 3, (15, 9), (65, 9));
  }

  #[test]
  fn r330_the_7_7_table_matches_every_row() {
    // [L3001] to [L3043], one line per enchantment, in table order:
    // (enchantment, anvil cost, weight, max level, min, max).
    type Row = (Enchantment, u8, u8, u8, (u32, u32), (u32, u32));
    let rows: [Row; 43] = [
      (Enchantment::Protection, 1, 10, 4, (1, 11), (12, 11)),
      (Enchantment::FireProtection, 2, 5, 4, (10, 8), (18, 8)),
      (Enchantment::FeatherFalling, 2, 5, 4, (5, 6), (11, 6)),
      (Enchantment::BlastProtection, 4, 2, 4, (5, 8), (13, 8)),
      (Enchantment::ProjectileProtection, 2, 5, 4, (3, 6), (9, 6)),
      (Enchantment::Respiration, 4, 2, 3, (10, 10), (40, 10)),
      (Enchantment::AquaAffinity, 4, 2, 1, (1, 0), (41, 0)),
      (Enchantment::Thorns, 8, 1, 3, (10, 20), (60, 20)),
      (Enchantment::DepthStrider, 4, 2, 3, (10, 10), (25, 10)),
      (Enchantment::FrostWalker, 4, 2, 2, (10, 10), (25, 10)),
      (Enchantment::SoulSpeed, 8, 1, 3, (10, 10), (25, 10)),
      (Enchantment::SwiftSneak, 8, 1, 3, (25, 25), (75, 25)),
      (Enchantment::Sharpness, 1, 10, 5, (1, 11), (21, 11)),
      (Enchantment::Smite, 2, 5, 5, (5, 8), (25, 8)),
      (Enchantment::BaneOfArthropods, 2, 5, 5, (5, 8), (25, 8)),
      (Enchantment::Knockback, 2, 5, 2, (5, 20), (55, 20)),
      (Enchantment::FireAspect, 4, 2, 2, (10, 20), (60, 20)),
      (Enchantment::Looting, 4, 2, 3, (15, 9), (65, 9)),
      (Enchantment::SweepingEdge, 4, 2, 3, (5, 9), (20, 9)),
      (Enchantment::Efficiency, 1, 10, 5, (1, 10), (51, 10)),
      (Enchantment::SilkTouch, 8, 1, 1, (15, 0), (65, 0)),
      (Enchantment::Unbreaking, 2, 5, 3, (5, 8), (55, 8)),
      (Enchantment::Fortune, 4, 2, 3, (15, 9), (65, 9)),
      (Enchantment::Power, 1, 10, 5, (1, 10), (16, 10)),
      (Enchantment::Punch, 4, 2, 2, (12, 20), (37, 20)),
      (Enchantment::Flame, 4, 2, 1, (20, 0), (50, 0)),
      (Enchantment::Infinity, 8, 1, 1, (20, 0), (50, 0)),
      (Enchantment::LuckOfTheSea, 4, 2, 3, (15, 9), (65, 9)),
      (Enchantment::Lure, 4, 2, 3, (15, 9), (65, 9)),
      (Enchantment::Loyalty, 2, 5, 3, (12, 7), (50, 0)),
      (Enchantment::Impaling, 4, 2, 5, (1, 8), (21, 8)),
      (Enchantment::Riptide, 4, 2, 3, (17, 7), (50, 0)),
      (Enchantment::Channeling, 8, 1, 1, (25, 0), (50, 0)),
      (Enchantment::Multishot, 4, 2, 1, (20, 0), (50, 0)),
      (Enchantment::QuickCharge, 2, 5, 3, (12, 20), (50, 0)),
      (Enchantment::Piercing, 1, 10, 4, (1, 10), (50, 0)),
      (Enchantment::Density, 2, 5, 5, (5, 8), (25, 8)),
      (Enchantment::Breach, 4, 2, 4, (15, 9), (65, 9)),
      (Enchantment::WindBurst, 4, 2, 3, (15, 9), (65, 9)),
      (Enchantment::Lunge, 2, 5, 3, (5, 8), (25, 8)),
      (Enchantment::Mending, 4, 2, 1, (25, 0), (75, 0)),
      (Enchantment::CurseOfBinding, 8, 1, 1, (25, 0), (50, 0)),
      (Enchantment::CurseOfVanishing, 8, 1, 1, (25, 0), (50, 0)),
    ];
    for (e, anvil, weight, max, min, hi) in rows {
      assert_eq!(e.anvil_cost(), anvil, "{e:?} anvil cost");
      check_row(e, weight, max, min, hi);
    }
  }

  #[test]
  fn r330_anvil_costs_match_the_base_lists_of_spec_10_8_4() {
    // [L4883] the base anvil cost of each enchantment.
    let cost_1 = [
      Enchantment::Protection,
      Enchantment::Sharpness,
      Enchantment::Efficiency,
      Enchantment::Power,
      Enchantment::Piercing,
    ];
    let cost_2 = [
      Enchantment::FireProtection,
      Enchantment::ProjectileProtection,
      Enchantment::FeatherFalling,
      Enchantment::Smite,
      Enchantment::BaneOfArthropods,
      Enchantment::Density,
      Enchantment::Knockback,
      Enchantment::Lunge,
      Enchantment::QuickCharge,
      Enchantment::Loyalty,
      Enchantment::Unbreaking,
    ];
    let cost_4 = [
      Enchantment::BlastProtection,
      Enchantment::Respiration,
      Enchantment::AquaAffinity,
      Enchantment::DepthStrider,
      Enchantment::FrostWalker,
      Enchantment::Impaling,
      Enchantment::Breach,
      Enchantment::WindBurst,
      Enchantment::FireAspect,
      Enchantment::Looting,
      Enchantment::SweepingEdge,
      Enchantment::Fortune,
      Enchantment::Punch,
      Enchantment::Flame,
      Enchantment::Multishot,
      Enchantment::Riptide,
      Enchantment::Lure,
      Enchantment::LuckOfTheSea,
      Enchantment::Mending,
    ];
    let cost_8 = [
      Enchantment::Thorns,
      Enchantment::SoulSpeed,
      Enchantment::SwiftSneak,
      Enchantment::CurseOfBinding,
      Enchantment::SilkTouch,
      Enchantment::Infinity,
      Enchantment::Channeling,
      Enchantment::CurseOfVanishing,
    ];
    let total = cost_1.len() + cost_2.len() + cost_4.len() + cost_8.len();
    assert_eq!(total, 43, "every enchantment is in one list");
    let lists: [(&[Enchantment], u8); 4] = [
      (&cost_1, 1),
      (&cost_2, 2),
      (&cost_4, 4),
      (&cost_8, 8),
    ];
    for (list, cost) in lists {
      for e in list {
        assert_eq!(e.anvil_cost(), cost, "{e:?} anvil cost {cost}");
      }
    }
  }

  #[test]
  fn r330_exclusion_groups_match_spec_10_8_1() {
    // [L4803] to [L4809], the member lists of the seven groups.
    let groups: [(ExclusivityGroup, &[Enchantment]); 7] = [
      (
        ExclusivityGroup::ArmorProtection,
        &[
          Enchantment::Protection,
          Enchantment::BlastProtection,
          Enchantment::FireProtection,
          Enchantment::ProjectileProtection,
        ],
      ),
      (
        ExclusivityGroup::Boots,
        &[Enchantment::FrostWalker, Enchantment::DepthStrider],
      ),
      (
        ExclusivityGroup::Bow,
        &[Enchantment::Infinity, Enchantment::Mending],
      ),
      (
        ExclusivityGroup::Crossbow,
        &[Enchantment::Multishot, Enchantment::Piercing],
      ),
      (
        ExclusivityGroup::Damage,
        &[
          Enchantment::Sharpness,
          Enchantment::Smite,
          Enchantment::BaneOfArthropods,
          Enchantment::Impaling,
          Enchantment::Density,
          Enchantment::Breach,
        ],
      ),
      (
        ExclusivityGroup::Mining,
        &[Enchantment::Fortune, Enchantment::SilkTouch],
      ),
      (
        ExclusivityGroup::Trident,
        &[
          Enchantment::Riptide,
          Enchantment::Loyalty,
          Enchantment::Channeling,
        ],
      ),
    ];
    let mut members = 0;
    for (group, list) in groups {
      for e in list {
        assert_eq!(e.group(), Some(group), "{e:?} is in {group:?}");
        members += 1;
      }
      for a in list {
        for b in list {
          if a == b {
            continue;
          }
          let expected = group != ExclusivityGroup::Trident
            || *a == Enchantment::Riptide
            || *b == Enchantment::Riptide;
          assert_eq!(a.conflicts_with(*b), expected, "{a:?}/{b:?}");
        }
      }
    }
    assert_eq!(members, 21, "21 enchantments belong to a group");
    let grouped = Enchantment::ALL.iter().filter(|e| e.group().is_some());
    assert_eq!(grouped.count(), 21, "no other enchantment has a group");
    // [L3001] Feather Falling is not exclusive with the Protection family.
    assert!(
      !Enchantment::FeatherFalling.conflicts_with(Enchantment::Protection)
    );
    // [L4839] and [L4854] Power and Punch are not in any group.
    assert!(!Enchantment::Power.conflicts_with(Enchantment::Punch));
  }

  #[test]
  fn r330_exclusions_are_symmetric_and_irreflexive() {
    for a in Enchantment::ALL {
      assert!(!a.conflicts_with(a), "{a:?} does not exclude itself");
      for b in Enchantment::ALL {
        assert_eq!(
          a.conflicts_with(b),
          b.conflicts_with(a),
          "{a:?} and {b:?} are symmetric"
        );
      }
    }
  }

  #[test]
  fn r330_treasure_and_curses_are_never_offered() {
    // [L4799] the seven treasure enchantments; two of them are curses.
    let treasure = [
      Enchantment::CurseOfBinding,
      Enchantment::CurseOfVanishing,
      Enchantment::SwiftSneak,
      Enchantment::SoulSpeed,
      Enchantment::FrostWalker,
      Enchantment::Mending,
      Enchantment::WindBurst,
    ];
    let curses = [
      Enchantment::CurseOfBinding,
      Enchantment::CurseOfVanishing,
    ];
    for e in Enchantment::ALL {
      assert_eq!(e.is_treasure(), treasure.contains(&e), "{e:?} treasure");
      assert_eq!(e.is_curse(), curses.contains(&e), "{e:?} curse");
      if e.is_treasure() {
        assert!(!e.offered_by_table(), "{e:?} is never offered");
      }
    }
    assert_eq!(Enchantment::ALL.iter().filter(|e| e.is_curse()).count(), 2);
    // [L3088] the 36 candidates of the table, in the order given there.
    let offered = [
      Enchantment::Protection,
      Enchantment::FireProtection,
      Enchantment::FeatherFalling,
      Enchantment::BlastProtection,
      Enchantment::ProjectileProtection,
      Enchantment::Respiration,
      Enchantment::AquaAffinity,
      Enchantment::Thorns,
      Enchantment::DepthStrider,
      Enchantment::Sharpness,
      Enchantment::Smite,
      Enchantment::BaneOfArthropods,
      Enchantment::Knockback,
      Enchantment::FireAspect,
      Enchantment::Looting,
      Enchantment::SweepingEdge,
      Enchantment::Efficiency,
      Enchantment::SilkTouch,
      Enchantment::Unbreaking,
      Enchantment::Fortune,
      Enchantment::Power,
      Enchantment::Punch,
      Enchantment::Flame,
      Enchantment::Infinity,
      Enchantment::LuckOfTheSea,
      Enchantment::Lure,
      Enchantment::Loyalty,
      Enchantment::Impaling,
      Enchantment::Riptide,
      Enchantment::Channeling,
      Enchantment::Multishot,
      Enchantment::QuickCharge,
      Enchantment::Piercing,
      Enchantment::Density,
      Enchantment::Breach,
      Enchantment::Lunge,
    ];
    assert_eq!(offered.len(), 36);
    for e in offered {
      assert!(e.offered_by_table(), "{e:?} is offered (L3088)");
    }
    let count = Enchantment::ALL.iter().filter(|e| e.offered_by_table());
    assert_eq!(count.count(), 36, "36 are offered, 7 are treasure");
  }

  #[test]
  fn r591_the_table_takes_an_axe_for_a_tool() {
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);
    let at_table = |kind: ItemKind| -> Vec<Enchantment> {
      Enchantment::ALL
        .into_iter()
        .filter(|e| e.offered_by_table() && e.is_primary_for(kind))
        .collect()
    };
    let tool = [
      Enchantment::Efficiency,
      Enchantment::SilkTouch,
      Enchantment::Unbreaking,
      Enchantment::Fortune,
    ];
    let found = at_table(axe);
    assert_eq!(found.len(), tool.len(), "{found:?}");
    assert!(tool.iter().all(|e| found.contains(e)), "{found:?}");
    // A book on the Anvil still gives an axe an edge.
    assert!(Enchantment::Sharpness.applies_to(axe));
    assert!(at_table(sword).contains(&Enchantment::Sharpness));
    // Thorns comes to chestplates.
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let chest = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    assert!(!Enchantment::Thorns.is_primary_for(helmet));
    assert!(Enchantment::Thorns.is_primary_for(chest));
    assert!(Enchantment::Thorns.is_primary_for(ItemKind::EnchantedBook));
  }

  #[test]
  fn r330_applies_to_uses_the_item_groups_of_spec_10_8_1() {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood);
    let pickaxe = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone);
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather);
    let bow = ItemKind::Bow;
    let shield = ItemKind::Shield;
    // [L4839] Sharpness: swords, spears, axes.
    assert!(Enchantment::Sharpness.applies_to(sword));
    assert!(Enchantment::Sharpness.applies_to(axe));
    assert!(!Enchantment::Sharpness.applies_to(pickaxe));
    // [L4840] Smite: weapons, so swords and axes.
    assert!(Enchantment::Smite.applies_to(axe));
    assert!(!Enchantment::Smite.applies_to(shield));
    // [L4821] Feather Falling: boots only. [L4822] Respiration: helmets.
    assert!(Enchantment::FeatherFalling.applies_to(boots));
    assert!(!Enchantment::FeatherFalling.applies_to(helmet));
    assert!(Enchantment::Respiration.applies_to(helmet));
    assert!(!Enchantment::Respiration.applies_to(boots));
    // [L4817] Protection: any armour.
    assert!(Enchantment::Protection.applies_to(boots));
    assert!(!Enchantment::Protection.applies_to(sword));
    // [L4851] Efficiency: mining tools, shears included.
    assert!(Enchantment::Efficiency.applies_to(ItemKind::Shears));
    // [L4852] Silk Touch: no shears.
    assert!(!Enchantment::SilkTouch.applies_to(ItemKind::Shears));
    // [L4854] Power: bows only.
    assert!(Enchantment::Power.applies_to(bow));
    assert!(!Enchantment::Power.applies_to(sword));
    // [L4877] Unbreaking: anything with durability, shields included.
    assert!(Enchantment::Unbreaking.applies_to(shield));
    assert!(!Enchantment::Unbreaking.applies_to(ItemKind::Book));
  }

  #[test]
  fn r331_an_enchanted_book_takes_every_enchantment() {
    // [L2993] and [L3065]: a book holds enchantments; R331 infers all 43.
    for e in Enchantment::ALL {
      assert!(e.applies_to(ItemKind::EnchantedBook), "{e:?} on a book");
    }
    // A plain Book takes none (L3090): it becomes an Enchanted Book.
    for e in Enchantment::ALL {
      assert!(!e.applies_to(ItemKind::Book), "{e:?} on a plain book");
    }
  }

  #[test]
  fn r330_the_cost_of_the_top_level_is_read_from_its_formula() {
    // [L3001] Thorns max "60 + 20" at level 3 is 60 + 2 * 20.
    assert_eq!(Enchantment::Thorns.max_cost(3), 100);
    assert_eq!(Enchantment::Thorns.min_cost(3), 50);
  }

  #[test]
  #[should_panic(expected = "Mending has levels 1 to 1, not 2")]
  fn r330_a_level_above_the_maximum_is_refused() {
    // [L3041] Mending has one level.
    Enchantment::Mending.min_cost(2);
  }
}
