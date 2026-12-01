//! The sound events of the bank, one per spec subtitle that names a
//! sound this bank can make (Spec 13.7.3 and the rules that cite it).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every sound event the bank can generate.
///
/// The declaration order is the bank order: `Sound::ALL[s.index()]` is
/// `s`. Each variant's doc names the spec lines it stands for; the
/// recipe and its APPROX values are in `recipe_table.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
  /// A creature or player is hurt (L6271, L6272).
  Hurt,
  /// A creature or player dies (L6271).
  Death,
  /// A long fall ends on the ground (L6271).
  BigFall,
  /// A short fall ends on the ground (L6271).
  SmallFall,
  /// An entity enters water (L6271, L6304).
  Splash,
  /// An explosion (L6271).
  Explode,
  /// Fire is put out, for example by a punch or by water (L6271, L2064).
  ExtinguishFire,
  /// Food is eaten, repeated while eating (L6271, L2640).
  Eat,
  /// The burp at the end of eating (L6272, L2640).
  Burp,
  /// An item is picked up (L6272).
  ItemPickup,
  /// An item breaks (L6272).
  ItemBreak,
  /// An experience orb is picked up (L6272).
  ExperiencePickup,
  /// The player's level reaches a multiple of 5 (L4076 to L4078, L6272).
  LevelUp,
  /// The player is teleported (L6272).
  Teleport,
  /// A weak attack, a swing under 90 percent strength (L4708, L6272).
  AttackWeak,
  /// A strong attack (L4708, L6272).
  AttackStrong,
  /// A critical hit (L4706, L4708, L6272).
  AttackCritical,
  /// The sweep that strikes the creatures beside the target (L4713).
  AttackSweep,
  /// The knockback of a connected attack (L6272).
  AttackKnockback,
  /// An attack that fails to damage its target (L4709).
  AttackNoDamage,
  /// A block is placed (L6281, L6295).
  BlockPlace,
  /// A block is broken (L6281, L6295).
  BlockBreak,
  /// A creature or player walks on a block (L6293 to L6299).
  BlockStep,
  /// A block is hit while mined (L6281, L6295).
  BlockHit,
  /// A block sound of a fall onto a block (L6281, L6295).
  BlockFall,
  /// A chest is opened (L6276).
  ChestOpen,
  /// A chest is closed (L6276).
  ChestClose,
  /// A door is toggled by hand (L1655, L6276).
  Door,
  /// A button, a lever, a pressure plate, or an empty dispenser clicks
  /// (L6277, L2275).
  Click,
  /// A piston extends or retracts (L2259, L6277).
  PistonMove,
  /// An anvil lands after a fall (L1999, L6279).
  AnvilLand,
  /// A block conversion fizzes, for example lava turning into basalt
  /// (L1901).
  Fizz,
  /// A shield breaks (L2548).
  ShieldBreak,
  /// An air bubble pops (L5576, L6278).
  BubblePop,
  /// A player goes through a portal (L6279).
  PortalTravel,
  /// Thunder follows a lightning bolt (L6350).
  Thunder,
  /// The impact of a lightning bolt (L6350).
  LightningImpact,
  /// The spooky mood sound of a dark place underground (L91, L6341).
  CaveMood,
  // Footstep variants, one block (R382). Each set of them is a
  // `StepSet`, and the grouping of blocks into sets is APPROX.
  /// Footstep on stone, variant 1 (L6293, L6299).
  StepStone1,
  /// Footstep on stone, variant 2 (L6293, L6299).
  StepStone2,
  /// Footstep on stone, variant 3 (L6293, L6299).
  StepStone3,
  /// Footstep on wood, variant 1 (L6293, L6299).
  StepWood1,
  /// Footstep on wood, variant 2 (L6293, L6299).
  StepWood2,
  /// Footstep on wood, variant 3 (L6293, L6299).
  StepWood3,
  /// Footstep on grass and plants, variant 1 (L6293, L6299).
  StepGrass1,
  /// Footstep on grass and plants, variant 2 (L6293, L6299).
  StepGrass2,
  /// Footstep on grass and plants, variant 3 (L6293, L6299).
  StepGrass3,
  /// Footstep on gravel, variant 1 (L6293, L6299).
  StepGravel1,
  /// Footstep on gravel, variant 2 (L6293, L6299).
  StepGravel2,
  /// Footstep on gravel, variant 3 (L6293, L6299).
  StepGravel3,
  /// Footstep on sand, variant 1 (L6293, L6299).
  StepSand1,
  /// Footstep on sand, variant 2 (L6293, L6299).
  StepSand2,
  /// Footstep on sand, variant 3 (L6293, L6299).
  StepSand3,
  /// Footstep on snow, variant 1 (L6293, L6299).
  StepSnow1,
  /// Footstep on snow, variant 2 (L6293, L6299).
  StepSnow2,
  /// Footstep on snow, variant 3 (L6293, L6299).
  StepSnow3,
  /// Footstep on metal, variant 1 (L6293, L6299).
  StepMetal1,
  /// Footstep on metal, variant 2 (L6293, L6299).
  StepMetal2,
  /// Footstep on metal, variant 3 (L6293, L6299).
  StepMetal3,
  /// Footstep on glass and crystal, variant 1 (L6293, L6299).
  StepGlass1,
  /// Footstep on glass and crystal, variant 2 (L6293, L6299).
  StepGlass2,
  /// Footstep on glass and crystal, variant 3 (L6293, L6299).
  StepGlass3,
  /// Footstep on soft blocks, variant 1 (L6293, L6299).
  StepSoft1,
  /// Footstep on soft blocks, variant 2 (L6293, L6299).
  StepSoft2,
  /// Footstep on soft blocks, variant 3 (L6293, L6299).
  StepSoft3,
  /// The rain bed, looped while it rains under open sky (L6350, L6251).
  /// APPROX: the spec names a looping rain sound but gives no sound.
  RainLoop,
  /// The desert wind bed, looped on open desert sand (L6344, L6280).
  /// APPROX: the spec names the wind as block-triggered, not as a loop.
  WindLoop,
  /// The cave bed under the mood sound, looped in enclosed dark places
  /// (L6256, L6291, L6341). APPROX: the spec names no cave loop.
  CaveDrone,
  // R383: the mob voices, three per kind in `MobKind::ALL` order (pig,
  // cow, sheep, chicken, zombie, skeleton, creeper, spider). Each is
  // the ambient, hurt, or death sound of L6269 for that creature.
  /// A pig makes its ambient sound (L6269, L6270, R383).
  PigAmbient,
  /// A pig is hurt (L6269, L6270, R383).
  PigHurt,
  /// A pig dies (L6269, L6270, R383).
  PigDeath,
  /// A cow makes its ambient sound (L6269, L6270, R383).
  CowAmbient,
  /// A cow is hurt (L6269, L6270, R383).
  CowHurt,
  /// A cow dies (L6269, L6270, R383).
  CowDeath,
  /// A sheep makes its ambient sound (L6269, L6270, R383).
  SheepAmbient,
  /// A sheep is hurt (L6269, L6270, R383).
  SheepHurt,
  /// A sheep dies (L6269, L6270, R383).
  SheepDeath,
  /// A chicken makes its ambient sound (L6269, L6270, R383).
  ChickenAmbient,
  /// A chicken is hurt (L6269, L6270, R383).
  ChickenHurt,
  /// A chicken dies (L6269, L6270, R383).
  ChickenDeath,
  /// A zombie makes its ambient sound (L6269, L6271, R383).
  ZombieAmbient,
  /// A zombie is hurt (L6269, L6271, R383).
  ZombieHurt,
  /// A zombie dies (L6269, L6271, R383).
  ZombieDeath,
  /// A skeleton makes its ambient sound (L6269, L6271, R383).
  SkeletonAmbient,
  /// A skeleton is hurt (L6269, L6271, R383).
  SkeletonHurt,
  /// A skeleton dies (L6269, L6271, R383).
  SkeletonDeath,
  /// A creeper makes its ambient sound (L6269, L6271, R383).
  CreeperAmbient,
  /// A creeper is hurt (L6269, L6271, R383).
  CreeperHurt,
  /// A creeper dies (L6269, L6271, R383).
  CreeperDeath,
  /// A spider makes its ambient sound (L6269, L6271, R383).
  SpiderAmbient,
  /// A spider is hurt (L6269, L6271, R383).
  SpiderHurt,
  /// A spider dies (L6269, L6271, R383).
  SpiderDeath,
  /// A villager makes its ambient sound (L6269, R383). APPROX.
  VillagerAmbient,
  /// A villager is hurt (L6269, R383). APPROX.
  VillagerHurt,
  /// A villager dies (L6269, R383). APPROX.
  VillagerDeath,
  /// A wolf makes its ambient sound (L6269, R383). APPROX.
  WolfAmbient,
  /// A wolf is hurt (L6269, R383). APPROX.
  WolfHurt,
  /// A wolf dies (L6269, R383). APPROX.
  WolfDeath,
  /// A cat makes its ambient sound (L6269, R383). APPROX.
  CatAmbient,
  /// A cat is hurt (L6269, R383). APPROX.
  CatHurt,
  /// A cat dies (L6269, R383). APPROX.
  CatDeath,
  /// A horse makes its ambient sound (L6269, R383). APPROX.
  HorseAmbient,
  /// A horse is hurt (L6269, R383). APPROX.
  HorseHurt,
  /// A horse dies (L6269, R383). APPROX.
  HorseDeath,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sound {
  /// Number of sound events, the length of `Sound::ALL`: 38 one-shots
  /// (R378), 27 footsteps (R382), 3 loops (R384), and 36 mob voices
  /// (R383).
  pub const COUNT: usize = 104;

  /// Every sound event, in bank order.
  pub const ALL: [Sound; Sound::COUNT] = [
    Sound::Hurt,
    Sound::Death,
    Sound::BigFall,
    Sound::SmallFall,
    Sound::Splash,
    Sound::Explode,
    Sound::ExtinguishFire,
    Sound::Eat,
    Sound::Burp,
    Sound::ItemPickup,
    Sound::ItemBreak,
    Sound::ExperiencePickup,
    Sound::LevelUp,
    Sound::Teleport,
    Sound::AttackWeak,
    Sound::AttackStrong,
    Sound::AttackCritical,
    Sound::AttackSweep,
    Sound::AttackKnockback,
    Sound::AttackNoDamage,
    Sound::BlockPlace,
    Sound::BlockBreak,
    Sound::BlockStep,
    Sound::BlockHit,
    Sound::BlockFall,
    Sound::ChestOpen,
    Sound::ChestClose,
    Sound::Door,
    Sound::Click,
    Sound::PistonMove,
    Sound::AnvilLand,
    Sound::Fizz,
    Sound::ShieldBreak,
    Sound::BubblePop,
    Sound::PortalTravel,
    Sound::Thunder,
    Sound::LightningImpact,
    Sound::CaveMood,
    Sound::StepStone1,
    Sound::StepStone2,
    Sound::StepStone3,
    Sound::StepWood1,
    Sound::StepWood2,
    Sound::StepWood3,
    Sound::StepGrass1,
    Sound::StepGrass2,
    Sound::StepGrass3,
    Sound::StepGravel1,
    Sound::StepGravel2,
    Sound::StepGravel3,
    Sound::StepSand1,
    Sound::StepSand2,
    Sound::StepSand3,
    Sound::StepSnow1,
    Sound::StepSnow2,
    Sound::StepSnow3,
    Sound::StepMetal1,
    Sound::StepMetal2,
    Sound::StepMetal3,
    Sound::StepGlass1,
    Sound::StepGlass2,
    Sound::StepGlass3,
    Sound::StepSoft1,
    Sound::StepSoft2,
    Sound::StepSoft3,
    Sound::RainLoop,
    Sound::WindLoop,
    Sound::CaveDrone,
    Sound::PigAmbient,
    Sound::PigHurt,
    Sound::PigDeath,
    Sound::CowAmbient,
    Sound::CowHurt,
    Sound::CowDeath,
    Sound::SheepAmbient,
    Sound::SheepHurt,
    Sound::SheepDeath,
    Sound::ChickenAmbient,
    Sound::ChickenHurt,
    Sound::ChickenDeath,
    Sound::ZombieAmbient,
    Sound::ZombieHurt,
    Sound::ZombieDeath,
    Sound::SkeletonAmbient,
    Sound::SkeletonHurt,
    Sound::SkeletonDeath,
    Sound::CreeperAmbient,
    Sound::CreeperHurt,
    Sound::CreeperDeath,
    Sound::SpiderAmbient,
    Sound::SpiderHurt,
    Sound::SpiderDeath,
    Sound::VillagerAmbient,
    Sound::VillagerHurt,
    Sound::VillagerDeath,
    Sound::WolfAmbient,
    Sound::WolfHurt,
    Sound::WolfDeath,
    Sound::CatAmbient,
    Sound::CatHurt,
    Sound::CatDeath,
    Sound::HorseAmbient,
    Sound::HorseHurt,
    Sound::HorseDeath,
  ];

  /// Position of this event in `ALL` and in a `SoundBank`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// Whether the sound is a seamless loop rather than a one-shot (R384).
  ///
  /// A loop starts and ends mid-wave by design, so the one-shot rules of
  /// R378 (a silent first and last sample) do not apply to it.
  pub fn is_loop(self) -> bool {
    matches!(self, Sound::RainLoop | Sound::WindLoop | Sound::CaveDrone)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r384_there_are_104_sounds() {
    // 38 one-shots (R378), 27 footsteps (R382), 3 loops (R384), and
    // 36 mob voices (R383).
    assert_eq!(Sound::COUNT, 104);
    assert_eq!(Sound::ALL.len(), Sound::COUNT);
  }

  #[test]
  fn r383_the_mob_voices_are_the_last_36_sounds() {
    assert_eq!(Sound::COUNT - 36, 68);
    assert_eq!(Sound::ALL[68], Sound::PigAmbient);
    assert_eq!(Sound::ALL[91], Sound::SpiderDeath);
    assert_eq!(Sound::ALL[103], Sound::HorseDeath);
  }

  #[test]
  fn r384_the_loops_follow_the_footsteps() {
    let loops: Vec<Sound> =
      Sound::ALL.into_iter().filter(|s| s.is_loop()).collect();
    assert_eq!(loops, [Sound::RainLoop, Sound::WindLoop, Sound::CaveDrone]);
    assert_eq!(Sound::ALL[38 + 27], Sound::RainLoop);
  }

  #[test]
  fn r378_the_index_follows_the_all_order() {
    for (position, sound) in Sound::ALL.iter().enumerate() {
      assert_eq!(sound.index(), position);
    }
  }

  #[test]
  fn r378_every_sound_is_listed_once() {
    for (i, a) in Sound::ALL.iter().enumerate() {
      for b in &Sound::ALL[i + 1..] {
        assert_ne!(a, b);
      }
    }
  }
}
