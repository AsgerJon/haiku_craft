//! Content: the root that owns every catalog.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::LazyLock;

use haiku_core::Rng;

use crate::blocks::block_row::BlockRow;
use crate::catalog::biomes::overworld_biomes::OVERWORLD_BIOMES;
use crate::catalog::blocks::containers_and_stations::CONTAINERS_AND_STATIONS;
use crate::catalog::blocks::decorative_and_misc::DECORATIVE_AND_MISC;
use crate::catalog::blocks::dyed_blocks::DYED_BLOCKS;
use crate::catalog::blocks::glass::GLASS;
use crate::catalog::blocks::leaves_and_saplings::LEAVES_AND_SAPLINGS;
use crate::catalog::blocks::lighting::LIGHTING;
use crate::catalog::blocks::metal_and_copper::METAL_AND_COPPER;
use crate::catalog::blocks::ores_and_minerals::ORES_AND_MINERALS;
use crate::catalog::blocks::plants_and_crops::PLANTS_AND_CROPS;
use crate::catalog::blocks::soil_sand_snow_ice::SOIL_SAND_SNOW_ICE;
use crate::catalog::blocks::stairs_slabs_walls::STAIRS_SLABS_WALLS;
use crate::catalog::blocks::stone_and_rock::STONE_AND_ROCK;
use crate::catalog::blocks::technical_and_fluids::TECHNICAL_AND_FLUIDS;
use crate::catalog::blocks::tool_conversions::TOOL_CONVERSIONS;
use crate::catalog::blocks::wood_families::WOOD_FAMILIES;
use crate::catalog::combat::damage_types::DAMAGE_TYPES;
use crate::catalog::combat::status_effects::STATUS_EFFECTS;
use crate::catalog::items::armor::ARMOR;
use crate::catalog::items::armor_materials::ARMOR_MATERIALS;
use crate::catalog::items::food::FOOD;
use crate::catalog::items::materials::MATERIALS;
use crate::catalog::items::shield_and_bow::SHIELD_AND_BOW;
use crate::catalog::items::tool_materials::TOOL_MATERIALS;
use crate::catalog::items::tools::TOOLS;
use crate::catalog::items::utility::UTILITY;
use crate::catalog::mobs::roster::ROSTER;
use crate::catalog::recipes::blasting_and_smoking::BLASTING_AND_SMOKING;
use crate::catalog::recipes::building_recipes::BUILDING_RECIPES;
use crate::catalog::recipes::fuels::FUELS;
use crate::catalog::recipes::smelting::SMELTING;
use crate::catalog::recipes::stonecutting_recipes::STONECUTTING_RECIPES;
use crate::catalog::recipes::tool_and_armor_recipes::TOOL_AND_ARMOR_RECIPES;
use crate::catalog::tags::block_tags::BLOCK_TAGS;
use crate::catalog::tags::item_tags::ITEM_TAGS;
use crate::items::item_row::ItemRow;
use crate::{
  ArmorMaterial, Biome, BiomeDef, BlockDef, BlockId, BlockKind, BlockLoot,
  BlockRegistry, BlockStateId, BlockTag, CookingBook, CookingKind,
  DamageType, DropContext, FoodKind, ItemDrop, ItemId, ItemKind,
  ItemRegistry, MiningSpeed, MobDef, MobKind, PropertyKey, RecipeBook,
  SlabType, StatusEffect, StonecuttingBook, StonecuttingRecipe, TagRegistry,
  ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Mining speed by hand or with an unsuited item (L1445).
const HAND_SPEED: f32 = 1.0;

/// Sword and shears speed on Cobweb (L2485)(L2446).
const COBWEB_SPEED: f32 = 15.0;

/// Sword speed on the sword-efficient blocks (L2485).
const SWORD_EFFICIENT_SPEED: f32 = 1.5;

/// Shears speed on leaves (L2446).
const SHEARS_LEAVES_SPEED: f32 = 15.0;

/// Shears speed on wool and wool carpets (L2446).
const SHEARS_WOOL_SPEED: f32 = 5.0;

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
];

/// The non-block item tables; block items come from the block rows.
const ITEM_TABLES: &[&[ItemRow]] =
  &[TOOLS, ARMOR, SHIELD_AND_BOW, FOOD, MATERIALS, UTILITY];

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
      &[TOOL_AND_ARMOR_RECIPES, BUILDING_RECIPES],
    );
    let cooking =
      CookingBook::build(&items, &tags, &[SMELTING, BLASTING_AND_SMOKING]);
    let stonecutting = StonecuttingBook::build(&items, STONECUTTING_RECIPES);
    let mobs = one_row_each("mob", &MobKind::ALL, ROSTER, |d| d.kind);
    let biomes =
      one_row_each("biome", &Biome::ALL, OVERWORLD_BIOMES, |d| d.biome);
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
            correct: true,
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
            correct: true,
          }
        } else if self.tags.block_has(BlockTag::Leaves, id) {
          plain(SHEARS_LEAVES_SPEED)
        } else if self.tags.block_has(BlockTag::ShearsEfficient, id) {
          plain(SHEARS_WOOL_SPEED)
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
  /// lost with chance 1 / radius (L1465).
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
    let mut out = self.loot(id, def, state, ctx, rng);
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

  /// The raw (item, count) rolls of a block's loot rule.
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
        out.push((item(k), roll(rng, min, max)));
      }
      BlockLoot::Chance {
        item: k,
        chance,
        otherwise,
      } => {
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
          out.push((item(otherwise), roll(rng, min, max)));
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
        out.push((item(crop), roll(rng, ripe_min, ripe_max)));
        if let Some(s) = seed {
          out.push((item(s), roll(rng, seed_min, seed_max)));
        }
        if let Some((k, chance)) = rare {
          if rng.chance(f64::from(chance)) {
            out.push((item(k), 1));
          }
        }
      }
      BlockLoot::Amount { key } => out.push((own(), value(key))),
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
  /// # Panics
  ///
  /// When `state` is not registered.
  pub fn block_xp(&self, state: BlockStateId, rng: &mut Rng) -> u32 {
    let def = self.blocks.def(self.blocks.block_of(state));
    match def.xp {
      Some((lo, hi)) => u32::from(roll(rng, lo, hi)),
      None => 0,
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
    ArmorPiece, CookingKind, CopperStage, DyeColor, FluidKind, HarvestTier,
    ItemId, ItemTag, MineralKind, RockKind, StateFlags, ToolKind,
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
    assert_eq!(rows.len(), 604);
  }

  #[test]
  fn catalog_every_item_kind_has_exactly_one_row() {
    let rows: Vec<ItemKind> = ITEM_TABLES
      .iter()
      .flat_map(|t| t.iter())
      .map(|r| r.kind)
      .collect();
    exactly_one_each("item", &ItemKind::all_without_blocks(), &rows);
    assert_eq!(rows.len(), 180);
  }

  #[test]
  fn catalog_closed_def_tables_have_one_row_per_member() {
    let mobs: Vec<MobKind> = ROSTER.iter().map(|d| d.kind).collect();
    exactly_one_each("mob", &MobKind::ALL, &mobs);
    let biomes: Vec<Biome> =
      OVERWORLD_BIOMES.iter().map(|d| d.biome).collect();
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
  fn spec_4_6_every_tag_has_exactly_one_nonempty_row() {
    let listed: Vec<BlockTag> = BlockTag::ALL
      .iter()
      .copied()
      .filter(|t| !t.is_derived())
      .collect();
    let rows: Vec<BlockTag> = BLOCK_TAGS.iter().map(|r| r.tag).collect();
    exactly_one_each("block tag", &listed, &rows);
    assert_eq!(rows.len(), 27);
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
    assert_eq!(c.stonecutting.all().len(), 204);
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
}
