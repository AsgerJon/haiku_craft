//! The sound group of each block kind: the map from `BlockKind` to
//! `BlockSound` that the footsteps of a walk use (architecture R385).
//!
//! The spec gives each block a sound type (L6295) but names no type for
//! any block kind, so every entry here is ours (APPROX). A kind goes to
//! the group of the material it is made of. Water, lava, fire, and the
//! portal are not solid and go to the silent group, since no one walks
//! on them. The match names every kind with no wildcard over the kind
//! itself, so a new kind is a compile error until it has a group.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, LeafType, MineralKind, RockKind, WoodType};

use crate::block_sound::BlockSound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockSound {
  /// The sound group of a block kind (R385, APPROX).
  ///
  /// The spec gives no group for any kind (L6295), so each one is ours,
  /// chosen for its material. A kind with a parameter (rock, wood, ore,
  /// and so on) follows the parameter through the helpers below.
  pub fn of_kind(kind: BlockKind) -> BlockSound {
    match kind {
      // R372 to R392 kinds: each takes the group of its material (APPROX).
      BlockKind::EndPortal => BlockSound::Empty,
      // R528 stronghold kinds: each takes the group of the material it
      // looks like (APPROX).
      BlockKind::WardedStoneBricks
      | BlockKind::WardedMossyStoneBricks
      | BlockKind::WardedCrackedStoneBricks
      | BlockKind::WardedStoneBrickStairs
      | BlockKind::WardedObsidian
      | BlockKind::Pedestal
      | BlockKind::KeystonePedestal => BlockSound::Stone,
      // R531: the Warded Lamp is glass-like (APPROX).
      BlockKind::WardedLamp => BlockSound::Glass,
      BlockKind::WardedDeepslateBricks
      | BlockKind::WardedCrackedDeepslateBricks
      | BlockKind::WardedDeepslateBrickStairs => BlockSound::DeepslateBricks,
      BlockKind::WardedGrate => BlockSound::CopperGrate,
      BlockKind::Ward => BlockSound::Glass,
      BlockKind::Brazier => BlockSound::Metal,
      BlockKind::ProvisionChest => BlockSound::Wood,
      // R600: the blocks of the great End ship, each by what it looks like
      // (APPROX): two lines of dark lamps lie in the floors that one walks
      // on, and they ring as the amethyst that they show.
      BlockKind::ShipLamp => BlockSound::Amethyst,
      BlockKind::WingLoom => BlockSound::Wood,
      BlockKind::WingMount => BlockSound::Metal,
      BlockKind::Helm => BlockSound::CherryWood,
      BlockKind::WingGate => BlockSound::Metal,
      // R695: one block for five gates of wood, bronze and stone. All of
      // them have iron or metal in them (APPROX).
      BlockKind::TallyGate => BlockSound::Metal,
      BlockKind::WoodDoor(_)
      | BlockKind::WoodTrapdoor(_)
      | BlockKind::WoodSign(_)
      | BlockKind::WoodWallSign(_)
      | BlockKind::WoodHangingSign(_)
      | BlockKind::WoodWallHangingSign(_) => BlockSound::Wood,
      BlockKind::IronDoor | BlockKind::IronTrapdoor => BlockSound::Metal,
      BlockKind::Banner(_) | BlockKind::WallBanner(_) => BlockSound::Wool,
      BlockKind::CoralPlant(_)
      | BlockKind::DeadCoralPlant(_)
      | BlockKind::CoralFan(_)
      | BlockKind::DeadCoralFan(_)
      | BlockKind::CoralWallFan(_)
      | BlockKind::DeadCoralWallFan(_) => BlockSound::Coral,
      BlockKind::Potted(_) => BlockSound::Stone,
      BlockKind::Air
      | BlockKind::Water
      | BlockKind::Lava
      | BlockKind::Fire
      | BlockKind::NetherPortal => BlockSound::Empty,
      BlockKind::Bedrock | BlockKind::EndPortalFrame => BlockSound::Stone,
      BlockKind::Rock(kind) => rock_group(kind),
      BlockKind::MagmaBlock => BlockSound::Netherrack,
      BlockKind::Obsidian | BlockKind::CryingObsidian => BlockSound::Stone,
      BlockKind::ResinBlock => BlockSound::Resin,
      BlockKind::PointedDripstone => BlockSound::PointedDripstone,
      BlockKind::SulfurSpike => BlockSound::SulfurSpike,
      BlockKind::PotentSulfur => BlockSound::PotentSulfur,
      BlockKind::DeadTubeCoralBlock
      | BlockKind::DeadBrainCoralBlock
      | BlockKind::DeadBubbleCoralBlock
      | BlockKind::DeadFireCoralBlock
      | BlockKind::DeadHornCoralBlock => BlockSound::Coral,
      BlockKind::CrimsonNylium | BlockKind::WarpedNylium => {
        BlockSound::Nylium
      }
      BlockKind::RockStairs(kind)
      | BlockKind::RockSlab(kind)
      | BlockKind::RockWall(kind) => rock_group(kind),
      BlockKind::PetrifiedOakSlab => BlockSound::Wood,
      BlockKind::GrassBlock
      | BlockKind::Mycelium
      | BlockKind::Podzol
      | BlockKind::DirtPath => BlockSound::Grass,
      BlockKind::Dirt
      | BlockKind::CoarseDirt
      | BlockKind::Farmland
      | BlockKind::Clay => BlockSound::Gravel,
      BlockKind::Mud => BlockSound::Mud,
      BlockKind::PackedMud => BlockSound::PackedMud,
      BlockKind::MuddyMangroveRoots => BlockSound::MuddyMangroveRoots,
      BlockKind::Sand | BlockKind::RedSand => BlockSound::Sand,
      BlockKind::Gravel => BlockSound::Gravel,
      BlockKind::SuspiciousSand => BlockSound::SuspiciousSand,
      BlockKind::SuspiciousGravel => BlockSound::SuspiciousGravel,
      BlockKind::SoulSand => BlockSound::SoulSand,
      BlockKind::SnowLayer | BlockKind::SnowBlock => BlockSound::Snow,
      BlockKind::PowderSnow => BlockSound::PowderSnow,
      BlockKind::Ice
      | BlockKind::PackedIce
      | BlockKind::BlueIce
      | BlockKind::FrostedIce => BlockSound::Glass,
      BlockKind::HoneyBlock => BlockSound::Honey,
      BlockKind::SlimeBlock => BlockSound::Slime,
      BlockKind::Ore(_) => BlockSound::Stone,
      BlockKind::DeepslateOre(_) => BlockSound::Deepslate,
      BlockKind::MineralBlock(kind) => mineral_group(kind),
      BlockKind::NetherGoldOre => BlockSound::NetherGoldOre,
      BlockKind::NetherQuartzOre => BlockSound::NetherOre,
      BlockKind::AncientDebris => BlockSound::AncientDebris,
      BlockKind::Log(wood)
      | BlockKind::Wood(wood)
      | BlockKind::StrippedLog(wood)
      | BlockKind::StrippedWood(wood)
      | BlockKind::Planks(wood)
      | BlockKind::WoodStairs(wood)
      | BlockKind::WoodSlab(wood)
      | BlockKind::Fence(wood)
      | BlockKind::FenceGate(wood)
      | BlockKind::WoodButton(wood)
      | BlockKind::WoodPressurePlate(wood) => wood_group(wood),
      BlockKind::BambooMosaic
      | BlockKind::BambooMosaicStairs
      | BlockKind::BambooMosaicSlab => BlockSound::BambooWood,
      BlockKind::MangroveRoots => BlockSound::MangroveRoots,
      BlockKind::Leaves(leaf) => leaves_group(leaf),
      BlockKind::Sapling(WoodType::Cherry) => BlockSound::CherrySapling,
      BlockKind::Sapling(_) => BlockSound::Grass,
      BlockKind::ShortGrass
      | BlockKind::Fern
      | BlockKind::TallGrass
      | BlockKind::LargeFern
      | BlockKind::DeadBush
      | BlockKind::Bush
      | BlockKind::FireflyBush
      | BlockKind::ShortDryGrass
      | BlockKind::TallDryGrass
      | BlockKind::Wildflowers => BlockSound::Grass,
      BlockKind::LeafLitter => BlockSound::LeafLitter,
      BlockKind::Flower(_) | BlockKind::TallFlower(_) => BlockSound::Grass,
      BlockKind::Cactus => BlockSound::Wool,
      BlockKind::CactusFlower => BlockSound::CactusFlower,
      BlockKind::SweetBerryBush => BlockSound::SweetBerryBush,
      BlockKind::Vine => BlockSound::Vine,
      BlockKind::CaveVines | BlockKind::CaveVinesPlant => {
        BlockSound::CaveVines
      }
      BlockKind::WeepingVines | BlockKind::WeepingVinesPlant => {
        BlockSound::WeepingVines
      }
      BlockKind::TwistingVines | BlockKind::TwistingVinesPlant => {
        BlockSound::TwistingVines
      }
      BlockKind::LilyPad => BlockSound::LilyPad,
      BlockKind::SeaPickle => BlockSound::Coral,
      BlockKind::TurtleEgg => BlockSound::Stone,
      BlockKind::Frogspawn => BlockSound::Frogspawn,
      BlockKind::Seagrass
      | BlockKind::TallSeagrass
      | BlockKind::Kelp
      | BlockKind::KelpPlant => BlockSound::WetGrass,
      BlockKind::Cocoa => BlockSound::Wood,
      BlockKind::SugarCane => BlockSound::Grass,
      BlockKind::BrownMushroom | BlockKind::RedMushroom => {
        BlockSound::Fungus
      }
      BlockKind::BrownMushroomBlock | BlockKind::RedMushroomBlock => {
        BlockSound::Wood
      }
      BlockKind::MushroomStem => BlockSound::Stem,
      BlockKind::SmallDripleaf => BlockSound::SmallDripleaf,
      BlockKind::BigDripleaf | BlockKind::BigDripleafStem => {
        BlockSound::BigDripleaf
      }
      BlockKind::ChorusPlant | BlockKind::ChorusFlower => BlockSound::Wood,
      BlockKind::Crop(_) => BlockSound::Crop,
      BlockKind::PumpkinStem | BlockKind::MelonStem => BlockSound::Stem,
      BlockKind::Pumpkin
      | BlockKind::CarvedPumpkin
      | BlockKind::JackOLantern
      | BlockKind::Melon => BlockSound::Wood,
      BlockKind::Glass
      | BlockKind::GlassPane
      | BlockKind::StainedGlass(_)
      | BlockKind::StainedGlassPane(_)
      | BlockKind::TintedGlass => BlockSound::Glass,
      BlockKind::Wool(_)
      | BlockKind::WoolSlab(_)
      | BlockKind::WoolStairs(_)
      | BlockKind::Carpet(_)
      | BlockKind::Bed(_) => BlockSound::Wool,
      BlockKind::Terracotta
      | BlockKind::DyedTerracotta(_)
      | BlockKind::GlazedTerracotta(_) => BlockSound::Stone,
      BlockKind::Concrete(_)
      | BlockKind::ConcreteSlab(_)
      | BlockKind::ConcreteStairs(_) => BlockSound::Stone,
      BlockKind::ConcretePowder(_) => BlockSound::Sand,
      BlockKind::Candle
      | BlockKind::DyedCandle(_)
      | BlockKind::CandleCake
      | BlockKind::DyedCandleCake(_) => BlockSound::Candle,
      BlockKind::IronBars => BlockSound::Metal,
      BlockKind::IronChain => BlockSound::Chain,
      BlockKind::CopperBlock(_)
      | BlockKind::CutCopper(_)
      | BlockKind::CutCopperStairs(_)
      | BlockKind::CutCopperSlab(_)
      | BlockKind::ChiseledCopper(_)
      | BlockKind::LightningRod(_)
      | BlockKind::CopperChest(_)
      // R420, APPROX: the copper doors and trapdoors take the copper group,
      // as the other copper blocks do (the spec names no group, L6295). R423
      // gives the waxed forms the same group (APPROX).
      | BlockKind::CopperDoor(_)
      | BlockKind::WaxedCopperDoor(_)
      | BlockKind::CopperTrapdoor(_)
      | BlockKind::WaxedCopperTrapdoor(_) => BlockSound::Copper,
      BlockKind::CopperGrate(_) | BlockKind::CopperBars(_) => {
        BlockSound::CopperGrate
      }
      BlockKind::CopperChain(_) => BlockSound::Chain,
      BlockKind::CopperBulb(_) => BlockSound::CopperBulb,
      BlockKind::CopperLantern(_) => BlockSound::Lantern,
      BlockKind::Anvil
      | BlockKind::ChippedAnvil
      | BlockKind::DamagedAnvil => BlockSound::Anvil,
      BlockKind::Bell => BlockSound::Metal,
      BlockKind::Torch
      | BlockKind::WallTorch
      | BlockKind::SoulTorch
      | BlockKind::SoulWallTorch
      | BlockKind::CopperTorch
      | BlockKind::CopperWallTorch
      | BlockKind::RedstoneTorch
      | BlockKind::RedstoneWallTorch => BlockSound::Wood,
      BlockKind::Lantern | BlockKind::SoulLantern => BlockSound::Lantern,
      BlockKind::Glowstone
      | BlockKind::SeaLantern
      | BlockKind::RedstoneLamp => BlockSound::Glass,
      BlockKind::OchreFroglight
      | BlockKind::VerdantFroglight
      | BlockKind::PearlescentFroglight => BlockSound::Froglight,
      BlockKind::Chest | BlockKind::TrappedChest | BlockKind::Barrel => {
        BlockSound::Wood
      }
      BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_) => {
        BlockSound::Stone
      }
      BlockKind::Dispenser | BlockKind::Dropper | BlockKind::Crafter => {
        BlockSound::Stone
      }
      BlockKind::Hopper => BlockSound::Metal,
      BlockKind::CraftingTable => BlockSound::Wood,
      BlockKind::Furnace
      | BlockKind::BlastFurnace
      | BlockKind::Smoker
      | BlockKind::Stonecutter => BlockSound::Stone,
      BlockKind::Composter => BlockSound::Wood,
      BlockKind::TrialSpawner => BlockSound::TrialSpawner,
      BlockKind::Vault => BlockSound::Vault,
      BlockKind::BeeNest | BlockKind::Beehive => BlockSound::Wood,
      BlockKind::NoteBlock | BlockKind::Jukebox => BlockSound::Wood,
      BlockKind::SmithingTable
      | BlockKind::FletchingTable
      | BlockKind::CartographyTable
      | BlockKind::Loom => BlockSound::Wood,
      BlockKind::Grindstone
      | BlockKind::RespawnAnchor
      | BlockKind::EnchantingTable => BlockSound::Stone,
      BlockKind::Cauldron | BlockKind::BrewingStand => BlockSound::Metal,
      BlockKind::Lectern | BlockKind::Bookshelf => BlockSound::Wood,
      BlockKind::ChiseledBookshelf => BlockSound::ChiseledBookshelf,
      BlockKind::Cake => BlockSound::Wool,
      BlockKind::FlowerPot => BlockSound::Stone,
      BlockKind::Target => BlockSound::Wood,
      BlockKind::HayBale => BlockSound::Grass,
      BlockKind::HoneycombBlock => BlockSound::Honey,
      BlockKind::Ladder => BlockSound::Ladder,
      BlockKind::Scaffolding => BlockSound::Scaffolding,
      BlockKind::Cobweb => BlockSound::Cobweb,
      BlockKind::Tnt => BlockSound::Grass,
      BlockKind::Sponge => BlockSound::Sponge,
      BlockKind::WetSponge => BlockSound::WetSponge,
      BlockKind::DriedKelpBlock => BlockSound::Grass,
      BlockKind::Spawner => BlockSound::Spawner,
      BlockKind::Observer => BlockSound::Stone,
      BlockKind::BoneBlock => BlockSound::BoneBlock,
      BlockKind::CreakingHeart => BlockSound::CreakingHeart,
      BlockKind::SculkCatalyst => BlockSound::SculkCatalyst,
      BlockKind::SculkShrieker => BlockSound::SculkShrieker,
      BlockKind::SculkSensor | BlockKind::CalibratedSculkSensor => {
        BlockSound::SculkSensor
      }
      BlockKind::MossBlock | BlockKind::PaleMossBlock => BlockSound::Moss,
      BlockKind::AmethystBlock | BlockKind::BuddingAmethyst => {
        BlockSound::Amethyst
      }
      BlockKind::RootedDirt => BlockSound::RootedDirt,
      BlockKind::SoulSoil => BlockSound::SoulSoil,
      BlockKind::MossCarpet | BlockKind::PaleMossCarpet => {
        BlockSound::MossCarpet
      }
      BlockKind::Sculk => BlockSound::Sculk,
      BlockKind::HangingRoots | BlockKind::PaleHangingMoss => {
        BlockSound::HangingRoots
      }
      BlockKind::SporeBlossom => BlockSound::SporeBlossom,
      BlockKind::AmethystCluster => BlockSound::AmethystCluster,
      BlockKind::LargeAmethystBud => BlockSound::LargeAmethystBud,
      BlockKind::MediumAmethystBud => BlockSound::MediumAmethystBud,
      BlockKind::SmallAmethystBud => BlockSound::SmallAmethystBud,
      BlockKind::PinkPetals => BlockSound::PinkPetals,
      BlockKind::OpenEyeblossom | BlockKind::ClosedEyeblossom => {
        BlockSound::Grass
      }
      BlockKind::GlowLichen => BlockSound::GlowLichen,
      BlockKind::ResinClump => BlockSound::Resin,
      BlockKind::SculkVein => BlockSound::SculkVein,
      BlockKind::ShelfMushroom => BlockSound::ShelfMushroom,
      BlockKind::RedShrub => BlockSound::RedShrub,
      BlockKind::ReinforcedDeepslate => BlockSound::Deepslate,
      BlockKind::HeavyCore => BlockSound::HeavyCore,
      BlockKind::Barrier => BlockSound::Stone,
      BlockKind::NetherWartBlock | BlockKind::WarpedWartBlock => {
        BlockSound::WartBlock
      }
      BlockKind::Shroomlight => BlockSound::Shroomlight,
      BlockKind::TubeCoralBlock
      | BlockKind::BrainCoralBlock
      | BlockKind::BubbleCoralBlock
      | BlockKind::FireCoralBlock
      | BlockKind::HornCoralBlock => BlockSound::Coral,
      BlockKind::EndRod | BlockKind::Beacon | BlockKind::Conduit => {
        BlockSound::Glass
      }
      BlockKind::Lodestone => BlockSound::Lodestone,
      BlockKind::Azalea => BlockSound::Azalea,
      BlockKind::FloweringAzalea => BlockSound::FloweringAzalea,
      BlockKind::CrimsonFungus | BlockKind::WarpedFungus => {
        BlockSound::Fungus
      }
      BlockKind::CrimsonRoots | BlockKind::WarpedRoots => BlockSound::Roots,
      BlockKind::NetherSprouts => BlockSound::NetherSprouts,
      BlockKind::DragonEgg => BlockSound::Stone,
      BlockKind::Campfire | BlockKind::SoulCampfire => BlockSound::Wood,
      BlockKind::DecoratedPot => BlockSound::DecoratedPot,
      BlockKind::DriedGhast => BlockSound::DriedGhast,
      BlockKind::RedstoneWire => BlockSound::Stone,
      BlockKind::Lever
      | BlockKind::StoneButton
      | BlockKind::PolishedBlackstoneButton => BlockSound::Stone,
      BlockKind::StonePressurePlate
      | BlockKind::PolishedBlackstonePressurePlate => BlockSound::Stone,
      BlockKind::LightWeightedPressurePlate
      | BlockKind::HeavyWeightedPressurePlate => BlockSound::Metal,
      BlockKind::Repeater | BlockKind::Comparator => BlockSound::Stone,
      BlockKind::DaylightDetector => BlockSound::Wood,
      BlockKind::Piston
      | BlockKind::StickyPiston
      | BlockKind::PistonHead => BlockSound::Stone,
      BlockKind::Rail
      | BlockKind::PoweredRail
      | BlockKind::DetectorRail
      | BlockKind::ActivatorRail => BlockSound::Metal,
      BlockKind::Tripwire | BlockKind::TripwireHook => BlockSound::Stone,
    }
  }
}

/// The group of a rock kind, for the rock block and its stairs, slabs,
/// and walls (APPROX, R385).
fn rock_group(kind: RockKind) -> BlockSound {
  match kind {
    RockKind::Deepslate
    | RockKind::CobbledDeepslate
    | RockKind::ChiseledDeepslate
    | RockKind::InfestedDeepslate => BlockSound::Deepslate,
    RockKind::PolishedDeepslate => BlockSound::PolishedDeepslate,
    RockKind::DeepslateBricks | RockKind::CrackedDeepslateBricks => {
      BlockSound::DeepslateBricks
    }
    RockKind::DeepslateTiles | RockKind::CrackedDeepslateTiles => {
      BlockSound::DeepslateTiles
    }
    RockKind::Tuff | RockKind::ChiseledTuff => BlockSound::Tuff,
    RockKind::PolishedTuff => BlockSound::PolishedTuff,
    RockKind::TuffBricks | RockKind::ChiseledTuffBricks => {
      BlockSound::TuffBricks
    }
    RockKind::Calcite => BlockSound::Calcite,
    RockKind::DripstoneBlock => BlockSound::Dripstone,
    RockKind::Blackstone
    | RockKind::PolishedBlackstone
    | RockKind::PolishedBlackstoneBricks
    | RockKind::CrackedPolishedBlackstoneBricks
    | RockKind::ChiseledPolishedBlackstone
    | RockKind::Basalt
    | RockKind::PolishedBasalt
    | RockKind::SmoothBasalt => BlockSound::Basalt,
    RockKind::GildedBlackstone => BlockSound::GildedBlackstone,
    RockKind::Netherrack => BlockSound::Netherrack,
    RockKind::NetherBricks
    | RockKind::RedNetherBricks
    | RockKind::ChiseledNetherBricks
    | RockKind::CrackedNetherBricks => BlockSound::NetherBricks,
    RockKind::MudBricks => BlockSound::MudBricks,
    RockKind::ResinBricks | RockKind::ChiseledResinBricks => {
      BlockSound::ResinBricks
    }
    RockKind::Sulfur
    | RockKind::PolishedSulfur
    | RockKind::SulfurBricks
    | RockKind::ChiseledSulfur => BlockSound::Sulfur,
    RockKind::Cinnabar
    | RockKind::PolishedCinnabar
    | RockKind::CinnabarBricks
    | RockKind::ChiseledCinnabar => BlockSound::Cinnabar,
    RockKind::Stone
    | RockKind::Cobblestone
    | RockKind::MossyCobblestone
    | RockKind::SmoothStone
    | RockKind::StoneBricks
    | RockKind::MossyStoneBricks
    | RockKind::CrackedStoneBricks
    | RockKind::ChiseledStoneBricks
    | RockKind::Granite
    | RockKind::PolishedGranite
    | RockKind::Diorite
    | RockKind::PolishedDiorite
    | RockKind::Andesite
    | RockKind::PolishedAndesite
    | RockKind::Sandstone
    | RockKind::ChiseledSandstone
    | RockKind::CutSandstone
    | RockKind::SmoothSandstone
    | RockKind::RedSandstone
    | RockKind::ChiseledRedSandstone
    | RockKind::CutRedSandstone
    | RockKind::SmoothRedSandstone
    | RockKind::Bricks
    | RockKind::EndStone
    | RockKind::EndStoneBricks
    | RockKind::PurpurBlock
    | RockKind::PurpurPillar
    | RockKind::QuartzBlock
    | RockKind::ChiseledQuartzBlock
    | RockKind::QuartzPillar
    | RockKind::QuartzBricks
    | RockKind::SmoothQuartz
    | RockKind::InfestedStone
    | RockKind::InfestedCobblestone
    | RockKind::InfestedStoneBricks
    | RockKind::InfestedMossyStoneBricks
    | RockKind::InfestedCrackedStoneBricks
    | RockKind::InfestedChiseledStoneBricks
    | RockKind::Prismarine
    | RockKind::PrismarineBricks
    | RockKind::DarkPrismarine => BlockSound::Stone,
  }
}

/// The group of a wood kind, for planks, logs, and the wood fittings
/// (APPROX, R385). Cherry, bamboo, and the nether woods have their own
/// groups; every other wood plays the plain wood group.
fn wood_group(wood: WoodType) -> BlockSound {
  match wood {
    WoodType::Cherry => BlockSound::CherryWood,
    WoodType::Bamboo => BlockSound::BambooWood,
    WoodType::Crimson | WoodType::Warped => BlockSound::NetherWood,
    WoodType::Oak
    | WoodType::Spruce
    | WoodType::Birch
    | WoodType::Jungle
    | WoodType::Acacia
    | WoodType::DarkOak
    | WoodType::PaleOak
    | WoodType::Mangrove
    | WoodType::Poplar => BlockSound::Wood,
  }
}

/// The group of a leaf kind (APPROX, R385). Cherry, azalea, and poplar
/// leaves have their own groups; the rest play the grass group.
fn leaves_group(leaf: LeafType) -> BlockSound {
  match leaf {
    LeafType::Cherry => BlockSound::CherryLeaves,
    LeafType::Azalea | LeafType::FloweringAzalea => BlockSound::AzaleaLeaves,
    LeafType::RedPoplar
    | LeafType::OrangePoplar
    | LeafType::YellowPoplar => BlockSound::PoplarLeaves,
    LeafType::Oak
    | LeafType::Spruce
    | LeafType::Birch
    | LeafType::Jungle
    | LeafType::Acacia
    | LeafType::DarkOak
    | LeafType::PaleOak
    | LeafType::Mangrove => BlockSound::Grass,
  }
}

/// The group of a mineral block (APPROX, R385).
fn mineral_group(kind: MineralKind) -> BlockSound {
  match kind {
    MineralKind::Iron => BlockSound::Iron,
    MineralKind::Gold | MineralKind::Diamond | MineralKind::Emerald => {
      BlockSound::Metal
    }
    MineralKind::Netherite => BlockSound::Netherite,
    MineralKind::Coal
    | MineralKind::Redstone
    | MineralKind::Lapis
    | MineralKind::RawIron
    | MineralKind::RawCopper
    | MineralKind::RawGold => BlockSound::Stone,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r528_the_stronghold_kinds_take_the_group_of_their_look() {
    let groups = [
      (BlockKind::WardedStoneBricks, BlockSound::Stone),
      (BlockKind::WardedStoneBrickStairs, BlockSound::Stone),
      (BlockKind::WardedDeepslateBricks, BlockSound::DeepslateBricks),
      (BlockKind::WardedDeepslateBrickStairs, BlockSound::DeepslateBricks),
      (BlockKind::WardedObsidian, BlockSound::Stone),
      (BlockKind::WardedGrate, BlockSound::CopperGrate),
      (BlockKind::Ward, BlockSound::Glass),
      (BlockKind::Brazier, BlockSound::Metal),
      (BlockKind::Pedestal, BlockSound::Stone),
      (BlockKind::KeystonePedestal, BlockSound::Stone),
      (BlockKind::ProvisionChest, BlockSound::Wood),
      (BlockKind::WardedLamp, BlockSound::Glass),
    ];
    for (kind, group) in groups {
      assert_eq!(BlockSound::of_kind(kind), group, "{kind:?}");
    }
  }

  #[test]
  fn r600_the_blocks_of_the_great_ship_take_the_group_of_their_look() {
    let groups = [
      (BlockKind::ShipLamp, BlockSound::Amethyst),
      (BlockKind::WingLoom, BlockSound::Wood),
      (BlockKind::WingMount, BlockSound::Metal),
      (BlockKind::Helm, BlockSound::CherryWood),
      (BlockKind::WingGate, BlockSound::Metal),
    ];
    for (kind, group) in groups {
      assert_eq!(BlockSound::of_kind(kind), group, "{kind:?}");
    }
  }

  #[test]
  fn r695_a_blow_on_a_tally_gate_rings_as_metal() {
    let group = BlockSound::of_kind(BlockKind::TallyGate);
    assert_eq!(group, BlockSound::Metal);
  }

  #[test]
  fn r385_air_and_fluids_are_silent() {
    let kinds = [
      BlockKind::Air,
      BlockKind::Water,
      BlockKind::Lava,
      BlockKind::Fire,
      BlockKind::NetherPortal,
    ];
    for kind in kinds {
      assert_eq!(BlockSound::of_kind(kind), BlockSound::Empty, "{kind:?}");
    }
  }

  #[test]
  fn r385_rock_blocks_play_their_rock() {
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(BlockSound::of_kind(stone), BlockSound::Stone);
    let deep = BlockKind::Rock(RockKind::Deepslate);
    assert_eq!(BlockSound::of_kind(deep), BlockSound::Deepslate);
    let stairs = BlockKind::RockStairs(RockKind::Basalt);
    assert_eq!(BlockSound::of_kind(stairs), BlockSound::Basalt);
  }

  #[test]
  fn r385_wood_blocks_play_their_wood() {
    let oak = BlockKind::Planks(WoodType::Oak);
    assert_eq!(BlockSound::of_kind(oak), BlockSound::Wood);
    let cherry = BlockKind::Planks(WoodType::Cherry);
    assert_eq!(BlockSound::of_kind(cherry), BlockSound::CherryWood);
    let bamboo = BlockKind::Planks(WoodType::Bamboo);
    assert_eq!(BlockSound::of_kind(bamboo), BlockSound::BambooWood);
    let crimson = BlockKind::Planks(WoodType::Crimson);
    assert_eq!(BlockSound::of_kind(crimson), BlockSound::NetherWood);
  }

  #[test]
  fn r385_plants_and_leaves_play_grass_unless_they_have_a_group() {
    let leaves = BlockKind::Leaves(LeafType::Oak);
    assert_eq!(BlockSound::of_kind(leaves), BlockSound::Grass);
    let cherry = BlockKind::Leaves(LeafType::Cherry);
    assert_eq!(BlockSound::of_kind(cherry), BlockSound::CherryLeaves);
    let short = BlockKind::ShortGrass;
    assert_eq!(BlockSound::of_kind(short), BlockSound::Grass);
    let sapling = BlockKind::Sapling(WoodType::Cherry);
    assert_eq!(BlockSound::of_kind(sapling), BlockSound::CherrySapling);
  }

  #[test]
  fn r385_soft_and_glass_blocks_play_their_own_group() {
    assert_eq!(BlockSound::of_kind(BlockKind::Sand), BlockSound::Sand);
    assert_eq!(BlockSound::of_kind(BlockKind::Gravel), BlockSound::Gravel);
    assert_eq!(BlockSound::of_kind(BlockKind::Glass), BlockSound::Glass);
    let honey = BlockKind::HoneyBlock;
    assert_eq!(BlockSound::of_kind(honey), BlockSound::Honey);
    let slime = BlockKind::SlimeBlock;
    assert_eq!(BlockSound::of_kind(slime), BlockSound::Slime);
    assert_eq!(BlockSound::of_kind(BlockKind::SnowBlock), BlockSound::Snow);
  }

  #[test]
  fn r385_the_map_reaches_the_common_groups() {
    let reached: Vec<BlockSound> =
      BlockKind::all().into_iter().map(BlockSound::of_kind).collect();
    let common = [
      BlockSound::Stone,
      BlockSound::Wood,
      BlockSound::Grass,
      BlockSound::Gravel,
      BlockSound::Sand,
      BlockSound::Glass,
      BlockSound::Wool,
      BlockSound::Metal,
      BlockSound::Anvil,
      BlockSound::Snow,
      BlockSound::Honey,
      BlockSound::Slime,
      BlockSound::Amethyst,
      BlockSound::Deepslate,
      BlockSound::Copper,
    ];
    for group in common {
      assert!(reached.contains(&group), "{group:?} is never reached");
    }
  }
}
