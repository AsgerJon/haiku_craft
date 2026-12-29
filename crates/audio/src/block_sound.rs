//! The sound group of a block: one of the 131 sound types that the
//! spec defines (architecture R382, spec L6293 to L6295).
//!
//! The spec lists the types once (L6295), with a volume and a pitch
//! multiplier for each. Only metal (pitch 1.5), twisting vines (pitch
//! 0.5), and anvil (volume 0.3) differ from 1.0. The group of a block
//! kind is `BlockSound::of_kind`, in `block_sound_map.rs` (R385).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::step_set::StepSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sound group of a block, from the 131 sound types of L6295.
///
/// The declaration order is the spec's list order, so
/// `BlockSound::ALL[g.index()]` is `g`. Each variant's doc gives its
/// spec name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockSound {
  /// Sound type "empty", which is silent (L6295).
  Empty,
  /// Sound type "wood" (L6295).
  Wood,
  /// Sound type "gravel" (L6295).
  Gravel,
  /// Sound type "grass" (L6295).
  Grass,
  /// Sound type "lily pad" (L6295).
  LilyPad,
  /// Sound type "stone" (L6295).
  Stone,
  /// Sound type "metal" (L6295).
  Metal,
  /// Sound type "glass" (L6295).
  Glass,
  /// Sound type "wool" (L6295).
  Wool,
  /// Sound type "sand" (L6295).
  Sand,
  /// Sound type "snow" (L6295).
  Snow,
  /// Sound type "powder snow" (L6295).
  PowderSnow,
  /// Sound type "ladder" (L6295).
  Ladder,
  /// Sound type "anvil" (L6295).
  Anvil,
  /// Sound type "slime" (L6295).
  Slime,
  /// Sound type "honey" (L6295).
  Honey,
  /// Sound type "wet grass" (L6295).
  WetGrass,
  /// Sound type "coral" (L6295).
  Coral,
  /// Sound type "bamboo" (L6295).
  Bamboo,
  /// Sound type "bamboo sapling" (L6295).
  BambooSapling,
  /// Sound type "scaffolding" (L6295).
  Scaffolding,
  /// Sound type "sweet berry bush" (L6295).
  SweetBerryBush,
  /// Sound type "crop" (L6295).
  Crop,
  /// Sound type "hard crop" (L6295).
  HardCrop,
  /// Sound type "vine" (L6295).
  Vine,
  /// Sound type "nether wart" (L6295).
  NetherWart,
  /// Sound type "lantern" (L6295).
  Lantern,
  /// Sound type "stem" (L6295).
  Stem,
  /// Sound type "nylium" (L6295).
  Nylium,
  /// Sound type "fungus" (L6295).
  Fungus,
  /// Sound type "roots" (L6295).
  Roots,
  /// Sound type "shroomlight" (L6295).
  Shroomlight,
  /// Sound type "weeping vines" (L6295).
  WeepingVines,
  /// Sound type "twisting vines" (L6295).
  TwistingVines,
  /// Sound type "soul sand" (L6295).
  SoulSand,
  /// Sound type "soul soil" (L6295).
  SoulSoil,
  /// Sound type "basalt" (L6295).
  Basalt,
  /// Sound type "wart block" (L6295).
  WartBlock,
  /// Sound type "netherrack" (L6295).
  Netherrack,
  /// Sound type "nether bricks" (L6295).
  NetherBricks,
  /// Sound type "nether sprouts" (L6295).
  NetherSprouts,
  /// Sound type "nether ore" (L6295).
  NetherOre,
  /// Sound type "bone block" (L6295).
  BoneBlock,
  /// Sound type "netherite" (L6295).
  Netherite,
  /// Sound type "ancient debris" (L6295).
  AncientDebris,
  /// Sound type "lodestone" (L6295).
  Lodestone,
  /// Sound type "chain" (L6295).
  Chain,
  /// Sound type "nether gold ore" (L6295).
  NetherGoldOre,
  /// Sound type "gilded blackstone" (L6295).
  GildedBlackstone,
  /// Sound type "candle" (L6295).
  Candle,
  /// Sound type "amethyst" (L6295).
  Amethyst,
  /// Sound type "amethyst cluster" (L6295).
  AmethystCluster,
  /// Sound type "small amethyst buds" (L6295).
  SmallAmethystBud,
  /// Sound type "medium amethyst buds" (L6295).
  MediumAmethystBud,
  /// Sound type "large amethyst buds" (L6295).
  LargeAmethystBud,
  /// Sound type "tuff" (L6295).
  Tuff,
  /// Sound type "tuff bricks" (L6295).
  TuffBricks,
  /// Sound type "polished tuff" (L6295).
  PolishedTuff,
  /// Sound type "calcite" (L6295).
  Calcite,
  /// Sound type "dripstone" (L6295).
  Dripstone,
  /// Sound type "pointed dripstone" (L6295).
  PointedDripstone,
  /// Sound type "copper" (L6295).
  Copper,
  /// Sound type "copper bulb" (L6295).
  CopperBulb,
  /// Sound type "copper grate" (L6295).
  CopperGrate,
  /// Sound type "copper golem statue" (L6295).
  CopperGolemStatue,
  /// Sound type "cave vines" (L6295).
  CaveVines,
  /// Sound type "spore blossom" (L6295).
  SporeBlossom,
  /// Sound type "cactus flower" (L6295).
  CactusFlower,
  /// Sound type "azalea" (L6295).
  Azalea,
  /// Sound type "flowering azalea" (L6295).
  FloweringAzalea,
  /// Sound type "moss carpet" (L6295).
  MossCarpet,
  /// Sound type "pink petals" (L6295).
  PinkPetals,
  /// Sound type "leaf litter" (L6295).
  LeafLitter,
  /// Sound type "moss" (L6295).
  Moss,
  /// Sound type "big dripleaf" (L6295).
  BigDripleaf,
  /// Sound type "small dripleaf" (L6295).
  SmallDripleaf,
  /// Sound type "rooted dirt" (L6295).
  RootedDirt,
  /// Sound type "hanging roots" (L6295).
  HangingRoots,
  /// Sound type "azalea leaves" (L6295).
  AzaleaLeaves,
  /// Sound type "sculk sensor" (L6295).
  SculkSensor,
  /// Sound type "sculk catalyst" (L6295).
  SculkCatalyst,
  /// Sound type "sculk" (L6295).
  Sculk,
  /// Sound type "sculk vein" (L6295).
  SculkVein,
  /// Sound type "sculk shrieker" (L6295).
  SculkShrieker,
  /// Sound type "glow lichen" (L6295).
  GlowLichen,
  /// Sound type "deepslate" (L6295).
  Deepslate,
  /// Sound type "deepslate bricks" (L6295).
  DeepslateBricks,
  /// Sound type "deepslate tiles" (L6295).
  DeepslateTiles,
  /// Sound type "polished deepslate" (L6295).
  PolishedDeepslate,
  /// Sound type "froglight" (L6295).
  Froglight,
  /// Sound type "frogspawn" (L6295).
  Frogspawn,
  /// Sound type "mangrove roots" (L6295).
  MangroveRoots,
  /// Sound type "muddy mangrove roots" (L6295).
  MuddyMangroveRoots,
  /// Sound type "mud" (L6295).
  Mud,
  /// Sound type "mud bricks" (L6295).
  MudBricks,
  /// Sound type "packed mud" (L6295).
  PackedMud,
  /// Sound type "hanging sign" (L6295).
  HangingSign,
  /// Sound type "nether wood hanging sign" (L6295).
  NetherWoodHangingSign,
  /// Sound type "bamboo wood hanging sign" (L6295).
  BambooWoodHangingSign,
  /// Sound type "bamboo wood" (L6295).
  BambooWood,
  /// Sound type "nether wood" (L6295).
  NetherWood,
  /// Sound type "cherry wood" (L6295).
  CherryWood,
  /// Sound type "cherry sapling" (L6295).
  CherrySapling,
  /// Sound type "cherry leaves" (L6295).
  CherryLeaves,
  /// Sound type "cherry wood hanging sign" (L6295).
  CherryWoodHangingSign,
  /// Sound type "chiseled bookshelf" (L6295).
  ChiseledBookshelf,
  /// Sound type "shelf" (L6295).
  Shelf,
  /// Sound type "suspicious sand" (L6295).
  SuspiciousSand,
  /// Sound type "suspicious gravel" (L6295).
  SuspiciousGravel,
  /// Sound type "decorated pot" (L6295).
  DecoratedPot,
  /// Sound type "cracked decorated pot" (L6295).
  CrackedDecoratedPot,
  /// Sound type "trial spawner" (L6295).
  TrialSpawner,
  /// Sound type "sponge" (L6295).
  Sponge,
  /// Sound type "wet sponge" (L6295).
  WetSponge,
  /// Sound type "vault" (L6295).
  Vault,
  /// Sound type "creaking heart" (L6295).
  CreakingHeart,
  /// Sound type "heavy core" (L6295).
  HeavyCore,
  /// Sound type "cobweb" (L6295).
  Cobweb,
  /// Sound type "spawner" (L6295).
  Spawner,
  /// Sound type "resin" (L6295).
  Resin,
  /// Sound type "resin bricks" (L6295).
  ResinBricks,
  /// Sound type "iron" (L6295).
  Iron,
  /// Sound type "dried ghast" (L6295).
  DriedGhast,
  /// Sound type "sulfur" (L6295).
  Sulfur,
  /// Sound type "potent sulfur" (L6295).
  PotentSulfur,
  /// Sound type "sulfur spike" (L6295).
  SulfurSpike,
  /// Sound type "cinnabar" (L6295).
  Cinnabar,
  /// Sound type "shelf mushroom" (L6295).
  ShelfMushroom,
  /// Sound type "poplar leaves" (L6295).
  PoplarLeaves,
  /// Sound type "straw bed" (L6295).
  StrawBed,
  /// Sound type "red shrub" (L6295).
  RedShrub,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockSound {
  /// Number of sound groups, the length of `BlockSound::ALL`.
  ///
  /// The spec counts 131 sound types (L6295).
  pub const COUNT: usize = 131;

  /// Every sound group, in the spec's list order.
  pub const ALL: [BlockSound; BlockSound::COUNT] = [
    BlockSound::Empty,
    BlockSound::Wood,
    BlockSound::Gravel,
    BlockSound::Grass,
    BlockSound::LilyPad,
    BlockSound::Stone,
    BlockSound::Metal,
    BlockSound::Glass,
    BlockSound::Wool,
    BlockSound::Sand,
    BlockSound::Snow,
    BlockSound::PowderSnow,
    BlockSound::Ladder,
    BlockSound::Anvil,
    BlockSound::Slime,
    BlockSound::Honey,
    BlockSound::WetGrass,
    BlockSound::Coral,
    BlockSound::Bamboo,
    BlockSound::BambooSapling,
    BlockSound::Scaffolding,
    BlockSound::SweetBerryBush,
    BlockSound::Crop,
    BlockSound::HardCrop,
    BlockSound::Vine,
    BlockSound::NetherWart,
    BlockSound::Lantern,
    BlockSound::Stem,
    BlockSound::Nylium,
    BlockSound::Fungus,
    BlockSound::Roots,
    BlockSound::Shroomlight,
    BlockSound::WeepingVines,
    BlockSound::TwistingVines,
    BlockSound::SoulSand,
    BlockSound::SoulSoil,
    BlockSound::Basalt,
    BlockSound::WartBlock,
    BlockSound::Netherrack,
    BlockSound::NetherBricks,
    BlockSound::NetherSprouts,
    BlockSound::NetherOre,
    BlockSound::BoneBlock,
    BlockSound::Netherite,
    BlockSound::AncientDebris,
    BlockSound::Lodestone,
    BlockSound::Chain,
    BlockSound::NetherGoldOre,
    BlockSound::GildedBlackstone,
    BlockSound::Candle,
    BlockSound::Amethyst,
    BlockSound::AmethystCluster,
    BlockSound::SmallAmethystBud,
    BlockSound::MediumAmethystBud,
    BlockSound::LargeAmethystBud,
    BlockSound::Tuff,
    BlockSound::TuffBricks,
    BlockSound::PolishedTuff,
    BlockSound::Calcite,
    BlockSound::Dripstone,
    BlockSound::PointedDripstone,
    BlockSound::Copper,
    BlockSound::CopperBulb,
    BlockSound::CopperGrate,
    BlockSound::CopperGolemStatue,
    BlockSound::CaveVines,
    BlockSound::SporeBlossom,
    BlockSound::CactusFlower,
    BlockSound::Azalea,
    BlockSound::FloweringAzalea,
    BlockSound::MossCarpet,
    BlockSound::PinkPetals,
    BlockSound::LeafLitter,
    BlockSound::Moss,
    BlockSound::BigDripleaf,
    BlockSound::SmallDripleaf,
    BlockSound::RootedDirt,
    BlockSound::HangingRoots,
    BlockSound::AzaleaLeaves,
    BlockSound::SculkSensor,
    BlockSound::SculkCatalyst,
    BlockSound::Sculk,
    BlockSound::SculkVein,
    BlockSound::SculkShrieker,
    BlockSound::GlowLichen,
    BlockSound::Deepslate,
    BlockSound::DeepslateBricks,
    BlockSound::DeepslateTiles,
    BlockSound::PolishedDeepslate,
    BlockSound::Froglight,
    BlockSound::Frogspawn,
    BlockSound::MangroveRoots,
    BlockSound::MuddyMangroveRoots,
    BlockSound::Mud,
    BlockSound::MudBricks,
    BlockSound::PackedMud,
    BlockSound::HangingSign,
    BlockSound::NetherWoodHangingSign,
    BlockSound::BambooWoodHangingSign,
    BlockSound::BambooWood,
    BlockSound::NetherWood,
    BlockSound::CherryWood,
    BlockSound::CherrySapling,
    BlockSound::CherryLeaves,
    BlockSound::CherryWoodHangingSign,
    BlockSound::ChiseledBookshelf,
    BlockSound::Shelf,
    BlockSound::SuspiciousSand,
    BlockSound::SuspiciousGravel,
    BlockSound::DecoratedPot,
    BlockSound::CrackedDecoratedPot,
    BlockSound::TrialSpawner,
    BlockSound::Sponge,
    BlockSound::WetSponge,
    BlockSound::Vault,
    BlockSound::CreakingHeart,
    BlockSound::HeavyCore,
    BlockSound::Cobweb,
    BlockSound::Spawner,
    BlockSound::Resin,
    BlockSound::ResinBricks,
    BlockSound::Iron,
    BlockSound::DriedGhast,
    BlockSound::Sulfur,
    BlockSound::PotentSulfur,
    BlockSound::SulfurSpike,
    BlockSound::Cinnabar,
    BlockSound::ShelfMushroom,
    BlockSound::PoplarLeaves,
    BlockSound::StrawBed,
    BlockSound::RedShrub,
  ];

  /// Position of this group in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The footstep set this group plays, or `None` for the silent group.
  ///
  /// APPROX: the spec gives a step rule for every block (L6293 to L6299)
  /// but no step sound per group, so this grouping is ours. Each group
  /// goes to the set whose material it most resembles: stone-like rock
  /// to `Stone`, planks and logs to `Wood`, plants and leaves to `Grass`,
  /// metal and fittings to `Metal`, and so on.
  pub fn step_set(self) -> Option<StepSet> {
    match self {
      BlockSound::Empty => None,
      // Stone-like rock, and the dark stone of the Nether and deep.
      BlockSound::Stone
      | BlockSound::Tuff
      | BlockSound::TuffBricks
      | BlockSound::PolishedTuff
      | BlockSound::Calcite
      | BlockSound::Dripstone
      | BlockSound::PointedDripstone
      | BlockSound::Deepslate
      | BlockSound::DeepslateBricks
      | BlockSound::DeepslateTiles
      | BlockSound::PolishedDeepslate
      | BlockSound::Basalt
      | BlockSound::Netherrack
      | BlockSound::NetherBricks
      | BlockSound::NetherOre
      | BlockSound::NetherGoldOre
      | BlockSound::GildedBlackstone
      | BlockSound::BoneBlock
      | BlockSound::DecoratedPot
      | BlockSound::CrackedDecoratedPot
      | BlockSound::Sculk
      | BlockSound::SculkCatalyst
      | BlockSound::SculkSensor
      | BlockSound::SculkShrieker
      | BlockSound::Coral
      | BlockSound::ResinBricks
      | BlockSound::SulfurSpike
      | BlockSound::Cinnabar => Some(StepSet::Stone),
      // Planks, logs, bamboo, hanging signs, and shelves.
      BlockSound::Wood
      | BlockSound::Ladder
      | BlockSound::Bamboo
      | BlockSound::BambooWood
      | BlockSound::BambooWoodHangingSign
      | BlockSound::NetherWood
      | BlockSound::NetherWoodHangingSign
      | BlockSound::CherryWood
      | BlockSound::CherryWoodHangingSign
      | BlockSound::HangingSign
      | BlockSound::ChiseledBookshelf
      | BlockSound::Shelf
      | BlockSound::Stem
      | BlockSound::Scaffolding
      | BlockSound::CreakingHeart => Some(StepSet::Wood),
      // Plants, leaves, fungi, vines, and what is overgrown.
      BlockSound::Grass
      | BlockSound::LilyPad
      | BlockSound::WetGrass
      | BlockSound::BambooSapling
      | BlockSound::SweetBerryBush
      | BlockSound::Crop
      | BlockSound::HardCrop
      | BlockSound::Vine
      | BlockSound::NetherWart
      | BlockSound::NetherSprouts
      | BlockSound::WeepingVines
      | BlockSound::TwistingVines
      | BlockSound::Nylium
      | BlockSound::Fungus
      | BlockSound::Roots
      | BlockSound::Shroomlight
      | BlockSound::WartBlock
      | BlockSound::CaveVines
      | BlockSound::SporeBlossom
      | BlockSound::CactusFlower
      | BlockSound::Azalea
      | BlockSound::FloweringAzalea
      | BlockSound::AzaleaLeaves
      | BlockSound::PinkPetals
      | BlockSound::LeafLitter
      | BlockSound::Moss
      | BlockSound::MossCarpet
      | BlockSound::BigDripleaf
      | BlockSound::SmallDripleaf
      | BlockSound::HangingRoots
      | BlockSound::MangroveRoots
      | BlockSound::SculkVein
      | BlockSound::GlowLichen
      | BlockSound::CherrySapling
      | BlockSound::CherryLeaves
      | BlockSound::PoplarLeaves
      | BlockSound::ShelfMushroom
      | BlockSound::RedShrub => Some(StepSet::Grass),
      BlockSound::RootedDirt => Some(StepSet::Earth),
      BlockSound::Mud
      | BlockSound::MuddyMangroveRoots
      | BlockSound::MudBricks
      | BlockSound::PackedMud => Some(StepSet::Mud),
      BlockSound::Gravel | BlockSound::SuspiciousGravel => {
        Some(StepSet::Gravel)
      }
      // Loose sand and sand-like powders, including soul sand and soil.
      BlockSound::Sand
      | BlockSound::SuspiciousSand
      | BlockSound::SoulSand
      | BlockSound::SoulSoil
      | BlockSound::Sulfur
      | BlockSound::PotentSulfur => Some(StepSet::Sand),
      BlockSound::Snow | BlockSound::PowderSnow => Some(StepSet::Snow),
      // Metal blocks, copper, chains, and the spawner and vault blocks.
      BlockSound::Metal
      | BlockSound::Anvil
      | BlockSound::Iron
      | BlockSound::Copper
      | BlockSound::CopperBulb
      | BlockSound::CopperGrate
      | BlockSound::CopperGolemStatue
      | BlockSound::Chain
      | BlockSound::Netherite
      | BlockSound::AncientDebris
      | BlockSound::Lodestone
      | BlockSound::Lantern
      | BlockSound::HeavyCore
      | BlockSound::Vault
      | BlockSound::TrialSpawner
      | BlockSound::Spawner => Some(StepSet::Metal),
      // Glass and the amethyst crystals (the chime of L6303 is a gap).
      BlockSound::Glass
      | BlockSound::Amethyst
      | BlockSound::AmethystCluster
      | BlockSound::SmallAmethystBud
      | BlockSound::MediumAmethystBud
      | BlockSound::LargeAmethystBud => Some(StepSet::Glass),
      // Wool, sponge, slime, honey, candles, and other soft blocks.
      BlockSound::Wool
      | BlockSound::Slime
      | BlockSound::Honey
      | BlockSound::Candle
      | BlockSound::Froglight
      | BlockSound::Frogspawn
      | BlockSound::Sponge
      | BlockSound::WetSponge
      | BlockSound::Cobweb
      | BlockSound::StrawBed
      | BlockSound::Resin
      | BlockSound::DriedGhast => Some(StepSet::Soft),
    }
  }

  /// The volume multiplier of this group: 0.3 for anvil, else 1.0.
  ///
  /// The spec gives anvil volume 0.3, and every other type 1.0 (L6295).
  pub fn volume(self) -> f32 {
    match self {
      BlockSound::Anvil => 0.3,
      _ => 1.0,
    }
  }

  /// The pitch multiplier of this group: 1.5 for metal, 0.5 for
  /// twisting vines, else 1.0.
  ///
  /// The spec gives metal pitch 1.5 and twisting vines pitch 0.5, and
  /// every other type 1.0 (L6295).
  pub fn pitch(self) -> f32 {
    match self {
      BlockSound::Metal => 1.5,
      BlockSound::TwistingVines => 0.5,
      _ => 1.0,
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
  fn r382_there_are_131_block_sound_groups() {
    assert_eq!(BlockSound::COUNT, 131);
    assert_eq!(BlockSound::ALL.len(), BlockSound::COUNT);
  }

  #[test]
  fn r382_the_index_follows_the_all_order() {
    for (position, group) in BlockSound::ALL.iter().enumerate() {
      assert_eq!(group.index(), position);
    }
  }

  #[test]
  fn r382_every_group_except_empty_has_a_step_set() {
    for group in BlockSound::ALL {
      let silent = group == BlockSound::Empty;
      assert_eq!(group.step_set().is_none(), silent, "{group:?}");
    }
  }

  #[test]
  fn r382_each_group_maps_to_its_set() {
    let cases = [
      (BlockSound::Stone, StepSet::Stone),
      (BlockSound::Wood, StepSet::Wood),
      (BlockSound::Grass, StepSet::Grass),
      (BlockSound::TwistingVines, StepSet::Grass),
      (BlockSound::Gravel, StepSet::Gravel),
      (BlockSound::Sand, StepSet::Sand),
      (BlockSound::SoulSand, StepSet::Sand),
      (BlockSound::Snow, StepSet::Snow),
      (BlockSound::PowderSnow, StepSet::Snow),
      (BlockSound::Metal, StepSet::Metal),
      (BlockSound::Anvil, StepSet::Metal),
      (BlockSound::Glass, StepSet::Glass),
      (BlockSound::Amethyst, StepSet::Glass),
      (BlockSound::Wool, StepSet::Soft),
      (BlockSound::Honey, StepSet::Soft),
      (BlockSound::RootedDirt, StepSet::Earth),
      (BlockSound::PackedMud, StepSet::Mud),
    ];
    for (group, set) in cases {
      assert_eq!(group.step_set(), Some(set), "{group:?}");
    }
  }

  #[test]
  fn r382_the_empty_group_is_silent() {
    assert_eq!(BlockSound::Empty.step_set(), None);
  }

  #[test]
  fn r382_every_step_set_has_a_group() {
    for set in StepSet::ALL {
      let used = BlockSound::ALL.iter().any(|g| g.step_set() == Some(set));
      assert!(used, "{set:?} has no block group");
    }
  }

  #[test]
  fn r382_the_spec_volume_and_pitch_exceptions() {
    assert_eq!(BlockSound::Anvil.volume(), 0.3);
    assert_eq!(BlockSound::Metal.pitch(), 1.5);
    assert_eq!(BlockSound::TwistingVines.pitch(), 0.5);
    for group in BlockSound::ALL {
      if group != BlockSound::Anvil {
        assert_eq!(group.volume(), 1.0, "{group:?}");
      }
      let exception = group == BlockSound::Metal
        || group == BlockSound::TwistingVines;
      if !exception {
        assert_eq!(group.pitch(), 1.0, "{group:?}");
      }
    }
  }
}
