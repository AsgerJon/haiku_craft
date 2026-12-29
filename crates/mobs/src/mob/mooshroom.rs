//! What a mooshroom does with a flower and with a bowl, and what it
//! remembers (stew document, 6.2; game description, L3478; R596).
//!
//! A grown brown one eats a flower of the stew table and remembers its
//! effect until a bowl takes it. Every grown one fills an empty bowl: with
//! the stew of the flower that it remembers, or with mushroom stew.
//! APPROX: a calf does neither. The document asks for an adult where a
//! flower is given, and says nothing of a calf and a bowl.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  stew_effect_of, BlockKind, Coat, Content, FoodKind, ItemKind, MobKind,
  StatusEffect,
};
use haiku_core::{BinReader, BinWriter, CodecError};
use haiku_items::ItemStack;

use super::Mob;
use crate::entity::{decode_index, encode_index};
use crate::mooshroom_use::MooshroomUse;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a mooshroom smokes after it refused a flower. APPROX:
/// the document says that "smoke shows the refusal" (V) and gives no time.
const SMOKE_TICKS: u8 = 20;

/// Field name for the memory of a flower on another creature, or one of an
/// effect that lasts no time.
const FLOWER_FIELD: &str = "remembered flower";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// The effect of the flower that a brown mooshroom remembers, with its
  /// ticks (stew document, 6.2; R596). `None` for every other creature.
  pub fn remembered_flower(&self) -> Option<(StatusEffect, u32)> {
    self.flower
  }

  /// Whether it smokes, because it refused a flower just now (stew
  /// document, 6.2; R596).
  pub fn is_smoking(&self) -> bool {
    self.smoke > 0
  }

  /// Whether this is a grown mooshroom.
  fn is_grown_mooshroom(&self) -> bool {
    self.kind == MobKind::Mooshroom && !self.is_baby()
  }

  /// Offers the creature the block `flower` (stew document, 6.2; R596). A
  /// grown brown mooshroom takes a flower of the stew table (`AteFlower`),
  /// for which the caller uses it up, or refuses it while it remembers one,
  /// and smokes (`RefusedFlower`); APPROX (V) for both (11.1). `None` when
  /// nothing happens: a red one ignores flowers, and so does every other
  /// creature.
  pub(crate) fn offer_flower(
    &mut self,
    flower: BlockKind,
  ) -> Option<MooshroomUse> {
    if !self.is_grown_mooshroom() || self.coat != Coat::Brown {
      return None;
    }
    let effect = stew_effect_of(flower)?;
    if self.flower.is_some() {
      self.smoke = SMOKE_TICKS;
      return Some(MooshroomUse::RefusedFlower);
    }
    self.flower = Some(effect);
    Some(MooshroomUse::AteFlower)
  }

  /// What a grown mooshroom fills an empty bowl with (L3478; stew
  /// document, 6.2; R596): the stew of the flower that it remembers, which
  /// it then forgets, or mushroom stew. `None` for every other creature.
  pub(crate) fn fill_bowl(&mut self, c: &Content) -> Option<ItemStack> {
    if !self.is_grown_mooshroom() {
      return None;
    }
    let Some(effect) = self.flower.take() else {
      return Some(ItemStack::of(
        ItemKind::Food(FoodKind::MushroomStew),
        1,
        c,
      ));
    };
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let mut stew = ItemStack::of(kind, 1, c);
    stew.stew_effects = vec![effect];
    Some(stew)
  }

  /// Writes the flower that the mooshroom remembers (R596): the index of
  /// the effect and its ticks. It ends a `TAG_MOB_FLOWER` record.
  ///
  /// # Panics
  ///
  /// When it remembers none, whose record has another tag.
  pub(crate) fn encode_flower(&self, w: &mut BinWriter) {
    let (effect, ticks) =
      self.flower.expect("only a remembered flower is written");
    w.u8(encode_index(&StatusEffect::ALL, &effect));
    w.u32(ticks);
  }

  /// Reads the flower that `encode_flower` wrote, onto this creature
  /// (R596). The colour follows after the records (`coats.rs`), so a red
  /// one is not told from a brown one here.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown effect, an effect of no
  /// ticks, and a creature that is no mooshroom.
  pub(crate) fn decode_flower(
    &mut self,
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    let effect = decode_index(&StatusEffect::ALL, r.u8()?)?;
    let ticks = r.u32()?;
    if self.kind != MobKind::Mooshroom || ticks == 0 {
      return Err(CodecError::InvalidValue {
        what: FLOWER_FIELD,
        value: u64::from(ticks),
      });
    }
    self.flower = Some((effect, ticks));
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::SmallFlower;
  use haiku_core::Rng;

  /// The effect of an Allium (stew document, section 5).
  const ALLIUM: (StatusEffect, u32) = (StatusEffect::FireResistance, 60);

  /// A grown mooshroom in the coat `coat`.
  fn mooshroom(coat: Coat) -> Mob {
    let mut rng = Rng::new(596);
    let mut mob = Mob::new(MobKind::Mooshroom, Content::get(), &mut rng);
    mob.set_coat(coat);
    mob
  }

  /// The block of the small flower `flower`.
  fn block(flower: SmallFlower) -> BlockKind {
    BlockKind::Flower(flower)
  }

  /// What a bowl gives, as the food and its effects.
  fn bowl(mob: &mut Mob) -> Option<(ItemKind, Vec<(StatusEffect, u32)>)> {
    let c = Content::get();
    let stew = mob.fill_bowl(c)?;
    assert_eq!(stew.count, 1);
    Some((stew.def(c).kind, stew.stew_effects))
  }

  #[test]
  fn r596_a_brown_mooshroom_remembers_one_flower_and_refuses_a_second() {
    // Stew document 6.2.
    let mut mob = mooshroom(Coat::Brown);
    let ate = mob.offer_flower(block(SmallFlower::Allium));
    assert_eq!(ate, Some(MooshroomUse::AteFlower));
    assert_eq!(mob.remembered_flower(), Some(ALLIUM));
    assert!(!mob.is_smoking());
    let second = mob.offer_flower(block(SmallFlower::Poppy));
    assert_eq!(second, Some(MooshroomUse::RefusedFlower));
    assert_eq!(mob.remembered_flower(), Some(ALLIUM), "it keeps the first");
    assert!(mob.is_smoking());
    // What is no flower of the table does nothing at all.
    let mut other = mooshroom(Coat::Brown);
    for kind in [BlockKind::RedMushroom, BlockKind::GrassBlock] {
      assert_eq!(other.offer_flower(kind), None, "{kind:?}");
      assert_eq!(other.remembered_flower(), None);
    }
  }

  #[test]
  fn r596_a_red_one_a_calf_and_a_cow_ignore_flowers() {
    let mut calf = mooshroom(Coat::Brown);
    calf.make_baby();
    let mut rng = Rng::new(596);
    let cow = Mob::new(MobKind::Cow, Content::get(), &mut rng);
    for mut mob in [mooshroom(Coat::Temperate), calf, cow] {
      let allium = block(SmallFlower::Allium);
      assert_eq!(mob.offer_flower(allium), None, "{:?}", mob.kind);
      assert_eq!(mob.remembered_flower(), None);
      assert!(!mob.is_smoking());
    }
  }

  #[test]
  fn r596_a_bowl_takes_the_flower_once_and_then_mushroom_stew() {
    let mushrooms: (ItemKind, Vec<(StatusEffect, u32)>) =
      (ItemKind::Food(FoodKind::MushroomStew), Vec::new());
    let of_allium =
      (ItemKind::Food(FoodKind::SuspiciousStew), vec![ALLIUM]);
    let mut brown = mooshroom(Coat::Brown);
    assert_eq!(bowl(&mut brown), Some(mushrooms.clone()));
    brown.offer_flower(block(SmallFlower::Allium));
    assert_eq!(bowl(&mut brown), Some(of_allium));
    assert_eq!(brown.remembered_flower(), None);
    assert_eq!(bowl(&mut brown), Some(mushrooms.clone()));
    let mut red = mooshroom(Coat::Temperate);
    assert_eq!(bowl(&mut red), Some(mushrooms));
    red.make_baby();
    assert_eq!(bowl(&mut red), None, "a calf gives none");
    let mut rng = Rng::new(596);
    let mut cow = Mob::new(MobKind::Cow, Content::get(), &mut rng);
    assert_eq!(bowl(&mut cow), None, "a cow fills no bowl");
  }

  #[test]
  fn r596_a_flower_on_another_creature_or_of_no_ticks_is_refused() {
    let read = |kind: MobKind, bytes: &[u8]| {
      let mut rng = Rng::new(596);
      let mut mob = Mob::new(kind, Content::get(), &mut rng);
      let read = mob.decode_flower(&mut BinReader::new(bytes));
      read.map(|()| mob.remembered_flower())
    };
    let mut fed = mooshroom(Coat::Brown);
    fed.offer_flower(block(SmallFlower::Allium));
    let mut w = BinWriter::new();
    fed.encode_flower(&mut w);
    let good = w.into_bytes();
    assert_eq!(read(MobKind::Mooshroom, &good), Ok(Some(ALLIUM)));
    assert!(read(MobKind::Cow, &good).is_err());
    let none = [good[0], 0, 0, 0, 0];
    assert!(read(MobKind::Mooshroom, &none).is_err());
    let unknown = [u8::MAX, 0, 0, 0, 60];
    assert!(read(MobKind::Mooshroom, &unknown).is_err());
    assert!(read(MobKind::Mooshroom, &good[..4]).is_err());
  }
}
