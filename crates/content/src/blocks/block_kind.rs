//! BlockKind: code-facing name of a block (4.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  CopperStage, CropKind, DyeColor, LeafType, MineralKind, OreKind, RockKind,
  SmallFlower, TallFlower, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every v1 block, with family parameters (architecture 4.2).
///
/// A family variant exists only for the combinations `BlockKind::all`
/// lists; `BlockRegistry::id` panics for any other. The comment above
/// each group names the catalog file that holds its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
  // catalog/blocks/technical_and_fluids.rs (4.4.16, 5.2, 5.5)
  /// Empty space; block 0 and state 0 (glossary (L6374)).
  Air,
  /// Water, source or flowing (Spec 5.2).
  Water,
  /// Lava, source or flowing (Spec 5.2).
  Lava,
  /// Ordinary fire (Spec 5.5.1).
  Fire,
  /// The unbreakable bottom-layer block (L1763).
  Bedrock,
  // catalog/blocks/stone_and_rock.rs (4.4.1)
  /// A stone or rock block (L1574-L1585).
  Rock(RockKind),
  /// Magma Block (L1583).
  MagmaBlock,
  /// Obsidian (L1586).
  Obsidian,
  // catalog/blocks/stairs_slabs_walls.rs (4.4.2)
  /// Stairs of a rock, for `RockKind::WITH_STAIRS` (Spec 4.4.2
  /// (L1601)).
  RockStairs(RockKind),
  /// A slab of a rock, for `RockKind::WITH_SLAB` (Spec 4.4.2 (L1601)).
  RockSlab(RockKind),
  /// A wall of a rock, for `RockKind::WITH_WALL` (Spec 4.4.2 (L1600)).
  RockWall(RockKind),
  /// Petrified Oak Slab, a stone slab that looks like oak (Spec 4.4.2
  /// (L1599)).
  PetrifiedOakSlab,
  // catalog/blocks/soil_sand_snow_ice.rs (4.4.3)
  /// Grass Block (L1605).
  GrassBlock,
  /// Mycelium (L1606).
  Mycelium,
  /// Podzol (L1606).
  Podzol,
  /// Dirt (L1606).
  Dirt,
  /// Coarse Dirt (L1606).
  CoarseDirt,
  /// Dirt Path (L1606).
  DirtPath,
  /// Farmland (L1607).
  Farmland,
  /// Mud (L1608).
  Mud,
  /// Packed Mud (L1608).
  PackedMud,
  /// Muddy Mangrove Roots (L1608).
  MuddyMangroveRoots,
  /// Sand (L1609).
  Sand,
  /// Red Sand (L1609).
  RedSand,
  /// Gravel (L1609).
  Gravel,
  /// Clay (L1609).
  Clay,
  /// Soul Sand (L1610).
  SoulSand,
  /// Snow, 1 to 8 layers (L1611).
  SnowLayer,
  /// Snow Block (L1611).
  SnowBlock,
  /// Powder Snow (L1611).
  PowderSnow,
  /// Ice (L1612).
  Ice,
  /// Packed Ice (L1612).
  PackedIce,
  /// Blue Ice (L1612).
  BlueIce,
  /// Frosted Ice (L1612).
  FrostedIce,
  // catalog/blocks/ores_and_minerals.rs (4.4.4)
  /// An ore in stone (L1619-L1634).
  Ore(OreKind),
  /// An ore in deepslate (L1620-L1635).
  DeepslateOre(OreKind),
  /// A metal, gem, or raw storage block (L1640).
  MineralBlock(MineralKind),
  // catalog/blocks/wood_families.rs (4.4.5)
  /// A log with an axis (L1646).
  Log(WoodType),
  /// An all-bark wood block (L1646).
  Wood(WoodType),
  /// A stripped log (L1646).
  StrippedLog(WoodType),
  /// A stripped wood block (L1646).
  StrippedWood(WoodType),
  /// Planks (L1646).
  Planks(WoodType),
  /// Wooden stairs (L1646).
  WoodStairs(WoodType),
  /// A wooden slab (L1646).
  WoodSlab(WoodType),
  /// A wooden fence (L1646).
  Fence(WoodType),
  /// A wooden fence gate (L1646).
  FenceGate(WoodType),
  /// Mangrove Roots (L1649).
  MangroveRoots,
  // catalog/blocks/leaves_and_saplings.rs (4.4.6)
  /// Leaves (L1675).
  Leaves(LeafType),
  /// A sapling; Mangrove's is the Mangrove Propagule (L1646).
  Sapling(WoodType),
  // catalog/blocks/plants_and_crops.rs (4.4.7)
  /// Short Grass (L1687).
  ShortGrass,
  /// Fern (L1687).
  Fern,
  /// Tall Grass, two blocks tall (L1687).
  TallGrass,
  /// Large Fern, two blocks tall (L1687).
  LargeFern,
  /// Dead Bush (L1687).
  DeadBush,
  /// Bush, the shrub block (Spec 4.4.7 (L1687), 2.10.3 (L855)).
  Bush,
  /// Firefly Bush, light 2 (Spec 4.4.7 (L1687), 2.10.4 (L868)).
  FireflyBush,
  /// Short Dry Grass (Spec 4.4.7 (L1687), 2.10.3 (L854)).
  ShortDryGrass,
  /// Tall Dry Grass, one block (Spec 4.4.7 (L1687), 2.10.3 (L854)).
  TallDryGrass,
  /// Wildflowers, 1 to 4 per block (Spec 4.4.7 (L1685), 2.10.3 (L857)).
  Wildflowers,
  /// Leaf Litter, 1 to 4 segments (Spec 4.4.7 (L1685), 2.10.3 (L859)).
  LeafLitter,
  /// A one-block flower (L1685).
  Flower(SmallFlower),
  /// A two-block flower (L1685).
  TallFlower(TallFlower),
  /// Cactus (L1687).
  Cactus,
  /// Cactus Flower, grown on a full-height cactus (Spec 4.4.7 (L1687),
  /// 2.10.4 (L864)).
  CactusFlower,
  /// Sweet Berry Bush, age 0 to 3 (Spec 4.4.7 (L1687), 2.10.4 (L866)).
  SweetBerryBush,
  /// Vine, climbable (Spec 4.4.7 (L1687), 2.10.2 (L801)).
  Vine,
  /// Lily Pad, on water (Spec 4.3 (L1561), 2.10.4 (L867)).
  LilyPad,
  /// Seagrass, always under water (Spec 4.4.7 (L1687), 2.10.4 (L870)).
  Seagrass,
  /// Tall Seagrass, two blocks tall, under water (Spec 4.4.7 (L1687),
  /// 2.10.4 (L870)).
  TallSeagrass,
  /// Kelp, the growing tip, under water (Spec 4.4.7 (L1687), 2.10.4
  /// (L870)).
  Kelp,
  /// The Kelp stalk below the tip, under water (Spec 2.10.4 (L870)).
  KelpPlant,
  /// Cocoa on a jungle log, age 0 to 2 (Spec 4.4.7 (L1687), 2.10.2
  /// (L808)).
  Cocoa,
  /// Sugar Cane (L1687).
  SugarCane,
  /// Brown Mushroom (L1687).
  BrownMushroom,
  /// Red Mushroom (L1687).
  RedMushroom,
  /// The brown huge mushroom cap (Spec 4.4.7 (L1687), 2.10.2 (L819)).
  BrownMushroomBlock,
  /// The red huge mushroom cap (Spec 4.4.7 (L1687), 2.10.2 (L819)).
  RedMushroomBlock,
  /// The huge mushroom stem (Spec 4.4.7 (L1687), 2.10.2 (L819)).
  MushroomStem,
  /// A crop on farmland (L1689).
  Crop(CropKind),
  /// Pumpkin Stem (L1689).
  PumpkinStem,
  /// Melon Stem (L1689).
  MelonStem,
  /// Pumpkin (L1687).
  Pumpkin,
  /// Carved Pumpkin (L1751).
  CarvedPumpkin,
  /// Jack o'Lantern (L1751).
  JackOLantern,
  /// Melon (L1687).
  Melon,
  // catalog/blocks/glass.rs (4.4.8)
  /// Glass (L1696).
  Glass,
  /// Glass Pane (L1696).
  GlassPane,
  /// Stained Glass (L1696).
  StainedGlass(DyeColor),
  /// Stained Glass Pane (L1696).
  StainedGlassPane(DyeColor),
  // catalog/blocks/dyed_blocks.rs (4.4.9)
  /// Wool (L1701).
  Wool(DyeColor),
  /// Wool Slab (L1702, L1598).
  WoolSlab(DyeColor),
  /// Wool Stairs (L1702, L1597).
  WoolStairs(DyeColor),
  /// Wool Carpet (L1703).
  Carpet(DyeColor),
  /// Plain Terracotta (L1706).
  Terracotta,
  /// Dyed Terracotta (L1706).
  DyedTerracotta(DyeColor),
  /// Glazed Terracotta, with a facing (Spec 4.4.9 (L1707)).
  GlazedTerracotta(DyeColor),
  /// Concrete (L1704).
  Concrete(DyeColor),
  /// Concrete Slab (L1704, L1598).
  ConcreteSlab(DyeColor),
  /// Concrete Stairs (L1704, L1597).
  ConcreteStairs(DyeColor),
  /// Concrete Powder (L1705).
  ConcretePowder(DyeColor),
  /// A bed (L1711).
  Bed(DyeColor),
  // catalog/blocks/metal_and_copper.rs (4.4.10)
  /// Iron Bars (L1716).
  IronBars,
  /// Iron Chain (Spec 4.4.10 (L1716)).
  IronChain,
  /// Block of Copper in one stage (L1718).
  CopperBlock(CopperStage),
  /// Cut Copper (L1718).
  CutCopper(CopperStage),
  /// Cut Copper Stairs (L1718).
  CutCopperStairs(CopperStage),
  /// Cut Copper Slab (L1718).
  CutCopperSlab(CopperStage),
  /// Chiseled Copper in one stage (Spec 4.4.10 (L1718)).
  ChiseledCopper(CopperStage),
  /// Copper Grate in one stage (Spec 4.4.10 (L1718)).
  CopperGrate(CopperStage),
  /// Copper Bars in one stage (Spec 4.4.10 (L1718)).
  CopperBars(CopperStage),
  /// Copper Chain in one stage (Spec 4.4.10 (L1718)).
  CopperChain(CopperStage),
  /// Lightning Rod in one stage (Spec 4.4.10 (L1718), 1.5.6 (L261)).
  LightningRod(CopperStage),
  // catalog/blocks/lighting.rs (4.4.11)
  /// Torch on a floor (L1726).
  Torch,
  /// Torch on a wall; the Torch item places it (L1726).
  WallTorch,
  /// Lantern (L1725).
  Lantern,
  /// Soul Torch on a floor, light 10 (Spec 4.4.11 (L1730)).
  SoulTorch,
  /// Soul Torch on a wall; the Soul Torch item places it (Spec 4.4.11
  /// (L1730)).
  SoulWallTorch,
  /// Soul Lantern, light 10 (Spec 4.4.10 (L1716), 4.4.11 (L1730)).
  SoulLantern,
  /// Copper Torch on a floor, light 14 (Spec 4.4.10 (L1718), 4.4.11
  /// (L1726)).
  CopperTorch,
  /// Copper Torch on a wall; the Copper Torch item places it (Spec
  /// 4.4.11 (L1726)).
  CopperWallTorch,
  /// Copper Lantern in one stage, light 15 (Spec 4.4.10 (L1718)).
  CopperLantern(CopperStage),
  // catalog/blocks/containers_and_stations.rs (4.4.12, 4.4.13)
  /// Chest (L1741).
  Chest,
  /// Crafting Table (L1747).
  CraftingTable,
  /// Furnace (L1747).
  Furnace,
  /// Blast Furnace (L1747).
  BlastFurnace,
  /// Smoker (L1747).
  Smoker,
  /// Stonecutter (L1747).
  Stonecutter,
  // catalog/blocks/decorative_and_misc.rs (4.4.14)
  /// Bookshelf (L1751).
  Bookshelf,
  /// Hay Bale (L1751).
  HayBale,
  /// Ladder (L1751).
  Ladder,
  /// Cobweb (L1751).
  Cobweb,
  /// TNT (L1751).
  Tnt,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockKind {
  /// Every v1 block, in catalog file order.
  ///
  /// This is the full list of valid family combinations: the registry
  /// rejects a row for any other kind, and every kind listed here must
  /// have exactly one row.
  pub fn all() -> Vec<BlockKind> {
    let mut out = vec![
      BlockKind::Air,
      BlockKind::Water,
      BlockKind::Lava,
      BlockKind::Fire,
      BlockKind::Bedrock,
    ];
    out.extend(RockKind::ALL.map(BlockKind::Rock));
    out.extend([BlockKind::MagmaBlock, BlockKind::Obsidian]);
    out.extend(RockKind::WITH_STAIRS.map(BlockKind::RockStairs));
    out.extend(RockKind::WITH_SLAB.map(BlockKind::RockSlab));
    out.extend(RockKind::WITH_WALL.map(BlockKind::RockWall));
    out.push(BlockKind::PetrifiedOakSlab);
    out.extend([
      BlockKind::GrassBlock,
      BlockKind::Mycelium,
      BlockKind::Podzol,
      BlockKind::Dirt,
      BlockKind::CoarseDirt,
      BlockKind::DirtPath,
      BlockKind::Farmland,
      BlockKind::Mud,
      BlockKind::PackedMud,
      BlockKind::MuddyMangroveRoots,
      BlockKind::Sand,
      BlockKind::RedSand,
      BlockKind::Gravel,
      BlockKind::Clay,
      BlockKind::SoulSand,
      BlockKind::SnowLayer,
      BlockKind::SnowBlock,
      BlockKind::PowderSnow,
      BlockKind::Ice,
      BlockKind::PackedIce,
      BlockKind::BlueIce,
      BlockKind::FrostedIce,
    ]);
    out.extend(OreKind::ALL.map(BlockKind::Ore));
    out.extend(OreKind::ALL.map(BlockKind::DeepslateOre));
    out.extend(MineralKind::ALL.map(BlockKind::MineralBlock));
    for wood in WoodType::ALL {
      out.extend([
        BlockKind::Log(wood),
        BlockKind::Wood(wood),
        BlockKind::StrippedLog(wood),
        BlockKind::StrippedWood(wood),
        BlockKind::Planks(wood),
        BlockKind::WoodStairs(wood),
        BlockKind::WoodSlab(wood),
        BlockKind::Fence(wood),
        BlockKind::FenceGate(wood),
      ]);
    }
    out.push(BlockKind::MangroveRoots);
    out.extend(LeafType::ALL.map(BlockKind::Leaves));
    out.extend(WoodType::ALL.map(BlockKind::Sapling));
    out.extend([
      BlockKind::ShortGrass,
      BlockKind::Fern,
      BlockKind::TallGrass,
      BlockKind::LargeFern,
      BlockKind::DeadBush,
      BlockKind::Bush,
      BlockKind::FireflyBush,
      BlockKind::ShortDryGrass,
      BlockKind::TallDryGrass,
      BlockKind::Wildflowers,
      BlockKind::LeafLitter,
    ]);
    out.extend(SmallFlower::ALL.map(BlockKind::Flower));
    out.extend(TallFlower::ALL.map(BlockKind::TallFlower));
    out.extend([
      BlockKind::Cactus,
      BlockKind::CactusFlower,
      BlockKind::SweetBerryBush,
      BlockKind::Vine,
      BlockKind::LilyPad,
      BlockKind::Seagrass,
      BlockKind::TallSeagrass,
      BlockKind::Kelp,
      BlockKind::KelpPlant,
      BlockKind::Cocoa,
      BlockKind::SugarCane,
      BlockKind::BrownMushroom,
      BlockKind::RedMushroom,
      BlockKind::BrownMushroomBlock,
      BlockKind::RedMushroomBlock,
      BlockKind::MushroomStem,
    ]);
    out.extend(CropKind::ALL.map(BlockKind::Crop));
    out.extend([
      BlockKind::PumpkinStem,
      BlockKind::MelonStem,
      BlockKind::Pumpkin,
      BlockKind::CarvedPumpkin,
      BlockKind::JackOLantern,
      BlockKind::Melon,
      BlockKind::Glass,
      BlockKind::GlassPane,
    ]);
    out.extend(DyeColor::ALL.map(BlockKind::StainedGlass));
    out.extend(DyeColor::ALL.map(BlockKind::StainedGlassPane));
    out.extend(DyeColor::ALL.map(BlockKind::Wool));
    out.extend(DyeColor::ALL.map(BlockKind::WoolSlab));
    out.extend(DyeColor::ALL.map(BlockKind::WoolStairs));
    out.extend(DyeColor::ALL.map(BlockKind::Carpet));
    out.push(BlockKind::Terracotta);
    out.extend(DyeColor::ALL.map(BlockKind::DyedTerracotta));
    out.extend(DyeColor::ALL.map(BlockKind::GlazedTerracotta));
    out.extend(DyeColor::ALL.map(BlockKind::Concrete));
    out.extend(DyeColor::ALL.map(BlockKind::ConcreteSlab));
    out.extend(DyeColor::ALL.map(BlockKind::ConcreteStairs));
    out.extend(DyeColor::ALL.map(BlockKind::ConcretePowder));
    out.extend(DyeColor::ALL.map(BlockKind::Bed));
    out.extend([BlockKind::IronBars, BlockKind::IronChain]);
    out.extend(CopperStage::ALL.map(BlockKind::CopperBlock));
    out.extend(CopperStage::ALL.map(BlockKind::CutCopper));
    out.extend(CopperStage::ALL.map(BlockKind::CutCopperStairs));
    out.extend(CopperStage::ALL.map(BlockKind::CutCopperSlab));
    out.extend(CopperStage::ALL.map(BlockKind::ChiseledCopper));
    out.extend(CopperStage::ALL.map(BlockKind::CopperGrate));
    out.extend(CopperStage::ALL.map(BlockKind::CopperBars));
    out.extend(CopperStage::ALL.map(BlockKind::CopperChain));
    out.extend(CopperStage::ALL.map(BlockKind::LightningRod));
    out.extend([
      BlockKind::Torch,
      BlockKind::WallTorch,
      BlockKind::Lantern,
      BlockKind::SoulTorch,
      BlockKind::SoulWallTorch,
      BlockKind::SoulLantern,
      BlockKind::CopperTorch,
      BlockKind::CopperWallTorch,
    ]);
    out.extend(CopperStage::ALL.map(BlockKind::CopperLantern));
    out.extend([
      BlockKind::Chest,
      BlockKind::CraftingTable,
      BlockKind::Furnace,
      BlockKind::BlastFurnace,
      BlockKind::Smoker,
      BlockKind::Stonecutter,
      BlockKind::Bookshelf,
      BlockKind::HayBale,
      BlockKind::Ladder,
      BlockKind::Cobweb,
      BlockKind::Tnt,
    ]);
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn all_lists_each_kind_once_with_air_first() {
    let all = BlockKind::all();
    let unique: HashSet<BlockKind> = all.iter().copied().collect();
    assert_eq!(unique.len(), all.len());
    assert_eq!(all[0], BlockKind::Air);
  }

  #[test]
  fn all_matches_the_family_file_row_counts() {
    // technical 5, stone 41, stairs/slabs/walls 70, soil 22, ores 27,
    // woods 91, leaves and saplings 22, plants 54, glass 34, dyed 177
    // (113 plus the 64 wool and concrete slabs and stairs, L1702, L1704),
    // metal and copper 38, lighting 12, containers 6, misc 5 (R80; Soul
    // Fire removed by R81; Stonecutter added by stage 1 of 7.3).
    assert_eq!(BlockKind::all().len(), 604);
  }
}
