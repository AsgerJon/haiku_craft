//! Content: the root that owns every catalog.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::LazyLock;

use haiku_core::Rng;

use crate::blocks::block_row::BlockRow;
use crate::catalog::biomes::nether_biomes::NETHER_BIOMES;
use crate::catalog::biomes::overworld_biomes::OVERWORLD_BIOMES;
use crate::catalog::blocks::banners::BANNER_ROWS;
use crate::catalog::blocks::containers_and_stations::CONTAINERS_AND_STATIONS;
use crate::catalog::blocks::corals::CORAL_ROWS;
use crate::catalog::blocks::decorative_and_misc::DECORATIVE_AND_MISC;
use crate::catalog::blocks::dyed_blocks::DYED_BLOCKS;
use crate::catalog::blocks::glass::GLASS;
use crate::catalog::blocks::great_ship::GREAT_SHIP;
use crate::catalog::blocks::leaves_and_saplings::LEAVES_AND_SAPLINGS;
use crate::catalog::blocks::lighting::LIGHTING;
use crate::catalog::blocks::metal_and_copper::METAL_AND_COPPER;
use crate::catalog::blocks::ores_and_minerals::ORES_AND_MINERALS;
use crate::catalog::blocks::plants_and_crops::PLANTS_AND_CROPS;
use crate::catalog::blocks::potted_plants::POTTED_ROWS;
use crate::catalog::blocks::signs::SIGN_ROWS;
use crate::catalog::blocks::soil_sand_snow_ice::SOIL_SAND_SNOW_ICE;
use crate::catalog::blocks::stairs_slabs_walls::STAIRS_SLABS_WALLS;
use crate::catalog::blocks::stone_and_rock::STONE_AND_ROCK;
use crate::catalog::blocks::stronghold::STRONGHOLD;
use crate::catalog::blocks::tally_gate::TALLY_GATES;
use crate::catalog::blocks::technical_and_fluids::TECHNICAL_AND_FLUIDS;
use crate::catalog::blocks::tool_conversions::TOOL_CONVERSIONS;
use crate::catalog::blocks::wood_families::WOOD_FAMILIES;
use crate::catalog::combat::damage_types::DAMAGE_TYPES;
use crate::catalog::combat::status_effects::STATUS_EFFECTS;
use crate::catalog::items::armor::ARMOR;
use crate::catalog::items::armor_materials::ARMOR_MATERIALS;
use crate::catalog::items::food::FOOD;
use crate::catalog::items::materials::MATERIALS;
use crate::catalog::items::boats::BOATS;
use crate::catalog::items::chest_boats::CHEST_BOATS;
use crate::catalog::items::flight::FLIGHT;
use crate::catalog::items::shield_and_bow::SHIELD_AND_BOW;
use crate::catalog::items::tool_materials::TOOL_MATERIALS;
use crate::catalog::items::tools::TOOLS;
use crate::catalog::items::utility::UTILITY;
use crate::catalog::items::patterns::PATTERNS;
use crate::catalog::items::super_pearl::SUPER_PEARL;
use crate::catalog::items::trims::TRIMS;
use crate::catalog::mobs::roster::ROSTER;
use crate::catalog::recipes::blasting_and_smoking::BLASTING_AND_SMOKING;
use crate::catalog::recipes::brewing::BREWING;
use crate::catalog::recipes::boat_recipes::BOAT_RECIPES;
use crate::catalog::recipes::flight_recipes::FLIGHT_RECIPES;
use crate::catalog::recipes::building_recipes::BUILDING_RECIPES;
use crate::catalog::recipes::chest_boat_recipes::CHEST_BOAT_RECIPES;
use crate::catalog::recipes::fuels::FUELS;
use crate::catalog::recipes::smelting::SMELTING;
use crate::catalog::recipes::stonecutting_recipes::STONECUTTING_RECIPES;
use crate::catalog::recipes::tool_and_armor_recipes::TOOL_AND_ARMOR_RECIPES;
use crate::catalog::recipes::arms_recipes::ARMS_RECIPES;
use crate::catalog::recipes::dye_recipes::DYE_RECIPES;
use crate::catalog::tags::block_tags::BLOCK_TAGS;
use crate::catalog::tags::item_tags::ITEM_TAGS;
use crate::items::item_row::ItemRow;
use crate::{
  ArmorMaterial, Biome, BiomeDef, BlockDef, BlockId, BlockKind, BlockLoot,
  BlockRegistry, BlockStateId, BlockTag, BrewingBook, CookingBook,
  CookingKind,
  DamageType, DropContext, FoodKind, HarvestTier, ItemDrop, ItemId, ItemKind,
  ItemRegistry, MiningSpeed, MobDef, MobKind, PropertyKey, RecipeBook,
  SilkRule, SlabType, StatusEffect, StonecuttingBook, StonecuttingRecipe,
  TagRegistry, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Mining speed by hand or with an unsuited item (L1445).
pub(crate) const HAND_SPEED: f32 = 1.0;

/// Sword and shears speed on Cobweb (L2485, L2446; the block breaking
/// spec, sections 4 and 10: "both speed 15", 8 ticks). R481 had given the
/// shears 30 by the user's rule of that day; the block breaking spec is
/// the newer word (R517).
const COBWEB_SPEED: f32 = 15.0;

/// Sword speed on the sword-efficient blocks (L2485, 6.3.2).
const SWORD_EFFICIENT_SPEED: f32 = 1.5;

/// Shears speed on leaves (L2446). L1784 says 14; the detailed section
/// L2446 wins, a spec conflict recorded in R462.
const SHEARS_LEAVES_SPEED: f32 = 15.0;

/// Shears speed on wool, carpets, wool slabs, and wool stairs (L2446).
const SHEARS_WOOL_SPEED: f32 = 5.0;

/// Shears speed on Vine and Glow Lichen (L2446, minor on L1784).
const SHEARS_MINOR_SPEED: f32 = 2.0;

/// Sticks dropped by leaves: 1 to 2 (L1677).
const LEAF_STICKS: (i32, i32) = (1, 2);

/// Seed rolls of a broken stem (APPROX; (L1692) gives no numbers).
const STEM_SEED_ROLLS: u8 = 3;

/// A stem's seed chance per roll is (age + 1) / 15 (APPROX).
const STEM_SEED_DIVISOR: f64 = 15.0;

/// How many missing names a completeness panic prints.
const MISSING_SHOWN: usize = 12;

/// The block tables in registration order; Air comes first.
const BLOCK_TABLES: &[&[BlockRow]] = &[
  TECHNICAL_AND_FLUIDS,
  STONE_AND_ROCK,
  STAIRS_SLABS_WALLS,
  SOIL_SAND_SNOW_ICE,
  ORES_AND_MINERALS,
  WOOD_FAMILIES,
  LEAVES_AND_SAPLINGS,
  PLANTS_AND_CROPS,
  GLASS,
  DYED_BLOCKS,
  METAL_AND_COPPER,
  LIGHTING,
  CONTAINERS_AND_STATIONS,
  DECORATIVE_AND_MISC,
  SIGN_ROWS,
  BANNER_ROWS,
  CORAL_ROWS,
  POTTED_ROWS,
  STRONGHOLD,
  GREAT_SHIP,
  TALLY_GATES,
];

/// The non-block item tables; block items come from the block rows.
const ITEM_TABLES: &[&[ItemRow]] =
  &[
    TOOLS, ARMOR, SHIELD_AND_BOW, FOOD, MATERIALS, UTILITY, BOATS, FLIGHT,
    CHEST_BOATS,
    TRIMS,
    PATTERNS,
    SUPER_PEARL,
  ];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every static catalog, built once (architecture 3.2, 4.10).
#[derive(Clone, PartialEq)]
pub struct Content {
  /// Blocks and states.
  pub blocks: BlockRegistry,
  /// Items.
  pub items: ItemRegistry,
  /// Crafting recipes.
  pub recipes: RecipeBook,
  /// Furnace-style recipes.
  pub cooking: CookingBook,
  /// Brewing recipes (Spec 7.6).
  pub brewing: BrewingBook,
  /// Stonecutter conversions (Spec 7.3).
  pub stonecutting: StonecuttingBook,
  /// Block and item tags.
  pub tags: TagRegistry,
  mobs: Vec<MobDef>,
  biomes: Vec<BiomeDef>,
  conversions: HashMap<(ToolKind, BlockKind), BlockKind>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The one shared catalog behind `Content::get`.
static CONTENT: LazyLock<Content> = LazyLock::new(Content::build);

impl Content {
  /// The shared catalog, built on first use.
  ///
  /// # Panics
  ///
  /// As `Content::build`.
  pub fn get() -> &'static Content {
    &CONTENT
  }

  /// Builds every catalog from the catalog tables.
  ///
  /// # Panics
  ///
  /// When any table row is invalid (the registry builders say how),
  /// or when a closed enumeration member has no row: every
  /// `BlockKind::all` member, every `ItemKind::all_without_blocks`
  /// member, every mob, biome, damage type, status effect, tool
  /// material, and armour material.
  pub fn build() -> Content {
    let blocks = BlockRegistry::build(BLOCK_TABLES);
    require_all("block", BlockKind::all(), |k| blocks.try_id(*k).is_some());
    let mut items = ItemRegistry::build(&blocks, ITEM_TABLES);
    require_all("item", ItemKind::all_without_blocks(), |k| {
      items.try_id(*k).is_some()
    });
    let tags =
      TagRegistry::build(&blocks, &items, &[BLOCK_TAGS], &[ITEM_TAGS]);
    for row in FUELS {
      for &id in &row.item.resolve(&items, &tags).items {
        items.set_fuel(id, row.ticks);
      }
    }
    let recipes = RecipeBook::build(
      &items,
      &tags,
      &[
        TOOL_AND_ARMOR_RECIPES,
        BUILDING_RECIPES,
        BOAT_RECIPES,
        FLIGHT_RECIPES,
        CHEST_BOAT_RECIPES,
        DYE_RECIPES,
        ARMS_RECIPES,
      ],
    );
    let cooking =
      CookingBook::build(&items, &tags, &[SMELTING, BLASTING_AND_SMOKING]);
    let brewing = BrewingBook::build(&items, BREWING);
    let stonecutting = StonecuttingBook::build(&items, STONECUTTING_RECIPES);
    let mobs = one_row_each("mob", &MobKind::ALL, ROSTER, |d| d.kind);
    let biome_rows: Vec<BiomeDef> =
      OVERWORLD_BIOMES.iter().chain(NETHER_BIOMES).cloned().collect();
    let biomes =
      one_row_each("biome", &Biome::ALL, &biome_rows, |d| d.biome);
    one_row_each("damage type", &DamageType::ALL, DAMAGE_TYPES, |d| d.kind);
    one_row_each("status effect", &StatusEffect::ALL, STATUS_EFFECTS, |d| {
      d.effect
    });
    one_row_each("tool material", &ToolMaterial::ALL, TOOL_MATERIALS, |d| {
      d.material
    });
    one_row_each(
      "armor material",
      &ArmorMaterial::ALL,
      ARMOR_MATERIALS,
      |d| d.material,
    );
    let conversions = build_conversions(&blocks);
    Content {
      blocks,
      items,
      recipes,
      cooking,
      brewing,
      stonecutting,
      tags,
      mobs,
      biomes,
      conversions,
    }
  }

  /// The data of mob `kind`.
  ///
  /// # Panics
  ///
  /// When `MobKind::ALL` does not list `kind`, a broken catalog
  /// invariant (the build gives every listed mob its row).
  pub fn mob(&self, kind: MobKind) -> &MobDef {
    let i = MobKind::ALL
      .iter()
      .position(|&k| k == kind)
      .expect("ALL lists every mob");
    &self.mobs[i]
  }

  /// The data of `biome`.
  ///
  /// # Panics
  ///
  /// When `Biome::ALL` does not list `biome`, a broken catalog
  /// invariant (the build gives every listed biome its row).
  pub fn biome(&self, biome: Biome) -> &BiomeDef {
    let i = Biome::ALL
      .iter()
      .position(|&b| b == biome)
      .expect("ALL lists every biome");
    &self.biomes[i]
  }

  /// Mining speed and correctness of `tool` on `state` (Spec 6.2.3).
  ///
  /// `tool` is the held item, `None` for an empty hand.
  ///
  /// # Panics
  ///
  /// When `state` or `tool` is not registered.
  pub fn mining_speed(
    &self,
    tool: Option<ItemId>,
    state: BlockStateId,
  ) -> MiningSpeed {
    let id = self.blocks.block_of(state);
    let def = self.blocks.def(id);
    let free = !def.requires_tool;
    let plain = |speed: f32| MiningSpeed {
      speed,
      correct: free,
    };
    let Some(tool) = tool else {
      return plain(HAND_SPEED);
    };
    let cobweb = def.kind == BlockKind::Cobweb;
    match self.items.def(tool).kind {
      ItemKind::Tool(ToolKind::Sword, _) => {
        if cobweb {
          MiningSpeed {
            speed: COBWEB_SPEED,
            correct: def.harvest_tier != HarvestTier::Never,
          }
        } else if self.tags.block_has(BlockTag::SwordEfficient, id) {
          plain(SWORD_EFFICIENT_SPEED)
        } else {
          plain(HAND_SPEED)
        }
      }
      ItemKind::Tool(kind, material) => {
        if def.mineable == Some(kind) {
          MiningSpeed {
            speed: material.speed(),
            correct: free || material.can_harvest(def.harvest_tier),
          }
        } else {
          plain(HAND_SPEED)
        }
      }
      ItemKind::Shears => {
        if cobweb {
          MiningSpeed {
            speed: COBWEB_SPEED,
            correct: def.harvest_tier != HarvestTier::Never,
          }
        } else if self.tags.block_has(BlockTag::Leaves, id) {
          plain(SHEARS_LEAVES_SPEED)
        } else if self.tags.block_has(BlockTag::ShearsEfficient, id) {
          plain(SHEARS_WOOL_SPEED)
        } else if self.tags.block_has(BlockTag::ShearsMinor, id) {
          plain(SHEARS_MINOR_SPEED)
        } else {
          plain(HAND_SPEED)
        }
      }
      _ => plain(HAND_SPEED),
    }
  }

  /// The items breaking `state` drops (Spec 4.1.3).
  ///
  /// Never returns a zero count (R73). Under an explosion each drop is
  /// lost with chance 1 / radius (L1465). A block that needs a tool gives
  /// nothing without it, with Silk Touch neither (L1444, R675).
  ///
  /// # Panics
  ///
  /// When `state` is not registered, a loot item is not registered,
  /// or the explosion radius is not positive.
  pub fn block_drops(
    &self,
    state: BlockStateId,
    ctx: DropContext,
    rng: &mut Rng,
  ) -> Vec<ItemDrop> {
    let id = self.blocks.block_of(state);
    let def = self.blocks.def(id);
    if def.requires_tool && !ctx.tool_correct {
      return Vec::new();
    }
    let silk = if ctx.silk_touch {
      self.silk_drop(id, def, state)
    } else {
      None
    };
    let mut out = match silk {
      Some(whole) => vec![whole],
      None => self.loot(id, def, state, ctx, rng),
    };
    if let Some(radius) = ctx.explosion_radius {
      assert!(radius > 0.0, "explosion radius {radius} is not positive");
      let lose = 1.0 / f64::from(radius);
      out.retain(|_| !rng.chance(lose));
    }
    out
      .into_iter()
      .filter(|&(_, count)| count > 0)
      .map(|(item, count)| ItemDrop { item, count })
      .collect()
  }

  /// What Silk Touch takes in place of the loot: the block's own item, and
  /// how many of it. `None` where Silk Touch makes no difference, so the
  /// loot rule holds (`SilkRule`; L1466, R675).
  ///
  /// # Panics
  ///
  /// When `state` is not registered.
  fn silk_drop(
    &self,
    id: BlockId,
    def: &BlockDef,
    state: BlockStateId,
  ) -> Option<(ItemId, u8)> {
    let own = self.items.block_item(id)?;
    match def.silk {
      SilkRule::NoDifference => return None,
      SilkRule::Itself => return Some((own, 1)),
      SilkRule::ByLoot => {}
    }
    match def.loot {
      BlockLoot::Itself
      | BlockLoot::Nothing
      | BlockLoot::Item { .. }
      | BlockLoot::ItemChance { .. }
      | BlockLoot::Chance { .. }
      | BlockLoot::ToolOr { .. }
      | BlockLoot::Leaves { .. } => Some((own, 1)),
      // The layer item, one for each layer (L1611; the count is APPROX,
      // as the snowballs of the same line are one for each layer).
      BlockLoot::SnowLayers { .. } => {
        let layers = self
          .blocks
          .value(state, PropertyKey::Layers)
          .expect("SnowLayers needs Layers (validated)");
        Some((own, layers))
      }
      // These give the block itself already: as often as it is there, and
      // a block of two halves from one of them only.
      BlockLoot::Slab
      | BlockLoot::LowerHalf
      | BlockLoot::BedHead
      | BlockLoot::Amount { .. } => None,
      // Plants that shears take, and what grows from a seed (`SilkRule`).
      BlockLoot::ShearsOr { .. }
      | BlockLoot::Crop { .. }
      | BlockLoot::Stem { .. }
      | BlockLoot::Potted { .. } => None,
    }
  }

  /// The raw (item, count) rolls of a block's loot rule, with what
  /// Fortune changes about them (`FortuneRule`, R675).
  fn loot(
    &self,
    id: BlockId,
    def: &BlockDef,
    state: BlockStateId,
    ctx: DropContext,
    rng: &mut Rng,
  ) -> Vec<(ItemId, u8)> {
    let own = || -> ItemId {
      self.items.block_item(id).unwrap_or_else(|| {
        panic!("{} drops itself but has no item", def.name)
      })
    };
    let item = |k: ItemKind| self.items.id(k);
    let value = |key: PropertyKey| -> u8 {
      self
        .blocks
        .value(state, key)
        .unwrap_or_else(|| panic!("{} loot reads {key:?}", def.name))
    };
    let mut out = Vec::new();
    match def.loot {
      BlockLoot::Itself => out.push((own(), 1)),
      BlockLoot::Nothing => {}
      BlockLoot::Item { item: k, min, max } => {
        let n = roll(rng, min, max);
        out.push((item(k), def.fortune.count(n, ctx.fortune, rng)));
      }
      BlockLoot::ItemChance {
        item: k,
        min,
        max,
        chance,
      } => {
        let chance = def.fortune.chance(chance, ctx.fortune);
        if rng.chance(f64::from(chance)) {
          out.push((item(k), roll(rng, min, max)));
        } else {
          out.push((own(), 1));
        }
      }
      BlockLoot::Chance {
        item: k,
        chance,
        otherwise,
      } => {
        let chance = def.fortune.chance(chance, ctx.fortune);
        let pick = if rng.chance(f64::from(chance)) {
          k
        } else {
          otherwise
        };
        out.push((item(pick), 1));
      }
      BlockLoot::ShearsOr {
        sheared,
        sheared_count,
        otherwise,
        chance,
        min,
        max,
      } => {
        if ctx.shears {
          out.push((item(sheared), sheared_count));
        } else if rng.chance(f64::from(chance)) {
          let n = roll(rng, min, max);
          let n = def.fortune.count(n, ctx.fortune, rng);
          out.push((item(otherwise), n));
        }
      }
      BlockLoot::ToolOr {
        tools,
        item: k,
        count,
        otherwise,
        otherwise_count,
      } => {
        if ctx.tool.is_some_and(|t| tools.contains(&t)) {
          let n = def.fortune.count(count, ctx.fortune, rng);
          out.push((item(k), n));
        } else {
          out.push((item(otherwise), otherwise_count));
        }
      }
      BlockLoot::Leaves {
        sapling,
        sapling_chance,
        stick_chance,
        apple_chance,
      } => {
        if ctx.shears {
          out.push((own(), 1));
          return out;
        }
        let [sapling_chance, stick_chance, apple_chance] =
          def.fortune.leaf_chances(
            [sapling_chance, stick_chance, apple_chance],
            ctx.fortune,
          );
        if let Some(s) = sapling {
          if rng.chance(f64::from(sapling_chance)) {
            out.push((item(s), 1));
          }
        }
        if rng.chance(f64::from(stick_chance)) {
          let n = rng.range_i32(LEAF_STICKS.0, LEAF_STICKS.1) as u8;
          out.push((item(ItemKind::Stick), n));
        }
        if rng.chance(f64::from(apple_chance)) {
          out.push((item(ItemKind::Food(FoodKind::Apple)), 1));
        }
      }
      BlockLoot::SnowLayers { per_layer } => {
        out.push((item(per_layer), value(PropertyKey::Layers)));
      }
      BlockLoot::Slab => {
        let double =
          value(PropertyKey::SlabType) == SlabType::Double.index();
        out.push((own(), if double { 2 } else { 1 }));
      }
      BlockLoot::LowerHalf => {
        if value(PropertyKey::DoubleBlockHalf) == 0 {
          out.push((own(), 1));
        }
      }
      BlockLoot::BedHead => {
        if value(PropertyKey::BedPart) == 1 {
          out.push((own(), 1));
        }
      }
      BlockLoot::Crop {
        ripe_age,
        crop,
        ripe_min,
        ripe_max,
        seed,
        seed_min,
        seed_max,
        rare,
      } => {
        if value(PropertyKey::Age) < ripe_age {
          let young = match seed {
            Some(s) => s,
            None => crop,
          };
          out.push((item(young), 1));
          return out;
        }
        // Fortune adds to the seeds of a crop that has seeds, and to the
        // crop itself where the crop is its own seed (L1689, L1690).
        // APPROX for the seeds: L1467 names crops and not which part.
        // APPROX: none for a young crop, or planting one and breaking it
        // at once would multiply it.
        let grown = roll(rng, ripe_min, ripe_max);
        match seed {
          Some(s) => {
            out.push((item(crop), grown));
            let n = roll(rng, seed_min, seed_max);
            out.push((item(s), def.fortune.count(n, ctx.fortune, rng)));
          }
          None => {
            let n = def.fortune.count(grown, ctx.fortune, rng);
            out.push((item(crop), n));
          }
        }
        if let Some((k, chance)) = rare {
          if rng.chance(f64::from(chance)) {
            out.push((item(k), 1));
          }
        }
      }
      BlockLoot::Amount { key } => out.push((own(), value(key))),
      // R377: the flower pot item and the plant it holds (L1741).
      BlockLoot::Potted { plant } => {
        out.push((item(ItemKind::Block(BlockKind::FlowerPot)), 1));
        out.push((item(plant), 1));
      }
      BlockLoot::Stem { seed } => {
        let age = value(PropertyKey::Age);
        let p = (f64::from(age) + 1.0) / STEM_SEED_DIVISOR;
        let n = (0..STEM_SEED_ROLLS).filter(|_| rng.chance(p)).count();
        out.push((item(seed), n as u8));
      }
    }
    out
  }

  /// Experience from mining `state` (Spec 4.4.4).
  ///
  /// None without the tool the block needs, and none with Silk Touch,
  /// whatever the block gives (L1616, L4852; R675). Fortune changes
  /// nothing about it.
  ///
  /// # Panics
  ///
  /// When `state` is not registered.
  pub fn block_xp(
    &self,
    state: BlockStateId,
    ctx: DropContext,
    rng: &mut Rng,
  ) -> u32 {
    let def = self.blocks.def(self.blocks.block_of(state));
    let harvested = ctx.tool_correct || !def.requires_tool;
    match def.xp {
      Some((lo, hi)) if harvested && !ctx.silk_touch => {
        u32::from(roll(rng, lo, hi))
      }
      _ => 0,
    }
  }

  /// What an axe turns `b` into (Spec 6.2.5), if anything.
  pub fn stripped(&self, b: BlockKind) -> Option<BlockKind> {
    self.conversions.get(&(ToolKind::Axe, b)).copied()
  }

  /// What a hoe turns `b` into (Spec 6.2.5), if anything.
  pub fn tilled(&self, b: BlockKind) -> Option<BlockKind> {
    self.conversions.get(&(ToolKind::Hoe, b)).copied()
  }

  /// What a shovel turns `b` into (Spec 6.2.5), if anything.
  pub fn flattened(&self, b: BlockKind) -> Option<BlockKind> {
    self.conversions.get(&(ToolKind::Shovel, b)).copied()
  }

  /// The cooked form of `item`: its smelting result (Spec 8.6.1).
  pub fn cooked(&self, item: ItemId) -> Option<ItemId> {
    self
      .cooking
      .find(CookingKind::Smelting, item)
      .map(|r| r.result)
  }

  /// The stonecutter options for `input`, in table order (Spec 7.3).
  ///
  /// The list is empty when the table has no row for `input`; each
  /// use of an option takes one `input` and yields its `count`.
  pub fn stonecutting_options(
    &self,
    input: ItemId,
  ) -> Vec<&StonecuttingRecipe> {
    self.stonecutting.options(input)
  }
}

impl fmt::Debug for Content {
  /// Registry counts only, so failing assertions stay short (R55).
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Content")
      .field("blocks", &self.blocks.len())
      .field("states", &self.blocks.state_count())
      .field("items", &self.items.len())
      .field("recipes", &self.recipes.all().len())
      .field("cooking", &self.cooking.all().len())
      .field("stonecutting", &self.stonecutting.all().len())
      .field("mobs", &self.mobs.len())
      .field("biomes", &self.biomes.len())
      .finish()
  }
}

/// A uniform count in `lo..=hi`.
fn roll(rng: &mut Rng, lo: u8, hi: u8) -> u8 {
  rng.range_i32(i32::from(lo), i32::from(hi)) as u8
}

/// Panics, naming them, unless every member of `all` is present.
fn require_all<T: fmt::Debug>(
  what: &str,
  all: Vec<T>,
  present: impl Fn(&T) -> bool,
) {
  let missing: Vec<T> = all.into_iter().filter(|k| !present(k)).collect();
  assert!(
    missing.is_empty(),
    "catalog incomplete: {} {what} kinds have no row, first {:?}",
    missing.len(),
    &missing[..missing.len().min(MISSING_SHOWN)]
  );
}

/// The rows of `table` in the order of `all`, exactly one per member.
fn one_row_each<K, D>(
  what: &str,
  all: &[K],
  table: &[D],
  key: impl Fn(&D) -> K,
) -> Vec<D>
where
  K: Copy + PartialEq + fmt::Debug,
  D: Clone,
{
  for (i, row) in table.iter().enumerate() {
    let k = key(row);
    assert!(all.contains(&k), "{what} row for {k:?} is not a member");
    assert!(
      !table[i + 1..].iter().any(|r| key(r) == k),
      "{what} {k:?} has two rows"
    );
  }
  let missing: Vec<K> = all
    .iter()
    .copied()
    .filter(|k| !table.iter().any(|r| key(r) == *k))
    .collect();
  assert!(
    missing.is_empty(),
    "catalog incomplete: {what} rows missing for {missing:?}"
  );
  all
    .iter()
    .map(|k| {
      table
        .iter()
        .find(|r| key(r) == *k)
        .expect("checked above")
        .clone()
    })
    .collect()
}

/// The tool conversion map, validated.
///
/// # Panics
///
/// When a row uses a tool other than Axe, Hoe, or Shovel, names an
/// unregistered block, or repeats a (tool, block) pair.
fn build_conversions(
  blocks: &BlockRegistry,
) -> HashMap<(ToolKind, BlockKind), BlockKind> {
  let mut map = HashMap::new();
  let tools: HashSet<ToolKind> =
    [ToolKind::Axe, ToolKind::Hoe, ToolKind::Shovel].into();
  for row in TOOL_CONVERSIONS {
    assert!(
      tools.contains(&row.tool),
      "{:?} has no block conversions (Spec 6.2.5)",
      row.tool
    );
    blocks.id(row.from);
    blocks.id(row.to);
    assert!(
      map.insert((row.tool, row.from), row.to).is_none(),
      "{:?} on {:?} has two conversions",
      row.tool,
      row.from
    );
  }
  map
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::recipes::recipe::Recipe;
  use crate::recipes::recipe_row::RecipeRow;
  use crate::{
    ArmorPiece, BlockModel, CookingKind, CopperStage, DyeColor, FluidKind,
    HarvestTier, ItemId, ItemTag, ItemUse, LeafType, MineralKind, Rarity,
    RockKind, StateFlags, ToolKind,
  };
  use std::hash::Hash;

  /// Panics unless every member of `all` has exactly one row in
  /// `rows` and no row names a kind outside `all`.
  fn exactly_one_each<K>(what: &str, all: &[K], rows: &[K])
  where
    K: Copy + Eq + Hash + fmt::Debug,
  {
    let mut counts: HashMap<K, usize> = HashMap::new();
    for &k in rows {
      *counts.entry(k).or_insert(0) += 1;
    }
    let outside: Vec<K> =
      rows.iter().copied().filter(|k| !all.contains(k)).collect();
    let missing: Vec<K> = all
      .iter()
      .copied()
      .filter(|k| !counts.contains_key(k))
      .collect();
    let repeated: Vec<(K, usize)> = counts
      .iter()
      .filter(|&(_, &n)| n > 1)
      .map(|(&k, &n)| (k, n))
      .collect();
    assert!(outside.is_empty(), "{what} rows outside ALL: {outside:?}");
    assert!(missing.is_empty(), "{what} kinds missing: {missing:?}");
    assert!(repeated.is_empty(), "{what} kinds repeated: {repeated:?}");
    assert_eq!(rows.len(), all.len(), "{what} row count");
  }

  #[test]
  fn catalog_every_block_kind_has_exactly_one_row() {
    let rows: Vec<BlockKind> = BLOCK_TABLES
      .iter()
      .flat_map(|t| t.iter())
      .map(|r| r.kind)
      .collect();
    exactly_one_each("block", &BlockKind::all(), &rows);
    // 724 rows before this task, plus 28 wood and mosaic rows (L1646 to
    // L1759): 21 seven-shape kinds, 4 barked kinds, and 3 mosaic kinds.
    // Plus 7 rows for the 5 live coral blocks (L1753) and 2 Nylium kinds
    // (L1582). Then 9 more (R220): seven infested blocks, Budding Amethyst,
    // and Heavy Core. R222 adds Pale Moss Carpet and Sculk. R223 adds the
    // Barrel. R224 adds the hanging plants and the amethyst crystals. R225
    // adds Pink Petals, the Eyeblossoms, Glow Lichen, Resin Clump, and Sculk
    // Vein. R226 adds the Shelf Mushroom. R227 adds the Creaking Heart.
    // R228 adds the Sculk Catalyst, the Sculk Shrieker, and the two Sculk
    // Sensors. R229 adds the End Portal Frame, the Spawner, the Trial
    // Spawner, and the Vault. R230 adds the Scaffolding. R231 adds the
    // Composter. R232 adds the Bee Nest and the Beehive: 812. R233 adds
    // the Note Block, the Jukebox, the Target, the Redstone Lamp, and the
    // Smithing, Fletching, and Cartography Tables, the Loom, and the
    // Grindstone: 821. R234 adds the Dispenser, the Dropper, and the
    // Observer: 824. R235 adds the plain Candle and the 16 Dyed Candles:
    // 841. R237 adds the plain Shulker Box and the 16 Dyed Shulker Boxes:
    // 858. R238 adds the Sea Pickle, the Turtle Egg, and the Frogspawn:
    // 861. R239 adds the Chiseled Bookshelf, the Cake, and the Flower Pot:
    // 864. R240 adds the Respawn Anchor, the four Copper Bulbs, and the
    // Dragon Egg: 870. R241 adds Suspicious Sand and Suspicious Gravel: 872.
    // R242 adds the Trapped Chest and the four Copper Chests: 877. R243
    // adds the Anvil, the Chipped Anvil, and the Damaged Anvil: 880. R244
    // adds the Crafter and the Enchanting Table: 882. R245 adds the
    // Cauldron and the Brewing Stand: 884. R246 adds the Hopper, the
    // Lectern, and the Bell: 887. R249 adds the Nether Portal: 888. R250
    // adds the Pointed Dripstone, the Sulfur Spike, and Potent Sulfur: 891.
    // R251 adds the six vine kinds (three heads and three plants): 897.
    // R252 adds the Small Dripleaf, the Big Dripleaf and its Stem, and the
    // Chorus Plant and Chorus Flower: 902. R253 adds the Campfire, the Soul
    // Campfire, the Decorated Pot, and the Dried Ghast: 906. R255 adds the
    // Nether Quartz Ore: 907. R256 adds the Nether Wart plant: 908. R258
    // adds the Beacon and the Conduit: 910. R259 adds the Wither Rose: 911.
    // R260 adds the Candle Cake and the 16 Dyed Candle Cakes: 928. R300
    // adds the Redstone Wire, in the technical table: 929. R301 adds the
    // Lever and the Stone and Polished Blackstone Buttons (decorative
    // table) and the thirteen Wooden Buttons (wood table): 945. R302 adds
    // the Stone, Polished Blackstone, Light Weighted, and Heavy Weighted
    // Pressure Plates (decorative table) and the thirteen Wooden Pressure
    // Plates (wood table): 962. R303 adds the Redstone Torch and the
    // Redstone Wall Torch (lighting table): 964. R304 adds the Repeater and
    // the Comparator (technical table): 966. R306 adds the Daylight Detector
    // (technical table): 967. R309 adds the Piston, the Sticky Piston, and
    // the Piston Head (technical table): 970. R310 adds the Rail, the
    // Powered Rail, the Detector Rail, and the Activator Rail (decorative
    // table): 974. R311 adds the Tripwire and the Tripwire Hook (technical
    // table): 976. R372 adds the thirteen Wooden Doors (wood table) and the
    // Iron Door (metal table): 990. R373 adds the thirteen Wooden Trapdoors
    // (wood table) and the Iron Trapdoor (metal table): 1004. R374 adds
    // the thirteen standing signs, wall signs, hanging signs, and wall
    // hanging signs (sign table, after the decorative table): 1056. R375
    // adds the sixteen standing banners and the sixteen wall banners
    // (banner table, after the sign table): 1088. R376 adds the 30 coral
    // plants, fans, and wall fans, live and dead (coral table, after the
    // banner table): 1118. R377 adds the 38 potted plants (potted table,
    // after the coral table): 1156. The set is APPROX (L1741, L1754).
    // R392 adds the End Portal (technical table): 1157. R420 adds the four
    // Copper Doors and the four Copper Trapdoors (metal table, one row each
    // per stage): 1165. R423 adds the four Waxed Copper Doors and the four
    // Waxed Copper Trapdoors (metal table, after them): 1173. R528 adds
    // the 14 stronghold blocks (stronghold table, after the potted table):
    // 1187. R531 adds the Warded Lamp to the stronghold table: 1188.
    // R600 adds the four blocks of the great End ship (great ship table,
    // after the stronghold table): 1192. R632 adds the Wing Gate to it:
    // 1193. R695 adds the Tally Gate (tally gate table, the last one): 1194.
    assert_eq!(rows.len(), 1194);
  }

  #[test]
  fn catalog_every_item_kind_has_exactly_one_row() {
    let rows: Vec<ItemKind> = ITEM_TABLES
      .iter()
      .flat_map(|t| t.iter())
      .map(|r| r.kind)
      .collect();
    exactly_one_each("item", &ItemKind::all_without_blocks(), &rows);
    // 180 rows before R197, plus the 23 plain materials R197 adds, and the
    // Nether Quartz row of R255: 204. The Nether Wart row of R256: 205.
    // The six plain rows of R257 (Breeze Rod, Blue Egg, Brown Egg, Dragon
    // Breath, Disc Fragment, Blaze Rod): 211. The Enchanted Book row of
    // R331 (stack 1, Rare): 212. The three throwables of R367 (Fire
    // Charge, Wind Charge, Experience Bottle): 215. The Netherite Upgrade
    // Smithing Template row of R401 (Uncommon): 216. The three potion rows
    // of R402 (Potion, Splash Potion, Lingering Potion; stack 1): 219.
    // The Empty Map and Filled Map rows of R403 (stack 64, APPROX): 221.
    // The Villager Spawn Egg row of R430 (L3462): 222. The Saddle row and
    // the Wolf, Cat, and Horse Spawn Egg rows of R433: 226. The Rabbit
    // Spawn Egg row of R440: 227. The Fox Spawn Egg row of R441: 228.
    // The Armadillo Spawn Egg row of R442: 229. The Llama Spawn Egg row
    // of R444: 230. The Camel Spawn Egg row of R445: 231. The Spider
    // Spawn Egg row goes, since the Spider was removed (Cleanroom spec
    // four hostile creatures, section 1): 230. The Wither Skeleton Spawn
    // Egg row of the four-creatures spec (section 8): 231. The Ender
    // Compass row of R528 (stack 1): 232. The four head rows of R530
    // (Zombie Head, Skeleton Skull, Creeper Head, Wither Skeleton Skull):
    // 236. The Vex Spawn Egg row of R540: 237. The Tipped Arrow row of
    // R547: 238. The eleven boat rows of R554: 249. Elytra and the three
    // rockets of R558: 253. The eleven rows of the boats with a chest of
    // R568: 264. The eighteen trim template rows and the Resin Brick row
    // of R566: 283. The Iron Golem, Zombie Villager and Witch Spawn Egg
    // rows of R576: 286. The Mooshroom Spawn Egg row of R596 and the Ship
    // Book row of R600 (stack 1): 288. The ten banner pattern rows of R652
    // (stack 1): 298. The Super Ender Pearl row of R693 (stack 1): 299.
    assert_eq!(rows.len(), 299);
  }

  #[test]
  fn catalog_closed_def_tables_have_one_row_per_member() {
    let mobs: Vec<MobKind> = ROSTER.iter().map(|d| d.kind).collect();
    exactly_one_each("mob", &MobKind::ALL, &mobs);
    // The seven MUST creatures (R75), less the Spider that spec section
    // 1 removed, the Villager of R430, the Wolf, Cat, and Horse of R433,
    // the Rabbit of R440, the Fox of R441, the Armadillo of R442, the
    // Llama of R444, the Camel of R445, and the Wither Skeleton of the
    // four-creatures spec (section 8): 17. The Vex of R540: 18. The Iron
    // Golem, the Zombie Villager and the Witch of R576: 21. The Mooshroom
    // of R596: 22.
    assert_eq!(mobs.len(), 22);
    let biomes: Vec<Biome> = OVERWORLD_BIOMES
      .iter()
      .chain(NETHER_BIOMES)
      .map(|d| d.biome)
      .collect();
    exactly_one_each("biome", &Biome::ALL, &biomes);
    let damage: Vec<DamageType> =
      DAMAGE_TYPES.iter().map(|d| d.kind).collect();
    exactly_one_each("damage type", &DamageType::ALL, &damage);
    let effects: Vec<StatusEffect> =
      STATUS_EFFECTS.iter().map(|d| d.effect).collect();
    exactly_one_each("status effect", &StatusEffect::ALL, &effects);
    let tools: Vec<ToolMaterial> =
      TOOL_MATERIALS.iter().map(|d| d.material).collect();
    exactly_one_each("tool material", &ToolMaterial::ALL, &tools);
    let armor: Vec<ArmorMaterial> =
      ARMOR_MATERIALS.iter().map(|d| d.material).collect();
    exactly_one_each("armor material", &ArmorMaterial::ALL, &armor);
  }

  #[test]
  fn r430_no_biome_spawns_a_villager() {
    // Villagers come from village structures and spawn eggs (L1161), so
    // no biome list may name one (SpawnRule::Structure).
    let biomes = OVERWORLD_BIOMES.iter().chain(NETHER_BIOMES);
    for d in biomes {
      for e in d.monsters.iter().chain(d.creatures) {
        assert_ne!(e.mob, MobKind::Villager, "{:?} lists one", d.biome);
      }
    }
  }

  #[test]
  fn r576_no_biome_spawns_a_golem_or_a_witch() {
    // Villagers call the golem, and lightning makes the witch (villager
    // document, 13.3 and 13.6). Both rows have `SpawnRule::Structure`,
    // with which natural spawning would panic. The zombie villager is a
    // gap of the lists (R576).
    let new =
      [MobKind::IronGolem, MobKind::Witch, MobKind::ZombieVillager];
    let biomes = OVERWORLD_BIOMES.iter().chain(NETHER_BIOMES);
    for d in biomes {
      for e in d.monsters.iter().chain(d.creatures) {
        assert!(!new.contains(&e.mob), "{:?} lists {:?}", d.biome, e.mob);
      }
    }
  }

  #[test]
  fn r435_no_biome_spawns_a_cat() {
    // Cats come from structures only (L3420), so no biome list may name
    // one (SpawnRule::Structure, R435).
    let biomes = OVERWORLD_BIOMES.iter().chain(NETHER_BIOMES);
    for d in biomes {
      for e in d.monsters.iter().chain(d.creatures) {
        assert_ne!(e.mob, MobKind::Cat, "{:?} lists one", d.biome);
      }
    }
  }

  #[test]
  fn spec_4_6_every_tag_has_exactly_one_nonempty_row() {
    let listed: Vec<BlockTag> = BlockTag::ALL
      .iter()
      .copied()
      .filter(|t| !t.is_derived())
      .collect();
    let rows: Vec<BlockTag> = BLOCK_TAGS.iter().map(|r| r.tag).collect();
    exactly_one_each("block tag", &listed, &rows);
    // 27 rows, plus the Candles tag of R235 (L1788): 28. The Shulker Boxes
    // tag of R237 (L1788) makes 29. The ShearsMinor tag of R462 (L2446)
    // makes 30.
    assert_eq!(rows.len(), 30);
    let rows: Vec<ItemTag> = ITEM_TAGS.iter().map(|r| r.tag).collect();
    exactly_one_each("item tag", &ItemTag::ALL, &rows);
    for row in BLOCK_TAGS {
      assert!(!row.members.is_empty(), "{:?} has no members", row.tag);
    }
    for row in ITEM_TAGS {
      assert!(!row.members.is_empty(), "{:?} has no members", row.tag);
    }
  }

  #[test]
  fn spec_7_2_2_every_craftable_tool_and_armor_piece_has_a_recipe() {
    let results: Vec<ItemKind> = TOOL_AND_ARMOR_RECIPES
      .iter()
      .map(|r| match *r {
        RecipeRow::Shaped { result, .. } => result,
        RecipeRow::Shapeless { result, .. } => result,
        RecipeRow::Dye { target, .. } => target,
        RecipeRow::Arms { target, .. } => target,
      })
      .collect();
    let mut want = Vec::new();
    for kind in ToolKind::ALL {
      for m in ToolMaterial::ALL {
        if m != ToolMaterial::Netherite {
          want.push(ItemKind::Tool(kind, m));
        }
      }
    }
    for m in [
      ArmorMaterial::Leather,
      ArmorMaterial::Copper,
      ArmorMaterial::Iron,
      ArmorMaterial::Golden,
      ArmorMaterial::Diamond,
    ] {
      want.extend(ArmorPiece::ALL.map(|p| ItemKind::Armor(p, m)));
    }
    assert_eq!(want.len(), 50);
    want.extend([
      ItemKind::Shield,
      ItemKind::Bow,
      ItemKind::FlintAndSteel,
      ItemKind::Shears,
      ItemKind::Arrow,
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::TurtleShell),
    ]);
    exactly_one_each("tool or armor recipe", &want, &results);
  }

  /// The definition of `kind` in the shared catalog.
  fn def_of(kind: BlockKind) -> &'static BlockDef {
    let c = Content::get();
    c.blocks.def(c.blocks.id(kind))
  }

  /// The drops of `kind` in its default state with `key` set to `v`.
  fn drops_at(kind: BlockKind, key: PropertyKey, v: u8) -> Vec<ItemDrop> {
    let c = Content::get();
    let s = c.blocks.with_value(c.blocks.default_state(kind), key, v);
    let mut rng = Rng::new(7);
    c.block_drops(s, DropContext::mined(true, false), &mut rng)
  }

  #[test]
  fn spec_4_4_9_wool_slabs_and_stairs_copy_wool() {
    // Stairs and slabs copy their base (L1597, L1598); wool is 0.8 / 0.8
    // and needs no tool (L1701, L1702).
    let wool = def_of(BlockKind::Wool(DyeColor::White));
    assert_eq!((wool.hardness, wool.resistance), (0.8, 0.8));
    for color in DyeColor::ALL {
      let base = def_of(BlockKind::Wool(color));
      for k in [BlockKind::WoolSlab(color), BlockKind::WoolStairs(color)] {
        let d = def_of(k);
        assert_eq!((d.hardness, d.resistance), (0.8, 0.8), "{k:?}");
        assert_eq!(
          (d.hardness, d.resistance),
          (base.hardness, base.resistance),
          "{k:?} copies its base"
        );
        assert!(!d.requires_tool, "{k:?} needs no tool (L1701)");
      }
    }
  }

  #[test]
  fn spec_4_4_9_concrete_slabs_and_stairs_copy_concrete() {
    // Concrete slabs and stairs are 1.8 with a pickaxe (L1704); the
    // resistance is APPROX (1.8), the spec gives one value.
    for color in DyeColor::ALL {
      let base = def_of(BlockKind::Concrete(color));
      assert_eq!((base.hardness, base.resistance), (1.8, 1.8));
      for k in [
        BlockKind::ConcreteSlab(color),
        BlockKind::ConcreteStairs(color),
      ] {
        let d = def_of(k);
        assert_eq!((d.hardness, d.resistance), (1.8, 1.8), "{k:?}");
        assert!(d.requires_tool, "{k:?} needs a pickaxe (L1704)");
        assert_eq!(d.mineable, Some(ToolKind::Pickaxe), "{k:?}");
      }
    }
  }

  #[test]
  fn spec_4_4_3_and_4_4_14_honey_slime_honeycomb_rows() {
    // Honey Block: speed 0.4, jump 0.5, fall 0.2 (L1610, L1936, L1940).
    // Slime Block: friction 0.8, bounce 1, no fall damage (L1610, L1935,
    // L1940). Their hardness and resistance are APPROX 0 (no value given).
    let honey = def_of(BlockKind::HoneyBlock);
    assert_eq!((honey.hardness, honey.resistance), (0.0, 0.0));
    assert_eq!(honey.speed_factor, 0.4);
    assert_eq!(honey.jump_factor, 0.5);
    assert_eq!(honey.fall_damage_factor, 0.2);
    let slime = def_of(BlockKind::SlimeBlock);
    assert_eq!((slime.hardness, slime.resistance), (0.0, 0.0));
    assert_eq!(slime.friction, 0.8);
    assert_eq!(slime.bounce, 1.0);
    assert_eq!(slime.fall_damage_factor, 0.0);
    // Honeycomb Block 0.6 (L1751); resistance APPROX, no tool named.
    let comb = def_of(BlockKind::HoneycombBlock);
    assert_eq!((comb.hardness, comb.resistance), (0.6, 0.6));
    assert!(!comb.requires_tool, "no tool is named (L1751)");
  }

  #[test]
  fn spec_4_4_14_sponge_wet_sponge_and_dried_kelp_rows() {
    // Sponge and Wet Sponge 0.6 (L1751); resistance APPROX. Both are
    // mineable by hoe (L1780). Water absorption and drying are mechanics
    // that are not implemented (L2310), so no value covers them here.
    for kind in [BlockKind::Sponge, BlockKind::WetSponge] {
      let d = def_of(kind);
      assert_eq!((d.hardness, d.resistance), (0.6, 0.6), "{kind:?}");
      assert_eq!(d.mineable, Some(ToolKind::Hoe), "{kind:?}");
    }
    // Dried Kelp Block 0.5 / 2.5 (L1751); mineable by hoe (L1780).
    let kelp = def_of(BlockKind::DriedKelpBlock);
    assert_eq!((kelp.hardness, kelp.resistance), (0.5, 2.5));
    assert_eq!(kelp.mineable, Some(ToolKind::Hoe));
  }

  #[test]
  fn spec_7_2_3_dried_kelp_block_and_glowstone_recipes() {
    // Dried Kelp Block from 9 dried kelp in a 3x3, and 9 back (L2843).
    // Glowstone from 4 glowstone dust (L2843); the yield of 1 is APPROX.
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let kelp = item(ItemKind::Block(BlockKind::DriedKelpBlock));
    let dried = item(ItemKind::Food(crate::FoodKind::DriedKelp));
    let shaped = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result() == (kelp, 1))
      .expect("a nine-item dried kelp recipe (L2843)");
    assert!(
      matches!(shaped, Recipe::Shaped(_)),
      "Dried Kelp Block takes 9 dried kelp in a 3x3 (L2843)"
    );
    let back = c.recipes.all().iter().any(|r| {
      r.result() == (dried, 9)
        && matches!(r, Recipe::Shapeless(s) if s.ingredients.len() == 1)
    });
    assert!(back, "Dried Kelp Block reverses into 9 dried kelp (L2843)");
    let glow = item(ItemKind::Block(BlockKind::Glowstone));
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result() == (glow, 1))
      .expect("a four-dust Glowstone recipe (L2843)");
    let Recipe::Shapeless(s) = recipe else {
      panic!("Glowstone takes 4 dust with no shape (L2843)");
    };
    assert_eq!(s.ingredients.len(), 4);
  }

  #[test]
  fn spec_7_2_3_slime_honey_and_honeycomb_recipes() {
    // Slime Block from 9 slime balls, and 9 back (L2843). Honey Block
    // from 4 honey bottles and Honeycomb Block from 4 honeycombs (L2843).
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let made = |k: ItemKind, n: u8| {
      c.recipes.all().iter().any(|r| r.result() == (item(k), n))
    };
    assert!(made(ItemKind::Block(BlockKind::SlimeBlock), 1));
    assert!(made(ItemKind::SlimeBall, 9));
    assert!(made(ItemKind::Block(BlockKind::HoneyBlock), 1));
    assert!(made(ItemKind::Block(BlockKind::HoneycombBlock), 1));
    for kind in [BlockKind::HoneyBlock, BlockKind::HoneycombBlock] {
      let want = (item(ItemKind::Block(kind)), 1);
      let recipe = c
        .recipes
        .all()
        .iter()
        .find(|r| r.result() == want)
        .expect("a four-item storage recipe (L2843)");
      let Recipe::Shapeless(s) = recipe else {
        panic!("{kind:?} takes 4 items with no shape (L2843)");
      };
      assert_eq!(s.ingredients.len(), 4, "{kind:?}");
    }
  }

  #[test]
  fn spec_7_2_3_wool_slab_and_stairs_recipes_r83() {
    // 3 wool across yields 6 slabs; 6 wool in a stair shape yields 4
    // stairs (L2835).
    let c = Content::get();
    let wool = c
      .items
      .id(ItemKind::Block(BlockKind::Wool(DyeColor::White)));
    let slab = c
      .items
      .id(ItemKind::Block(BlockKind::WoolSlab(DyeColor::White)));
    let stairs = c
      .items
      .id(ItemKind::Block(BlockKind::WoolStairs(DyeColor::White)));
    let find = |result: (ItemId, u8)| {
      c.recipes
        .all()
        .iter()
        .find(|r| r.result() == result)
        .expect("a white wool recipe [L2835]")
    };
    let Recipe::Shaped(slab_recipe) = find((slab, 6)) else {
      panic!("the wool slab recipe is shaped [L2835]");
    };
    assert_eq!((slab_recipe.width, slab_recipe.height), (3, 1));
    assert_eq!(slab_recipe.cells.len(), 3);
    assert!(
      slab_recipe.cells.iter().flatten().all(|i| i.matches(wool)),
      "every cell is white wool"
    );
    let Recipe::Shaped(stairs_recipe) = find((stairs, 4)) else {
      panic!("the wool stairs recipe is shaped [L2835]");
    };
    assert_eq!((stairs_recipe.width, stairs_recipe.height), (3, 3));
    assert_eq!(stairs_recipe.cells.iter().flatten().count(), 6);
    assert!(
      stairs_recipe
        .cells
        .iter()
        .flatten()
        .all(|i| i.matches(wool)),
      "every stair cell is white wool"
    );
  }

  #[test]
  fn spec_4_4_10_new_copper_and_iron_rows_r80() {
    let hr = |k: BlockKind| (def_of(k).hardness, def_of(k).resistance);
    assert_eq!(hr(BlockKind::IronChain), (5.0, 6.0));
    for s in CopperStage::ALL {
      assert_eq!(hr(BlockKind::ChiseledCopper(s)), (3.0, 6.0));
      assert_eq!(hr(BlockKind::CopperGrate(s)), (3.0, 6.0));
      assert_eq!(hr(BlockKind::LightningRod(s)), (3.0, 6.0));
      assert_eq!(hr(BlockKind::CopperBars(s)), (5.0, 6.0));
      assert_eq!(hr(BlockKind::CopperChain(s)), (5.0, 6.0));
      assert_eq!(hr(BlockKind::CopperLantern(s)), (3.5, 3.5));
      for k in [
        BlockKind::ChiseledCopper(s),
        BlockKind::CopperGrate(s),
        BlockKind::LightningRod(s),
      ] {
        assert_eq!(def_of(k).harvest_tier, HarvestTier::Stone, "{k:?}");
        assert!(def_of(k).requires_tool, "{k:?}");
      }
    }
  }

  #[test]
  fn spec_4_4_11_new_light_levels_r80() {
    let c = Content::get();
    let light = |k: BlockKind| -> u8 {
      c.blocks.info(c.blocks.default_state(k)).emission
    };
    for (k, l) in [
      (BlockKind::SoulTorch, 10),
      (BlockKind::SoulWallTorch, 10),
      (BlockKind::SoulLantern, 10),
      (BlockKind::CopperTorch, 14),
      (BlockKind::CopperWallTorch, 14),
      (BlockKind::FireflyBush, 2),
    ] {
      assert_eq!(light(k), l, "{k:?}");
    }
    for s in CopperStage::ALL {
      assert_eq!(light(BlockKind::CopperLantern(s)), 15);
    }
  }

  #[test]
  fn r674_glowstone_gives_two_to_four_dust() {
    let c = Content::get();
    let mut rng = Rng::new(674);
    let state = c.blocks.default_state(BlockKind::Glowstone);
    let mut seen = [false; 5];
    for _ in 0..200 {
      let ctx = DropContext::mined(false, false);
      let drops = c.block_drops(state, ctx, &mut rng);
      assert_eq!(drops.len(), 1, "one stack of dust");
      assert_eq!(drops[0].item, c.items.id(ItemKind::GlowstoneDust));
      seen[usize::from(drops[0].count)] = true;
    }
    assert_eq!(seen, [false, false, true, true, true]);
  }

  #[test]
  fn spec_4_4_11_glowstone_sea_lantern_and_froglight_light() {
    // Glowstone, Sea Lantern, and the three Froglights emit 15 (L1725).
    let c = Content::get();
    for kind in [
      BlockKind::Glowstone,
      BlockKind::SeaLantern,
      BlockKind::OchreFroglight,
      BlockKind::VerdantFroglight,
      BlockKind::PearlescentFroglight,
    ] {
      let state = c.blocks.default_state(kind);
      assert_eq!(c.blocks.info(state).emission, 15, "{kind:?}");
    }
  }

  #[test]
  fn spec_4_4_4_9_2_netherite_glazed_and_petrified_rows_r80() {
    let netherite = def_of(BlockKind::MineralBlock(MineralKind::Netherite));
    assert_eq!((netherite.hardness, netherite.resistance), (50.0, 1200.0));
    assert_eq!(netherite.harvest_tier, HarvestTier::Diamond);
    for color in DyeColor::ALL {
      let glazed = def_of(BlockKind::GlazedTerracotta(color));
      assert_eq!((glazed.hardness, glazed.resistance), (1.4, 1.4));
      assert_eq!(glazed.mineable, Some(ToolKind::Pickaxe));
      assert!(glazed
        .property_index(PropertyKey::HorizontalFacing)
        .is_some());
    }
    let slab = def_of(BlockKind::PetrifiedOakSlab);
    assert_eq!((slab.hardness, slab.resistance), (2.0, 6.0));
    assert_eq!(slab.mineable, Some(ToolKind::Pickaxe));
  }

  #[test]
  fn spec_4_4_7_new_plants_drop_by_their_rules_r80() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let wild =
      drops_at(BlockKind::Wildflowers, PropertyKey::FlowerAmount, 3);
    assert_eq!(wild.len(), 1);
    assert_eq!(wild[0].item, item(ItemKind::Block(BlockKind::Wildflowers)));
    assert_eq!(wild[0].count, 3);
    let litter =
      drops_at(BlockKind::LeafLitter, PropertyKey::SegmentAmount, 4);
    assert_eq!(litter[0].count, 4);
    let berries = drops_at(BlockKind::SweetBerryBush, PropertyKey::Age, 3);
    assert_eq!(
      berries[0].item,
      item(ItemKind::Food(FoodKind::SweetBerries))
    );
    assert!((2..=3).contains(&berries[0].count));
    let cocoa = drops_at(BlockKind::Cocoa, PropertyKey::Age, 2);
    assert_eq!(cocoa[0].item, item(ItemKind::CocoaBeans));
    assert_eq!(cocoa[0].count, 3);
    let mut rng = Rng::new(7);
    let stalk = c.blocks.default_state(BlockKind::KelpPlant);
    let kelp =
      c.block_drops(stalk, DropContext::mined(true, false), &mut rng);
    assert_eq!(kelp[0].item, item(ItemKind::Block(BlockKind::Kelp)));
    let grass = c.blocks.default_state(BlockKind::Seagrass);
    let none =
      c.block_drops(grass, DropContext::mined(true, false), &mut rng);
    assert!(none.is_empty(), "Seagrass drops only with shears");
  }

  #[test]
  fn spec_4_4_7_seagrass_and_kelp_always_hold_water_r80() {
    let c = Content::get();
    for k in [
      BlockKind::Seagrass,
      BlockKind::TallSeagrass,
      BlockKind::Kelp,
      BlockKind::KelpPlant,
    ] {
      let info = c.blocks.info(c.blocks.default_state(k));
      let fluid = info.fluid.expect("a submerged plant holds water");
      assert!(fluid.is_source() && fluid.kind == FluidKind::Water, "{k:?}");
      assert!(info.flags.contains(StateFlags::WATERLOGGED), "{k:?}");
    }
  }

  #[test]
  fn item_chance_at_one_always_drops_and_at_zero_gives_the_block() {
    // The chance is rolled first, then the count, as ShearsOr does. The
    // block is what is left "otherwise" (L1581, R675).
    let c = Content::get();
    let kind = BlockKind::Rock(RockKind::GildedBlackstone);
    let id = c.blocks.id(kind);
    let state = c.blocks.default_state(kind);
    let gold = c.items.id(ItemKind::GoldNugget);
    let ctx = DropContext::mined(true, false);
    let mut rng = Rng::new(7);
    let mut def = c.blocks.def(id).clone();
    def.loot = BlockLoot::ItemChance {
      item: ItemKind::GoldNugget,
      min: 2,
      max: 5,
      chance: 1.0,
    };
    for _ in 0..200 {
      let drops = c.loot(id, &def, state, ctx, &mut rng);
      assert_eq!(drops.len(), 1);
      assert_eq!(drops[0].0, gold);
      assert!((2..=5).contains(&drops[0].1), "count {}", drops[0].1);
    }
    def.loot = BlockLoot::ItemChance {
      item: ItemKind::GoldNugget,
      min: 2,
      max: 5,
      chance: 0.0,
    };
    let own = c.items.id(ItemKind::Block(kind));
    for _ in 0..200 {
      assert_eq!(c.loot(id, &def, state, ctx, &mut rng), [(own, 1)]);
    }
  }

  #[test]
  fn spec_7_2_3_and_7_4_3_new_recipes_r80() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let made = |k: ItemKind, n: u8| -> bool {
      c.recipes.all().iter().any(|r| r.result() == (item(k), n))
    };
    assert!(made(ItemKind::Food(FoodKind::Cookie), 8));
    assert!(made(ItemKind::Dye(DyeColor::Brown), 1));
    assert!(made(ItemKind::Block(BlockKind::SoulTorch), 4));
    assert!(made(ItemKind::Block(BlockKind::CopperTorch), 4));
    assert!(made(
      ItemKind::Block(BlockKind::CopperBars(CopperStage::Unaffected)),
      16
    ));
    assert!(made(
      ItemKind::Block(BlockKind::Rock(RockKind::ChiseledDeepslate)),
      1
    ));
    assert!(made(ItemKind::NetheriteIngot, 9));
    for color in DyeColor::ALL {
      let input = item(ItemKind::Block(BlockKind::DyedTerracotta(color)));
      let r = c
        .cooking
        .find(CookingKind::Smelting, input)
        .expect("each dyed terracotta smelts [L2935]");
      assert_eq!(
        r.result,
        item(ItemKind::Block(BlockKind::GlazedTerracotta(color)))
      );
    }
    let kelp = item(ItemKind::Block(BlockKind::Kelp));
    for kind in [CookingKind::Smelting, CookingKind::Smoking] {
      let r = c.cooking.find(kind, kelp).expect("Kelp cooks [L2934]");
      assert_eq!(r.result, item(ItemKind::Food(FoodKind::DriedKelp)));
    }
  }

  /// The count of `result` that one use of `input` yields in the
  /// stonecutter, or `None` when the table does not offer it.
  fn stonecut_count(
    c: &Content,
    input: ItemKind,
    result: ItemKind,
  ) -> Option<u8> {
    let input = c.items.id(input);
    let result = c.items.id(result);
    c.stonecutting_options(input)
      .into_iter()
      .find(|r| r.result == result)
      .map(|r| r.count)
  }

  #[test]
  fn spec_7_3_stonecutter_block_row() {
    let c = Content::get();
    let def = c.blocks.def(c.blocks.id(BlockKind::Stonecutter));
    assert_eq!((def.hardness, def.resistance), (3.5, 3.5));
    assert_eq!(def.mineable, Some(ToolKind::Pickaxe));
    assert!(def.requires_tool);
  }

  #[test]
  fn spec_7_3_stonecutter_offers_each_listed_output() {
    let c = Content::get();
    let block = ItemKind::Block;
    let stone = block(BlockKind::Rock(RockKind::Stone));
    let stone_slab = block(BlockKind::RockSlab(RockKind::Stone));
    assert_eq!(stonecut_count(c, stone, stone_slab), Some(2));
    let copper = BlockKind::CopperBlock(CopperStage::Unaffected);
    let cut = BlockKind::CutCopper(CopperStage::Unaffected);
    assert_eq!(stonecut_count(c, block(copper), block(cut)), Some(4));
    let slab = BlockKind::CutCopperSlab(CopperStage::Unaffected);
    let stairs = BlockKind::CutCopperStairs(CopperStage::Unaffected);
    assert_eq!(stonecut_count(c, block(copper), block(slab)), Some(8));
    assert_eq!(stonecut_count(c, block(copper), block(stairs)), Some(4));
    let concrete = BlockKind::Concrete(DyeColor::White);
    let concrete_slab = BlockKind::ConcreteSlab(DyeColor::White);
    assert_eq!(
      stonecut_count(c, block(concrete), block(concrete_slab)),
      Some(2)
    );
    assert_eq!(c.stonecutting.all().len(), 284);
  }

  #[test]
  fn spec_7_3_stonecutter_gives_nothing_for_an_unlisted_input() {
    let c = Content::get();
    let obsidian = c.items.id(ItemKind::Block(BlockKind::Obsidian));
    assert!(c.stonecutting_options(obsidian).is_empty());
  }

  #[test]
  fn spec_7_3_stonecutter_skips_forms_the_spec_does_not_list() {
    let c = Content::get();
    let block = ItemKind::Block;
    let polished = BlockKind::Rock(RockKind::PolishedDeepslate);
    let own_slab = BlockKind::RockSlab(RockKind::PolishedDeepslate);
    assert_eq!(stonecut_count(c, block(polished), block(own_slab)), None);
    let tiles = c.items.id(block(BlockKind::Rock(RockKind::DeepslateTiles)));
    assert_eq!(c.stonecutting_options(tiles).len(), 3);
  }

  #[test]
  fn catalog_content_builds_and_registers_every_kind() {
    let c = Content::build();
    assert_eq!(c.blocks.len(), BlockKind::all().len());
    let block_items = c
      .blocks
      .defs()
      .iter()
      .filter(|d| d.item_stack.is_some())
      .count();
    assert_eq!(
      c.items.len(),
      ItemKind::all_without_blocks().len() + block_items
    );
    for kind in BlockKind::all() {
      assert!(c.blocks.try_id(kind).is_some(), "{kind:?} unregistered");
    }
    for kind in ItemKind::all_without_blocks() {
      assert!(c.items.try_id(kind).is_some(), "{kind:?} unregistered");
    }
  }

  #[test]
  fn r223_a_chest_collides_full_height_and_draws_only_its_body() {
    let c = Content::get();
    let info = c.blocks.info(c.blocks.default_state(BlockKind::Chest));
    let collision = c.blocks.shape(info.collision);
    let drawn = c.blocks.shape(info.drawn);
    assert!((collision[0].max.y - 14.0 / 16.0).abs() < 1e-6);
    assert!((drawn[0].max.y - 10.0 / 16.0).abs() < 1e-6);
    assert_eq!(info.outline, info.collision, "the lid is met too (R682)");
  }

  #[test]
  fn r681_only_what_has_a_lid_is_drawn_other_than_it_is_met() {
    let c = Content::get();
    for def in c.blocks.defs() {
      let lid = def.kind.is_chest() || def.kind.is_shulker_box();
      for n in 0..def.state_count {
        let info = c.blocks.info(BlockStateId(def.first_state.0 + n));
        assert_eq!(info.drawn != info.outline, lid, "{}", def.name);
      }
    }
  }

  #[test]
  fn r223_a_barrel_starts_shut_and_facing_up() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::Barrel);
    assert_eq!(c.blocks.value(state, crate::PropertyKey::Facing), Some(1));
    assert_eq!(c.blocks.value(state, crate::PropertyKey::Open), Some(0));
  }

  #[test]
  fn r234_a_dispenser_dropper_and_observer_start_facing_north() {
    let c = Content::get();
    let facing = crate::PropertyKey::Facing;
    for kind in [
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Observer,
    ] {
      let state = c.blocks.default_state(kind);
      assert_eq!(c.blocks.value(state, facing), Some(2), "{kind:?}");
      let emission = c.blocks.info(state).emission;
      assert_eq!(emission, 0, "{kind:?} gives no light");
    }
  }

  #[test]
  fn r225_glow_lichen_is_a_light_of_7_that_burns_15_in_100() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::GlowLichen);
    assert_eq!(c.blocks.info(state).emission, 7);
    let def = def_of(BlockKind::GlowLichen);
    assert_eq!(def.model, BlockModel::Vine);
    assert_eq!(
      def.flammability,
      Some(crate::Flammability {
        ignite: 15,
        burn: 100,
      })
    );
  }

  #[test]
  fn r377_a_potted_plant_drops_the_pot_and_the_plant_it_holds() {
    // L1741: the potted variants drop the pot and the plant; each count
    // is one (APPROX for the count, which the spec does not give).
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    for p in crate::PottedPlant::all() {
      let s = c.blocks.default_state(BlockKind::Potted(p));
      let mut rng = Rng::new(7);
      let ctx = DropContext::mined(true, false);
      let drops = c.block_drops(s, ctx, &mut rng);
      assert_eq!(drops.len(), 2, "{p:?}");
      assert_eq!(drops[0].item, item(ItemKind::Block(BlockKind::FlowerPot)));
      assert_eq!(drops[1].item, item(ItemKind::Block(p.plant())), "{p:?}");
      assert!(drops.iter().all(|d| d.count == 1), "{p:?}");
    }
  }

  #[test]
  fn r226_shelf_mushroom_is_a_hardness_0_plant_that_drops_itself() {
    let c = Content::get();
    let def = def_of(BlockKind::ShelfMushroom);
    assert_eq!(def.model, BlockModel::Vine);
    assert_eq!(def.hardness, 0.0);
    assert_eq!(def.loot, BlockLoot::Itself);
    assert_eq!(def.flammability, None, "not listed as burning (L1496)");
    let state = c.blocks.default_state(BlockKind::ShelfMushroom);
    assert_eq!(c.blocks.info(state).emission, 0);
  }

  #[test]
  fn r227_creaking_heart_is_an_axis_block_that_drops_resin_clump() {
    let c = Content::get();
    let def = def_of(BlockKind::CreakingHeart);
    assert_eq!(def.model, BlockModel::Column);
    assert_eq!(def.hardness, 10.0);
    assert_eq!(def.resistance, 10.0);
    assert_eq!(def.mineable, Some(ToolKind::Axe));
    assert!(!def.requires_tool, "no correct tool is named (L1751)");
    let resin = crate::ItemKind::Block(BlockKind::ResinClump);
    assert_eq!(
      def.loot,
      BlockLoot::Item {
        item: resin,
        min: 1,
        max: 1,
      },
      "APPROX count of 1 (R227)"
    );
    let state = c.blocks.default_state(BlockKind::CreakingHeart);
    assert_eq!(c.blocks.info(state).emission, 0, "no light (L1724)");
    let axis = crate::PropertyKey::Axis;
    assert!(c.blocks.value(state, axis).is_some(), "an axis block");
  }

  #[test]
  fn r228_sculk_catalyst_and_shrieker_are_hoe_cubes_of_hardness_3() {
    let c = Content::get();
    for kind in [BlockKind::SculkCatalyst, BlockKind::SculkShrieker] {
      let def = def_of(kind);
      assert_eq!(def.model, BlockModel::Cube, "{kind:?}");
      assert_eq!(def.hardness, 3.0, "{kind:?} (L1752)");
      assert_eq!(def.resistance, 3.0, "{kind:?} (L1752)");
      assert_eq!(def.mineable, Some(ToolKind::Hoe), "{kind:?} (L1780)");
      assert!(!def.requires_tool, "{kind:?}: the hoe is not a drop gate");
      assert_eq!(def.loot, BlockLoot::Nothing, "{kind:?} (R675)");
    }
    let catalyst = c.blocks.default_state(BlockKind::SculkCatalyst);
    assert_eq!(c.blocks.info(catalyst).emission, 6, "light 6 (L1734)");
    let shrieker = c.blocks.default_state(BlockKind::SculkShrieker);
    assert_eq!(c.blocks.info(shrieker).emission, 0, "no light listed");
  }

  #[test]
  fn r679_a_catalyst_is_saved_at_rest_and_gives_light_6_in_bloom_too() {
    let blocks = &Content::get().blocks;
    let bloom = crate::PropertyKey::Bloom;
    let rest = blocks.default_state(BlockKind::SculkCatalyst);
    assert_eq!(blocks.value(rest, bloom), Some(0));
    // A world from before R679 has the bare name.
    assert_eq!(blocks.parse_state("sculk_catalyst"), Ok(rest));
    let open = blocks.with_value(rest, bloom, 1);
    assert_eq!(blocks.describe(open), "sculk_catalyst[bloom=true]");
    assert_eq!(blocks.info(open).emission, 6, "L1734 has one figure");
  }

  #[test]
  fn r680_a_vein_of_an_older_world_keeps_its_faces_and_has_no_floor() {
    let blocks = &Content::get().blocks;
    let def = def_of(BlockKind::SculkVein);
    assert_eq!(def.model, BlockModel::Multiface);
    assert_eq!(def.state_count, 64, "six flags");
    let old = "sculk_vein[up=true,north=false,east=true,south=false,\
      west=false]";
    let state = blocks.parse_state(old).expect("it is still known");
    let on = |key| blocks.value(state, key);
    assert_eq!(on(crate::PropertyKey::Up), Some(1));
    assert_eq!(on(crate::PropertyKey::East), Some(1));
    assert_eq!(on(crate::PropertyKey::North), Some(0));
    assert_eq!(on(crate::PropertyKey::Down), Some(0));
    let flags = blocks.info(state).flags;
    assert!(flags.contains(StateFlags::REPLACEABLE), "APPROX, R680");
    assert!(!flags.contains(StateFlags::MOTION_BLOCKING));
  }

  #[test]
  fn r228_both_sculk_sensors_are_low_hoe_blocks_of_hardness_1_5() {
    let c = Content::get();
    for kind in [BlockKind::SculkSensor, BlockKind::CalibratedSculkSensor] {
      let def = def_of(kind);
      assert_eq!(def.model, BlockModel::SculkSensor, "{kind:?}");
      assert_eq!(def.hardness, 1.5, "{kind:?} (L1752)");
      assert_eq!(def.mineable, Some(ToolKind::Hoe), "{kind:?} (L1780)");
      assert!(!def.requires_tool, "{kind:?}: the hoe is not a drop gate");
      let state = c.blocks.default_state(kind);
      assert_eq!(c.blocks.info(state).emission, 0, "{kind:?} inactive");
    }
  }

  #[test]
  fn r230_scaffolding_is_climbable_washable_and_burns_60_in_60() {
    let c = Content::get();
    let def = def_of(BlockKind::Scaffolding);
    assert_eq!(def.hardness, 0.0);
    assert_eq!(def.model, BlockModel::Scaffolding);
    assert_eq!(def.loot, BlockLoot::Itself);
    assert_eq!(def.flammability, Some(crate::Flammability::SCAFFOLDING));
    let state = c.blocks.default_state(BlockKind::Scaffolding);
    let flags = c.blocks.info(state).flags;
    assert!(flags.contains(StateFlags::CLIMBABLE), "L1751, L1788");
    assert!(flags.contains(StateFlags::WASHABLE), "L1862");
    assert!(!flags.contains(StateFlags::FALLS), "the fall is not built");
  }

  #[test]
  fn r231_composter_drops_itself_and_takes_any_seven_wooden_slabs() {
    let c = Content::get();
    let def = def_of(BlockKind::Composter);
    assert_eq!(def.model, BlockModel::Composter);
    assert_eq!(def.loot, BlockLoot::Itself, "APPROX: no drop in the spec");
    let composter = c.items.id(ItemKind::Block(BlockKind::Composter));
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result() == (composter, 1))
      .expect("a composter recipe (L2833)");
    let Recipe::Shapeless(s) = recipe else {
      panic!("the composter takes 7 slabs with no shape (L2833)");
    };
    assert_eq!(s.ingredients.len(), 7);
    let spruce = c.items.id(ItemKind::Block(BlockKind::WoodSlab(
      crate::WoodType::Spruce,
    )));
    assert!(s.ingredients.iter().all(|i| i.matches(spruce)));
    let planks = c.items.id(ItemKind::Block(BlockKind::Planks(
      crate::WoodType::Oak,
    )));
    assert!(!s.ingredients.iter().any(|i| i.matches(planks)));
  }

  #[test]
  fn r231_composter_fuel_burns_300_ticks() {
    let c = Content::get();
    let composter = c.items.id(ItemKind::Block(BlockKind::Composter));
    let def = c.items.def(composter);
    assert_eq!(def.fuel_ticks, 300, "L2915");
  }

  #[test]
  fn r242_trapped_chest_burns_300_ticks_as_the_chest_does() {
    let c = Content::get();
    let trapped = c.items.id(ItemKind::Block(BlockKind::TrappedChest));
    let chest = c.items.id(ItemKind::Block(BlockKind::Chest));
    assert_eq!(c.items.def(trapped).fuel_ticks, 300, "L2915");
    assert_eq!(c.items.def(chest).fuel_ticks, 300, "L2915");
  }

  #[test]
  fn r421_honeycomb_is_the_wax_item_for_copper() {
    let c = Content::get();
    let comb = c.items.id(ItemKind::Honeycomb);
    assert_eq!(c.items.def(comb).use_kind, ItemUse::WaxOn, "L4454");
  }

  #[test]
  fn r232_beehive_takes_six_planks_and_three_honeycombs() {
    let c = Content::get();
    let hive = c.items.id(ItemKind::Block(BlockKind::Beehive));
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| r.result() == (hive, 1))
      .expect("a beehive recipe (L2853)");
    let Recipe::Shapeless(s) = recipe else {
      panic!("the beehive recipe has no shape (L2853)");
    };
    assert_eq!(s.ingredients.len(), 9);
    let comb = c.items.id(ItemKind::Honeycomb);
    let combs = s.ingredients.iter().filter(|i| i.matches(comb));
    assert_eq!(combs.count(), 3);
    let oak = crate::WoodType::Oak;
    let oak_planks = c.items.id(ItemKind::Block(BlockKind::Planks(oak)));
    let planks = s.ingredients.iter().filter(|i| i.matches(oak_planks));
    assert_eq!(planks.count(), 6);
  }

  #[test]
  fn r375_each_colour_has_one_banner_recipe_yielding_one() {
    // L2835: 6 wool and a stick make a banner. One recipe per colour, as
    // the wool sets the colour (R375). The yield of 1 is APPROX (R375).
    let c = Content::get();
    for color in DyeColor::ALL {
      let banner = c.items.id(ItemKind::Block(BlockKind::Banner(color)));
      let made = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result() == (banner, 1))
        .count();
      assert_eq!(made, 1, "{color:?} banner (L2835, R375)");
    }
  }

  #[test]
  fn r233_note_block_and_jukebox_are_eight_planks_and_one_item() {
    let c = Content::get();
    let oak = c.items.id(ItemKind::Block(BlockKind::Planks(
      crate::WoodType::Oak,
    )));
    for (kind, item) in [
      (BlockKind::NoteBlock, ItemKind::Redstone),
      (BlockKind::Jukebox, ItemKind::Diamond),
    ] {
      let out = c.items.id(ItemKind::Block(kind));
      let recipe = c
        .recipes
        .all()
        .iter()
        .find(|r| r.result() == (out, 1))
        .unwrap_or_else(|| panic!("a recipe for {kind:?} (L2833)"));
      let Recipe::Shapeless(s) = recipe else {
        panic!("{kind:?} has no shape in the spec (L2833)");
      };
      assert_eq!(s.ingredients.len(), 9, "{kind:?}");
      let one = c.items.id(item);
      let singles = s.ingredients.iter().filter(|i| i.matches(one));
      assert_eq!(singles.count(), 1, "{kind:?}");
      let planks = s.ingredients.iter().filter(|i| i.matches(oak));
      assert_eq!(planks.count(), 8, "{kind:?}");
    }
  }

  #[test]
  fn r233_the_over_stations_and_the_grindstone_are_shaped_and_yield_one() {
    let c = Content::get();
    for kind in [
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::CartographyTable,
      BlockKind::Loom,
      BlockKind::Grindstone,
    ] {
      let out = c.items.id(ItemKind::Block(kind));
      let recipe = c
        .recipes
        .all()
        .iter()
        .find(|r| r.result() == (out, 1))
        .unwrap_or_else(|| panic!("a recipe for {kind:?} (L2833)"));
      assert!(matches!(recipe, Recipe::Shaped(_)), "{kind:?}");
    }
  }

  #[test]
  fn r225_pink_petals_drop_one_per_petal_and_the_eyeblossoms_burn() {
    let pink = def_of(BlockKind::PinkPetals);
    let amount = crate::PropertyKey::FlowerAmount;
    assert_eq!(pink.loot, BlockLoot::Amount { key: amount });
    for kind in [BlockKind::OpenEyeblossom, BlockKind::ClosedEyeblossom] {
      let flammable = def_of(kind).flammability;
      assert_eq!(flammable, Some(crate::Flammability::PLANTS));
    }
  }

  #[test]
  fn r224_the_amethyst_crystals_emit_light_and_the_cluster_drops_shards() {
    let c = Content::get();
    let light = |k| c.blocks.info(c.blocks.default_state(k)).emission;
    assert_eq!(light(BlockKind::AmethystCluster), 5);
    assert_eq!(light(BlockKind::LargeAmethystBud), 4);
    assert_eq!(light(BlockKind::MediumAmethystBud), 2);
    assert_eq!(light(BlockKind::SmallAmethystBud), 1);
    assert_eq!(
      def_of(BlockKind::AmethystCluster).loot,
      BlockLoot::ToolOr {
        tools: &[ToolKind::Pickaxe],
        item: ItemKind::AmethystShard,
        count: 4,
        otherwise: ItemKind::AmethystShard,
        otherwise_count: 2,
      },
      "(L1590; R675)"
    );
    assert_eq!(def_of(BlockKind::LargeAmethystBud).loot, BlockLoot::Nothing);
  }

  #[test]
  fn r224_a_hanging_plant_takes_the_top_half_of_its_cell() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::HangingRoots);
    let outline = c.blocks.shape(c.blocks.info(state).outline);
    assert!((outline[0].min.y - 0.5).abs() < 1e-6, "{:?}", outline[0]);
    assert!((outline[0].max.y - 1.0).abs() < 1e-6, "{:?}", outline[0]);
  }

  #[test]
  fn r222_sculk_drops_nothing_and_pale_moss_carpet_is_a_carpet() {
    let sculk = def_of(BlockKind::Sculk);
    assert_eq!(sculk.loot, BlockLoot::Nothing, "(R675)");
    let carpet = def_of(BlockKind::PaleMossCarpet);
    assert_eq!(carpet.model, BlockModel::Carpet);
    assert_eq!(carpet.loot, BlockLoot::Itself);
  }

  #[test]
  fn r220_budding_amethyst_drops_nothing() {
    let budding = def_of(BlockKind::BuddingAmethyst);
    assert_eq!(budding.loot, BlockLoot::Nothing);
    assert_eq!((budding.hardness, budding.resistance), (1.5, 1.5));
  }

  #[test]
  fn r218_end_rod_emits_14_and_the_azalea_leaves_drop_the_azalea() {
    let c = Content::get();
    let rod = c.blocks.default_state(BlockKind::EndRod);
    assert_eq!(c.blocks.info(rod).emission, 14);
    let azalea = BlockKind::Leaves(LeafType::Azalea);
    let leaves = c.blocks.def(c.blocks.id(azalea));
    match leaves.loot {
      BlockLoot::Leaves { sapling, .. } => {
        assert_eq!(sapling, Some(ItemKind::Block(BlockKind::Azalea)));
      }
      other => panic!("azalea leaves loot {other:?}"),
    }
  }

  #[test]
  fn r235_candles_are_washable_unlit_and_drop_themselves() {
    let c = Content::get();
    let candle = c.blocks.default_state(BlockKind::Candle);
    // The default candle is unlit, so it gives no light; the 3 per lit
    // candle of L1735 is checked in r236_lit_candles_give_3_light_each.
    assert_eq!(c.blocks.info(candle).emission, 0, "unlit gives no light");
    assert!(c.blocks.info(candle).flags.contains(StateFlags::WASHABLE));
    assert_eq!(c.blocks.value(candle, PropertyKey::Candles), Some(1));
    // As many as stand there (R675).
    let every = BlockLoot::Amount {
      key: PropertyKey::Candles,
    };
    for color in DyeColor::ALL {
      let state = c.blocks.default_state(BlockKind::DyedCandle(color));
      assert_eq!(c.blocks.value(state, PropertyKey::Lit), Some(0));
      assert_eq!(c.blocks.value(state, PropertyKey::Candles), Some(1));
      let def = c.blocks.def(c.blocks.id(BlockKind::DyedCandle(color)));
      assert_eq!(def.loot, every, "{color:?} candle");
    }
    let def = c.blocks.def(c.blocks.id(BlockKind::Candle));
    assert_eq!(def.loot, every);
  }

  #[test]
  fn r236_lit_candles_give_3_light_each() {
    let c = Content::get();
    let mut kinds = vec![BlockKind::Candle];
    kinds.extend(DyeColor::ALL.map(BlockKind::DyedCandle));
    for kind in kinds {
      let base = c.blocks.default_state(kind);
      for count in 1..=4u8 {
        let state = c.blocks.with_value(base, PropertyKey::Candles, count);
        let lit = c.blocks.with_value(state, PropertyKey::Lit, 1);
        let got = c.blocks.info(lit).emission;
        assert_eq!(got, 3 * count, "{kind:?} with {count} lit");
        let unlit = c.blocks.with_value(lit, PropertyKey::Lit, 0);
        assert_eq!(c.blocks.info(unlit).emission, 0, "{kind:?} unlit");
      }
    }
  }

  #[test]
  fn r236_other_lit_blocks_keep_their_row_light() {
    let c = Content::get();
    let furnace = c.blocks.default_state(BlockKind::Furnace);
    let lit = c.blocks.with_value(furnace, PropertyKey::Lit, 1);
    assert_eq!(c.blocks.info(lit).emission, 13, "lit furnace (L1727)");
    let unlit = c.blocks.with_value(lit, PropertyKey::Lit, 0);
    assert_eq!(c.blocks.info(unlit).emission, 0, "unlit furnace");
  }

  #[test]
  fn r243_an_anvil_is_made_from_iron_blocks_and_ingots_only() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let made = |k: ItemKind| -> bool {
      c.recipes.all().iter().any(|r| r.result().0 == item(k))
    };
    assert!(made(ItemKind::Block(BlockKind::Anvil)), "the anvil");
    let chipped = ItemKind::Block(BlockKind::ChippedAnvil);
    let damaged = ItemKind::Block(BlockKind::DamagedAnvil);
    assert!(!made(chipped), "the spec gives no recipe (L2853)");
    assert!(!made(damaged), "the spec gives no recipe (L2853)");
  }

  #[test]
  fn r250_the_dripstone_block_is_made_from_pointed_dripstone() {
    let c = Content::get();
    let result = c
      .items
      .id(ItemKind::Block(BlockKind::Rock(RockKind::DripstoneBlock)));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == result)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2842)");
    assert_eq!(made[0].result().1, 1, "APPROX: one block from four");
  }

  #[test]
  fn r255_the_nether_quartz_item_stacks_to_64() {
    let c = Content::get();
    let item = c.items.id(ItemKind::NetherQuartz);
    assert_eq!(c.items.def(item).max_stack, 64, "the default (L2363)");
  }

  #[test]
  fn r255_the_quartz_block_is_made_from_four_nether_quartz() {
    let c = Content::get();
    let result = c
      .items
      .id(ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == result)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2841)");
    assert_eq!(made[0].result().1, 1, "APPROX: one block from four");
    assert!(
      matches!(made[0], Recipe::Shapeless(s) if s.ingredients.len() == 4),
      "four quartz with no arrangement (L2841)"
    );
  }

  #[test]
  fn r256_the_nether_wart_item_stacks_to_64_and_places_the_plant() {
    let c = Content::get();
    let item = c.items.id(ItemKind::NetherWart);
    let def = c.items.def(item);
    assert_eq!(def.max_stack, 64, "the default (L2364)");
    assert_eq!(
      def.places,
      Some(BlockKind::Crop(crate::CropKind::NetherWart)),
      "places the plant (L1687, L1793)"
    );
  }

  #[test]
  fn r257_the_six_plain_items_have_their_spec_rarity_and_stack() {
    let c = Content::get();
    let rows = [
      (ItemKind::BreezeRod, Rarity::Common, 64),
      (ItemKind::BlueEgg, Rarity::Common, 16),
      (ItemKind::BrownEgg, Rarity::Common, 16),
      (ItemKind::DragonBreath, Rarity::Uncommon, 64),
      (ItemKind::DiscFragment, Rarity::Uncommon, 64),
      (ItemKind::BlazeRod, Rarity::Common, 64),
    ];
    for (kind, rarity, stack) in rows {
      let def = c.items.def(c.items.id(kind));
      assert_eq!(def.rarity, rarity, "{kind:?} rarity (L2371, L2373)");
      assert_eq!(def.max_stack, stack, "{kind:?} stack (L2364, L2366)");
    }
  }

  #[test]
  fn r257_dragon_breath_leaves_a_glass_bottle_in_crafting() {
    let c = Content::get();
    let breath = c.items.def(c.items.id(ItemKind::DragonBreath));
    assert_eq!(
      breath.craft_remainder,
      Some(ItemKind::GlassBottle),
      "Dragon Breath leaves a Glass Bottle (L2389)"
    );
  }

  #[test]
  fn r257_blaze_rod_burns_2400_ticks_as_furnace_fuel() {
    let c = Content::get();
    let rod = c.items.def(c.items.id(ItemKind::BlazeRod));
    assert_eq!(rod.fuel_ticks, 2400, "the fuel table (L2910)");
  }

  #[test]
  fn r400_dried_kelp_block_burns_4001_ticks_as_fuel() {
    let c = Content::get();
    let kelp = c.items.id(ItemKind::Block(BlockKind::DriedKelpBlock));
    let ticks = c.items.def(kelp).fuel_ticks;
    assert_eq!(ticks, 4001, "the fuel table (L2909)");
  }

  #[test]
  fn r256_the_nether_wart_block_is_nine_warts_and_gives_nine_back() {
    let c = Content::get();
    let block = c.items.id(ItemKind::Block(BlockKind::NetherWartBlock));
    let wart = c.items.id(ItemKind::NetherWart);
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == block)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2843)");
    assert_eq!(made[0].result().1, 1, "one block (L2843)");
    let back: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == wart)
      .collect();
    assert_eq!(back.len(), 1, "one reverse recipe (L2843)");
    assert_eq!(back[0].result().1, 9, "reverses into nine (L2843)");
    assert!(
      matches!(back[0], Recipe::Shapeless(s) if s.ingredients.len() == 1),
      "one block, no arrangement (L2843)"
    );
  }

  #[test]
  fn r259_the_wither_rose_makes_one_black_dye() {
    let c = Content::get();
    let dye = c.items.id(ItemKind::Dye(DyeColor::Black));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == dye)
      .collect();
    assert_eq!(made.len(), 1, "one Black Dye recipe here (L2854)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield (L2854)");
    assert!(
      matches!(made[0], Recipe::Shapeless(s) if s.ingredients.len() == 1),
      "one Wither Rose, no arrangement (L2854)"
    );
  }

  #[test]
  fn r255_diorite_and_granite_are_made_with_nether_quartz() {
    let c = Content::get();
    let diorite = c
      .items
      .id(ItemKind::Block(BlockKind::Rock(RockKind::Diorite)));
    let granite = c
      .items
      .id(ItemKind::Block(BlockKind::Rock(RockKind::Granite)));
    for (result, count) in [(diorite, 2), (granite, 1)] {
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == result)
        .collect();
      assert_eq!(made.len(), 1, "one recipe (L2842)");
      assert_eq!(made[0].result().1, count, "L2842 yield");
    }
  }

  #[test]
  fn r400_nether_quartz_ore_smelts_and_blasts_to_quartz() {
    // [L2932][L2940] Nether Quartz Ore gives Quartz (0.2). R255 left both
    // rows out, and R400 adds them.
    let c = Content::get();
    let ore = c.items.id(ItemKind::Block(BlockKind::NetherQuartzOre));
    let quartz = c.items.id(ItemKind::NetherQuartz);
    for kind in [CookingKind::Smelting, CookingKind::Blasting] {
      let r = c.cooking.find(kind, ore).expect("the ore cooks");
      assert_eq!(r.result, quartz, "{kind:?} result");
      assert_eq!(r.xp, 0.2, "{kind:?} xp");
      assert_eq!(r.ticks, 200, "{kind:?} ticks");
    }
  }

  #[test]
  fn r400_ancient_debris_smelts_and_blasts_to_netherite_scrap() {
    // [L2932][L2940] Ancient Debris gives Netherite Scrap (2.0).
    let c = Content::get();
    let debris = c.items.id(ItemKind::Block(BlockKind::AncientDebris));
    let scrap = c.items.id(ItemKind::NetheriteScrap);
    for kind in [CookingKind::Smelting, CookingKind::Blasting] {
      let r = c.cooking.find(kind, debris).expect("the debris cooks");
      assert_eq!(r.result, scrap, "{kind:?} result");
      assert_eq!(r.xp, 2.0, "{kind:?} xp");
    }
  }

  #[test]
  fn r400_nether_gold_ore_blasts_to_gold_ingot() {
    // [L2932][L2940] Nether Gold Ore is one of the four gold inputs.
    let c = Content::get();
    let ore = c.items.id(ItemKind::Block(BlockKind::NetherGoldOre));
    let gold = c.items.id(ItemKind::GoldIngot);
    let r = c.cooking.find(CookingKind::Blasting, ore).expect("gold");
    assert_eq!(r.result, gold, "the gold ingot");
    assert_eq!(r.xp, 1.0, "the gold xp");
  }

  #[test]
  fn r400_wet_sponge_smelts_to_sponge() {
    // [L2935] Wet Sponge gives Sponge (0.15).
    let c = Content::get();
    let wet = c.items.id(ItemKind::Block(BlockKind::WetSponge));
    let sponge = c.items.id(ItemKind::Block(BlockKind::Sponge));
    let r = c.cooking.find(CookingKind::Smelting, wet).expect("sponge");
    assert_eq!(r.result, sponge, "the sponge");
    assert_eq!(r.xp, 0.15, "the sponge xp");
  }

  #[test]
  fn r251_weeping_and_twisting_vines_are_instant_and_climbable() {
    for kind in [
      BlockKind::WeepingVines,
      BlockKind::WeepingVinesPlant,
      BlockKind::TwistingVines,
      BlockKind::TwistingVinesPlant,
    ] {
      let def = def_of(kind);
      assert_eq!(def.hardness, 0.0, "{kind:?} is instant (L1759)");
      assert!(!def.requires_tool, "{kind:?} needs no tool (APPROX)");
      assert_eq!(def.flammability, None, "{kind:?} does not burn (L1495)");
      let state = Content::get().blocks.default_state(kind);
      let flags = Content::get().blocks.info(state).flags;
      assert!(flags.contains(StateFlags::CLIMBABLE), "{kind:?} (L1788)");
      assert!(!flags.contains(StateFlags::REPLACEABLE), "{kind:?} (L1792)");
    }
  }

  #[test]
  fn r251_cave_vines_burn_15_in_60_and_glow_14_only_with_berries() {
    let c = Content::get();
    for kind in [BlockKind::CaveVines, BlockKind::CaveVinesPlant] {
      let def = def_of(kind);
      assert_eq!(
        def.flammability,
        Some(crate::Flammability { ignite: 15, burn: 60 }),
        "{kind:?} (L1495, L2043)"
      );
      let dry = c.blocks.default_state(kind);
      assert_eq!(c.blocks.info(dry).emission, 0, "{kind:?} unlit");
      let berried = c.blocks.with_value(dry, PropertyKey::Lit, 1);
      assert_eq!(c.blocks.info(berried).emission, 14, "{kind:?} (L1726)");
    }
  }

  #[test]
  fn r251_a_plant_drops_its_head_and_the_head_drops_itself() {
    for (head, plant) in [
      (BlockKind::CaveVines, BlockKind::CaveVinesPlant),
      (BlockKind::WeepingVines, BlockKind::WeepingVinesPlant),
      (BlockKind::TwistingVines, BlockKind::TwistingVinesPlant),
    ] {
      assert!(matches!(def_of(head).loot, BlockLoot::Itself), "{head:?}");
      assert_eq!(def_of(plant).item_stack, None, "{plant:?} has no item");
      assert_eq!(
        def_of(plant).loot,
        BlockLoot::Item {
          item: ItemKind::Block(head),
          min: 1,
          max: 1,
        },
        "{plant:?}"
      );
    }
  }

  #[test]
  fn r251_hanging_vines_hang_and_twisting_vines_stand_full_height() {
    for kind in [
      BlockKind::CaveVines,
      BlockKind::CaveVinesPlant,
      BlockKind::WeepingVines,
      BlockKind::WeepingVinesPlant,
    ] {
      assert_eq!(def_of(kind).model, BlockModel::HangingPlant, "{kind:?}");
    }
    for kind in [BlockKind::TwistingVines, BlockKind::TwistingVinesPlant] {
      assert_eq!(def_of(kind).model, BlockModel::Strand, "{kind:?}");
    }
  }

  #[test]
  fn r252_the_dripleaves_burn_60_in_100_and_the_small_one_is_two_tall() {
    let c = Content::get();
    for kind in [
      BlockKind::SmallDripleaf,
      BlockKind::BigDripleaf,
      BlockKind::BigDripleafStem,
    ] {
      assert_eq!(
        def_of(kind).flammability,
        Some(crate::Flammability { ignite: 60, burn: 100 }),
        "{kind:?} (L1492)"
      );
    }
    assert_eq!(def_of(BlockKind::SmallDripleaf).loot, BlockLoot::LowerHalf);
    let low = c.blocks.default_state(BlockKind::SmallDripleaf);
    assert_eq!(c.blocks.value(low, PropertyKey::DoubleBlockHalf), Some(0));
  }

  #[test]
  fn r252_a_chorus_plant_drops_up_to_one_fruit_and_does_not_burn() {
    let def = def_of(BlockKind::ChorusPlant);
    assert_eq!(def.hardness, 0.4, "(L1687)");
    assert_eq!(def.resistance, 0.4, "(L1687)");
    assert_eq!(def.flammability, None, "not in the burn list (L1496)");
    assert_eq!(def.mineable, Some(ToolKind::Axe), "(L1779)");
    assert_eq!(
      def.loot,
      BlockLoot::Item {
        item: ItemKind::Food(FoodKind::ChorusFruit),
        min: 0,
        max: 1,
      },
      "(L1687)"
    );
  }

  #[test]
  fn r252_a_chorus_flower_is_age_0_to_5_and_drops_itself() {
    let c = Content::get();
    let def = def_of(BlockKind::ChorusFlower);
    assert_eq!(def.hardness, 0.4, "(L1687)");
    assert_eq!(def.loot, BlockLoot::Itself, "no rule named (L1465; R675)");
    let dry = c.blocks.default_state(BlockKind::ChorusFlower);
    assert_eq!(c.blocks.value(dry, PropertyKey::Age), Some(0));
    let grown = c.blocks.with_value(dry, PropertyKey::Age, 5);
    assert_eq!(c.blocks.value(grown, PropertyKey::Age), Some(5));
  }

  #[test]
  fn r252_big_dripleaf_and_chorus_are_sword_efficient_and_have_models() {
    // R462: the Small Dripleaf left this list (L2485 names only the big
    // one), so it is checked by l2485_small_dripleaf_is_not_sword_efficient.
    let c = Content::get();
    for kind in [
      BlockKind::BigDripleaf,
      BlockKind::BigDripleafStem,
      BlockKind::ChorusPlant,
      BlockKind::ChorusFlower,
    ] {
      let id = c.blocks.id(kind);
      assert!(
        c.tags.block_has(crate::BlockTag::SwordEfficient, id),
        "{kind:?} (L1784, L2485)"
      );
    }
    assert_eq!(def_of(BlockKind::BigDripleafStem).model, BlockModel::Strand);
    assert_eq!(def_of(BlockKind::BigDripleaf).model, BlockModel::Cross);
    assert_eq!(def_of(BlockKind::ChorusPlant).model, BlockModel::ChorusPost);
  }

  /// The mining speed of `kind` for the held `item` (Spec 6.2.3).
  fn speed_of(item: ItemKind, kind: BlockKind) -> f32 {
    let c = Content::get();
    let held = c.items.id(item);
    let state = c.blocks.default_state(kind);
    c.mining_speed(Some(held), state).speed
  }

  #[test]
  fn l2485_glow_lichen_is_sword_efficient() {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    assert_eq!(speed_of(sword, BlockKind::GlowLichen), 1.5, "L2485");
  }

  #[test]
  fn l2485_small_dripleaf_is_not_sword_efficient() {
    // L1784 lists the dripleaves; L2485 names only the big one. The
    // detailed section wins (R462).
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let got = speed_of(sword, BlockKind::SmallDripleaf);
    assert_eq!(got, 1.0, "L2485: every other block at 1.0");
  }

  #[test]
  fn l2446_shears_mine_vine_and_glow_lichen_at_two() {
    let vine = speed_of(ItemKind::Shears, BlockKind::Vine);
    assert_eq!(vine, 2.0, "L2446: Vines at 2");
    let lichen = speed_of(ItemKind::Shears, BlockKind::GlowLichen);
    assert_eq!(lichen, 2.0, "L2446: Glow Lichen at 2");
  }

  #[test]
  fn l2446_shears_mine_wool_slabs_and_stairs_at_five() {
    for color in DyeColor::ALL {
      let slab = BlockKind::WoolSlab(color);
      let stairs = BlockKind::WoolStairs(color);
      assert_eq!(speed_of(ItemKind::Shears, slab), 5.0, "L2446 slab");
      assert_eq!(speed_of(ItemKind::Shears, stairs), 5.0, "L2446 stairs");
    }
  }

  #[test]
  fn l2446_shears_mine_leaves_at_fifteen() {
    // L1784 gives 14 for leaves; the detailed section L2446 gives 15.
    let leaves = BlockKind::Leaves(LeafType::Oak);
    assert_eq!(speed_of(ItemKind::Shears, leaves), 15.0, "L2446");
  }

  /// The ticks `item` takes to mine `kind` for a correct tool: the
  /// hardness times 30 over the speed (L1444), as the player computes.
  fn ticks_of(item: ItemKind, kind: BlockKind) -> f32 {
    let c = Content::get();
    let held = c.items.id(item);
    let state = c.blocks.default_state(kind);
    let speed = c.mining_speed(Some(held), state);
    assert!(speed.correct, "a correct tool mines {kind:?}");
    def_of(kind).hardness * 30.0 / speed.speed
  }

  #[test]
  fn r517_cobweb_takes_eight_ticks_with_a_sword_or_shears() {
    // The block breaking spec, section 10: cobweb has hardness 4 and is
    // mined correctly only by a sword or shears, "both speed 15", so the
    // break takes 8 ticks. By hand it is not a correct break.
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let shears_ticks = ticks_of(ItemKind::Shears, BlockKind::Cobweb);
    let sword_ticks = ticks_of(sword, BlockKind::Cobweb);
    assert_eq!(shears_ticks, 8.0, "shears on cobweb: 4 * 30 / 15");
    assert_eq!(sword_ticks, 8.0, "sword on cobweb: 4 * 30 / 15");
    let c = Content::get();
    let web = c.blocks.default_state(BlockKind::Cobweb);
    let hand = c.mining_speed(None, web);
    assert_eq!((hand.speed, hand.correct), (1.0, false), "400 ticks");
  }

  #[test]
  fn r520_cobweb_drops_itself_to_shears_string_to_a_sword_else_nothing() {
    // The owner's rule (2026-12-03): shears give the cobweb, a sword
    // gives string, and every other break gives nothing.
    let c = Content::get();
    let web = c.blocks.default_state(BlockKind::Cobweb);
    let web_item = c.items.id(ItemKind::Block(BlockKind::Cobweb));
    let string = c.items.id(ItemKind::String);
    let mut rng = Rng::new(5);
    let mut drops = |correct: bool, shears: bool| -> Vec<(ItemId, u8)> {
      c.block_drops(web, DropContext::mined(correct, shears), &mut rng)
        .into_iter()
        .map(|d| (d.item, d.count))
        .collect()
    };
    for _ in 0..50 {
      assert_eq!(drops(true, true), vec![(web_item, 1)], "shears");
      assert_eq!(drops(true, false), vec![(string, 1)], "a sword");
      assert!(drops(false, false).is_empty(), "any other break");
    }
    // Which breaks are the correct ones: shears and swords only.
    let correct = |kind: Option<ItemKind>| {
      c.mining_speed(kind.map(|k| c.items.id(k)), web).correct
    };
    let iron = ToolMaterial::Iron;
    assert!(correct(Some(ItemKind::Shears)));
    assert!(correct(Some(ItemKind::Tool(ToolKind::Sword, iron))));
    assert!(!correct(None), "a bare hand");
    assert!(!correct(Some(ItemKind::Tool(ToolKind::Pickaxe, iron))));
    assert!(!correct(Some(ItemKind::Tool(ToolKind::Axe, iron))));
    assert!(!correct(Some(ItemKind::Stick)));
  }

  #[test]
  fn r517_reinforced_deepslate_breaks_slowly_and_drops_nothing() {
    // The block breaking spec, section 10: hardness 55, and it demands
    // a level no tool has, so every break uses the divisor 100 and
    // drops nothing. A pickaxe keeps its own speed (the mining data
    // gives 34.4 s for diamond: 55 * 100 / 8 = 687.5, so 688 ticks).
    let def = def_of(BlockKind::ReinforcedDeepslate);
    assert_eq!(def.hardness, 55.0);
    assert!(def.requires_tool, "no break is a correct one");
    assert_eq!(def.harvest_tier, HarvestTier::Never);
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::ReinforcedDeepslate);
    for material in [ToolMaterial::Wood, ToolMaterial::Netherite] {
      let pick = c.items.id(ItemKind::Tool(ToolKind::Pickaxe, material));
      let speed = c.mining_speed(Some(pick), state);
      assert_eq!(speed.speed, material.speed(), "{material:?}");
      assert!(!speed.correct, "{material:?} is too weak");
    }
    let hand = c.mining_speed(None, state);
    assert_eq!((hand.speed, hand.correct), (1.0, false));
  }

  #[test]
  fn l1741_the_jukebox_has_hardness_two() {
    let got = def_of(BlockKind::Jukebox).hardness;
    assert_eq!(got, 2.0, "L1741: Jukebox 2 / 6 axe");
  }

  #[test]
  fn r250_potent_sulfur_is_made_from_nine_sulfur_and_breaks_into_nine() {
    let c = Content::get();
    let potent = c.items.id(ItemKind::Block(BlockKind::PotentSulfur));
    let sulfur = c
      .items
      .id(ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == potent)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2843)");
    assert_eq!(made[0].result().1, 1, "one block");
    let back: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == sulfur && r.result().1 == 9)
      .collect();
    assert!(!back.is_empty(), "nine sulfur come back (L2843)");
  }

  #[test]
  fn r246_a_lectern_has_one_recipe_and_the_hopper_and_bell_have_none() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let lectern = item(ItemKind::Block(BlockKind::Lectern));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == lectern)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2833)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    for kind in [BlockKind::Hopper, BlockKind::Bell] {
      let id = item(ItemKind::Block(kind));
      let none = c.recipes.all().iter().all(|r| r.result().0 != id);
      assert!(none, "{kind:?}: no recipe is built (R246)");
    }
  }

  #[test]
  fn r253_a_campfire_soul_campfire_and_decorated_pot_have_one_recipe_each() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    for kind in [
      BlockKind::Campfire,
      BlockKind::SoulCampfire,
      BlockKind::DecoratedPot,
    ] {
      let id = item(ItemKind::Block(kind));
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == id)
        .collect();
      assert_eq!(made.len(), 1, "{kind:?}: one recipe (L2833, L2853)");
      assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    }
  }

  #[test]
  fn r253_the_dried_ghast_has_no_recipe() {
    let c = Content::get();
    let ghast = c.items.id(ItemKind::Block(BlockKind::DriedGhast));
    let none = c.recipes.all().iter().all(|r| r.result().0 != ghast);
    assert!(none, "the spec names no Dried Ghast recipe (L2827 to L2858)");
  }

  #[test]
  fn r422_each_copper_bulb_stage_has_one_shapeless_recipe_for_four() {
    // The copper block of the stage, a blaze rod, and redstone, yielding 4
    // (L2847). The spec gives no shape, so the recipe is shapeless (APPROX).
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    for stage in CopperStage::ALL {
      let bulb = item(ItemKind::Block(BlockKind::CopperBulb(stage)));
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == bulb)
        .collect();
      assert_eq!(made.len(), 1, "{stage:?}: one recipe (L2847)");
      assert_eq!(made[0].result().1, 4, "{stage:?}: yields 4 (L2847)");
      let Recipe::Shapeless(s) = made[0] else {
        panic!("{stage:?}: the spec gives no shape (APPROX)");
      };
      assert_eq!(s.ingredients.len(), 3, "{stage:?}: three ingredients");
      let takes = |k: ItemKind| {
        let id = item(k);
        s.ingredients.iter().any(|i| i.items.contains(&id))
      };
      let copper = ItemKind::Block(BlockKind::CopperBlock(stage));
      assert!(takes(copper), "{stage:?}: its own copper block");
      assert!(takes(ItemKind::BlazeRod), "{stage:?}: a blaze rod");
      assert!(takes(ItemKind::Redstone), "{stage:?}: redstone");
    }
  }

  #[test]
  fn r420_the_copper_door_and_trapdoor_are_made_from_ingots_once() {
    // Six copper ingots: a 2 by 3 block gives 3 doors, and a 3 by 2 grid
    // gives 2 trapdoors (L2834, L2847; APPROX, R420). Only the unaffected
    // stage is crafted, as the lightning rod is.
    let c = Content::get();
    let ingot = c.items.id(ItemKind::CopperIngot);
    let stage = CopperStage::Unaffected;
    let door = c.items.id(ItemKind::Block(BlockKind::CopperDoor(stage)));
    let trap = c
      .items
      .id(ItemKind::Block(BlockKind::CopperTrapdoor(stage)));
    let cases = [(door, 3, (2, 3)), (trap, 2, (3, 2))];
    for (item, yields, (width, height)) in cases {
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == item)
        .collect();
      assert_eq!(made.len(), 1, "one recipe (L2847)");
      assert_eq!(made[0].result().1, yields, "the yield (APPROX)");
      let Recipe::Shaped(s) = made[0] else {
        panic!("the wooden shape is shaped (APPROX)");
      };
      assert_eq!((s.width, s.height), (width, height), "the shape (APPROX)");
      assert_eq!(s.cells.len(), 6, "six cells");
      let copper = s.cells.iter().flatten().all(|i| i.matches(ingot));
      assert!(copper, "every cell is a copper ingot (L2847)");
    }
  }

  #[test]
  fn r423_each_waxed_copper_door_and_trapdoor_is_door_plus_honeycomb() {
    // The waxing is an item plus honeycomb, shapeless, yielding one
    // (L2849; R423). One recipe per stage and per family.
    let c = Content::get();
    let mut pairs = Vec::new();
    for stage in CopperStage::ALL {
      pairs.push((
        BlockKind::CopperDoor(stage),
        BlockKind::WaxedCopperDoor(stage),
      ));
      pairs.push((
        BlockKind::CopperTrapdoor(stage),
        BlockKind::WaxedCopperTrapdoor(stage),
      ));
    }
    for (plain, waxed) in pairs {
      let item = c.items.id(ItemKind::Block(waxed));
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == item)
        .collect();
      assert_eq!(made.len(), 1, "{waxed:?}: one waxing (L2849)");
      assert_eq!(made[0].result().1, 1, "{waxed:?}: yields 1 (L2849)");
      let Recipe::Shapeless(s) = made[0] else {
        panic!("{waxed:?}: waxing is shapeless (L2849)");
      };
      assert_eq!(s.ingredients.len(), 2, "{waxed:?}: two ingredients");
      let takes = |k: ItemKind| {
        let id = c.items.id(k);
        s.ingredients.iter().any(|i| i.items.contains(&id))
      };
      assert!(takes(ItemKind::Block(plain)), "{plain:?}: its item");
      assert!(takes(ItemKind::Honeycomb), "{waxed:?}: honeycomb");
    }
  }

  #[test]
  fn r258_a_beacon_and_a_conduit_have_one_recipe_each() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let beacon = item(ItemKind::Block(BlockKind::Beacon));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == beacon)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2853)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    assert!(
      matches!(made[0], Recipe::Shapeless(s) if s.ingredients.len() == 9),
      "APPROX: 5 glass, nether star, 3 obsidian, shapeless"
    );
    let conduit = item(ItemKind::Block(BlockKind::Conduit));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == conduit)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2853)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    assert!(
      matches!(made[0], Recipe::Shaped(_)),
      "8 shells around a heart is a fixed ring"
    );
  }

  #[test]
  fn r303_a_redstone_torch_is_redstone_over_a_stick_for_one() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let torch = item(ItemKind::Block(BlockKind::RedstoneTorch));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == torch)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2847)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    assert!(
      matches!(made[0], Recipe::Shaped(s) if s.width == 1 && s.height == 2),
      "redstone over a stick is a column of two"
    );
  }

  #[test]
  fn r306_the_daylight_detector_has_one_approx_recipe() {
    let c = Content::get();
    let want = c.items.id(ItemKind::Block(BlockKind::DaylightDetector));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == want)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (APPROX, R306)");
    assert_eq!(made[0].result().1, 1, "one yielded (APPROX)");
    let shaped = matches!(
      made[0],
      Recipe::Shaped(s) if s.cells.iter().flatten().count() == 6
    );
    assert!(shaped, "three glass over redstone between two stone");
  }

  #[test]
  fn r304_the_repeater_and_comparator_have_one_approx_recipe_each() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let cases = [(BlockKind::Repeater, 4), (BlockKind::Comparator, 5)];
    for (kind, ingredients) in cases {
      let want = item(ItemKind::Block(kind));
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == want)
        .collect();
      assert_eq!(made.len(), 1, "{kind:?}: one recipe (APPROX, R304)");
      assert_eq!(made[0].result().1, 1, "{kind:?}: one yielded (APPROX)");
      let shapeless = matches!(
        made[0],
        Recipe::Shapeless(s) if s.ingredients.len() == ingredients
      );
      assert!(shapeless, "{kind:?}: a torch, a redstone, and stone");
    }
  }

  #[test]
  fn r310_each_rail_has_one_recipe_with_the_spec_yield() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    // The yields of L2848: the Rail gives 16, the other three give 6.
    let cases = [
      (BlockKind::Rail, 16),
      (BlockKind::PoweredRail, 6),
      (BlockKind::DetectorRail, 6),
      (BlockKind::ActivatorRail, 6),
    ];
    for (kind, yield_count) in cases {
      let want = item(ItemKind::Block(kind));
      let made: Vec<_> = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result().0 == want)
        .collect();
      assert_eq!(made.len(), 1, "{kind:?}: one recipe (L2848, R310)");
      assert_eq!(made[0].result().1, yield_count, "{kind:?}: L2848");
    }
  }

  #[test]
  fn r245_a_cauldron_has_one_recipe_and_the_brewing_stand_has_none() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let cauldron = item(ItemKind::Block(BlockKind::Cauldron));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == cauldron)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2853)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    let stand = item(ItemKind::Block(BlockKind::BrewingStand));
    let none = c.recipes.all().iter().all(|r| r.result().0 != stand);
    assert!(
      none,
      "the Brewing Stand recipe is a gap (R245; the blaze rod is an item \
       since R257, the recipe is not added)"
    );
  }

  #[test]
  fn r244_an_enchanting_table_has_one_recipe_and_the_crafter_has_none() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let table = item(ItemKind::Block(BlockKind::EnchantingTable));
    let made: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter(|r| r.result().0 == table)
      .collect();
    assert_eq!(made.len(), 1, "one recipe (L2853)");
    assert_eq!(made[0].result().1, 1, "APPROX: no yield in the spec");
    let crafter = item(ItemKind::Block(BlockKind::Crafter));
    let none = c.recipes.all().iter().all(|r| r.result().0 != crafter);
    assert!(none, "the Crafter has no recipe (L2847)");
  }

  #[test]
  fn r235_candle_recipes_are_string_over_honeycomb_and_one_dye() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    let made = |k: ItemKind, n: u8| -> bool {
      c.recipes.all().iter().any(|r| r.result() == (item(k), n))
    };
    assert!(made(ItemKind::Block(BlockKind::Candle), 1));
    for color in DyeColor::ALL {
      let dyed = ItemKind::Block(BlockKind::DyedCandle(color));
      assert!(made(dyed, 1), "{color:?} candle");
    }
  }

  #[test]
  fn r237_a_shulker_box_starts_shut_and_facing_up() {
    let c = Content::get();
    let kinds =
      [BlockKind::ShulkerBox, BlockKind::DyedShulkerBox(DyeColor::Red)];
    for kind in kinds {
      let state = c.blocks.default_state(kind);
      assert_eq!(c.blocks.value(state, PropertyKey::Facing), Some(1));
      assert_eq!(c.blocks.value(state, PropertyKey::Open), Some(0));
      let info = c.blocks.info(state);
      assert_eq!(info.emission, 0, "{kind:?} gives no light");
      assert_eq!(info.opacity, 0, "{kind:?} is shaped, not a cube");
    }
  }

  #[test]
  fn r237_a_shulker_box_drops_itself_and_is_a_block_entity() {
    let c = Content::get();
    let kinds =
      [BlockKind::ShulkerBox, BlockKind::DyedShulkerBox(DyeColor::Blue)];
    for kind in kinds {
      let def = c.blocks.def(c.blocks.id(kind));
      assert!(matches!(def.loot, BlockLoot::Itself), "{kind:?}");
      let state = c.blocks.default_state(kind);
      let flags = c.blocks.info(state).flags;
      assert!(flags.contains(StateFlags::HAS_BLOCK_ENTITY), "{kind:?}");
    }
  }

  #[test]
  fn r237_every_dyed_shulker_box_has_a_dye_recipe_from_a_plain_box() {
    let c = Content::get();
    let item = |k: ItemKind| c.items.id(k);
    for color in DyeColor::ALL {
      let dyed = ItemKind::Block(BlockKind::DyedShulkerBox(color));
      let made =
        c.recipes.all().iter().any(|r| r.result() == (item(dyed), 1));
      assert!(made, "{color:?} shulker box");
    }
    let plain = ItemKind::Block(BlockKind::ShulkerBox);
    assert!(
      !c.recipes.all().iter().any(|r| r.result() == (item(plain), 1)),
      "the spec gives no recipe for the plain box"
    );
  }

  #[test]
  fn r238_a_sea_pickle_gives_6_to_15_light_only_while_in_water() {
    let c = Content::get();
    let base = c.blocks.default_state(BlockKind::SeaPickle);
    assert_eq!(c.blocks.info(base).emission, 0, "dry gives no light");
    let wet = c.blocks.with_value(base, PropertyKey::Waterlogged, 1);
    for count in 1..=4u8 {
      let state = c.blocks.with_value(wet, PropertyKey::Pickles, count);
      let got = c.blocks.info(state).emission;
      assert_eq!(got, 3 * count + 3, "{count} pickles in water");
      let dry = c.blocks.with_value(state, PropertyKey::Waterlogged, 0);
      assert_eq!(c.blocks.info(dry).emission, 0, "{count} pickles dry");
    }
  }

  #[test]
  fn r238_sea_pickles_drop_by_count_and_wash_away() {
    let c = Content::get();
    let def = c.blocks.def(c.blocks.id(BlockKind::SeaPickle));
    assert!(matches!(
      def.loot,
      BlockLoot::Amount {
        key: PropertyKey::Pickles
      }
    ));
    let state = c.blocks.default_state(BlockKind::SeaPickle);
    assert!(c.blocks.info(state).flags.contains(StateFlags::WASHABLE));
    assert_eq!(c.blocks.value(state, PropertyKey::Pickles), Some(1));
  }

  #[test]
  fn r238_turtle_eggs_have_three_hatch_stages_and_drop_by_egg() {
    let c = Content::get();
    let state = c.blocks.default_state(BlockKind::TurtleEgg);
    assert_eq!(c.blocks.value(state, PropertyKey::Eggs), Some(1));
    assert_eq!(c.blocks.value(state, PropertyKey::Hatch), Some(0));
    let def = c.blocks.def(c.blocks.id(BlockKind::TurtleEgg));
    assert!(matches!(
      def.loot,
      BlockLoot::Amount {
        key: PropertyKey::Eggs
      }
    ));
    assert_eq!(c.blocks.info(state).emission, 0, "no light given");
    assert_eq!(def.hardness, 0.5);
    assert_eq!(def.resistance, 0.5);
  }

  #[test]
  fn r238_frogspawn_drops_itself_and_has_no_properties() {
    let c = Content::get();
    let def = c.blocks.def(c.blocks.id(BlockKind::Frogspawn));
    assert!(matches!(def.loot, BlockLoot::Itself));
    let state = c.blocks.default_state(BlockKind::Frogspawn);
    assert_eq!(state, def.default_state);
    assert_eq!(def.state_count, 1);
    assert_eq!(c.blocks.info(def.default_state).emission, 0);
  }

  #[test]
  fn r238_a_sea_pickle_smelts_to_one_lime_dye() {
    let c = Content::get();
    let pickle = c.items.id(ItemKind::Block(BlockKind::SeaPickle));
    let lime = c.items.id(ItemKind::Dye(DyeColor::Lime));
    assert_eq!(c.cooked(pickle), Some(lime));
  }

  #[test]
  fn r241_suspicious_sand_and_gravel_are_shovel_cubes_that_fall() {
    let c = Content::get();
    for kind in [BlockKind::SuspiciousSand, BlockKind::SuspiciousGravel] {
      let def = def_of(kind);
      assert_eq!(def.hardness, 0.25, "{kind:?} (L1609)");
      assert_eq!(def.mineable, Some(ToolKind::Shovel), "{kind:?} (L1781)");
      assert_eq!(def.loot, BlockLoot::Nothing, "{kind:?}: no loot (L1609)");
      assert!(!def.requires_tool, "{kind:?}: APPROX, no harvest rule");
      assert_eq!(def.model, BlockModel::Cube, "{kind:?}: APPROX");
      let flags = c.blocks.info(def.default_state).flags;
      assert!(flags.contains(StateFlags::FALLS), "{kind:?} (L1504)");
    }
  }

  #[test]
  fn r260_candle_cakes_are_half_hard_and_drop_one_candle_of_their_colour() {
    let plain = def_of(BlockKind::CandleCake);
    assert_eq!(plain.hardness, 0.5, "L1709");
    assert_eq!(plain.resistance, 0.5, "L1709");
    assert_eq!(plain.model, BlockModel::CandleCake);
    let candle = ItemKind::Block(BlockKind::Candle);
    let want = BlockLoot::Item {
      item: candle,
      min: 1,
      max: 1,
    };
    assert_eq!(plain.loot, want, "the plain candle, one (L1709)");
    for color in DyeColor::ALL {
      let def = def_of(BlockKind::DyedCandleCake(color));
      assert_eq!(def.hardness, 0.5, "{color:?} (L1709)");
      assert_eq!(def.resistance, 0.5, "{color:?} (L1709)");
      let item = ItemKind::Block(BlockKind::DyedCandle(color));
      let want = BlockLoot::Item {
        item,
        min: 1,
        max: 1,
      };
      assert_eq!(def.loot, want, "{color:?}: its own candle, one");
    }
  }

  #[test]
  fn r260_a_lit_candle_cake_gives_3_light_and_an_unlit_one_gives_none() {
    let c = Content::get();
    let mut kinds = vec![BlockKind::CandleCake];
    kinds.extend(DyeColor::ALL.map(BlockKind::DyedCandleCake));
    for kind in kinds {
      let base = c.blocks.default_state(kind);
      let lit_key = c.blocks.value(base, PropertyKey::Lit);
      assert_eq!(lit_key, Some(0), "{kind:?}");
      assert_eq!(c.blocks.value(base, PropertyKey::Bites), None, "{kind:?}");
      assert_eq!(c.blocks.info(base).emission, 0, "{kind:?} unlit");
      let lit = c.blocks.with_value(base, PropertyKey::Lit, 1);
      assert_eq!(c.blocks.info(lit).emission, 3, "{kind:?} lit (L1735)");
      assert_eq!(def_of(kind).state_count, 2, "{kind:?}: lit or unlit");
    }
  }

  #[test]
  fn csv_hardness_big_dripleaf_is_0_1() {
    // CSV (textures/minecraft_mining_data.csv): hardness 0.1.
    let def = def_of(BlockKind::BigDripleaf);
    assert_eq!(def.hardness, 0.1);
  }

  #[test]
  fn csv_tool_black_bed_is_mined_by_an_axe() {
    // CSV (textures/minecraft_mining_data.csv): tool axe, min_tier none.
    let def = def_of(BlockKind::Bed(DyeColor::Black));
    assert_eq!(def.mineable, Some(ToolKind::Axe));
    assert!(!def.requires_tool);
  }

  #[test]
  fn csv_min_tier_crafter_is_any_tier() {
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    let def = def_of(BlockKind::Crafter);
    assert_eq!(def.harvest_tier, HarvestTier::None);
    assert!(def.requires_tool);
  }
}
