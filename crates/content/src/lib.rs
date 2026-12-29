//! Static catalogs: blocks and states, items, tools, armor, food,
//! recipes, smelting, fuel, mobs and spawns, damage types, status
//! effects, biomes, and tags.
//!
//! Contract: docs/architecture.md section 3.2. The data tables live
//! under `catalog/`, one file per family; crates/content/README.md
//! describes their row format.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod biomes;
mod blocks;
mod catalog;
mod combat;
mod content;
mod content_codec;
mod decode_context;
mod enchantments;
mod items;
mod mobs;
mod recipes;
mod tags;

pub use biomes::biome::Biome;
pub use biomes::biome_def::BiomeDef;
pub use biomes::grass_modifier::GrassModifier;
pub use biomes::precipitation::Precipitation;
pub use biomes::temperature_modifier::TemperatureModifier;
pub use blocks::attach_face::AttachFace;
pub use blocks::bed_part::BedPart;
pub use blocks::block_def::BlockDef;
pub use blocks::block_id::BlockId;
pub use blocks::block_kind::BlockKind;
pub use blocks::block_loot::BlockLoot;
pub use blocks::block_model::BlockModel;
pub use blocks::block_registry::BlockRegistry;
pub use blocks::block_state_id::BlockStateId;
pub use blocks::chest_type::ChestType;
pub use blocks::collision_rule::CollisionRule;
pub use blocks::copper_stage::CopperStage;
pub use blocks::coral_kind::CoralKind;
pub use blocks::crop_kind::CropKind;
pub use blocks::door_hinge::DoorHinge;
pub use blocks::double_block_half::DoubleBlockHalf;
pub use blocks::drop_context::DropContext;
pub use blocks::dye_color::DyeColor;
pub use blocks::flammability::Flammability;
pub use blocks::fluid_kind::FluidKind;
pub use blocks::fluid_state::FluidState;
pub use blocks::fortune_rule::FortuneRule;
pub use blocks::half::Half;
pub use blocks::leaf_type::LeafType;
pub use blocks::mineral_kind::MineralKind;
pub use blocks::ore_kind::OreKind;
pub use blocks::potted_plant::PottedPlant;
pub use blocks::property_key::PropertyKey;
pub use blocks::property_spec::PropertySpec;
pub use blocks::property_value_error::PropertyValueError;
pub use blocks::render_layer::RenderLayer;
pub use blocks::rail_shape::RailShape;
pub use blocks::redstone_side::RedstoneSide;
pub use blocks::rock_kind::RockKind;
pub use blocks::shape_id::ShapeId;
pub use blocks::silk_rule::SilkRule;
pub use blocks::slab_type::SlabType;
pub use blocks::small_flower::SmallFlower;
pub use blocks::stairs_shape::StairsShape;
pub use blocks::state_flags::StateFlags;
pub use blocks::state_info::StateInfo;
pub use blocks::state_parse_error::StateParseError;
pub use blocks::tall_flower::TallFlower;
pub use blocks::tint_kind::TintKind;
pub use blocks::unknown_block_name::UnknownBlockName;
pub use blocks::wall_side::WallSide;
pub use blocks::wood_type::WoodType;
pub use combat::damage_scaling::DamageScaling;
pub use combat::damage_source::DamageSource;
pub use combat::damage_type::DamageType;
pub use combat::damage_type_def::DamageTypeDef;
pub use combat::effect_category::EffectCategory;
pub use combat::status_effect::StatusEffect;
pub use combat::status_effect_def::StatusEffectDef;
pub use content::Content;
pub use content_codec::ContentCodec;
pub use decode_context::DecodeContext;
pub use enchantments::cost_range::CostRange;
pub use enchantments::enchant_target::EnchantTarget;
pub use enchantments::enchantability::enchantability;
pub use enchantments::enchantment::Enchantment;
pub use enchantments::enchantment_def::EnchantmentDef;
pub use enchantments::exclusivity_group::ExclusivityGroup;
pub use items::armor_material::ArmorMaterial;
pub use items::armor_material_def::ArmorMaterialDef;
pub use items::armor_piece::ArmorPiece;
pub use items::food_def::FoodDef;
pub use items::food_effect::FoodEffect;
pub use items::food_kind::FoodKind;
pub use items::harvest_tier::HarvestTier;
pub use items::head_kind::HeadKind;
pub use items::item_def::ItemDef;
pub use items::item_drop::ItemDrop;
pub use items::item_id::ItemId;
pub use items::item_kind::ItemKind;
pub use items::item_registry::ItemRegistry;
pub use items::item_use::ItemUse;
pub use items::mining_speed::MiningSpeed;
pub use items::custom_potion::CustomPotion;
pub use items::potion_base::PotionBase;
pub use items::potion_cloud::PotionCloud;
pub use items::potion_dose::Dose;
pub use items::potion_effect::PotionEffect;
pub use items::potion_form::PotionForm;
pub use items::potion_tier::PotionTier;
pub use items::potion_type::PotionType;
pub use items::rarity::Rarity;
pub use items::seed_kind::SeedKind;
pub use items::stew_flower::stew_effect_of;
pub use items::thrown_kind::ThrownKind;
pub use items::tool_def::ToolDef;
pub use items::tool_kind::ToolKind;
pub use items::tool_material::ToolMaterial;
pub use items::tool_material_def::ToolMaterialDef;
pub use items::unknown_item_name::UnknownItemName;
pub use mobs::horse_food::{horse_food, HorseFood};
pub use mobs::job::Job;
pub use mobs::loot_condition::LootCondition;
pub use mobs::loot_entry::LootEntry;
pub use mobs::loot_item::LootItem;
pub use mobs::mob_attack::MobAttack;
pub use mobs::mob_def::MobDef;
pub use mobs::mob_kind::MobKind;
pub use mobs::price_multiplier::PriceMultiplier;
pub use mobs::profession::{Profession, TOP_LEVEL};
pub use mobs::spawn_category::SpawnCategory;
pub use mobs::spawn_entry::SpawnEntry;
pub use mobs::spawn_rule::SpawnRule;
pub use mobs::tame_rule::TameRule;
pub use mobs::trade::Trade;
pub use mobs::xp_reward::XpReward;
pub use mobs::coat::Coat;
pub use catalog::trades::books::STANDARD_BOOKS;
pub use mobs::trade_goods::TradeGoods;
pub use mobs::trade_switches::TradeSwitches;
pub use mobs::villager_type::VillagerType;
pub use recipes::brewing_book::BrewingBook;
pub use recipes::cooking_book::CookingBook;
pub use recipes::cooking_kind::CookingKind;
pub use recipes::cooking_recipe::CookingRecipe;
pub use recipes::cooking_station::CookingStation;
pub use recipes::ingredient::Ingredient;
pub use recipes::recipe::Recipe;
pub use recipes::recipe_book::RecipeBook;
pub use recipes::recipe_id::RecipeId;
pub use recipes::shaped_recipe::ShapedRecipe;
pub use recipes::shapeless_recipe::ShapelessRecipe;
pub use recipes::stonecutting::StonecuttingRecipe;
pub use recipes::stonecutting_book::StonecuttingBook;
pub use tags::block_tag::BlockTag;
pub use tags::item_tag::ItemTag;
pub use tags::tag_registry::TagRegistry;
pub use items::armor_trim::ArmorTrim;
pub use items::dyeing::{is_dyeable, mix_dye_colors};
pub use items::trim_material::TrimMaterial;
pub use items::trim_pattern::TrimPattern;
pub use items::banner_arms::{BannerArms, MAX_BANNER_LAYERS};
pub use items::banner_layer::BannerLayer;
pub use items::banner_pattern::{BannerPattern, FREE_PATTERNS};
pub use items::pattern_item::PatternItem;
pub use recipes::arms_recipe::ArmsRecipe;
pub use recipes::dye_recipe::DyeRecipe;
pub use mobs::activity::Activity;
pub use catalog::mobs::voices::VOICE_PLAN;
pub use mobs::mob_cue::MobCue;
pub use mobs::mob_sound::MobSound;
pub use mobs::voice_plan::VoicePlan;
pub use mobs::place_kind::{PlaceKind, PLACE_RANGE};
pub use mobs::villager_food::{
  villager_food_points, villager_takes, MEAL_POINTS, PLENTY_POINTS,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
