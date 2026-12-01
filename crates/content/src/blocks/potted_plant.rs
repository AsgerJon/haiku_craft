//! PottedPlant: the plant a flower pot holds (Spec 4.4.14, R377).
//!
//! The spec counts 41 potted variants (L1741, L1754) and 40 in its block
//! tally (L1788), but names none of them. The 38 kinds here are the
//! pottable plants the catalog already has: the ten tree saplings (L1679
//! says saplings are flower-pot capable), Azalea and Flowering Azalea, the
//! fifteen small flowers and the two Eyeblossoms (L1685, L1788), and nine
//! small plants (Fern, Dead Bush, Cactus, two mushrooms, two fungi, and
//! two roots). That the small plants and flowers may be potted is APPROX.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, SmallFlower, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A plant held by a flower pot (Spec 4.4.14 (L1741, L1754); R377).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PottedPlant {
  /// A sapling of one tree wood (L1679, flower-pot capable).
  Sapling(WoodType),
  /// Azalea (L1679; pottable is APPROX).
  Azalea,
  /// Flowering Azalea (L1679; pottable is APPROX).
  FloweringAzalea,
  /// A small flower of one kind (L1788; pottable is APPROX).
  Flower(SmallFlower),
  /// Open Eyeblossom (L1685; pottable is APPROX).
  OpenEyeblossom,
  /// Closed Eyeblossom (L1685; pottable is APPROX).
  ClosedEyeblossom,
  /// Fern (APPROX: no pot rule is named).
  Fern,
  /// Dead Bush (APPROX: no pot rule is named).
  DeadBush,
  /// Cactus (APPROX: no pot rule is named).
  Cactus,
  /// Brown Mushroom (APPROX: no pot rule is named).
  BrownMushroom,
  /// Red Mushroom (APPROX: no pot rule is named).
  RedMushroom,
  /// Crimson Fungus (APPROX: no pot rule is named).
  CrimsonFungus,
  /// Warped Fungus (APPROX: no pot rule is named).
  WarpedFungus,
  /// Crimson Roots (APPROX: no pot rule is named).
  CrimsonRoots,
  /// Warped Roots (APPROX: no pot rule is named).
  WarpedRoots,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PottedPlant {
  /// Every potted plant in order: the saplings, the azaleas, the small
  /// flowers, the eyeblossoms, and the small plants.
  pub fn all() -> Vec<PottedPlant> {
    let mut out: Vec<PottedPlant> = Vec::new();
    out.extend(WoodType::WITH_SAPLING.map(PottedPlant::Sapling));
    out.push(PottedPlant::Azalea);
    out.push(PottedPlant::FloweringAzalea);
    out.extend(SmallFlower::ALL.map(PottedPlant::Flower));
    out.push(PottedPlant::OpenEyeblossom);
    out.push(PottedPlant::ClosedEyeblossom);
    out.push(PottedPlant::Fern);
    out.push(PottedPlant::DeadBush);
    out.push(PottedPlant::Cactus);
    out.push(PottedPlant::BrownMushroom);
    out.push(PottedPlant::RedMushroom);
    out.push(PottedPlant::CrimsonFungus);
    out.push(PottedPlant::WarpedFungus);
    out.push(PottedPlant::CrimsonRoots);
    out.push(PottedPlant::WarpedRoots);
    out
  }

  /// The plant block this potted plant holds.
  pub const fn plant(self) -> BlockKind {
    match self {
      PottedPlant::Sapling(wood) => BlockKind::Sapling(wood),
      PottedPlant::Azalea => BlockKind::Azalea,
      PottedPlant::FloweringAzalea => BlockKind::FloweringAzalea,
      PottedPlant::Flower(flower) => BlockKind::Flower(flower),
      PottedPlant::OpenEyeblossom => BlockKind::OpenEyeblossom,
      PottedPlant::ClosedEyeblossom => BlockKind::ClosedEyeblossom,
      PottedPlant::Fern => BlockKind::Fern,
      PottedPlant::DeadBush => BlockKind::DeadBush,
      PottedPlant::Cactus => BlockKind::Cactus,
      PottedPlant::BrownMushroom => BlockKind::BrownMushroom,
      PottedPlant::RedMushroom => BlockKind::RedMushroom,
      PottedPlant::CrimsonFungus => BlockKind::CrimsonFungus,
      PottedPlant::WarpedFungus => BlockKind::WarpedFungus,
      PottedPlant::CrimsonRoots => BlockKind::CrimsonRoots,
      PottedPlant::WarpedRoots => BlockKind::WarpedRoots,
    }
  }

  /// The potted plant that holds `plant`, or None when it cannot be potted.
  pub fn from_plant(plant: BlockKind) -> Option<PottedPlant> {
    PottedPlant::all().into_iter().find(|p| p.plant() == plant)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::RockKind;
  use std::collections::HashSet;

  #[test]
  fn r377_there_are_38_potted_plants_and_each_is_listed_once() {
    let all = PottedPlant::all();
    assert_eq!(all.len(), 38, "APPROX: the spec's 41 names no plants");
    let unique: HashSet<PottedPlant> = all.iter().copied().collect();
    assert_eq!(unique.len(), 38);
  }

  #[test]
  fn r377_each_potted_plant_maps_back_from_the_plant_it_holds() {
    for p in PottedPlant::all() {
      assert_eq!(PottedPlant::from_plant(p.plant()), Some(p));
    }
  }

  #[test]
  fn r377_a_stone_or_a_log_cannot_go_in_a_pot() {
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(PottedPlant::from_plant(stone), None);
    let log = BlockKind::Log(WoodType::Oak);
    assert_eq!(PottedPlant::from_plant(log), None);
  }

  #[test]
  fn r377_the_saplings_and_the_small_flowers_are_pottable() {
    let oak = BlockKind::Sapling(WoodType::Oak);
    assert_eq!(
      PottedPlant::from_plant(oak),
      Some(PottedPlant::Sapling(WoodType::Oak)),
      "saplings are flower-pot capable (L1679)"
    );
    let rose = BlockKind::Flower(SmallFlower::WitherRose);
    assert_eq!(
      PottedPlant::from_plant(rose),
      Some(PottedPlant::Flower(SmallFlower::WitherRose)),
    );
  }
}
