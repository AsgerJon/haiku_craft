//! TexturePack: the block and item textures of a resource pack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet, HashMap};

use haiku_content::{
  ArmorMaterial, ArmorPiece, BannerPattern, BlockKind, BlockModel, Content,
  CopperStage, CropKind, DyeColor, ItemId, ItemKind, MineralKind, MobKind,
  PropertyKey, RockKind, StatusEffect, TrimPattern, WoodType,
};
use haiku_core::Rgb;

use crate::armour_looks::ArmourLooks;
use crate::arms_looks::ArmsLooks;
use crate::armour_sheet::{armour_file, armour_of, laid_over};
use crate::dye_look::{tinted_texels, LEATHER_RGB};
use crate::look_tiles::{bake_looks, STITCH_FILES, TRIM_FILES};
use crate::look_pictures::{read_baby_wool, read_looks};
use crate::mob_look::MobLook;
use crate::fight_pictures::read_fight;
use crate::glass_art::GLASS_SETS;
use crate::glass_files::{read_glass, GlassTable};
use crate::glint_art::GlintArt;
use crate::gui_skin::GuiSkin;
use crate::creature_model::holds_wool;
use crate::moving_tile::MovingTile;
use crate::pack_image::PackImage;
use crate::potion_look::tint_texel;
use crate::resource_pack_stack::ResourcePackStack;
use crate::shield_model::holds_shield;
use crate::sky_art::SkyArt;
use crate::shulker_picture::box_tiles;
use crate::skin_key::SkinKey;
use crate::stand_in::{
  banner_cut, icon_of, icon_sheet, part_in, pot_top, sign_cut, state_files,
  Part,
};
use crate::texture_atlas::{
  dye, look, DESTROY_STAGES, ENTITY_TILES, SWEEP_TILES, TILE_SIDE,
};
use crate::texture_id::{
  has_six_way_front, ROLES_PER_BLOCK, ROLE_BASE, ROLE_BOTTOM,
  ROLE_CRACKED_SLIGHT, ROLE_CRACKED_VERY, ROLE_FILLED_SIDE, ROLE_FRONT,
  ROLE_FRONT_LIT, ROLE_FRONT_VERTICAL, ROLE_HYDRATION_FIRST, ROLE_INNER,
  ROLE_INSIDE, ROLE_LID_FRONT, ROLE_LID_SIDE, ROLE_LIT, ROLE_RAIL_CORNER,
  ROLE_SIDE, ROLE_SPELEOTHEM_FIRST, ROLE_TOP, ROLE_TOP_FILLED,
};
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::{
  decode_frames, decode_image, decode_strip, decode_tile, tile_of,
};
use crate::texture_pack_source::{
  first_layer, layer_file, read_pack_files, PackFiles, BLOCK_FOLDER,
  ITEM_FOLDER,
};
use crate::trim_look::{trim_file, trim_shades};
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The start of a destroy stage file name in the block folder (R155).
const DESTROY_PREFIX: &str = "destroy_stage_";

/// The suffix of a texture file name (R149).
const PNG_SUFFIX: &str = ".png";

/// What an animation file adds to the name of its picture (R556).
const META_SUFFIX: &str = ".mcmeta";

/// The flow strips of water and lava, which the sides of a fluid show
/// (R556).
const WATER_FLOW: &str = "water_flow.png";
const LAVA_FLOW: &str = "lava_flow.png";

/// The number of pictures of a compass needle in the pack, files
/// `compass_00.png` to `compass_31.png` (R537).
pub(crate) const COMPASS_FILES: usize = 32;

/// The files of the two coloured layers of the potion items, in the item
/// folder of a pack: the liquid of the three bottles and the head of the
/// tipped arrow (R547). The atlas tints each with the potion's colour.
pub(crate) const LIQUID_FILES: [&str; 2] =
  ["potion_overlay.png", "tipped_arrow_head.png"];

/// The files of the three pictures of a drawn bow, in the item folder of
/// a pack, from the first pull to the full draw (L6101; R553).
const BOW_FILES: [&str; 3] =
  ["bow_pulling_0.png", "bow_pulling_1.png", "bow_pulling_2.png"];

/// The picture of wings that carry no more, in the item folder of a pack
/// (R558). It is the last of the small entities' tiles.
const TORN_WINGS: [&str; 1] = ["elytra_broken.png"];

/// The sheet of the worn wings in a pack (R558).
const WING_PICTURE: &str =
  "assets/minecraft/textures/entity/equipment/wings/elytra.png";

/// The sheet of the shield in a pack that bears arms, a white field on its
/// plate (R652).
const ARMS_PLATE: &str =
  "assets/minecraft/textures/entity/shield/shield_base.png";

/// The stem of the picture of a bare field, for a banner and a shield
/// (R652).
const FIELD_FILE: &str = "base";

/// The sheet of the shield in a pack, without a pattern (R650).
const SHIELD_PICTURE: &str =
  "assets/minecraft/textures/entity/shield/shield_base_nopattern.png";

/// The folder of the chest sheets in a pack (R198, R242).
const CHEST_FOLDER: &str = "assets/minecraft/textures/entity/chest";

/// The folder of the sheets of the shulker boxes in a pack (R681).
const BOX_FOLDER: &str = "assets/minecraft/textures/entity/shulker";

/// The pack folder of the decorated pot's pictures (R253). They are entity
/// pictures, not block files, so the loader reads them from here.
const POT_FOLDER: &str = "assets/minecraft/textures/entity/decorated_pot";

/// The sheet of a banner's white cloth and its pole in a pack (R556).
const BANNER_SHEET: &str =
  "assets/minecraft/textures/entity/banner/banner_base.png";

/// The sheet of a sheep's white wool in a pack (R557).
const WOOL_SHEET: &str =
  "assets/minecraft/textures/entity/sheep/sheep_wool.png";

/// The clothes of a villager of the plains, laid out as the villager's own
/// sheet (R557).
const VILLAGER_CLOTHES: &str =
  "assets/minecraft/textures/entity/villager/type/plains.png";

/// The pack folder of the sheets of worn armour (R556).
const ARMOUR_FOLDER: &str =
  "assets/minecraft/textures/entity/equipment";

/// What the name of the stitches of leather adds to that of the leather,
/// for icons and for sheets alike (R565).
const OVERLAY_SUFFIX: &str = "_overlay.png";

/// The pack folder of the trims of armour icons (R566).
const TRIM_ICON_FOLDER: &str = "assets/minecraft/textures/trims/items";

/// The pictures of the small entities, as (sheet under `MOB_FOLDER`, the
/// width the part is measured for, the part): the side of an arrow, whose
/// feathers are at the left, and an experience orb of middle size (R556).
const ENTITY_PARTS: [(&str, u32, Part); 2] = [
  ("projectiles/arrow.png", 32, (0, 0, 16, 5)),
  ("experience/experience_orb.png", 64, (16, 16, 16, 16)),
];

/// The pictures of the arc of a sweep in a pack, but for their number and
/// their ending (R671).
const SWEEP_PICTURE: &str = "assets/minecraft/textures/particle/sweep_";

/// The pack folder of the pictures of the status effects (R597).
const EFFECT_FOLDER: &str = "assets/minecraft/textures/mob_effect";

/// The pack folder of the mob pictures (R436). Each mob's file is a path
/// under it, as `MOB_SKINS` gives.
const MOB_FOLDER: &str = "assets/minecraft/textures/entity";

/// The picture each roster mob takes from `MOB_FOLDER`, as `(mob, path)`
/// pairs (R436, APPROX). The spec gives one picture per variant (13.4.1)
/// but names no file, so each choice is ours: the adult temperate picture
/// of the pig, cow, and chicken, the brown horse, the brown rabbit (R440),
/// the tabby cat, the red fox (R441), the armadillo (R442), the brown
/// llama (R444), and the plain picture of the rest. A mob whose file the
/// pack lacks keeps its solid colour. The camel folder is in the pack too,
/// so the camel takes its adult picture (R445, APPROX). The wither skeleton
/// takes its own picture from the skeleton folder (four-creatures spec
/// 8.1; R511: until then it took the skeleton's). The vex takes the
/// illager folder's `vex.png` (R540; the pack's second picture,
/// `vex_charging.png`, is not used). The iron golem takes the picture
/// without cracks, and the zombie villager the one without clothes (R576).
/// The mooshroom takes the red picture from the cow's folder; its brown one
/// is a look (`look_pictures.rs`, R596).
const MOB_SKINS: [(MobKind, &str); 22] = [
  (MobKind::Pig, "pig/pig_temperate.png"),
  (MobKind::Cow, "cow/cow_temperate.png"),
  (MobKind::Sheep, "sheep/sheep.png"),
  (MobKind::Chicken, "chicken/chicken_temperate.png"),
  (MobKind::Zombie, "zombie/zombie.png"),
  (MobKind::Skeleton, "skeleton/skeleton.png"),
  (MobKind::Creeper, "creeper/creeper.png"),
  (MobKind::WitherSkeleton, "skeleton/wither_skeleton.png"),
  (MobKind::Vex, "illager/vex.png"),
  (MobKind::Villager, "villager/villager.png"),
  (MobKind::Wolf, "wolf/wolf.png"),
  (MobKind::Cat, "cat/cat_tabby.png"),
  (MobKind::Horse, "horse/horse_brown.png"),
  (MobKind::Rabbit, "rabbit/rabbit_brown.png"),
  (MobKind::Fox, "fox/fox.png"),
  (MobKind::Armadillo, "armadillo/armadillo.png"),
  (MobKind::Llama, "llama/llama_brown.png"),
  (MobKind::Camel, "camel/camel.png"),
  (MobKind::IronGolem, "iron_golem/iron_golem.png"),
  (
    MobKind::ZombieVillager,
    "zombie_villager/zombie_villager.png",
  ),
  (MobKind::Witch, "witch/witch.png"),
  (MobKind::Mooshroom, "cow/mooshroom_red.png"),
];

/// The chest sheet each chest kind cuts its tiles from, as `(kind, file
/// name in CHEST_FOLDER)`. Each sheet is the 64 by 64 UV picture of the
/// chest model (R198, R242). A kind whose sheet the pack lacks keeps no
/// tiles from it.
const CHEST_SHEETS: [(BlockKind, &str); 6] = [
  (BlockKind::Chest, "normal.png"),
  (BlockKind::TrappedChest, "trapped.png"),
  (
    BlockKind::CopperChest(CopperStage::Unaffected),
    "copper.png",
  ),
  (
    BlockKind::CopperChest(CopperStage::Exposed),
    "copper_exposed.png",
  ),
  (
    BlockKind::CopperChest(CopperStage::Weathered),
    "copper_weathered.png",
  ),
  (
    BlockKind::CopperChest(CopperStage::Oxidized),
    "copper_oxidized.png",
  ),
];

/// The side of the chest sheet at the vanilla size, in texels (R198). A
/// pack of a larger size gives a sheet whose side is a multiple of this.
const CHEST_SHEET_SIDE: u32 = 64;

/// The part of the chest sheet each chest tile is cut from, as `(role, (x,
/// y, width, height))` (R198, R200, R223). The side is the base's west
/// face, the front is its north face, the top is the lid's top, and the
/// bottom is the base's underside. The lid's sides and front are the strips
/// under its top, and the inside is the base's top, seen when the lid is
/// open. All are in vanilla's chest layout.
const CHEST_REGIONS: [(usize, (u32, u32, u32, u32)); 7] = [
  (ROLE_SIDE, (0, 33, 14, 10)),
  (ROLE_FRONT, (14, 33, 14, 10)),
  (ROLE_TOP, (14, 0, 14, 14)),
  (ROLE_BOTTOM, (28, 19, 14, 14)),
  (ROLE_LID_SIDE, (0, 14, 14, 5)),
  (ROLE_LID_FRONT, (14, 14, 14, 5)),
  (ROLE_INSIDE, (14, 19, 14, 14)),
];

/// The face role of each file suffix a block texture may carry, in role
/// order (R149). The plain `<block>.png` serves every role that has no
/// suffixed file.
const FACE_FILES: [(usize, &str); 5] = [
  (ROLE_SIDE, "side"),
  (ROLE_TOP, "top"),
  (ROLE_BOTTOM, "bottom"),
  (ROLE_FRONT, "front"),
  (ROLE_FRONT_LIT, "front_on"),
];

/// The items whose pack file has another stem, as `(item, stem)` pairs
/// (R196). The enchanted golden apple takes the golden apple's sprite, as
/// the game has no enchantment glint, and the pack names Redstone Dust and
/// the turtle shell helmet `redstone` and `turtle_helmet`. The spec gives no
/// pack file names, so these are our own choice. The shield and the
/// heads have no icon in the pack; theirs is cut from a sheet
/// (`bake_icons`, R556). The
/// Nether Quartz takes the pack's `quartz` picture (R255, APPROX): the pack
/// has no `nether_quartz.png`. The Disc Fragment takes the pack's
/// `disc_fragment_5` picture (R257, APPROX): the pack has no
/// `disc_fragment.png`, and the spec names the item only as Disc Fragment.
/// The Ender Compass takes the pack's first compass picture, `compass_00`
/// (R528), as its plain sprite. The 32 compass pictures are also the
/// needle's turns, which `compass_frames` reads for the atlas (R537).
/// The Tipped Arrow takes the pack's `tipped_arrow_base` as its plain
/// layer (R547); its coloured layer is `tipped_arrow_head`, read apart
/// (`LIQUID_FILES`). The rockets of every flight duration look the same
/// (R558). The Ship Book takes `written_book` (R600, APPROX). The banner
/// patterns of the Thing and of the Snout are called by what they show in
/// the pack (R652). The Super Ender Pearl has the picture of the Ender Pearl
/// (R693), and `lime` turns its colour (R725).
const ITEM_FILE_ALIASES: [(&str, &str); 13] = [
  ("enchanted_golden_apple", "golden_apple"),
  ("redstone_dust", "redstone"),
  ("turtle_shell_helmet", "turtle_helmet"),
  ("nether_quartz", "quartz"),
  ("disc_fragment", "disc_fragment_5"),
  ("ender_compass", "compass_00"),
  ("tipped_arrow", "tipped_arrow_base"),
  ("firework_rocket_2", "firework_rocket"),
  ("firework_rocket_3", "firework_rocket"),
  ("ship_book", "written_book"),
  ("thing_banner_pattern", "mojang_banner_pattern"),
  ("snout_banner_pattern", "piglin_banner_pattern"),
  ("super_ender_pearl", "ender_pearl"),
];

/// The lime of the Super Ender Pearl by the light of the picture that it is
/// made of, 0 to 255, each as red, green and blue; a straight line lies
/// between two steps (APPROX, our own choice on both packs, R725).
const LIMES: [(u32, [u32; 3]); 5] = [
  (0, [18, 44, 4]),
  (70, [62, 130, 8]),
  (130, [132, 214, 22]),
  (190, [196, 250, 72]),
  (255, [246, 255, 206]),
];

/// The blocks whose pack file has another stem, as `(block, stem)` pairs
/// (R196). The first eight are of R556: a fluid takes its still picture,
/// fire and frosted ice their first, a smooth sandstone the top of its
/// sandstone, and the bamboo fence and gate take bamboo planks, as the
/// pack's pictures of them are sheets for a model this game does not have.
/// A block of metal takes its metal's stem, such as `gold_block`
/// for `block_of_gold`, and the lapis ores take `lapis_ore` and
/// `deepslate_lapis_ore`. Own choice: the spec gives no pack file names.
/// Each wood takes its log's stem, and its bark covers every face (R205,
/// `plain_file`). Snow and magma take `snow` and `magma` (R205). The
/// infested blocks look like their host, so they take its stem (R220).
/// The Shelf Mushroom takes `shelf_mushroom_stage1`, the grown form (R226,
/// APPROX): the pack has no `shelf_mushroom.png`, and growth is not built.
/// The Creaking Heart takes its dormant side, the form the block is built
/// in (R227); its top is in `TOP_FILE_ALIASES`. The Calibrated Sculk Sensor
/// takes `calibrated_sculk_sensor_input`, so its side is the pack's
/// `calibrated_sculk_sensor_input_side.png` (R228); its top is in
/// `TOP_FILE_ALIASES`. The amethyst overlay is not built. Suspicious Sand
/// and Suspicious Gravel take their stage 0 files (APPROX, R241): the
/// dusted stages 1 to 3 are not built, so those pack files stay unmatched.
/// A Campfire's plain roles are its unlit logs, `campfire_log` (R253). A
/// Soul Campfire has no unlit log file, so its plain roles take its only
/// log file, `soul_campfire_log_lit` (APPROX, R253). The flame pictures
/// `campfire_fire` and `soul_campfire_fire` are animated and not drawn.
/// The stronghold blocks of R528 take existing files, as the spec gives no
/// new art: each warded brick block and the Warded Obsidian take their
/// ordinary counterpart's file (their stairs take it through
/// `texture_base`), the Warded Grate takes `copper_grate`, the Ward takes
/// `purple_stained_glass` (a see-through violet, apart from the grate), the
/// Brazier takes `netherite_block` (its lit file is in `LIT_FILE_ALIASES`),
/// the Pedestal takes `quartz_block`, the Keystone Pedestal takes
/// `chiseled_quartz_block`, and the Provision Chest takes the barrel's
/// files. The Warded Lamp of R531 takes `redstone_lamp` (its lit file,
/// `redstone_lamp_on`, is in `LIT_FILE_ALIASES`). The blocks of the great
/// End ship take existing files too (R600; the End ship design, 7.1): a dark
/// Ship Lamp is `amethyst_block`, and the Wing Loom has the front of the
/// loom, while its sides, its top and its lit top are in the tables below.
/// The design names no file for the Wing Mount, which takes `gold_block`,
/// nor for the Helm, which takes `stripped_cherry_log`, the wood of the
/// crates and the boats aboard (APPROX). Both default packs hold every one
/// of these files.
const BLOCK_FILE_ALIASES: [(&str, &str); 73] = [
  ("water", "water_still"),
  ("lava", "lava_still"),
  ("fire", "fire_0"),
  ("frosted_ice", "frosted_ice_0"),
  ("smooth_sandstone", "sandstone_top"),
  ("smooth_red_sandstone", "red_sandstone_top"),
  ("bamboo_fence", "bamboo_planks"),
  ("bamboo_fence_gate", "bamboo_planks"),
  ("smooth_quartz", "quartz_block_bottom"),
  ("azalea", "azalea_plant"),
  ("flowering_azalea", "flowering_azalea_top"),
  ("block_of_coal", "coal_block"),
  ("block_of_copper", "copper_block"),
  ("block_of_diamond", "diamond_block"),
  ("block_of_emerald", "emerald_block"),
  ("block_of_gold", "gold_block"),
  ("block_of_iron", "iron_block"),
  ("block_of_lapis_lazuli", "lapis_block"),
  ("block_of_netherite", "netherite_block"),
  ("block_of_redstone", "redstone_block"),
  ("redstone_wire", "redstone_dust_dot"),
  ("redstone_torch", "redstone_torch_off"),
  ("exposed_block_of_copper", "exposed_copper"),
  ("weathered_block_of_copper", "weathered_copper"),
  ("oxidized_block_of_copper", "oxidized_copper"),
  ("lapis_lazuli_ore", "lapis_ore"),
  ("deepslate_lapis_lazuli_ore", "deepslate_lapis_ore"),
  ("hay_bale", "hay_block"),
  ("dried_kelp_block", "dried_kelp"),
  ("snow_block", "snow"),
  ("magma_block", "magma"),
  ("oak_wood", "oak_log"),
  ("spruce_wood", "spruce_log"),
  ("birch_wood", "birch_log"),
  ("jungle_wood", "jungle_log"),
  ("acacia_wood", "acacia_log"),
  ("dark_oak_wood", "dark_oak_log"),
  ("mangrove_wood", "mangrove_log"),
  ("cherry_wood", "cherry_log"),
  ("pale_oak_wood", "pale_oak_log"),
  ("poplar_wood", "poplar_log"),
  ("stripped_oak_wood", "stripped_oak_log"),
  ("infested_stone", "stone"),
  ("infested_cobblestone", "cobblestone"),
  ("infested_stone_bricks", "stone_bricks"),
  ("infested_mossy_stone_bricks", "mossy_stone_bricks"),
  ("infested_cracked_stone_bricks", "cracked_stone_bricks"),
  ("infested_chiseled_stone_bricks", "chiseled_stone_bricks"),
  ("infested_deepslate", "deepslate"),
  ("shelf_mushroom", "shelf_mushroom_stage1"),
  ("creaking_heart", "creaking_heart_dormant"),
  ("calibrated_sculk_sensor", "calibrated_sculk_sensor_input"),
  ("suspicious_sand", "suspicious_sand_0"),
  ("suspicious_gravel", "suspicious_gravel_0"),
  ("campfire", "campfire_log"),
  ("soul_campfire", "soul_campfire_log_lit"),
  ("warded_stone_bricks", "stone_bricks"),
  ("warded_mossy_stone_bricks", "mossy_stone_bricks"),
  ("warded_cracked_stone_bricks", "cracked_stone_bricks"),
  ("warded_deepslate_bricks", "deepslate_bricks"),
  ("warded_cracked_deepslate_bricks", "cracked_deepslate_bricks"),
  ("warded_obsidian", "obsidian"),
  ("warded_grate", "copper_grate"),
  ("ward", "purple_stained_glass"),
  ("brazier", "netherite_block"),
  ("pedestal", "quartz_block"),
  ("keystone_pedestal", "chiseled_quartz_block"),
  ("provision_chest", "barrel"),
  ("warded_lamp", "redstone_lamp"),
  ("ship_lamp", "amethyst_block"),
  ("wing_loom", "loom"),
  ("wing_mount", "gold_block"),
  ("helm", "stripped_cherry_log"),
];

/// The top file of the blocks whose top does not follow their stem, as
/// `(block, file stem)` pairs (R227). The Creaking Heart's dormant top is
/// `creaking_heart_top_dormant`, which `<stem>_top` cannot reach from the
/// dormant stem. Only the top takes it; the bottom copies the top (R200).
/// The Calibrated Sculk Sensor's top is `calibrated_sculk_sensor_top`,
/// which its input stem cannot reach (R228). A Beehive's ends are
/// `beehive_end`, which its top takes; its bottom copies the top (R232).
/// The Grindstone's top is the rim of its wheel (R556), and its sides are
/// the flat of it. A Respawn Anchor
/// shows its uncharged top, `respawn_anchor_top_off`, as charging is not
/// built (APPROX, R240); its bottom is `respawn_anchor_bottom` by the bottom
/// rule. A Wing Loom at rest has the violet stone of the ship's lamps on its
/// top (R600).
const TOP_FILE_ALIASES: [(&str, &str); 13] = [
  ("dispenser", "furnace_top"),
  ("dropper", "furnace_top"),
  ("sticky_piston", "piston_top_sticky"),
  ("small_dripleaf", "small_dripleaf_stem_top"),
  // A plain piston head's plate is the piston's top picture (R309).
  ("piston_head", "piston_top"),
  ("creaking_heart", "creaking_heart_top_dormant"),
  ("calibrated_sculk_sensor", "calibrated_sculk_sensor_top"),
  ("trial_spawner", "trial_spawner_top_inactive"),
  ("beehive", "beehive_end"),
  ("grindstone", "grindstone_round"),
  ("respawn_anchor", "respawn_anchor_top_off"),
  ("bell", "bell_top"),
  ("wing_loom", "amethyst_block"),
];

/// The side file of the blocks whose side does not follow their stem, as
/// `(block, file stem)` pairs (R229, R233). A Trial Spawner shows its
/// inactive side and a Vault its off side, the files of its resting state
/// (APPROX: the states are not built, so the block never changes). A
/// Cartography Table shows `cartography_table_side1` on every side, as a
/// cube has one side tile (APPROX, R233); its side2 and side3 files are not
/// drawn. A Grindstone shows its wheel, `grindstone_side`, on its sides
/// (R556). A Respawn Anchor shows
/// its side at charge 0, `respawn_anchor_side0`, on every side (APPROX,
/// R240); the side1 to side4 charge files are not drawn, as charging is not
/// built. A Wing Loom has the sides of a Purpur Pillar (R600).
const SIDE_FILE_ALIASES: [(&str, &str); 14] = [
  ("dispenser", "furnace_side"),
  ("dropper", "furnace_side"),
  ("crafter", "crafter_east"),
  ("small_dripleaf", "small_dripleaf_stem_top"),
  ("trial_spawner", "trial_spawner_side_inactive"),
  ("vault", "vault_side_off"),
  ("cartography_table", "cartography_table_side1"),
  ("grindstone", "grindstone_side"),
  ("respawn_anchor", "respawn_anchor_side0"),
  // A hopper's side is its outside picture, and its bottom takes that side
  // (`bottom_is_side`). A lectern's side is its sides picture (R246).
  ("hopper", "hopper_outside"),
  ("lectern", "lectern_sides"),
  // A sticky piston's sides are the piston's, and a piston head's plate and
  // pole sides too (R309). The piston's own sides are its `piston_side`.
  ("sticky_piston", "piston_side"),
  ("piston_head", "piston_side"),
  ("wing_loom", "purpur_pillar_side"),
];

/// The bottom file of the blocks whose bottom does not follow their stem, as
/// (the first 25 of R556: most show their top again, and the grassy blocks
/// show dirt)
/// `(block, file stem)` pairs (R246, APPROX). A Lectern shows `lectern_base`
/// on its bottom, the base's picture; the spec names no bottom picture, so
/// the choice is ours. Without the file, the bottom is the bottom rule's.
/// A sticky piston's back is `piston_bottom`, and a piston head's pole is
/// `piston_inner` (R309, APPROX: the spec names no picture).
const BOTTOM_FILE_ALIASES: [(&str, &str); 28] = [
  ("dispenser", "furnace_top"),
  ("dropper", "furnace_top"),
  ("grass_block", "dirt"),
  ("mycelium", "dirt"),
  ("podzol", "dirt"),
  ("dirt_path", "dirt"),
  ("crafting_table", "oak_planks"),
  ("calibrated_sculk_sensor", "sculk_sensor_bottom"),
  ("small_dripleaf", "small_dripleaf_stem_bottom"),
  ("furnace", "furnace_top"),
  ("blast_furnace", "blast_furnace_top"),
  ("big_dripleaf", "big_dripleaf_top"),
  ("basalt", "basalt_top"),
  ("polished_basalt", "polished_basalt_top"),
  ("muddy_mangrove_roots", "muddy_mangrove_roots_top"),
  ("ancient_debris", "ancient_debris_top"),
  ("mangrove_roots", "mangrove_roots_top"),
  ("melon", "melon_top"),
  ("ochre_froglight", "ochre_froglight_top"),
  ("verdant_froglight", "verdant_froglight_top"),
  ("pearlescent_froglight", "pearlescent_froglight_top"),
  ("lodestone", "lodestone_top"),
  ("pumpkin", "pumpkin_top"),
  ("carved_pumpkin", "pumpkin_top"),
  ("jack_o_lantern", "pumpkin_top"),
  ("lectern", "lectern_base"),
  ("sticky_piston", "piston_bottom"),
  ("piston_head", "piston_inner"),
];

/// The lit file of the blocks that are lit as a whole, as `(block, file
/// stem)` pairs (R233). A lit Redstone Lamp shows `redstone_lamp_on` on
/// every face, in the lit role (`ROLE_LIT`). The 17 candles show their
/// `_lit` file the same way (R235); a candle with no lit file shows its
/// side tile. The four Copper Bulbs show their `_lit` file in the lit role
/// (R240). Their `_powered` and `_lit_powered` files are not drawn: the
/// powered state comes from redstone, which is not built. The two Cave
/// Vines show their `_lit` files, which are the berried form (R251). A
/// Candle Cake shows its candle's `_lit` file in the lit role, where its
/// candle stands (R260); its cake faces keep their own files. A powered
/// Repeater or Comparator shows its `_on` file in the lit role (R304); the
/// plain file is the picture of the unpowered diode. A powered, detector, or
/// activator rail shows its `_on` file while its `Powered` flag is set
/// (R310). A lit Ship Lamp shows `pearlescent_froglight_side` (R600). A
/// Sculk Catalyst in bloom shows its lit file on its four sides alone
/// (L6129, R679).
const LIT_FILE_ALIASES: [(&str, &str); 53] = [
  ("cave_vines", "cave_vines_lit"),
  ("cave_vines_plant", "cave_vines_plant_lit"),
  ("redstone_lamp", "redstone_lamp_on"),
  ("redstone_torch", "redstone_torch"),
  ("repeater", "repeater_on"),
  ("comparator", "comparator_on"),
  ("powered_rail", "powered_rail_on"),
  ("detector_rail", "detector_rail_on"),
  ("activator_rail", "activator_rail_on"),
  ("copper_bulb", "copper_bulb_lit"),
  ("exposed_copper_bulb", "exposed_copper_bulb_lit"),
  ("weathered_copper_bulb", "weathered_copper_bulb_lit"),
  ("oxidized_copper_bulb", "oxidized_copper_bulb_lit"),
  ("candle", "candle_lit"),
  ("white_candle", "white_candle_lit"),
  ("orange_candle", "orange_candle_lit"),
  ("magenta_candle", "magenta_candle_lit"),
  ("light_blue_candle", "light_blue_candle_lit"),
  ("yellow_candle", "yellow_candle_lit"),
  ("lime_candle", "lime_candle_lit"),
  ("pink_candle", "pink_candle_lit"),
  ("gray_candle", "gray_candle_lit"),
  ("light_gray_candle", "light_gray_candle_lit"),
  ("cyan_candle", "cyan_candle_lit"),
  ("purple_candle", "purple_candle_lit"),
  ("blue_candle", "blue_candle_lit"),
  ("brown_candle", "brown_candle_lit"),
  ("green_candle", "green_candle_lit"),
  ("red_candle", "red_candle_lit"),
  ("black_candle", "black_candle_lit"),
  ("candle_cake", "candle_lit"),
  ("white_candle_cake", "white_candle_lit"),
  ("orange_candle_cake", "orange_candle_lit"),
  ("magenta_candle_cake", "magenta_candle_lit"),
  ("light_blue_candle_cake", "light_blue_candle_lit"),
  ("yellow_candle_cake", "yellow_candle_lit"),
  ("lime_candle_cake", "lime_candle_lit"),
  ("pink_candle_cake", "pink_candle_lit"),
  ("gray_candle_cake", "gray_candle_lit"),
  ("light_gray_candle_cake", "light_gray_candle_lit"),
  ("cyan_candle_cake", "cyan_candle_lit"),
  ("purple_candle_cake", "purple_candle_lit"),
  ("blue_candle_cake", "blue_candle_lit"),
  ("brown_candle_cake", "brown_candle_lit"),
  ("green_candle_cake", "green_candle_lit"),
  ("red_candle_cake", "red_candle_lit"),
  ("black_candle_cake", "black_candle_lit"),
  ("campfire", "campfire_log_lit"),
  ("soul_campfire", "soul_campfire_log_lit"),
  ("brazier", "shroomlight"),
  ("warded_lamp", "redstone_lamp_on"),
  ("ship_lamp", "pearlescent_froglight_side"),
  ("sculk_catalyst", "sculk_catalyst_side_bloom"),
];

/// The filled top of the blocks whose top changes while a part is in, as
/// `(block, file stem)` pairs (R229, R231). An End Portal Frame with its eye
/// in shows `end_portal_frame_eye`, and a Composter at level 8 shows
/// `composter_ready`. An inverted Daylight Detector shows its inverted top,
/// `daylight_detector_inverted_top`, in the same role (R306). The top of a
/// Wing Loom at work shows the picture of a lit Ship Lamp (R600), and that
/// of a Sculk Catalyst in bloom its own (L6129, R679).
const FILLED_TOP_ALIASES: [(&str, &str); 5] = [
  ("end_portal_frame", "end_portal_frame_eye"),
  ("composter", "composter_ready"),
  ("daylight_detector", "daylight_detector_inverted_top"),
  ("wing_loom", "pearlescent_froglight_side"),
  ("sculk_catalyst", "sculk_catalyst_top_bloom"),
];

/// The honey front of the blocks that hold honey, as `(block, file stem)`
/// pairs (R232). A Bee Nest or Beehive at honey level 5 shows this front,
/// drawn in the lit front role, as a barrel shows its open front (R223).
/// APPROX: the spec names the honey level but no honey front.
const HONEY_FRONT_ALIASES: [(&str, &str); 2] = [
  ("beehive", "beehive_front_honey"),
  ("bee_nest", "bee_nest_front_honey"),
];

/// The vertical front of the blocks whose front shows on a top or bottom
/// face, as `(block, file stem)` pairs (R234). A Dispenser or Dropper facing
/// up or down shows its `_front_vertical` file in the vertical front role.
/// Without that file, the vertical front is the front file.
const VERTICAL_FRONT_ALIASES: [(&str, &str); 2] = [
  ("dispenser", "dispenser_front_vertical"),
  ("dropper", "dropper_front_vertical"),
];

/// The part picture of the blocks with a part of their own, as `(block, file
/// stem, role)` triples (R245, APPROX). A Cauldron's inside floor shows
/// `cauldron_inner`, and a Brewing Stand's base shows `brewing_stand_base`.
/// A Hopper's tops that face its bowl show `hopper_inside` (R246).
/// Their other faces use the pack's `cauldron_*` and `brewing_stand` files.
/// A pack without the part file shows the side tile in that role.
/// A rail's curve takes `rail_corner` in the rail corner role (R310). The
/// powered, detector, and activator rails have no curve file, so their
/// curves show their own pictures. A campfire's flames and the candle of a
/// Candle Cake are parts too (R556).
const PART_FILE_ALIASES: [(&str, &str, usize); 23] = [
  ("cauldron", "cauldron_inner", ROLE_INNER),
  ("brewing_stand", "brewing_stand_base", ROLE_BASE),
  ("hopper", "hopper_inside", ROLE_INNER),
  ("rail", "rail_corner", ROLE_RAIL_CORNER),
  ("campfire", "campfire_fire", ROLE_INNER),
  ("soul_campfire", "soul_campfire_fire", ROLE_INNER),
  ("candle_cake", "candle", ROLE_INNER),
  ("white_candle_cake", "white_candle", ROLE_INNER),
  ("orange_candle_cake", "orange_candle", ROLE_INNER),
  ("magenta_candle_cake", "magenta_candle", ROLE_INNER),
  ("light_blue_candle_cake", "light_blue_candle", ROLE_INNER),
  ("yellow_candle_cake", "yellow_candle", ROLE_INNER),
  ("lime_candle_cake", "lime_candle", ROLE_INNER),
  ("pink_candle_cake", "pink_candle", ROLE_INNER),
  ("gray_candle_cake", "gray_candle", ROLE_INNER),
  ("light_gray_candle_cake", "light_gray_candle", ROLE_INNER),
  ("cyan_candle_cake", "cyan_candle", ROLE_INNER),
  ("purple_candle_cake", "purple_candle", ROLE_INNER),
  ("blue_candle_cake", "blue_candle", ROLE_INNER),
  ("brown_candle_cake", "brown_candle", ROLE_INNER),
  ("green_candle_cake", "green_candle", ROLE_INNER),
  ("red_candle_cake", "red_candle", ROLE_INNER),
  ("black_candle_cake", "black_candle", ROLE_INNER),
];

/// The front file of the blocks whose pack front is a named picture, as
/// `(block, file stem)` pairs (R244). A Crafter shows `crafter_north` on its
/// front, since the pack has no crafter front file. Its four horizontal
/// files are each a picture for one facing, so one front tile cannot show
/// each facing: the north picture serves every facing, and the side keeps
/// the built-in look (APPROX).
/// A piston's front is its top picture, and a sticky piston's is the sticky
/// one (R309). A piston head's plate is the sticky picture while it is
/// sticky (R309), so its front alias is the sticky file, and its plain plate
/// takes `TOP_FILE_ALIASES`.
const FRONT_FILE_ALIASES: [(&str, &str); 5] = [
  ("crafter", "crafter_north"),
  ("piston", "piston_top"),
  ("sticky_piston", "piston_top_sticky"),
  ("piston_head", "piston_top_sticky"),
  ("small_dripleaf", "small_dripleaf_top"),
];

/// The cracked files of the blocks whose hatch stage shows a crack, as
/// `(block, [stem for stage 1, stem for stage 2])` pairs (R238). A Turtle
/// Egg at hatch stage 1 shows the slightly cracked file, and at stage 2 the
/// very cracked one. Own choice: the spec gives no pack file names, and the
/// stages follow the file names.
const CRACKED_FILE_ALIASES: [(&str, [&str; 2]); 1] = [(
  "turtle_egg",
  ["turtle_egg_slightly_cracked", "turtle_egg_very_cracked"],
)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The texels of each tile or item, by index, or None where the pack has
/// no texture (R149, R152).
type TexelTable = Vec<Option<Vec<u32>>>;

/// The texels of a tile with the name of the block file they were read
/// from (R564).
type NamedTile = (Vec<u32>, String);

/// A tile table whose tiles keep the names of their block files: a slot
/// the pack gives no texture is None (R564).
type NamedTable = Vec<Option<NamedTile>>;

/// The name of the block file each tile was read from, by tile index, or
/// None for a tile that no block file gave (R564).
type TileFiles = Vec<Option<String>>;

/// The textures of worn armour a pack gives, by piece and material (R556).
pub type ArmourTextures = Vec<((ArmorPiece, ArmorMaterial), PackImage)>;

/// The block and item textures of a resource pack (spec 11.7.2, R149,
/// R152).
///
/// A block `<name>` takes `<name>_top.png`, `<name>_side.png`, and
/// `<name>_bottom.png` for its face roles, and `<name>.png` for any role
/// without its own file. An item `<name>` takes `<name>.png` as its
/// sprite in the inventory. Files that name no block or item are
/// listed, not used.
#[derive(Clone, Debug, PartialEq)]
pub struct TexturePack {
  /// The texels of each tile the pack replaces, by tile index.
  tiles: Vec<Option<Vec<u32>>>,
  /// The file names that name no block, sorted.
  unmatched: Vec<String>,
  /// The texels of each item sprite, by item id.
  sprites: Vec<Option<Vec<u32>>>,
  /// The file names that name no item, sorted.
  item_unmatched: Vec<String>,
  /// The texels of each destroy stage, from 0 to 9 (R155), with the name
  /// of its file (R564).
  destroy: NamedTable,
  /// The stage pictures of each crop, by `CropKind::ALL` index, with one
  /// slot per stage from 0 to the crop's `max_age` (R468), each with the
  /// name of its file (R564).
  crops: Vec<NamedTable>,
  /// The interface pictures the stack gives, by `UiSprite` index (R195).
  ui: Vec<Option<PackImage>>,
  /// The pictures of the status effects that the stack gives (R597).
  effects: HashMap<StatusEffect, PackImage>,
  /// The skin picture of each roster mob, by `MobKind` index (R436).
  mobs: Vec<Option<PackImage>>,
  /// The texels of each compass picture, from `compass_00` to
  /// `compass_31`, which the needle of an Ender Compass turns through
  /// (R537).
  compass: TexelTable,
  /// The texels of the potion liquid layer and of the tipped arrow
  /// head layer, in the order of `LIQUID_FILES` (R547).
  liquid: TexelTable,
  /// The texels of each picture of a drawn bow, in the order of
  /// `BOW_FILES` (R553).
  bow: TexelTable,
  /// The texels of the pictures of small entities, in the order of
  /// `ENTITY_PARTS` (R556).
  entities: TexelTable,
  /// The picture of a sheep's white wool (R557).
  wool: Option<PackImage>,
  /// The picture of the worn wings (R558).
  wings: Option<PackImage>,
  /// The sheet of the shield (R650).
  shield: Option<PackImage>,
  /// The textures of worn armour, in the layout of a player skin (R556).
  armour: ArmourTextures,
  /// The block pictures that move, from the strips with an animation file
  /// (R556).
  moving: Vec<MovingTile>,
  /// The pictures of the babies and of the cold and warm coats (R571).
  looks: Vec<(MobLook, PackImage)>,
  /// The picture of a lamb's white wool (R571).
  baby_wool: Option<PackImage>,
  /// The pictures of the sky: the sun, the moon of each phase, and the
  /// End sky (R570).
  sky: SkyArt,
  /// The shimmer over enchanted items (R590).
  glint: GlintArt,
  /// The scalings of the interface pictures and the font, from the files
  /// beside the pictures and from the font sheet (R569).
  skin: GuiSkin,
  /// The block file each tile was read from, by tile index (R564). It
  /// tells the tiles of a strip from other tiles with the same texels.
  tile_files: TileFiles,
  /// The block file of each strip of `moving`, in the same order (R564).
  moving_files: Vec<String>,
  /// The texels of the pictures that the icons of dyed and trimmed items
  /// are put together from, by their place in look_tiles.rs (R565, R566).
  look_texels: TexelTable,
  /// The pictures of worn armour that is dyed or trimmed (R565, R566).
  armour_looks: ArmourLooks,
  /// The pictures of banners and of shields with arms (R652).
  arms_looks: ArmsLooks,
  /// The pictures of joined glass (R615).
  glass: GlassTable,
  /// The pictures of the story of the dragon, those that are in the layout
  /// of their sheet (R641).
  fight: Vec<(SkinKey, PackImage)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TexturePack {
  /// Reads the resource pack stack `stack` for the blocks, items,
  /// interface pictures, and mob skins of `content`. Each file comes from
  /// the first pack of the stack that has it (R195, R436).
  ///
  /// # Errors
  ///
  /// The errors of reading the stack, and for a texture that does not
  /// decode or is the wrong size. A bad texture stops the load.
  pub fn load(
    stack: &ResourcePackStack,
    content: &Content,
  ) -> Result<TexturePack, TexturePackError> {
    let (blocks, items) = read_pack_files(stack)?;
    let items = with_look_files(stack, items)?;
    let mut pack = TexturePack::from_files(content, blocks.clone(), items)?;
    // The strips are read after the tiles, and only those that a tile, a
    // destroy stage or a crop shows: a file that nothing uses must not
    // stop the load (R564).
    let (moving_files, moving) =
      read_moving(stack, &blocks, &pack.shown_files())?;
    pack.moving_files = moving_files;
    pack.moving = moving;
    pack.ui = read_ui(stack)?;
    pack.effects = read_effects(stack)?;
    pack.skin = GuiSkin::read(stack, &pack.ui)?;
    pack.mobs = read_mobs(stack)?;
    pack.bake_chest(content, stack)?;
    pack.bake_shulker_boxes(content, stack)?;
    pack.bake_decorated_pot(content, stack)?;
    pack.bake_boards(content, stack)?;
    pack.bake_pots(content);
    pack.bake_icons(content, stack)?;
    pack.bake_entities(stack)?;
    pack.armour = read_armour(stack)?;
    pack.armour_looks = read_armour_looks(stack)?;
    pack.arms_looks = read_arms_looks(stack)?;
    pack.wool = match layer_file(stack, WOOL_SHEET)? {
      Some(bytes) => wool_sheet(&bytes)?,
      None => None,
    };
    pack.wings = match layer_file(stack, WING_PICTURE)? {
      Some(bytes) => Some(decode_image(WING_PICTURE, &bytes)?),
      None => None,
    };
    // A sheet of another layout keeps the built-in shield, as one of the
    // boards does (R564).
    pack.shield = match layer_file(stack, SHIELD_PICTURE)? {
      Some(bytes) => Some(decode_image(SHIELD_PICTURE, &bytes)?),
      None => None,
    }
    .filter(holds_shield);
    pack.dress_villager(stack)?;
    pack.looks = read_looks(stack)?;
    pack.baby_wool = read_baby_wool(stack)?;
    pack.sky = SkyArt::load(stack)?;
    pack.glint = GlintArt::load(stack)?;
    pack.glass = read_glass(stack, content)?;
    pack.fight = read_fight(stack)?;
    Ok(pack)
  }

  /// Cuts the tiles of the signs from their block files and those of the
  /// banners from the banner sheet, in the banner's colour (R556). A pack
  /// without the files keeps what the block has, and so does one whose
  /// picture does not hold the parts of the cut, as a sheet of another
  /// layout or a blank of one texel (R564).
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a picture.
  fn bake_boards(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    let banner = match layer_file(stack, BANNER_SHEET)? {
      Some(bytes) => Some(decode_image(BANNER_SHEET, &bytes)?),
      None => None,
    };
    for (block, def) in content.blocks.defs().iter().enumerate() {
      let (sides, ends) = if let Some((wood, stem, cut)) = sign_cut(def.kind)
      {
        let file = format!("{BLOCK_FOLDER}/{}_{stem}.png", wood.name());
        let Some(bytes) = layer_file(stack, &file)? else {
          continue;
        };
        let picture = decode_image(&file, &bytes)?;
        if !cut.fits(&picture) {
          continue;
        }
        (cut.sides(&picture), cut.ends(&picture))
      } else if let (Some((colour, cut)), Some(sheet)) =
        (banner_cut(def.kind), banner.as_ref())
      {
        if !cut.fits(sheet) {
          continue;
        }
        let dyed = dyed_cloth(sheet, colour);
        (cut.sides(&dyed), cut.ends(&dyed))
      } else {
        continue;
      };
      let first = block * ROLES_PER_BLOCK;
      for role in [ROLE_SIDE, ROLE_FRONT, ROLE_FRONT_LIT] {
        self.tiles[first + role] = Some(sides.clone());
      }
      for role in [ROLE_TOP, ROLE_BOTTOM] {
        self.tiles[first + role] = Some(ends.clone());
      }
    }
    Ok(())
  }

  /// Lays the clothes of a plains villager over the picture of the bare
  /// villager, which the pack keeps apart (R557, APPROX: every villager
  /// wears them, whatever its land or trade).
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a picture.
  fn dress_villager(
    &mut self,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    let slot = &mut self.mobs[mob_index(MobKind::Villager)];
    let (Some(bare), Some(bytes)) =
      (slot.as_ref(), layer_file(stack, VILLAGER_CLOTHES)?)
    else {
      return Ok(());
    };
    let clothes = decode_image(VILLAGER_CLOTHES, &bytes)?;
    let size = |p: &PackImage| (p.width(), p.height());
    if size(bare) == size(&clothes) {
      *slot = Some(laid_over(bare, &clothes));
    }
    Ok(())
  }

  /// The picture of a sheep's white wool, or None when the pack has none
  /// (R557).
  pub fn wool(&self) -> Option<&PackImage> {
    self.wool.as_ref()
  }

  /// The picture of the worn wings, or None when the pack has none (R558).
  pub fn wings(&self) -> Option<&PackImage> {
    self.wings.as_ref()
  }

  /// The sheet of the shield, or None when the pack has none or one of
  /// another layout (R650).
  pub fn shield(&self) -> Option<&PackImage> {
    self.shield.as_ref()
  }

  /// The pictures of the babies and of the cold and warm coats that the
  /// pack gives, in the order of `MobLook::all` (R571).
  pub fn mob_looks(&self) -> &[(MobLook, PackImage)] {
    &self.looks
  }

  /// The picture of a lamb's white wool, or None when the pack has none
  /// (R571).
  pub fn baby_wool(&self) -> Option<&PackImage> {
    self.baby_wool.as_ref()
  }

  /// The pictures of the sky that the pack gives (R570). A part of the
  /// sky without a picture keeps its built-in look.
  pub fn sky(&self) -> &SkyArt {
    &self.sky
  }

  /// The pictures of the story of the dragon that the pack gives: that of
  /// the crystals, of the figures on the island and of her fireballs (R641).
  /// What is missing here is drawn plain.
  pub fn fight_pictures(&self) -> &[(SkinKey, PackImage)] {
    &self.fight
  }

  /// The shimmer over enchanted items: the picture of the first pack that
  /// has it, or the built-in stripes (R590).
  pub fn glint(&self) -> &GlintArt {
    &self.glint
  }

  /// Cuts the pictures of the small entities from their sheets (R556). A
  /// sheet that is narrower than its part is measured for, or does not
  /// hold the part, is of another layout and is not used (R564).
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a picture.
  fn bake_entities(
    &mut self,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    for (place, (sheet, measured, part)) in
      ENTITY_PARTS.into_iter().enumerate()
    {
      let file = format!("{MOB_FOLDER}/{sheet}");
      let Some(bytes) = layer_file(stack, &file)? else {
        continue;
      };
      let picture = decode_image(&file, &bytes)?;
      if picture.width() < measured {
        continue;
      }
      if let Some(part) = part_in(part, &picture, measured) {
        self.entities[place] = Some(tile_of(&picture, part));
      }
    }
    // R671: the arc of a sweep, whose pictures are whole files.
    for step in 0..SWEEP_TILES {
      let file = format!("{SWEEP_PICTURE}{step}.png");
      if let Some(bytes) = layer_file(stack, &file)? {
        let picture = decode_image(&file, &bytes)?;
        let whole = (0, 0, picture.width(), picture.height());
        let place = ENTITY_TILES - SWEEP_TILES + step;
        self.entities[place] = Some(tile_of(&picture, whole));
      }
    }
    Ok(())
  }

  /// The texels of small entity picture `place`, in the order of
  /// `ENTITY_PARTS`, or None when the pack has no sheet of it (R556).
  pub(crate) fn entity_tile(&self, place: usize) -> Option<&[u32]> {
    self.entities[place].as_deref()
  }

  /// The textures of worn armour that the pack gives, by piece and
  /// material, in the layout of a player skin (R556).
  pub fn armour(&self) -> &[((ArmorPiece, ArmorMaterial), PackImage)] {
    &self.armour
  }

  /// The pictures of worn armour that is dyed or trimmed (R565, R566).
  pub fn armour_looks(&self) -> &ArmourLooks {
    &self.armour_looks
  }

  /// The pictures of banners and of shields with arms, our own where the
  /// pack has none (R652).
  pub fn arms_looks(&self) -> &ArmsLooks {
    &self.arms_looks
  }

  /// The texels of the look picture at `place`, as look_tiles.rs orders
  /// them, or None when the pack has no picture for it (R565, R566).
  ///
  /// # Panics
  ///
  /// When `place` is past the last look picture.
  pub(crate) fn look_tile(&self, place: usize) -> Option<&[u32]> {
    self.look_texels[place].as_deref()
  }

  /// The tiles of the joined glass of kind `set`, by the numbers of
  /// `GlassPicture`, or None when the pack brings none (R615).
  ///
  /// # Panics
  ///
  /// When `set` is past the last kind of glass.
  pub(crate) fn glass(&self, set: usize) -> Option<&[Vec<u32>]> {
    self.glass[set].as_deref()
  }

  /// Puts earth in the top of the flower pots, when the pack gives the pot
  /// and dirt (R556).
  fn bake_pots(&mut self, content: &Content) {
    let side_of = |kind: BlockKind| {
      content.blocks.id(kind).index() * ROLES_PER_BLOCK + ROLE_SIDE
    };
    let pot = self.tiles[side_of(BlockKind::FlowerPot)].clone();
    let earth = self.tiles[side_of(BlockKind::Dirt)].clone();
    let (Some(pot), Some(earth)) = (pot, earth) else {
      return;
    };
    let top = pot_top(&pot, &earth);
    for (block, def) in content.blocks.defs().iter().enumerate() {
      if def.model == BlockModel::FlowerPot {
        self.tiles[block * ROLES_PER_BLOCK + ROLE_TOP] = Some(top.clone());
      }
    }
  }

  /// Cuts the icons of the items that the pack has only as a sheet, the
  /// heads and the shield (R556).
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a picture.
  fn bake_icons(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    for def in content.items.all() {
      let id = content.items.id(def.kind).0 as usize;
      let Some(sheet) = icon_sheet(def.kind) else {
        continue;
      };
      if self.sprites[id].is_some() {
        continue;
      }
      let file = format!("{MOB_FOLDER}/{sheet}");
      if let Some(bytes) = layer_file(stack, &file)? {
        let picture = decode_image(&file, &bytes)?;
        self.sprites[id] = icon_of(def.kind, &picture);
      }
    }
    Ok(())
  }

  /// Cuts the decorated pot's side and top tiles from its entity pictures,
  /// `decorated_pot_side` for the sides and `decorated_pot_base` for the top
  /// and bottom (R253, APPROX). The whole picture is sampled to one tile, as
  /// the pot's UV layout is not read. A pack without these files keeps the
  /// built-in look, and a block file of the pack takes precedence.
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and `Png` or `Shape` for a picture the loader
  /// cannot read.
  fn bake_decorated_pot(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    let block = content.blocks.id(BlockKind::DecoratedPot).index();
    let faces = [
      (ROLE_SIDE, "decorated_pot_side"),
      (ROLE_TOP, "decorated_pot_base"),
      (ROLE_BOTTOM, "decorated_pot_base"),
    ];
    for (role, name) in faces {
      let file = format!("{POT_FOLDER}/{name}.png");
      let Some(bytes) = layer_file(stack, &file)? else {
        continue;
      };
      let index = block * ROLES_PER_BLOCK + role;
      if self.tiles[index].is_none() {
        self.tiles[index] = Some(decode_tile(&file, &bytes)?);
      }
    }
    Ok(())
  }

  /// Cuts the tiles of each shulker box from its sheet, which shows a lid,
  /// a base and so the way the box opens (R681). They take the place of the
  /// one picture for all six faces that the block file gives. A pack
  /// without the sheet, or with one of another layout, keeps that picture.
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a sheet.
  fn bake_shulker_boxes(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    for (block, def) in content.blocks.defs().iter().enumerate() {
      let name = match def.kind {
        BlockKind::ShulkerBox => "shulker".to_string(),
        BlockKind::DyedShulkerBox(dye) => format!("shulker_{}", dye.name()),
        _ => continue,
      };
      let file = format!("{BOX_FOLDER}/{name}.png");
      let Some(bytes) = layer_file(stack, &file)? else {
        continue;
      };
      let Some(tiles) = box_tiles(&decode_image(&file, &bytes)?) else {
        continue;
      };
      let [side, top, bottom] = tiles;
      let first = block * ROLES_PER_BLOCK;
      // An icon shows the front of a block to the north, and that is a
      // side of a box that stands (`block_face_tiles`).
      for role in [ROLE_SIDE, ROLE_FRONT, ROLE_FRONT_LIT] {
        self.tiles[first + role] = Some(side.clone());
      }
      for role in [ROLE_TOP, ROLE_FRONT_VERTICAL] {
        self.tiles[first + role] = Some(top.clone());
      }
      self.tiles[first + ROLE_BOTTOM] = Some(bottom);
    }
    Ok(())
  }

  /// Cuts the tiles of each chest kind from its chest sheet (R198, R242).
  ///
  /// # Errors
  ///
  /// The errors of `bake_chest_sheet` for any sheet.
  fn bake_chest(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
  ) -> Result<(), TexturePackError> {
    for (kind, name) in CHEST_SHEETS {
      self.bake_chest_sheet(content, stack, kind, name)?;
    }
    Ok(())
  }

  /// Cuts the tiles of `kind` from its sheet `name` in the chest folder,
  /// unless the pack gives a block file of its own (R198, R242).
  ///
  /// # Errors
  ///
  /// `Io` when the read fails, and `Shape` when the sheet is not a square
  /// whose side is a multiple of 64.
  fn bake_chest_sheet(
    &mut self,
    content: &Content,
    stack: &ResourcePackStack,
    kind: BlockKind,
    name: &str,
  ) -> Result<(), TexturePackError> {
    let file = format!("{CHEST_FOLDER}/{name}");
    let Some(bytes) = layer_file(stack, &file)? else {
      return Ok(());
    };
    let sheet = decode_image(&file, &bytes)?;
    let side = sheet.width();
    if sheet.height() != side || !side.is_multiple_of(CHEST_SHEET_SIDE) {
      return Err(TexturePackError::Shape {
        file,
        width: sheet.width(),
        height: sheet.height(),
      });
    }
    let scale = side / CHEST_SHEET_SIDE;
    let block = content.blocks.id(kind).index();
    for (role, (x0, y0, w, h)) in CHEST_REGIONS {
      let index = block * ROLES_PER_BLOCK + role;
      if self.tiles[index].is_some() {
        continue;
      }
      let (x0, y0) = (x0 * scale, y0 * scale);
      let (w, h) = (w * scale, h * scale);
      let mut texels = Vec::with_capacity((TILE_SIDE * TILE_SIDE) as usize);
      for ty in 0..TILE_SIDE {
        for tx in 0..TILE_SIDE {
          texels.push(
            sheet.texel(x0 + tx * w / TILE_SIDE, y0 + ty * h / TILE_SIDE),
          );
        }
      }
      self.tiles[index] = Some(texels);
    }
    Ok(())
  }

  /// The pack of the block `blocks` and item `items` files, which are
  /// `(file name, PNG bytes)` pairs with distinct names.
  ///
  /// # Errors
  ///
  /// `Png`, `Colour`, or `Shape` for a texture the loader cannot read.
  pub(crate) fn from_files(
    content: &Content,
    blocks: PackFiles,
    items: PackFiles,
  ) -> Result<TexturePack, TexturePackError> {
    let destroy = destroy_stages(&blocks)?;
    let (crops, crop_names) = crop_stages(&blocks)?;
    let (mut tiles, tile_files, unmatched) = block_tiles(content, blocks)?;
    colour_grey_tiles(content, &mut tiles);
    let unmatched = unmatched
      .into_iter()
      .filter(|name| destroy_stage_index(name).is_none())
      .filter(|name| !crop_names.contains(name))
      .collect();
    let (compass, compass_names) = compass_frames(&items)?;
    let liquid = named_tiles(&items, &LIQUID_FILES)?;
    let bow = named_tiles(&items, &BOW_FILES)?;
    let mut entities: TexelTable = vec![None; ENTITY_PARTS.len()];
    entities.extend(named_tiles(&items, &TORN_WINGS)?);
    entities.resize(ENTITY_TILES, None);
    let stitches = named_tiles(&items, &STITCH_FILES)?;
    let trims = named_tiles(&items, &TRIM_FILES)?;
    let (mut sprites, item_unmatched) = item_sprites(content, items)?;
    let torn = entities[ENTITY_PARTS.len()].as_deref();
    let look_texels =
      bake_looks(content, &mut sprites, torn, stitches, trims);
    let item_unmatched = item_unmatched
      .into_iter()
      .filter(|name| !compass_names.contains(name))
      .filter(|name| !LIQUID_FILES.contains(&name.as_str()))
      .filter(|name| !BOW_FILES.contains(&name.as_str()))
      .filter(|name| !TORN_WINGS.contains(&name.as_str()))
      .filter(|name| !STITCH_FILES.contains(&name.as_str()))
      .filter(|name| !TRIM_FILES.contains(&name.as_str()))
      .collect();
    Ok(TexturePack {
      tiles,
      unmatched,
      sprites,
      item_unmatched,
      compass,
      liquid,
      bow,
      entities,
      wool: None,
      wings: None,
      shield: None,
      armour: Vec::new(),
      moving: Vec::new(),
      look_texels,
      armour_looks: ArmourLooks::default(),
      arms_looks: ArmsLooks::default(),
      glass: vec![None; GLASS_SETS],
      fight: Vec::new(),
      destroy,
      crops,
      ui: vec![None; UiSprite::ALL.len()],
      effects: HashMap::new(),
      mobs: vec![None; MobKind::ALL.len()],
      looks: Vec::new(),
      baby_wool: None,
      sky: SkyArt::default(),
      glint: GlintArt::default(),
      skin: GuiSkin::none(),
      tile_files,
      moving_files: Vec::new(),
    })
  }

  /// The interface picture `sprite`, at its own size, or None when the
  /// stack has no file for it (R195).
  pub fn ui(&self, sprite: UiSprite) -> Option<&PackImage> {
    self.ui.get(sprite.index()).and_then(Option::as_ref)
  }

  /// The interface pictures by `UiSprite` index, for the atlas.
  pub(crate) fn ui_images(&self) -> &[Option<PackImage>] {
    &self.ui
  }

  /// The pictures of the status effects, for the atlas (R597).
  pub(crate) fn effect_images(&self) -> &HashMap<StatusEffect, PackImage> {
    &self.effects
  }

  /// The scalings of the interface pictures and the font (R569). A pack
  /// made of files without a stack has neither.
  pub(crate) fn gui_skin(&self) -> &GuiSkin {
    &self.skin
  }

  /// The skin picture of `kind`, at its own size, or None when the pack
  /// has no picture for it (R436).
  pub fn mob_skin(&self, kind: MobKind) -> Option<&PackImage> {
    self.mobs[mob_index(kind)].as_ref()
  }

  /// The number of roster mobs the pack gives a skin picture (R436).
  pub fn mob_skins_applied(&self) -> usize {
    self.mobs.iter().flatten().count()
  }

  /// The number of interface pictures the stack gives.
  pub fn ui_applied(&self) -> usize {
    self.ui.iter().flatten().count()
  }

  /// The texels of destroy stage `stage`, or None when the pack has
  /// no file for it (R155).
  pub(crate) fn destroy_stage(&self, stage: usize) -> Option<&[u32]> {
    let (texels, _) = self.destroy.get(stage)?.as_ref()?;
    Some(texels.as_slice())
  }

  /// The number of destroy stages the pack gives.
  pub fn destroy_applied(&self) -> usize {
    self.destroy.iter().flatten().count()
  }

  /// The texels of the picture of `kind` at `stage`, as 0xAARRGGBB,
  /// or None when the pack has no picture for that stage (R468).
  ///
  /// # Panics
  ///
  /// When `stage` is past the last stage of `kind`.
  pub(crate) fn crop_stage(
    &self,
    kind: CropKind,
    stage: u8,
  ) -> Option<&[u32]> {
    let (texels, _) = self.crop_picture(kind, stage)?;
    Some(texels.as_slice())
  }

  /// The picture of `kind` at `stage` with the name of its block file, or
  /// None when the pack has no picture for that stage (R468, R564).
  ///
  /// # Panics
  ///
  /// When `stage` is past the last stage of `kind`.
  fn crop_picture(&self, kind: CropKind, stage: u8) -> Option<&NamedTile> {
    let index = CropKind::ALL
      .iter()
      .position(|other| *other == kind)
      .expect("every crop is in CropKind::ALL");
    let table = &self.crops[index];
    let stage = usize::from(stage);
    assert!(stage < table.len(), "{kind:?} has no stage {stage}");
    table[stage].as_ref()
  }

  /// The block pictures that move (R556).
  pub(crate) fn moving(&self) -> &[MovingTile] {
    &self.moving
  }

  /// The place in `moving` of the strip that tile `index` shows, or None
  /// for a tile that stays as it is (R564).
  ///
  /// A tile moves when it was read from the file of the strip and still
  /// shows its first frame. A tile of another file does not, even with
  /// the same texels, and neither does one that was coloured or cut from
  /// a sheet after it was read.
  pub(crate) fn moving_of(&self, index: usize) -> Option<usize> {
    let file = self.tile_files.get(index)?.as_ref()?;
    let texels = self.tiles.get(index)?.as_ref()?;
    let at = self.strip_of(file)?;
    (self.moving[at].first() == texels.as_slice()).then_some(at)
  }

  /// The place in `moving` of the strip that destroy stage `stage` shows,
  /// or None for a stage that stays as it is (R564).
  pub(crate) fn moving_destroy(&self, stage: usize) -> Option<usize> {
    let (_, file) = self.destroy.get(stage)?.as_ref()?;
    self.strip_of(file)
  }

  /// The place in `moving` of the strip that `kind` shows at `stage`, or
  /// None for a picture that stays as it is (R564).
  ///
  /// # Panics
  ///
  /// When `stage` is past the last stage of `kind`.
  pub(crate) fn moving_crop(
    &self,
    kind: CropKind,
    stage: u8,
  ) -> Option<usize> {
    let (_, file) = self.crop_picture(kind, stage)?;
    self.strip_of(file)
  }

  /// The place in `moving` of the strip of the block file `file`, or None
  /// for a file that does not move (R564).
  fn strip_of(&self, file: &str) -> Option<usize> {
    self.moving_files.iter().position(|name| name == file)
  }

  /// The names of the block files that a tile, a destroy stage, or a crop
  /// stage shows (R564).
  fn shown_files(&self) -> BTreeSet<&str> {
    let stages = self.destroy.iter().chain(self.crops.iter().flatten());
    let stages = stages.flatten().map(|(_, file)| file.as_str());
    let tiles = self.tile_files.iter().flatten().map(String::as_str);
    tiles.chain(stages).collect()
  }

  /// The texels that replace tile `index`, as 0xAARRGGBB, or None
  /// when the pack has no texture for that tile.
  pub fn tile(&self, index: usize) -> Option<&[u32]> {
    self.tiles.get(index).and_then(Option::as_deref)
  }

  /// The texels of compass picture `frame`, from 0 to
  /// `COMPASS_FILES - 1`, as 0xAARRGGBB, or None when the pack has no
  /// file for it (R537).
  ///
  /// # Panics
  ///
  /// When `frame` is not one of the compass pictures.
  pub(crate) fn compass_frame(&self, frame: usize) -> Option<&[u32]> {
    assert!(frame < COMPASS_FILES, "{frame} is not a compass picture");
    self.compass[frame].as_deref()
  }

  /// The texels of picture `pull` of a drawn bow, 0 the first pull and
  /// 2 the full draw, as 0xAARRGGBB, or None when the pack has no file for
  /// it (R553).
  ///
  /// # Panics
  ///
  /// When `pull` is above 2.
  pub(crate) fn bow_pull(&self, pull: usize) -> Option<&[u32]> {
    assert!(pull < BOW_FILES.len(), "{pull} is not a bow picture");
    self.bow[pull].as_deref()
  }

  /// The texels of coloured layer `layer` (0 the potion liquid, 1 the
  /// tipped arrow head, as `LIQUID_FILES` orders them), as 0xAARRGGBB, or
  /// None when the pack has no file for it (R547).
  ///
  /// # Panics
  ///
  /// When `layer` is not 0 or 1.
  pub(crate) fn liquid_layer(&self, layer: usize) -> Option<&[u32]> {
    assert!(layer < LIQUID_FILES.len(), "{layer} is not a coloured layer");
    self.liquid[layer].as_deref()
  }

  /// The texels of the sprite of `item`, as 0xAARRGGBB, or None when
  /// the pack has no texture for that item.
  pub(crate) fn sprite(&self, item: ItemId) -> Option<&[u32]> {
    self.sprites.get(item.0 as usize).and_then(Option::as_deref)
  }

  /// The number of tiles the pack replaces, the crop pictures included
  /// (R468).
  pub fn applied(&self) -> usize {
    let blocks = self.tiles.iter().filter(|tile| tile.is_some()).count();
    let crops: usize = self
      .crops
      .iter()
      .map(|table| table.iter().flatten().count())
      .sum();
    blocks + crops
  }

  /// The number of items the pack gives a sprite.
  pub fn sprites_applied(&self) -> usize {
    self
      .sprites
      .iter()
      .filter(|sprite| sprite.is_some())
      .count()
  }

  /// The block file names that name no block, sorted.
  pub fn unmatched(&self) -> &[String] {
    &self.unmatched
  }

  /// The item file names that name no item, sorted.
  pub fn item_unmatched(&self) -> &[String] {
    &self.item_unmatched
  }
}

/// The armour textures of the stack, for every piece and material that has a
/// sheet (R556). The leather sheet is light, and is multiplied by the brown
/// of undyed leather, under its stitches (elytra spec, "Leather armor
/// dyeing", Worn model; R565).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn read_armour(
  stack: &ResourcePackStack,
) -> Result<ArmourTextures, TexturePackError> {
  let mut armour = Vec::new();
  for piece in ArmorPiece::ALL {
    for material in ArmorMaterial::ALL {
      let name = armour_file(piece, material);
      let file = format!("{ARMOUR_FOLDER}/{name}");
      let Some(mut sheet) = stack_image(stack, &file)? else {
        continue;
      };
      if material == ArmorMaterial::Leather {
        let (w, h) = (sheet.width(), sheet.height());
        let brown = tinted_texels(sheet.texels(), LEATHER_RGB);
        let stitches = stitches_of(stack, &file, &sheet)?;
        sheet = PackImage::new(w, h, brown);
        if let Some(over) = stitches {
          sheet = laid_over(&sheet, &over);
        }
      }
      if let Some(picture) = armour_of(piece, &sheet) {
        armour.push(((piece, material), picture));
      }
    }
  }
  Ok(armour)
}

/// The picture of a sheep's white wool from the PNG `bytes` of
/// `WOOL_SHEET` (R557), or None for a sheet that does not hold the nets of
/// the wool (`holds_wool`), such as a blank of one texel: the models would
/// read outside it, or at the wrong places of it. The wool is then drawn
/// plain, as in a pack without the sheet (R564, APPROX: as a creature
/// picture and a banner sheet of another layout, which are not used).
///
/// # Errors
///
/// The decode errors of the picture.
fn wool_sheet(bytes: &[u8]) -> Result<Option<PackImage>, TexturePackError> {
  let sheet = decode_image(WOOL_SHEET, bytes)?;
  Ok(holds_wool(sheet.width(), sheet.height()).then_some(sheet))
}

/// The picture `file` from the first pack of the stack that has it, or None
/// when none has it (R565).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn stack_image(
  stack: &ResourcePackStack,
  file: &str,
) -> Result<Option<PackImage>, TexturePackError> {
  match layer_file(stack, file)? {
    Some(bytes) => Ok(Some(decode_image(file, &bytes)?)),
    None => Ok(None),
  }
}

/// The stitches that lie over the leather `sheet` of `file`, or None when
/// the pack that gives the leather has none of its size (R565). Those of
/// another pack are drawn for its own leather, so they are not used.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn stitches_of(
  stack: &ResourcePackStack,
  file: &str,
  sheet: &PackImage,
) -> Result<Option<PackImage>, TexturePackError> {
  let over = file.replace(PNG_SUFFIX, OVERLAY_SUFFIX);
  if first_layer(stack, &over) != first_layer(stack, file) {
    return Ok(None);
  }
  let size = |p: &PackImage| (p.width(), p.height());
  let stitches = stack_image(stack, &over)?;
  Ok(stitches.filter(|over| size(over) == size(sheet)))
}

/// The pictures of banners and of shields with arms in the stack: the sheet
/// of each, the field, and the 42 patterns, under the names that both have
/// in their folders (`BannerPattern::file`, R652).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn read_arms_looks(
  stack: &ResourcePackStack,
) -> Result<ArmsLooks, TexturePackError> {
  let read = |folder: &str| {
    let patterns = BannerPattern::ALL.map(BannerPattern::file);
    std::iter::once(FIELD_FILE)
      .chain(patterns)
      .map(|stem| {
        stack_image(stack, &format!("{MOB_FOLDER}/{folder}/{stem}.png"))
      })
      .collect::<Result<Vec<Option<PackImage>>, TexturePackError>>()
  };
  let (cloths, plates) = (read("banner")?, read("shield")?);
  let sheet = stack_image(stack, BANNER_SHEET)?;
  let plate = stack_image(stack, ARMS_PLATE)?;
  Ok(ArmsLooks::of(sheet, plate, |on_plate, pattern| {
    let at = pattern.map_or(0, |p| 1 + usize::from(p.code()));
    let pictures = if on_plate { &plates } else { &cloths };
    pictures[at].clone()
  }))
}

/// The pictures of dyed and trimmed armour in the stack: the light leather
/// with its stitches, and the trim of every pattern on every piece in the
/// shades of a ramp (R565, R566). A picture the stack lacks, or one that is
/// in no armour layout, is left out.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn read_armour_looks(
  stack: &ResourcePackStack,
) -> Result<ArmourLooks, TexturePackError> {
  let mut looks = ArmourLooks::default();
  for piece in ArmorPiece::ALL {
    let name = armour_file(piece, ArmorMaterial::Leather);
    let file = format!("{ARMOUR_FOLDER}/{name}");
    if let Some(sheet) = stack_image(stack, &file)? {
      if let Some(leather) = armour_of(piece, &sheet) {
        looks.set(SkinKey::Leather(piece), leather);
      }
      let over = stitches_of(stack, &file, &sheet)?;
      if let Some(sewn) = over.and_then(|over| armour_of(piece, &over)) {
        looks.set(SkinKey::Stitches(piece), sewn);
      }
    }
    for pattern in TrimPattern::ALL {
      let Some(sheet) = stack_image(stack, &trim_file(piece, pattern))?
      else {
        continue;
      };
      let (w, h) = (sheet.width(), sheet.height());
      let shades = PackImage::new(w, h, trim_shades(sheet.texels()));
      if let Some(trim) = armour_of(piece, &shades) {
        looks.set(SkinKey::Trim(piece, pattern), trim);
      }
    }
  }
  Ok(looks)
}

/// The item files `items` with those that the icons of dyed and trimmed
/// items need (R565, R566). The trims of the icons are added, which a pack
/// keeps in a folder of their own. The stitches of a leather icon stay only
/// when they come from the pack that gives the icon: a lower pack may draw
/// a whole coat there, which would hide the leather of the higher one.
///
/// # Errors
///
/// `Io` when a read fails.
fn with_look_files(
  stack: &ResourcePackStack,
  items: PackFiles,
) -> Result<PackFiles, TexturePackError> {
  let layer = |name: &str| {
    first_layer(stack, &format!("{ITEM_FOLDER}/{name}"))
  };
  let belongs = |name: &str| {
    let icon = name.replace(OVERLAY_SUFFIX, PNG_SUFFIX);
    !STITCH_FILES.contains(&name) || layer(name) == layer(&icon)
  };
  let mut files: PackFiles =
    items.into_iter().filter(|(name, _)| belongs(name)).collect();
  for name in TRIM_FILES {
    let file = format!("{TRIM_ICON_FOLDER}/{name}");
    if let Some(bytes) = layer_file(stack, &file)? {
      files.push((name.to_string(), bytes));
    }
  }
  Ok(files)
}

/// The banner sheet `sheet` with its cloth in `colour`: each channel of the
/// white cloth is multiplied by the dye's (R556). The pole, right of the
/// cloth, keeps its colour.
fn dyed_cloth(sheet: &PackImage, colour: DyeColor) -> PackImage {
  let dye = Rgb::from_hex(dye(colour));
  let (width, height) = (sheet.width(), sheet.height());
  // The cloth takes the left 42 of the 64 columns of the sheet.
  let cloth = width * 42 / 64;
  let texels = (0..width * height)
    .map(|i| {
      let (x, y) = (i % width, i / width);
      let texel = sheet.texel(x, y);
      if x < cloth && texel >> 24 != 0 {
        tint_texel(texel, dye)
      } else {
        texel
      }
    })
    .collect();
  PackImage::new(width, height, texels)
}

/// The moving pictures among the block files `blocks`, with the name of
/// the file of each: every strip that has an animation file,
/// `<name>.png.mcmeta`, beside it (R556) and that is among the files
/// `shown`, which a block, a destroy stage, or a crop shows. Any other
/// file is counted, not used (R149), so neither its strip nor its
/// animation file is read, and neither can stop the load (R564).
///
/// # Errors
///
/// `Io` when a read fails, `Meta` for an animation file that does not
/// read, and the decode errors of a strip.
fn read_moving(
  stack: &ResourcePackStack,
  blocks: &PackFiles,
  shown: &BTreeSet<&str>,
) -> Result<(Vec<String>, Vec<MovingTile>), TexturePackError> {
  let mut files = Vec::new();
  let mut moving = Vec::new();
  for (name, bytes) in blocks {
    if !shown.contains(name.as_str()) {
      continue;
    }
    let file = format!("{BLOCK_FOLDER}/{name}{META_SUFFIX}");
    let Some(meta) = layer_file(stack, &file)? else {
      continue;
    };
    let frames = if name == WATER_FLOW || name == LAVA_FLOW {
      flow_frames(name, bytes)?
    } else {
      decode_frames(name, bytes)?
    };
    let tile = MovingTile::from_meta(frames, &meta)
      .map_err(|reason| TexturePackError::Meta { file, reason })?;
    if let Some(tile) = tile {
      files.push(name.clone());
      moving.push(tile);
    }
  }
  Ok((files, moving))
}

/// The first tile of the block file `file` with its name, as `block_tiles`
/// keeps a tile (R564).
///
/// # Errors
///
/// As `decode_tile`.
fn named_tile(
  file: &str,
  bytes: &[u8],
) -> Result<NamedTile, TexturePackError> {
  Ok((decode_tile(file, bytes)?, file.to_string()))
}

/// The tiles of a flow strip. A flow frame is two tiles wide and high, so
/// that it can be turned to any direction, and its top-left quarter is the
/// tile of a side face (R556).
///
/// # Errors
///
/// The decode errors, and `Shape` when the strip is not of square frames.
fn flow_frames(
  file: &str,
  bytes: &[u8],
) -> Result<Vec<Vec<u32>>, TexturePackError> {
  let strip = decode_strip(file, bytes)?;
  let (width, height) = (strip.width(), strip.height());
  let half = width / 2;
  if half == 0 || !height.is_multiple_of(width) {
    return Err(TexturePackError::Shape {
      file: file.to_string(),
      width,
      height,
    });
  }
  Ok(
    (0..height / width)
      .map(|frame| tile_of(&strip, (0, frame * width, half, half)))
      .collect(),
  )
}

/// The interface pictures of the stack `stack`, by `UiSprite` index, each
/// the first file of its path that a pack of the stack has (R195).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture the loader
/// cannot read.
fn read_ui(
  stack: &ResourcePackStack,
) -> Result<Vec<Option<PackImage>>, TexturePackError> {
  let mut images = Vec::with_capacity(UiSprite::ALL.len());
  for sprite in UiSprite::ALL {
    let path = sprite.path();
    let image = match layer_file(stack, path)? {
      Some(bytes) => Some(decode_image(path, &bytes)?),
      None => None,
    };
    images.push(image);
  }
  Ok(images)
}

/// The pictures of the status effects in the stack `stack`, each from the
/// first pack that has its file (R597).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture the loader
/// cannot read.
fn read_effects(
  stack: &ResourcePackStack,
) -> Result<HashMap<StatusEffect, PackImage>, TexturePackError> {
  let mut images = HashMap::new();
  for effect in StatusEffect::ALL {
    let file = effect_file(effect);
    if let Some(bytes) = layer_file(stack, &file)? {
      images.insert(effect, decode_image(&file, &bytes)?);
    }
  }
  Ok(images)
}

/// The file of the picture of `effect`, from the root of a pack: its name
/// in small letters, with a low line for each space.
fn effect_file(effect: StatusEffect) -> String {
  let name = effect.display_name().to_ascii_lowercase().replace(' ', "_");
  format!("{EFFECT_FOLDER}/{name}.png")
}

/// The skin pictures of the roster mobs in the stack `stack`, by `MobKind`
/// index, each the file that `MOB_SKINS` names under `MOB_FOLDER`, from the
/// first pack of the stack that has it (R436).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture the loader
/// cannot read.
fn read_mobs(
  stack: &ResourcePackStack,
) -> Result<Vec<Option<PackImage>>, TexturePackError> {
  let mut images = vec![None; MobKind::ALL.len()];
  for (kind, path) in MOB_SKINS {
    let file = format!("{MOB_FOLDER}/{path}");
    images[mob_index(kind)] = match layer_file(stack, &file)? {
      Some(bytes) => Some(decode_image(&file, &bytes)?),
      None => None,
    };
  }
  Ok(images)
}

/// The position of `kind` in `MobKind::ALL`, which indexes the mob skins.
///
/// # Panics
///
/// When `kind` is missing from `MobKind::ALL`, which holds every kind.
fn mob_index(kind: MobKind) -> usize {
  MobKind::ALL
    .iter()
    .position(|&mob| mob == kind)
    .expect("every mob kind is in MobKind::ALL")
}

/// Colours the grey pictures that a pack leaves to the game to colour, in
/// the colour the game's own picture of the block has: the Lily Pad, the two
/// stems and the Leaf Litter (R556, APPROX: the spec names no colour for
/// them). The grass, the leaves and the water take their biome's colour
/// where they are drawn, and Redstone Wire that of its power.
fn colour_grey_tiles(content: &Content, tiles: &mut TexelTable) {
  let grey = [
    BlockKind::LilyPad,
    BlockKind::PumpkinStem,
    BlockKind::MelonStem,
    BlockKind::LeafLitter,
  ];
  for kind in grey {
    let colour = Rgb::from_hex(look(kind, ROLE_SIDE).0);
    let first = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    for tile in tiles[first..first + ROLES_PER_BLOCK].iter_mut().flatten() {
      colour_grey(tile, colour);
    }
  }
}

/// Colours the grey picture `tile` so that its average is `colour`.
fn colour_grey(tile: &mut [u32], colour: Rgb) {
  let shown = || tile.iter().filter(|texel| **texel >> 24 != 0);
  let count = shown().count() as u32;
  let mean = shown().map(|texel| texel & 0xFF).sum::<u32>() / count.max(1);
  if mean == 0 {
    return;
  }
  let channels = colour.to_u32().to_be_bytes().map(u32::from);
  for texel in tile.iter_mut() {
    let grey = *texel & 0xFF;
    let [_, r, g, b] = channels.map(|c| (c * grey / mean).min(0xFF));
    *texel = (*texel & 0xFF00_0000) | (r << 16) | (g << 8) | b;
  }
}

/// The file stem of the block `name`: its own name, or the stem that
/// `BLOCK_FILE_ALIASES` gives it (R196).
fn block_file_stem(name: &str) -> &str {
  BLOCK_FILE_ALIASES
    .iter()
    .find(|(block, _)| *block == name)
    .map_or(name, |(_, stem)| *stem)
}

/// The tile texels of the block files, by tile index, the name of the
/// file each tile was read from (R564), and the names of the files that
/// name no block.
///
/// # Errors
///
/// The decode errors of any block file that a block uses.
fn block_tiles(
  content: &Content,
  files: PackFiles,
) -> Result<(TexelTable, TileFiles, Vec<String>), TexturePackError> {
  let defs = content.blocks.defs();
  let bytes_of: BTreeMap<String, Vec<u8>> = files.into_iter().collect();
  let mut named: BTreeSet<String> = BTreeSet::new();
  // Each tile is kept with the name of its file until the end, so that a
  // tile copied to another role or block keeps the name too (R564).
  let mut decoded: BTreeMap<String, NamedTile> = BTreeMap::new();
  let mut tiles: NamedTable = vec![None; defs.len() * ROLES_PER_BLOCK];
  for (block, def) in defs.iter().enumerate() {
    let own = block_file_stem(def.name).to_string();
    let base = texture_base(def.kind).map(|kind| {
      let base_name = content.blocks.def(content.blocks.id(kind)).name;
      block_file_stem(base_name).to_string()
    });
    named.insert(format!("{own}.png"));
    for (_, suffix) in FACE_FILES {
      named.insert(format!("{own}_{suffix}.png"));
    }
    let top_alias: Option<String> = TOP_FILE_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
      .map(|(_, stem)| format!("{stem}.png"));
    if let Some(file) = &top_alias {
      named.insert(file.clone());
    }
    let side_alias: Option<String> = SIDE_FILE_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
      .map(|(_, stem)| format!("{stem}.png"));
    if let Some(file) = &side_alias {
      named.insert(file.clone());
    }
    let bottom_alias: Option<String> = BOTTOM_FILE_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
      .map(|(_, stem)| format!("{stem}.png"));
    if let Some(file) = &bottom_alias {
      named.insert(file.clone());
    }
    let names: Vec<&str> = std::iter::once(own.as_str())
      .chain(base.as_deref())
      .collect();
    // A carved pumpkin's plain file is its carved face, so only its front
    // takes that file; its sides come from the pumpkin (R201).
    let plain_is_front =
      matches!(def.kind, BlockKind::CarvedPumpkin | BlockKind::JackOLantern);
    // Wood and stripped wood are bark on all six faces (R205), so their
    // ends take the plain bark file, not a top ring.
    let bark =
      matches!(def.kind, BlockKind::Wood(_) | BlockKind::StrippedWood(_));
    let sides: Vec<&str> = base.as_deref().into_iter().collect();
    for (role, suffix) in FACE_FILES {
      let is_front = role == ROLE_FRONT || role == ROLE_FRONT_LIT;
      let bark_end = bark && (role == ROLE_TOP || role == ROLE_BOTTOM);
      let role_names = if plain_is_front && !is_front {
        &sides
      } else {
        &names
      };
      // The top and side alias files come first, when the pack has them
      // (R227, R229).
      let alias_file = match role {
        ROLE_TOP => top_alias.as_ref(),
        ROLE_SIDE => side_alias.as_ref(),
        ROLE_BOTTOM => bottom_alias.as_ref(),
        _ => None,
      }
      .filter(|file| bytes_of.contains_key(*file));
      let found = if bark_end {
        plain_file(&bytes_of, &names)
      } else if let Some(file) = alias_file {
        Some(file.clone())
      } else {
        texture_file(&bytes_of, role_names, suffix)
      };
      let Some(file) = found else {
        continue;
      };
      if !decoded.contains_key(&file) {
        let texels = named_tile(&file, &bytes_of[&file])?;
        decoded.insert(file.clone(), texels);
      }
      tiles[block * ROLES_PER_BLOCK + role] = Some(decoded[&file].clone());
    }
    // The states that have a picture each: a bed's halves, and the stages
    // of berries and cocoa (R556).
    for (role, stem) in state_files(def.kind) {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      let Some(bytes) = bytes_of.get(&file) else {
        continue;
      };
      if !decoded.contains_key(&file) {
        let texels = named_tile(&file, bytes)?;
        decoded.insert(file.clone(), texels);
      }
      tiles[block * ROLES_PER_BLOCK + role] = Some(decoded[&file].clone());
    }
    // A block of two halves has a file for each, which are its top and
    // bottom tiles; its side is the lower one, where no half is known, as
    // in an icon (R556).
    let side = block * ROLES_PER_BLOCK + ROLE_SIDE;
    let halves = def
      .properties
      .iter()
      .any(|spec| spec.key == PropertyKey::DoubleBlockHalf);
    if halves && tiles[side].is_none() {
      tiles[side] = tiles[block * ROLES_PER_BLOCK + ROLE_BOTTOM].clone();
    }
    // The sides of a fluid show it falling (R556).
    let flow = match def.kind {
      BlockKind::Water => Some(WATER_FLOW),
      BlockKind::Lava => Some(LAVA_FLOW),
      _ => None,
    };
    if let Some(file) = flow {
      named.insert(file.to_string());
      if let Some(bytes) = bytes_of.get(file) {
        let first = flow_frames(file, bytes)?.swap_remove(0);
        tiles[side] = Some((first, file.to_string()));
      }
    }
    // The filled top of an End Portal Frame, shown while its eye is in
    // (R229). The pack's file is read here, not by role, because a plain
    // `<name>.png` must not stand in for it.
    if let Some((_, stem)) =
      FILLED_TOP_ALIASES.iter().find(|(block, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        let filled = block * ROLES_PER_BLOCK + ROLE_TOP_FILLED;
        tiles[filled] = Some(decoded[&file].clone());
      }
    }
    // A barrel's facing side is its lid: its front shows the top file, and
    // its open front shows the open top file (R223).
    if def.kind == BlockKind::Barrel {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let front = block * ROLES_PER_BLOCK + ROLE_FRONT;
      tiles[front] = tiles[top].clone();
      let open_file = "barrel_top_open.png";
      if let Some(bytes) = bytes_of.get(open_file) {
        if !decoded.contains_key(open_file) {
          let texels = named_tile(open_file, bytes)?;
          decoded.insert(open_file.to_string(), texels);
        }
        let front_lit = block * ROLES_PER_BLOCK + ROLE_FRONT_LIT;
        tiles[front_lit] = Some(decoded[open_file].clone());
      }
    }
    // A shulker box's top and front show its own file, as a barrel's front
    // shows its top (R237). The pack gives one picture for each colour. The
    // sheet of the box takes its place where there is one
    // (`bake_shulker_boxes`, R681).
    if matches!(
      def.kind,
      BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_)
    ) {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let front = block * ROLES_PER_BLOCK + ROLE_FRONT;
      tiles[front] = tiles[top].clone();
    }
    // A Bee Nest or Beehive shows its honey front at honey level 5, in the
    // lit front role (APPROX, R232).
    if let Some((_, stem)) = HONEY_FRONT_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        let front_lit = block * ROLES_PER_BLOCK + ROLE_FRONT_LIT;
        tiles[front_lit] = Some(decoded[&file].clone());
      }
    }
    // A Dispenser or Dropper shows its vertical front file on a face it
    // faces up or down (R234).
    if let Some((_, stem)) = VERTICAL_FRONT_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        let vertical = block * ROLES_PER_BLOCK + ROLE_FRONT_VERTICAL;
        tiles[vertical] = Some(decoded[&file].clone());
      }
    }
    // A block whose front is a named picture shows that file on its front
    // (R244). It is set before the front falls back to the side below.
    if let Some((_, stem)) = FRONT_FILE_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        let front = block * ROLES_PER_BLOCK + ROLE_FRONT;
        tiles[front] = Some(decoded[&file].clone());
      }
    }
    // A chiseled bookshelf has no facing, so its four sides show the empty
    // picture, or the occupied one when a slot is filled, and its bottom
    // shows the pack's side picture (APPROX, R239). A pack without the
    // occupied file shows the empty picture there.
    if def.kind == BlockKind::ChiseledBookshelf {
      for (file, role) in [
        ("chiseled_bookshelf_empty.png", ROLE_SIDE),
        ("chiseled_bookshelf_occupied.png", ROLE_FILLED_SIDE),
        ("chiseled_bookshelf_side.png", ROLE_BOTTOM),
      ] {
        named.insert(file.to_string());
        if let Some(bytes) = bytes_of.get(file) {
          if !decoded.contains_key(file) {
            let texels = named_tile(file, bytes)?;
            decoded.insert(file.to_string(), texels);
          }
          tiles[block * ROLES_PER_BLOCK + role] =
            Some(decoded[file].clone());
        }
      }
      let side = block * ROLES_PER_BLOCK + ROLE_SIDE;
      let filled = block * ROLES_PER_BLOCK + ROLE_FILLED_SIDE;
      if tiles[filled].is_none() {
        tiles[filled] = tiles[side].clone();
      }
    }
    // A cake's cut face shows the inside picture after a bite (APPROX,
    // R239). The pack's inside file is `cake_inner.png`.
    if def.kind == BlockKind::Cake {
      let file = "cake_inner.png";
      named.insert(file.to_string());
      if let Some(bytes) = bytes_of.get(file) {
        if !decoded.contains_key(file) {
          let texels = named_tile(file, bytes)?;
          decoded.insert(file.to_string(), texels);
        }
        tiles[block * ROLES_PER_BLOCK + ROLE_INSIDE] =
          Some(decoded[file].clone());
      }
    }
    // A pointed dripstone or sulfur spike has one picture for each of its
    // ten states, `<stem>_<direction>_<thickness>.png` (R250, APPROX). The
    // pictures fill the speleothem roles. Its plain roles (side, top, and
    // bottom) show the default state, tip up, which the item icon and any
    // face without a state use.
    if let Some(stem) = speleothem_stem(def.kind) {
      for direction in 0..2_u8 {
        for thickness in 0..5_u8 {
          let file = format!(
            "{stem}_{}_{}.png",
            PropertyKey::VerticalDirection.value_text(direction),
            PropertyKey::SpeleothemThickness.value_text(thickness),
          );
          named.insert(file.clone());
          let Some(bytes) = bytes_of.get(&file) else {
            continue;
          };
          if !decoded.contains_key(&file) {
            let texels = named_tile(&file, bytes)?;
            decoded.insert(file.clone(), texels);
          }
          let role = ROLE_SPELEOTHEM_FIRST
            + usize::from(direction) * 5
            + usize::from(thickness);
          tiles[block * ROLES_PER_BLOCK + role] =
            Some(decoded[&file].clone());
        }
      }
      let up_tip = block * ROLES_PER_BLOCK + ROLE_SPELEOTHEM_FIRST + 1;
      let default = tiles[up_tip].clone();
      for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        tiles[block * ROLES_PER_BLOCK + role] = default.clone();
      }
    }
    // A dried ghast has one picture for each hydration state and face,
    // `dried_ghast_hydration_<state>_<face>.png`, for the `north` picture
    // (the side, APPROX), `top`, and `bottom` (R253). The pictures fill the
    // hydration roles. Its plain roles show the dry state, 0, which any face
    // without a state uses. Its `_tentacles` pictures are not drawn: the
    // cube has no tentacle overlay (a gap, R253).
    if def.kind == BlockKind::DriedGhast {
      for hydration in 0..4_usize {
        let faces = [
          (ROLE_SIDE, "north"),
          (ROLE_TOP, "top"),
          (ROLE_BOTTOM, "bottom"),
        ];
        for (face, suffix) in faces {
          let file =
            format!("dried_ghast_hydration_{hydration}_{suffix}.png");
          named.insert(file.clone());
          let Some(bytes) = bytes_of.get(&file) else {
            continue;
          };
          if !decoded.contains_key(&file) {
            let texels = named_tile(&file, bytes)?;
            decoded.insert(file.clone(), texels);
          }
          let role = ROLE_HYDRATION_FIRST + hydration * 3 + face;
          tiles[block * ROLES_PER_BLOCK + role] =
            Some(decoded[&file].clone());
        }
      }
      for face in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        let dry = block * ROLES_PER_BLOCK + ROLE_HYDRATION_FIRST + face;
        if let Some(texels) = tiles[dry].clone() {
          tiles[block * ROLES_PER_BLOCK + face] = Some(texels);
        }
      }
    }
    // A block lit as a whole shows its lit file on every face (R233). A
    // lamp with no lit file shows its side tile.
    if let Some((_, stem)) =
      LIT_FILE_ALIASES.iter().find(|(block, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      let lit = block * ROLES_PER_BLOCK + ROLE_LIT;
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        tiles[lit] = Some(decoded[&file].clone());
      } else {
        tiles[lit] = tiles[block * ROLES_PER_BLOCK + ROLE_SIDE].clone();
      }
    }
    // A Turtle Egg at hatch stage 1 or 2 shows its cracked file (R238). A
    // pack without the file shows the side tile, as a lamp without its lit
    // file does.
    if let Some((_, stems)) = CRACKED_FILE_ALIASES
      .iter()
      .find(|(block, _)| *block == def.name)
    {
      for (role, stem) in [ROLE_CRACKED_SLIGHT, ROLE_CRACKED_VERY]
        .into_iter()
        .zip(stems.iter())
      {
        let file = format!("{stem}.png");
        named.insert(file.clone());
        let cracked = block * ROLES_PER_BLOCK + role;
        if let Some(bytes) = bytes_of.get(&file) {
          if !decoded.contains_key(&file) {
            let texels = named_tile(&file, bytes)?;
            decoded.insert(file.clone(), texels);
          }
          tiles[cracked] = Some(decoded[&file].clone());
        } else {
          let side = block * ROLES_PER_BLOCK + ROLE_SIDE;
          tiles[cracked] = tiles[side].clone();
        }
      }
    }
    // A part with its own picture shows that file in its part role (R245).
    // A pack without the file shows the side tile there.
    if let Some((_, stem, role)) = PART_FILE_ALIASES
      .iter()
      .find(|(block, _, _)| *block == def.name)
    {
      let file = format!("{stem}.png");
      named.insert(file.clone());
      let part = block * ROLES_PER_BLOCK + role;
      if let Some(bytes) = bytes_of.get(&file) {
        if !decoded.contains_key(&file) {
          let texels = named_tile(&file, bytes)?;
          decoded.insert(file.clone(), texels);
        }
        tiles[part] = Some(decoded[&file].clone());
      } else {
        tiles[part] = tiles[block * ROLES_PER_BLOCK + ROLE_SIDE].clone();
      }
    }
    // A front with no file of its own is the side it faces (R200).
    let side = block * ROLES_PER_BLOCK + ROLE_SIDE;
    let front = block * ROLES_PER_BLOCK + ROLE_FRONT;
    if tiles[front].is_none() {
      tiles[front] = tiles[side].clone();
    }
    // A lit front with no file of its own is the front it lights (R201).
    let front_lit = block * ROLES_PER_BLOCK + ROLE_FRONT_LIT;
    if tiles[front_lit].is_none() {
      tiles[front_lit] = tiles[front].clone();
    }
    // A six-way front with no vertical file of its own is the front it
    // replaces (R223, R234). Other blocks have no vertical front, so they
    // keep no vertical tile.
    if has_six_way_front(def.kind) {
      let front_vertical = block * ROLES_PER_BLOCK + ROLE_FRONT_VERTICAL;
      if tiles[front_vertical].is_none() {
        tiles[front_vertical] = tiles[front].clone();
      }
    }
    // A log's bottom end is its top ring when the pack has no bottom file,
    // not the bark that the plain file gives (R200).
    let bottom_file = format!("{own}_bottom.png");
    if def.model == BlockModel::Column
      && !bytes_of.contains_key(&bottom_file)
    {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let bottom = block * ROLES_PER_BLOCK + ROLE_BOTTOM;
      tiles[bottom] = tiles[top].clone();
    }
    // An End Portal Frame and a Beehive have no bottom file in the pack, so
    // their bottom is their top (APPROX, R229, R232).
    if matches!(def.kind, BlockKind::EndPortalFrame | BlockKind::Beehive)
      && !bytes_of.contains_key(&bottom_file)
    {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let bottom = block * ROLES_PER_BLOCK + ROLE_BOTTOM;
      tiles[bottom] = tiles[top].clone();
    }
    // The lower edge of a pane is its upper edge (R556).
    if def.model == BlockModel::Pane {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let bottom = block * ROLES_PER_BLOCK + ROLE_BOTTOM;
      tiles[bottom] = tiles[top].clone();
    }
    // A filled top with no file of its own shows the top, for an End Portal
    // Frame (R229), a Composter without composter_ready (R231) and a Sculk
    // Catalyst without a picture of its bloom (R679).
    if matches!(
      def.kind,
      BlockKind::EndPortalFrame
        | BlockKind::Composter
        | BlockKind::SculkCatalyst
    ) {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let filled = block * ROLES_PER_BLOCK + ROLE_TOP_FILLED;
      if tiles[filled].is_none() {
        tiles[filled] = tiles[top].clone();
      }
    }
    // The Quartz Block family takes its top file for both ends (R219). The
    // pack's bottom file is the smooth look, which Smooth Quartz uses.
    if quartz_ends_are_top(def.kind) {
      let top = block * ROLES_PER_BLOCK + ROLE_TOP;
      let bottom = block * ROLES_PER_BLOCK + ROLE_BOTTOM;
      tiles[bottom] = tiles[top].clone();
    }
    // A block with no bottom file shows its side on the bottom (APPROX,
    // R233).
    if bottom_is_side(def.kind) && !bytes_of.contains_key(&bottom_file) {
      let side = block * ROLES_PER_BLOCK + ROLE_SIDE;
      let bottom = block * ROLES_PER_BLOCK + ROLE_BOTTOM;
      tiles[bottom] = tiles[side].clone();
    }
  }
  let unmatched: Vec<String> = bytes_of
    .keys()
    .filter(|name| !named.contains(*name))
    .cloned()
    .collect();
  let (tiles, tile_files) = tiles.into_iter().map(Option::unzip).unzip();
  Ok((tiles, tile_files, unmatched))
}

/// The file stem of the state pictures of a pointed dripstone or sulfur
/// spike (R250), or None for any other block.
fn speleothem_stem(kind: BlockKind) -> Option<&'static str> {
  match kind {
    BlockKind::PointedDripstone => Some("pointed_dripstone"),
    BlockKind::SulfurSpike => Some("sulfur_spike"),
    _ => None,
  }
}

/// Whether a block has no bottom file in the pack, so its bottom is its side
/// tile (APPROX, R233, R234). The Jukebox, Target, Fletching Table,
/// Cartography Table, and Grindstone have none (R233), and so do the
/// Observer (R234), and the Hopper (APPROX, R246),
/// whose bottom is its outside picture. The Daylight Detector has none
/// either (APPROX, R306). The spec gives no bottom texture.
fn bottom_is_side(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Jukebox
      | BlockKind::Target
      | BlockKind::FletchingTable
      | BlockKind::CartographyTable
      | BlockKind::Grindstone
      | BlockKind::Observer
      | BlockKind::Hopper
      | BlockKind::DaylightDetector
  )
}

/// Whether a block of the Quartz Block family (the block, its stairs, its
/// slab, or its wall, and the Chiseled Quartz Block, R221) shows the top
/// file on its bottom as well as its top (R219). The game's Quartz Block
/// has one texture for both ends, and its stairs, slab, and wall take their
/// block's textures the same way. Chiseled Quartz Block follows the same
/// rule (R221).
fn quartz_ends_are_top(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Rock(RockKind::QuartzBlock)
      | BlockKind::Rock(RockKind::ChiseledQuartzBlock)
      | BlockKind::RockStairs(RockKind::QuartzBlock)
      | BlockKind::RockSlab(RockKind::QuartzBlock)
      | BlockKind::RockWall(RockKind::QuartzBlock)
  )
}

/// The block whose texture a slab, stairs, wall, or anvil takes when the
/// pack has no file of its own. Stairs and slabs copy their base block
/// (Spec 4.4.2, L1597 and L1598; wool and concrete, L1702 and L1704); a
/// wall is made of its rock (R187). A Chipped or Damaged Anvil takes the
/// Anvil's side file, as the pack has none of its own (APPROX, R243). A
/// Candle Cake takes the Cake's side and bottom files, as its top is the
/// candle's (APPROX, R260). A waxed copper door or trapdoor takes its
/// unwaxed kind's files, as the pack has no waxed picture (APPROX, R423).
/// The two warded stairs take their warded bricks' files (R528). A wood
/// takes its log's bark, a fence, gate, button or pressure plate what it is
/// made of, a carpet its wool, a pane its glass, a wall torch its standing
/// torch, and a potted plant the empty pot, whose plant is drawn apart
/// (R556).
fn texture_base(kind: BlockKind) -> Option<BlockKind> {
  match kind {
    BlockKind::Wood(w) => Some(BlockKind::Log(w)),
    BlockKind::StrippedWood(w) => Some(BlockKind::StrippedLog(w)),
    BlockKind::Fence(w)
    | BlockKind::FenceGate(w)
    | BlockKind::WoodButton(w)
    | BlockKind::WoodPressurePlate(w) => Some(BlockKind::Planks(w)),
    BlockKind::StoneButton | BlockKind::StonePressurePlate => {
      Some(BlockKind::Rock(RockKind::Stone))
    }
    BlockKind::PolishedBlackstoneButton
    | BlockKind::PolishedBlackstonePressurePlate => {
      Some(BlockKind::Rock(RockKind::PolishedBlackstone))
    }
    BlockKind::LightWeightedPressurePlate => {
      Some(BlockKind::MineralBlock(MineralKind::Gold))
    }
    BlockKind::HeavyWeightedPressurePlate => {
      Some(BlockKind::MineralBlock(MineralKind::Iron))
    }
    BlockKind::Carpet(c) => Some(BlockKind::Wool(c)),
    BlockKind::MossCarpet => Some(BlockKind::MossBlock),
    BlockKind::GlassPane => Some(BlockKind::Glass),
    BlockKind::StainedGlassPane(c) => Some(BlockKind::StainedGlass(c)),
    BlockKind::BambooMosaicStairs | BlockKind::BambooMosaicSlab => {
      Some(BlockKind::BambooMosaic)
    }
    BlockKind::WallTorch => Some(BlockKind::Torch),
    BlockKind::SoulWallTorch => Some(BlockKind::SoulTorch),
    BlockKind::CopperWallTorch => Some(BlockKind::CopperTorch),
    BlockKind::RedstoneWallTorch => Some(BlockKind::RedstoneTorch),
    BlockKind::Potted(_) => Some(BlockKind::FlowerPot),
    BlockKind::WardedStoneBrickStairs => Some(BlockKind::WardedStoneBricks),
    BlockKind::WardedDeepslateBrickStairs => {
      Some(BlockKind::WardedDeepslateBricks)
    }
    BlockKind::WaxedCopperDoor(s) => Some(BlockKind::CopperDoor(s)),
    BlockKind::WaxedCopperTrapdoor(s) => Some(BlockKind::CopperTrapdoor(s)),
    BlockKind::RockStairs(r)
    | BlockKind::RockSlab(r)
    | BlockKind::RockWall(r) => Some(BlockKind::Rock(r)),
    BlockKind::CandleCake | BlockKind::DyedCandleCake(_) => {
      Some(BlockKind::Cake)
    }
    BlockKind::ChippedAnvil | BlockKind::DamagedAnvil => {
      Some(BlockKind::Anvil)
    }
    BlockKind::WoodStairs(w) | BlockKind::WoodSlab(w) => {
      Some(BlockKind::Planks(w))
    }
    BlockKind::PetrifiedOakSlab => Some(BlockKind::Planks(WoodType::Oak)),
    BlockKind::CarvedPumpkin | BlockKind::JackOLantern => {
      Some(BlockKind::Pumpkin)
    }
    BlockKind::CutCopperStairs(s) | BlockKind::CutCopperSlab(s) => {
      Some(BlockKind::CutCopper(s))
    }
    BlockKind::WoolSlab(c) | BlockKind::WoolStairs(c) => {
      Some(BlockKind::Wool(c))
    }
    BlockKind::ConcreteSlab(c) | BlockKind::ConcreteStairs(c) => {
      Some(BlockKind::Concrete(c))
    }
    // R376: the pack has no wall-fan file, so a wall fan takes its fan's.
    BlockKind::CoralWallFan(c) => Some(BlockKind::CoralFan(c)),
    BlockKind::DeadCoralWallFan(c) => Some(BlockKind::DeadCoralFan(c)),
    _ => None,
  }
}

/// The plain `<name>.png` of the first of the blocks `names` that has one
/// (R205). None when no name has a plain file.
fn plain_file(
  bytes_of: &BTreeMap<String, Vec<u8>>,
  names: &[&str],
) -> Option<String> {
  names
    .iter()
    .map(|name| format!("{name}.png"))
    .find(|file| bytes_of.contains_key(file))
}

/// The first file of the face `suffix` among the blocks `names`, in order:
/// each block's face file, then its plain file (R187). None when no name
/// has a file for that face.
fn texture_file(
  bytes_of: &BTreeMap<String, Vec<u8>>,
  names: &[&str],
  suffix: &str,
) -> Option<String> {
  names
    .iter()
    .flat_map(|name| [format!("{name}_{suffix}.png"), format!("{name}.png")])
    .find(|file| bytes_of.contains_key(file))
}

/// The stage of a destroy stage file name, such as `destroy_stage_3.png`
/// for 3, or None for any other name (R155).
fn destroy_stage_index(name: &str) -> Option<usize> {
  let digits = name
    .strip_prefix(DESTROY_PREFIX)?
    .strip_suffix(PNG_SUFFIX)?;
  let stage: usize = digits.parse().ok()?;
  (stage < DESTROY_STAGES).then_some(stage)
}

/// The texels of the destroy stage files in `files`, each with the name of
/// its file, by stage (R155, R564).
///
/// # Errors
///
/// `Png`, `Colour`, or `Shape` for a stage file the loader cannot read.
fn destroy_stages(
  files: &PackFiles,
) -> Result<NamedTable, TexturePackError> {
  let mut stages = vec![None; DESTROY_STAGES];
  for (name, bytes) in files {
    if let Some(stage) = destroy_stage_index(name) {
      stages[stage] = Some(named_tile(name, bytes)?);
    }
  }
  Ok(stages)
}

/// The pack file name of stage `stage` of `kind`, such as
/// `wheat_stage3.png` (R468).
fn crop_stage_file(kind: CropKind, stage: usize) -> String {
  format!("{}_stage{stage}.png", kind.name())
}

/// The stage pictures of each crop, by `CropKind::ALL` index, each with
/// the name of its file (R564), and the names of the files they read
/// (R468).
///
/// A crop's files are `<name>_stage<n>.png` for n from 0 up to the first
/// missing number. A crop with `files` pictures and `stages` stages (L1689,
/// L1687) shows picture `s * files / stages` at stage `s`, so the pictures
/// go over the stages in order (APPROX: the spec names no picture files,
/// and the Faithful pack has fewer pictures than stages for Carrots,
/// Potatoes, and Nether Wart). A crop with no picture has no stage.
///
/// # Errors
///
/// `Png`, `Colour`, or `Shape` for a stage file the loader cannot read.
fn crop_stages(
  files: &PackFiles,
) -> Result<(Vec<NamedTable>, BTreeSet<String>), TexturePackError> {
  let bytes_of: BTreeMap<&str, &[u8]> = files
    .iter()
    .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
    .collect();
  let mut tables = Vec::with_capacity(CropKind::ALL.len());
  let mut named = BTreeSet::new();
  for kind in CropKind::ALL {
    let mut pictures: Vec<NamedTile> = Vec::new();
    loop {
      let name = crop_stage_file(kind, pictures.len());
      let Some(bytes) = bytes_of.get(name.as_str()) else {
        break;
      };
      pictures.push(named_tile(&name, bytes)?);
      named.insert(name);
    }
    let stages = usize::from(kind.max_age()) + 1;
    let table: NamedTable = (0..stages)
      .map(|stage| {
        (!pictures.is_empty())
          .then(|| pictures[stage * pictures.len() / stages].clone())
      })
      .collect();
    tables.push(table);
  }
  Ok((tables, named))
}

/// The pack file name of compass picture `frame`, such as
/// `compass_07.png` (R537).
fn compass_file(frame: usize) -> String {
  format!("compass_{frame:02}.png")
}

/// The texels of the compass pictures in `files`, by frame, and the names
/// of the files they read (R537). A frame the pack lacks is None.
///
/// # Errors
///
/// `Png`, `Colour`, or `Shape` for a compass file the loader cannot read.
fn compass_frames(
  files: &PackFiles,
) -> Result<(TexelTable, BTreeSet<String>), TexturePackError> {
  let mut table: TexelTable = vec![None; COMPASS_FILES];
  let mut named = BTreeSet::new();
  for (name, bytes) in files {
    for (frame, slot) in table.iter_mut().enumerate() {
      if *name == compass_file(frame) {
        *slot = Some(decode_tile(name, bytes)?);
        named.insert(name.clone());
      }
    }
  }
  Ok((table, named))
}

/// The texels of the pictures in `files` that `names` lists, in its order.
/// A picture the pack lacks is None (R547).
///
/// # Errors
///
/// `Png`, `Colour`, or `Shape` for a layer file the loader cannot read.
fn named_tiles(
  files: &PackFiles,
  names: &[&str],
) -> Result<TexelTable, TexturePackError> {
  let mut table: TexelTable = vec![None; names.len()];
  for (name, bytes) in files {
    for (layer, slot) in table.iter_mut().enumerate() {
      if name.as_str() == names[layer] {
        *slot = Some(decode_tile(name, bytes)?);
      }
    }
  }
  Ok(table)
}

/// The pack file name of the item `name`: its own name, or the stem that
/// `ITEM_FILE_ALIASES` gives it (R196).
fn item_file(name: &str) -> String {
  let stem = ITEM_FILE_ALIASES
    .iter()
    .find(|(item, _)| *item == name)
    .map_or(name, |(_, file)| *file);
  format!("{stem}.png")
}

/// `texel` in lime, as light as it was, for the Super Ender Pearl (the
/// owner: "a different color... lime maybe?"; R725).
fn lime(texel: u32) -> u32 {
  let [alpha, red, green, blue] = texel.to_be_bytes().map(u32::from);
  if alpha == 0 {
    return texel;
  }
  // The weights of the three for the eye, in parts of 256 (ITU-R BT.709).
  let light = (54 * red + 183 * green + 19 * blue) >> 8;
  let next = LIMES
    .iter()
    .position(|(most, _)| light <= *most)
    .expect("the last step is that of white")
    .max(1);
  let ((from, dark), (to, bright)) = (LIMES[next - 1], LIMES[next]);
  let mix = |lane: usize| {
    (dark[lane] * (to - light) + bright[lane] * (light - from)) / (to - from)
  };
  alpha << 24 | mix(0) << 16 | mix(1) << 8 | mix(2)
}

/// The sprite texels of the item files, by item id, and the names of the
/// files that name no item.
///
/// # Errors
///
/// The decode errors of any item file that names an item.
fn item_sprites(
  content: &Content,
  files: PackFiles,
) -> Result<(TexelTable, Vec<String>), TexturePackError> {
  let bytes_of: BTreeMap<String, Vec<u8>> = files.into_iter().collect();
  let mut named: BTreeSet<String> = BTreeSet::new();
  let mut sprites = vec![None; content.items.len()];
  for def in content.items.all() {
    let file = item_file(def.name);
    named.insert(file.clone());
    if let Some(bytes) = bytes_of.get(&file) {
      let mut texels = decode_tile(&file, bytes)?;
      if def.kind == ItemKind::SuperEnderPearl {
        texels.iter_mut().for_each(|texel| *texel = lime(*texel));
      }
      let id = content.items.id(def.kind);
      sprites[id.0 as usize] = Some(texels);
    }
  }
  let unmatched: Vec<String> = bytes_of
    .keys()
    .filter(|name| !named.contains(*name))
    .cloned()
    .collect();
  Ok((sprites, unmatched))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use super::*;
  use crate::texture_id::TextureId;
  use crate::texture_pack_image::encode_png;
  use haiku_content::{
    BlockKind, CopperStage, CoralKind, DyeColor, ItemKind, SmallFlower,
    WoodType,
  };
  use haiku_core::Direction;

  const RED: u32 = 0xFFFF_0000;
  const GREEN: u32 = 0xFF00_FF00;
  const BLUE: u32 = 0xFF00_00FF;
  const WHITE: u32 = 0xFFFF_FFFF;

  /// The PNG of a 16 by 16 texture with every texel `colour`.
  fn solid(colour: u32) -> Vec<u8> {
    let rgb = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8];
    let data: Vec<u8> = (0..256)
      .flat_map(|_| [rgb[0], rgb[1], rgb[2], 255])
      .collect();
    encode_png(16, 16, png::ColorType::Rgba, &data)
  }

  /// The RGBA bytes of `pixels` pixels of `colour`, opaque.
  fn rgba(colour: u32, pixels: usize) -> Vec<u8> {
    let rgb = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8];
    (0..pixels).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect()
  }

  /// Whether every texel of `tile` is `colour`.
  fn all_texels(tile: Option<&[u32]>, colour: u32) -> bool {
    tile.is_some_and(|texels| texels.iter().all(|&t| t == colour))
  }

  #[test]
  fn a_face_file_wins_over_the_plain_block_file() {
    let content = Content::get();
    let log = content.blocks.id(BlockKind::Log(WoodType::Oak));
    assert_eq!(content.blocks.defs()[log.index()].name, "oak_log");
    let files = vec![
      ("oak_log.png".to_string(), solid(GREEN)),
      ("oak_log_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let top = TextureId::for_face(log, Direction::Up, None);
    let side = TextureId::for_face(log, Direction::North, None);
    let bottom = TextureId::for_face(log, Direction::Down, None);
    assert!(all_texels(pack.tile(top.index()), BLUE));
    assert!(all_texels(pack.tile(side.index()), GREEN));
    // Both ends of a log are rings, so the bottom takes the top file (R200).
    assert!(all_texels(pack.tile(bottom.index()), BLUE));
  }

  #[test]
  fn a_block_without_a_file_keeps_its_built_in_tile() {
    let content = Content::get();
    let stone = content
      .blocks
      .id(BlockKind::Rock(haiku_content::RockKind::Stone));
    let files = vec![("stone.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let stone_tile = TextureId::for_face(stone, Direction::Up, None);
    assert!(all_texels(pack.tile(stone_tile.index()), RED));
    let dirt = content.blocks.id(BlockKind::Dirt);
    let dirt_tile = TextureId::for_face(dirt, Direction::Up, None);
    assert!(pack.tile(dirt_tile.index()).is_none());
    // Stone, its slab, and its stairs take the stone file (R187), and so
    // does Infested Stone, which looks like Stone (R220). The catalog has
    // no stone wall.
    let rock = haiku_content::RockKind::Stone;
    let infested = haiku_content::RockKind::InfestedStone;
    let taking_stone = content
      .blocks
      .defs()
      .iter()
      .filter(|d| {
        d.kind == BlockKind::Rock(rock)
          || d.kind == BlockKind::Rock(infested)
          || texture_base(d.kind) == Some(BlockKind::Rock(rock))
      })
      .count();
    // So do the stone button and the stone pressure plate (R556).
    assert_eq!(taking_stone, 6, "stone and what is made of it");
    // Each takes its five face tiles: its three faces, and the front and lit
    // front, which fall back to the side and the front (R200, R201). The
    // chest's lid and inside tiles come from a chest sheet (R223).
    assert_eq!(pack.applied(), FACE_FILES.len() * taking_stone);
  }

  #[test]
  fn a_slab_and_stairs_take_the_texture_of_their_base_block() {
    let content = Content::get();
    let rock = haiku_content::RockKind::Stone;
    let slab = content.blocks.id(BlockKind::RockSlab(rock));
    let stairs = content.blocks.id(BlockKind::RockStairs(rock));
    let files = vec![("stone.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    for block in [slab, stairs] {
      let tile = TextureId::for_face(block, Direction::Up, None);
      let name = &content.blocks.def(block).name;
      assert!(
        all_texels(pack.tile(tile.index()), RED),
        "{name} has no stone texture"
      );
    }
  }

  #[test]
  fn a_wool_and_concrete_slab_take_their_base_block_texture() {
    // Wool slabs and stairs copy Wool (L1702); concrete slabs copy
    // Concrete (L1704). Each takes its base file, not a plain name.
    let content = Content::get();
    let white = DyeColor::White;
    let slab = content.blocks.id(BlockKind::WoolSlab(white));
    let stairs = content.blocks.id(BlockKind::WoolStairs(white));
    let concrete =
      content.blocks.id(BlockKind::ConcreteSlab(DyeColor::Blue));
    let files = vec![
      ("white_wool.png".to_string(), solid(RED)),
      ("blue_concrete.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    for block in [slab, stairs] {
      let tile = TextureId::for_face(block, Direction::Up, None);
      let name = &content.blocks.def(block).name;
      assert!(
        all_texels(pack.tile(tile.index()), RED),
        "{name} has no white wool texture"
      );
    }
    let tile = TextureId::for_face(concrete, Direction::North, None);
    assert!(
      all_texels(pack.tile(tile.index()), GREEN),
      "the blue concrete slab has no blue concrete texture"
    );
  }

  #[test]
  fn a_slab_keeps_its_own_side_file_over_its_base_block() {
    // The pack has a side texture for the smooth stone slab of its own.
    let content = Content::get();
    let rock = haiku_content::RockKind::SmoothStone;
    let slab = content.blocks.id(BlockKind::RockSlab(rock));
    let files = vec![
      ("smooth_stone.png".to_string(), solid(RED)),
      ("smooth_stone_slab_side.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let side = TextureId::for_face(slab, Direction::North, None);
    let top = TextureId::for_face(slab, Direction::Up, None);
    assert!(all_texels(pack.tile(side.index()), GREEN), "no own side");
    assert!(all_texels(pack.tile(top.index()), RED), "no base top");
  }

  #[test]
  fn every_slab_stairs_and_wall_names_a_base_block() {
    let content = Content::get();
    for def in content.blocks.defs() {
      let partial = matches!(
        def.kind,
        BlockKind::RockStairs(_)
          | BlockKind::RockSlab(_)
          | BlockKind::RockWall(_)
          | BlockKind::WoodStairs(_)
          | BlockKind::WoodSlab(_)
          | BlockKind::PetrifiedOakSlab
          | BlockKind::CutCopperStairs(_)
          | BlockKind::CutCopperSlab(_)
          | BlockKind::WoolSlab(_)
          | BlockKind::WoolStairs(_)
          | BlockKind::ConcreteSlab(_)
          | BlockKind::ConcreteStairs(_)
      );
      if !partial {
        continue;
      }
      let base = texture_base(def.kind);
      assert!(base.is_some(), "{} names no base", def.name);
      let base = base.expect("checked above");
      assert!(
        content.blocks.try_id(base).is_some(),
        "{} has an unregistered base",
        def.name
      );
    }
  }

  #[test]
  fn files_that_name_no_block_are_listed() {
    let content = Content::get();
    let files = vec![
      ("stone.png".to_string(), solid(RED)),
      ("not_a_block.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    assert_eq!(pack.unmatched(), ["not_a_block.png".to_string()]);
  }

  #[test]
  fn a_block_of_gold_takes_the_gold_block_file() {
    let content = Content::get();
    let gold = content
      .blocks
      .defs()
      .iter()
      .find(|d| d.name == "block_of_gold")
      .map(|d| content.blocks.id(d.kind))
      .expect("the block of gold exists");
    let files = vec![("gold_block.png".to_string(), solid(BLUE))];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let top = TextureId::for_face(gold, Direction::Up, None);
    assert!(all_texels(pack.tile(top.index()), BLUE));
    // The file names the block through its alias, so it is not unmatched.
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn an_aliased_lapis_ore_takes_its_alias_file() {
    let content = Content::get();
    let files = vec![
      ("lapis_ore.png".to_string(), solid(BLUE)),
      ("deepslate_lapis_ore.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    for ore in ["lapis_lazuli_ore", "deepslate_lapis_lazuli_ore"] {
      let id = content
        .blocks
        .defs()
        .iter()
        .find(|d| d.name == ore)
        .map(|d| content.blocks.id(d.kind))
        .expect("the lapis ore exists");
      let top = TextureId::for_face(id, Direction::Up, None);
      assert!(
        all_texels(pack.tile(top.index()), BLUE),
        "{ore} has no lapis texture"
      );
    }
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn an_aliased_item_takes_the_sprite_of_its_alias_file() {
    let content = Content::get();
    let items: PackFiles = ITEM_FILE_ALIASES
      .iter()
      .map(|(_, file)| (format!("{file}.png"), solid(BLUE)))
      .collect();
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    for (item, _) in ITEM_FILE_ALIASES {
      // The Super Ender Pearl has a colour of its own (R725).
      let is_lime = item == "super_ender_pearl";
      let colour = if is_lime { lime(BLUE) } else { BLUE };
      let def = content
        .items
        .all()
        .iter()
        .find(|d| d.name == item)
        .expect("the aliased item exists");
      let id = content.items.id(def.kind);
      assert!(all_texels(pack.sprite(id), colour), "{item} has no sprite");
    }
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r725_the_super_pearl_is_lime_and_the_plain_one_is_not() {
    let content = Content::get();
    let teal = 0xFF10_5E52;
    let items = vec![("ender_pearl.png".to_string(), solid(teal))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    let of = |kind: ItemKind| pack.sprite(content.items.id(kind));
    assert!(all_texels(of(ItemKind::EnderPearl), teal));
    assert!(all_texels(of(ItemKind::SuperEnderPearl), lime(teal)));
    // From black to white it is always more green than red than blue, it
    // grows lighter and never darker, and what is clear stays clear.
    let mut before = 0;
    for grey in 0..=255_u32 {
      let texel = lime(0x8000_0000 | grey << 16 | grey << 8 | grey);
      let [alpha, red, green, blue] = texel.to_be_bytes();
      assert_eq!(alpha, 0x80);
      assert!(green > red && red > blue, "{grey}: {texel:x}");
      assert!(u32::from(green) >= before, "{grey}: {texel:x}");
      before = u32::from(green);
    }
    assert_eq!(lime(0), 0);
  }

  #[test]
  fn r255_nether_quartz_takes_the_quartz_picture() {
    let content = Content::get();
    let item = content.items.id(ItemKind::NetherQuartz);
    let items = vec![("quartz.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(item), GREEN));
    assert_eq!(pack.sprites_applied(), 1);
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r256_nether_wart_item_takes_its_own_pack_picture() {
    let content = Content::get();
    let item = content.items.id(ItemKind::NetherWart);
    let items = vec![("nether_wart.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(item), GREEN));
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r331_the_enchanted_book_takes_its_own_pack_picture() {
    let content = Content::get();
    let item = content.items.id(ItemKind::EnchantedBook);
    let items = vec![("enchanted_book.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(item), GREEN));
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r259_the_wither_rose_takes_its_own_pack_picture() {
    // No alias: the block is named wither_rose, so its plain file matches
    // (R259).
    let content = Content::get();
    let rose = content
      .blocks
      .id(BlockKind::Flower(SmallFlower::WitherRose));
    let files = vec![("wither_rose.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let top = TextureId::for_face(rose, Direction::Up, None);
    assert!(all_texels(pack.tile(top.index()), GREEN));
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn r257_disc_fragment_takes_the_disc_5_picture() {
    let content = Content::get();
    let item = content.items.id(ItemKind::DiscFragment);
    let items = vec![("disc_fragment_5.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(item), GREEN));
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r367_the_throwables_take_their_pack_pictures() {
    let content = Content::get();
    let stems = [
      "snowball",
      "egg",
      "fire_charge",
      "wind_charge",
      "experience_bottle",
    ];
    let items: PackFiles = stems
      .iter()
      .map(|stem| (format!("{stem}.png"), solid(GREEN)))
      .collect();
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    let kinds = [
      ItemKind::Snowball,
      ItemKind::Egg,
      ItemKind::FireCharge,
      ItemKind::WindCharge,
      ItemKind::ExperienceBottle,
    ];
    for kind in kinds {
      let item = content.items.id(kind);
      assert!(all_texels(pack.sprite(item), GREEN), "{kind:?} sprite");
    }
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r257_the_plain_items_take_their_own_pack_pictures() {
    let content = Content::get();
    let stems = [
      "breeze_rod",
      "blue_egg",
      "brown_egg",
      "dragon_breath",
      "blaze_rod",
    ];
    let items: PackFiles = stems
      .iter()
      .map(|stem| (format!("{stem}.png"), solid(GREEN)))
      .collect();
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    let kinds = [
      ItemKind::BreezeRod,
      ItemKind::BlueEgg,
      ItemKind::BrownEgg,
      ItemKind::DragonBreath,
      ItemKind::BlazeRod,
    ];
    for kind in kinds {
      let item = content.items.id(kind);
      assert!(all_texels(pack.sprite(item), GREEN), "{kind:?} sprite");
    }
    assert_eq!(pack.sprites_applied(), 5);
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r402_the_potion_items_take_their_own_pack_pictures() {
    let content = Content::get();
    let stems = ["potion", "splash_potion", "lingering_potion"];
    let items: PackFiles = stems
      .iter()
      .map(|stem| (format!("{stem}.png"), solid(GREEN)))
      .collect();
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    let kinds = [
      ItemKind::Potion,
      ItemKind::SplashPotion,
      ItemKind::LingeringPotion,
    ];
    for kind in kinds {
      let item = content.items.id(kind);
      assert!(all_texels(pack.sprite(item), GREEN), "{kind:?} sprite");
    }
    assert_eq!(pack.sprites_applied(), 3);
    assert!(pack.item_unmatched().is_empty());
  }

  #[test]
  fn r553_the_pictures_of_a_drawn_bow_reach_the_atlas() {
    let content = Content::get();
    let items: PackFiles = vec![
      ("bow_pulling_0.png".to_string(), solid(RED)),
      ("bow_pulling_2.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.bow_pull(0), RED));
    assert!(pack.bow_pull(1).is_none());
    assert!(all_texels(pack.bow_pull(2), GREEN));
    assert!(pack.item_unmatched().is_empty(), "the files are used");
    let atlas =
      crate::texture_atlas::TextureAtlas::with_pack(content, &pack);
    assert!(atlas.bow_model(0).is_some() && atlas.bow_model(1).is_none());
  }

  #[test]
  fn r558_the_pictures_of_torn_wings_and_rockets_reach_the_atlas() {
    let content = Content::get();
    let items: PackFiles = vec![
      ("elytra.png".to_string(), solid(RED)),
      ("elytra_broken.png".to_string(), solid(GREEN)),
      ("firework_rocket.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(pack.item_unmatched().is_empty(), "the files are used");
    for duration in 1..=3 {
      let item = content.items.id(ItemKind::FireworkRocket(duration));
      assert!(all_texels(pack.sprite(item), GREEN), "rocket {duration}");
    }
    let atlas =
      crate::texture_atlas::TextureAtlas::with_pack(content, &pack);
    let whole = atlas.item_tile(content.items.id(ItemKind::Elytra));
    assert!(atlas.torn_wings_tile().is_some());
    assert_ne!(atlas.torn_wings_tile(), whole);
  }

  #[test]
  fn r547_the_coloured_layers_and_the_arrow_base_are_read() {
    let content = Content::get();
    let items: PackFiles = vec![
      ("potion_overlay.png".to_string(), solid(RED)),
      ("tipped_arrow_head.png".to_string(), solid(GREEN)),
      ("tipped_arrow_base.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.liquid_layer(0), RED), "the liquid layer");
    assert!(all_texels(pack.liquid_layer(1), GREEN), "the arrow head");
    let arrow = content.items.id(ItemKind::TippedArrow);
    assert!(all_texels(pack.sprite(arrow), BLUE), "the arrow base");
    assert!(
      pack.item_unmatched().is_empty(),
      "the two layers are read, not unmatched"
    );
    let bare = TexturePack::from_files(content, Vec::new(), Vec::new())
      .expect("loads");
    assert!(bare.liquid_layer(0).is_none());
  }

  #[test]
  fn r255_nether_quartz_ore_takes_its_own_pack_file() {
    let content = Content::get();
    let files = vec![("nether_quartz_ore.png".to_string(), solid(BLUE))];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let id = content
      .blocks
      .defs()
      .iter()
      .find(|d| d.name == "nether_quartz_ore")
      .map(|d| content.blocks.id(d.kind))
      .expect("the Nether Quartz Ore exists (L1636)");
    let top = TextureId::for_face(id, Direction::Up, None);
    assert!(all_texels(pack.tile(top.index()), BLUE));
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn an_item_file_becomes_the_items_sprite() {
    let content = Content::get();
    let pickaxe = content.items.id(ItemKind::Tool(
      haiku_content::ToolKind::Pickaxe,
      haiku_content::ToolMaterial::Wood,
    ));
    assert_eq!(content.items.def(pickaxe).name, "wooden_pickaxe");
    let items = vec![
      ("wooden_pickaxe.png".to_string(), solid(BLUE)),
      ("not_an_item.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(pickaxe), BLUE));
    assert_eq!(pack.sprites_applied(), 1);
    assert_eq!(pack.item_unmatched(), ["not_an_item.png".to_string()]);
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn an_undecodable_texture_stops_the_load_and_names_its_file() {
    let content = Content::get();
    let files = vec![("stone.png".to_string(), b"junk".to_vec())];
    match TexturePack::from_files(content, files, Vec::new()) {
      Err(TexturePackError::Png { file, .. }) => {
        assert_eq!(file, "stone.png");
      }
      other => panic!("expected a Png error, got {other:?}"),
    }
  }

  /// A pack folder named `name` in the temp directory, with a textures
  /// folder and one picture of `(path, width, height)` for each entry.
  fn pack_with(name: &str, pictures: &[(&str, u32, u32)]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_pack_stack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    fs::create_dir_all(dir.join("assets/minecraft/textures"))
      .expect("make the textures folder");
    for (relative, width, height) in pictures {
      let file = dir.join(relative);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the picture folder");
      let data = vec![0xFF_u8; (width * height * 4) as usize];
      let png = encode_png(*width, *height, png::ColorType::Rgba, &data);
      fs::write(&file, png).expect("write the picture");
    }
    dir
  }

  #[test]
  fn each_interface_picture_comes_from_the_first_pack_that_has_it() {
    let content = Content::get();
    let first =
      pack_with("ui_first", &[(UiSprite::Crosshair.path(), 15, 15)]);
    let second = pack_with(
      "ui_second",
      &[
        (UiSprite::Crosshair.path(), 3, 3),
        (UiSprite::Hotbar.path(), 182, 22),
      ],
    );
    let stack = ResourcePackStack::new(vec![first.clone(), second.clone()])
      .expect("two packs");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&first).expect("remove the first pack");
    fs::remove_dir_all(&second).expect("remove the second pack");
    let pack = loaded.expect("the stack loads");
    assert_eq!(pack.ui(UiSprite::Crosshair).map(PackImage::width), Some(15));
    assert_eq!(pack.ui(UiSprite::Hotbar).map(PackImage::width), Some(182));
    assert!(pack.ui(UiSprite::HeartFull).is_none());
    assert_eq!(pack.ui_applied(), 2);
  }

  #[test]
  fn r597_an_effect_takes_the_picture_of_its_name() {
    use crate::texture_atlas::TextureAtlas;
    let folder = "assets/minecraft/textures/mob_effect";
    let speed = effect_file(StatusEffect::Speed);
    assert_eq!(speed, format!("{folder}/speed.png"));
    let hero = effect_file(StatusEffect::HeroOfTheVillage);
    assert_eq!(hero, format!("{folder}/hero_of_the_village.png"));
    let haste = effect_file(StatusEffect::Haste);
    assert_eq!(haste, format!("{folder}/haste.png"), "R678");
    let night = effect_file(StatusEffect::NightVision);
    let dir = pack_with("effects", &[(night.as_str(), 36, 36)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack");
    let pack = loaded.expect("the pack loads");
    let sheet = TextureAtlas::with_pack(Content::get(), &pack);
    let picture = sheet.effect(StatusEffect::NightVision);
    assert_eq!(picture.map(PackImage::width), Some(36));
    assert!(sheet.effect(StatusEffect::Speed).is_none(), "no such file");
  }

  /// Paints the `w` by `h` texels at (`x0`, `y0`) of a 64 by 64 RGBA sheet
  /// with `px`.
  fn paint_sheet(
    data: &mut [u8],
    side: u32,
    (x0, y0, w, h): (u32, u32, u32, u32),
    px: [u8; 4],
  ) {
    for y in y0..y0 + h {
      for x in x0..x0 + w {
        let at = ((y * side + x) * 4) as usize;
        data[at..at + 4].copy_from_slice(&px);
      }
    }
  }

  #[test]
  fn a_chest_takes_its_four_tiles_from_the_chest_sheet() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_chest_sheet_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let sheet_dir = dir.join("assets/minecraft/textures/entity/chest");
    fs::create_dir_all(&sheet_dir).expect("make the chest folder");
    let mut data = vec![0_u8; 64 * 64 * 4];
    paint_sheet(&mut data, 64, (14, 0, 14, 14), [0x10, 0x20, 0x30, 0xFF]);
    paint_sheet(&mut data, 64, (0, 33, 14, 10), [0x40, 0x50, 0x60, 0xFF]);
    paint_sheet(&mut data, 64, (14, 33, 14, 10), [0x80, 0x90, 0xA0, 0xFF]);
    paint_sheet(&mut data, 64, (28, 19, 14, 14), [0x70, 0x80, 0x90, 0xFF]);
    let png = encode_png(64, 64, png::ColorType::Rgba, &data);
    fs::write(sheet_dir.join("normal.png"), png).expect("write the sheet");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let chest = content.blocks.id(BlockKind::Chest).index();
    let tile = |role: usize| {
      pack
        .tile(chest * ROLES_PER_BLOCK + role)
        .expect("a chest tile")
        .to_vec()
    };
    assert!(tile(ROLE_TOP).iter().all(|&c| c == 0xFF_10_20_30));
    assert!(tile(ROLE_SIDE).iter().all(|&c| c == 0xFF_40_50_60));
    assert!(tile(ROLE_FRONT).iter().all(|&c| c == 0xFF_80_90_A0));
    assert!(tile(ROLE_BOTTOM).iter().all(|&c| c == 0xFF_70_80_90));
  }

  #[test]
  fn r242_each_chest_kind_takes_its_own_sheet() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_chest_kinds_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let sheet_dir = dir.join("assets/minecraft/textures/entity/chest");
    fs::create_dir_all(&sheet_dir).expect("make the chest folder");
    let sheets = [
      ("normal.png", [0x10, 0x20, 0x30, 0xFF]),
      ("trapped.png", [0x40, 0x50, 0x60, 0xFF]),
      ("copper_oxidized.png", [0x70, 0x80, 0x90, 0xFF]),
    ];
    for (name, colour) in sheets {
      let mut data = vec![0_u8; 64 * 64 * 4];
      paint_sheet(&mut data, 64, (14, 0, 14, 14), colour);
      let png = encode_png(64, 64, png::ColorType::Rgba, &data);
      fs::write(sheet_dir.join(name), png).expect("write the sheet");
    }
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let top = |kind: BlockKind| {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      pack.tile(base + ROLE_TOP).map(<[u32]>::to_vec)
    };
    let chest = top(BlockKind::Chest).expect("the chest tile");
    assert!(chest.iter().all(|&c| c == 0xFF_10_20_30));
    let trapped = top(BlockKind::TrappedChest).expect("the trapped tile");
    assert!(trapped.iter().all(|&c| c == 0xFF_40_50_60));
    let oxidized = BlockKind::CopperChest(CopperStage::Oxidized);
    let oxidized = top(oxidized).expect("the oxidized copper tile");
    assert!(oxidized.iter().all(|&c| c == 0xFF_70_80_90));
    // The pack has no copper.png, so the unaffected copper chest keeps no
    // tile from a sheet.
    let unaffected = BlockKind::CopperChest(CopperStage::Unaffected);
    assert!(top(unaffected).is_none(), "no sheet, no tile");
  }

  #[test]
  fn r681_a_shulker_box_takes_its_sheet_and_not_its_block_file() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_shulker_sheet_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let textures = dir.join("assets/minecraft/textures");
    let sheets = textures.join("entity/shulker");
    let blocks = textures.join("block");
    fs::create_dir_all(&sheets).expect("make the sheet folder");
    fs::create_dir_all(&blocks).expect("make the block folder");
    let mut data = vec![0_u8; 64 * 64 * 4];
    paint_sheet(&mut data, 64, (16, 0, 16, 16), [0x10, 0x20, 0x30, 0xFF]);
    paint_sheet(&mut data, 64, (0, 16, 16, 12), [0x40, 0x50, 0x60, 0xFF]);
    paint_sheet(&mut data, 64, (32, 28, 16, 16), [0x70, 0x80, 0x90, 0xFF]);
    paint_sheet(&mut data, 64, (0, 44, 16, 8), [0xA0, 0xB0, 0xC0, 0xFF]);
    let png = encode_png(64, 64, png::ColorType::Rgba, &data);
    for name in ["shulker.png", "shulker_light_gray.png"] {
      fs::write(sheets.join(name), &png).expect("write the sheet");
    }
    for name in ["shulker_box", "light_gray_shulker_box", "red_shulker_box"]
    {
      let file = blocks.join(format!("{name}.png"));
      fs::write(file, solid(RED)).expect("write the block file");
    }
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let tile = |kind: BlockKind, role: usize| {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      pack.tile(base + role).expect("a tile of the box").to_vec()
    };
    let light_gray = BlockKind::DyedShulkerBox(DyeColor::LightGray);
    for kind in [BlockKind::ShulkerBox, light_gray] {
      let all = |role: usize, colour: u32| {
        tile(kind, role).iter().all(|&texel| texel == colour)
      };
      assert!(all(ROLE_TOP, 0xFF_10_20_30), "{kind:?}: the lid");
      assert!(all(ROLE_BOTTOM, 0xFF_70_80_90), "{kind:?}: the base");
      for role in [ROLE_SIDE, ROLE_FRONT] {
        let side = tile(kind, role);
        assert_eq!(side.first(), Some(&0xFF_40_50_60), "the lid above");
        assert_eq!(side.last(), Some(&0xFF_A0_B0_C0), "the base below");
      }
    }
    // Without a sheet of its colour a box shows its block file all over.
    let red = BlockKind::DyedShulkerBox(DyeColor::Red);
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM, ROLE_FRONT] {
      assert!(tile(red, role).iter().all(|&texel| texel == RED), "{role}");
    }
  }

  #[test]
  fn r223_the_chest_sheet_gives_the_lid_strips_and_the_inside() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_chest_lid_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let sheet_dir = dir.join("assets/minecraft/textures/entity/chest");
    fs::create_dir_all(&sheet_dir).expect("make the chest folder");
    let mut data = vec![0_u8; 64 * 64 * 4];
    paint_sheet(&mut data, 64, (0, 14, 14, 5), [0x11, 0x22, 0x33, 0xFF]);
    paint_sheet(&mut data, 64, (14, 14, 14, 5), [0x44, 0x55, 0x66, 0xFF]);
    paint_sheet(&mut data, 64, (14, 19, 14, 14), [0x77, 0x88, 0x99, 0xFF]);
    let png = encode_png(64, 64, png::ColorType::Rgba, &data);
    fs::write(sheet_dir.join("normal.png"), png).expect("write the sheet");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let chest = content.blocks.id(BlockKind::Chest).index();
    let tile = |role: usize| {
      pack
        .tile(chest * ROLES_PER_BLOCK + role)
        .expect("a chest tile")
        .to_vec()
    };
    assert!(tile(ROLE_LID_SIDE).iter().all(|&c| c == 0xFF_11_22_33));
    assert!(tile(ROLE_LID_FRONT).iter().all(|&c| c == 0xFF_44_55_66));
    assert!(tile(ROLE_INSIDE).iter().all(|&c| c == 0xFF_77_88_99));
  }

  #[test]
  fn a_chest_sheet_at_double_size_is_read_at_double_coordinates() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_chest_double_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let sheet_dir = dir.join("assets/minecraft/textures/entity/chest");
    fs::create_dir_all(&sheet_dir).expect("make the chest folder");
    let side = 128;
    let mut data = vec![0_u8; (side * side * 4) as usize];
    paint_sheet(&mut data, side, (28, 0, 28, 28), [0x10, 0x20, 0x30, 0xFF]);
    let png = encode_png(side, side, png::ColorType::Rgba, &data);
    fs::write(sheet_dir.join("normal.png"), png).expect("write the sheet");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let chest = content.blocks.id(BlockKind::Chest).index();
    let top = pack
      .tile(chest * ROLES_PER_BLOCK + ROLE_TOP)
      .expect("a chest tile");
    assert!(top.iter().all(|&c| c == 0xFF_10_20_30));
  }

  #[test]
  fn a_front_file_is_the_front_tile_and_without_one_the_front_is_the_side() {
    let content = Content::get();
    let furnace = content.blocks.id(BlockKind::Furnace).index();
    let front = furnace * ROLES_PER_BLOCK + ROLE_FRONT;
    let side = furnace * ROLES_PER_BLOCK + ROLE_SIDE;
    let only_side = vec![("furnace_side.png".to_string(), solid(RED))];
    let pack = TexturePack::from_files(content, only_side, Vec::new())
      .expect("loads");
    assert!(all_texels(pack.tile(front), RED));
    let both = vec![
      ("furnace_side.png".to_string(), solid(RED)),
      ("furnace_front.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, both, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(front), BLUE));
    assert!(all_texels(pack.tile(side), RED));
  }

  #[test]
  fn a_log_without_a_bottom_file_ends_with_its_top_ring() {
    let content = Content::get();
    let oak = content.blocks.id(BlockKind::Log(WoodType::Oak)).index();
    let bottom = oak * ROLES_PER_BLOCK + ROLE_BOTTOM;
    let top = oak * ROLES_PER_BLOCK + ROLE_TOP;
    let items = vec![
      ("oak_log.png".to_string(), solid(BLUE)),
      ("oak_log_top.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(top), RED));
    assert!(all_texels(pack.tile(bottom), RED));
  }

  #[test]
  fn r241_suspicious_sand_and_gravel_take_their_stage_zero_file() {
    let content = Content::get();
    let items = vec![
      ("suspicious_sand_0.png".to_string(), solid(RED)),
      ("suspicious_sand_1.png".to_string(), solid(BLUE)),
      ("suspicious_gravel_0.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let sand = content.blocks.id(BlockKind::SuspiciousSand).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(sand * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, RED), "suspicious sand role {role}");
    }
    let gravel = content.blocks.id(BlockKind::SuspiciousGravel).index();
    let tile = pack.tile(gravel * ROLES_PER_BLOCK + ROLE_TOP);
    assert!(all_texels(tile, GREEN), "suspicious gravel top");
    // Stage 1 is a gap (R241): its file names no block, so it is listed.
    assert_eq!(pack.unmatched(), ["suspicious_sand_1.png".to_string()]);
  }

  #[test]
  fn r240_a_respawn_anchor_takes_its_top_off_side0_and_bottom_files() {
    let content = Content::get();
    let anchor = content.blocks.id(BlockKind::RespawnAnchor).index();
    let base = anchor * ROLES_PER_BLOCK;
    let items = vec![
      ("respawn_anchor_top_off.png".to_string(), solid(RED)),
      ("respawn_anchor_top.png".to_string(), solid(GREEN)),
      ("respawn_anchor_side0.png".to_string(), solid(BLUE)),
      ("respawn_anchor_side1.png".to_string(), solid(GREEN)),
      (
        "respawn_anchor_bottom.png".to_string(),
        solid(0xFF_FF_FF_00),
      ),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "uncharged top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "side 0");
    assert!(
      all_texels(pack.tile(base + ROLE_BOTTOM), 0xFF_FF_FF_00),
      "bottom"
    );
  }

  #[test]
  fn r253_a_campfire_takes_its_log_file_and_its_lit_log_in_the_lit_role() {
    let content = Content::get();
    let kind = BlockKind::Campfire;
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    let items = vec![
      ("campfire_log.png".to_string(), solid(BLUE)),
      ("campfire_log_lit.png".to_string(), solid(0xFF_FF_FF_00)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "unlit side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), BLUE), "unlit top");
    assert!(
      all_texels(pack.tile(base + ROLE_LIT), 0xFF_FF_FF_00),
      "the lit role"
    );
  }

  #[test]
  fn r253_a_dried_ghast_takes_its_hydration_pictures_by_state_and_face() {
    let content = Content::get();
    let kind = BlockKind::DriedGhast;
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    let items = vec![
      ("dried_ghast_hydration_0_north.png".to_string(), solid(BLUE)),
      ("dried_ghast_hydration_0_top.png".to_string(), solid(GREEN)),
      ("dried_ghast_hydration_0_bottom.png".to_string(), solid(RED)),
      (
        "dried_ghast_hydration_2_top.png".to_string(),
        solid(0xFF_FF_FF_00),
      ),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "dry side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "dry top");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), RED), "dry bottom");
    let wet_top = base + ROLE_HYDRATION_FIRST + 2 * 3 + ROLE_TOP;
    assert!(
      all_texels(pack.tile(wet_top), 0xFF_FF_FF_00),
      "hydration 2 top"
    );
    let no_picture = base + ROLE_HYDRATION_FIRST + 3 + ROLE_SIDE;
    assert!(pack.tile(no_picture).is_none(), "no hydration 1 picture");
  }

  #[test]
  fn r258_a_beacon_and_a_conduit_take_their_one_picture_on_every_face() {
    // The pack has one picture each (beacon.png, conduit.png), so every
    // face takes it (APPROX: the spec names no face files for them).
    let content = Content::get();
    let files = vec![
      ("beacon.png".to_string(), solid(BLUE)),
      ("conduit.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let cases = [(BlockKind::Beacon, BLUE), (BlockKind::Conduit, GREEN)];
    for (kind, colour) in cases {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        assert!(all_texels(pack.tile(base + role), colour), "{kind:?}");
      }
    }
  }

  #[test]
  fn r253_the_pot_takes_its_entity_pictures_for_sides_and_top() {
    let content = Content::get();
    let dir = std::env::temp_dir()
      .join(format!("haiku_pot_pictures_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let pot_dir = dir.join("assets/minecraft/textures/entity/decorated_pot");
    fs::create_dir_all(&pot_dir).expect("make the pot folder");
    let side =
      encode_png(32, 32, png::ColorType::Rgba, &rgba(BLUE, 32 * 32));
    fs::write(pot_dir.join("decorated_pot_side.png"), side).expect("side");
    let base = encode_png(64, 64, png::ColorType::Rgba, &rgba(RED, 64 * 64));
    fs::write(pot_dir.join("decorated_pot_base.png"), base).expect("base");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let base_index = content.blocks.id(BlockKind::DecoratedPot).index();
    let tile = base_index * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(tile + ROLE_SIDE), BLUE), "the side");
    assert!(all_texels(pack.tile(tile + ROLE_TOP), RED), "the top");
    assert!(all_texels(pack.tile(tile + ROLE_BOTTOM), RED), "the bottom");
  }

  /// A pack folder `name` in the temp directory, with a 4 by 2 picture of
  /// each `(path, colour)` pair under `MOB_FOLDER`.
  fn mob_pack(name: &str, pictures: &[(&str, u32)]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_mob_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    for (relative, colour) in pictures {
      let file = dir.join(MOB_FOLDER).join(relative);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the mob folder");
      let png = encode_png(4, 2, png::ColorType::Rgba, &rgba(*colour, 8));
      fs::write(&file, png).expect("write the picture");
    }
    dir
  }

  #[test]
  fn r436_every_roster_mob_names_one_skin_file() {
    // Every roster mob names exactly one file.
    assert_eq!(MOB_SKINS.len(), MobKind::ALL.len());
    for kind in MobKind::ALL {
      let named = MOB_SKINS.iter().filter(|(mob, _)| *mob == kind).count();
      assert_eq!(named, 1, "{kind:?} names its skin file");
    }
  }

  #[test]
  fn r436_the_loader_finds_the_skin_of_each_listed_mob() {
    const YELLOW: u32 = 0xFFFF_FF00;
    const CYAN: u32 = 0xFF00_FFFF;
    const MAGENTA: u32 = 0xFFFF_00FF;
    const GREY: u32 = 0xFF80_8080;
    const ORANGE: u32 = 0xFFFF_8000;
    let listed = [
      (MobKind::Pig, "pig/pig_temperate.png", RED),
      (MobKind::Cow, "cow/cow_temperate.png", GREEN),
      (MobKind::Sheep, "sheep/sheep.png", BLUE),
      (MobKind::Chicken, "chicken/chicken_temperate.png", YELLOW),
      (MobKind::Zombie, "zombie/zombie.png", CYAN),
      (MobKind::Skeleton, "skeleton/skeleton.png", MAGENTA),
      (MobKind::Creeper, "creeper/creeper.png", GREY),
      (
        MobKind::WitherSkeleton,
        "skeleton/wither_skeleton.png",
        ORANGE,
      ),
    ];
    let files: Vec<(&str, u32)> = listed
      .iter()
      .map(|&(_, relative, colour)| (relative, colour))
      .collect();
    let dir = mob_pack("listed", &files);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    for (kind, _, colour) in listed {
      let skin = pack
        .mob_skin(kind)
        .unwrap_or_else(|| panic!("{kind:?} has no skin"));
      assert_eq!((skin.width(), skin.height()), (4, 2), "{kind:?} size");
      assert_eq!(skin.texel(0, 0), colour, "{kind:?} takes its own file");
    }
    // The wither skeleton takes its own picture, not the skeleton's
    // (R511), so the eight files give eight skins.
    assert_eq!(pack.mob_skins_applied(), 8);
  }

  #[test]
  fn r540_the_vex_takes_the_picture_of_the_illager_folder() {
    let files = [("illager/vex.png", 0xFF12_3456_u32)];
    let dir = mob_pack("vex", &files);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Vex).expect("the vex has a skin");
    assert_eq!(skin.texel(0, 0), 0xFF12_3456);
    assert_eq!(pack.mob_skins_applied(), 1);
  }

  #[test]
  fn r511_a_pack_without_the_wither_picture_leaves_it_plain() {
    // A mob whose file the pack lacks keeps its solid colour (R436). The
    // skeleton's picture does not stand in for the wither skeleton's.
    let files = [("skeleton/skeleton.png", 0xFFFF_00FF_u32)];
    let dir = mob_pack("no_wither", &files);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    assert!(pack.mob_skin(MobKind::Skeleton).is_some());
    assert!(pack.mob_skin(MobKind::WitherSkeleton).is_none());
    assert_eq!(pack.mob_skins_applied(), 1);
  }

  #[test]
  fn r436_villager_wolf_cat_and_horse_take_their_pictures() {
    let dir = mob_pack(
      "rest",
      &[
        ("villager/villager.png", RED),
        ("wolf/wolf.png", GREEN),
        ("cat/cat_tabby.png", BLUE),
        ("horse/horse_brown.png", WHITE),
      ],
    );
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    for kind in [MobKind::Villager, MobKind::Wolf, MobKind::Cat] {
      assert!(pack.mob_skin(kind).is_some(), "{kind:?} has a skin");
    }
    assert!(pack.mob_skin(MobKind::Horse).is_some(), "the horse");
    assert_eq!(pack.mob_skins_applied(), 4);
  }

  #[test]
  fn r440_the_rabbit_takes_the_brown_picture() {
    let dir = mob_pack("rabbit", &[("rabbit/rabbit_brown.png", GREEN)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Rabbit);
    let skin = skin.expect("the rabbit has a skin");
    assert_eq!(skin.texel(0, 0), GREEN, "the rabbit takes its own file");
  }

  #[test]
  fn r441_the_fox_takes_the_red_picture() {
    let dir = mob_pack("fox", &[("fox/fox.png", BLUE)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Fox);
    let skin = skin.expect("the fox has a skin");
    assert_eq!(skin.texel(0, 0), BLUE, "the fox takes its own file");
  }

  #[test]
  fn r442_the_armadillo_takes_its_own_picture() {
    let dir = mob_pack("armadillo", &[("armadillo/armadillo.png", GREEN)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Armadillo);
    let skin = skin.expect("the armadillo has a skin");
    assert_eq!(skin.texel(0, 0), GREEN, "the armadillo takes its own file");
  }

  #[test]
  fn r436_a_mob_with_no_picture_has_no_skin() {
    let dir = mob_pack("fallback", &[("pig/pig_temperate.png", RED)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    assert!(pack.mob_skin(MobKind::Pig).is_some(), "the pig has a skin");
    for kind in [MobKind::Cow, MobKind::Creeper, MobKind::Horse] {
      assert!(pack.mob_skin(kind).is_none(), "{kind:?} keeps its colour");
    }
    assert_eq!(pack.mob_skins_applied(), 1);
  }

  #[test]
  fn r444_a_llama_takes_its_brown_picture() {
    let dir = mob_pack("llama", &[("llama/llama_brown.png", WHITE)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Llama).expect("the llama skin");
    assert_eq!(skin.texel(0, 0), WHITE, "the llama takes its file");
    assert_eq!(pack.mob_skins_applied(), 1);
  }

  #[test]
  fn r445_a_camel_takes_its_adult_picture() {
    let dir = mob_pack("camel", &[("camel/camel.png", WHITE)]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let skin = pack.mob_skin(MobKind::Camel).expect("the camel skin");
    assert_eq!(skin.texel(0, 0), WHITE, "the camel takes its file");
    assert_eq!(pack.mob_skins_applied(), 1);
  }

  #[test]
  fn r436_a_bad_mob_picture_stops_the_load_and_names_its_file() {
    let dir = std::env::temp_dir()
      .join(format!("haiku_mob_bad_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let pig_dir = dir.join(MOB_FOLDER).join("pig");
    fs::create_dir_all(&pig_dir).expect("make the pig folder");
    fs::write(pig_dir.join("pig_temperate.png"), b"junk").expect("write");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    match loaded {
      Err(TexturePackError::Png { file, .. }) => {
        assert_eq!(file, format!("{MOB_FOLDER}/pig/pig_temperate.png"));
      }
      other => panic!("expected a Png error, got {other:?}"),
    }
  }

  #[test]
  fn r240_an_exposed_copper_bulb_lit_role_takes_its_lit_file() {
    let content = Content::get();
    let kind = BlockKind::CopperBulb(CopperStage::Exposed);
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    let items = vec![
      ("exposed_copper_bulb.png".to_string(), solid(BLUE)),
      (
        "exposed_copper_bulb_lit.png".to_string(),
        solid(0xFF_FF_FF_00),
      ),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "unlit side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), BLUE), "unlit top");
    assert!(
      all_texels(pack.tile(base + ROLE_LIT), 0xFF_FF_FF_00),
      "the lit role"
    );
  }

  #[test]
  fn r251_a_cave_vines_lit_role_takes_its_berried_file() {
    let content = Content::get();
    let kind = BlockKind::CaveVines;
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    let items = vec![
      ("cave_vines.png".to_string(), solid(GREEN)),
      ("cave_vines_lit.png".to_string(), solid(0xFF_FF_FF_00)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(
      all_texels(pack.tile(base + ROLE_SIDE), GREEN),
      "the plain side"
    );
    assert!(
      all_texels(pack.tile(base + ROLE_LIT), 0xFF_FF_FF_00),
      "the lit role"
    );
  }

  #[test]
  fn r252_a_chorus_post_takes_its_plant_file_and_a_stem_its_own() {
    let content = Content::get();
    let post = content.blocks.id(BlockKind::ChorusPlant).index();
    let stem = content.blocks.id(BlockKind::BigDripleafStem).index();
    let items = vec![
      ("chorus_plant.png".to_string(), solid(GREEN)),
      ("big_dripleaf_stem.png".to_string(), solid(0xFF_FF_FF_00)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let post_base = post * ROLES_PER_BLOCK;
    assert!(
      all_texels(pack.tile(post_base + ROLE_TOP), GREEN),
      "the top has no file of its own, so it takes the plant file"
    );
    assert!(
      all_texels(pack.tile(post_base + ROLE_SIDE), GREEN),
      "the side takes the plant file"
    );
    let stem_base = stem * ROLES_PER_BLOCK;
    assert!(
      all_texels(pack.tile(stem_base + ROLE_SIDE), 0xFF_FF_FF_00),
      "the stem's side takes its stem file"
    );
  }

  #[test]
  fn a_lit_furnace_front_takes_the_lit_front_file() {
    let content = Content::get();
    let furnace = content.blocks.id(BlockKind::Furnace).index();
    let front = furnace * ROLES_PER_BLOCK + ROLE_FRONT;
    let lit = furnace * ROLES_PER_BLOCK + ROLE_FRONT_LIT;
    let items = vec![
      ("furnace_front.png".to_string(), solid(BLUE)),
      ("furnace_front_on.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(front), BLUE));
    assert!(all_texels(pack.tile(lit), RED));
  }

  #[test]
  fn a_carved_pumpkin_faces_its_carved_file_and_has_pumpkin_sides() {
    let content = Content::get();
    let carved = content.blocks.id(BlockKind::CarvedPumpkin).index();
    let side = carved * ROLES_PER_BLOCK + ROLE_SIDE;
    let front = carved * ROLES_PER_BLOCK + ROLE_FRONT;
    let items = vec![
      ("carved_pumpkin.png".to_string(), solid(RED)),
      ("pumpkin_side.png".to_string(), solid(BLUE)),
      ("pumpkin_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(front), RED));
    assert!(all_texels(pack.tile(side), BLUE));
  }

  #[test]
  fn a_hay_bale_takes_the_hay_block_files() {
    let content = Content::get();
    let hay = content.blocks.id(BlockKind::HayBale).index();
    let items = vec![("hay_block_top.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(hay * ROLES_PER_BLOCK + ROLE_TOP), RED));
  }

  #[test]
  fn a_dried_kelp_block_takes_the_dried_kelp_files() {
    let content = Content::get();
    let kelp = content.blocks.id(BlockKind::DriedKelpBlock).index();
    let items = vec![("dried_kelp_top.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    assert!(all_texels(
      pack.tile(kelp * ROLES_PER_BLOCK + ROLE_TOP),
      RED
    ));
  }

  #[test]
  fn r222_sculk_and_pale_moss_carpet_take_their_own_files() {
    let content = Content::get();
    let items = vec![
      ("sculk.png".to_string(), solid(RED)),
      ("pale_moss_carpet.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let sculk = BlockKind::Sculk;
    let block = content.blocks.id(sculk).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(block * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, RED), "sculk role {role}");
    }
    let carpet = BlockKind::PaleMossCarpet;
    let block = content.blocks.id(carpet).index();
    let tile = pack.tile(block * ROLES_PER_BLOCK + ROLE_TOP);
    assert!(all_texels(tile, GREEN), "carpet top");
  }

  /// A distinct opaque colour for picture `n` of a crop (R468).
  fn picture(n: u32) -> u32 {
    0xFF00_0000 | ((n + 1) * 0x0001_0101)
  }

  /// The stage files of `kind`: `count` pictures, picture `n` being
  /// `picture(n)` (R468).
  fn crop_pack(kind: CropKind, count: u32) -> Vec<(String, Vec<u8>)> {
    (0..count)
      .map(|n| (format!("{}_stage{n}.png", kind.name()), solid(picture(n))))
      .collect()
  }

  /// Whether stage `stage` of `kind` shows picture `n` in `pack` (R468).
  fn shows_picture(
    pack: &TexturePack,
    kind: CropKind,
    stage: u8,
    n: u32,
  ) -> bool {
    all_texels(pack.crop_stage(kind, stage), picture(n))
  }

  #[test]
  fn issue_crop_textures_wheat_stage_n_takes_wheat_stage_n_file() {
    let content = Content::get();
    let files = crop_pack(CropKind::Wheat, 8);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // Wheat has 8 stages (L1689) and the pack 8 pictures, one each (R468).
    for stage in 0_u8..=7 {
      let n = u32::from(stage);
      let shown = shows_picture(&pack, CropKind::Wheat, stage, n);
      assert!(shown, "wheat stage {stage}");
    }
  }

  #[test]
  fn issue_crop_textures_carrots_spread_four_pictures_over_eight_stages() {
    let content = Content::get();
    let files = crop_pack(CropKind::Carrots, 4);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // Carrots have 8 stages (L1689), so stage s shows picture s * 4 / 8
    // (APPROX, R468): two stages share each of the four pictures.
    let want: [(u8, u32); 8] = [
      (0, 0),
      (1, 0),
      (2, 1),
      (3, 1),
      (4, 2),
      (5, 2),
      (6, 3),
      (7, 3),
    ];
    for (stage, n) in want {
      assert!(shows_picture(&pack, CropKind::Carrots, stage, n), "{stage}");
    }
  }

  #[test]
  fn issue_crop_textures_beetroots_take_their_four_pictures_in_order() {
    let content = Content::get();
    let files = crop_pack(CropKind::Beetroots, 4);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // Beetroots have 4 stages (L1689), one picture each.
    for stage in 0_u8..=3 {
      let n = u32::from(stage);
      let shown = shows_picture(&pack, CropKind::Beetroots, stage, n);
      assert!(shown, "beetroot stage {stage}");
    }
  }

  #[test]
  fn issue_crop_textures_nether_wart_spreads_three_pictures() {
    let content = Content::get();
    let files = crop_pack(CropKind::NetherWart, 3);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // Nether Wart has 4 stages (L1687, R256) and three pictures, so stage s
    // shows picture s * 3 / 4 (APPROX, R468).
    let want: [(u8, u32); 4] = [(0, 0), (1, 0), (2, 1), (3, 2)];
    for (stage, n) in want {
      let shown = shows_picture(&pack, CropKind::NetherWart, stage, n);
      assert!(shown, "nether wart stage {stage}");
    }
  }

  #[test]
  fn issue_crop_textures_stage_files_are_not_listed_as_unmatched() {
    let content = Content::get();
    let mut files = crop_pack(CropKind::Wheat, 8);
    files.push(("not_a_block.png".to_string(), solid(BLUE)));
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    assert_eq!(pack.unmatched(), ["not_a_block.png".to_string()]);
  }

  #[test]
  fn issue_crop_textures_a_crop_with_no_picture_keeps_its_built_in_tile() {
    let content = Content::get();
    let files = crop_pack(CropKind::Wheat, 1);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // Beetroots has no file, so none of its stages has a picture (R468).
    for stage in 0..=3 {
      assert!(pack.crop_stage(CropKind::Beetroots, stage).is_none());
    }
    // One wheat picture is shown at every wheat stage.
    for stage in 0..=7 {
      assert!(shows_picture(&pack, CropKind::Wheat, stage, 0), "{stage}");
    }
  }

  #[test]
  fn issue_crop_textures_a_gap_in_the_stage_files_ends_the_pictures() {
    let content = Content::get();
    let mut files = crop_pack(CropKind::Wheat, 3);
    files.remove(1);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    // The files are read up to the gap, so only wheat_stage0.png is used.
    for stage in 0..=7 {
      assert!(shows_picture(&pack, CropKind::Wheat, stage, 0), "{stage}");
    }
    // wheat_stage2.png lies past the gap, so it names no picture (R468).
    assert_eq!(pack.unmatched(), ["wheat_stage2.png".to_string()]);
  }

  #[test]
  fn issue_crop_textures_the_sheet_paints_each_stage_with_its_picture() {
    use crate::texture_atlas::TextureAtlas;
    let content = Content::get();
    let files = crop_pack(CropKind::Wheat, 8);
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    for stage in 0_u8..=7 {
      let id = atlas.crop_stage_tile(CropKind::Wheat, stage);
      let want = picture(u32::from(stage));
      assert_eq!(atlas.texel(id, 0, 0), want, "wheat stage {stage}");
      assert_eq!(atlas.texel(id, 15, 15), want, "wheat stage {stage}");
    }
  }

  #[test]
  fn r226_the_shelf_mushroom_takes_the_grown_stage_file() {
    let content = Content::get();
    let items = vec![
      ("shelf_mushroom_stage1.png".to_string(), solid(RED)),
      ("shelf_mushroom_stage0.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let shelf = content.blocks.id(BlockKind::ShelfMushroom).index();
    for role in [ROLE_SIDE, ROLE_TOP] {
      let tile = pack.tile(shelf * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, RED), "shelf mushroom role {role}");
    }
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.as_str() == "shelf_mushroom_stage0.png");
    assert!(unused, "stage 0 is the young form, not built");
  }

  #[test]
  fn r221_chiseled_quartz_shows_its_top_file_on_both_ends() {
    let content = Content::get();
    let items = vec![
      ("chiseled_quartz_block_top.png".to_string(), solid(RED)),
      ("chiseled_quartz_block.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let chiseled = BlockKind::Rock(RockKind::ChiseledQuartzBlock);
    let block = content.blocks.id(chiseled).index();
    let tile = |role: usize| pack.tile(block * ROLES_PER_BLOCK + role);
    assert!(all_texels(tile(ROLE_TOP), RED), "top");
    assert!(all_texels(tile(ROLE_BOTTOM), RED), "bottom");
    assert!(all_texels(tile(ROLE_SIDE), GREEN), "side");
  }

  #[test]
  fn r220_infested_blocks_take_their_hosts_files() {
    let content = Content::get();
    let items = vec![
      ("stone.png".to_string(), solid(RED)),
      ("deepslate.png".to_string(), solid(GREEN)),
      ("deepslate_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let stone = BlockKind::Rock(RockKind::InfestedStone);
    let block = content.blocks.id(stone).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(block * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, RED), "stone role {role}");
    }
    let deep = BlockKind::Rock(RockKind::InfestedDeepslate);
    let block = content.blocks.id(deep).index();
    let tile = |role: usize| pack.tile(block * ROLES_PER_BLOCK + role);
    assert!(all_texels(tile(ROLE_SIDE), GREEN), "deepslate side");
    assert!(all_texels(tile(ROLE_TOP), BLUE), "deepslate top");
    assert!(all_texels(tile(ROLE_BOTTOM), BLUE), "deepslate bottom");
  }

  #[test]
  fn r219_the_quartz_block_family_shows_its_top_file_on_both_ends() {
    let content = Content::get();
    let items = vec![
      ("quartz_block_top.png".to_string(), solid(RED)),
      ("quartz_block_side.png".to_string(), solid(GREEN)),
      ("quartz_block_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    for kind in [
      BlockKind::Rock(RockKind::QuartzBlock),
      BlockKind::RockStairs(RockKind::QuartzBlock),
      BlockKind::RockSlab(RockKind::QuartzBlock),
    ] {
      let block = content.blocks.id(kind).index();
      let tile = |role: usize| pack.tile(block * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile(ROLE_TOP), RED), "{kind:?} top");
      assert!(all_texels(tile(ROLE_BOTTOM), RED), "{kind:?} bottom");
      assert!(all_texels(tile(ROLE_SIDE), GREEN), "{kind:?} side");
    }
  }

  #[test]
  fn r219_smooth_quartz_takes_the_quartz_bottom_file_on_every_face() {
    let content = Content::get();
    let items = vec![
      ("quartz_block_top.png".to_string(), solid(RED)),
      ("quartz_block_side.png".to_string(), solid(GREEN)),
      ("quartz_block_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    for kind in [
      BlockKind::Rock(RockKind::SmoothQuartz),
      BlockKind::RockStairs(RockKind::SmoothQuartz),
      BlockKind::RockSlab(RockKind::SmoothQuartz),
    ] {
      let block = content.blocks.id(kind).index();
      for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        let tile = pack.tile(block * ROLES_PER_BLOCK + role);
        assert!(all_texels(tile, BLUE), "{kind:?} role {role}");
      }
    }
  }

  #[test]
  fn r218_the_azaleas_take_their_plant_files() {
    let content = Content::get();
    let items = vec![
      ("azalea_plant.png".to_string(), solid(RED)),
      ("flowering_azalea_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let azalea = content.blocks.id(BlockKind::Azalea).index();
    let flowering = content.blocks.id(BlockKind::FloweringAzalea).index();
    assert!(all_texels(pack.tile(azalea * ROLES_PER_BLOCK + ROLE_TOP), RED));
    let tile = flowering * ROLES_PER_BLOCK + ROLE_TOP;
    assert!(all_texels(pack.tile(tile), BLUE));
  }

  #[test]
  fn r227_the_creaking_heart_takes_its_dormant_side_and_top_files() {
    let content = Content::get();
    let items = vec![
      ("creaking_heart_dormant.png".to_string(), solid(RED)),
      ("creaking_heart_top_dormant.png".to_string(), solid(GREEN)),
      ("creaking_heart.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let heart = content.blocks.id(BlockKind::CreakingHeart).index();
    let side = heart * ROLES_PER_BLOCK + ROLE_SIDE;
    assert!(all_texels(pack.tile(side), RED), "the dormant side");
    for role in [ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(heart * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, GREEN), "the dormant top, role {role}");
    }
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.as_str() == "creaking_heart.png");
    assert!(unused, "the uprooted form is not built");
  }

  #[test]
  fn r228_the_calibrated_sensor_takes_its_input_side_and_top_files() {
    let content = Content::get();
    let items = vec![
      ("calibrated_sculk_sensor_input_side.png".to_string(), solid(RED)),
      ("calibrated_sculk_sensor_top.png".to_string(), solid(GREEN)),
      ("calibrated_sculk_sensor_amethyst.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let sensor = content.blocks.id(BlockKind::CalibratedSculkSensor);
    let base = sensor.index() * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "the top");
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.as_str() == "calibrated_sculk_sensor_amethyst.png");
    assert!(unused, "the amethyst overlay is not built");
  }

  #[test]
  fn r230_scaffolding_takes_its_top_side_and_bottom_files() {
    let content = Content::get();
    let items = vec![
      ("scaffolding_top.png".to_string(), solid(GREEN)),
      ("scaffolding_side.png".to_string(), solid(RED)),
      ("scaffolding_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let scaffold = content.blocks.id(BlockKind::Scaffolding);
    let base = scaffold.index() * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "the top");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "the bottom");
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.starts_with("scaffolding_"));
    assert!(!unused, "all three scaffolding files name the block");
  }

  #[test]
  fn a_bone_block_takes_the_bone_block_top_file() {
    let content = Content::get();
    let bone = content.blocks.id(BlockKind::BoneBlock).index();
    let items = vec![("bone_block_top.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let top = bone * ROLES_PER_BLOCK + ROLE_TOP;
    assert!(all_texels(pack.tile(top), RED));
  }

  #[test]
  fn snow_and_magma_blocks_take_the_snow_and_magma_files() {
    let content = Content::get();
    let items = vec![
      ("snow.png".to_string(), solid(RED)),
      ("magma.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let snow = content.blocks.id(BlockKind::SnowBlock).index();
    let magma = content.blocks.id(BlockKind::MagmaBlock).index();
    assert!(all_texels(pack.tile(snow * ROLES_PER_BLOCK + ROLE_SIDE), RED));
    let magma_side = magma * ROLES_PER_BLOCK + ROLE_SIDE;
    assert!(all_texels(pack.tile(magma_side), GREEN));
  }

  #[test]
  fn wood_is_bark_on_every_face_and_a_log_keeps_its_ring() {
    let content = Content::get();
    let items = vec![
      ("oak_log.png".to_string(), solid(RED)),
      ("oak_log_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let wood = content.blocks.id(BlockKind::Wood(WoodType::Oak)).index();
    let log = content.blocks.id(BlockKind::Log(WoodType::Oak)).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = wood * ROLES_PER_BLOCK + role;
      assert!(all_texels(pack.tile(tile), RED), "wood role {role}");
    }
    let log_top = log * ROLES_PER_BLOCK + ROLE_TOP;
    let log_bottom = log * ROLES_PER_BLOCK + ROLE_BOTTOM;
    assert!(all_texels(pack.tile(log_top), BLUE));
    assert!(all_texels(pack.tile(log_bottom), BLUE));
  }

  #[test]
  fn r229_an_end_portal_frame_takes_its_top_side_and_eye_files() {
    let content = Content::get();
    let items = vec![
      ("end_portal_frame_top.png".to_string(), solid(RED)),
      ("end_portal_frame_side.png".to_string(), solid(GREEN)),
      ("end_portal_frame_eye.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let frame = content.blocks.id(BlockKind::EndPortalFrame).index();
    let base = frame * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(all_texels(pack.tile(base + ROLE_TOP_FILLED), BLUE), "eye");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), RED), "bottom");
    let listed = pack
      .unmatched()
      .iter()
      .any(|f| f.as_str() == "end_portal_frame_eye.png");
    assert!(!listed, "the eye file is used, not listed as unused");
  }

  #[test]
  fn r229_a_filled_frame_without_an_eye_file_shows_its_top() {
    let content = Content::get();
    let items = vec![("end_portal_frame_top.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let frame = content.blocks.id(BlockKind::EndPortalFrame).index();
    let filled = frame * ROLES_PER_BLOCK + ROLE_TOP_FILLED;
    assert!(all_texels(pack.tile(filled), RED), "the top stands in");
  }

  #[test]
  fn r231_a_composter_takes_its_side_top_bottom_and_ready_files() {
    let content = Content::get();
    let items = vec![
      ("composter_top.png".to_string(), solid(GREEN)),
      ("composter_side.png".to_string(), solid(BLUE)),
      ("composter_bottom.png".to_string(), solid(BLUE)),
      ("composter_ready.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let composter = content.blocks.id(BlockKind::Composter).index();
    let base = composter * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "the side");
    let filled = base + ROLE_TOP_FILLED;
    assert!(all_texels(pack.tile(filled), RED), "the ready top");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("composter"));
    assert!(!unused, "every composter file names the block");
  }

  #[test]
  fn r306_a_daylight_detector_takes_its_top_side_and_inverted_top_files() {
    let content = Content::get();
    let items = vec![
      ("daylight_detector_top.png".to_string(), solid(GREEN)),
      ("daylight_detector_side.png".to_string(), solid(BLUE)),
      ("daylight_detector_inverted_top.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let det = content.blocks.id(BlockKind::DaylightDetector).index();
    let base = det * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "the side");
    let inverted = base + ROLE_TOP_FILLED;
    assert!(all_texels(pack.tile(inverted), RED), "the inverted top");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "side below");
    let unused = pack.unmatched().iter().any(|f| f.contains("daylight"));
    assert!(!unused, "every detector file names the block");
  }

  #[test]
  fn r231_a_composter_without_a_ready_file_shows_its_top() {
    let content = Content::get();
    let items = vec![("composter_top.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let composter = content.blocks.id(BlockKind::Composter).index();
    let filled = composter * ROLES_PER_BLOCK + ROLE_TOP_FILLED;
    assert!(all_texels(pack.tile(filled), GREEN), "the top stands in");
  }

  #[test]
  fn r229_trial_spawner_and_vault_take_their_resting_files() {
    let content = Content::get();
    let items = vec![
      ("trial_spawner_top_inactive.png".to_string(), solid(RED)),
      ("trial_spawner_side_inactive.png".to_string(), solid(GREEN)),
      ("trial_spawner_bottom.png".to_string(), solid(BLUE)),
      ("vault_top.png".to_string(), solid(RED)),
      ("vault_side_off.png".to_string(), solid(GREEN)),
      ("vault_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let spawner = content.blocks.id(BlockKind::TrialSpawner).index();
    let vault = content.blocks.id(BlockKind::Vault).index();
    for (block, name) in [(spawner, "trial spawner"), (vault, "vault")] {
      let base = block * ROLES_PER_BLOCK;
      assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "{name} top");
      assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "{name} side");
      assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "{name} end");
    }
  }

  #[test]
  fn r232_a_beehive_takes_its_front_side_end_and_honey_files() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    let items = vec![
      ("beehive_front.png".to_string(), solid(RED)),
      ("beehive_side.png".to_string(), solid(GREEN)),
      ("beehive_end.png".to_string(), solid(BLUE)),
      ("beehive_front_honey.png".to_string(), solid(YELLOW)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let hive = content.blocks.id(BlockKind::Beehive).index();
    let base = hive * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_FRONT), RED), "the front");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), BLUE), "the top");
    assert!(
      all_texels(pack.tile(base + ROLE_BOTTOM), BLUE),
      "the bottom"
    );
    let honey = base + ROLE_FRONT_LIT;
    assert!(all_texels(pack.tile(honey), YELLOW), "the honey front");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("beehive"));
    assert!(!unused, "every beehive file names the block");
  }

  #[test]
  fn r232_a_bee_nest_takes_its_own_six_face_and_honey_files() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    const PURPLE: u32 = 0xFF80_0080;
    let items = vec![
      ("bee_nest_top.png".to_string(), solid(RED)),
      ("bee_nest_bottom.png".to_string(), solid(BLUE)),
      ("bee_nest_side.png".to_string(), solid(GREEN)),
      ("bee_nest_front.png".to_string(), solid(YELLOW)),
      ("bee_nest_front_honey.png".to_string(), solid(PURPLE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let nest = content.blocks.id(BlockKind::BeeNest).index();
    let base = nest * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the top");
    assert!(
      all_texels(pack.tile(base + ROLE_BOTTOM), BLUE),
      "the bottom"
    );
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(
      all_texels(pack.tile(base + ROLE_FRONT), YELLOW),
      "the front"
    );
    let honey = base + ROLE_FRONT_LIT;
    assert!(all_texels(pack.tile(honey), PURPLE), "the honey front");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("bee_nest"));
    assert!(!unused, "every bee nest file names the block");
  }

  #[test]
  fn r233_a_redstone_lamp_takes_its_lit_file_on_every_face() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    let items = vec![
      ("redstone_lamp.png".to_string(), solid(RED)),
      ("redstone_lamp_on.png".to_string(), solid(YELLOW)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let lamp = content.blocks.id(BlockKind::RedstoneLamp).index();
    let base = lamp * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the top");
    assert!(all_texels(pack.tile(base + ROLE_LIT), YELLOW), "the lit");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("redstone"));
    assert!(!unused, "every lamp file names the block");
  }

  #[test]
  fn r303_a_redstone_torch_takes_its_unlit_file_and_its_lit_file_when_lit() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    let items = vec![
      ("redstone_torch.png".to_string(), solid(YELLOW)),
      ("redstone_torch_off.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let torch = content.blocks.id(BlockKind::RedstoneTorch).index();
    let base = torch * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the unlit side");
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the unlit top");
    assert!(all_texels(pack.tile(base + ROLE_LIT), YELLOW), "the lit");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("redstone"));
    assert!(!unused, "every torch file names the block");
  }

  #[test]
  fn r304_a_repeater_takes_its_plain_file_and_its_on_file_when_powered() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    let items = vec![
      ("repeater.png".to_string(), solid(YELLOW)),
      ("repeater_on.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let rep = content.blocks.id(BlockKind::Repeater).index();
    let base = rep * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), YELLOW), "the plain");
    assert!(all_texels(pack.tile(base + ROLE_LIT), RED), "the powered");
    let unused = pack.unmatched().iter().any(|f| f.starts_with("repeater"));
    assert!(!unused, "both repeater files name the block");
  }

  #[test]
  fn r310_a_rail_takes_its_corner_file_and_its_powered_file_when_lit() {
    let content = Content::get();
    const YELLOW: u32 = 0xFFFF_FF00;
    const GOLD: u32 = 0xFFFF_D700;
    let items = vec![
      ("rail.png".to_string(), solid(YELLOW)),
      ("rail_corner.png".to_string(), solid(RED)),
      ("powered_rail.png".to_string(), solid(YELLOW)),
      ("powered_rail_on.png".to_string(), solid(GOLD)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let rail = content.blocks.id(BlockKind::Rail).index();
    let base = rail * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), YELLOW), "the straight");
    let corner = base + ROLE_RAIL_CORNER;
    assert!(all_texels(pack.tile(corner), RED), "the corner picture");
    let powered = content.blocks.id(BlockKind::PoweredRail).index();
    let base = powered * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_LIT), GOLD), "powered on");
    let unused = pack.unmatched().iter().any(|f| f.contains("rail"));
    assert!(!unused, "every rail file names a block (R310)");
  }

  #[test]
  fn r300_redstone_wire_takes_the_dot_picture_on_its_top() {
    let content = Content::get();
    let items = vec![("redstone_dust_dot.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let wire = content.blocks.id(BlockKind::RedstoneWire).index();
    let base = wire * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the dot");
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.starts_with("redstone_dust"));
    assert!(!unused, "the dot file names the wire");
  }

  #[test]
  fn r233_a_lit_lamp_without_its_lit_file_shows_the_side() {
    let content = Content::get();
    let items = vec![("redstone_lamp.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let lamp = content.blocks.id(BlockKind::RedstoneLamp).index();
    let base = lamp * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_LIT), RED), "the lit tile");
  }

  #[test]
  fn r233_a_jukebox_and_a_target_show_their_side_on_the_bottom() {
    let content = Content::get();
    let items = vec![
      ("jukebox_top.png".to_string(), solid(RED)),
      ("jukebox_side.png".to_string(), solid(GREEN)),
      ("target_top.png".to_string(), solid(BLUE)),
      ("target_side.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    for (kind, top) in [(BlockKind::Jukebox, RED), (BlockKind::Target, BLUE)]
    {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      assert!(all_texels(pack.tile(base + ROLE_TOP), top), "{kind:?} top");
      let side = pack.tile(base + ROLE_SIDE);
      assert!(all_texels(side, GREEN), "{kind:?} side");
      let bottom = pack.tile(base + ROLE_BOTTOM);
      assert!(all_texels(bottom, GREEN), "{kind:?} bottom");
    }
  }

  #[test]
  fn r233_a_cartography_table_and_a_grindstone_take_their_listed_files() {
    let content = Content::get();
    let items = vec![
      ("cartography_table_top.png".to_string(), solid(RED)),
      ("cartography_table_side1.png".to_string(), solid(GREEN)),
      ("cartography_table_side2.png".to_string(), solid(BLUE)),
      ("grindstone_pivot.png".to_string(), solid(RED)),
      ("grindstone_round.png".to_string(), solid(GREEN)),
      ("grindstone_side.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let table = content.blocks.id(BlockKind::CartographyTable).index();
    let base = table * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "table top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "table side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), GREEN), "table end");
    let stone = content.blocks.id(BlockKind::Grindstone).index();
    let base = stone * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "stone top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), BLUE), "stone side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "stone end");
    let unused = pack
      .unmatched()
      .iter()
      .any(|f| f.as_str() == "cartography_table_side2.png");
    assert!(unused, "side2 is not drawn (APPROX, R233)");
  }

  #[test]
  fn r233_a_loom_and_a_smithing_table_take_their_front_file() {
    let content = Content::get();
    let items = vec![
      ("loom_front.png".to_string(), solid(RED)),
      ("loom_side.png".to_string(), solid(GREEN)),
      ("smithing_table_front.png".to_string(), solid(BLUE)),
      ("smithing_table_side.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let stations =
      [(BlockKind::Loom, RED), (BlockKind::SmithingTable, BLUE)];
    for (kind, front) in stations {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      assert!(all_texels(pack.tile(base + ROLE_FRONT), front), "{kind:?}");
      assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "{kind:?}");
    }
  }

  #[test]
  fn r234_a_dispenser_takes_its_front_and_vertical_front_files() {
    let content = Content::get();
    let items = vec![
      ("dispenser_front.png".to_string(), solid(RED)),
      ("dispenser_front_vertical.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Dispenser).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_FRONT), RED));
    assert!(all_texels(pack.tile(base + ROLE_FRONT_VERTICAL), BLUE));
    // The pack has no dispenser side or top file, so those stay built-in.
    assert!(pack.tile(base + ROLE_SIDE).is_none());
    assert!(pack.tile(base + ROLE_TOP).is_none());
  }

  #[test]
  fn r234_a_dropper_without_a_vertical_file_shows_its_front_on_top() {
    let content = Content::get();
    let items = vec![("dropper_front.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Dropper).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_FRONT_VERTICAL), RED));
  }

  #[test]
  fn r309_a_piston_takes_its_front_side_and_bottom_and_a_sticky_front() {
    let content = Content::get();
    let items = vec![
      ("piston_top.png".to_string(), solid(RED)),
      ("piston_top_sticky.png".to_string(), solid(WHITE)),
      ("piston_side.png".to_string(), solid(GREEN)),
      ("piston_bottom.png".to_string(), solid(BLUE)),
      ("piston_inner.png".to_string(), solid(WHITE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Piston).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_FRONT), RED), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "the bottom");
    let sticky = content.blocks.id(BlockKind::StickyPiston).index();
    let sticky = sticky * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(sticky + ROLE_FRONT), WHITE), "sticky");
    assert!(all_texels(pack.tile(sticky + ROLE_SIDE), GREEN));
    assert!(all_texels(pack.tile(sticky + ROLE_BOTTOM), BLUE));
    assert!(pack.unmatched().is_empty(), "every piston file is used");
  }

  #[test]
  fn r309_a_piston_head_takes_its_plain_or_sticky_plate_and_its_pole() {
    let content = Content::get();
    let items = vec![
      ("piston_top.png".to_string(), solid(RED)),
      ("piston_top_sticky.png".to_string(), solid(WHITE)),
      ("piston_side.png".to_string(), solid(GREEN)),
      ("piston_bottom.png".to_string(), solid(BLUE)),
      ("piston_inner.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let head = content.blocks.id(BlockKind::PistonHead).index();
    let head = head * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(head + ROLE_TOP), RED), "the plain plate");
    assert!(all_texels(pack.tile(head + ROLE_FRONT), WHITE), "the sticky");
    assert!(all_texels(pack.tile(head + ROLE_SIDE), GREEN), "the sides");
    assert!(all_texels(pack.tile(head + ROLE_BOTTOM), BLUE), "the pole");
  }

  #[test]
  fn r234_an_observer_takes_its_front_side_top_and_side_bottom() {
    let content = Content::get();
    let items = vec![
      ("observer_front.png".to_string(), solid(RED)),
      ("observer_side.png".to_string(), solid(GREEN)),
      ("observer_top.png".to_string(), solid(BLUE)),
      ("observer_back.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Observer).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_FRONT), RED));
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN));
    assert!(all_texels(pack.tile(base + ROLE_TOP), BLUE));
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), GREEN));
    // The back file names a face that is not drawn, so it is listed.
    assert!(pack.unmatched().contains(&"observer_back.png".to_string()));
  }

  #[test]
  fn r244_a_crafter_takes_its_top_bottom_and_north_front_files() {
    let content = Content::get();
    let items = vec![
      ("crafter_top.png".to_string(), solid(RED)),
      ("crafter_bottom.png".to_string(), solid(GREEN)),
      ("crafter_north.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Crafter).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "top file");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), GREEN), "bottom");
    assert!(all_texels(pack.tile(base + ROLE_FRONT), BLUE), "APPROX");
    // The pack has no crafter side file, so the side keeps its built-in
    // look.
    assert!(pack.tile(base + ROLE_SIDE).is_none());
  }

  #[test]
  fn r244_a_crafter_without_its_north_file_has_no_front_tile() {
    let content = Content::get();
    let items = vec![("crafter_top.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Crafter).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(pack.tile(base + ROLE_FRONT).is_none());
    assert!(pack.tile(base + ROLE_FRONT_VERTICAL).is_none());
  }

  #[test]
  fn r244_an_enchanting_table_takes_its_top_side_and_bottom_files() {
    let content = Content::get();
    let items = vec![
      ("enchanting_table_top.png".to_string(), solid(RED)),
      ("enchanting_table_side.png".to_string(), solid(GREEN)),
      ("enchanting_table_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::EnchantingTable).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "top file");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "side file");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "bottom");
  }

  #[test]
  fn r245_a_cauldron_takes_its_side_top_bottom_and_inner_files() {
    let content = Content::get();
    let items = vec![
      ("cauldron_side.png".to_string(), solid(RED)),
      ("cauldron_top.png".to_string(), solid(GREEN)),
      ("cauldron_bottom.png".to_string(), solid(BLUE)),
      ("cauldron_inner.png".to_string(), solid(WHITE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Cauldron).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "side file");
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "top file");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "bottom");
    assert!(
      all_texels(pack.tile(base + ROLE_INNER), WHITE),
      "inner file"
    );
    let stray = pack.unmatched().iter().any(|f| f.starts_with("cauldron"));
    assert!(!stray, "every cauldron file names the block");
  }

  #[test]
  fn r245_a_cauldron_without_its_inner_file_shows_its_side() {
    let content = Content::get();
    let items = vec![("cauldron_side.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Cauldron).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_INNER), RED), "the side");
  }

  #[test]
  fn r245_a_brewing_stand_takes_its_rod_file_and_its_base_file() {
    let content = Content::get();
    let items = vec![
      ("brewing_stand.png".to_string(), solid(RED)),
      ("brewing_stand_base.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::BrewingStand).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the rod");
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the rod top");
    assert!(all_texels(pack.tile(base + ROLE_BASE), GREEN), "the base");
    let stray = pack.unmatched().iter().any(|f| f.starts_with("brewing"));
    assert!(!stray, "every brewing stand file names the block");
  }

  #[test]
  fn r246_a_hopper_takes_its_top_outside_inside_and_bottom_files() {
    let content = Content::get();
    let items = vec![
      ("hopper_top.png".to_string(), solid(RED)),
      ("hopper_outside.png".to_string(), solid(GREEN)),
      ("hopper_inside.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Hopper).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the rim top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), GREEN), "bottom");
    assert!(all_texels(pack.tile(base + ROLE_INNER), BLUE), "the inside");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r246_a_lectern_takes_its_top_sides_front_and_base_files() {
    let content = Content::get();
    let items = vec![
      ("lectern_top.png".to_string(), solid(RED)),
      ("lectern_sides.png".to_string(), solid(GREEN)),
      ("lectern_front.png".to_string(), solid(BLUE)),
      ("lectern_base.png".to_string(), solid(WHITE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Lectern).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the sides");
    assert!(all_texels(pack.tile(base + ROLE_FRONT), BLUE), "the front");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), WHITE), "the base");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r246_a_bell_takes_its_top_side_and_bottom_files() {
    let content = Content::get();
    let items = vec![
      ("bell_top.png".to_string(), solid(RED)),
      ("bell_side.png".to_string(), solid(GREEN)),
      ("bell_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Bell).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "the side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "the bottom");
  }

  #[test]
  fn r237_a_shulker_box_takes_its_own_file_on_top_front_and_side() {
    let content = Content::get();
    let items = vec![("white_shulker_box.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let kind = BlockKind::DyedShulkerBox(DyeColor::White);
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED));
    assert!(all_texels(pack.tile(base + ROLE_FRONT), RED));
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED));
    assert!(pack.unmatched().is_empty());
  }

  #[test]
  fn r235_a_candle_takes_its_plain_file_and_its_lit_file_on_every_face() {
    let content = Content::get();
    let items = vec![
      ("white_candle.png".to_string(), solid(RED)),
      ("white_candle_lit.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let kind = BlockKind::DyedCandle(DyeColor::White);
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM, ROLE_FRONT] {
      assert!(all_texels(pack.tile(base + role), RED), "role {role}");
    }
    assert!(
      all_texels(pack.tile(base + ROLE_LIT), GREEN),
      "the lit tile"
    );
  }

  #[test]
  fn r235_a_candle_without_a_lit_file_shows_its_side_when_lit() {
    let content = Content::get();
    let items = vec![("candle.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::Candle).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_LIT), RED));
  }

  #[test]
  fn r238_a_turtle_egg_takes_its_cracked_files_by_stage() {
    let content = Content::get();
    let items = vec![
      ("turtle_egg.png".to_string(), solid(RED)),
      ("turtle_egg_slightly_cracked.png".to_string(), solid(GREEN)),
      ("turtle_egg_very_cracked.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::TurtleEgg).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "plain side");
    assert!(
      all_texels(pack.tile(base + ROLE_CRACKED_SLIGHT), GREEN),
      "stage 1"
    );
    assert!(
      all_texels(pack.tile(base + ROLE_CRACKED_VERY), BLUE),
      "stage 2"
    );
  }

  #[test]
  fn r238_a_turtle_egg_without_cracked_files_shows_its_side() {
    let content = Content::get();
    let items = vec![("turtle_egg.png".to_string(), solid(RED))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::TurtleEgg).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_CRACKED_SLIGHT), RED));
    assert!(all_texels(pack.tile(base + ROLE_CRACKED_VERY), RED));
  }

  #[test]
  fn r238_a_sea_pickle_and_frogspawn_take_their_own_files() {
    let content = Content::get();
    let items = vec![
      ("sea_pickle.png".to_string(), solid(GREEN)),
      ("frogspawn.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    for (kind, colour) in
      [(BlockKind::SeaPickle, GREEN), (BlockKind::Frogspawn, RED)]
    {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      assert!(all_texels(pack.tile(base + ROLE_SIDE), colour), "{kind:?}");
      assert!(all_texels(pack.tile(base + ROLE_TOP), colour), "{kind:?}");
    }
  }

  #[test]
  fn r376_a_coral_wall_fan_takes_its_fan_file_and_a_plant_its_own() {
    let content = Content::get();
    let items = vec![
      ("tube_coral_fan.png".to_string(), solid(GREEN)),
      ("tube_coral.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let wall = BlockKind::CoralWallFan(CoralKind::Tube);
    let fan = BlockKind::CoralFan(CoralKind::Tube);
    let plant = BlockKind::CoralPlant(CoralKind::Tube);
    for (kind, colour) in [(wall, GREEN), (fan, GREEN), (plant, RED)] {
      let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
      assert!(all_texels(pack.tile(base + ROLE_SIDE), colour), "{kind:?}");
    }
  }

  #[test]
  fn r239_a_chiseled_bookshelf_shows_empty_sides_and_the_occupied_file() {
    let content = Content::get();
    let items = vec![
      ("chiseled_bookshelf_empty.png".to_string(), solid(RED)),
      ("chiseled_bookshelf_occupied.png".to_string(), solid(GREEN)),
      ("chiseled_bookshelf_side.png".to_string(), solid(BLUE)),
      ("chiseled_bookshelf_top.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let shelf = content.blocks.id(BlockKind::ChiseledBookshelf).index();
    let base = shelf * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "empty side");
    assert!(all_texels(pack.tile(base + ROLE_FILLED_SIDE), GREEN), "filled");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "bottom");
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "top");
  }

  #[test]
  fn r239_a_cake_cut_face_takes_the_inside_file_and_the_faces_their_own() {
    let content = Content::get();
    let items = vec![
      ("cake_top.png".to_string(), solid(RED)),
      ("cake_side.png".to_string(), solid(GREEN)),
      ("cake_bottom.png".to_string(), solid(BLUE)),
      ("cake_inner.png".to_string(), solid(RED)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let cake = content.blocks.id(BlockKind::Cake).index();
    let base = cake * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), RED), "top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), GREEN), "side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "bottom");
    assert!(all_texels(pack.tile(base + ROLE_INSIDE), RED), "inside");
  }

  #[test]
  fn r239_a_flower_pot_takes_its_plain_file_on_every_face() {
    let content = Content::get();
    let items = vec![("flower_pot.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let pot = content.blocks.id(BlockKind::FlowerPot).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(pot * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, GREEN), "pot role {role}");
    }
  }

  #[test]
  fn r243_an_anvil_takes_its_top_file_and_the_anvil_file_on_the_rest() {
    let content = Content::get();
    let items = vec![
      ("anvil.png".to_string(), solid(RED)),
      ("anvil_top.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let anvil = content.blocks.id(BlockKind::Anvil).index();
    let base = anvil * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_TOP), GREEN), "the top");
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "the side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), RED), "the bottom");
    assert!(pack.unmatched().is_empty(), "both files name the anvil");
  }

  #[test]
  fn r243_a_chipped_and_a_damaged_anvil_take_their_own_tops() {
    let content = Content::get();
    let items = vec![
      ("anvil.png".to_string(), solid(RED)),
      ("chipped_anvil_top.png".to_string(), solid(GREEN)),
      ("damaged_anvil_top.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let chipped = content.blocks.id(BlockKind::ChippedAnvil).index();
    let damaged = content.blocks.id(BlockKind::DamagedAnvil).index();
    let top = |index: usize| pack.tile(index * ROLES_PER_BLOCK + ROLE_TOP);
    let side = |index: usize| pack.tile(index * ROLES_PER_BLOCK + ROLE_SIDE);
    assert!(all_texels(top(chipped), GREEN), "the chipped top");
    assert!(all_texels(top(damaged), BLUE), "the damaged top");
    assert!(all_texels(side(chipped), RED), "the chipped side");
    assert!(all_texels(side(damaged), RED), "the damaged side");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r250_each_speleothem_state_takes_its_own_picture() {
    let content = Content::get();
    let colours = [
      0xFF10_0000,
      0xFF20_0000,
      0xFF30_0000,
      0xFF40_0000,
      0xFF50_0000,
      0xFF60_0000,
      0xFF70_0000,
      0xFF80_0000,
      0xFF90_0000,
      0xFFA0_0000,
    ];
    let names = [
      "up_tip_merge",
      "up_tip",
      "up_frustum",
      "up_middle",
      "up_base",
      "down_tip_merge",
      "down_tip",
      "down_frustum",
      "down_middle",
      "down_base",
    ];
    let mut items = Vec::new();
    for (name, colour) in names.iter().zip(colours) {
      items.push((format!("pointed_dripstone_{name}.png"), solid(colour)));
    }
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let block = content.blocks.id(BlockKind::PointedDripstone).index();
    for direction in 0..2 {
      for thickness in 0..5 {
        let role = ROLE_SPELEOTHEM_FIRST + direction * 5 + thickness;
        let tile = pack.tile(block * ROLES_PER_BLOCK + role);
        let colour = colours[direction * 5 + thickness];
        let name = names[direction * 5 + thickness];
        assert!(all_texels(tile, colour), "{name}");
      }
    }
    // The plain roles show the default state, tip up (R250).
    let up_tip = colours[1];
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(block * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, up_tip), "the default role {role}");
    }
    assert!(pack.unmatched().is_empty(), "every file names a state");
  }

  #[test]
  fn r250_a_sulfur_spike_without_its_pictures_keeps_no_tile() {
    let content = Content::get();
    let pack = TexturePack::from_files(content, Vec::new(), Vec::new())
      .expect("loads");
    let spike = content.blocks.id(BlockKind::SulfurSpike).index();
    for role in ROLE_SPELEOTHEM_FIRST..ROLE_SPELEOTHEM_FIRST + 10 {
      assert!(pack.tile(spike * ROLES_PER_BLOCK + role).is_none());
    }
  }

  #[test]
  fn r250_potent_sulfur_takes_its_one_picture_on_every_face() {
    let content = Content::get();
    let items = vec![("potent_sulfur.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let potent = content.blocks.id(BlockKind::PotentSulfur).index();
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      let tile = pack.tile(potent * ROLES_PER_BLOCK + role);
      assert!(all_texels(tile, GREEN), "potent sulfur role {role}");
    }
    assert!(pack.unmatched().is_empty(), "the file names the block");
  }

  #[test]
  fn r260_a_dyed_candle_cake_takes_the_cake_faces_and_its_candle_on_top() {
    const YELLOW: u32 = 0xFFFF_FF00;
    let content = Content::get();
    let items = vec![
      ("cake_side.png".to_string(), solid(RED)),
      ("cake_bottom.png".to_string(), solid(BLUE)),
      ("white_candle.png".to_string(), solid(GREEN)),
      ("white_candle_lit.png".to_string(), solid(YELLOW)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let kind = BlockKind::DyedCandleCake(DyeColor::White);
    let base = content.blocks.id(kind).index() * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_SIDE), RED), "cake side");
    assert!(all_texels(pack.tile(base + ROLE_BOTTOM), BLUE), "cake bottom");
    assert!(all_texels(pack.tile(base + ROLE_INNER), GREEN), "the candle");
    assert!(all_texels(pack.tile(base + ROLE_LIT), YELLOW), "lit candle");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r260_a_candle_cake_without_its_lit_file_shows_its_side_when_lit() {
    let content = Content::get();
    let items = vec![
      ("cake_side.png".to_string(), solid(RED)),
      ("candle.png".to_string(), solid(GREEN)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let base = content.blocks.id(BlockKind::CandleCake).index();
    let base = base * ROLES_PER_BLOCK;
    assert!(all_texels(pack.tile(base + ROLE_INNER), GREEN), "the candle");
    assert!(all_texels(pack.tile(base + ROLE_LIT), RED), "no lit file");
  }

  /// The block of a stronghold kind, as the index of its first tile.
  fn base_of(content: &Content, kind: BlockKind) -> usize {
    content.blocks.id(kind).index() * ROLES_PER_BLOCK
  }

  #[test]
  fn r528_the_warded_blocks_look_as_their_ordinary_counterparts() {
    let content = Content::get();
    let items = vec![
      ("stone_bricks.png".to_string(), solid(RED)),
      ("mossy_stone_bricks.png".to_string(), solid(GREEN)),
      ("cracked_stone_bricks.png".to_string(), solid(BLUE)),
      ("deepslate_bricks.png".to_string(), solid(WHITE)),
      ("cracked_deepslate_bricks.png".to_string(), solid(0xFF80_8000)),
      ("obsidian.png".to_string(), solid(0xFF00_8080)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let pairs = [
      (BlockKind::WardedStoneBricks, RED),
      (BlockKind::WardedStoneBrickStairs, RED),
      (BlockKind::WardedMossyStoneBricks, GREEN),
      (BlockKind::WardedCrackedStoneBricks, BLUE),
      (BlockKind::WardedDeepslateBricks, WHITE),
      (BlockKind::WardedDeepslateBrickStairs, WHITE),
      (BlockKind::WardedCrackedDeepslateBricks, 0xFF80_8000),
      (BlockKind::WardedObsidian, 0xFF00_8080),
    ];
    for (kind, colour) in pairs {
      let base = base_of(content, kind);
      for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        let tile = pack.tile(base + role);
        assert!(all_texels(tile, colour), "{kind:?} role {role}");
      }
    }
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r528_the_grate_ward_brazier_pedestals_and_chest_take_their_files() {
    let content = Content::get();
    let items = vec![
      ("copper_grate.png".to_string(), solid(RED)),
      ("purple_stained_glass.png".to_string(), solid(GREEN)),
      ("netherite_block.png".to_string(), solid(BLUE)),
      ("shroomlight.png".to_string(), solid(WHITE)),
      ("quartz_block_side.png".to_string(), solid(RED)),
      ("quartz_block_top.png".to_string(), solid(GREEN)),
      ("chiseled_quartz_block.png".to_string(), solid(BLUE)),
      ("chiseled_quartz_block_top.png".to_string(), solid(WHITE)),
      ("barrel_side.png".to_string(), solid(RED)),
      ("barrel_top.png".to_string(), solid(GREEN)),
      ("barrel_bottom.png".to_string(), solid(BLUE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let tile = |kind: BlockKind, role: usize| {
      pack.tile(base_of(content, kind) + role)
    };
    assert!(all_texels(tile(BlockKind::WardedGrate, ROLE_SIDE), RED));
    assert!(all_texels(tile(BlockKind::Ward, ROLE_SIDE), GREEN));
    let brazier = BlockKind::Brazier;
    assert!(all_texels(tile(brazier, ROLE_SIDE), BLUE), "unlit bowl");
    assert!(all_texels(tile(brazier, ROLE_LIT), WHITE), "lit bowl");
    let pedestal = BlockKind::Pedestal;
    assert!(all_texels(tile(pedestal, ROLE_SIDE), RED), "quartz side");
    assert!(all_texels(tile(pedestal, ROLE_TOP), GREEN), "quartz top");
    let keystone = BlockKind::KeystonePedestal;
    assert!(all_texels(tile(keystone, ROLE_SIDE), BLUE), "chiseled side");
    assert!(all_texels(tile(keystone, ROLE_TOP), WHITE), "chiseled top");
    let chest = BlockKind::ProvisionChest;
    assert!(all_texels(tile(chest, ROLE_SIDE), RED), "barrel side");
    assert!(all_texels(tile(chest, ROLE_TOP), GREEN), "barrel top");
    assert!(all_texels(tile(chest, ROLE_BOTTOM), BLUE), "barrel bottom");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r531_the_warded_lamp_takes_the_redstone_lamp_files() {
    let content = Content::get();
    let items = vec![
      ("redstone_lamp.png".to_string(), solid(RED)),
      ("redstone_lamp_on.png".to_string(), solid(WHITE)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let tile = |role: usize| {
      pack.tile(base_of(content, BlockKind::WardedLamp) + role)
    };
    assert!(all_texels(tile(ROLE_SIDE), RED), "unlit lamp");
    assert!(all_texels(tile(ROLE_LIT), WHITE), "lit lamp");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r679_a_catalyst_takes_the_pictures_of_its_bloom() {
    let content = Content::get();
    let base = base_of(content, BlockKind::SculkCatalyst);
    let rest = vec![
      ("sculk_catalyst_top.png".to_string(), solid(RED)),
      ("sculk_catalyst_side.png".to_string(), solid(GREEN)),
      ("sculk_catalyst_bottom.png".to_string(), solid(GREEN)),
    ];
    let mut all = rest.clone();
    all.push(("sculk_catalyst_top_bloom.png".to_string(), solid(BLUE)));
    all.push(("sculk_catalyst_side_bloom.png".to_string(), solid(WHITE)));
    let pack =
      TexturePack::from_files(content, all, Vec::new()).expect("loads");
    let tile = |role: usize| pack.tile(base + role);
    assert!(all_texels(tile(ROLE_TOP), RED), "its top at rest");
    assert!(all_texels(tile(ROLE_SIDE), GREEN), "its side at rest");
    assert!(all_texels(tile(ROLE_TOP_FILLED), BLUE), "its top in bloom");
    assert!(all_texels(tile(ROLE_LIT), WHITE), "its side in bloom");
    assert!(pack.unmatched().is_empty(), "every file names a block");
    // A pack without the two shows it as it is at rest.
    let pack =
      TexturePack::from_files(content, rest, Vec::new()).expect("loads");
    assert!(all_texels(pack.tile(base + ROLE_TOP_FILLED), RED));
    assert!(all_texels(pack.tile(base + ROLE_LIT), GREEN));
  }

  #[test]
  fn r600_the_blocks_of_the_great_ship_take_the_files_of_the_design() {
    let content = Content::get();
    let brown = 0xFF80_8000;
    let items = vec![
      ("amethyst_block.png".to_string(), solid(RED)),
      ("pearlescent_froglight_side.png".to_string(), solid(WHITE)),
      ("loom_front.png".to_string(), solid(GREEN)),
      ("purpur_pillar_side.png".to_string(), solid(BLUE)),
      ("gold_block.png".to_string(), solid(GREEN)),
      ("stripped_cherry_log.png".to_string(), solid(brown)),
    ];
    let pack =
      TexturePack::from_files(content, items, Vec::new()).expect("loads");
    let tile = |kind: BlockKind, role: usize| {
      pack.tile(base_of(content, kind) + role)
    };
    let lamp = BlockKind::ShipLamp;
    for role in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
      assert!(all_texels(tile(lamp, role), RED), "a dark lamp, {role}");
    }
    assert!(all_texels(tile(lamp, ROLE_LIT), WHITE), "a lit lamp");
    let loom = BlockKind::WingLoom;
    assert!(all_texels(tile(loom, ROLE_FRONT), GREEN), "its front");
    assert!(all_texels(tile(loom, ROLE_FRONT_LIT), GREEN), "at work too");
    assert!(all_texels(tile(loom, ROLE_SIDE), BLUE), "its sides");
    assert!(all_texels(tile(loom, ROLE_TOP), RED), "its dark top");
    assert!(all_texels(tile(loom, ROLE_TOP_FILLED), WHITE), "its lit top");
    let mount = BlockKind::WingMount;
    assert!(all_texels(tile(mount, ROLE_SIDE), GREEN), "the hook");
    assert!(all_texels(tile(BlockKind::Helm, ROLE_SIDE), brown), "a helm");
    assert!(pack.unmatched().is_empty(), "every file names a block");
  }

  #[test]
  fn r528_the_ender_compass_takes_the_first_compass_picture() {
    let content = Content::get();
    let item = content.items.id(ItemKind::EnderCompass);
    let items = vec![("compass_00.png".to_string(), solid(GREEN))];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(all_texels(pack.sprite(item), GREEN));
    assert!(pack.item_unmatched().is_empty());
  }

  /// The block files and the item files that the aliases of R528, R531 and
  /// R600 name, as `(folder, file)` pairs. Both default packs must hold
  /// every one.
  const R528_FILES: [(&str, &str); 28] = [
    ("block", "stone_bricks.png"),
    ("block", "mossy_stone_bricks.png"),
    ("block", "cracked_stone_bricks.png"),
    ("block", "deepslate_bricks.png"),
    ("block", "cracked_deepslate_bricks.png"),
    ("block", "obsidian.png"),
    ("block", "copper_grate.png"),
    ("block", "purple_stained_glass.png"),
    ("block", "netherite_block.png"),
    ("block", "shroomlight.png"),
    ("block", "quartz_block_side.png"),
    ("block", "quartz_block_top.png"),
    ("block", "quartz_block_bottom.png"),
    ("block", "chiseled_quartz_block.png"),
    ("block", "chiseled_quartz_block_top.png"),
    ("block", "barrel_side.png"),
    ("block", "barrel_top.png"),
    ("block", "barrel_bottom.png"),
    ("block", "redstone_lamp.png"),
    ("block", "redstone_lamp_on.png"),
    ("item", "compass_00.png"),
    ("block", "amethyst_block.png"),
    ("block", "pearlescent_froglight_side.png"),
    ("block", "loom_front.png"),
    ("block", "purpur_pillar_side.png"),
    ("block", "gold_block.png"),
    ("block", "stripped_cherry_log.png"),
    ("item", "written_book.png"),
  ];

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r528_both_default_packs_hold_every_file_the_new_rows_alias() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../textures");
    for pack in ["Faithful 32x - 26.3", "chill-pack"] {
      for (folder, file) in R528_FILES {
        let path = root
          .join(pack)
          .join("assets/minecraft/textures")
          .join(folder)
          .join(file);
        assert!(path.is_file(), "{} is missing", path.display());
      }
    }
  }

  /// Writes `bytes` as the file `name` of the block folder of the pack
  /// folder `dir` (R564).
  fn add_block_file(dir: &std::path::Path, name: &str, bytes: &[u8]) {
    let folder = dir.join(BLOCK_FOLDER);
    fs::create_dir_all(&folder).expect("make the block folder");
    fs::write(folder.join(name), bytes).expect("write the block file");
  }

  /// Loads the one pack in the folder `dir` and removes the folder (R564).
  fn load_and_clear(
    dir: &std::path::Path,
  ) -> Result<TexturePack, TexturePackError> {
    let stack =
      ResourcePackStack::new(vec![dir.to_path_buf()]).expect("a pack");
    let loaded = TexturePack::load(&stack, Content::get());
    fs::remove_dir_all(dir).expect("remove the pack folder");
    loaded
  }

  #[test]
  fn r564_the_flow_strip_of_a_pack_of_64_texels_loads() {
    let content = Content::get();
    // 32 flow frames of 128 texels: Faithful's strip at twice its size.
    let data = rgba(BLUE, 128 * 4096);
    let strip = encode_png(128, 4096, png::ColorType::Rgba, &data);
    let files = vec![(WATER_FLOW.to_string(), strip)];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let water = content.blocks.id(BlockKind::Water).index();
    let side = pack.tile(water * ROLES_PER_BLOCK + ROLE_SIDE);
    assert!(all_texels(side, BLUE));
  }

  #[test]
  fn r564_a_strip_that_no_block_uses_cannot_stop_the_load() {
    // 48 by 96 texels is no strip that the loader reads.
    let dir = pack_with(
      "unused_strip",
      &[("assets/minecraft/textures/block/extra_overlay.png", 48, 96)],
    );
    let meta = br#"{"animation": {}}"#;
    add_block_file(&dir, "extra_overlay.png.mcmeta", meta);
    let pack = load_and_clear(&dir).expect("the pack loads");
    assert_eq!(pack.unmatched(), ["extra_overlay.png".to_string()]);
    assert!(pack.moving().is_empty());
  }

  #[test]
  fn r564_a_still_tile_like_a_first_frame_does_not_move() {
    let content = Content::get();
    // The strip of Sculk starts with the picture that the bottom of the
    // Sculk Sensor shows, as it does in the Faithful pack.
    let mut data = rgba(RED, 256);
    data.extend(rgba(GREEN, 256));
    let strip = encode_png(16, 32, png::ColorType::Rgba, &data);
    let dir = pack_with("still_twin", &[]);
    add_block_file(&dir, "sculk.png", &strip);
    add_block_file(&dir, "sculk.png.mcmeta", br#"{"animation": {}}"#);
    add_block_file(&dir, "sculk_sensor_bottom.png", &solid(RED));
    let pack = load_and_clear(&dir).expect("the pack loads");
    let mut atlas =
      crate::texture_atlas::TextureAtlas::with_pack(content, &pack);
    let bottom = |kind: BlockKind| {
      TextureId::for_face(content.blocks.id(kind), Direction::Down, None)
    };
    let sculk = bottom(BlockKind::Sculk);
    let sensor = bottom(BlockKind::SculkSensor);
    assert_eq!(atlas.texel(sculk, 0, 0), RED);
    assert_eq!(atlas.texel(sensor, 0, 0), RED);
    // A frame lasts one tick, so the second frame shows after 1.5 ticks.
    let changed = atlas.animate(0.075);
    assert!(changed.contains(&atlas.tile_origin(sculk)));
    assert!(!changed.contains(&atlas.tile_origin(sensor)));
    assert_eq!(atlas.texel(sculk, 0, 0), GREEN);
    assert_eq!(atlas.texel(sensor, 0, 0), RED, "a still picture moves");
  }

  #[test]
  fn r615_the_files_of_a_pack_win_over_the_made_pictures() {
    let content = Content::get();
    let dir = pack_with("joined_glass", &[]);
    add_block_file(&dir, "glass.png", &solid(BLUE));
    let folder = dir.join("assets/minecraft/optifine/ctm/glass/glass");
    fs::create_dir_all(&folder).expect("make the folder of the glass");
    let rules = "matchBlocks=glass\nmethod=ctm\ntiles=0-46";
    fs::write(folder.join("glass.properties"), rules).expect("the rules");
    for number in 0..47 {
      let colour = if number == 26 { GREEN } else { RED };
      fs::write(folder.join(format!("{number}.png")), solid(colour))
        .expect("write a picture");
    }
    let pack = load_and_clear(&dir).expect("the pack loads");
    assert!(pack.glass(1).is_none(), "no other glass is there");
    let atlas =
      crate::texture_atlas::TextureAtlas::with_pack(content, &pack);
    let block = content.blocks.id(BlockKind::Glass);
    let first = atlas.glass(block).expect("clear glass").index();
    let texel = |tile: TextureId| atlas.texel(tile, 0, 0);
    assert_eq!(texel(TextureId::from_index(first)), RED);
    assert_eq!(texel(TextureId::from_index(first + 26)), GREEN);
    // An icon, a block in the hand and a dropped one show this tile.
    let single = TextureId::for_face(block, Direction::North, None);
    assert_eq!(texel(single), BLUE);
  }

  #[test]
  fn r564_sheets_of_another_layout_keep_the_built_in_art() {
    let content = Content::get();
    let orb = format!("{MOB_FOLDER}/experience/experience_orb.png");
    let shield = format!("{MOB_FOLDER}/shield/shield_base_nopattern.png");
    let dir = pack_with(
      "odd_sheets",
      &[
        (BANNER_SHEET, 16, 16),
        (orb.as_str(), 64, 16),
        (shield.as_str(), 128, 32),
      ],
    );
    let pack = load_and_clear(&dir).expect("the pack loads");
    let banner = content.blocks.id(BlockKind::Banner(DyeColor::Red)).index();
    assert!(pack.tile(banner * ROLES_PER_BLOCK + ROLE_SIDE).is_none());
    // The orb is the second small entity of `ENTITY_PARTS`.
    assert!(pack.entity_tile(1).is_none());
    assert!(pack.sprite(content.items.id(ItemKind::Shield)).is_none());
    assert!(pack.shield().is_none(), "nor the shield in the hand (R650)");
    assert_eq!(pack.arms_looks(), &ArmsLooks::default(), "R652");
  }

  #[test]
  fn r652_the_sheets_of_banners_and_their_patterns_are_taken() {
    let field = format!("{MOB_FOLDER}/banner/{FIELD_FILE}.png");
    let chief = BannerPattern::Chief.file();
    let chief = format!("{MOB_FOLDER}/banner/{chief}.png");
    let dir = pack_with(
      "banner_sheets",
      &[
        (BANNER_SHEET, 128, 128),
        (field.as_str(), 128, 128),
        (chief.as_str(), 64, 64),
      ],
    );
    let pack = load_and_clear(&dir).expect("the pack loads");
    let looks = pack.arms_looks();
    assert_eq!(looks.sheet.width(), 128);
    assert_eq!(looks.cloth.size(), (84, 82), "two texels to a unit");
    assert_eq!(looks.plate, ArmsLooks::default().plate, "our own shield");
    assert_ne!(looks.cloth, ArmsLooks::default().cloth);
  }

  #[test]
  fn r650_the_sheet_of_a_shield_is_taken_when_it_is_one() {
    let sheet = crate::shield_model::plain_shield();
    let texels: Vec<u8> = (0..sheet.width() * sheet.height())
      .flat_map(|i| {
        let argb = sheet.texel(i % sheet.width(), i / sheet.width());
        let [a, r, g, b] = argb.to_be_bytes();
        [r, g, b, a]
      })
      .collect();
    let (width, height) = (sheet.width(), sheet.height());
    let png = encode_png(width, height, png::ColorType::Rgba, &texels);
    let dir = pack_with("shield_sheet", &[]);
    let file = dir.join(SHIELD_PICTURE);
    let folder = file.parent().expect("a file lies in a folder");
    fs::create_dir_all(folder).expect("make the shield folder");
    fs::write(&file, png).expect("write the sheet");
    let pack = load_and_clear(&dir).expect("the pack loads");
    let taken = pack.shield().expect("a sheet of the shield's layout");
    assert_eq!(taken.texels(), sheet.texels());
  }

  #[test]
  fn r564_crop_and_destroy_strips_move() {
    let content = Content::get();
    let mut data = rgba(RED, 256);
    data.extend(rgba(GREEN, 256));
    let strip = encode_png(16, 32, png::ColorType::Rgba, &data);
    let meta = br#"{"animation": {}}"#;
    let dir = pack_with("stage_strips", &[]);
    for name in ["wheat_stage0.png", "destroy_stage_3.png"] {
      add_block_file(&dir, name, &strip);
      add_block_file(&dir, &format!("{name}.mcmeta"), meta);
    }
    // A still picture that looks like the first frame of the strips.
    add_block_file(&dir, "carrots_stage0.png", &solid(RED));
    let pack = load_and_clear(&dir).expect("the pack loads");
    let mut atlas =
      crate::texture_atlas::TextureAtlas::with_pack(content, &pack);
    let wheat = atlas.crop_stage_tile(CropKind::Wheat, 7);
    let carrots = atlas.crop_stage_tile(CropKind::Carrots, 0);
    let crack = atlas.destroy_tile(3);
    for tile in [wheat, carrots, crack] {
      assert_eq!(atlas.texel(tile, 0, 0), RED);
    }
    // A frame lasts one tick, so the second frame shows after 1.5 ticks.
    atlas.animate(0.075);
    assert_eq!(atlas.texel(wheat, 0, 0), GREEN);
    assert_eq!(atlas.texel(crack, 0, 0), GREEN);
    assert_eq!(atlas.texel(carrots, 0, 0), RED, "a still picture moves");
  }

  #[test]
  fn r564_a_wool_sheet_of_no_layout_leaves_the_wool_plain() {
    // Too low for its width, no whole multiple of 64 wide, and a blank.
    let odd = [
      ("low_wool", 128, 32),
      ("wide_wool", 96, 48),
      ("no_wool", 1, 1),
    ];
    for (name, width, height) in odd {
      let dir = pack_with(name, &[(WOOL_SHEET, width, height)]);
      let pack = load_and_clear(&dir).expect("the pack loads");
      assert!(pack.wool().is_none(), "wool of {width} by {height}");
    }
    let dir = pack_with("double_wool", &[(WOOL_SHEET, 128, 64)]);
    let pack = load_and_clear(&dir).expect("the pack loads");
    assert_eq!(pack.wool().map(PackImage::width), Some(128));
  }

  #[test]
  fn r565_the_leather_icons_are_brown_and_keep_their_light_pictures() {
    use crate::look_tiles::{leather_look, stitches_look, trim_look};
    let content = Content::get();
    let items: PackFiles = vec![
      ("leather_boots.png".to_string(), solid(WHITE)),
      ("leather_helmet.png".to_string(), solid(WHITE)),
      ("leather_helmet_overlay.png".to_string(), solid(GREEN)),
      ("helmet_trim.png".to_string(), solid(WHITE)),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), items).expect("loads");
    assert!(pack.item_unmatched().is_empty(), "the files are used");
    let sprite = |piece: ArmorPiece| {
      let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
      pack.sprite(content.items.id(kind))
    };
    let (boots, helmet) = (ArmorPiece::Boots, ArmorPiece::Helmet);
    assert!(all_texels(sprite(boots), 0xFF_A0_65_40), "undyed is brown");
    assert!(all_texels(sprite(helmet), GREEN), "under its stitches");
    assert!(all_texels(pack.look_tile(leather_look(boots)), WHITE));
    assert!(pack.look_tile(stitches_look(boots)).is_none());
    assert!(all_texels(pack.look_tile(stitches_look(helmet)), GREEN));
    assert!(all_texels(pack.look_tile(trim_look(helmet)), WHITE));
    assert!(pack.look_tile(trim_look(boots)).is_none());
  }

  /// A pack folder `name` in the temp directory with a picture of one
  /// colour for each `(path, size, colour)`, the path under the textures
  /// folder and the size as (width, height).
  fn colour_pack(
    name: &str,
    pictures: &[(&str, (u32, u32), u32)],
  ) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_colour_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    for &(path, (width, height), colour) in pictures {
      let file = dir.join("assets/minecraft/textures").join(path);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the picture folder");
      let data = rgba(colour, (width * height) as usize);
      let png = encode_png(width, height, png::ColorType::Rgba, &data);
      fs::write(&file, png).expect("write the picture");
    }
    dir
  }

  /// The pack of the stack of `dirs`, highest first, which are removed.
  fn loaded_from(dirs: &[PathBuf]) -> TexturePack {
    let stack = ResourcePackStack::new(dirs.to_vec()).expect("the packs");
    let loaded = TexturePack::load(&stack, Content::get());
    for dir in dirs {
      fs::remove_dir_all(dir).expect("remove the pack folder");
    }
    loaded.expect("the stack loads")
  }

  #[test]
  fn r565_the_stitches_of_another_pack_are_not_sewn_on() {
    use crate::look_tiles::stitches_look;
    let icon = (16, 16);
    let sheet = (64, 32);
    // The first pack has a coat without stitches, and the second one has
    // stitches for its own coat, which would hide that of the first.
    let first = colour_pack(
      "coat_first",
      &[
        ("item/leather_chestplate.png", icon, WHITE),
        ("entity/equipment/humanoid/leather.png", sheet, WHITE),
      ],
    );
    let second = colour_pack(
      "coat_second",
      &[
        ("item/leather_chestplate.png", icon, WHITE),
        ("item/leather_chestplate_overlay.png", icon, BLUE),
        ("item/leather_boots.png", icon, WHITE),
        ("item/leather_boots_overlay.png", icon, BLUE),
        ("entity/equipment/humanoid/leather.png", sheet, WHITE),
        ("entity/equipment/humanoid/leather_overlay.png", sheet, BLUE),
      ],
    );
    let pack = loaded_from(&[first, second]);
    let content = Content::get();
    let sprite = |piece: ArmorPiece| {
      let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
      pack.sprite(content.items.id(kind))
    };
    let (chest, boots) = (ArmorPiece::Chestplate, ArmorPiece::Boots);
    assert!(all_texels(sprite(chest), 0xFF_A0_65_40), "its own coat");
    assert!(pack.look_tile(stitches_look(chest)).is_none());
    assert!(all_texels(sprite(boots), BLUE), "both from the second pack");
    assert!(pack.look_tile(stitches_look(boots)).is_some());
    let looks = pack.armour_looks();
    assert!(looks.picture(SkinKey::Leather(chest)).is_some());
    assert!(looks.picture(SkinKey::Stitches(chest)).is_none());
  }

  #[test]
  fn r566_a_pack_gives_worn_leather_and_the_trims_of_its_folders() {
    let sheet = (64, 32);
    let grey = 0xFF80_8080;
    let dir = colour_pack(
      "trims",
      &[
        ("entity/equipment/humanoid/leather.png", sheet, WHITE),
        ("trims/entity/humanoid/coast.png", sheet, grey),
        ("trims/entity/humanoid_leggings/dune.png", sheet, WHITE),
        ("trims/entity/humanoid/eye.png", (8, 8), WHITE),
        ("trims/items/boots_trim.png", (16, 16), WHITE),
      ],
    );
    let pack = loaded_from(&[dir]);
    let helmet = ArmorPiece::Helmet;
    // The undyed sheet is brown, and the light one is kept for the dyes.
    let worn = pack.armour().iter().find(|(key, _)| {
      *key == (helmet, ArmorMaterial::Leather)
    });
    let texel = worn.map(|(_, picture)| picture.texel(8, 8));
    assert_eq!(texel, Some(0xFF_A0_65_40));
    let looks = pack.armour_looks();
    let shown = |key: SkinKey| looks.picture(key).map(|p| p.texel(8, 8));
    assert_eq!(shown(SkinKey::Leather(helmet)), Some(WHITE));
    // The trim is in the shades of a ramp, in the layout of a skin.
    let shade = trim_shades(&[grey])[0];
    let coast = SkinKey::Trim(helmet, TrimPattern::Coast);
    assert_eq!(shown(coast), Some(shade));
    let picture = looks.picture(coast).expect("the trim of the helmet");
    assert_eq!((picture.width(), picture.height()), (64, 64));
    // Leggings have their own folder, and a sheet of no armour is no trim.
    let (legs, dune) = (ArmorPiece::Leggings, TrimPattern::Dune);
    assert!(looks.picture(SkinKey::Trim(legs, dune)).is_some());
    assert!(looks.picture(SkinKey::Trim(helmet, dune)).is_none());
    let eye = SkinKey::Trim(helmet, TrimPattern::Eye);
    assert!(looks.picture(eye).is_none());
    let boots = crate::look_tiles::trim_look(ArmorPiece::Boots);
    assert!(all_texels(pack.look_tile(boots), WHITE), "the icon's trim");
  }

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r566_both_default_packs_hold_a_picture_of_every_trim() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../textures");
    for name in ["Faithful 32x - 26.3", "chill-pack"] {
      let pack = root.join(name);
      for piece in ArmorPiece::ALL {
        for pattern in TrimPattern::ALL {
          let file = pack.join(trim_file(piece, pattern));
          assert!(file.is_file(), "{} is missing", file.display());
        }
        let icon = TRIM_FILES[piece.index()];
        let file = pack.join(TRIM_ICON_FOLDER).join(icon);
        assert!(file.is_file(), "{} is missing", file.display());
      }
    }
  }
}
