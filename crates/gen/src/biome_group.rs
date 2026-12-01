//! BiomeGroup: the biomes a structure type may occupy (Spec 3.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Biome;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A set of biomes, written as a union of lists and an optional rule.
///
/// The spec's rows name families ("any ocean") and single biomes in one
/// cell (L1008 to L1042). A group keeps those parts as lists, so each
/// family is written once and reused by every row that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BiomeGroup {
  /// The lists whose biomes belong to the group (Spec 3.1.3).
  parts: &'static [&'static [Biome]],
  /// Whether every Overworld biome (any biome that is not Nether)
  /// belongs to the group, as the Stronghold row says (L1033).
  overworld: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BiomeGroup {
  /// The group made of the union of `parts`.
  pub(crate) const fn new(parts: &'static [&'static [Biome]]) -> BiomeGroup {
    BiomeGroup {
      parts,
      overworld: false,
    }
  }

  /// The group of every Overworld biome (Spec 3.1.3, L1033).
  pub(crate) const fn overworld() -> BiomeGroup {
    BiomeGroup {
      parts: &[],
      overworld: true,
    }
  }

  /// Whether `biome` belongs to the group.
  pub(crate) fn contains(&self, biome: Biome) -> bool {
    let overworld = self.overworld && !biome.is_nether();
    overworld || self.parts.iter().any(|part| part.contains(&biome))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::BiomeGroup;
  use haiku_content::Biome;

  /// One list of two biomes, as a group part.
  const PAIR: &[Biome] = &[Biome::Beach, Biome::SnowyBeach];

  /// A group of the pair and of Desert.
  const GROUP: BiomeGroup = BiomeGroup::new(&[PAIR, &[Biome::Desert]]);

  #[test]
  fn r351_a_group_holds_its_members_only() {
    assert!(GROUP.contains(Biome::Beach));
    assert!(GROUP.contains(Biome::SnowyBeach));
    assert!(GROUP.contains(Biome::Desert));
    assert!(!GROUP.contains(Biome::Plains));
    assert!(!GROUP.contains(Biome::Ocean));
  }

  #[test]
  fn r351_overworld_group_holds_all_but_nether() {
    let all = BiomeGroup::overworld();
    assert!(all.contains(Biome::Plains));
    assert!(all.contains(Biome::DeepOcean));
    assert!(!all.contains(Biome::NetherWastes));
    assert!(!all.contains(Biome::BasaltDeltas));
  }
}
