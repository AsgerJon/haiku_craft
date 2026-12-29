//! The footstep families: the sound families that the block groups step
//! on, and the sound folders that make each family (architecture R382
//! and R452).
//!
//! The spec gives a step rule for every block (L6293 to L6299) but no
//! step sound for any group, and it names no sound files (L5960). So
//! the families, the folder table, and the clip rules here are APPROX,
//! our own choice. The clips themselves are loaded by `StepPack`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The kind of a walk clip, named `<folder>_walk<N>.ogg` (R452).
pub(crate) const WALK_KIND: &str = "walk";

/// The kind of a run clip, named `<folder>_run<N>.ogg` (R452).
pub(crate) const RUN_KIND: &str = "run";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One family of footstep sounds, shared by the block groups that
/// sound alike.
///
/// APPROX: the families and their grouping are our own; the spec names
/// the block groups (L6295) but no step sound for any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepSet {
  /// Hard rock and stone-like blocks.
  Stone,
  /// Planks, logs, bamboo, shelves, and other wood.
  Wood,
  /// Plants, leaves, fungi, and what is overgrown.
  Grass,
  /// Loose gravel.
  Gravel,
  /// Loose sand, soul sand, and sulfur powder.
  Sand,
  /// Snow and powder snow.
  Snow,
  /// Metal blocks, copper, chains, and the spawner and vault blocks.
  Metal,
  /// Glass and amethyst crystal.
  Glass,
  /// Wool, sponge, slime, honey, and other soft blocks.
  Soft,
  /// Bare earth with roots in it (R664).
  Earth,
  /// Mud, wet or packed (R664).
  Mud,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The clip kinds that make the walk pool of `folder` (R452).
///
/// APPROX: the glass folder has no walk clips, so its hit and hard clips
/// make its walk pool. Every other folder uses its walk clips.
pub(crate) fn walk_kinds(folder: &str) -> &'static [&'static str] {
  match folder {
    "glass" => &["hit", "hard"],
    _ => &[WALK_KIND],
  }
}

impl StepSet {
  /// Number of footstep families, the length of `StepSet::ALL`.
  pub const COUNT: usize = 11;

  /// Every footstep family, in declaration order.
  pub const ALL: [StepSet; StepSet::COUNT] = [
    StepSet::Stone,
    StepSet::Wood,
    StepSet::Grass,
    StepSet::Gravel,
    StepSet::Sand,
    StepSet::Snow,
    StepSet::Metal,
    StepSet::Glass,
    StepSet::Soft,
    StepSet::Earth,
    StepSet::Mud,
  ];

  /// Position of this family in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The one folder of the sound folder whose clips this family plays.
  ///
  /// It is one and not several (R664): the steps of a walk take turns among
  /// the clips, and with those of other materials among them every other
  /// step sounded wrong, as if a second sound went along. Stone had
  /// concrete, marble and floor tiles in it, glass thin ice, and grass bare
  /// earth and mud.
  ///
  /// APPROX: the spec names no sound files, so which folder sounds like
  /// which family is our own table (R452).
  pub fn folder(self) -> &'static str {
    match self {
      StepSet::Stone => "stone",
      StepSet::Wood => "wood",
      StepSet::Grass => "grass",
      StepSet::Gravel => "gravel",
      StepSet::Sand => "sand",
      StepSet::Snow => "snow",
      StepSet::Metal => "metalbar",
      StepSet::Glass => "glass",
      StepSet::Soft => "rug",
      StepSet::Earth => "dirt",
      StepSet::Mud => "mud",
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
  fn r382_there_are_11_step_sets() {
    assert_eq!(StepSet::COUNT, 11);
    assert_eq!(StepSet::ALL.len(), StepSet::COUNT);
  }

  #[test]
  fn r382_the_index_follows_the_all_order() {
    for (position, set) in StepSet::ALL.iter().enumerate() {
      assert_eq!(set.index(), position);
    }
  }

  #[test]
  fn r664_every_family_has_a_folder_of_its_own() {
    let mut folders: Vec<&str> =
      StepSet::ALL.iter().map(|set| set.folder()).collect();
    folders.sort_unstable();
    folders.dedup();
    assert_eq!(folders.len(), StepSet::COUNT, "a folder is in two families");
  }

  #[test]
  fn r452_the_glass_walk_uses_the_hit_and_hard_clips() {
    assert_eq!(walk_kinds("glass"), &["hit", "hard"]);
    assert_eq!(walk_kinds("stone"), &["walk"]);
  }
}
