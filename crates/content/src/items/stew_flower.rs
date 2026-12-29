//! StewFlower: the flowers of a suspicious stew and the effect of each
//! (suspicious stew document, section 5; R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, ItemKind, SmallFlower, StatusEffect};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many flowers the table of section 5 has.
const FLOWERS: usize = 17;

/// The table of section 5: each flower with its effect and the ticks the
/// effect lasts. It is complete, and every stew effect is at level I.
const STEW_FLOWERS: [(BlockKind, StatusEffect, u32); FLOWERS] = [
  (
    BlockKind::Flower(SmallFlower::Allium),
    StatusEffect::FireResistance,
    60,
  ),
  (
    BlockKind::Flower(SmallFlower::AzureBluet),
    StatusEffect::Blindness,
    220,
  ),
  (BlockKind::OpenEyeblossom, StatusEffect::Blindness, 220),
  (
    BlockKind::Flower(SmallFlower::BlueOrchid),
    StatusEffect::Saturation,
    7,
  ),
  (
    BlockKind::Flower(SmallFlower::Dandelion),
    StatusEffect::Saturation,
    7,
  ),
  (
    BlockKind::Flower(SmallFlower::GoldenDandelion),
    StatusEffect::Saturation,
    7,
  ),
  (BlockKind::ClosedEyeblossom, StatusEffect::Nausea, 140),
  (
    BlockKind::Flower(SmallFlower::Cornflower),
    StatusEffect::JumpBoost,
    100,
  ),
  (
    BlockKind::Flower(SmallFlower::LilyOfTheValley),
    StatusEffect::Poison,
    220,
  ),
  (
    BlockKind::Flower(SmallFlower::OxeyeDaisy),
    StatusEffect::Regeneration,
    140,
  ),
  (
    BlockKind::Flower(SmallFlower::Poppy),
    StatusEffect::NightVision,
    100,
  ),
  (
    BlockKind::Flower(SmallFlower::Torchflower),
    StatusEffect::NightVision,
    100,
  ),
  (
    BlockKind::Flower(SmallFlower::RedTulip),
    StatusEffect::Weakness,
    140,
  ),
  (
    BlockKind::Flower(SmallFlower::OrangeTulip),
    StatusEffect::Weakness,
    140,
  ),
  (
    BlockKind::Flower(SmallFlower::WhiteTulip),
    StatusEffect::Weakness,
    140,
  ),
  (
    BlockKind::Flower(SmallFlower::PinkTulip),
    StatusEffect::Weakness,
    140,
  ),
  (
    BlockKind::Flower(SmallFlower::WitherRose),
    StatusEffect::Wither,
    140,
  ),
];

/// The same flowers as items, for the ingredient of the recipe (6.1).
pub(crate) const STEW_FLOWER_ITEMS: [ItemKind; FLOWERS] = {
  let mut items = [ItemKind::Bowl; FLOWERS];
  let mut at = 0;
  while at < FLOWERS {
    items[at] = ItemKind::Block(STEW_FLOWERS[at].0);
    at += 1;
  }
  items
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The effect that the flower `kind` gives a suspicious stew, with its
/// ticks, or `None` for a block that is no flower of the table (suspicious
/// stew document, section 5; R596). It holds for crafting and for
/// mooshrooms. The effect is always at level I.
pub fn stew_effect_of(kind: BlockKind) -> Option<(StatusEffect, u32)> {
  STEW_FLOWERS
    .iter()
    .find(|(flower, _, _)| *flower == kind)
    .map(|&(_, effect, ticks)| (effect, ticks))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r596_every_flower_has_the_effect_and_the_ticks_of_the_table() {
    let of = |flower| stew_effect_of(BlockKind::Flower(flower));
    let blind = Some((StatusEffect::Blindness, 220));
    let fed = Some((StatusEffect::Saturation, 7));
    let seen = Some((StatusEffect::NightVision, 100));
    let weak = Some((StatusEffect::Weakness, 140));
    let fire = Some((StatusEffect::FireResistance, 60));
    assert_eq!(of(SmallFlower::Allium), fire);
    assert_eq!(of(SmallFlower::AzureBluet), blind);
    assert_eq!(stew_effect_of(BlockKind::OpenEyeblossom), blind);
    assert_eq!(of(SmallFlower::BlueOrchid), fed);
    assert_eq!(of(SmallFlower::Dandelion), fed);
    assert_eq!(of(SmallFlower::GoldenDandelion), fed);
    let closed = stew_effect_of(BlockKind::ClosedEyeblossom);
    assert_eq!(closed, Some((StatusEffect::Nausea, 140)));
    let jump = Some((StatusEffect::JumpBoost, 100));
    assert_eq!(of(SmallFlower::Cornflower), jump);
    let poison = Some((StatusEffect::Poison, 220));
    assert_eq!(of(SmallFlower::LilyOfTheValley), poison);
    let heal = Some((StatusEffect::Regeneration, 140));
    assert_eq!(of(SmallFlower::OxeyeDaisy), heal);
    assert_eq!(of(SmallFlower::Poppy), seen);
    assert_eq!(of(SmallFlower::Torchflower), seen);
    assert_eq!(of(SmallFlower::RedTulip), weak);
    assert_eq!(of(SmallFlower::OrangeTulip), weak);
    assert_eq!(of(SmallFlower::WhiteTulip), weak);
    assert_eq!(of(SmallFlower::PinkTulip), weak);
    let wither = Some((StatusEffect::Wither, 140));
    assert_eq!(of(SmallFlower::WitherRose), wither);
  }

  #[test]
  fn r596_the_table_has_all_small_flowers_and_no_other_block() {
    // 15 small flowers and the two eyeblossoms are the 17 of the table.
    let with: Vec<BlockKind> = BlockKind::all()
      .into_iter()
      .filter(|&kind| stew_effect_of(kind).is_some())
      .collect();
    assert_eq!(with.len(), FLOWERS);
    for flower in SmallFlower::ALL {
      assert!(with.contains(&BlockKind::Flower(flower)), "{flower:?}");
    }
    assert_eq!(stew_effect_of(BlockKind::RedMushroom), None);
    // The recipe takes the same flowers, each as its item.
    for kind in with {
      assert!(STEW_FLOWER_ITEMS.contains(&ItemKind::Block(kind)));
    }
  }
}
