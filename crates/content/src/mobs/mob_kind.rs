//! MobKind: the v1 creatures (Spec 8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the twenty-two creatures of the v1 scope (Spec 8.3). The first
/// seven are the MUST creatures. The Spider was removed at the owner's
/// request (Cleanroom spec four hostile creatures, section 1), and its
/// save slot is retired (see `SAVE_SLOTS`). Villager was added by R430
/// (Spec 8.3, 8.7), Wolf, Cat, and Horse by R433 (Spec 8.5.2), Rabbit by
/// R440 (Spec 8.3.1), Fox by R441 (Spec 8.3.1), Armadillo by R442 (Spec
/// 8.3.1), Llama by R444 (Spec 8.3.1), and Camel by R445 (Spec 8.3.1).
/// The Wither Skeleton came from the four-creatures spec section 8, and
/// the Vex from R540. The Iron Golem, the Zombie Villager and the Witch
/// came from the villager document, section 13 (R576). The Mooshroom is
/// the last kind, with the last save slot (stew document, 6.2; R596).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobKind {
  /// Pig, a passive animal (Spec 8.3.1).
  Pig,
  /// Cow, a passive animal (Spec 8.3.1).
  Cow,
  /// Sheep, a passive animal (Spec 8.3.1).
  Sheep,
  /// Chicken, a passive animal (Spec 8.3.1).
  Chicken,
  /// Zombie, a hostile monster (Spec 8.3.3).
  Zombie,
  /// Skeleton, a hostile monster (Spec 8.3.3).
  Skeleton,
  /// Creeper, a hostile monster (Spec 8.3.3).
  Creeper,
  /// Villager, a land creature that trades (Spec 8.3, 8.7; R430).
  Villager,
  /// Wolf, a pack animal that tames to a bone (Spec 8.3.1; R433).
  Wolf,
  /// Cat, a land animal that tames to raw fish (Spec 8.3.1; R433).
  Cat,
  /// Horse, a rideable animal that tames by riding (Spec 8.3.1; R433).
  Horse,
  /// Rabbit, a small passive animal that breeds on carrots (Spec 8.3.1,
  /// 8.5.1; R440).
  Rabbit,
  /// Fox, a small forest animal that breeds on sweet berries (Spec 8.3.1,
  /// 8.5.1; R441).
  Fox,
  /// Armadillo, a small passive animal of the dry biomes that breeds on
  /// spider eyes (Spec 8.3.1, 8.5.1; R442).
  Armadillo,
  /// Llama, a land animal of the savanna plateau and the windswept
  /// hills (Spec 8.3.1, 2.6.2; R444).
  Llama,
  /// Camel, a desert animal that stands on sand (Spec 8.3.1, 8.2.4;
  /// R445).
  Camel,
  /// Wither Skeleton, a hostile monster of the Nether fortress, with a
  /// withering blow (four-creatures spec 8.1 to 8.5).
  WitherSkeleton,
  /// Vex, a small hostile flying spirit that passes through solid cells
  /// (game description 8.3.3; stronghold design 4; R540).
  Vex,
  /// Iron Golem, which villagers call and which fights the hostile
  /// creatures around it (Spec 8.3.1 (L3509); villager document, 13.3;
  /// R576).
  IronGolem,
  /// Zombie Villager, what a zombie makes of a villager, which can be
  /// cured (Spec 8.3.3 (L3530); villager document, 13.4 and 13.5; R576).
  ZombieVillager,
  /// Witch, what lightning makes of a villager (Spec 8.3.3 (L3541);
  /// villager document, 13.6; R576). The potions it throws are a gap.
  Witch,
  /// Mooshroom, the red or brown cow of the Mushroom Fields that fills a
  /// bowl with stew (Spec 8.3.1 (L3478), 8.4 (L3603); stew document, 6.2;
  /// R596).
  Mooshroom,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobKind {
  /// Every live member in declaration order. Saves do not index this
  /// table: they index `SAVE_SLOTS`, which keeps the old positions.
  pub const ALL: [MobKind; 22] = [
    MobKind::Pig,
    MobKind::Cow,
    MobKind::Sheep,
    MobKind::Chicken,
    MobKind::Zombie,
    MobKind::Skeleton,
    MobKind::Creeper,
    MobKind::Villager,
    MobKind::Wolf,
    MobKind::Cat,
    MobKind::Horse,
    MobKind::Rabbit,
    MobKind::Fox,
    MobKind::Armadillo,
    MobKind::Llama,
    MobKind::Camel,
    MobKind::WitherSkeleton,
    MobKind::Vex,
    MobKind::IronGolem,
    MobKind::ZombieVillager,
    MobKind::Witch,
    MobKind::Mooshroom,
  ];

  /// The save slot of each kind: a chunk blob writes a mob as its index
  /// here. A slot never moves, so a removed kind leaves `None` behind,
  /// and new kinds go at the end.
  ///
  /// Slot 7 held the Spider until it was removed (Cleanroom spec four
  /// hostile creatures, section 1). A saved mob in that slot is dropped
  /// when its chunk loads (see `Mob::decode`).
  pub const SAVE_SLOTS: [Option<MobKind>; 23] = [
    Some(MobKind::Pig),
    Some(MobKind::Cow),
    Some(MobKind::Sheep),
    Some(MobKind::Chicken),
    Some(MobKind::Zombie),
    Some(MobKind::Skeleton),
    Some(MobKind::Creeper),
    // Retired: the Spider, removed at the owner's request (spec 1).
    None,
    Some(MobKind::Villager),
    Some(MobKind::Wolf),
    Some(MobKind::Cat),
    Some(MobKind::Horse),
    Some(MobKind::Rabbit),
    Some(MobKind::Fox),
    Some(MobKind::Armadillo),
    Some(MobKind::Llama),
    Some(MobKind::Camel),
    // Added by the four-creatures spec (section 8).
    Some(MobKind::WitherSkeleton),
    // Added by R540.
    Some(MobKind::Vex),
    // Added by R576.
    Some(MobKind::IronGolem),
    Some(MobKind::ZombieVillager),
    Some(MobKind::Witch),
    // Added by R596: the last slot.
    Some(MobKind::Mooshroom),
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      MobKind::Pig => "pig",
      MobKind::Cow => "cow",
      MobKind::Sheep => "sheep",
      MobKind::Chicken => "chicken",
      MobKind::Zombie => "zombie",
      MobKind::Skeleton => "skeleton",
      MobKind::Creeper => "creeper",
      MobKind::Villager => "villager",
      MobKind::Wolf => "wolf",
      MobKind::Cat => "cat",
      MobKind::Horse => "horse",
      MobKind::Rabbit => "rabbit",
      MobKind::Fox => "fox",
      MobKind::Armadillo => "armadillo",
      MobKind::Llama => "llama",
      MobKind::Camel => "camel",
      MobKind::WitherSkeleton => "wither_skeleton",
      MobKind::Vex => "vex",
      MobKind::IronGolem => "iron_golem",
      MobKind::ZombieVillager => "zombie_villager",
      MobKind::Witch => "witch",
      MobKind::Mooshroom => "mooshroom",
    }
  }

  /// Whether the kind is in the horse family: a horse.
  ///
  /// The family tames by riding, takes the horse feeding table, and
  /// takes a saddle (Spec 8.5.2, 8.5.3, 8.5.4; R433).
  pub fn is_horse_family(self) -> bool {
    matches!(self, MobKind::Horse)
  }

  /// The size of a baby of this kind as a share of the grown size, so a
  /// baby is drawn smaller (L3611; R448). Only the Horse value is the
  /// spec's; every other value is APPROX, labelled in the match.
  pub fn baby_scale(self) -> f64 {
    match self {
      // [L3611] A baby horse has a base size of 0.7.
      MobKind::Horse => 0.7,
      // APPROX: the spec gives no baby size for a pig. 0.6 is the spec's
      // value for the land animals of a similar build (Fox, Camel).
      MobKind::Pig => 0.6,
      // APPROX: the spec gives no baby size for a cow, so as for the pig.
      // The mooshroom has the build of the cow (R596).
      MobKind::Cow | MobKind::Mooshroom => 0.6,
      // APPROX: the spec gives no baby size for a sheep. 0.55 is the
      // spec's value for the Goat, a hoofed animal of a similar build.
      MobKind::Sheep => 0.55,
      // APPROX: the spec gives no baby size for a chicken. 0.4 sits
      // between the Turtle (0.3) and the land animals (0.6).
      MobKind::Chicken => 0.4,
      // APPROX: the spec gives no baby size for a wolf. 0.6 is the value
      // of the Fox, a canine-sized animal.
      MobKind::Wolf => 0.6,
      // APPROX: the spec gives no baby size for a cat. A cat is smaller
      // than the Fox, so it gets half size.
      MobKind::Cat => 0.5,
      // APPROX: the spec gives no baby size for a villager, so a half
      // size baby (R448).
      MobKind::Villager => 0.5,
      // APPROX: v1 breeds none of these hostile kinds, so no baby of
      // them is drawn. 0.5 is the half size of a baby (R448).
      MobKind::Zombie
      | MobKind::Skeleton
      | MobKind::Creeper
      | MobKind::WitherSkeleton
      | MobKind::Vex => 0.5,
      // [L3611] A baby fox, camel and armadillo is 0.6 of its grown size.
      MobKind::Fox | MobKind::Camel | MobKind::Armadillo => 0.6,
      // APPROX: the spec gives no baby size for a rabbit or a llama.
      MobKind::Rabbit | MobKind::Llama => 0.5,
      // APPROX (R576): the child of a zombie villager is drawn at the half
      // size of a villager's. The golem and the witch have no young, so
      // the half size of the hostile kinds stands for them too.
      MobKind::IronGolem | MobKind::ZombieVillager | MobKind::Witch => 0.5,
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
  fn r430_villager_is_save_slot_eight_and_named_villager() {
    assert_eq!(MobKind::SAVE_SLOTS[8], Some(MobKind::Villager));
    assert_eq!(MobKind::Villager.name(), "villager");
  }

  #[test]
  fn r433_wolf_cat_and_horse_follow_the_villager_in_the_save_table() {
    // Saves index `SAVE_SLOTS`, so the new kinds go at the end (R430).
    assert_eq!(MobKind::SAVE_SLOTS[9], Some(MobKind::Wolf));
    assert_eq!(MobKind::SAVE_SLOTS[10], Some(MobKind::Cat));
    assert_eq!(MobKind::SAVE_SLOTS[11], Some(MobKind::Horse));
    assert_eq!(MobKind::Wolf.name(), "wolf");
    assert_eq!(MobKind::Cat.name(), "cat");
    assert_eq!(MobKind::Horse.name(), "horse");
  }

  #[test]
  fn r440_rabbit_follows_the_horse_and_is_named_rabbit() {
    // Saves index `SAVE_SLOTS`, so the rabbit goes after the horse (R440).
    assert_eq!(MobKind::SAVE_SLOTS[12], Some(MobKind::Rabbit));
    assert_eq!(MobKind::Rabbit.name(), "rabbit");
  }

  #[test]
  fn r441_fox_follows_the_rabbit_and_is_named_fox() {
    // Saves index `SAVE_SLOTS`, so the fox goes after the rabbit (R441).
    assert_eq!(MobKind::SAVE_SLOTS[13], Some(MobKind::Fox));
    assert_eq!(MobKind::Fox.name(), "fox");
  }

  #[test]
  fn r442_armadillo_follows_the_fox_and_is_named_armadillo() {
    // Saves index `SAVE_SLOTS`, so the armadillo goes after the fox (R442).
    assert_eq!(MobKind::SAVE_SLOTS[14], Some(MobKind::Armadillo));
    assert_eq!(MobKind::Armadillo.name(), "armadillo");
  }

  #[test]
  fn r444_llama_follows_the_armadillo_and_is_named_llama() {
    // Saves index `SAVE_SLOTS`, so the llama goes after the armadillo
    // (R444).
    assert_eq!(MobKind::SAVE_SLOTS[15], Some(MobKind::Llama));
    assert_eq!(MobKind::Llama.name(), "llama");
  }

  #[test]
  fn r445_camel_follows_the_llama_and_is_named_camel() {
    // Saves index `SAVE_SLOTS`, so the camel goes after the llama (R445).
    assert_eq!(MobKind::SAVE_SLOTS[16], Some(MobKind::Camel));
    assert_eq!(MobKind::Camel.name(), "camel");
  }

  #[test]
  fn wither_skeleton_is_the_last_slot_and_named_wither_skeleton() {
    // Saves index `SAVE_SLOTS`, so the new kind goes after the camel and
    // no older slot moves (four-creatures spec 8).
    // R540 added the vex after it, so the table is one longer now.
    assert_eq!(MobKind::SAVE_SLOTS[17], Some(MobKind::WitherSkeleton));
    assert_eq!(MobKind::ALL[16], MobKind::WitherSkeleton);
    assert_eq!(MobKind::WitherSkeleton.name(), "wither_skeleton");
  }

  #[test]
  fn r540_the_vex_follows_the_wither_skeleton_and_is_named_vex() {
    // Saves index `SAVE_SLOTS`, so the vex goes after the wither skeleton
    // and no older slot moves (R540). R576 added three kinds after it, so
    // it is not the last slot now.
    assert_eq!(MobKind::SAVE_SLOTS[18], Some(MobKind::Vex));
    assert_eq!(MobKind::ALL[17], MobKind::Vex);
    assert_eq!(MobKind::Vex.name(), "vex");
  }

  #[test]
  fn r576_golem_zombie_villager_and_witch_follow_the_vex() {
    // Saves index `SAVE_SLOTS`, so the new kinds go after the vex and no
    // older slot moves. R596 added the mooshroom after them.
    let new = [
      (MobKind::IronGolem, "iron_golem"),
      (MobKind::ZombieVillager, "zombie_villager"),
      (MobKind::Witch, "witch"),
    ];
    for (i, (kind, name)) in new.into_iter().enumerate() {
      assert_eq!(MobKind::SAVE_SLOTS[19 + i], Some(kind));
      assert_eq!(MobKind::ALL[18 + i], kind);
      assert_eq!(kind.name(), name);
    }
  }

  #[test]
  fn r596_the_mooshroom_takes_the_last_slot_and_is_built_as_a_cow() {
    // Saves index `SAVE_SLOTS`, so the mooshroom goes after the witch and
    // no older slot moves.
    assert_eq!(MobKind::SAVE_SLOTS.len(), 23, "the twenty-three slots");
    assert_eq!(MobKind::ALL.len(), 22, "the twenty-two live kinds");
    assert_eq!(MobKind::SAVE_SLOTS[22], Some(MobKind::Mooshroom));
    assert_eq!(MobKind::ALL[21], MobKind::Mooshroom);
    assert_eq!(MobKind::Mooshroom.name(), "mooshroom");
    let calf = MobKind::Mooshroom.baby_scale();
    assert_eq!(calf, MobKind::Cow.baby_scale());
  }

  #[test]
  fn wither_skeleton_babies_are_drawn_at_half_size() {
    // APPROX: no baby of a hostile kind is drawn in v1 (see baby_scale).
    assert_eq!(MobKind::WitherSkeleton.baby_scale(), 0.5);
  }

  #[test]
  fn spider_removal_keeps_every_other_kind_in_its_old_slot() {
    // The slot of each kind before the Spider was removed (R430 to R445).
    // A save holds these positions, so none of them may move.
    let old: [(MobKind, usize); 16] = [
      (MobKind::Pig, 0),
      (MobKind::Cow, 1),
      (MobKind::Sheep, 2),
      (MobKind::Chicken, 3),
      (MobKind::Zombie, 4),
      (MobKind::Skeleton, 5),
      (MobKind::Creeper, 6),
      (MobKind::Villager, 8),
      (MobKind::Wolf, 9),
      (MobKind::Cat, 10),
      (MobKind::Horse, 11),
      (MobKind::Rabbit, 12),
      (MobKind::Fox, 13),
      (MobKind::Armadillo, 14),
      (MobKind::Llama, 15),
      (MobKind::Camel, 16),
    ];
    for (kind, slot) in old {
      assert_eq!(MobKind::SAVE_SLOTS[slot], Some(kind), "slot {slot}");
    }
    assert_eq!(MobKind::SAVE_SLOTS[7], None, "the Spider slot is retired");
  }

  #[test]
  fn the_live_slots_are_exactly_the_kinds_in_all() {
    let live: Vec<MobKind> =
      MobKind::SAVE_SLOTS.iter().flatten().copied().collect();
    assert_eq!(live, MobKind::ALL.to_vec());
  }

  #[test]
  fn r433_the_horse_family_is_the_horse() {
    for kind in MobKind::ALL {
      let want = matches!(kind, MobKind::Horse);
      assert_eq!(kind.is_horse_family(), want, "{kind:?}");
    }
  }
}
