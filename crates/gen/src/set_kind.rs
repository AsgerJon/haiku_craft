//! SetKind: the structure sets of Spec 3.1.1 and their placement (3.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::exclusion::Exclusion;
use crate::placement::Placement;
use crate::ring_layout::RingLayout;
use crate::spread::Spread;
use crate::structure_set::{StructureSet, IGLOO, IGLOO_SALT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// First salt of the sets that have no salt of the spec (R351, own
/// values). Set `n` in `SetKind::ALL` takes `OWN_SALT_BASE + 100 * n`.
const OWN_SALT_BASE: u64 = 60_000;

/// Gap between the own salts of two sets, which leaves room for the
/// frequency and type streams of each (structure_set.rs, R351).
const OWN_SALT_STEP: u64 = 100;

/// Candidates of Strongholds in all rings (Spec 3.1.2, L995).
const STRONGHOLDS_TOTAL: u32 = 128;

/// Ring distance of Strongholds, in chunks (Spec 3.1.2, L970).
const STRONGHOLDS_DISTANCE: i32 = 32;

/// Spread of Strongholds, the first ring's count (Spec 3.1.2, L970).
const STRONGHOLDS_SPREAD: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The structure sets of the spec table at Spec 3.1.1 (L938 to L960).
///
/// The table has 21 rows. The brief for this unit said 19; the spec's
/// rows are the authority, so all 21 are here. The variants are in the
/// row order of the spec, and `ALL` lists them in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetKind {
  /// Abandoned Camps, 18 camps of weight 1 (Spec 3.1.1, L940).
  AbandonedCamps,
  /// Ancient Cities (Spec 3.1.1, L941).
  AncientCities,
  /// Buried Treasures (Spec 3.1.1, L942).
  BuriedTreasures,
  /// Desert Pyramids (Spec 3.1.1, L943).
  DesertPyramids,
  /// End Cities (Spec 3.1.1, L944).
  EndCities,
  /// Igloos (Spec 3.1.1, L945), placed by `IGLOO` (R192).
  Igloos,
  /// Jungle Temples (Spec 3.1.1, L946).
  JungleTemples,
  /// Mineshafts, Mineshaft and Mesa Mineshaft (Spec 3.1.1, L947).
  Mineshafts,
  /// Nether Complexes, Fortress 2 and Bastion 3 (Spec 3.1.1, L948).
  NetherComplexes,
  /// Nether Fossils (Spec 3.1.1, L949).
  NetherFossils,
  /// Ocean Monuments (Spec 3.1.1, L950).
  OceanMonuments,
  /// Ocean Ruins, Cold 1 and Warm 1 (Spec 3.1.1, L951).
  OceanRuins,
  /// Pillager Outposts (Spec 3.1.1, L952).
  PillagerOutposts,
  /// Ruined Portals, seven variants of weight 1 (Spec 3.1.1, L953).
  RuinedPortals,
  /// Shipwrecks, Shipwreck 1 and Beached 1 (Spec 3.1.1, L954).
  Shipwrecks,
  /// Strongholds, placed on rings (Spec 3.1.1, L955).
  Strongholds,
  /// Swamp Huts (Spec 3.1.1, L956).
  SwampHuts,
  /// Trail Ruins (Spec 3.1.1, L957).
  TrailRuins,
  /// Trial Chambers (Spec 3.1.1, L958).
  TrialChambers,
  /// Villages, five of weight 1 (Spec 3.1.1, L959).
  Villages,
  /// Woodland Mansions (Spec 3.1.1, L960).
  WoodlandMansions,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SetKind {
  /// Every set, in the row order of the spec table (L938 to L960).
  pub(crate) const ALL: [SetKind; 21] = [
    SetKind::AbandonedCamps,
    SetKind::AncientCities,
    SetKind::BuriedTreasures,
    SetKind::DesertPyramids,
    SetKind::EndCities,
    SetKind::Igloos,
    SetKind::JungleTemples,
    SetKind::Mineshafts,
    SetKind::NetherComplexes,
    SetKind::NetherFossils,
    SetKind::OceanMonuments,
    SetKind::OceanRuins,
    SetKind::PillagerOutposts,
    SetKind::RuinedPortals,
    SetKind::Shipwrecks,
    SetKind::Strongholds,
    SetKind::SwampHuts,
    SetKind::TrailRuins,
    SetKind::TrialChambers,
    SetKind::Villages,
    SetKind::WoodlandMansions,
  ];

  /// The seed offset of this set's candidate stream (R351, own values).
  ///
  /// Igloos keep the salt of R192. The other sets take `OWN_SALT_BASE`
  /// plus `OWN_SALT_STEP` times their index in `ALL`, so no two sets
  /// share a stream (the test `r351_salts_are_distinct` checks it).
  pub(crate) const fn salt(self) -> u64 {
    match self {
      SetKind::Igloos => IGLOO_SALT,
      _ => OWN_SALT_BASE + OWN_SALT_STEP * (self as u64),
    }
  }

  /// The placement rule of this set (Spec 3.1.2, L976 to L1000).
  ///
  /// Spacing and separation are in chunks (L980 to L1000). Spread is
  /// uniform unless the table says triangular (L984, L990, L1000).
  pub(crate) fn placement(self) -> Placement {
    let salt = self.salt();
    match self {
      SetKind::AbandonedCamps => {
        Placement::Spread(StructureSet::new(37, 8, salt))
      }
      SetKind::AncientCities => {
        Placement::Spread(StructureSet::new(24, 8, salt))
      }
      SetKind::BuriedTreasures => {
        Placement::Spread(StructureSet::new(1, 0, salt).with_frequency(0.01))
      }
      SetKind::DesertPyramids => {
        Placement::Spread(StructureSet::new(32, 8, salt))
      }
      SetKind::EndCities => Placement::Spread(
        StructureSet::new(20, 11, salt).with_spread(Spread::Triangular),
      ),
      SetKind::Igloos => Placement::Spread(IGLOO),
      SetKind::JungleTemples => {
        Placement::Spread(StructureSet::new(32, 8, salt))
      }
      SetKind::Mineshafts => Placement::Spread(
        StructureSet::new(1, 0, salt).with_frequency(0.004),
      ),
      SetKind::NetherComplexes => {
        Placement::Spread(StructureSet::new(27, 4, salt))
      }
      SetKind::NetherFossils => {
        Placement::Spread(StructureSet::new(2, 1, salt))
      }
      SetKind::OceanMonuments => Placement::Spread(
        StructureSet::new(32, 5, salt).with_spread(Spread::Triangular),
      ),
      SetKind::OceanRuins => {
        Placement::Spread(StructureSet::new(20, 8, salt))
      }
      SetKind::PillagerOutposts => {
        Placement::Spread(StructureSet::new(32, 8, salt).with_frequency(0.2))
      }
      SetKind::RuinedPortals => {
        Placement::Spread(StructureSet::new(40, 15, salt))
      }
      SetKind::Shipwrecks => {
        Placement::Spread(StructureSet::new(24, 4, salt))
      }
      SetKind::Strongholds => Placement::Rings(RingLayout::new(
        STRONGHOLDS_TOTAL,
        STRONGHOLDS_DISTANCE,
        STRONGHOLDS_SPREAD,
      )),
      SetKind::SwampHuts => {
        Placement::Spread(StructureSet::new(32, 8, salt))
      }
      SetKind::TrailRuins => {
        Placement::Spread(StructureSet::new(34, 8, salt))
      }
      SetKind::TrialChambers => {
        Placement::Spread(StructureSet::new(34, 12, salt))
      }
      SetKind::Villages => Placement::Spread(StructureSet::new(34, 8, salt)),
      SetKind::WoodlandMansions => Placement::Spread(
        StructureSet::new(80, 20, salt).with_spread(Spread::Triangular),
      ),
    }
  }

  /// The exclusion zone of this set, if it has one (Spec 3.1.2, L974).
  ///
  /// Pillager Outposts keep ten chunks from Villages (L992).
  pub(crate) fn exclusion(self) -> Option<Exclusion> {
    match self {
      SetKind::PillagerOutposts => {
        Some(Exclusion::new(SetKind::Villages, 10))
      }
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::SetKind;
  use crate::placement::Placement;
  use crate::spread::Spread;
  use crate::structure_set::{StructureSet, IGLOO_SALT};

  /// The rule of a spread set, or a panic when the set is on rings.
  fn spread_of(kind: SetKind) -> StructureSet {
    match kind.placement() {
      Placement::Spread(set) => set,
      Placement::Rings(_) => panic!("{kind:?} is not a spread set"),
    }
  }

  #[test]
  fn r351_there_are_21_sets_as_in_the_spec_table() {
    // The spec table at L938 to L960 has 21 rows; the brief said 19.
    assert_eq!(SetKind::ALL.len(), 21);
  }

  #[test]
  fn r351_salts_are_distinct_and_igloos_keep_theirs() {
    let mut salts: Vec<u64> =
      SetKind::ALL.iter().map(|k| k.salt()).collect();
    assert_eq!(SetKind::Igloos.salt(), IGLOO_SALT);
    salts.sort_unstable();
    salts.dedup();
    assert_eq!(salts.len(), 21, "two sets share a salt");
  }

  #[test]
  fn r351_strongholds_are_rings_of_128() {
    match SetKind::Strongholds.placement() {
      Placement::Rings(layout) => {
        assert_eq!(layout.points(7).len(), 128);
      }
      Placement::Spread(_) => panic!("strongholds are not on rings"),
    }
  }

  #[test]
  fn r351_end_cities_and_woodland_mansions_are_triangular() {
    let end = StructureSet::new(20, 11, SetKind::EndCities.salt());
    let mansions =
      StructureSet::new(80, 20, SetKind::WoodlandMansions.salt());
    assert_eq!(
      spread_of(SetKind::EndCities),
      end.with_spread(Spread::Triangular)
    );
    assert_eq!(
      spread_of(SetKind::WoodlandMansions),
      mansions.with_spread(Spread::Triangular)
    );
  }

  #[test]
  fn r351_pillager_outposts_have_frequency_and_an_exclusion() {
    let set = spread_of(SetKind::PillagerOutposts);
    let rule = SetKind::PillagerOutposts.exclusion();
    assert!(rule.is_some(), "pillagers have no exclusion zone");
    assert!(SetKind::Villages.exclusion().is_none());
    let kept = (0..50)
      .filter(|&i| {
        let at = haiku_core::ChunkPos::new(i, -i);
        set.passes_frequency(7, at)
      })
      .count();
    assert!(kept < 50, "a frequency of 0.2 kept every chunk");
  }

  #[test]
  fn r351_mineshafts_roll_every_chunk() {
    let set = spread_of(SetKind::Mineshafts);
    let c = haiku_core::ChunkPos::new(3, -4);
    assert_eq!(set.candidate_at(7, c), Some(c));
  }

  #[test]
  fn r351_placement_is_deterministic_per_seed_and_region() {
    for kind in SetKind::ALL {
      if let Placement::Spread(set) = kind.placement() {
        for z in -6..6 {
          for x in -6..6 {
            let c = haiku_core::ChunkPos::new(x, z);
            assert_eq!(set.candidate_at(9, c), set.candidate_at(9, c));
          }
        }
      }
    }
  }
}
