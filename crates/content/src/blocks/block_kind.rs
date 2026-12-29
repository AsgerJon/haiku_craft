//! BlockKind: code-facing name of a block (4.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  CopperStage, CoralKind, CropKind, DyeColor, LeafType, MineralKind, OreKind,
  PottedPlant, RockKind, SmallFlower, TallFlower, WoodType,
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
  /// End Portal Frame (L1763, L1518, L1735). Hardness is APPROX (R229).
  /// The eye state (L1518) is kept; eye placement is not built (R229).
  EndPortalFrame,
  /// Nether Portal (Spec 1.3.2 to 1.3.5, L1729): the surface an Obsidian
  /// frame lit by fire fills, light 11, no collision (R249).
  NetherPortal,
  /// End Portal (Spec 1.3.6, L1725, L1763): the opening a ring of Eyes of
  /// Ender fills, light 15, no collision (R392).
  EndPortal,
  // catalog/blocks/stone_and_rock.rs (4.4.1)
  /// A stone or rock block (L1574-L1585).
  Rock(RockKind),
  /// Magma Block (L1583).
  MagmaBlock,
  /// Obsidian (L1586).
  Obsidian,
  /// Crying Obsidian (L1586); needs a diamond pickaxe (L1459, L2421).
  /// Light 10 is from L1730, not L1586. Piston immovability (L2265) is
  /// built (R309).
  CryingObsidian,
  /// Resin Block (L1588); no tool needed. Resin Clump, a separate placed
  /// growth, is not built here.
  ResinBlock,
  /// Pointed Dripstone (L1589): 1.5 / 3, a pickaxe (L1572, L2432), and it
  /// drops itself (L1572). Its thickness and vertical direction states are
  /// built (R250). Its fall when unsupported (L1504, L1982), its
  /// offset within the cell (L1565), and its dripping (L6280) are not built.
  PointedDripstone,
  /// Sulfur Spike (L1587): 1.5 / 3, as Pointed Dripstone (R250). Its
  /// thickness and vertical direction states are built. Its maximum
  /// growing length and growth rate (L1809) are not built, and so are its
  /// fall (L1504, L1982) and its offset (L1565).
  SulfurSpike,
  /// Potent Sulfur (L1587, L1542): 1.5 / 6, a pickaxe, and it drops itself
  /// (L1572). Only the dry state is built, as the pack has one picture for
  /// it (R250). The wet, dormant, erupting, and continuous states, the
  /// geyser, the gas, and the nausea (L2243, L4961) are not built.
  PotentSulfur,
  /// Dead Tube Coral Block (L1586), pickaxe per L1753.
  DeadTubeCoralBlock,
  /// Dead Brain Coral Block (L1586), pickaxe per L1753.
  DeadBrainCoralBlock,
  /// Dead Bubble Coral Block (L1586), pickaxe per L1753.
  DeadBubbleCoralBlock,
  /// Dead Fire Coral Block (L1586), pickaxe per L1753.
  DeadFireCoralBlock,
  /// Dead Horn Coral Block (L1586), pickaxe per L1753.
  DeadHornCoralBlock,
  /// Crimson Nylium (L1582), hardness 0.4, resistance 0.4 (APPROX
  /// for resistance). Drops Netherrack, itself with Silk Touch (R675); no
  /// tool is named. Spread onto Netherrack (a random tick) is not built.
  CrimsonNylium,
  /// Warped Nylium (L1582), hardness 0.4, resistance 0.4 (APPROX
  /// for resistance). Drops Netherrack, itself with Silk Touch (R675); no
  /// tool is named. Spread onto Netherrack (a random tick) is not built.
  WarpedNylium,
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
  /// Suspicious Sand (L1609): hardness 0.25, falls, no loot. Brushing
  /// and the dusted stages 0 to 3 (L1520) are not built (R241).
  SuspiciousSand,
  /// Suspicious Gravel (L1609): as Suspicious Sand (R241).
  SuspiciousGravel,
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
  /// Honey Block, sticky, speed 0.4, jump 0.5 (L1610, L1936).
  HoneyBlock,
  /// Slime Block, sticky and bouncing, friction 0.8 (L1610, L1935).
  SlimeBlock,
  // catalog/blocks/ores_and_minerals.rs (4.4.4)
  /// An ore in stone (L1619-L1634).
  Ore(OreKind),
  /// An ore in deepslate (L1620-L1635).
  DeepslateOre(OreKind),
  /// A metal, gem, or raw storage block (L1640).
  MineralBlock(MineralKind),
  /// Nether Gold Ore (L1627); wooden pickaxe, 2 to 6 gold nuggets.
  /// Smelting to Gold Ingot (L2932) is a separate recipe row.
  NetherGoldOre,
  /// Nether Quartz Ore (L1636); wood tier, 2 to 5 xp, drops Nether
  /// Quartz. Smelting to Quartz (L2932) and blasting (L2940) are gaps
  /// (R255). R255 lifts the R75 and R222 deferral of this block.
  NetherQuartzOre,
  /// Ancient Debris (L1637); diamond pickaxe (L1459, L1783).
  /// APPROX: the model is a cube, as the spec gives no axis state.
  /// Smelting to Netherite Scrap (L2932, L2940) is not built.
  AncientDebris,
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
  /// Bamboo Mosaic (L1650); hardness 2 and resistance 3, flammable 5 / 20
  /// (L2038). Crafting is a separate recipe row, not built here.
  BambooMosaic,
  /// Bamboo Mosaic Stairs (L1650); hardness 2 and resistance 3. The
  /// display name and flammable 5 / 20 are APPROX, inferred from "slabs,
  /// stairs" (L1650, L2038). Crafting is a separate recipe row.
  BambooMosaicStairs,
  /// Bamboo Mosaic Slab (L1650); hardness 2 and resistance 3. The display
  /// name and flammable 5 / 20 are APPROX, inferred from "slabs" (L1650,
  /// L2038). Crafting is a separate recipe row.
  BambooMosaicSlab,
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
  /// Cave Vines, the hanging head with age and berries (Spec 4.4.7
  /// (L1687), 4.4.11 (L1726), 5.5.3 (L1495)). R251.
  CaveVines,
  /// Cave Vines Plant, the hanging stalk above the head, with berries
  /// (Spec 4.4.11 (L1726), 5.5.3 (L2043)). R251.
  CaveVinesPlant,
  /// Weeping Vines, the hanging head with age up to 25 (Spec 4.4.15
  /// (L1759), 4.4.7 (L1687)). R251.
  WeepingVines,
  /// Weeping Vines Plant, the hanging stalk above the head (Spec 4.6.2
  /// (L1788)). R251.
  WeepingVinesPlant,
  /// Twisting Vines, the standing head with age up to 25 (Spec 4.4.15
  /// (L1759), 4.4.7 (L1687)). R251.
  TwistingVines,
  /// Twisting Vines Plant, the standing stalk below the head (Spec 4.6.2
  /// (L1788)). R251.
  TwistingVinesPlant,
  /// Lily Pad, on water (Spec 4.3 (L1561), 2.10.4 (L867)).
  LilyPad,
  /// Sea Pickle, 1 to 4 per block, lit only while in water (Spec 4.4.7
  /// (L1687), 2.10.4 (L870), 4.4.11 (L1734)). R238.
  SeaPickle,
  /// Turtle Egg, 1 to 4 per block, with three hatch stages (Spec 4.4.7
  /// (L1687), 2.10.4 (L870)). R238.
  TurtleEgg,
  /// Frogspawn, a flat patch on water (Spec 4.4.7 (L1687)). R238.
  Frogspawn,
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
  /// Small Dripleaf, two blocks tall, with `DoubleBlockHalf` (L1687,
  /// L1565). R252.
  SmallDripleaf,
  /// Big Dripleaf, the head of the big dripleaf (L1687, L1779). Its tilt
  /// is a gap (L1537). R252.
  BigDripleaf,
  /// Big Dripleaf Stem, a full-height cross (L1687, L1779). R252.
  BigDripleafStem,
  /// Chorus Plant, the central post of the chorus (L1687, L1793). R252.
  ChorusPlant,
  /// Chorus Flower, age 0 to 5, on End Stone (L1687, L1793). R252.
  ChorusFlower,
  /// A crop on farmland (L1689), or Nether Wart on Soul Sand (L1687).
  /// Nether Wart is `Crop(CropKind::NetherWart)` (R256).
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
  /// The plain Candle: 1 to 4 per block, lit or not (L1709, L1735). R235.
  Candle,
  /// A Candle dyed in one colour (L1709, L2836). R235.
  DyedCandle(DyeColor),
  /// The plain Candle Cake: a Cake with a Candle on its top (L1709, L1564).
  /// Lit gives light 3 (L1735). Eating it is not built (R239), and the spec
  /// gives no recipe or placement rule for it (R260).
  CandleCake,
  /// A Candle Cake whose candle is dyed in one colour (L1709). R260.
  DyedCandleCake(DyeColor),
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
  /// Copper Bulb in one stage, 3 / 6, stone tier (L1718, L1457). Its lit
  /// light is 15, 12, 8, 4 by stage (L1725, L1728, L1732, L1735). Its
  /// powered state exists, but redstone toggling is not built (R240).
  CopperBulb(CopperStage),
  /// Anvil (Spec 4.4.10 (L1716), 4.4.13 (L1747)): hardness 5, resistance
  /// 1200, pickaxe (L2432), falls (L1504). Its horizontal facing and its
  /// shape are APPROX (R243). Its use damage (L3059) and its menu (L2987)
  /// are not built.
  Anvil,
  /// Chipped Anvil (Spec 4.4.10 (L1716)): as the Anvil, with its own top.
  /// Its damage progression (L3059, L1999) is not built (R243).
  ChippedAnvil,
  /// Damaged Anvil (Spec 4.4.10 (L1716)): as the Anvil, with its own top.
  /// Breaking it on a further hit (L3059) is not built (R243).
  DamagedAnvil,
  /// Bell (Spec 4.4.10 (L1716)): hardness 5 and resistance 5, any tool
  /// (L1716). Its box shape is APPROX (R246). Its attachment (L1536) is
  /// not built (R246). It rings when used, shot or powered (L2173; R576).
  Bell,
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
  /// Redstone Torch on a floor, light 7 while lit, on by default (Spec
  /// 5.7.2, 5.8.1 (L2180); R303). Its unlit form is the `Lit` state 0.
  RedstoneTorch,
  /// Redstone Torch on a wall; the Redstone Torch item places it (Spec
  /// 5.8.1 (L2183); R303). Its unlit form is the `Lit` state 0.
  RedstoneWallTorch,
  /// Copper Lantern in one stage, light 15 (Spec 4.4.10 (L1718)).
  CopperLantern(CopperStage),
  /// Glowstone, light 15 (Spec 4.4.11 (L1725)).
  Glowstone,
  /// Sea Lantern, light 15 (Spec 4.4.11 (L1725)).
  SeaLantern,
  /// Ochre Froglight, light 15 (Spec 4.4.11 (L1725)).
  OchreFroglight,
  /// Verdant Froglight, light 15 (Spec 4.4.11 (L1725)).
  VerdantFroglight,
  /// Pearlescent Froglight, light 15 (Spec 4.4.11 (L1725)).
  PearlescentFroglight,
  /// Redstone Lamp (Spec 4.4.11 (L1725), L1737, L2161): light 15 while lit,
  /// 0 when unlit. Its redstone switching is not built (R233).
  RedstoneLamp,
  // catalog/blocks/containers_and_stations.rs (4.4.12, 4.4.13)
  /// Chest (L1741).
  Chest,
  /// Trapped Chest (L1741): the Chest's shape and 27-slot container
  /// (L1563, L1741). Its power while open is not built (R242). It pairs
  /// only with another Trapped Chest (APPROX, R242).
  TrappedChest,
  /// Barrel, a 27-slot container with six facings and an open state, shown
  /// while its screen is open (L1741, L1767; R223).
  Barrel,
  /// Shulker Box, undyed: a 27-slot container with six facings and an open
  /// state (Spec 4.4.12 (L1712, L1741, L1767); R237).
  ShulkerBox,
  /// Shulker Box dyed in one colour, the 16 dyed boxes (Spec 4.4.9 (L1712),
  /// 7.2.4 (L2862); R237).
  DyedShulkerBox(DyeColor),
  /// Copper Chest in one stage (Spec 4.4.12 (L1741), 4.4.10 (L1718)): the
  /// chest's shape and container, 3 / 6 with the pickaxe on the stone tier
  /// (L1457). It weathers through the four stages (R242).
  CopperChest(CopperStage),
  /// Copper Door in one stage (Spec 4.4.10 (L1718), 4.4.5 (L1655); R420).
  /// Two blocks tall as one kind, with the `DoubleBlockHalf` state (L1525).
  /// Hardness and resistance 3 and 6, and any tool drops it (L1718). Opened
  /// by a use and by power, not by a wind burst (L1655, L2162; R420). It
  /// weathers through the four stages (L1718). Honeycomb waxes it into
  /// `WaxedCopperDoor` of the same stage (L2849; R423).
  CopperDoor(CopperStage),
  /// Copper Trapdoor in one stage (Spec 4.4.10 (L1718), 4.4.5 (L1657);
  /// R420). Hardness and resistance 3 and 6, with a stone-tier pickaxe
  /// (L1718, L1457). Opened by a use and by power, not by a wind burst
  /// (L1657, L2162; R420). It weathers through the four stages (L1718).
  /// Honeycomb waxes it into `WaxedCopperTrapdoor` of the same stage
  /// (L2849; R423).
  CopperTrapdoor(CopperStage),
  /// Waxed Copper Door in one stage (Spec 4.4.10 (L1718), L2849; R423). The
  /// waxed form of `CopperDoor` of the same stage: it keeps its stage and
  /// never weathers (L1718). It is a door in every other respect, opened by
  /// a use and by power, and not by a wind burst (L1655, L2162).
  WaxedCopperDoor(CopperStage),
  /// Waxed Copper Trapdoor in one stage (Spec 4.4.10 (L1718), L2849; R423).
  /// The waxed form of `CopperTrapdoor` of the same stage: it keeps its
  /// stage and never weathers (L1718). It opens by a use and by power, and
  /// not by a wind burst (L1657, L2162).
  WaxedCopperTrapdoor(CopperStage),
  /// Dispenser (Spec 4.4.12 (L1741), 5.10): hardness 3.5 with the pickaxe
  /// (L1716), six facings (5.10). Its 9 slots, dispensing, and triggered
  /// state are not built (R234).
  Dispenser,
  /// Dropper (Spec 4.4.12 (L1741), 5.10): as the Dispenser (R234). Its
  /// ejection and triggered state are not built (R234).
  Dropper,
  /// Crafter (Spec 4.4.12 (L1741), 4.4.13, 5.8.11): hardness 1.5,
  /// resistance 3.5, stone tier (L1457). Six facings as the Dispenser
  /// (R244). Its 3 by 3 grid, crafting, triggered state, and menu are not
  /// built (R244).
  Crafter,
  /// Hopper (Spec 4.4.12 (L1741), 5.11): hardness 3 and resistance 4.8, with
  /// the pickaxe (L1741, L2432). Its five slots, its facing down or to a
  /// side (L2282), and its item transfer are not built (R246).
  Hopper,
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
  /// Composter (L1741, L1747): hardness 0.6, axe. Its level 0 to 8 (L1520)
  /// is the fill. A farmer fills it and takes the bone meal at level 8
  /// (R575). The player can do neither, and the compost surface is not
  /// drawn (R231).
  Composter,
  /// Trial Spawner (L1741, L1751), in its waiting state only (R229). Its
  /// waves, rewards and other states are not built (R229).
  TrialSpawner,
  /// Vault (L1741, L1751), in its inactive state only (R229). Its key,
  /// unlocking and rewards are not built (R229).
  Vault,
  /// Bee Nest (L1741): hardness 0.3, axe (L1779), honey level 0 to 5
  /// (L1520). Bees, honey extraction, and the honey drop are not built
  /// (R232).
  BeeNest,
  /// Beehive (L1741): hardness 0.6, axe (L1779), honey level 0 to 5
  /// (L1520). Bees, honey extraction, and the honey drop are not built
  /// (R232).
  Beehive,
  /// Note Block (Spec 4.4.13 (L1747), L2163): hardness 0.8, axe (L2433).
  /// Its note pitch, instrument, and redstone play are not built (R233).
  NoteBlock,
  /// Jukebox (Spec 4.4.13 (L1747), L1779, L2833): axe (L2433). Its disc
  /// playing and the disc drop are not built (R233).
  Jukebox,
  /// Smithing Table (Spec 4.4.13 (L1747), L2833): axe (L2433). Its upgrade
  /// screen is not built (R233).
  SmithingTable,
  /// Fletching Table (Spec 4.4.13 (L1747), L2833): axe (L2433). Its
  /// trading screen is not built (R233).
  FletchingTable,
  /// Cartography Table (Spec 4.4.13 (L1747), L2833): axe (L2433). Its map
  /// screen is not built (R233).
  CartographyTable,
  /// Loom (Spec 4.4.13 (L1747), L2833): axe (L2433). Its banner screen is
  /// not built (R233).
  Loom,
  /// Grindstone (Spec 4.4.13 (L1747), 7.8): hardness 2, resistance 6,
  /// pickaxe. Its repair and disenchant screen is not built (R233).
  Grindstone,
  /// Respawn Anchor (Spec 4.4.13 (L1747), L1459): diamond tier, charges 0
  /// to 4 (L1520), light by charge (L1725). Charging, the spawn point, and
  /// the explosion outside the Nether are not built (R240).
  RespawnAnchor,
  /// Enchanting Table (Spec 4.4.13 (L1747), L1716, L1733, L1564): hardness
  /// 5 and resistance 1200 with the pickaxe, 12 high, light 7. Its menu
  /// opens with its bookshelf power (R334); its enchanting offers are
  /// built in `haiku_items` (R333), and the clue font is not (R244).
  EnchantingTable,
  /// Cauldron (Spec 4.4.10 (L1716), 4.4.12 (L1741), 4.4.13 (L1747)):
  /// hardness 2 and resistance 2 with the pickaxe (L1716, L2432). Its
  /// four walls and floor are APPROX (R245). Its level 1 to 3, filling,
  /// buckets, and the water, lava, and powder snow forms are not built
  /// (R245).
  Cauldron,
  /// Brewing Stand (Spec 4.4.12 (L1741), 4.4.13 (L1747), 7.6): hardness
  /// 0.5 with the pickaxe (L1741, L2432), light 1 (L1735), a base and a
  /// rod (L1564). Brewing, the bottle states, and the menu are not built
  /// (R245).
  BrewingStand,
  /// Lectern (Spec 4.4.12 (L1741), 4.4.13 (L1747), L2433): hardness 2.5 and
  /// the axe (L2433). Its book and page states and its redstone pulse are
  /// not built (R246).
  Lectern,
  // catalog/blocks/decorative_and_misc.rs (4.4.14)
  /// Bookshelf (L1751).
  Bookshelf,
  /// Chiseled Bookshelf (L1741, L1751): hardness 1.5, axe (L1779), six slot
  /// flags (L1518). Its menu, item storage, and redstone reading are not
  /// built (R239).
  ChiseledBookshelf,
  /// Cake (L1564, L2853): bites 0 to 6 (L1520). Eating it is not built
  /// (R239).
  Cake,
  /// Flower Pot (L1741, L1754): an empty pot, instant break. Potting a
  /// plant is not built (R239).
  FlowerPot,
  /// Target (Spec 4.4.14 (L1751), 5.8.6): hardness 0.5, hoe (L1780). Its
  /// projectile signal is not built (R233).
  Target,
  /// Hay Bale (L1751).
  HayBale,
  /// Honeycomb Block (L1751).
  HoneycombBlock,
  /// Ladder (L1751).
  Ladder,
  /// Scaffolding (L1751, L1494, L1862): hardness 0, climbable, and washed
  /// away by flowing water. Its fall when unsupported is not built (R230).
  Scaffolding,
  /// Cobweb (L1751).
  Cobweb,
  /// TNT (L1751).
  Tnt,
  /// Sponge, dry (Spec 4.4.14 (L1751), 5.13.1 (L2310)). Water absorption
  /// is a mechanic that is not implemented.
  Sponge,
  /// Wet Sponge (Spec 4.4.14 (L1751), 5.13.1 (L2310)). Drying is a
  /// mechanic that is not implemented.
  WetSponge,
  /// Dried Kelp Block (Spec 4.4.14 (L1751), 7.2.3 (L2843)).
  DriedKelpBlock,
  /// Spawner (Spec 4.4.14 (L1751)). Its block entity makes it work (R540,
  /// R578).
  Spawner,
  /// Observer (Spec 4.4.14 (L1751), 5.8.3): hardness 3 / 3, six facings
  /// (APPROX, R234). Its change detection and 2 tick pulse are not built
  /// (R234).
  Observer,
  /// Bone Block, an axis block (Spec 4.4.14 (L1751), L1586).
  BoneBlock,
  /// Creaking Heart, an axis block in its dormant form (Spec 4.4.14
  /// (L1751), L1541, L1779). The uprooted and awake states are not built,
  /// and neither is the creaking mob it wakes (R227).
  CreakingHeart,
  /// Sculk Catalyst (Spec 4.4.14 (L1752), 4.6.1 (L1780), L1734): a cube of
  /// hardness 3 that gives light 6 (R228). When something dies near it, it
  /// blooms, and sculk grows from there (R679).
  SculkCatalyst,
  /// Sculk Shrieker (Spec 4.4.14 (L1752), 4.6.1 (L1780)): a cube of
  /// hardness 3. Its shriek and the Warden it summons are not built (R228).
  SculkShrieker,
  /// Sculk Sensor (Spec 4.4.14 (L1752), 4.6.1 (L1780), 5.8.8): a low block
  /// that listens for vibrations. It stays inactive: the listening, the
  /// light of 1 when active, and the cooldown are not built (R228).
  SculkSensor,
  /// Calibrated Sculk Sensor (Spec 4.4.14 (L1752), 5.8.8): a sensor that
  /// listens within 16 blocks. It stays inactive, as the Sculk Sensor does
  /// (R228).
  CalibratedSculkSensor,
  /// Moss Block (Spec 4.4.14 (L1752), 4.6.1 (L1780)). Growing bone meal
  /// onto it is not built.
  MossBlock,
  /// Amethyst Block (Spec 4.4.1 (L1590), 4.6.1 (L1782)).
  AmethystBlock,
  /// Budding Amethyst (Spec 4.4.1 (L1590)). Its buds are not built, so it
  /// never grows one (R220).
  BuddingAmethyst,
  /// Rooted Dirt (Spec 4.4.3 (L1606), 4.6.1 (L1781)). The Hanging Roots
  /// drop of its tool conversion (L1794) is not built.
  RootedDirt,
  /// Tinted Glass, a glass that blocks light (Spec 4.4.8 (L1696)).
  TintedGlass,
  /// Soul Soil (Spec 4.4.3 (L1610), 4.6.1 (L1781)).
  SoulSoil,
  /// Pale Moss Block (Spec 4.4.14 (L1493), 4.6.1 (L1780)).
  PaleMossBlock,
  /// Moss Carpet (Spec 4.4.14 (L1558), 4.6.1 (L1780)).
  MossCarpet,
  /// Pale Moss Carpet (Spec 4.4.14 (L1493), 4.6.1 (L1780)). Its side
  /// connections are not built, as for Moss Carpet (R222).
  PaleMossCarpet,
  /// Sculk (Spec 4.4.14 (L1752), 4.6.1 (L1780)). It gives 1 experience
  /// and no item (R675), and a Sculk Catalyst spreads it (R679).
  Sculk,
  /// Hanging Roots (Spec 4.4.7 (L1687), 4.6.1 (L1792)). Hangs from the
  /// block above (R224).
  HangingRoots,
  /// Pale Hanging Moss (Spec 4.4.14 (L1493), L2048). Hangs from the block
  /// above (R224).
  PaleHangingMoss,
  /// Spore Blossom (Spec 4.4.7 (L1687), L2045). Hangs from the block above
  /// (R224).
  SporeBlossom,
  /// Amethyst Cluster (Spec 4.4.1 (L1590)). Stands on the block below, as a
  /// floor crystal (R224, APPROX).
  AmethystCluster,
  /// Large Amethyst Bud (Spec 4.4.1 (L1590)). Stands on the block below
  /// (R224, APPROX).
  LargeAmethystBud,
  /// Medium Amethyst Bud (Spec 4.4.1 (L1590)). Stands on the block below
  /// (R224, APPROX).
  MediumAmethystBud,
  /// Small Amethyst Bud (Spec 4.4.1 (L1590)). Stands on the block below
  /// (R224, APPROX).
  SmallAmethystBud,
  /// Pink Petals (Spec 4.4.7 (L1685), L1492): a flower bed of 1 to 4 petals
  /// (R225).
  PinkPetals,
  /// Open Eyeblossom (Spec 4.4.7 (L1685)): the night form of the small
  /// flower. Opening and closing with the time of day is not built (R225).
  OpenEyeblossom,
  /// Closed Eyeblossom (Spec 4.4.7 (L1685)): the day form (R225).
  ClosedEyeblossom,
  /// Glow Lichen (Spec 4.4.7 (L1687), L1491): a light of 7 that attaches to
  /// a solid face (R225).
  GlowLichen,
  /// Resin Clump (Spec 4.4.1 (L1588)): a multi-face bit that attaches to a
  /// solid face (R225).
  ResinClump,
  /// Sculk Vein (Spec 4.4.14 (L1752)): a multi-face sculk bit that attaches
  /// to solid faces on any of the six sides of its cell (R680). It grows
  /// round the sculk that a Sculk Catalyst spreads (R679).
  SculkVein,
  /// Shelf Mushroom (Spec 4.4.7 (L1687), L1669): a plant of hardness 0 that
  /// grows on poplar logs (L817, L819). The spec names no face, so it
  /// attaches to its four sides only, never its top (R226, APPROX). Growth
  /// and poplar placement are not built.
  ShelfMushroom,
  /// Red Shrub (Spec 4.4.7 (L1687), 4.4.7 (L1492)).
  RedShrub,
  /// Reinforced Deepslate (Spec 4.4.1 (L1579), 4.4.16 (L1763)).
  ReinforcedDeepslate,
  /// Heavy Core (Spec 4.4.1 (L1591), L1478). It is pushed and pulled by the
  /// piston rules (R309), and was a plain cube before them (R220).
  HeavyCore,
  /// Barrier (Spec 4.4.16 (L1763)).
  Barrier,
  /// Nether Wart Block (L1759). Hoe speeds mining (L1780); the hoe is
  /// not a drop gate. APPROX: the recipe input is not named, so 9 Nether
  /// Wart is assumed. Slow-sliding friction (L3804) is not built.
  NetherWartBlock,
  /// Warped Wart Block (L1759); hoe speeds mining (L1780). The spec
  /// names no recipe or other mechanic for it.
  WarpedWartBlock,
  /// Shroomlight (L1759); light 15 (L1725), hoe speeds mining (L1780).
  /// Slow-sliding friction (L3804) is not built.
  Shroomlight,
  /// Live Tube Coral Block (L1753), pickaxe, 1.5 / 6. Drops its dead
  /// form, itself with Silk Touch (L1593; R675). Dying without adjacent
  /// water after a delay is R376 (coral.rs, APPROX delay).
  TubeCoralBlock,
  /// Live Brain Coral Block (L1753), pickaxe, 1.5 / 6. Drops its dead
  /// form, itself with Silk Touch (L1593; R675). Dying without adjacent
  /// water after a delay is R376 (coral.rs, APPROX delay).
  BrainCoralBlock,
  /// Live Bubble Coral Block (L1753), pickaxe, 1.5 / 6. Drops its dead
  /// form, itself with Silk Touch (L1593; R675). Dying without adjacent
  /// water after a delay is R376 (coral.rs, APPROX delay).
  BubbleCoralBlock,
  /// Live Fire Coral Block (L1753), pickaxe, 1.5 / 6. Drops its dead
  /// form, itself with Silk Touch (L1593; R675). Dying without adjacent
  /// water after a delay is R376 (coral.rs, APPROX delay).
  FireCoralBlock,
  /// Live Horn Coral Block (L1753), pickaxe, 1.5 / 6. Drops its dead
  /// form, itself with Silk Touch (L1593; R675). Dying without adjacent
  /// water after a delay is R376 (coral.rs, APPROX delay).
  HornCoralBlock,
  /// End Rod (Spec 4.4.11 (L1726), L1564): light 14, six facings, a slim
  /// rod (R218). Hardness and resistance 0 are APPROX (the spec gives none).
  EndRod,
  /// Lodestone (Spec 4.4.13 (L1716, L1747)): pickaxe, 3.5 / 3.5. Immovable
  /// by pistons (L1716, R309).
  /// Compass tracking is not built (no compass item).
  Lodestone,
  /// Azalea (Spec 4.4.6 (L1679), 4.4.7 (L1683)): a plant on vegetation
  /// ground or clay. Its azalea tree is not built (no growth).
  Azalea,
  /// Flowering Azalea (Spec 4.4.6, 4.4.7): as Azalea (R218). Its plant
  /// texture is the flowering azalea's top file, APPROX (the pack has no
  /// plant file for it).
  FloweringAzalea,
  /// Crimson Fungus (Spec 4.4.7 (L1687), 4.4.15 (L1759)): a replaceable
  /// plant. Its ground is APPROX (nylium, netherrack, soul soil, or
  /// vegetation ground); the spec gives none. Growth into a huge fungus is
  /// not built.
  CrimsonFungus,
  /// Warped Fungus (Spec 4.4.7, 4.4.15): as Crimson Fungus (R218).
  WarpedFungus,
  /// Crimson Roots (Spec 4.4.7 (L1687, L1683)): a replaceable plant, with
  /// the Crimson Fungus ground rule (APPROX, R218).
  CrimsonRoots,
  /// Warped Roots (Spec 4.4.7 (L1687, L1683)): as Crimson Roots (R218).
  WarpedRoots,
  /// Nether Sprouts (Spec 4.4.7 (L1687), named "Sprouts" there): a
  /// replaceable plant, with the Crimson Fungus ground rule (APPROX, R218).
  NetherSprouts,
  /// Dragon Egg (Spec 4.1.7 (L1504, L1982), L1735): light 1 (L1735), and it
  /// falls when unsupported through the built fall rule (R240). APPROX: a
  /// plain cube, as the egg shape is not built. Teleporting on click and
  /// hatching are not built (R240).
  DragonEgg,
  /// Campfire (Spec 4.4.12 (L1741), 4.4.11 (L1725)): hardness 2 and
  /// resistance 2 (L1741), the axe (L1779), light 15 while lit (L1725), and
  /// two Charcoal dropped (L1741). Lighting and extinguishing, cooking,
  /// fuel, the signal fire flag, and the contact damage are not built
  /// (R253). Its shape is a low box (APPROX, R253).
  Campfire,
  /// Soul Campfire (Spec 4.4.11 (L1730), 4.4.12, L1779): the Campfire's
  /// kind with light 10 while lit (L1730), contact damage 2 (L2060, L2325),
  /// which is not built (R253). Its hardness and drop are APPROX (R253).
  SoulCampfire,
  /// Decorated Pot (Spec 4.4.12 (L1741), 6.10.2): hardness and resistance 0
  /// (L1741), and it drops itself (L1741), to a tool its 4 bricks (L2758;
  /// R675). Its sherds and its contents are not built (R253). Its shape is
  /// a box (APPROX, R253).
  DecoratedPot,
  /// Dried Ghast (Spec 4.4.7 (L1687), L1520): a hydration state 0 to 3
  /// (L1520, L1687). Its rules are inferred (L1810). Becoming a ghast and
  /// the hydration change in water are not built (R253). It is a cube
  /// (APPROX, R253).
  DriedGhast,
  // catalog/blocks/metal_and_copper.rs (4.4.10), appended by R258
  /// Beacon (Spec 4.4.10 (L1716), 4.4.13 (L1747)): hardness 3 and
  /// resistance 3 (L1716), light 15 (L1725). A full cube, translucent
  /// with opacity 0 (APPROX, R258). Its pyramid check, beam, menu, and
  /// status effects are not built (R258).
  Beacon,
  /// Conduit (Spec 4.4.10 (L1716), 4.4.11 (L1725)): hardness 3 and
  /// resistance 3 (L1716), light 15 (L1725). A full cube, translucent
  /// with opacity 0 (APPROX, R258). Its frame check, activation, and
  /// effects are not built (R258).
  Conduit,
  /// Redstone Wire (Spec 5.7.1 (L2121), 5.7.2 (L2125), L1565, L1533): a
  /// flat dot with no collision, power 0 to 15 and four connections
  /// (R300). Hardness and resistance 0 (APPROX: the spec names the dust
  /// without a value, L1751). Its connection lines are not drawn, and the
  /// Redstone Dust item does not place it (gaps, R300).
  RedstoneWire,
  /// Lever (Spec 4.4.14 (L1751), 5.7.2 (L2134)): hardness 0.5 (L1751), no
  /// tool named, and power 15 while on (L2134). Mounted on a floor, wall,
  /// or ceiling (`PropertySpec::SWITCH`, R301). Its picture is the pack's
  /// lever file (R301). Toggled by a use (R301); the wind charge and
  /// explosion toggles are gaps (R301).
  Lever,
  /// Stone Button (Spec 4.4.1 (L2432), 4.4.5 (L1663), 5.7.2 (L2135)):
  /// hardness 0.5 (L1663), power 15 while pressed for 20 ticks (L2135).
  /// Pressed by a use (R301); not pressed by arrows (L2135). Its picture
  /// is none in the pack (APPROX colour, R301).
  StoneButton,
  /// Polished Blackstone Button (Spec 4.4.1 (L2432), 5.7.2 (L2135)): as the
  /// Stone Button. Its 20 tick hold is inferred from the stone type (L2345).
  /// Its picture is none in the pack (APPROX colour, R301).
  PolishedBlackstoneButton,
  /// Wooden Button of one wood (Spec 4.4.5 (L1650, L1663), 5.7.2 (L2136)):
  /// hardness 0.5 (L1663), power 15 while pressed for 30 ticks (L2136).
  /// Pressed by a use (R301); arrows are a gap (R301). Its picture is none
  /// in the pack (APPROX colour, R301).
  WoodButton(WoodType),
  /// Stone Pressure Plate (Spec 4.4.5 (L1665), 5.7.2 (L2137)): hardness
  /// 0.5 (L1665), power 15 while a living creature is on it, held 20 ticks
  /// after the last one leaves (L2137). Living mobs and players only
  /// (L1665). Its picture is none in the pack (APPROX colour, R302).
  StonePressurePlate,
  /// Polished Blackstone Pressure Plate (Spec 4.4.1 (L2432), 5.7.2
  /// (L2137)): as the Stone Pressure Plate, the stone family the spec names
  /// with it. Its picture is none in the pack (APPROX colour, R302).
  PolishedBlackstonePressurePlate,
  /// Wooden Pressure Plate of one wood (Spec 4.4.5 (L1650, L1665), 5.7.2
  /// (L2138)): hardness 0.5 (L1650), power 15 while any entity is on it,
  /// items and projectiles included (L2138), held 20 ticks (L2138). Its
  /// picture is none in the pack (APPROX colour, R302).
  WoodPressurePlate(WoodType),
  /// Light Weighted Pressure Plate, the gold plate (Spec 5.7.2 (L2139),
  /// L1665): power is the entity count, capped at 15, held 10 ticks
  /// (L2139). Its picture is none in the pack (APPROX colour, R302).
  LightWeightedPressurePlate,
  /// Heavy Weighted Pressure Plate, the iron plate (Spec 5.7.2 (L2140),
  /// L1665): power is the entity count, capped at 150 and scaled to 15,
  /// held 10 ticks (L2140). Its picture is none in the pack (APPROX
  /// colour, R302).
  HeavyWeightedPressurePlate,
  /// Repeater (Spec 5.7.2 (L2143), 5.8.4 (L2196 to L2201); R304): a diode
  /// with a delay setting of 1 to 4, each step 2 ticks (L2198), that
  /// restores a full 15 to the block in front of it. A use cycles the
  /// setting. Its `Powered` state is its output. Its picture is the pack's
  /// `repeater` file, or `repeater_on` while powered (R304).
  Repeater,
  /// Comparator (Spec 5.7.2 (L2144), 5.8.2 (L2185 to L2190); R304): a diode
  /// with a compare or subtract mode and a delay of 2 ticks (L2190). Its
  /// `Power` is the output, 0 to 15, and its `Powered` state is set while
  /// the output is above 0. Its picture is the pack's `comparator` file, or
  /// `comparator_on` while powered (R304).
  Comparator,
  /// Daylight Detector (Spec 5.7.2 (L2146), 5.8.5 (L2202 to L2206); R306):
  /// a cube whose `Power` is its output, 0 to 15, the cosine of the sun's
  /// angle times the sky light, or 15 minus that when `Inverted` (L2205).
  /// It is updated every 20 ticks (L2206). Its pictures are the pack's
  /// `daylight_detector_top` and `daylight_detector_side`, and its
  /// `daylight_detector_inverted_top` on the top while inverted (R306).
  DaylightDetector,
  /// Piston (Spec 5.9 (L2252 to L2270), 5.9.1 (L2256); R309): a block with
  /// six facings and an `Extended` state. It extends when powered and
  /// pushes the line in front of it. Its hardness is APPROX (R309).
  Piston,
  /// Sticky Piston (Spec 5.9.1 (L2256); R309): a Piston that also pulls
  /// back the block in front of its head when it retracts.
  StickyPiston,
  /// Piston Head (Spec 5.9.2 (L2265); R309): the arm of an extended
  /// piston, with its `PistonType` (L1535). It goes when its base goes.
  PistonHead,
  /// Rail (Spec 5.12.1 (L2294), 4.4.14 (L1751); R310): a rail that curves
  /// and slopes, with its `RailShape` (L1534). It is washed away by fluids
  /// (L1862, L2299). Its pictures are the pack's `rail` and `rail_corner`.
  Rail,
  /// Powered Rail (Spec 5.12.1 (L2295), 5.7.3 (L2167); R310): a rail that
  /// boosts a cart while powered. It is powered by a signal, or by another
  /// powered rail within 8 rails in a line (L2295).
  PoweredRail,
  /// Detector Rail (Spec 5.12.1 (L2296), 5.7.2 (L2150); R310): outputs 15
  /// while a cart is on it. No cart exists, so its `Powered` flag is never
  /// set (gap, R310).
  DetectorRail,
  /// Activator Rail (Spec 5.12.1 (L2297), 5.7.3 (L2167); R310): powered like
  /// the Powered Rail; it activates carts that pass over it. No cart exists
  /// (gap, R310).
  ActivatorRail,
  /// Tripwire string (Spec 5.8.7 (L2216, L2217); R311): a thin line between
  /// two Tripwire Hooks, at most 41 strings long. Any entity that touches
  /// it powers its line; it rechecks every 10 ticks while powered (L2217).
  /// Shears disarm it (L2217). Its state holds the axis, `Powered`,
  /// `Disarmed`, and `Touched`. Hardness and resistance 0 (APPROX: the
  /// spec names the wire with no value, L1751). It drops one String
  /// (APPROX: the spec names no drop). It has no block item, as the string
  /// is placed by use (gap, R311).
  Tripwire,
  /// Tripwire Hook (Spec 5.8.7 (L2218); R311): mounted on a face, facing
  /// along the line of its string. It outputs 15 while its line is powered,
  /// and powers the block it is on (L2218). Hardness and resistance 0
  /// (APPROX: L1751 names it with no value). It drops itself (L1465).
  TripwireHook,
  /// Wooden Door of one wood (Spec 4.4.5 (L1650, L1655), 4.4.1 (L2432),
  /// 5.7.2 (L2162)): two blocks tall as one kind, with the `DoubleBlockHalf`
  /// state for its lower and upper halves (L1525, R372). Hardness and
  /// resistance 3 (L1650). Opened by a use, by power, and by a wind burst
  /// (L1655, L2085; R372). Its picture is built in (R372 gap).
  WoodDoor(WoodType),
  /// Iron Door (Spec 4.4.10 (L1716), 4.4.1 (L2432), 5.7.2 (L2162)): as the
  /// wooden door, with hardness and resistance 5 (L1716). Opened only by
  /// power, never by a use (L1655; R372). Its picture is built in (R372
  /// gap). Any tool drops it (L1716).
  IronDoor,
  /// Wooden Trapdoor of one wood (Spec 4.4.5 (L1650, L1657), 4.4.1 (L2432),
  /// 5.7.2 (L2162)): one cell with facing, half, open, powered, and
  /// waterlogged (L1657; R373). Hardness and resistance 3 (L1650). Opened
  /// by a use, by a wind burst, and by power (L1657, L2085, L2162; R373).
  /// Its picture is the pack's `<wood>_trapdoor.png`, bound by name.
  WoodTrapdoor(WoodType),
  /// Iron Trapdoor (Spec 4.4.10 (L1716), 4.4.1 (L2432), 5.7.2 (L2162)): as
  /// the wooden trapdoor, with hardness and resistance 5 (L1716). Opened
  /// only by power, never by a use (L1657; R373). A pickaxe is needed to
  /// drop it (L1716). Its picture is the pack's `iron_trapdoor.png`.
  IronTrapdoor,
  /// Standing Sign of one wood (Spec 4.4.5 (L1650, L1667), 4.6.2 (L1790),
  /// 6.1.2 (L2366)): a board on a post, with rotation 0 to 15 (L1667,
  /// L1520) and water (L1512). Hardness and resistance 1 (L1667). Its
  /// text, dye, and wax are gaps (R374). It is the item form of the sign,
  /// stacked to 16 (L2366), and the item places the wall form on a side.
  WoodSign(WoodType),
  /// Wall Sign of one wood (Spec 4.4.5 (L1650, L1667)): a board against the
  /// wall behind its facing, with water (L1512). It drops the Sign item
  /// (L1475; R374) and has no item of its own (R374).
  WoodWallSign(WoodType),
  /// Hanging Sign of one wood (Spec 4.4.5 (L1650, L1667), 6.1.2 (L2366)):
  /// hung from the ceiling, attached or chained (L1667), with water (L1512).
  /// Its item is stacked to 16 (L2366). Its text is a gap (R374).
  WoodHangingSign(WoodType),
  /// Wall Hanging Sign of one wood (Spec 4.4.5 (L1650, L1667)): a board
  /// against the wall behind its facing, with water (L1512). It drops the
  /// Hanging Sign item (L1475; R374) and has no item of its own (R374).
  WoodWallHangingSign(WoodType),
  /// Standing Banner of one dye colour (Spec 4.4.5 (L1650), 4.4.9 (L1710),
  /// 6.10.1 (L2737)): a board on a post, with rotation 0 to 15 (L1520).
  /// Hardness and resistance 1 (L1710). It is the banner item, stacked to 16
  /// (L2366). Its pattern layers are a gap (R375).
  Banner(DyeColor),
  /// Wall Banner of one dye colour (Spec 4.4.5 (L1650), 4.4.9 (L1710),
  /// 6.10.1 (L2737)): a board against the wall behind its facing. It has no
  /// item of its own and drops the Banner of its colour (L1475; R375).
  WallBanner(DyeColor),
  /// Live coral plant of one coral type (Spec 4.4.14 (L1753)). The name
  /// "Tube Coral" is APPROX, and it dies without water beside it (R376).
  CoralPlant(CoralKind),
  /// Dead coral plant of one coral type (L1753; R376). It needs no water,
  /// and it drops itself only with a pickaxe (L1753).
  DeadCoralPlant(CoralKind),
  /// Live coral fan on a solid top (L1753; R376). It dies without water.
  CoralFan(CoralKind),
  /// Dead coral fan on a solid top (L1753; R376). It needs no water.
  DeadCoralFan(CoralKind),
  /// Live coral wall fan on the wall behind its facing (L1753; R376). It
  /// has no item of its own and drops the Coral Fan of its type.
  CoralWallFan(CoralKind),
  /// Dead coral wall fan (L1753; R376). It drops the Dead Coral Fan of its
  /// type, and only with a pickaxe.
  DeadCoralWallFan(CoralKind),
  /// A flower pot holding one plant (Spec 4.4.14 (L1741, L1754); R377).
  /// It has no item of its own and drops the pot and the plant. The set
  /// of pottable plants is APPROX (`PottedPlant`).
  Potted(PottedPlant),
  // catalog/blocks/stronghold.rs (R528; stronghold spec 4, 6, 8.6, 10,
  // 14.1)
  /// Warded Stone Bricks (stronghold spec 8.6, 14.1; R528): the perimeter
  /// and cores of the stronghold in the look of Stone Bricks. Unbreakable
  /// (hardness -1, resistance 3,600,000, as Bedrock), never moved by a
  /// piston, no drop, no item.
  WardedStoneBricks,
  /// Warded Mossy Stone Bricks (spec 14.1; R528): as Warded Stone Bricks,
  /// in the look of Mossy Stone Bricks.
  WardedMossyStoneBricks,
  /// Warded Cracked Stone Bricks (spec 14.1; R528): as Warded Stone
  /// Bricks, in the look of Cracked Stone Bricks.
  WardedCrackedStoneBricks,
  /// Warded Deepslate Bricks (spec 14.1; R528): as Warded Stone Bricks,
  /// in the look of Deepslate Bricks.
  WardedDeepslateBricks,
  /// Warded Cracked Deepslate Bricks (spec 14.1; R528): as Warded Stone
  /// Bricks, in the look of Cracked Deepslate Bricks.
  WardedCrackedDeepslateBricks,
  /// Warded Stone Brick Stairs (spec 14.1; R528): the stairs of Warded
  /// Stone Bricks, with the shapes and properties of Stone Brick Stairs.
  WardedStoneBrickStairs,
  /// Warded Deepslate Brick Stairs (spec 14.1; R528): the stairs of
  /// Warded Deepslate Bricks, with the shapes and properties of the
  /// stairs of any rock.
  WardedDeepslateBrickStairs,
  /// Warded Obsidian (spec 8.6; R528): unbreakable, in the look of
  /// Obsidian. Not the Obsidian of a Nether portal frame.
  WardedObsidian,
  /// Warded Grate (spec 8.6; R528): the see-through grating that crosses
  /// the Well at every level. A full cube that is unbreakable, with
  /// opacity 0 and the cutout layer, in the look of the Copper Grate.
  WardedGrate,
  /// Ward (spec 4, 8.4; R528): the barrier that later code lets a player
  /// pass only when he holds a named credit. A full unbreakable cube that
  /// is see-through and gives light 7 (APPROX), in a purple glass look.
  Ward,
  /// Brazier (spec 14.1; R528): the fire that never goes out. It has the
  /// `Lit` state, off by default, and gives light 15 only while lit. No
  /// rule puts a lit brazier out.
  Brazier,
  /// Pedestal (spec 4, 6.1; R528): holds one item floating above it. A
  /// base, a shaft, and a top plate whose top is the full height of the
  /// cell. Quartz grade: hardness like Quartz Block.
  Pedestal,
  /// Keystone Pedestal (spec 4, 6.1, 6.2; R528): the pedestal of the
  /// ritual's centre, of a costlier material, with the Pedestal's shape.
  KeystonePedestal,
  /// Provision Chest (spec 4, 10.2; R528): the chest of a staging hall
  /// that shows each player his own contents. Unbreakable, no item. Only
  /// the block exists here; its behaviour is later work.
  ProvisionChest,
  /// Warded Lamp (R531): the lamp of the stronghold's halls. An
  /// unbreakable full cube in the look of the Redstone Lamp, with the
  /// `Lit` state, off by default, and light 15 only while lit. Generation
  /// writes it lit in the safe parts; the arenas hold it unlit, for the
  /// code that lights it when an arena is won (design 8.3, 14.1).
  WardedLamp,
  // catalog/blocks/great_ship.rs (R600; end ship design 7.1)
  /// Ship Lamp (R600, APPROX): the lamp of the great End ship, dark until
  /// she awakes. An unbreakable full cube with the `Lit` state, off by
  /// default, and light 15 only while lit. No item.
  ShipLamp,
  /// Wing Loom (R600, APPROX): the machine aboard the great End ship that
  /// makes Elytras out of Chorus Fruit. An unbreakable full cube whose
  /// `HorizontalFacing` is the side toward the room; `Lit` while it works.
  /// No item. Only the block exists here; its work is R601.
  WingLoom,
  /// Wing Mount (R600, APPROX): the hook on the wall behind it from which
  /// the great pair of wings hangs. Unbreakable, without collision, with
  /// an outline that a use can find. No item.
  WingMount,
  /// Helm (R600, APPROX): the wheel on the bridge of the great End ship.
  /// Its `HorizontalFacing` is the side of the one who steers.
  /// Unbreakable, no item. Steering is not built.
  Helm,
  /// Wing Gate (R632, APPROX): one of the nine cells of a gate of two
  /// leaves with a pair of wings over the whole of it. `Open` it lets
  /// everything through, and `Lit` it is awake and its lines glow.
  /// Unbreakable, no item, and no hand opens it.
  WingGate,
  // catalog/blocks/tally_gate.rs (R695; docs/challenge_gates_design.md, 8)
  /// Tally Gate (R695, APPROX): one of the twelve cells of a gate before a
  /// challenge room of a stronghold, whose level its `Marks` are. `Open` it
  /// lets everything through. Unbreakable, no item, and no hand opens it.
  TallyGate,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockKind {
  /// The 15 kinds of the stronghold rows (R528, R531), in catalog order.
  pub const STRONGHOLD: [BlockKind; 15] = [
    BlockKind::WardedStoneBricks,
    BlockKind::WardedMossyStoneBricks,
    BlockKind::WardedCrackedStoneBricks,
    BlockKind::WardedDeepslateBricks,
    BlockKind::WardedCrackedDeepslateBricks,
    BlockKind::WardedStoneBrickStairs,
    BlockKind::WardedDeepslateBrickStairs,
    BlockKind::WardedObsidian,
    BlockKind::WardedGrate,
    BlockKind::Ward,
    BlockKind::Brazier,
    BlockKind::Pedestal,
    BlockKind::KeystonePedestal,
    BlockKind::ProvisionChest,
    BlockKind::WardedLamp,
  ];

  /// The five kinds of the great End ship (R600, R632), in catalog order.
  pub const GREAT_SHIP: [BlockKind; 5] = [
    BlockKind::ShipLamp,
    BlockKind::WingLoom,
    BlockKind::WingMount,
    BlockKind::Helm,
    BlockKind::WingGate,
  ];

  /// Whether this kind is a stronghold block that no tool or blast
  /// breaks: the warded masonry, stairs and obsidian, the Warded Grate,
  /// the Ward, the Provision Chest (R528), the Warded Lamp (R531) and the
  /// Tally Gate (R695). Hardness -1 and resistance
  /// 3,600,000, as Bedrock.
  pub fn is_stronghold_unbreakable(self) -> bool {
    matches!(
      self,
      BlockKind::WardedStoneBricks
        | BlockKind::WardedMossyStoneBricks
        | BlockKind::WardedCrackedStoneBricks
        | BlockKind::WardedDeepslateBricks
        | BlockKind::WardedCrackedDeepslateBricks
        | BlockKind::WardedStoneBrickStairs
        | BlockKind::WardedDeepslateBrickStairs
        | BlockKind::WardedObsidian
        | BlockKind::WardedGrate
        | BlockKind::Ward
        | BlockKind::ProvisionChest
        | BlockKind::WardedLamp
        | BlockKind::TallyGate
    )
  }

  /// Whether this kind is a button: a Stone, Polished Blackstone, or
  /// wooden button (L1663, R301).
  pub fn is_button(self) -> bool {
    matches!(
      self,
      BlockKind::StoneButton
        | BlockKind::PolishedBlackstoneButton
        | BlockKind::WoodButton(_)
    )
  }

  /// Whether this kind is a switch a use toggles or presses: the Lever
  /// or any button (L2134, L2135, L2136; R301).
  pub fn is_switch(self) -> bool {
    self == BlockKind::Lever || self.is_button()
  }

  /// Whether this kind is a pressure plate: a stone, polished blackstone,
  /// wooden, or weighted plate (L2137 to L2140; R302).
  pub fn is_pressure_plate(self) -> bool {
    matches!(
      self,
      BlockKind::StonePressurePlate
        | BlockKind::PolishedBlackstonePressurePlate
        | BlockKind::WoodPressurePlate(_)
        | BlockKind::LightWeightedPressurePlate
        | BlockKind::HeavyWeightedPressurePlate
    )
  }

  /// Whether this kind is a Redstone Torch, standing or on a wall (L2142,
  /// R303).
  pub fn is_redstone_torch(self) -> bool {
    matches!(
      self,
      BlockKind::RedstoneTorch | BlockKind::RedstoneWallTorch
    )
  }

  /// Whether this kind is a diode: a Repeater or a Comparator, which give
  /// their output to the block in front of them only (L2143, L2144; R304).
  pub fn is_diode(self) -> bool {
    matches!(self, BlockKind::Repeater | BlockKind::Comparator)
  }

  /// Whether this kind is triggered by power: a Dispenser, a Dropper, or a
  /// Crafter, which act once per rising signal (L2271 to L2274, L2241;
  /// R307).
  pub fn is_triggered_block(self) -> bool {
    matches!(
      self,
      BlockKind::Dispenser | BlockKind::Dropper | BlockKind::Crafter
    )
  }

  /// Whether this kind is a weighted plate, whose power is the entity
  /// count (L2139, L2140; R302).
  pub fn is_weighted_plate(self) -> bool {
    matches!(
      self,
      BlockKind::LightWeightedPressurePlate
        | BlockKind::HeavyWeightedPressurePlate
    )
  }

  /// Whether this kind is pressed by living creatures only: the Stone and
  /// Polished Blackstone plates (L2137, L1665; R302).
  pub fn is_living_only_plate(self) -> bool {
    matches!(
      self,
      BlockKind::StonePressurePlate
        | BlockKind::PolishedBlackstonePressurePlate
    )
  }

  /// Whether this kind is a chest: the Chest, the Trapped Chest, or a
  /// Copper Chest in any stage (L1741, L1718; R242). Chests pair only with
  /// a chest of their own kind.
  pub fn is_chest(self) -> bool {
    matches!(
      self,
      BlockKind::Chest | BlockKind::TrappedChest | BlockKind::CopperChest(_)
    )
  }

  /// Whether this kind is a shulker box: the plain Shulker Box or a dyed
  /// one in any colour (L1741; R247). Shulker boxes keep their contents
  /// when broken (Spec 4.4.12).
  pub fn is_shulker_box(self) -> bool {
    matches!(self, BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_))
  }

  /// Whether this kind is a piston: a Piston or a Sticky Piston (L2252;
  /// R309).
  pub fn is_piston(self) -> bool {
    matches!(self, BlockKind::Piston | BlockKind::StickyPiston)
  }

  /// Whether a push can never move this kind, by its kind alone (L1476,
  /// L2265; R309): Obsidian, Crying Obsidian, the three Anvils, a Barrier,
  /// a Grindstone, a Respawn Anchor, a Lodestone, Reinforced Deepslate, a
  /// Nether Portal, an End Portal (R392), a Piston Head, and the
  /// unbreakable stronghold blocks (R528). Hardness below
  /// 0, block data, and an extended base are tested by the world (R309).
  pub fn is_piston_immovable(self) -> bool {
    matches!(
      self,
      BlockKind::Obsidian
        | BlockKind::CryingObsidian
        | BlockKind::Anvil
        | BlockKind::ChippedAnvil
        | BlockKind::DamagedAnvil
        | BlockKind::Barrier
        | BlockKind::Grindstone
        | BlockKind::RespawnAnchor
        | BlockKind::Lodestone
        | BlockKind::ReinforcedDeepslate
        | BlockKind::NetherPortal
        | BlockKind::EndPortal
        | BlockKind::PistonHead
    ) || self.is_stronghold_unbreakable()
  }

  /// Whether this kind is a power-driven block that R305 builds: the
  /// Redstone Lamp, a Copper Bulb in any stage, the Note Block, or TNT
  /// (L2161, L2163, L2168, L2169), and the pistons (L2256; R309). A full
  /// cube of these takes the power a cube carries (L2124). The doors
  /// join them (L2162; R372), and so do the trapdoors (L2162; R373), the
  /// copper doors and trapdoors too (L2162; R420), the Bell (L2173; R576),
  /// and the fence gates (L2162; R625).
  pub fn is_power_consumer(self) -> bool {
    matches!(
      self,
      BlockKind::RedstoneLamp
        | BlockKind::CopperBulb(_)
        | BlockKind::NoteBlock
        | BlockKind::Tnt
        | BlockKind::Piston
        | BlockKind::StickyPiston
        | BlockKind::WoodDoor(_)
        | BlockKind::IronDoor
        | BlockKind::CopperDoor(_)
        | BlockKind::WaxedCopperDoor(_)
        | BlockKind::WoodTrapdoor(_)
        | BlockKind::IronTrapdoor
        | BlockKind::CopperTrapdoor(_)
        | BlockKind::WaxedCopperTrapdoor(_)
        | BlockKind::Bell
        | BlockKind::FenceGate(_)
    )
  }

  /// Whether this kind is a rail: a Rail, a Powered Rail, a Detector Rail,
  /// or an Activator Rail (L1751, L2288; R310).
  pub fn is_rail(self) -> bool {
    matches!(
      self,
      BlockKind::Rail
        | BlockKind::PoweredRail
        | BlockKind::DetectorRail
        | BlockKind::ActivatorRail
    )
  }

  /// Whether this kind is a rail whose `Powered` flag the signal sets: a
  /// Powered Rail or an Activator Rail (L2167, L2295, L2297; R310). Such a
  /// rail is powered by a signal or by a rail of its own kind in a chain.
  pub fn is_chain_rail(self) -> bool {
    matches!(self, BlockKind::PoweredRail | BlockKind::ActivatorRail)
  }

  /// Whether this kind is a Detector Rail, the one rail that gives power
  /// (L2150, L2296; R310).
  pub fn is_detector_rail(self) -> bool {
    self == BlockKind::DetectorRail
  }

  /// Whether this kind is a door: a wooden door of any wood, the Iron
  /// Door, or a copper door of either family in any stage (L1655, L2849;
  /// R372, R420, R423).
  pub fn is_door(self) -> bool {
    self.is_wood_door()
      || self == BlockKind::IronDoor
      || self.is_copper_door()
  }

  /// Whether this kind is a wooden door, which a use, a wind burst, or
  /// power opens (L1655, L2085; R372).
  pub fn is_wood_door(self) -> bool {
    matches!(self, BlockKind::WoodDoor(_))
  }

  /// Whether this kind is a Copper Door or a Waxed Copper Door, in any
  /// stage (L1718, L2849; R420, R423).
  pub fn is_copper_door(self) -> bool {
    matches!(
      self,
      BlockKind::CopperDoor(_) | BlockKind::WaxedCopperDoor(_)
    )
  }

  /// Whether this kind is a Waxed Copper Door in any stage (L2849; R423).
  pub fn is_waxed_copper_door(self) -> bool {
    matches!(self, BlockKind::WaxedCopperDoor(_))
  }

  /// Whether a use toggles this kind: a wooden door or a copper door
  /// (L1655; R372, R420, R423). The Iron Door takes no use.
  pub fn is_hand_door(self) -> bool {
    self.is_wood_door() || self.is_copper_door()
  }

  /// Whether this kind is a trapdoor: a wooden trapdoor of any wood, the
  /// Iron Trapdoor, or a copper trapdoor of either family in any stage
  /// (L1657, L2849; R373, R420, R423).
  pub fn is_trapdoor(self) -> bool {
    self.is_wood_trapdoor()
      || self == BlockKind::IronTrapdoor
      || self.is_copper_trapdoor()
  }

  /// Whether this kind is a wooden trapdoor, which a use, a wind burst, or
  /// power opens (L1657, L2085, L2162; R373).
  pub fn is_wood_trapdoor(self) -> bool {
    matches!(self, BlockKind::WoodTrapdoor(_))
  }

  /// Whether this kind is a Copper Trapdoor or a Waxed Copper Trapdoor, in
  /// any stage (L1718, L2849; R420, R423).
  pub fn is_copper_trapdoor(self) -> bool {
    matches!(
      self,
      BlockKind::CopperTrapdoor(_) | BlockKind::WaxedCopperTrapdoor(_)
    )
  }

  /// Whether this kind is a Waxed Copper Trapdoor in any stage (L2849;
  /// R423).
  pub fn is_waxed_copper_trapdoor(self) -> bool {
    matches!(self, BlockKind::WaxedCopperTrapdoor(_))
  }

  /// Whether a use toggles this kind: a wooden trapdoor or a copper
  /// trapdoor (L1657; R373, R420, R423). The Iron Trapdoor takes no use.
  pub fn is_hand_trapdoor(self) -> bool {
    self.is_wood_trapdoor() || self.is_copper_trapdoor()
  }

  /// Whether this kind is a sign: a standing or wall sign, or a hanging
  /// sign or wall hanging sign, of any wood (L1667; R374).
  pub fn is_sign(self) -> bool {
    matches!(
      self,
      BlockKind::WoodSign(_)
        | BlockKind::WoodWallSign(_)
        | BlockKind::WoodHangingSign(_)
        | BlockKind::WoodWallHangingSign(_)
    )
  }

  /// Whether this kind is a wall sign: a wall sign or a wall hanging sign,
  /// which needs a wall behind it (L1667; R374).
  pub fn is_wall_sign(self) -> bool {
    matches!(
      self,
      BlockKind::WoodWallSign(_) | BlockKind::WoodWallHangingSign(_)
    )
  }

  /// Whether this kind is a hanging sign: a ceiling hanging sign or a wall
  /// hanging sign (L1667; R374).
  pub fn is_hanging_sign(self) -> bool {
    matches!(
      self,
      BlockKind::WoodHangingSign(_) | BlockKind::WoodWallHangingSign(_)
    )
  }

  /// Whether this kind is a banner, standing or wall (L1710; R375).
  pub fn is_banner(self) -> bool {
    matches!(self, BlockKind::Banner(_) | BlockKind::WallBanner(_))
  }

  /// Whether this kind is a wall banner, which needs a wall (L1710; R375).
  pub fn is_wall_banner(self) -> bool {
    matches!(self, BlockKind::WallBanner(_))
  }

  /// Whether this kind is live coral: a live coral block, plant, fan, or
  /// wall fan (L1753). Live coral dies without water beside it (R376).
  pub fn is_live_coral(self) -> bool {
    matches!(
      self,
      BlockKind::TubeCoralBlock
        | BlockKind::BrainCoralBlock
        | BlockKind::BubbleCoralBlock
        | BlockKind::FireCoralBlock
        | BlockKind::HornCoralBlock
        | BlockKind::CoralPlant(_)
        | BlockKind::CoralFan(_)
        | BlockKind::CoralWallFan(_)
    )
  }

  /// The dead form of a live coral block, plant, fan, or wall fan, or None
  /// for any other kind (L1753; R376, R208).
  pub fn dead_coral(self) -> Option<BlockKind> {
    Some(match self {
      BlockKind::TubeCoralBlock => BlockKind::DeadTubeCoralBlock,
      BlockKind::BrainCoralBlock => BlockKind::DeadBrainCoralBlock,
      BlockKind::BubbleCoralBlock => BlockKind::DeadBubbleCoralBlock,
      BlockKind::FireCoralBlock => BlockKind::DeadFireCoralBlock,
      BlockKind::HornCoralBlock => BlockKind::DeadHornCoralBlock,
      BlockKind::CoralPlant(k) => BlockKind::DeadCoralPlant(k),
      BlockKind::CoralFan(k) => BlockKind::DeadCoralFan(k),
      BlockKind::CoralWallFan(k) => BlockKind::DeadCoralWallFan(k),
      _ => return None,
    })
  }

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
      BlockKind::EndPortalFrame,
      BlockKind::NetherPortal,
      BlockKind::EndPortal,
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
      BlockKind::SuspiciousSand,
      BlockKind::SuspiciousGravel,
      BlockKind::Clay,
      BlockKind::SoulSand,
      BlockKind::SnowLayer,
      BlockKind::SnowBlock,
      BlockKind::PowderSnow,
      BlockKind::Ice,
      BlockKind::PackedIce,
      BlockKind::BlueIce,
      BlockKind::FrostedIce,
      BlockKind::HoneyBlock,
      BlockKind::SlimeBlock,
    ]);
    out.extend(OreKind::ALL.map(BlockKind::Ore));
    out.extend(OreKind::ALL.map(BlockKind::DeepslateOre));
    out.extend(MineralKind::ALL.map(BlockKind::MineralBlock));
    for wood in WoodType::ALL {
      out.extend([
        BlockKind::Log(wood),
        BlockKind::StrippedLog(wood),
        BlockKind::Planks(wood),
        BlockKind::WoodStairs(wood),
        BlockKind::WoodSlab(wood),
        BlockKind::Fence(wood),
        BlockKind::FenceGate(wood),
        // R301: the wooden button follows the gate (L1650, L1663).
        BlockKind::WoodButton(wood),
        // R302: the wooden pressure plate follows the button (L1650).
        BlockKind::WoodPressurePlate(wood),
      ]);
    }
    out.extend(WoodType::WITH_BARK.map(BlockKind::Wood));
    out.extend(WoodType::WITH_BARK.map(BlockKind::StrippedWood));
    out.push(BlockKind::MangroveRoots);
    out.extend(LeafType::ALL.map(BlockKind::Leaves));
    out.extend(WoodType::WITH_SAPLING.map(BlockKind::Sapling));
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
      BlockKind::CaveVines,
      BlockKind::CaveVinesPlant,
      BlockKind::WeepingVines,
      BlockKind::WeepingVinesPlant,
      BlockKind::TwistingVines,
      BlockKind::TwistingVinesPlant,
      BlockKind::LilyPad,
      BlockKind::SeaPickle,
      BlockKind::TurtleEgg,
      BlockKind::Frogspawn,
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
      BlockKind::SmallDripleaf,
      BlockKind::BigDripleaf,
      BlockKind::BigDripleafStem,
      BlockKind::ChorusPlant,
      BlockKind::ChorusFlower,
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
    out.push(BlockKind::Candle);
    out.extend(DyeColor::ALL.map(BlockKind::DyedCandle));
    out.push(BlockKind::CandleCake);
    out.extend(DyeColor::ALL.map(BlockKind::DyedCandleCake));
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
    out.extend(CopperStage::ALL.map(BlockKind::CopperBulb));
    out.extend([
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
      BlockKind::Bell,
    ]);
    out.extend([
      BlockKind::Torch,
      BlockKind::WallTorch,
      BlockKind::Lantern,
      BlockKind::SoulTorch,
      BlockKind::SoulWallTorch,
      BlockKind::SoulLantern,
      BlockKind::CopperTorch,
      BlockKind::CopperWallTorch,
      BlockKind::RedstoneTorch,
      BlockKind::RedstoneWallTorch,
    ]);
    out.extend(CopperStage::ALL.map(BlockKind::CopperLantern));
    out.extend([
      BlockKind::Glowstone,
      BlockKind::SeaLantern,
      BlockKind::OchreFroglight,
      BlockKind::VerdantFroglight,
      BlockKind::PearlescentFroglight,
      BlockKind::RedstoneLamp,
    ]);
    out.extend([
      BlockKind::Chest,
      BlockKind::TrappedChest,
      BlockKind::Barrel,
      BlockKind::ShulkerBox,
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Crafter,
      BlockKind::Hopper,
      BlockKind::CraftingTable,
      BlockKind::Furnace,
      BlockKind::BlastFurnace,
      BlockKind::Smoker,
      BlockKind::Stonecutter,
      BlockKind::Composter,
      BlockKind::TrialSpawner,
      BlockKind::Vault,
      BlockKind::BeeNest,
      BlockKind::Beehive,
      BlockKind::NoteBlock,
      BlockKind::Jukebox,
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::CartographyTable,
      BlockKind::Loom,
      BlockKind::Grindstone,
      BlockKind::RespawnAnchor,
      BlockKind::EnchantingTable,
      BlockKind::Cauldron,
      BlockKind::BrewingStand,
      BlockKind::Lectern,
      BlockKind::Bookshelf,
      BlockKind::ChiseledBookshelf,
      BlockKind::Cake,
      BlockKind::FlowerPot,
      BlockKind::Target,
      BlockKind::HayBale,
      BlockKind::HoneycombBlock,
      BlockKind::Ladder,
      BlockKind::Scaffolding,
      BlockKind::Cobweb,
      BlockKind::Tnt,
      BlockKind::Sponge,
      BlockKind::WetSponge,
      BlockKind::DriedKelpBlock,
    ]);
    out.extend(DyeColor::ALL.map(BlockKind::DyedShulkerBox));
    // R375 adds the sixteen standing banners and the sixteen wall banners,
    // after the dyed shulker boxes, in colour order (L1710, L2737). Being
    // before the end-relative anchors, they move no end-relative test.
    out.extend(DyeColor::ALL.map(BlockKind::Banner));
    out.extend(DyeColor::ALL.map(BlockKind::WallBanner));
    // R376 adds the coral plants, fans, and wall fans, live and dead, after
    // the banners, in the order plant, fan, wall fan, each live then dead
    // (L1753). Being before the end-relative anchors, they move no test.
    out.extend(CoralKind::ALL.map(BlockKind::CoralPlant));
    out.extend(CoralKind::ALL.map(BlockKind::DeadCoralPlant));
    out.extend(CoralKind::ALL.map(BlockKind::CoralFan));
    out.extend(CoralKind::ALL.map(BlockKind::DeadCoralFan));
    out.extend(CoralKind::ALL.map(BlockKind::CoralWallFan));
    out.extend(CoralKind::ALL.map(BlockKind::DeadCoralWallFan));
    // R377 adds the 38 potted plants, one per pottable plant, after the
    // coral and before the chests (L1741, L1754). Being before the
    // end-relative anchors, they move no end-relative test.
    out.extend(PottedPlant::all().into_iter().map(BlockKind::Potted));
    out.extend(CopperStage::ALL.map(BlockKind::CopperChest));
    // R420 adds the four Copper Doors and the four Copper Trapdoors, one
    // per stage, after the Copper Chests (L1718, L1655, L1657). R423 adds
    // their four waxed forms of each, after them (L2849).
    out.extend(CopperStage::ALL.map(BlockKind::CopperDoor));
    out.extend(CopperStage::ALL.map(BlockKind::CopperTrapdoor));
    out.extend(CopperStage::ALL.map(BlockKind::WaxedCopperDoor));
    out.extend(CopperStage::ALL.map(BlockKind::WaxedCopperTrapdoor));
    // R528 adds the 14 stronghold kinds after the waxed copper trapdoors,
    // and R531 the Warded Lamp as the fifteenth.
    // They sit before the end-relative anchors, so those tests do not move.
    out.extend(BlockKind::STRONGHOLD);
    // R600 adds the four kinds of the great End ship after them, before
    // the same anchors, and R632 the Wing Gate as the fifth.
    out.extend(BlockKind::GREAT_SHIP);
    // R695 adds the Tally Gate after them, before the same anchors.
    out.push(BlockKind::TallyGate);
    out.extend([
      BlockKind::Spawner,
      BlockKind::Observer,
      // R300: the Redstone Wire follows the Observer (L2125).
      BlockKind::RedstoneWire,
      // R301: the switches follow the wire (L2134 to L2136).
      BlockKind::Lever,
      BlockKind::StoneButton,
      BlockKind::PolishedBlackstoneButton,
      // R302: the four plates that are not wooden follow the buttons
      // (L2137 to L2140).
      BlockKind::StonePressurePlate,
      BlockKind::PolishedBlackstonePressurePlate,
      BlockKind::LightWeightedPressurePlate,
      BlockKind::HeavyWeightedPressurePlate,
      // R304: the Repeater and the Comparator follow the plates (L2143,
      // L2144).
      BlockKind::Repeater,
      BlockKind::Comparator,
      // R306: the Daylight Detector follows the Comparator (L2146, L2202).
      BlockKind::DaylightDetector,
      BlockKind::BoneBlock,
      BlockKind::MossBlock,
      BlockKind::AmethystBlock,
      BlockKind::BuddingAmethyst,
      BlockKind::RootedDirt,
      BlockKind::TintedGlass,
      BlockKind::SoulSoil,
      BlockKind::PaleMossBlock,
      BlockKind::MossCarpet,
      BlockKind::PaleMossCarpet,
      BlockKind::Sculk,
      BlockKind::HangingRoots,
      BlockKind::PaleHangingMoss,
      BlockKind::SporeBlossom,
      BlockKind::AmethystCluster,
      BlockKind::LargeAmethystBud,
      BlockKind::MediumAmethystBud,
      BlockKind::SmallAmethystBud,
      BlockKind::PinkPetals,
      BlockKind::OpenEyeblossom,
      BlockKind::ClosedEyeblossom,
      BlockKind::GlowLichen,
      BlockKind::ResinClump,
      BlockKind::SculkVein,
      BlockKind::ShelfMushroom,
      BlockKind::CreakingHeart,
      BlockKind::SculkCatalyst,
      BlockKind::SculkShrieker,
      BlockKind::SculkSensor,
      BlockKind::CalibratedSculkSensor,
      BlockKind::RedShrub,
      BlockKind::ReinforcedDeepslate,
      BlockKind::HeavyCore,
      BlockKind::Barrier,
      BlockKind::CryingObsidian,
      BlockKind::ResinBlock,
      BlockKind::PointedDripstone,
      BlockKind::SulfurSpike,
      BlockKind::PotentSulfur,
      BlockKind::DeadTubeCoralBlock,
      BlockKind::DeadBrainCoralBlock,
      BlockKind::DeadBubbleCoralBlock,
      BlockKind::DeadFireCoralBlock,
      BlockKind::DeadHornCoralBlock,
      BlockKind::NetherGoldOre,
      BlockKind::NetherQuartzOre,
      BlockKind::AncientDebris,
      BlockKind::NetherWartBlock,
      BlockKind::WarpedWartBlock,
      BlockKind::Shroomlight,
      BlockKind::BambooMosaic,
      BlockKind::BambooMosaicStairs,
      BlockKind::BambooMosaicSlab,
      BlockKind::TubeCoralBlock,
      BlockKind::BrainCoralBlock,
      BlockKind::BubbleCoralBlock,
      BlockKind::FireCoralBlock,
      BlockKind::HornCoralBlock,
      BlockKind::CrimsonNylium,
      BlockKind::WarpedNylium,
      BlockKind::EndRod,
      BlockKind::Lodestone,
      BlockKind::Azalea,
      BlockKind::FloweringAzalea,
      BlockKind::CrimsonFungus,
      BlockKind::WarpedFungus,
      BlockKind::CrimsonRoots,
      BlockKind::WarpedRoots,
      BlockKind::NetherSprouts,
    ]);
    out.push(BlockKind::DragonEgg);
    // R253 adds the Campfire, the Soul Campfire, the Decorated Pot, and the
    // Dried Ghast, in that order, after the Dragon Egg (appended, so the
    // earlier indices hold).
    out.push(BlockKind::Campfire);
    out.push(BlockKind::SoulCampfire);
    out.push(BlockKind::DecoratedPot);
    out.push(BlockKind::DriedGhast);
    // R258 adds the Beacon and the Conduit, in that order, after the Dried
    // Ghast (appended, so the earlier indices hold).
    out.push(BlockKind::Beacon);
    out.push(BlockKind::Conduit);
    // R309 adds the Piston, the Sticky Piston, and the Piston Head, in that
    // order, after the Conduit (appended, so the earlier indices hold).
    out.push(BlockKind::Piston);
    out.push(BlockKind::StickyPiston);
    out.push(BlockKind::PistonHead);
    // R310 adds the Rail, the Powered Rail, the Detector Rail, and the
    // Activator Rail, in that order, after the Piston Head (appended, so the
    // earlier indices hold).
    out.push(BlockKind::Rail);
    out.push(BlockKind::PoweredRail);
    out.push(BlockKind::DetectorRail);
    out.push(BlockKind::ActivatorRail);
    // R311 adds the Tripwire and the Tripwire Hook, in that order, after the
    // Activator Rail (appended, so the earlier indices hold).
    out.push(BlockKind::Tripwire);
    out.push(BlockKind::TripwireHook);
    // R372 adds the thirteen wooden doors, one per wood, and the Iron Door,
    // after the Tripwire Hook (L1650, L1655, L1716).
    out.extend(WoodType::ALL.map(BlockKind::WoodDoor));
    out.push(BlockKind::IronDoor);
    // R373 adds the thirteen wooden trapdoors, one per wood, and the Iron
    // Trapdoor, after the Iron Door (L1650, L1657, L1716).
    out.extend(WoodType::ALL.map(BlockKind::WoodTrapdoor));
    out.push(BlockKind::IronTrapdoor);
    // R374 adds the thirteen standing signs, the thirteen wall signs, the
    // thirteen hanging signs, and the thirteen wall hanging signs, in that
    // order, after the Iron Trapdoor (L1650, L1667).
    out.extend(WoodType::ALL.map(BlockKind::WoodSign));
    out.extend(WoodType::ALL.map(BlockKind::WoodWallSign));
    out.extend(WoodType::ALL.map(BlockKind::WoodHangingSign));
    out.extend(WoodType::ALL.map(BlockKind::WoodWallHangingSign));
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
    // Family counts: technical 6, stone 77 (74 Rock kinds, Magma Block,
    // Obsidian, Reinforced Deepslate), stairs/slabs/walls 120 (Petrified
    // Oak Slab included), soil 26, ores 28, woods 91, leaves and saplings
    // 22, plants 56, glass 35, dyed 177, metal and copper 38, lighting 17,
    // containers 6, misc 13. The Blackstone to Cinnabar rows (L1581 to
    // L1587) add 85 to the 627 of the previous round: 35 stone kinds, 18
    // stairs, 18 slabs, and 14 walls. The Bamboo, Crimson, and Warped rows
    // (L1646 to L1759) add 28 to the 724 of the previous round: 21
    // seven-shape kinds for three woods, 4 Wood and Stripped Wood kinds
    // for Crimson and Warped, and 3 Bamboo Mosaic kinds. The live coral
    // blocks (L1753) and the Nylium kinds (L1582) add 7 more: 5 and 2.
    // R218 adds 9 kinds (End Rod, Lodestone, Azalea, Flowering Azalea, four
    // nether plants, and the two Sprouts and Roots kinds) and the two
    // azalea leaves (Leaves(LeafType)), so 770. R219 adds Smooth Quartz
    // Block, Stairs, and Slab: 773. R220 adds the seven infested blocks,
    // Budding Amethyst, and Heavy Core: 782. R222 adds Pale Moss Carpet
    // and Sculk: 784. R223 adds the Barrel: 785. R224 adds the hanging
    // plants (3) and the amethyst crystals (4): 792. R225 adds Pink Petals,
    // the two Eyeblossoms, Glow Lichen, Resin Clump, and Sculk Vein: 798.
    // R226 adds the Shelf Mushroom: 799. R227 adds the Creaking Heart: 800.
    // R228 adds the Sculk Catalyst, the Sculk Shrieker, and the two Sculk
    // Sensors (Sculk Sensor and Calibrated Sculk Sensor): 804. R229 adds
    // the End Portal Frame, the Spawner, the Trial Spawner, and the Vault:
    // 808. R230 adds the Scaffolding: 809. R231 adds the Composter: 810.
    // R232 adds the Bee Nest and the Beehive: 812. R233 adds the Note
    // Block, the Jukebox, the Smithing, Fletching, and Cartography Tables,
    // the Loom, the Grindstone, the Target, and the Redstone Lamp: 821.
    // R234 adds the Dispenser, the Dropper, and the Observer: 824.
    // R235 adds the plain Candle and the 16 Dyed Candles: 841. R237 adds
    // the plain Shulker Box and the 16 Dyed Shulker Boxes: 858. R238 adds
    // the Sea Pickle, the Turtle Egg, and the Frogspawn: 861. R239 adds the
    // Chiseled Bookshelf, the Cake, and the Flower Pot: 864. R240 adds the
    // Respawn Anchor, the four Copper Bulbs, and the Dragon Egg: 870. R241
    // adds Suspicious Sand and Suspicious Gravel: 872. R242 adds the
    // Trapped Chest and the four Copper Chests: 877. R243 adds the Anvil,
    // the Chipped Anvil, and the Damaged Anvil: 880. R244 adds the Crafter
    // and the Enchanting Table: 882. R245 adds the Cauldron and the
    // Brewing Stand: 884. R246 adds the Hopper, the Lectern, and the Bell:
    // 887. R249 adds the Nether Portal: 888. R250 adds the Pointed
    // Dripstone, the Sulfur Spike, and Potent Sulfur: 891. R251 adds the
    // Cave Vines, the Weeping Vines, and the Twisting Vines, each with its
    // plant: 897. R252 adds the Small Dripleaf, the Big Dripleaf and its
    // Stem, and the Chorus Plant and Chorus Flower: 902. R253 adds the
    // Campfire, the Soul Campfire, the Decorated Pot, and the Dried Ghast:
    // 906. R255 adds the Nether Quartz Ore beside the Nether Gold Ore:
    // 907. R256 adds the Nether Wart plant as the fifth `CropKind`, listed
    // after the Beetroots: 908. R258 adds the Beacon and the Conduit: 910.
    // R259 adds the Wither Rose as the fifteenth `SmallFlower`, listed
    // after the Golden Dandelion: 911. R260 adds the Candle Cake and the
    // 16 Dyed Candle Cakes, listed after the Dyed Candles: 928. R300 adds
    // the Redstone Wire, listed after the Observer: 929. R301 adds the
    // Lever, the Stone Button, the Polished Blackstone Button, and the
    // thirteen Wooden Buttons (one per wood, after each wood's fence gate):
    // 945. R302 adds the thirteen Wooden Pressure Plates (one per wood,
    // after each wood's button) and the Stone, Polished Blackstone, Light
    // Weighted, and Heavy Weighted Pressure Plates (after the Polished
    // Blackstone Button): 962. R303 adds the Redstone Torch and the
    // Redstone Wall Torch, after the Copper Wall Torch: 964. R304 adds the
    // Repeater and the Comparator, after the Heavy Weighted Pressure Plate:
    // 966. R306 adds the Daylight Detector, after the Comparator: 967.
    // R309 adds the Piston, the Sticky Piston, and the Piston Head, after
    // the Conduit: 970. R310 adds the four rails, after the Piston Head:
    // 974. R311 adds the Tripwire and the Tripwire Hook, after the
    // Activator Rail: 976. R372 adds the thirteen Wooden Doors and the Iron
    // Door, after the Tripwire Hook: 990. R373 adds the thirteen Wooden
    // Trapdoors and the Iron Trapdoor, after the Iron Door: 1004. R374 adds
    // the four sign forms of the thirteen woods, after the Iron Trapdoor:
    // 1056. R375 adds the sixteen standing and sixteen wall banners, after
    // the Dyed Shulker Boxes: 1088. R376 adds the coral plants, fans, and
    // wall fans, live and dead (five of each, 30 kinds): 1118. R377 adds
    // the 38 potted plants (APPROX set, L1741, L1754), after the coral:
    // 1156. R392 adds the End Portal, after the Nether Portal near the
    // front of the list: 1157. R420 adds the four Copper Doors and the four
    // Copper Trapdoors, after the Copper Chests: 1165. R423 adds the four
    // Waxed Copper Doors and the four Waxed Copper Trapdoors, after them
    // (L2849): 1173. R528 adds the 14 stronghold kinds (five warded
    // brick kinds, the two warded stairs, the Warded Obsidian, the
    // Warded Grate, the Ward, the Brazier, the two Pedestals, and the
    // Provision Chest), after the Waxed Copper Trapdoors: 1187. R531 adds
    // the Warded Lamp as the fifteenth of them: 1188. R600 adds the four
    // kinds of the great End ship after them: 1192. R632 adds the Wing
    // Gate as the fifth of them: 1193. R695 adds the Tally Gate after them:
    // 1194.
    assert_eq!(BlockKind::all().len(), 1194);
  }

  #[test]
  fn r377_the_38_potted_kinds_follow_the_coral_and_precede_the_chests() {
    let all = BlockKind::all();
    let pots: Vec<&BlockKind> = all
      .iter()
      .filter(|k| matches!(k, BlockKind::Potted(_)))
      .collect();
    assert_eq!(pots.len(), 38, "APPROX: the spec's 41 names no plants");
    let oak = BlockKind::Potted(PottedPlant::Sapling(WoodType::Oak));
    let first = all
      .iter()
      .position(|k| *k == oak)
      .expect("the oak sapling pot is listed");
    assert!(matches!(all[first - 1], BlockKind::DeadCoralWallFan(_)));
    assert_eq!(all[first + 37], BlockKind::Potted(PottedPlant::WarpedRoots));
    assert!(matches!(all[first + 38], BlockKind::CopperChest(_)));
  }

  #[test]
  fn r392_the_end_portal_is_listed_once_and_is_piston_immovable() {
    let all = BlockKind::all();
    let count = all.iter().filter(|k| **k == BlockKind::EndPortal).count();
    assert_eq!(count, 1, "the End Portal is listed once");
    assert!(BlockKind::EndPortal.is_piston_immovable(), "L2265");
    assert!(!BlockKind::EndPortal.is_piston(), "not a piston");
  }

  #[test]
  fn r310_the_four_rails_are_listed_last_and_once() {
    // R311 appends the two tripwire kinds after them, R372 appends the
    // fourteen doors after those, R373 the fourteen trapdoors after the
    // doors, and R374 the fifty-two signs after the trapdoors, so the rails
    // sit eighty-six places from the end.
    let all = BlockKind::all();
    let n = all.len();
    assert_eq!(all[n - 86], BlockKind::Rail, "L1751 (R310)");
    assert_eq!(all[n - 85], BlockKind::PoweredRail, "L2295 (R310)");
    assert_eq!(all[n - 84], BlockKind::DetectorRail, "L2296 (R310)");
    assert_eq!(all[n - 83], BlockKind::ActivatorRail, "L2297 (R310)");
    for k in [
      BlockKind::Rail,
      BlockKind::PoweredRail,
      BlockKind::DetectorRail,
      BlockKind::ActivatorRail,
    ] {
      assert_eq!(all.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
  }

  #[test]
  fn r311_the_tripwire_kinds_are_listed_once_after_the_rails() {
    let all = BlockKind::all();
    let n = all.len();
    // R372 lists fourteen doors, R373 fourteen trapdoors, and R374 fifty-two
    // signs after the hook, so the hook sits 81 from the end.
    assert_eq!(all[n - 82], BlockKind::Tripwire, "L2216 (R311)");
    assert_eq!(all[n - 81], BlockKind::TripwireHook, "L2218 (R311)");
    for k in [BlockKind::Tripwire, BlockKind::TripwireHook] {
      assert_eq!(all.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
  }

  #[test]
  fn r372_the_fourteen_doors_follow_the_tripwire_hook() {
    let all = BlockKind::all();
    let n = all.len();
    // R373 lists the fourteen trapdoors and R374 the fifty-two signs after
    // the doors, so the Iron Door sits 67 places from the end.
    for (i, wood) in WoodType::ALL.iter().enumerate() {
      assert_eq!(all[n - 80 + i], BlockKind::WoodDoor(*wood), "L1655");
    }
    assert_eq!(all[n - 67], BlockKind::IronDoor, "L1716 (R372)");
    // R420 adds the four Copper Doors after them, and R423 the four Waxed
    // Copper Doors, so the list holds 22 (L1788).
    let doors = all.iter().filter(|k| k.is_door()).count();
    assert_eq!(doors, 22, "13 wooden, 8 copper, Iron (L1788)");
  }

  #[test]
  fn r373_the_fourteen_trapdoors_follow_the_iron_door() {
    let all = BlockKind::all();
    let n = all.len();
    // R374 lists the fifty-two signs after the trapdoors, so the Iron
    // Trapdoor sits 53 places from the end.
    for (i, wood) in WoodType::ALL.iter().enumerate() {
      assert_eq!(all[n - 66 + i], BlockKind::WoodTrapdoor(*wood), "L1657");
    }
    assert_eq!(all[n - 53], BlockKind::IronTrapdoor, "L1716 (R373)");
    // R420 adds the four Copper Trapdoors and R423 the four Waxed Copper
    // Trapdoors, so the list holds 22 (L1788).
    let trapdoors = all.iter().filter(|k| k.is_trapdoor()).count();
    assert_eq!(trapdoors, 22, "13 wooden, 8 copper, Iron (L1788)");
  }

  #[test]
  fn r373_the_trapdoor_predicates_name_the_family() {
    assert!(BlockKind::IronTrapdoor.is_trapdoor());
    assert!(BlockKind::WoodTrapdoor(WoodType::Oak).is_trapdoor());
    assert!(!BlockKind::WoodDoor(WoodType::Oak).is_trapdoor());
    assert!(!BlockKind::IronTrapdoor.is_wood_trapdoor(), "power only");
    assert!(BlockKind::WoodTrapdoor(WoodType::Bamboo).is_wood_trapdoor());
    assert!(BlockKind::IronTrapdoor.is_power_consumer(), "L2162");
    assert!(BlockKind::WoodTrapdoor(WoodType::Oak).is_power_consumer());
  }

  #[test]
  fn r372_the_door_predicates_name_the_family() {
    assert!(BlockKind::IronDoor.is_door());
    assert!(BlockKind::WoodDoor(WoodType::Oak).is_door());
    assert!(!BlockKind::WoodButton(WoodType::Oak).is_door());
    assert!(!BlockKind::IronDoor.is_wood_door(), "opened only by power");
    assert!(BlockKind::WoodDoor(WoodType::Bamboo).is_wood_door());
    assert!(BlockKind::IronDoor.is_power_consumer(), "L2162");
    assert!(BlockKind::WoodDoor(WoodType::Oak).is_power_consumer());
  }

  #[test]
  fn r420_the_copper_doors_and_trapdoors_name_the_family() {
    for stage in CopperStage::ALL {
      let door = BlockKind::CopperDoor(stage);
      let trap = BlockKind::CopperTrapdoor(stage);
      assert!(door.is_door() && door.is_copper_door(), "{stage:?}");
      assert!(!door.is_wood_door(), "{stage:?}: not a wooden door");
      assert!(door.is_hand_door(), "{stage:?}: a use opens it (L1655)");
      assert!(door.is_power_consumer(), "{stage:?}: power (L2162)");
      assert!(trap.is_trapdoor() && trap.is_copper_trapdoor());
      assert!(!trap.is_wood_trapdoor(), "{stage:?}: not a wooden one");
      assert!(trap.is_hand_trapdoor(), "{stage:?}: a use opens it (L1657)");
      assert!(trap.is_power_consumer(), "{stage:?}: power (L2162)");
    }
    assert!(!BlockKind::IronDoor.is_hand_door(), "opened only by power");
    assert!(!BlockKind::IronTrapdoor.is_hand_trapdoor(), "power only");
    assert!(!BlockKind::CopperBlock(CopperStage::Exposed).is_door());
  }

  #[test]
  fn r423_the_waxed_copper_doors_and_trapdoors_name_the_family() {
    for stage in CopperStage::ALL {
      let door = BlockKind::WaxedCopperDoor(stage);
      let trap = BlockKind::WaxedCopperTrapdoor(stage);
      assert!(door.is_waxed_copper_door() && !trap.is_waxed_copper_door());
      assert!(trap.is_waxed_copper_trapdoor(), "{stage:?}");
      assert!(door.is_door() && door.is_copper_door(), "{stage:?}");
      assert!(door.is_hand_door(), "{stage:?}: a use opens it (L1655)");
      assert!(door.is_power_consumer(), "{stage:?}: power (L2162)");
      assert!(trap.is_trapdoor() && trap.is_copper_trapdoor());
      assert!(trap.is_hand_trapdoor(), "{stage:?}: a use opens it (L1657)");
      assert!(trap.is_power_consumer(), "{stage:?}: power (L2162)");
      assert!(!door.is_wood_door() && !trap.is_wood_trapdoor());
      assert!(!door.is_copper_trapdoor(), "{stage:?}: a door, not a trap");
    }
  }

  #[test]
  fn r423_the_waxed_kinds_follow_the_unwaxed_copper_trapdoors() {
    let all = BlockKind::all();
    let trap = all
      .iter()
      .position(|k| *k == BlockKind::CopperTrapdoor(CopperStage::Oxidized))
      .expect("the oxidized copper trapdoor is listed");
    for (i, &stage) in CopperStage::ALL.iter().enumerate() {
      assert_eq!(
        all[trap + 1 + i],
        BlockKind::WaxedCopperDoor(stage),
        "{stage:?} waxed door (L2849)"
      );
      assert_eq!(
        all[trap + 5 + i],
        BlockKind::WaxedCopperTrapdoor(stage),
        "{stage:?} waxed trapdoor (L2849)"
      );
    }
  }

  #[test]
  fn r374_the_fifty_two_signs_follow_the_iron_trapdoor() {
    let all = BlockKind::all();
    let n = all.len();
    // Standing signs, wall signs, hanging signs, then wall hanging signs,
    // thirteen each (L1650, L1667).
    for (i, wood) in WoodType::ALL.iter().enumerate() {
      assert_eq!(all[n - 52 + i], BlockKind::WoodSign(*wood), "L1667");
      assert_eq!(all[n - 39 + i], BlockKind::WoodWallSign(*wood), "L1667");
      let hanging = BlockKind::WoodHangingSign(*wood);
      assert_eq!(all[n - 26 + i], hanging, "L1667");
      assert_eq!(
        all[n - 13 + i],
        BlockKind::WoodWallHangingSign(*wood),
        "L1667"
      );
    }
    let signs = all.iter().filter(|k| k.is_sign()).count();
    assert_eq!(signs, 52, "26 signs and 26 hanging signs (L1788)");
    let hanging = all.iter().filter(|k| k.is_hanging_sign()).count();
    assert_eq!(hanging, 26, "ceiling and wall hanging signs (L1788)");
  }

  #[test]
  fn r374_the_sign_predicates_name_the_family() {
    assert!(BlockKind::WoodSign(WoodType::Oak).is_sign());
    assert!(BlockKind::WoodWallSign(WoodType::Bamboo).is_sign());
    assert!(!BlockKind::WoodButton(WoodType::Oak).is_sign());
    assert!(BlockKind::WoodWallSign(WoodType::Oak).is_wall_sign());
    assert!(BlockKind::WoodWallHangingSign(WoodType::Oak).is_wall_sign());
    assert!(!BlockKind::WoodSign(WoodType::Oak).is_wall_sign());
    assert!(BlockKind::WoodHangingSign(WoodType::Oak).is_hanging_sign());
    assert!(BlockKind::WoodWallHangingSign(WoodType::Oak).is_hanging_sign());
    assert!(!BlockKind::WoodWallSign(WoodType::Oak).is_hanging_sign());
    assert!(!BlockKind::WoodSign(WoodType::Oak).is_power_consumer());
  }

  #[test]
  fn r375_the_banners_follow_the_dyed_shulker_boxes() {
    // Sixteen standing banners, then sixteen wall banners, in colour order,
    // after the dyed shulker box of the last colour (L1710, L2737, L1788).
    let all = BlockKind::all();
    let black = BlockKind::DyedShulkerBox(DyeColor::Black);
    let box_black = all.iter().position(|k| *k == black).expect("listed");
    for (i, color) in DyeColor::ALL.iter().enumerate() {
      assert_eq!(all[box_black + 1 + i], BlockKind::Banner(*color), "L2737");
      assert_eq!(
        all[box_black + 17 + i],
        BlockKind::WallBanner(*color),
        "L1788"
      );
    }
    assert_eq!(all.iter().filter(|k| k.is_banner()).count(), 32, "L1788");
  }

  #[test]
  fn r375_the_banner_predicates_name_the_family() {
    let red = DyeColor::Red;
    assert!(BlockKind::Banner(red).is_banner());
    assert!(BlockKind::WallBanner(red).is_banner());
    assert!(!BlockKind::WoodSign(WoodType::Oak).is_banner());
    assert!(!BlockKind::Banner(red).is_wall_banner());
    assert!(BlockKind::WallBanner(red).is_wall_banner());
  }

  #[test]
  fn r376_the_thirty_coral_kinds_follow_the_banners() {
    // Six forms of five types, after the last wall banner (L1753). Each
    // form lists the five types in `CoralKind::ALL` order.
    let all = BlockKind::all();
    let last = BlockKind::WallBanner(DyeColor::ALL[15]);
    let wall = all.iter().position(|k| *k == last).expect("a wall banner");
    let forms: [fn(CoralKind) -> BlockKind; 6] = [
      BlockKind::CoralPlant,
      BlockKind::DeadCoralPlant,
      BlockKind::CoralFan,
      BlockKind::DeadCoralFan,
      BlockKind::CoralWallFan,
      BlockKind::DeadCoralWallFan,
    ];
    for (g, form) in forms.iter().enumerate() {
      for (i, kind) in CoralKind::ALL.iter().enumerate() {
        let at = wall + 1 + g * 5 + i;
        assert_eq!(all[at], form(*kind), "L1753 (R376)");
      }
    }
  }

  #[test]
  fn r376_the_coral_predicates_name_the_live_and_dead_forms() {
    let tube = CoralKind::Tube;
    assert!(BlockKind::TubeCoralBlock.is_live_coral());
    assert!(BlockKind::CoralPlant(tube).is_live_coral());
    assert!(BlockKind::CoralWallFan(CoralKind::Horn).is_live_coral());
    assert!(!BlockKind::DeadTubeCoralBlock.is_live_coral());
    assert!(!BlockKind::DeadCoralPlant(tube).is_live_coral());
    assert!(!BlockKind::Water.is_live_coral());
    assert_eq!(
      BlockKind::CoralWallFan(CoralKind::Fire).dead_coral(),
      Some(BlockKind::DeadCoralWallFan(CoralKind::Fire)),
      "R376"
    );
    assert_eq!(
      BlockKind::FireCoralBlock.dead_coral(),
      Some(BlockKind::DeadFireCoralBlock),
      "R208"
    );
    assert_eq!(BlockKind::DeadCoralFan(tube).dead_coral(), None);
    assert_eq!(BlockKind::Water.dead_coral(), None);
  }

  #[test]
  fn r310_the_rail_predicates_name_the_family() {
    for k in [
      BlockKind::Rail,
      BlockKind::PoweredRail,
      BlockKind::DetectorRail,
      BlockKind::ActivatorRail,
    ] {
      assert!(k.is_rail(), "{k:?}");
    }
    assert!(!BlockKind::RedstoneWire.is_rail());
    assert!(BlockKind::PoweredRail.is_chain_rail());
    assert!(BlockKind::ActivatorRail.is_chain_rail());
    assert!(!BlockKind::Rail.is_chain_rail(), "a plain rail has no flag");
    assert!(!BlockKind::DetectorRail.is_chain_rail());
    assert!(BlockKind::DetectorRail.is_detector_rail());
    assert!(!BlockKind::PoweredRail.is_detector_rail());
  }

  #[test]
  fn r309_the_piston_kinds_are_listed_before_the_rails_and_once() {
    // R311 appends two kinds after the rails, R372 fourteen doors after
    // those, R373 fourteen trapdoors, and R374 fifty-two signs, so the
    // pistons sit eighty-nine to eighty-seven places from the end.
    let all = BlockKind::all();
    let n = all.len();
    assert_eq!(all[n - 89], BlockKind::Piston, "L2252 (R309)");
    assert_eq!(all[n - 88], BlockKind::StickyPiston, "L2256 (R309)");
    assert_eq!(all[n - 87], BlockKind::PistonHead, "L2265 (R309)");
    for k in [
      BlockKind::Piston,
      BlockKind::StickyPiston,
      BlockKind::PistonHead,
    ] {
      assert_eq!(all.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
  }

  #[test]
  fn r309_the_piston_predicates_name_the_base_and_the_immovable_kinds() {
    assert!(BlockKind::Piston.is_piston());
    assert!(BlockKind::StickyPiston.is_piston());
    assert!(!BlockKind::PistonHead.is_piston());
    assert!(BlockKind::Piston.is_power_consumer(), "takes a carried cube");
    assert!(BlockKind::Obsidian.is_piston_immovable(), "L1476");
    assert!(BlockKind::PistonHead.is_piston_immovable(), "L2265");
    assert!(BlockKind::Barrier.is_piston_immovable(), "L2265");
    assert!(!BlockKind::Piston.is_piston_immovable());
    assert!(!BlockKind::Rock(RockKind::Stone).is_piston_immovable());
  }

  #[test]
  fn r306_the_daylight_detector_is_listed_once_after_the_comparator() {
    let all = BlockKind::all();
    let at = |k: BlockKind| all.iter().position(|&x| x == k);
    let cmp = at(BlockKind::Comparator).expect("listed");
    assert_eq!(at(BlockKind::DaylightDetector), Some(cmp + 1), "L2146");
    assert_eq!(
      all.iter().filter(|k| **k == BlockKind::DaylightDetector).count(),
      1
    );
  }

  #[test]
  fn r304_the_repeater_and_comparator_are_listed_once_after_the_plates() {
    let all = BlockKind::all();
    let at = |k: BlockKind| all.iter().position(|&x| x == k);
    let heavy = at(BlockKind::HeavyWeightedPressurePlate).expect("listed");
    assert_eq!(at(BlockKind::Repeater), Some(heavy + 1), "L2143");
    assert_eq!(at(BlockKind::Comparator), Some(heavy + 2), "L2144");
    assert_eq!(all.iter().filter(|k| k.is_diode()).count(), 2);
  }

  #[test]
  fn r304_the_diode_predicate_names_the_repeater_and_comparator() {
    assert!(BlockKind::Repeater.is_diode());
    assert!(BlockKind::Comparator.is_diode());
    assert!(!BlockKind::RedstoneWire.is_diode());
    assert!(!BlockKind::RedstoneTorch.is_diode());
    assert!(!BlockKind::Lever.is_diode());
  }

  #[test]
  fn r303_the_redstone_torches_are_listed_once_after_the_copper_torches() {
    let all = BlockKind::all();
    let at = |k: BlockKind| all.iter().position(|&x| x == k);
    let copper = at(BlockKind::CopperWallTorch).expect("listed");
    assert_eq!(at(BlockKind::RedstoneTorch), Some(copper + 1));
    assert_eq!(at(BlockKind::RedstoneWallTorch), Some(copper + 2));
    assert_eq!(all.iter().filter(|k| k.is_redstone_torch()).count(), 2);
  }

  #[test]
  fn r305_the_power_consumers_are_the_lamp_bulbs_note_block_and_tnt() {
    assert!(BlockKind::RedstoneLamp.is_power_consumer());
    let bulb = BlockKind::CopperBulb(CopperStage::Unaffected);
    assert!(bulb.is_power_consumer());
    let oxidized = BlockKind::CopperBulb(CopperStage::Oxidized);
    assert!(oxidized.is_power_consumer());
    assert!(BlockKind::NoteBlock.is_power_consumer());
    assert!(BlockKind::Tnt.is_power_consumer());
    // R576: a bell rings when it is powered (L2173).
    assert!(BlockKind::Bell.is_power_consumer());
    let gate = BlockKind::FenceGate(WoodType::Oak);
    assert!(gate.is_power_consumer(), "L2162 (R625)");
    assert!(!BlockKind::Observer.is_power_consumer(), "a source");
    assert!(!BlockKind::Repeater.is_power_consumer());
    assert!(!BlockKind::Lever.is_power_consumer());
    assert!(!BlockKind::Rock(RockKind::Stone).is_power_consumer());
  }

  #[test]
  fn r303_the_redstone_torch_predicate_names_the_two_kinds() {
    assert!(BlockKind::RedstoneTorch.is_redstone_torch());
    assert!(BlockKind::RedstoneWallTorch.is_redstone_torch());
    assert!(!BlockKind::Torch.is_redstone_torch());
    assert!(!BlockKind::RedstoneWire.is_redstone_torch());
    assert!(!BlockKind::RedstoneLamp.is_redstone_torch());
  }

  #[test]
  fn r302_each_wooden_pressure_plate_is_listed_once_after_its_button() {
    let all = BlockKind::all();
    let plates: Vec<BlockKind> = all
      .iter()
      .copied()
      .filter(|k| matches!(k, BlockKind::WoodPressurePlate(_)))
      .collect();
    assert_eq!(plates.len(), 13, "L1650 (R302)");
    for wood in WoodType::ALL {
      let at = all
        .iter()
        .position(|k| *k == BlockKind::WoodPressurePlate(wood))
        .expect("listed");
      assert_eq!(
        all[at - 1],
        BlockKind::WoodButton(wood),
        "{wood:?} (R302)"
      );
    }
  }

  #[test]
  fn r302_the_four_other_plates_follow_the_polished_blackstone_button() {
    let all = BlockKind::all();
    let button = all
      .iter()
      .position(|k| *k == BlockKind::PolishedBlackstoneButton)
      .expect("the Polished Blackstone Button is listed");
    assert_eq!(all[button + 1], BlockKind::StonePressurePlate, "L2137");
    assert_eq!(
      all[button + 2],
      BlockKind::PolishedBlackstonePressurePlate,
      "L2137"
    );
    assert_eq!(all[button + 3], BlockKind::LightWeightedPressurePlate);
    assert_eq!(all[button + 4], BlockKind::HeavyWeightedPressurePlate);
    for k in [
      BlockKind::StonePressurePlate,
      BlockKind::PolishedBlackstonePressurePlate,
      BlockKind::LightWeightedPressurePlate,
      BlockKind::HeavyWeightedPressurePlate,
    ] {
      assert_eq!(all.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
  }

  #[test]
  fn r302_the_plate_predicates_name_the_families() {
    assert!(BlockKind::StonePressurePlate.is_pressure_plate());
    let warped = BlockKind::WoodPressurePlate(WoodType::Warped);
    assert!(warped.is_pressure_plate());
    assert!(BlockKind::HeavyWeightedPressurePlate.is_pressure_plate());
    assert!(!BlockKind::StoneButton.is_pressure_plate());
    assert!(!BlockKind::Lever.is_pressure_plate());
    assert!(BlockKind::LightWeightedPressurePlate.is_weighted_plate());
    assert!(!BlockKind::StonePressurePlate.is_weighted_plate());
    assert!(BlockKind::StonePressurePlate.is_living_only_plate());
    assert!(
      BlockKind::PolishedBlackstonePressurePlate.is_living_only_plate()
    );
    let oak = BlockKind::WoodPressurePlate(WoodType::Oak);
    assert!(!oak.is_living_only_plate(), "wood takes any entity");
    assert!(!BlockKind::HeavyWeightedPressurePlate.is_living_only_plate());
  }

  #[test]
  fn r301_the_switches_are_listed_once_after_the_redstone_wire() {
    let all = BlockKind::all();
    let wire = all
      .iter()
      .position(|k| *k == BlockKind::RedstoneWire)
      .expect("the Redstone Wire is listed");
    assert_eq!(all[wire + 1], BlockKind::Lever, "L2134 (R301)");
    assert_eq!(all[wire + 2], BlockKind::StoneButton, "L2135 (R301)");
    assert_eq!(all[wire + 3], BlockKind::PolishedBlackstoneButton);
    for k in [
      BlockKind::Lever,
      BlockKind::StoneButton,
      BlockKind::PolishedBlackstoneButton,
    ] {
      assert_eq!(all.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
  }

  #[test]
  fn r301_each_wooden_button_is_listed_once_after_its_gate() {
    let all = BlockKind::all();
    let buttons: Vec<BlockKind> = all
      .iter()
      .copied()
      .filter(|k| matches!(k, BlockKind::WoodButton(_)))
      .collect();
    assert_eq!(buttons.len(), 13, "L1650 (R301)");
    for wood in WoodType::ALL {
      let at = all
        .iter()
        .position(|k| *k == BlockKind::WoodButton(wood))
        .expect("listed");
      assert_eq!(
        all[at - 1],
        BlockKind::FenceGate(wood),
        "{wood:?} (R301)"
      );
    }
  }

  #[test]
  fn r301_the_button_and_switch_predicates_name_the_families() {
    assert!(BlockKind::StoneButton.is_button());
    assert!(BlockKind::PolishedBlackstoneButton.is_button());
    assert!(BlockKind::WoodButton(WoodType::Oak).is_button());
    assert!(!BlockKind::Lever.is_button());
    assert!(BlockKind::Lever.is_switch());
    assert!(BlockKind::WoodButton(WoodType::Warped).is_switch());
    assert!(!BlockKind::RedstoneWire.is_switch());
    assert!(!BlockKind::FenceGate(WoodType::Oak).is_switch());
  }

  #[test]
  fn r300_the_redstone_wire_is_listed_once_after_the_observer() {
    let all = BlockKind::all();
    let observer = all
      .iter()
      .position(|k| *k == BlockKind::Observer)
      .expect("the Observer is listed");
    assert_eq!(all[observer + 1], BlockKind::RedstoneWire, "L2125 (R300)");
    let wires = all
      .iter()
      .filter(|k| **k == BlockKind::RedstoneWire)
      .count();
    assert_eq!(wires, 1, "one Redstone Wire kind");
  }

  #[test]
  fn r259_the_wither_rose_is_listed_once_after_the_golden_dandelion() {
    let all = BlockKind::all();
    let rose = BlockKind::Flower(SmallFlower::WitherRose);
    assert_eq!(all.iter().filter(|k| **k == rose).count(), 1);
    let gold = BlockKind::Flower(SmallFlower::GoldenDandelion);
    let at = all.iter().position(|k| *k == gold).expect("the gold");
    assert_eq!(all[at + 1], rose, "L1685 (R259)");
  }

  #[test]
  fn r258_the_beacon_and_conduit_are_listed_once_each_at_the_end() {
    let all = BlockKind::all();
    let n = all.len();
    // R309 appends three pistons after the Conduit, R310 four rails after
    // them, R311 two tripwire kinds after the rails, R372 fourteen doors
    // after those, R373 fourteen trapdoors, and R374 fifty-two signs, so the
    // pair sits ninety-one and ninety places before the end.
    assert_eq!(all[n - 91], BlockKind::Beacon, "L1716 (R258)");
    assert_eq!(all[n - 90], BlockKind::Conduit, "L1716 (R258)");
    for kind in [BlockKind::Beacon, BlockKind::Conduit] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r256_nether_wart_plant_is_listed_once_after_the_beetroots() {
    let all = BlockKind::all();
    let wart = all
      .iter()
      .filter(|k| **k == BlockKind::Crop(CropKind::NetherWart))
      .count();
    assert_eq!(wart, 1, "one Nether Wart plant (L1687)");
    let beet = all
      .iter()
      .position(|k| *k == BlockKind::Crop(CropKind::Beetroots))
      .expect("the Beetroots are listed");
    assert_eq!(all[beet + 1], BlockKind::Crop(CropKind::NetherWart));
  }

  #[test]
  fn r255_nether_quartz_ore_is_listed_once_beside_nether_gold_ore() {
    let all = BlockKind::all();
    let quartz = all
      .iter()
      .filter(|k| **k == BlockKind::NetherQuartzOre)
      .count();
    assert_eq!(quartz, 1, "one Nether Quartz Ore (L1636)");
    let gold = all
      .iter()
      .position(|k| *k == BlockKind::NetherGoldOre)
      .expect("the Nether Gold Ore is listed");
    assert_eq!(all[gold + 1], BlockKind::NetherQuartzOre);
  }

  #[test]
  fn r253_the_campfires_pot_and_dried_ghast_are_listed_once_at_the_end() {
    // R258 appends the Beacon and the Conduit after the Dried Ghast, R309
    // appends three pistons after them, R310 four rails after those, R311
    // two tripwire kinds after the rails, R372 fourteen doors after those,
    // and R373 fourteen trapdoors, and R374 fifty-two signs, so the four
    // sit ninety-two to ninety-five places before the end.
    let all = BlockKind::all();
    let n = all.len();
    assert_eq!(all[n - 95], BlockKind::Campfire);
    assert_eq!(all[n - 94], BlockKind::SoulCampfire);
    assert_eq!(all[n - 93], BlockKind::DecoratedPot);
    assert_eq!(all[n - 92], BlockKind::DriedGhast);
    assert_eq!(all[n - 96], BlockKind::DragonEgg);
    for kind in [
      BlockKind::Campfire,
      BlockKind::SoulCampfire,
      BlockKind::DecoratedPot,
      BlockKind::DriedGhast,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r252_the_dripleaf_and_chorus_kinds_are_listed_once_after_the_stem() {
    let all = BlockKind::all();
    let stem = all
      .iter()
      .position(|k| *k == BlockKind::MushroomStem)
      .expect("a mushroom stem");
    assert_eq!(all[stem + 1], BlockKind::SmallDripleaf);
    assert_eq!(all[stem + 2], BlockKind::BigDripleaf);
    assert_eq!(all[stem + 3], BlockKind::BigDripleafStem);
    assert_eq!(all[stem + 4], BlockKind::ChorusPlant);
    assert_eq!(all[stem + 5], BlockKind::ChorusFlower);
    for kind in [
      BlockKind::SmallDripleaf,
      BlockKind::BigDripleaf,
      BlockKind::BigDripleafStem,
      BlockKind::ChorusPlant,
      BlockKind::ChorusFlower,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r251_the_six_vine_kinds_are_listed_once_after_the_vine() {
    let all = BlockKind::all();
    let vine = all
      .iter()
      .position(|k| *k == BlockKind::Vine)
      .expect("a vine");
    assert_eq!(all[vine + 1], BlockKind::CaveVines);
    assert_eq!(all[vine + 2], BlockKind::CaveVinesPlant);
    assert_eq!(all[vine + 3], BlockKind::WeepingVines);
    assert_eq!(all[vine + 4], BlockKind::WeepingVinesPlant);
    assert_eq!(all[vine + 5], BlockKind::TwistingVines);
    assert_eq!(all[vine + 6], BlockKind::TwistingVinesPlant);
    for kind in [
      BlockKind::CaveVines,
      BlockKind::CaveVinesPlant,
      BlockKind::WeepingVines,
      BlockKind::WeepingVinesPlant,
      BlockKind::TwistingVines,
      BlockKind::TwistingVinesPlant,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r250_the_speleothems_and_potent_sulfur_are_listed_once_after_resin() {
    let all = BlockKind::all();
    let resin = all
      .iter()
      .position(|k| *k == BlockKind::ResinBlock)
      .expect("a resin block");
    assert_eq!(all[resin + 1], BlockKind::PointedDripstone);
    assert_eq!(all[resin + 2], BlockKind::SulfurSpike);
    assert_eq!(all[resin + 3], BlockKind::PotentSulfur);
    for kind in [
      BlockKind::PointedDripstone,
      BlockKind::SulfurSpike,
      BlockKind::PotentSulfur,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r246_the_hopper_lectern_and_bell_are_listed_once_each() {
    let all = BlockKind::all();
    let crafter = all
      .iter()
      .position(|k| *k == BlockKind::Crafter)
      .expect("a crafter");
    assert_eq!(all[crafter + 1], BlockKind::Hopper);
    let stand = all
      .iter()
      .position(|k| *k == BlockKind::BrewingStand)
      .expect("a brewing stand");
    assert_eq!(all[stand + 1], BlockKind::Lectern);
    let damaged = all
      .iter()
      .position(|k| *k == BlockKind::DamagedAnvil)
      .expect("a damaged anvil");
    assert_eq!(all[damaged + 1], BlockKind::Bell);
    for kind in [BlockKind::Hopper, BlockKind::Lectern, BlockKind::Bell] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r245_the_cauldron_and_brewing_stand_are_listed_once_each() {
    let all = BlockKind::all();
    let table = all
      .iter()
      .position(|k| *k == BlockKind::EnchantingTable)
      .expect("an enchanting table");
    assert_eq!(all[table + 1], BlockKind::Cauldron);
    assert_eq!(all[table + 2], BlockKind::BrewingStand);
    for kind in [BlockKind::Cauldron, BlockKind::BrewingStand] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r244_the_crafter_and_enchanting_table_are_listed_once_each() {
    let all = BlockKind::all();
    let dropper = all
      .iter()
      .position(|k| *k == BlockKind::Dropper)
      .expect("a dropper");
    assert_eq!(all[dropper + 1], BlockKind::Crafter);
    let anchor = all
      .iter()
      .position(|k| *k == BlockKind::RespawnAnchor)
      .expect("a respawn anchor");
    assert_eq!(all[anchor + 1], BlockKind::EnchantingTable);
    for kind in [BlockKind::Crafter, BlockKind::EnchantingTable] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r307_the_triggered_blocks_are_the_dispenser_dropper_and_crafter() {
    let triggered: Vec<BlockKind> = BlockKind::all()
      .iter()
      .copied()
      .filter(|k| k.is_triggered_block())
      .collect();
    assert_eq!(
      triggered,
      [BlockKind::Dispenser, BlockKind::Dropper, BlockKind::Crafter]
    );
    assert!(!BlockKind::Chest.is_triggered_block());
    assert!(!BlockKind::Repeater.is_triggered_block());
  }

  #[test]
  fn r243_the_anvil_kinds_are_listed_once_after_the_copper_bulbs() {
    let all = BlockKind::all();
    let bulb = all
      .iter()
      .position(|k| *k == BlockKind::CopperBulb(CopperStage::Oxidized))
      .expect("an oxidized copper bulb");
    assert_eq!(all[bulb + 1], BlockKind::Anvil);
    assert_eq!(all[bulb + 2], BlockKind::ChippedAnvil);
    assert_eq!(all[bulb + 3], BlockKind::DamagedAnvil);
    for kind in [
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?} is listed once");
    }
  }

  #[test]
  fn r242_trapped_and_copper_chests_are_listed_once_each() {
    let all = BlockKind::all();
    let chest = all
      .iter()
      .position(|k| *k == BlockKind::Chest)
      .expect("a chest");
    assert_eq!(all[chest + 1], BlockKind::TrappedChest);
    for stage in CopperStage::ALL {
      let found = all
        .iter()
        .filter(|k| **k == BlockKind::CopperChest(stage))
        .count();
      assert_eq!(found, 1, "{stage:?} copper chest");
    }
  }

  #[test]
  fn r242_is_chest_covers_the_three_chest_families() {
    assert!(BlockKind::Chest.is_chest());
    assert!(BlockKind::TrappedChest.is_chest());
    for stage in CopperStage::ALL {
      assert!(BlockKind::CopperChest(stage).is_chest(), "{stage:?}");
    }
    assert!(!BlockKind::Barrel.is_chest());
    assert!(!BlockKind::ShulkerBox.is_chest());
  }

  #[test]
  fn r247_is_shulker_box_covers_plain_and_dyed_boxes() {
    assert!(BlockKind::ShulkerBox.is_shulker_box());
    for color in DyeColor::ALL {
      let kind = BlockKind::DyedShulkerBox(color);
      assert!(kind.is_shulker_box(), "{color:?}");
    }
    assert!(!BlockKind::Chest.is_shulker_box());
    assert!(!BlockKind::Barrel.is_shulker_box());
    assert!(!BlockKind::Air.is_shulker_box());
  }

  #[test]
  fn r241_the_suspicious_kinds_are_listed_once_after_the_gravel() {
    let all = BlockKind::all();
    let gravel = all
      .iter()
      .position(|k| *k == BlockKind::Gravel)
      .expect("a gravel");
    assert_eq!(all[gravel + 1], BlockKind::SuspiciousSand);
    assert_eq!(all[gravel + 2], BlockKind::SuspiciousGravel);
    assert_eq!(all[gravel + 3], BlockKind::Clay);
    for kind in [BlockKind::SuspiciousSand, BlockKind::SuspiciousGravel] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r240_the_anchor_bulbs_and_dragon_egg_are_listed_once_each() {
    let all = BlockKind::all();
    let grindstone = all
      .iter()
      .position(|k| *k == BlockKind::Grindstone)
      .expect("a grindstone");
    assert_eq!(all[grindstone + 1], BlockKind::RespawnAnchor);
    let lightning = all
      .iter()
      .position(|k| *k == BlockKind::LightningRod(CopperStage::Oxidized))
      .expect("an oxidized lightning rod");
    assert_eq!(
      all[lightning + 1],
      BlockKind::CopperBulb(CopperStage::Unaffected)
    );
    for stage in CopperStage::ALL {
      let found = all
        .iter()
        .filter(|k| **k == BlockKind::CopperBulb(stage))
        .count();
      assert_eq!(found, 1, "{stage:?} copper bulb");
    }
    let eggs = all.iter().filter(|k| **k == BlockKind::DragonEgg).count();
    assert_eq!(eggs, 1, "the dragon egg");
    // R253 appends four kinds after the Dragon Egg, R258 appends two more,
    // R309 appends three, R310 four, R311 two, R372 fourteen doors, and
    // R373 fourteen trapdoors, and R374 fifty-two signs, so it is
    // ninety-sixth from the end.
    assert_eq!(all[all.len() - 96], BlockKind::DragonEgg);
  }

  #[test]
  fn r239_the_new_decorative_kinds_are_listed_once_after_the_bookshelf() {
    let all = BlockKind::all();
    let shelf = all
      .iter()
      .position(|k| *k == BlockKind::Bookshelf)
      .expect("a bookshelf");
    assert_eq!(all[shelf + 1], BlockKind::ChiseledBookshelf);
    assert_eq!(all[shelf + 2], BlockKind::Cake);
    assert_eq!(all[shelf + 3], BlockKind::FlowerPot);
    for kind in [
      BlockKind::ChiseledBookshelf,
      BlockKind::Cake,
      BlockKind::FlowerPot,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r238_the_water_life_kinds_are_listed_once_after_the_lily_pad() {
    let all = BlockKind::all();
    let lily = all
      .iter()
      .position(|k| *k == BlockKind::LilyPad)
      .expect("a lily pad");
    assert_eq!(all[lily + 1], BlockKind::SeaPickle);
    assert_eq!(all[lily + 2], BlockKind::TurtleEgg);
    assert_eq!(all[lily + 3], BlockKind::Frogspawn);
    for kind in [
      BlockKind::SeaPickle,
      BlockKind::TurtleEgg,
      BlockKind::Frogspawn,
    ] {
      let found = all.iter().filter(|k| **k == kind).count();
      assert_eq!(found, 1, "{kind:?}");
    }
  }

  #[test]
  fn r237_shulker_boxes_are_listed_once_each_after_the_barrel() {
    let all = BlockKind::all();
    let barrel = all
      .iter()
      .position(|k| *k == BlockKind::Barrel)
      .expect("a barrel");
    assert_eq!(all[barrel + 1], BlockKind::ShulkerBox);
    for color in DyeColor::ALL {
      let found = all
        .iter()
        .filter(|k| **k == BlockKind::DyedShulkerBox(color))
        .count();
      assert_eq!(found, 1, "{color:?} shulker box");
    }
  }

  #[test]
  fn r235_candles_are_listed_once_each_after_the_beds() {
    let all = BlockKind::all();
    let bed = all
      .iter()
      .position(|k| *k == BlockKind::Bed(DyeColor::Black))
      .expect("a black bed");
    assert_eq!(all[bed + 1], BlockKind::Candle);
    for color in DyeColor::ALL {
      let found = all
        .iter()
        .filter(|k| **k == BlockKind::DyedCandle(color))
        .count();
      assert_eq!(found, 1, "{color:?} candle");
    }
  }

  #[test]
  fn r260_candle_cakes_are_listed_once_each_after_the_dyed_candles() {
    let all = BlockKind::all();
    let dyed = all
      .iter()
      .position(|k| *k == BlockKind::DyedCandle(DyeColor::Black))
      .expect("a black candle");
    assert_eq!(all[dyed + 1], BlockKind::CandleCake);
    let plain = all.iter().filter(|k| **k == BlockKind::CandleCake).count();
    assert_eq!(plain, 1, "the plain candle cake");
    for color in DyeColor::ALL {
      let found = all
        .iter()
        .filter(|k| **k == BlockKind::DyedCandleCake(color))
        .count();
      assert_eq!(found, 1, "{color:?} candle cake");
    }
  }
}
