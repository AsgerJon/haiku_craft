//! FightStrength: the strength budget function of the fights (stronghold
//! design 11.2, R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, ItemKind, MobAttack, MobKind, ToolKind, ToolMaterial,
};
use haiku_items::ItemStack;
use haiku_mobs::Equipment;

use crate::defender_unit::DefenderUnit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of damage that each armour point takes away: 4 percent a
/// point, as the armour rule of the creatures (R527). APPROX: the
/// strength figure uses it as a flat share, with no toughness.
const PROTECTION_PER_POINT: f32 = 0.04;

/// The armour points that count at most: 20, so that a creature always
/// takes at least a fifth of a blow.
const ARMOUR_CAP: f32 = 20.0;

/// Points of damage an arrow of a skeleton deals on Normal, the middle of
/// the 3 to 5 of the roster (APPROX: one figure for the budget).
const ARROW_DAMAGE: f32 = 4.0;

/// Ticks between two arrows of a skeleton (SHOT_INTERVAL of the creature
/// step).
const SHOT_INTERVAL: f32 = 40.0;

/// Ticks between two blows by hand (the creature step's cooldown).
const MELEE_INTERVAL: f32 = 20.0;

/// Ticks in a second, the unit of the damage per second.
const TICKS_PER_SECOND: f32 = 20.0;

/// The hand figure of a skeleton that fights without its bow (spec 6.3).
const BOWLESS_HAND: f32 = 2.0;

/// Points of damage that one point of explosion power stands for in the
/// budget, per second (APPROX: a creeper's blast is one burst, so it is
/// counted as a sustained figure of its own).
const BLAST_PER_POWER: f32 = 2.0;

/// The divisor that turns health times damage into the small numbers of
/// the table: a zombie of the roster is 6.5.
const STRENGTH_SCALE: f32 = 10.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The strength budget function (stronghold design 11.2; R534).
///
/// APPROX: the design says only that "strength is counted in a budget
/// that the host game defines, for example the total health and damage
/// of a roster". This game defines the strength of one creature as
///
/// `effective health * damage per second / 10`
///
/// where the effective health is its health divided by what its armour
/// lets through (each point of natural and worn armour takes 4 percent,
/// to at most 20 points), and the damage per second is, on Normal, the
/// blow by hand plus the weapon (one blow a second), a skeleton's arrow
/// of 4 every two seconds, or a creeper's blast power times 2. A roster
/// costs the sum of its creatures. A plain zombie costs 6.5, a skeleton
/// 4, a creeper 12, a wither skeleton with its stone sword 16.
#[derive(Clone, Copy, Debug)]
pub struct FightStrength;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FightStrength {
  /// The strength of one unit.
  ///
  /// # Panics
  ///
  /// When the unit lists a piece that does not fit its slot, or a kind
  /// that carries nothing lists gear.
  pub fn of(unit: &DefenderUnit, content: &Content) -> f32 {
    let def = content.mob(unit.kind);
    let mut gear = Equipment::empty();
    for &(slot, item) in unit.gear {
      let stack = ItemStack::of(item, 1, content);
      gear.set(slot, Some(stack), content);
    }
    let (worn, _toughness) = gear.armor_totals(content);
    let armour = (def.armor + worn).min(ARMOUR_CAP);
    let health = unit.health.unwrap_or(def.max_health);
    let effective = health / (1.0 - armour * PROTECTION_PER_POINT);
    let weapon = gear.weapon_figure(content);
    let output = match (def.attack, unit.kind) {
      (MobAttack::Melee { damage }, MobKind::WitherSkeleton) => {
        // The roster's figure is the hand with its stone sword.
        let stone = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone);
        let hand = damage - Equipment::figure_of_kind(stone, content);
        (hand + weapon) * TICKS_PER_SECOND / MELEE_INTERVAL
      }
      (MobAttack::Melee { damage }, _) => {
        (damage + weapon) * TICKS_PER_SECOND / MELEE_INTERVAL
      }
      (MobAttack::Bow, _) if gear.has_bow(content) => {
        ARROW_DAMAGE * TICKS_PER_SECOND / SHOT_INTERVAL
      }
      (MobAttack::Bow, _) => {
        (BOWLESS_HAND + weapon) * TICKS_PER_SECOND / MELEE_INTERVAL
      }
      (MobAttack::Explode { power, .. }, _) => power * BLAST_PER_POWER,
      (MobAttack::None, _) => 0.0,
    };
    effective * output / STRENGTH_SCALE
  }

  /// The strength of a roster: the sum over its units.
  pub fn of_all(units: &[DefenderUnit], content: &Content) -> f32 {
    units.iter().map(|u| FightStrength::of(u, content)).sum()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{ArmorMaterial, ArmorPiece};
  use haiku_items::EquipmentSlot;

  use super::*;

  fn plain(kind: MobKind) -> DefenderUnit {
    static BOW: [(EquipmentSlot, ItemKind); 1] =
      [(EquipmentSlot::Mainhand, ItemKind::Bow)];
    static STONE: [(EquipmentSlot, ItemKind); 1] = [(
      EquipmentSlot::Mainhand,
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
    )];
    DefenderUnit {
      kind,
      health: None,
      gear: match kind {
        MobKind::Skeleton => &BOW,
        MobKind::WitherSkeleton => &STONE,
        _ => &[],
      },
    }
  }

  #[test]
  fn r534_the_strength_of_the_four_kinds_from_health_armour_and_damage() {
    let c = Content::get();
    let near = |got: f32, want: f32| (got - want).abs() < 0.05;
    let zombie = FightStrength::of(&plain(MobKind::Zombie), c);
    assert!(near(zombie, 6.52), "zombie {zombie}");
    let skeleton = FightStrength::of(&plain(MobKind::Skeleton), c);
    assert!(near(skeleton, 4.0), "skeleton {skeleton}");
    let creeper = FightStrength::of(&plain(MobKind::Creeper), c);
    assert!(near(creeper, 12.0), "creeper {creeper}");
    let wither = FightStrength::of(&plain(MobKind::WitherSkeleton), c);
    assert!(near(wither, 16.0), "wither skeleton {wither}");
  }

  #[test]
  fn r534_health_armour_and_weapon_raise_the_strength() {
    static IRON: [(EquipmentSlot, ItemKind); 3] = [
      (
        EquipmentSlot::Head,
        ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
      ),
      (
        EquipmentSlot::Chest,
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
      ),
      (
        EquipmentSlot::Mainhand,
        ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      ),
    ];
    let c = Content::get();
    let base = FightStrength::of(&plain(MobKind::Zombie), c);
    let more_health = DefenderUnit {
      health: Some(40.0),
      ..plain(MobKind::Zombie)
    };
    let armed = DefenderUnit {
      gear: &IRON,
      ..plain(MobKind::Zombie)
    };
    assert!((FightStrength::of(&more_health, c) - 2.0 * base).abs() < 0.01);
    assert!(FightStrength::of(&armed, c) > 3.0 * base);
    let both = DefenderUnit {
      health: Some(40.0),
      gear: &IRON,
      ..plain(MobKind::Zombie)
    };
    assert!(FightStrength::of(&both, c) > FightStrength::of(&armed, c));
    assert!(
      (FightStrength::of_all(&[armed, both], c)
        - FightStrength::of(&armed, c)
        - FightStrength::of(&both, c))
      .abs()
        < 1e-4
    );
  }
}
