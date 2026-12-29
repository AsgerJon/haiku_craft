//! LakeKind: the two lava lake kinds of Spec 2.10.5 (R369).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chance per chunk that a surface lava lake starts [L875].
const SURFACE_CHANCE: f64 = 1.0 / 200.0;

/// Chance per chunk that an underground lava lake starts [L875].
const UNDERGROUND_CHANCE: f64 = 1.0 / 9.0;

/// Salt of the surface lake's per-chunk stream (architecture 4.9, R369).
const SURFACE_SALT: u64 = 90_100;

/// Salt of the underground lake's per-chunk stream (R369).
const UNDERGROUND_SALT: u64 = 90_101;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the two lava lake kinds of Spec 2.10.5 (L875).
///
/// The variants are listed in spec order. Both are placed in every
/// overworld biome (Spec 2.6.3, L683), since the spec names no biome that
/// keeps them out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LakeKind {
  /// A lake open to the sky, level with the lowest ground around it, with
  /// higher ground cut away to meet it (R505, R657), and enclosed by Stone
  /// [L875].
  Surface,
  /// A lake sealed in Stone, lying 5 blocks or more under the surface
  /// [L875].
  Underground,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LakeKind {
  /// Every lake kind in the order of Spec 2.10.5.
  pub(crate) const ALL: [LakeKind; 2] =
    [LakeKind::Surface, LakeKind::Underground];

  /// The chance per chunk that this kind makes a lake [L875].
  pub(crate) fn chance(self) -> f64 {
    match self {
      LakeKind::Surface => SURFACE_CHANCE,
      LakeKind::Underground => UNDERGROUND_CHANCE,
    }
  }

  /// The salt of this kind's per-chunk stream (R369).
  pub(crate) fn salt(self) -> u64 {
    match self {
      LakeKind::Surface => SURFACE_SALT,
      LakeKind::Underground => UNDERGROUND_SALT,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::LakeKind;

  #[test]
  fn r369_the_lake_chances_are_the_spec_chances() {
    let surface = 1.0 / LakeKind::Surface.chance();
    let underground = 1.0 / LakeKind::Underground.chance();
    assert!((surface - 200.0).abs() < 1e-9, "surface is 1 in {surface}");
    assert!((underground - 9.0).abs() < 1e-9, "underground is 1 in 9");
  }

  #[test]
  fn r369_each_lake_kind_has_its_own_salt() {
    let [a, b] = LakeKind::ALL;
    assert_ne!(a.salt(), b.salt(), "two lake kinds share a stream");
  }

  #[test]
  fn r369_there_are_two_lake_kinds() {
    assert_eq!(LakeKind::ALL.len(), 2);
  }
}
