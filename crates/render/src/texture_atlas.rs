//! TextureAtlas: the tiles of every block and item packed into one sheet,
//! from the resource packs or drawn by the game itself (Spec 13.2.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::ops::RangeInclusive;

use haiku_content::{
  BlockId, BlockKind, Content, CopperStage, CoralKind, CropKind, DyeColor,
  ItemId, ItemKind, LeafType, MineralKind, OreKind, RockKind, SmallFlower,
  StatusEffect, TallFlower, WoodType,
};
use haiku_core::{mix64, Direction};

use crate::compass_art::compass_texels;
use crate::compass_needle::{COMPASS_TILES, NEEDLE_FRAMES};
use crate::gate_art::gate_texels;
use crate::glass_art::{
  glass_kinds, joined_pictures, pane_edge, GLASS_SETS, GLASS_SET_TILES,
};
use crate::gui_skin::GuiSkin;
use crate::item_model::ItemModel;
use crate::look_tiles::{look_model, LOOK_TILES};
use crate::moving_tile::MovingTile;
use crate::pack_image::PackImage;
use crate::sheet_builder::{put_slot, slot_origin, SheetBuilder};
use crate::tally_tiles::{TallyTiles, TALLY_TILES};
use crate::texture_id::{
  TextureId, ROLES_PER_BLOCK, ROLE_BASE, ROLE_CRACKED_SLIGHT,
  ROLE_CRACKED_VERY, ROLE_FILLED_SIDE, ROLE_FRONT, ROLE_FRONT_LIT,
  ROLE_FRONT_VERTICAL, ROLE_INNER, ROLE_INSIDE, ROLE_LID_FRONT,
  ROLE_LID_SIDE, ROLE_LIT, ROLE_SIDE, ROLE_TOP, ROLE_TOP_FILLED,
};
use crate::texture_pack::TexturePack;
use crate::texture_pack_image::average;
use crate::textured_items::is_box_model;
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Side of one tile in texels: the size of the Faithful pack's pictures
/// (R556; 16 until then).
pub const TILE_SIDE: u32 = 32;

/// Side of the game's own tile pictures, in their texels (architecture
/// section 8). Each of their texels covers a square of the tile.
const ART_SIDE: u32 = 16;

/// Slots in one row of the sheet (own layout value, R122). Common GPUs
/// refuse a texture side of 8192 texels or more (R450). At 64 slots of 32
/// texels the sheet is 2048 texels wide, and tiles with equal pictures
/// share a slot, which keeps it low enough (R556).
pub(crate) const TILES_PER_ROW: usize = 64;

/// Pattern code of a plain tile with speckle (structural, R123).
pub const PAT_PLAIN: u8 = 0;

/// Pattern code of a tile with vertical wood grain (structural, R123).
pub const PAT_GRAIN: u8 = 1;

/// Pattern code of a tile with concentric rings, for log ends (R123).
pub const PAT_RINGS: u8 = 2;

/// Pattern code of a tile with accent spots, for ores (structural, R123).
pub const PAT_SPOTS: u8 = 3;

/// Pattern code of a leaf tile with alpha holes (structural, R123).
pub const PAT_HOLES: u8 = 4;

/// Pattern code of a glass frame with a clear middle (structural, R123).
pub const PAT_PANE: u8 = 5;

/// Pattern code of a water tile with waves (structural, R123).
pub const PAT_WAVE: u8 = 6;

/// Pattern code of a plant silhouette with alpha (structural, R123).
pub const PAT_BLADE: u8 = 7;

/// Pattern code of a brick tile with mortar (structural, R123).
pub const PAT_BRICK: u8 = 8;

/// Pattern code of a grass side with a green top edge (structural, R123).
pub const PAT_GRASS_EDGE: u8 = 9;

/// Pattern code of the Nether Portal's swirl, which moves with time (R254).
pub const PAT_PORTAL: u8 = 10;

/// Speckle amplitude of a plain tile, as a fraction (R21).
const PLAIN_NOISE: f32 = 0.24;

/// Amplitude of the per-column grain streaks (R21).
const GRAIN_STREAK: f32 = 0.28;

/// Amplitude of the fine grain noise (R21).
const GRAIN_FINE: f32 = 0.08;

/// Brightness swing of the blotches of a grain tile, as a fraction (R147).
const GRAIN_BLOTCH: f32 = 0.16;

/// Brightness swing of the fine per-texel noise, as a fraction (R147).
const FINE_NOISE: f32 = 0.06;

/// Speckle amplitude of ring tiles (R21).
const RING_NOISE: f32 = 0.08;

/// Chance that a texel of a spot tile takes the accent colour (R21).
const SPOT_THRESHOLD: f32 = 0.66;

/// Chance that a leaf texel is a hole (R21).
const HOLE_THRESHOLD: f32 = 0.30;

/// Lattice cell of the smooth noise for blotches, in texels (R147).
const BLOTCH_CELL: u32 = 4;

/// Lattice cell of the smooth noise for clusters, in texels (R147).
const CLUSTER_CELL: u32 = 3;

/// How far the grass edge wanders above and below its row, in texels (R147).
const EDGE_WANDER: f32 = 6.0;

/// How much the rings of a log end wobble, in texels (R147).
const RING_WOBBLE: f32 = 2.0;

/// Brightness swing of water waves, as a fraction (R21).
const WAVE_AMPLITUDE: f32 = 0.08;

/// Spatial frequency of water waves, in radians per texel (R21).
const WAVE_FREQUENCY: f32 = 0.9;

/// Alpha of water texels, 0 to 255 (R21).
const WAVE_ALPHA: u32 = 0xB0;

/// Alpha of the clear middle of a glass pane, 0 to 255 (R21).
const PANE_ALPHA: u32 = 0x60;

/// Dark violet of the Nether Portal's swirl, 0x00RRGGBB (APPROX, own art,
/// R254).
const PORTAL_BASE: u32 = 0x6A_22_B8;

/// Lilac of the Nether Portal's bright swirl, which reads as glowing
/// (APPROX, own art, R254).
const PORTAL_ACCENT: u32 = 0xE0_A8_FF;

/// Near-black of the End Portal's void, 0x00RRGGBB (APPROX, own art,
/// R392). It is seen on the CPU path only: on the card the shader draws a
/// starfield over it (L6225; R662).
const END_PORTAL_BASE: u32 = 0x0B_08_14;

/// Teal of the End Portal's starry speckle (APPROX, own art, R392).
const END_PORTAL_ACCENT: u32 = 0x3F_D6_B0;

/// Alpha of the Nether Portal's texels, 0 to 255: about 60 percent, so the
/// world shows through (APPROX, R254).
const PORTAL_ALPHA: u32 = 0x99;

/// Speed of the Nether Portal's swirl, in radians per second (APPROX,
/// R254).
const PORTAL_SPEED: f64 = 3.0;

/// Width of a glass frame in texels (R21).
const FRAME: u32 = 2;

/// Rows of green along the top of a grass side (R21).
const GRASS_EDGE_ROWS: u32 = 3;

/// Fully opaque alpha byte (structural, R123).
const OPAQUE: u32 = 0xFF;

/// The number of coloured layer tiles after the compass pictures: the
/// liquid of a potion bottle and the head of a tipped arrow (R547).
pub(crate) const LIQUID_TILES: usize = 2;

/// The number of pictures of a drawn bow after the coloured layers, from
/// the first pull to the full draw (L6101; R553).
pub(crate) const BOW_TILES: usize = 3;

/// The pictures of the arc of a sweep, in their order (R671).
pub(crate) const SWEEP_TILES: usize = 8;

/// The pictures of small entities after the drawn bows: the side of an
/// arrow, an experience orb and worn wings (R556, R558), and the arc of a
/// sweep (R671).
pub(crate) const ENTITY_TILES: usize = 3 + SWEEP_TILES;

/// The number of destroy stages a block passes through while it breaks,
/// as in the pack's `destroy_stage_0` to `destroy_stage_9` (R155).
pub const DESTROY_STAGES: usize = 10;

/// The share of texels a last destroy stage darkens, as a fraction (R155).
const CRACK_SHARE: f32 = 0.6;

/// The colour of a crack texel, as 0x00RRGGBB (own art, R155).
const CRACK_RGB: u32 = 0x1A_1A_1A;

/// The alpha of a crack texel, 0 to 255 (own art, R155).
const CRACK_ALPHA: u32 = 0xC0;

/// The seed of the crack pattern, shared by every stage (own art, R155).
const CRACK_SEED: u64 = 0x5EED_CAFE;

/// The lowest alpha that a cutout keeps, 0 to 255 (`CUTOUT_ALPHA`).
const HALF_ALPHA: u32 = 0x80;

/// The alphas of a texel that is neither clear nor opaque, with room for
/// the rounding of an average (own value, R556).
const VEIL_ALPHA: RangeInclusive<u32> = 0x08..=0xF7;

/// Bits of one colour channel shift (structural, R123).
const CHANNEL_BITS: [u32; 3] = [16, 8, 0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Base colour, accent colour, pattern code, and tint flag of a tile.
///
/// The colours are 0x00RRGGBB. The tint flag marks a greyscale tile that
/// the biome colour multiplies (Spec 13.1.7).
pub type Look = (u32, u32, u8, bool);

/// The procedural texture sheet, one tile per block and face role.
///
/// The sheet holds slots in rows of `TILES_PER_ROW`, and tiles with the
/// same picture share a slot (`SheetBuilder`, R556). Each texel is
/// 0xAARRGGBB, where alpha 0 marks a hole that cutout drawing discards
/// (Spec 13.1.6).
#[derive(Clone, Debug, PartialEq)]
pub struct TextureAtlas {
  width: u32,
  height: u32,
  pixels: Vec<u32>,
  /// The slot of the sheet that each tile shows, by tile index (R556).
  slots: Vec<usize>,
  /// Whether each tile has a texel that a cutout drops, by tile index, as
  /// the sheet was put together (R556).
  holed: Vec<bool>,
  /// Whether each tile has a texel that the world shows through, by tile
  /// index (R556).
  veiled: Vec<bool>,
  /// Whether any tile of each block is holed, by block id (R564).
  holed_blocks: Vec<bool>,
  tinted: Vec<bool>,
  /// The tile of the surface of an End Portal (R662).
  end_portal: TextureId,
  /// The tile of the upper face of water (R713).
  water_face: TextureId,
  /// The tile of each item's sprite, by item id, where the pack gives one.
  item_tiles: Vec<Option<TextureId>>,
  /// The extruded model of each item's sprite, by item id (R161).
  item_models: Vec<Option<ItemModel>>,
  /// The index of the first destroy stage tile (R155).
  destroy_base: usize,
  /// The index of the first crop stage tile (R468).
  crop_base: usize,
  /// The index of the first compass picture tile: the 32 needle pictures
  /// and the glowing one, in that order (R537).
  compass_base: usize,
  /// The extruded model of each compass picture, in tile order (R537).
  compass_models: Vec<ItemModel>,
  /// The index of the first coloured layer tile (R547).
  liquid_base: usize,
  /// The layer model of each coloured layer, in tile order, or None when
  /// the pack gives none (R547). The tint is the potion's, set on use.
  liquid_models: Vec<Option<ItemModel>>,
  /// The model of each picture of a drawn bow, in order, or None when the
  /// pack gives none (R553).
  bow_models: Vec<Option<ItemModel>>,
  /// The tiles of an arrow and of an experience orb, or None where the
  /// pack gives none (R556).
  entity_tiles: [Option<TextureId>; ENTITY_TILES],
  /// The index of the first look picture tile (R565).
  look_base: usize,
  /// The model of each look picture, by its place in look_tiles.rs, or
  /// None when the pack gives none (R565, R566). The tint is set on use.
  look_models: Vec<Option<ItemModel>>,
  /// The first of the tiles of joined glass that each block shows, by block
  /// id, or None for a block that is no glass (R615).
  glass: Vec<Option<TextureId>>,
  /// The index of the first tile of the gates before the challenge rooms
  /// (R696).
  tally_base: usize,
  /// The interface pictures of the pack, by `UiSprite` index (R195).
  ui: Vec<Option<PackImage>>,
  /// The pictures of the status effects that the pack gives (R597).
  effects: HashMap<StatusEffect, PackImage>,
  /// The slot that the Nether Portal's swirl repaints each frame, or None
  /// when the pack gives the portal its picture (R254).
  portal: Option<usize>,
  /// The moving pictures of the pack: the slot, the frame it shows, and
  /// the frames (R556).
  moving: Vec<(usize, usize, MovingTile)>,
  /// The scalings of the interface pictures of the pack and its font
  /// (R569).
  skin: GuiSkin,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TextureAtlas {
  /// Paints one tile for every block and face role of `content`.
  ///
  /// The tile of block `b` in role `r` is at index
  /// `b.index() * ROLES_PER_BLOCK + r`, matching `TextureId::for_face`.
  pub fn build(content: &Content) -> TextureAtlas {
    TextureAtlas::paint(content, None)
  }

  /// The sheet of `content` with the textures of `pack` in place of the
  /// built-in tiles it names (spec 11.7.2, R149).
  ///
  /// Tiles the pack does not name keep their built-in look.
  pub fn with_pack(content: &Content, pack: &TexturePack) -> TextureAtlas {
    TextureAtlas::paint(content, Some(pack))
  }

  /// Paints the sheet, taking each tile the pack names from the pack.
  fn paint(content: &Content, pack: Option<&TexturePack>) -> TextureAtlas {
    let blocks = content.blocks.defs();
    let block_tiles = blocks.len() * ROLES_PER_BLOCK;
    let sprites = item_sprites(content, pack);
    let crop_count = crop_stage_count();
    let mut sheet = SheetBuilder::default();
    let mut tinted = Vec::new();
    let mut portal = None;
    for index in 0..block_tiles {
      let kind = blocks[index / ROLES_PER_BLOCK].kind;
      let role = index % ROLES_PER_BLOCK;
      // A front face is painted as the side it would otherwise show (R200).
      let look_role = match role {
        ROLE_FRONT
        | ROLE_FRONT_LIT
        | ROLE_FRONT_VERTICAL
        | ROLE_FILLED_SIDE
        | ROLE_LID_SIDE
        | ROLE_LID_FRONT => ROLE_SIDE,
        ROLE_INSIDE => ROLE_TOP,
        // Only a Turtle Egg has cracked stages, so other blocks show their
        // side in those roles (R238).
        ROLE_CRACKED_SLIGHT | ROLE_CRACKED_VERY
          if kind != BlockKind::TurtleEgg =>
        {
          ROLE_SIDE
        }
        _ => role,
      };
      let (base, accent, pattern, is_tinted) = look(kind, look_role);
      // A role that looks like the side is the side's own picture, so the
      // two share a slot of the sheet (R556).
      let first = index - role;
      let own = (base, accent, pattern, is_tinted);
      let as_side = look(kind, ROLE_SIDE) == own;
      let drawn = if as_side { first + ROLE_SIDE } else { index };
      let seed = mix64(drawn as u64 + 1);
      let replaced = pack.and_then(|p| p.tile(index));
      let picture = match replaced {
        Some(texels) => texels.to_vec(),
        // A wing gate is one picture over its tiles (R632).
        None if kind == BlockKind::WingGate => gate_texels(role),
        None => art(|x, y| texel(pattern, base, accent, seed, x, y)),
      };
      if kind == BlockKind::NetherPortal && replaced.is_none() {
        portal = Some(picture.clone());
      }
      // The tiles of a moving strip take the slot of the strip, which no
      // still tile shares, whatever it shows (R564).
      let strip = pack.and_then(|p| p.moving_of(index));
      sheet.push_on(strip, picture);
      tinted.push(is_tinted);
    }
    for stage in 0..DESTROY_STAGES {
      let replaced = pack.and_then(|p| p.destroy_stage(stage));
      let picture = match replaced {
        Some(texels) => texels.to_vec(),
        None => art(|x, y| crack_texel(stage, x, y)),
      };
      let strip = pack.and_then(|p| p.moving_destroy(stage));
      sheet.push_on(strip, picture);
      tinted.push(false);
    }
    // A crop's stage tiles take the pack's picture of the stage (R468). A
    // crop the pack has no picture for keeps its built-in colour.
    for kind in CropKind::ALL {
      for stage in 0..=kind.max_age() {
        let replaced = pack.and_then(|p| p.crop_stage(kind, stage));
        let seed = mix64(sheet.len() as u64 + 1);
        let picture = match replaced {
          Some(texels) => texels.to_vec(),
          None => {
            art(|x, y| texel(PAT_BLADE, crop(kind), 0x000000, seed, x, y))
          }
        };
        let strip = pack.and_then(|p| p.moving_crop(kind, stage));
        sheet.push_on(strip, picture);
        tinted.push(false);
      }
    }
    let mut item_tiles = vec![None; sprites.len()];
    let mut item_models = vec![None; sprites.len()];
    let mut next = block_tiles + DESTROY_STAGES + crop_count;
    for (item, sprite) in sprites.iter().enumerate() {
      let Some(texels) = sprite else {
        continue;
      };
      sheet.push(texels.clone());
      item_tiles[item] = Some(TextureId::from_index(next));
      item_models[item] = Some(ItemModel::from_texels(texels, next as u32));
      tinted.push(false);
      next += 1;
    }
    // The pictures of the Ender Compass's needle follow the item sprites,
    // so that no earlier tile moves (R537).
    let compass_base = next;
    let ahead = pack.and_then(|p| p.compass_frame(NEEDLE_FRAMES / 2));
    let mut compass_models = Vec::with_capacity(COMPASS_TILES);
    for frame in 0..COMPASS_TILES {
      let own = if frame < NEEDLE_FRAMES {
        pack.and_then(|p| p.compass_frame(frame))
      } else {
        None
      };
      let texels = compass_texels(frame, own, ahead);
      let index = compass_base + frame;
      sheet.push(texels.clone());
      compass_models.push(ItemModel::from_texels(&texels, index as u32));
      tinted.push(false);
    }
    // The coloured layers of the potion items follow the compass pictures
    // (R547). A layer the pack lacks is a clear tile and has no model.
    let liquid_base = next + COMPASS_TILES;
    let mut liquid_models = Vec::with_capacity(LIQUID_TILES);
    for layer in 0..LIQUID_TILES {
      let own = pack.and_then(|p| p.liquid_layer(layer));
      let index = liquid_base + layer;
      sheet.push(match own {
        Some(texels) => texels.to_vec(),
        None => art(|_, _| 0),
      });
      liquid_models.push(
        own.map(|texels| ItemModel::layer_from_texels(texels, index as u32)),
      );
      tinted.push(false);
    }
    // The pictures of a drawn bow follow the coloured layers (R553). One
    // the pack lacks is a clear tile and has no model.
    let bow_base = liquid_base + LIQUID_TILES;
    let mut bow_models = Vec::with_capacity(BOW_TILES);
    for pull in 0..BOW_TILES {
      let own = pack.and_then(|p| p.bow_pull(pull));
      let index = bow_base + pull;
      sheet.push(match own {
        Some(texels) => texels.to_vec(),
        None => art(|_, _| 0),
      });
      let model =
        own.map(|texels| ItemModel::from_texels(texels, index as u32));
      bow_models.push(model);
      tinted.push(false);
    }
    // The pictures of the small entities follow the drawn bows (R556).
    // One the pack lacks is a clear tile.
    let entity_base = bow_base + BOW_TILES;
    let mut entity_tiles = [None; ENTITY_TILES];
    for (place, tile) in entity_tiles.iter_mut().enumerate() {
      let own = pack.and_then(|p| p.entity_tile(place));
      if own.is_some() {
        *tile = Some(TextureId::from_index(entity_base + place));
      }
      sheet.push(match own {
        Some(texels) => texels.to_vec(),
        None => art(|_, _| 0),
      });
      // An orb takes the colour it pulses in.
      tinted.push(place == 1);
    }
    // The look pictures of dyed and trimmed items follow (R565, R566).
    // One the pack lacks is a clear tile and has no model.
    let look_base = entity_base + ENTITY_TILES;
    let mut look_models = Vec::with_capacity(LOOK_TILES);
    for place in 0..LOOK_TILES {
      let own = pack.and_then(|p| p.look_tile(place));
      let index = look_base + place;
      sheet.push(match own {
        Some(texels) => texels.to_vec(),
        None => art(|_, _| 0),
      });
      let model = own.map(|texels| look_model(place, texels, index as u32));
      look_models.push(model);
      tinted.push(false);
    }
    // The pictures of joined glass follow, for each kind of glass those of
    // `GlassPicture` and the edge of its pane (R615). A kind that the
    // pack has none for has them made from the picture of a lone block.
    let glass_base = look_base + LOOK_TILES;
    let mut glass = vec![None; blocks.len()];
    for set in 0..GLASS_SETS {
      let (block, pane) = glass_kinds(set);
      let first = TextureId::from_index(glass_base + set * GLASS_SET_TILES);
      let whole = first_tile(content, block) + ROLE_SIDE;
      let whole = sheet.picture(whole).to_vec();
      let pictures = match pack.and_then(|p| p.glass(set)) {
        Some(own) => own.to_vec(),
        None => joined_pictures(&whole),
      };
      for picture in pictures {
        sheet.push(picture);
        tinted.push(false);
      }
      // Tinted glass has no pane, and nothing shows its edge.
      let thin = first_tile(content, pane.unwrap_or(block));
      sheet.push(pane_edge(
        &whole,
        sheet.picture(thin + ROLE_SIDE),
        sheet.picture(thin + ROLE_TOP),
      ));
      tinted.push(false);
      for kind in std::iter::once(block).chain(pane) {
        glass[content.blocks.id(kind).index()] = Some(first);
      }
    }
    // The gates before the challenge rooms are last. They are our own art,
    // and no pack has pictures of them (R696).
    let tally_base = glass_base + GLASS_SETS * GLASS_SET_TILES;
    for picture in TallyTiles::make().pictures {
      sheet.push(picture);
      tinted.push(false);
    }
    let ui = match pack {
      Some(pack) => pack.ui_images().to_vec(),
      None => vec![None; UiSprite::ALL.len()],
    };
    let effects =
      pack.map_or_else(HashMap::new, |p| p.effect_images().clone());
    let skin = pack.map_or_else(GuiSkin::none, |p| p.gui_skin().clone());
    // A strip is bound to the slot of its own tiles, not to whatever
    // slot shows its first frame (R564).
    let mut moving = Vec::new();
    let strips = pack.map_or(&[][..], TexturePack::moving);
    for (strip, tile) in strips.iter().enumerate() {
      if let Some(slot) = sheet.slot_moving(strip) {
        moving.push((slot, 0, tile.clone()));
      }
    }
    let portal = portal.and_then(|p| sheet.slot_showing(&p));
    let holed = sheet.tiles_with(|alpha| alpha < HALF_ALPHA);
    let veiled = sheet.tiles_with(|alpha| VEIL_ALPHA.contains(&alpha));
    let holed_blocks = holed[..block_tiles]
      .chunks(ROLES_PER_BLOCK)
      .map(|roles| roles.contains(&true))
      .collect();
    let (width, height, pixels, slots) = sheet.finish();
    TextureAtlas {
      width,
      height,
      pixels,
      slots,
      holed,
      veiled,
      holed_blocks,
      tinted,
      end_portal: TextureId::for_face(
        content.blocks.id(BlockKind::EndPortal),
        Direction::Up,
        None,
      ),
      water_face: TextureId::for_face(
        content.blocks.id(BlockKind::Water),
        Direction::Up,
        None,
      ),
      item_tiles,
      item_models,
      destroy_base: block_tiles,
      crop_base: block_tiles + DESTROY_STAGES,
      compass_base,
      compass_models,
      liquid_base,
      liquid_models,
      bow_models,
      entity_tiles,
      look_base,
      look_models,
      glass,
      tally_base,
      ui,
      effects,
      portal,
      moving,
      skin,
    }
  }

  /// The interface picture `sprite` of the resource pack, at its own
  /// size, or None when the pack gives none (R195). The built-in sheet
  /// has none.
  pub fn ui(&self, sprite: UiSprite) -> Option<&PackImage> {
    self.ui.get(sprite.index()).and_then(Option::as_ref)
  }

  /// The picture of the status effect `effect` in the resource pack, or
  /// None when the pack gives none (R597). The built-in sheet has none.
  pub(crate) fn effect(&self, effect: StatusEffect) -> Option<&PackImage> {
    self.effects.get(&effect)
  }

  /// The scalings of the interface pictures of the pack and its font
  /// (R569). The built-in sheet has neither.
  pub(crate) fn gui_skin(&self) -> &GuiSkin {
    &self.skin
  }

  /// Width of the sheet in texels.
  pub fn width(&self) -> u32 {
    self.width
  }

  /// Height of the sheet in texels.
  pub fn height(&self) -> u32 {
    self.height
  }

  /// Every texel of the sheet, row by row, as 0xAARRGGBB.
  pub fn pixels(&self) -> &[u32] {
    &self.pixels
  }

  /// The extruded model of the sprite of `item`, when the pack gives one
  /// (R161).
  pub(crate) fn item_model(&self, item: ItemId) -> Option<&ItemModel> {
    self
      .item_models
      .get(item.0 as usize)
      .and_then(Option::as_ref)
  }

  /// The tile of the sprite of `item`, when the pack gives one
  /// (R152). Items without one draw as flat discs, or as blocks.
  pub fn item_tile(&self, item: ItemId) -> Option<TextureId> {
    self.item_tiles.get(item.0 as usize).copied().flatten()
  }

  /// The tile of destroy stage `stage`, from 0 to `DESTROY_STAGES - 1`,
  /// which a block shows while it is being broken (R155).
  ///
  /// # Panics
  ///
  /// When `stage` is not a destroy stage.
  pub fn destroy_tile(&self, stage: u8) -> TextureId {
    let stage = usize::from(stage);
    assert!(stage < DESTROY_STAGES, "destroy stage {stage} is not one");
    TextureId::from_index(self.destroy_base + stage)
  }

  /// The tile of `kind` at growth stage `stage`, from 0 to the crop's
  /// `max_age`, which the crop's cross draws at that age (R468). The tile
  /// shows the pack's picture of the stage, or the built-in colour when
  /// the pack has none.
  ///
  /// # Panics
  ///
  /// When `stage` is past the last stage of `kind`.
  pub fn crop_stage_tile(&self, kind: CropKind, stage: u8) -> TextureId {
    assert!(stage <= kind.max_age(), "{kind:?} has no stage {stage}");
    let offset = crop_stage_offset(kind) + usize::from(stage);
    TextureId::from_index(self.crop_base + offset)
  }

  /// The tile of compass picture `frame`: 0 to 31 are the needle turned
  /// a 32nd of a turn clockwise at a time from the tip down, and 32 is
  /// the glowing picture of a needle that has arrived (R537).
  ///
  /// # Panics
  ///
  /// When `frame` is past the glowing picture.
  pub fn compass_tile(&self, frame: usize) -> TextureId {
    assert!(frame < COMPASS_TILES, "{frame} is not a compass picture");
    TextureId::from_index(self.compass_base + frame)
  }

  /// The extruded model of compass picture `frame` (R537).
  ///
  /// # Panics
  ///
  /// When `frame` is past the glowing picture.
  pub(crate) fn compass_model(&self, frame: usize) -> &ItemModel {
    assert!(frame < COMPASS_TILES, "{frame} is not a compass picture");
    &self.compass_models[frame]
  }

  /// The tile and the layer model of coloured layer `layer` (0 the potion
  /// liquid, 1 the tipped arrow head), or None when the pack gives no
  /// picture for it (R547).
  ///
  /// # Panics
  ///
  /// When `layer` is not 0 or 1.
  pub(crate) fn liquid(
    &self,
    layer: usize,
  ) -> Option<(TextureId, &ItemModel)> {
    assert!(layer < LIQUID_TILES, "{layer} is not a coloured layer");
    let model = self.liquid_models[layer].as_ref()?;
    Some((TextureId::from_index(self.liquid_base + layer), model))
  }

  /// The model of picture `pull` of a drawn bow, 0 the first pull and 2
  /// the full draw, or None when the pack has no picture of it (R553).
  ///
  /// # Panics
  ///
  /// When `pull` is above 2.
  pub(crate) fn bow_model(&self, pull: usize) -> Option<&ItemModel> {
    assert!(pull < BOW_TILES, "{pull} is not a picture of a drawn bow");
    self.bow_models[pull].as_ref()
  }

  /// The tile of the side of an arrow, its feathers at the left, or None
  /// when the pack has no picture of it (R556).
  pub(crate) fn arrow_tile(&self) -> Option<TextureId> {
    self.entity_tiles[0]
  }

  /// The tile of an experience orb, or None when the pack has no picture
  /// of it (R556).
  pub(crate) fn orb_tile(&self) -> Option<TextureId> {
    self.entity_tiles[1]
  }

  /// The tile of the icon of wings that carry no more, or None when the
  /// pack has no picture of them (R558).
  pub(crate) fn torn_wings_tile(&self) -> Option<TextureId> {
    self.entity_tiles[2]
  }

  /// The tile of picture `step` of the arc of a sweep, or None when the pack
  /// has no picture of it (R671).
  ///
  /// # Panics
  ///
  /// When `step` is not below `SWEEP_TILES`.
  pub(crate) fn sweep_tile(&self, step: usize) -> Option<TextureId> {
    assert!(step < SWEEP_TILES, "{step} is no picture of a sweep");
    self.entity_tiles[ENTITY_TILES - SWEEP_TILES + step]
  }

  /// The tile and the model of the look picture at `place`, as
  /// look_tiles.rs orders them, or None when the pack has no picture for
  /// it (R565, R566).
  ///
  /// # Panics
  ///
  /// When `place` is past the last look picture.
  pub(crate) fn look_picture(
    &self,
    place: usize,
  ) -> Option<(TextureId, &ItemModel)> {
    let model = self.look_models[place].as_ref()?;
    Some((TextureId::from_index(self.look_base + place), model))
  }

  /// The first tile of the joined glass that `block` shows, or None when it
  /// is no glass (R615). The tiles of `GlassPicture` follow it by number,
  /// and the edge of the pane is `GLASS_EDGE` tiles after it.
  ///
  /// # Panics
  ///
  /// When `block` is not a block of this sheet.
  pub(crate) fn glass(&self, block: BlockId) -> Option<TextureId> {
    self.glass[block.index()]
  }

  /// Tile `number` of the gates before the challenge rooms, as
  /// `TallyTiles` counts them (R696). The others follow it by number.
  ///
  /// # Panics
  ///
  /// When `number` is not below `TALLY_TILES`.
  pub(crate) fn tally_tile(&self, number: usize) -> TextureId {
    assert!(number < TALLY_TILES, "{number} is no tile of a gate");
    TextureId::from_index(self.tally_base + number)
  }

  /// Number of tiles in the sheet.
  pub fn tile_count(&self) -> usize {
    self.tinted.len()
  }

  /// Whether the biome colour multiplies tile `id` (Spec 13.1.7).
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn is_tinted(&self, id: TextureId) -> bool {
    self.tinted[id.index()]
  }

  /// Whether tile `id` is the surface of an End Portal, on which the shader
  /// of the land draws a starfield (R662).
  pub(crate) fn is_end_portal(&self, id: TextureId) -> bool {
    id == self.end_portal
  }

  /// Whether tile `id` is the upper face of water, which shows the sky of an
  /// evening and the grey of a shut one (`water_face`, R713). The sides and
  /// the bottom of water have tiles of their own.
  pub(crate) fn is_water_face(&self, id: TextureId) -> bool {
    id == self.water_face
  }

  /// Whether tile `id` has a hole: a texel that the cutout drops. A face
  /// that shows it must be drawn with the cutout, or the hole is black
  /// (R556).
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn is_holed(&self, id: TextureId) -> bool {
    self.holed[id.index()]
  }

  /// Whether any tile of `block` has a hole (`is_holed`). The mesher asks
  /// this for every face that a solid block covers, so that only the few
  /// blocks with such a picture need the tile of the covering face (R564).
  ///
  /// # Panics
  ///
  /// When `block` is not a block of this sheet.
  pub(crate) fn has_holes(&self, block: BlockId) -> bool {
    self.holed_blocks[block.index()]
  }

  /// Whether tile `id` has a texel that the world shows through in part.
  /// A face without one is opaque or cut out, whatever its block is, and
  /// drawing it as a veil would show the faces behind it (R556).
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn is_veiled(&self, id: TextureId) -> bool {
    self.veiled[id.index()]
  }

  /// The top-left texel of tile `id` in the sheet.
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn tile_origin(&self, id: TextureId) -> (u32, u32) {
    assert!(id.index() < self.tinted.len(), "{id:?} is not in the sheet");
    slot_origin(self.slots[id.index()])
  }

  /// The texel at (`x`, `y`) inside tile `id`, as 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is `TILE_SIDE` or more, or `id` is not in the sheet.
  pub fn texel(&self, id: TextureId, x: u32, y: u32) -> u32 {
    assert!(x < TILE_SIDE && y < TILE_SIDE, "texel {x}, {y} is outside");
    let (ox, oy) = self.tile_origin(id);
    let at = (oy + y) * self.width + ox + x;
    self.pixels[at as usize]
  }

  /// The texel at texture coordinates (`u`, `v`) of tile `id`.
  ///
  /// Coordinates run from 0 to 1 across the tile and are clamped there,
  /// so the nearest texel is taken without wrapping.
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn sample(&self, id: TextureId, u: f32, v: f32) -> u32 {
    let last = TILE_SIDE - 1;
    let x = ((u.clamp(0.0, 1.0) * TILE_SIDE as f32) as u32).min(last);
    let y = ((v.clamp(0.0, 1.0) * TILE_SIDE as f32) as u32).min(last);
    self.texel(id, x, y)
  }

  /// The texel at (`x`, `y`) of tile `id` at half its size, as
  /// 0xAARRGGBB: the average of the square of two by two texels there
  /// (R556). It is the tile as a picture of 16 by 16 texels, for a place
  /// where the whole tile would be too fine.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is half of `TILE_SIDE` or more, or `id` is not in the
  /// sheet.
  pub fn half_texel(&self, id: TextureId, x: u32, y: u32) -> u32 {
    let square = [(0, 0), (1, 0), (0, 1), (1, 1)];
    let covered = square.map(|(dx, dy)| {
      self.texel(id, 2 * x + dx, 2 * y + dy)
    });
    average(covered.into_iter())
  }

  /// Whether the picture of tile `id` moves with time (`animate`).
  ///
  /// # Panics
  ///
  /// When `id` is not in the sheet.
  pub(crate) fn moves(&self, id: TextureId) -> bool {
    let slot = self.slots[id.index()];
    self.portal == Some(slot)
      || self.moving.iter().any(|(at, _, _)| *at == slot)
  }

  /// Shows every moving tile as it is at `seconds`: the frames of the
  /// pack's strips (R556) and the swirl of the built-in Nether Portal
  /// (R254). Returns the top-left texels of the slots that changed, which
  /// the GPU must be sent again.
  pub(crate) fn animate(&mut self, seconds: f64) -> Vec<(u32, u32)> {
    let mut changed = Vec::new();
    for (slot, shown, tile) in &mut self.moving {
      let frame = tile.frame_at(seconds);
      if frame != *shown {
        *shown = frame;
        let picture = tile.frame(frame);
        put_slot(&mut self.pixels, self.width, *slot, picture);
        changed.push(slot_origin(*slot));
      }
    }
    if let Some(slot) = self.portal {
      let phase = (seconds * PORTAL_SPEED).rem_euclid(f64::from(TAU)) as f32;
      let picture =
        art(|x, y| portal_texel(PORTAL_BASE, PORTAL_ACCENT, x, y, phase));
      put_slot(&mut self.pixels, self.width, slot, &picture);
      changed.push(slot_origin(slot));
    }
    changed
  }
}

/// The index of the first tile of the block of `kind`.
fn first_tile(content: &Content, kind: BlockKind) -> usize {
  content.blocks.id(kind).index() * ROLES_PER_BLOCK
}

/// The texels of a tile that shows the game's own picture: texel (`x`, `y`)
/// of the picture, which is `ART_SIDE` wide, is `texel_at(x, y)`.
fn art<F>(texel_at: F) -> Vec<u32>
where
  F: Fn(u32, u32) -> u32,
{
  let wide = TILE_SIDE / ART_SIDE;
  let small: Vec<u32> = (0..ART_SIDE * ART_SIDE)
    .map(|i| texel_at(i % ART_SIDE, i / ART_SIDE))
    .collect();
  (0..TILE_SIDE * TILE_SIDE)
    .map(|i| {
      let (x, y) = (i % TILE_SIDE / wide, i / TILE_SIDE / wide);
      small[(y * ART_SIDE + x) as usize]
    })
    .collect()
}

/// The crack texel of destroy stage `stage` at (`x`, `y`), as 0xAARRGGBB.
///
/// Each stage darkens a larger share of the texels, so the crack spreads
/// as the block breaks (own art, R155). Used when the pack has no stage.
fn crack_texel(stage: usize, x: u32, y: u32) -> u32 {
  let seed = mix64(stage as u64 + CRACK_SEED);
  let share = (stage as f32 + 1.0) / DESTROY_STAGES as f32 * CRACK_SHARE;
  if unit(seed, x, y) < share {
    with_alpha(CRACK_RGB, CRACK_ALPHA)
  } else {
    0
  }
}

/// The sprite of every item that `pack` gives one, by item id (R152).
fn item_sprites(
  content: &Content,
  pack: Option<&TexturePack>,
) -> Vec<Option<Vec<u32>>> {
  let mut sprites = vec![None; content.items.len()];
  if let Some(pack) = pack {
    for def in content.items.all() {
      let id = content.items.id(def.kind);
      let own = pack.sprite(id).map(<[u32]>::to_vec);
      sprites[id.0 as usize] =
        own.or_else(|| block_sprite(content, pack, def.kind));
    }
  }
  sprites
}

/// The texels a block item shows as its sprite when the pack has no
/// sprite for the item: the pack's texture of a block that is not drawn
/// as boxes, such as a torch (R167, R183). Slabs and stairs are drawn as
/// their boxes, so they have no sprite.
fn block_sprite(
  content: &Content,
  pack: &TexturePack,
  kind: ItemKind,
) -> Option<Vec<u32>> {
  let ItemKind::Block(block_kind) = kind else {
    return None;
  };
  let block = content.blocks.id(block_kind);
  if is_box_model(content.blocks.def(block).model) {
    return None;
  }
  let tile = TextureId::for_face(block, Direction::North, None);
  pack.tile(tile.index()).map(<[u32]>::to_vec)
}

/// One texel of a tile with pattern `pattern`, as 0xAARRGGBB.
fn texel(
  pattern: u8,
  base: u32,
  accent: u32,
  seed: u64,
  x: u32,
  y: u32,
) -> u32 {
  match pattern {
    PAT_PLAIN => {
      let blotch = smooth(seed, x, y, BLOTCH_CELL) - 0.5;
      let fine = unit(seed, x, y) - 0.5;
      opaque(modulate(
        base,
        1.0 + blotch * PLAIN_NOISE + fine * FINE_NOISE,
      ))
    }
    PAT_GRAIN => {
      let streak = smooth(seed, x, 0, 2) - 0.5;
      let blotch = smooth(seed, x, y, BLOTCH_CELL) - 0.5;
      let fine = unit(seed, x, y) - 0.5;
      let factor = 1.0
        + streak * GRAIN_STREAK
        + blotch * GRAIN_BLOTCH
        + fine * GRAIN_FINE;
      opaque(modulate(base, factor))
    }
    PAT_RINGS => {
      let dx = x as f32 - 7.5;
      let dy = y as f32 - 7.5;
      let wobble = (smooth(seed, x, y, BLOTCH_CELL) - 0.5) * RING_WOBBLE;
      let distance = dx.abs().max(dy.abs()) + wobble;
      let ring = (distance.max(0.0) as u32) % 2;
      let colour = if ring == 0 { base } else { accent };
      let factor =
        1.0 + (smooth(seed, y, x, BLOTCH_CELL) - 0.5) * RING_NOISE;
      opaque(modulate(colour, factor))
    }
    PAT_SPOTS => {
      let cluster = smooth(seed, x, y, CLUSTER_CELL);
      let colour = if cluster > SPOT_THRESHOLD {
        accent
      } else {
        base
      };
      let factor = 1.0 + (unit(seed, y, x) - 0.5) * PLAIN_NOISE;
      opaque(modulate(colour, factor))
    }
    PAT_HOLES => {
      if smooth(seed, x, y, CLUSTER_CELL) < HOLE_THRESHOLD {
        0
      } else {
        let blotch = smooth(seed, y, x, BLOTCH_CELL) - 0.5;
        let fine = unit(seed, y, x) - 0.5;
        opaque(modulate(
          base,
          1.0 + blotch * PLAIN_NOISE + fine * FINE_NOISE,
        ))
      }
    }
    PAT_PANE => {
      let last = ART_SIDE - FRAME;
      let edge = x < FRAME || y < FRAME || x >= last || y >= last;
      if edge {
        opaque(accent)
      } else {
        with_alpha(base, PANE_ALPHA)
      }
    }
    PAT_WAVE => {
      let phase = (x + 2 * y) as f32 * WAVE_FREQUENCY;
      let factor = 1.0 + WAVE_AMPLITUDE * phase.sin();
      with_alpha(modulate(base, factor), WAVE_ALPHA)
    }
    PAT_BLADE => {
      let stem = x % 4;
      let top = (x * 5) % 7;
      if (stem == 1 || stem == 2) && y >= top {
        let factor = 1.0 + (y as f32 / ART_SIDE as f32 - 0.5) * 0.3;
        opaque(modulate(base, factor))
      } else {
        0
      }
    }
    PAT_BRICK => {
      let offset = if (y / 4).is_multiple_of(2) { 0 } else { 4 };
      if y % 4 == 3 || (x + offset) % 8 == 7 {
        opaque(accent)
      } else {
        let factor = 1.0 + (unit(seed, x, y) - 0.5) * 0.12;
        opaque(modulate(base, factor))
      }
    }
    PAT_GRASS_EDGE => {
      let edge =
        GRASS_EDGE_ROWS as f32 + (smooth(seed, x, 0, 4) - 0.5) * EDGE_WANDER;
      let colour = if (y as f32) < edge { accent } else { base };
      let blotch = smooth(seed, x, y, BLOTCH_CELL) - 0.5;
      let fine = unit(seed, x, y) - 0.5;
      opaque(modulate(
        colour,
        1.0 + blotch * PLAIN_NOISE + fine * FINE_NOISE,
      ))
    }
    PAT_PORTAL => portal_texel(base, accent, x, y, 0.0),
    other => panic!("texture pattern {other} is not defined"),
  }
}

/// Smooth value noise in [0, 1) at texel (`x`, `y`) of a tile.
///
/// Corners sit on a lattice of `cell` texels, interpolated with a smooth
/// step. The lattice wraps at the tile edge, so tiles repeat without
/// seams (R147).
fn smooth(seed: u64, x: u32, y: u32, cell: u32) -> f32 {
  let lattice = ART_SIDE / cell;
  let (x0, y0) = (x / cell, y / cell);
  let tx = (x % cell) as f32 / cell as f32;
  let ty = (y % cell) as f32 / cell as f32;
  let sx = tx * tx * (3.0 - 2.0 * tx);
  let sy = ty * ty * (3.0 - 2.0 * ty);
  let corner = |cx: u32, cy: u32| unit(seed, cx % lattice, cy % lattice);
  let top = corner(x0, y0) + (corner(x0 + 1, y0) - corner(x0, y0)) * sx;
  let bottom =
    corner(x0, y0 + 1) + (corner(x0 + 1, y0 + 1) - corner(x0, y0 + 1)) * sx;
  top + (bottom - top) * sy
}

/// A uniform value in [0, 1) for texel (`x`, `y`) of a tile.
fn unit(seed: u64, x: u32, y: u32) -> f32 {
  let key = (u64::from(y) << 32) | u64::from(x);
  let hash = mix64(seed ^ key);
  (hash >> 40) as f32 / (1_u64 << 24) as f32
}

/// `colour` with each channel scaled by `factor` and clamped to a byte.
fn modulate(colour: u32, factor: f32) -> u32 {
  let mut out = 0;
  for shift in CHANNEL_BITS {
    let channel = ((colour >> shift) & 0xFF) as f32;
    let scaled = (channel * factor).round().clamp(0.0, 255.0) as u32;
    out |= scaled << shift;
  }
  out
}

/// `rgb` as a fully opaque texel.
fn opaque(rgb: u32) -> u32 {
  (OPAQUE << 24) | rgb
}

/// `rgb` with the given alpha byte.
fn with_alpha(rgb: u32, alpha: u32) -> u32 {
  (alpha << 24) | rgb
}

/// One texel of the Nether Portal's swirl at `phase` radians, as
/// 0xAARRGGBB (R254).
///
/// Every wave has a whole number of cycles across the tile, so the sheet
/// tiles without seams. Each wave uses a whole multiple of the phase, so
/// the swirl stays continuous when the phase wraps at 2 pi.
fn portal_texel(base: u32, accent: u32, x: u32, y: u32, phase: f32) -> u32 {
  let side = ART_SIDE as f32;
  let a = TAU * x as f32 / side;
  let b = TAU * y as f32 / side;
  let wave = 0.5
    + 0.3 * (2.0 * a + b + phase).sin()
    + 0.2 * (a - 3.0 * b + 2.0 * phase).sin();
  with_alpha(mix_rgb(base, accent, wave.clamp(0.0, 1.0)), PORTAL_ALPHA)
}

/// The colour `t` of the way from `from` to `to`, per channel, as
/// 0x00RRGGBB (R254).
fn mix_rgb(from: u32, to: u32, t: f32) -> u32 {
  let channel = |shift: u32| -> u32 {
    let a = ((from >> shift) & 0xFF) as f32;
    let b = ((to >> shift) & 0xFF) as f32;
    (a + (b - a) * t).round() as u32
  };
  (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The built-in look of a coral plant, fan, or wall fan of one type (R376):
/// the colours of the coral block of that type, live or dead (R208), with
/// the spotted pattern. APPROX: own art, used only where the pack has no
/// file for the form.
fn coral_look(kind: CoralKind, dead: bool) -> Look {
  let (base, accent) = match (kind, dead) {
    (CoralKind::Tube, false) => (0x2E6BE6, 0x1B3F9E),
    (CoralKind::Brain, false) => (0xE95CA8, 0xA8337A),
    (CoralKind::Bubble, false) => (0x9B4DDB, 0x5E2A8F),
    (CoralKind::Fire, false) => (0xE23B32, 0x8F1F1A),
    (CoralKind::Horn, false) => (0xF7F0B8, 0xD8C75A),
    (CoralKind::Tube, true) => (0x6F7E86, 0x566268),
    (CoralKind::Brain, true) => (0x8A8478, 0x6C675C),
    (CoralKind::Bubble, true) => (0x7F8284, 0x5E6163),
    (CoralKind::Fire, true) => (0x857A72, 0x635C56),
    (CoralKind::Horn, true) => (0x8C8A7C, 0x6A6860),
  };
  (base, accent, PAT_SPOTS, false)
}

/// The look of one block face role (Spec 4.4, 13.1.7, R21).
///
/// `role` is `ROLE_TOP`, `ROLE_TOP_FILLED`, `ROLE_SIDE`, `ROLE_BOTTOM`, or
/// `ROLE_LIT` (R233, for a lit Redstone Lamp).
/// Every block kind is listed, so a new kind fails to compile until it
/// has a colour.
pub(crate) fn look(kind: BlockKind, role: usize) -> Look {
  match kind {
    BlockKind::Air => (0x000000, 0x000000, PAT_PLAIN, false),
    BlockKind::Water => (0xD0D0D0, 0x000000, PAT_WAVE, true),
    BlockKind::Lava => (0xE35A14, 0xFFB347, PAT_WAVE, false),
    BlockKind::Fire => (0xFF9A1F, 0xFFE070, PAT_SPOTS, false),
    BlockKind::Bedrock => (0x565656, 0x2A2A2A, PAT_SPOTS, false),
    BlockKind::EndPortalFrame => end_portal_frame(role),
    // A swirling violet sheet that glows and is seen through (own art,
    // R249, R254).
    BlockKind::NetherPortal => {
      (PORTAL_BASE, PORTAL_ACCENT, PAT_PORTAL, false)
    }
    // A dark void with teal speckle, in our own colours (APPROX, R392).
    BlockKind::EndPortal => {
      (END_PORTAL_BASE, END_PORTAL_ACCENT, PAT_PORTAL, false)
    }
    BlockKind::Rock(r) => rock(r),
    BlockKind::MagmaBlock => (0x8B3A1B, 0xF0A030, PAT_SPOTS, false),
    BlockKind::Obsidian => (0x14101F, 0x2B2140, PAT_SPOTS, false),
    BlockKind::RockStairs(r)
    | BlockKind::RockSlab(r)
    | BlockKind::RockWall(r) => rock(r),
    BlockKind::PetrifiedOakSlab => wood_planks(WoodType::Oak),
    BlockKind::GrassBlock => grass_block(role),
    BlockKind::Mycelium => (0x6F6265, 0x8A7C80, PAT_SPOTS, false),
    BlockKind::Podzol => (0x6B4B2B, 0x3F2D19, PAT_SPOTS, false),
    BlockKind::Dirt => (0x866043, 0x000000, PAT_PLAIN, false),
    BlockKind::CoarseDirt => (0x78553A, 0x5E4330, PAT_SPOTS, false),
    BlockKind::DirtPath => (0x947A4B, 0x000000, PAT_PLAIN, false),
    BlockKind::Farmland => (0x6A4A2B, 0x000000, PAT_PLAIN, false),
    BlockKind::Mud => (0x3B3A3F, 0x000000, PAT_PLAIN, false),
    BlockKind::PackedMud => (0x5C4F45, 0x4A3F37, PAT_BRICK, false),
    BlockKind::MuddyMangroveRoots => (0x4A3E31, 0x000000, PAT_GRAIN, false),
    BlockKind::Sand => (0xDBD3A0, 0x000000, PAT_PLAIN, false),
    BlockKind::RedSand => (0xA95821, 0x000000, PAT_PLAIN, false),
    BlockKind::Gravel => (0x857E7B, 0x5F5B59, PAT_SPOTS, false),
    BlockKind::SuspiciousSand => (0xD3C79B, 0xA0925F, PAT_SPOTS, false),
    BlockKind::SuspiciousGravel => (0x7E7874, 0x4B4745, PAT_SPOTS, false),
    BlockKind::Clay => (0x9EA4B0, 0x000000, PAT_PLAIN, false),
    BlockKind::SoulSand => (0x54412F, 0x3B2C20, PAT_SPOTS, false),
    BlockKind::SnowLayer => (0xF5FAFA, 0x000000, PAT_PLAIN, false),
    BlockKind::SnowBlock => (0xF2F8F8, 0x000000, PAT_PLAIN, false),
    BlockKind::PowderSnow => (0xEAF4F6, 0x000000, PAT_PLAIN, false),
    BlockKind::Ice => (0x91B5F5, 0x000000, PAT_PLAIN, false),
    BlockKind::PackedIce => (0x8FB0F0, 0x000000, PAT_PLAIN, false),
    BlockKind::BlueIce => (0x74A6F2, 0x000000, PAT_PLAIN, false),
    BlockKind::FrostedIce => (0x8FB4F2, 0x6F9BE0, PAT_SPOTS, false),
    BlockKind::Ore(o) => (0x7D7D7D, ore_accent(o), PAT_SPOTS, false),
    BlockKind::DeepslateOre(o) => {
      (0x4E4E54, ore_accent(o), PAT_SPOTS, false)
    }
    BlockKind::MineralBlock(m) => (mineral(m), 0x000000, PAT_PLAIN, false),
    BlockKind::Log(w) => log(w, role),
    BlockKind::Wood(w) => (wood(w).0, 0x000000, PAT_GRAIN, false),
    BlockKind::StrippedLog(w) => stripped_log(w, role),
    BlockKind::StrippedWood(w) => wood_planks(w),
    BlockKind::Planks(w)
    | BlockKind::WoodStairs(w)
    | BlockKind::WoodSlab(w)
    | BlockKind::Fence(w)
    | BlockKind::FenceGate(w) => wood_planks(w),
    // [L1650][L2038] Bamboo Mosaic, its stairs, and its slab: APPROX
    // colours, own art. Drawn with the brick pattern as bamboo squares.
    BlockKind::BambooMosaic
    | BlockKind::BambooMosaicStairs
    | BlockKind::BambooMosaicSlab => (0xCBB86A, 0x7D8B3A, PAT_BRICK, false),
    BlockKind::MangroveRoots => (0x5E4A34, 0x000000, PAT_GRAIN, false),
    BlockKind::Leaves(l) => leaves(l),
    BlockKind::Sapling(_) => (0xA8A8A8, 0x000000, PAT_BLADE, true),
    BlockKind::ShortGrass
    | BlockKind::TallGrass
    | BlockKind::Fern
    | BlockKind::LargeFern
    | BlockKind::Bush
    | BlockKind::FireflyBush
    | BlockKind::Seagrass
    | BlockKind::TallSeagrass => (0x9A9A9A, 0x000000, PAT_BLADE, true),
    BlockKind::DeadBush => (0x7A5A2E, 0x000000, PAT_BLADE, false),
    BlockKind::ShortDryGrass => (0xB49A5E, 0x000000, PAT_BLADE, false),
    BlockKind::TallDryGrass => (0xA88B54, 0x000000, PAT_BLADE, false),
    BlockKind::Wildflowers => (0xD0C040, 0x000000, PAT_BLADE, false),
    BlockKind::LeafLitter => (0x8C6B3E, 0x000000, PAT_PLAIN, false),
    BlockKind::Flower(f) => (small_flower(f), 0x000000, PAT_BLADE, false),
    BlockKind::TallFlower(t) => (tall_flower(t), 0x000000, PAT_BLADE, false),
    BlockKind::Cactus => (0x3E7D35, 0x2B5C25, PAT_GRAIN, false),
    BlockKind::CactusFlower => (0xD68BB4, 0x000000, PAT_PLAIN, false),
    BlockKind::SweetBerryBush => (0x3E6A2B, 0x8E2A2A, PAT_SPOTS, false),
    BlockKind::Vine => (0x9C9C9C, 0x000000, PAT_HOLES, true),
    // APPROX colours, own art (R251): the pack has the textures. The lit
    // role of a cave vine is its berries (L1726).
    BlockKind::CaveVines | BlockKind::CaveVinesPlant => cave_vines(role),
    BlockKind::WeepingVines | BlockKind::WeepingVinesPlant => {
      (0xA8323E, 0x6E1E2A, PAT_BLADE, false)
    }
    BlockKind::TwistingVines | BlockKind::TwistingVinesPlant => {
      (0x2A8F88, 0x18605C, PAT_BLADE, false)
    }
    BlockKind::LilyPad => (0x2F7A2D, 0x000000, PAT_PLAIN, false),
    // APPROX colours, own art (R252): the pack has the files, so these
    // are the built-in tiles for a pack without them.
    BlockKind::SmallDripleaf => (0x4E9A3A, 0x2F6B27, PAT_BLADE, false),
    BlockKind::BigDripleaf => (0x5FA83A, 0x3A7A2A, PAT_BLADE, false),
    BlockKind::BigDripleafStem => (0x7A8F4A, 0x4E6A2E, PAT_BLADE, false),
    BlockKind::ChorusPlant => (0x7A5C7E, 0x513A56, PAT_GRAIN, false),
    BlockKind::ChorusFlower => (0x9C6AA0, 0x6B4A70, PAT_SPOTS, false),
    // APPROX colours, own art (R238): the pack has the files. The lime
    // of a sea pickle matches its Lime Dye (L2936, L2854).
    BlockKind::SeaPickle => (0x7DB83A, 0x3F7A22, PAT_SPOTS, false),
    BlockKind::TurtleEgg => turtle_egg(role),
    BlockKind::Frogspawn => (0x9DB59C, 0x4D6B4D, PAT_SPOTS, false),
    BlockKind::Kelp | BlockKind::KelpPlant => {
      (0x2E5B30, 0x000000, PAT_BLADE, false)
    }
    BlockKind::Cocoa => (0x9A6B33, 0x000000, PAT_PLAIN, false),
    BlockKind::SugarCane => (0x88B85E, 0x000000, PAT_BLADE, false),
    BlockKind::BrownMushroom => (0x8C6446, 0x000000, PAT_BLADE, false),
    BlockKind::RedMushroom => (0xC53A2F, 0x000000, PAT_BLADE, false),
    BlockKind::BrownMushroomBlock => (0x9A7452, 0x6E5036, PAT_SPOTS, false),
    BlockKind::RedMushroomBlock => (0xC9463B, 0xE9E4D2, PAT_SPOTS, false),
    BlockKind::MushroomStem => (0xDCD4C0, 0x000000, PAT_PLAIN, false),
    BlockKind::Crop(c) => (crop(c), 0x000000, PAT_BLADE, false),
    BlockKind::PumpkinStem | BlockKind::MelonStem => {
      (0x7E9B3A, 0x000000, PAT_BLADE, false)
    }
    BlockKind::Pumpkin => (0xD9872A, 0x000000, PAT_PLAIN, false),
    BlockKind::CarvedPumpkin => (0xC77A2A, 0x000000, PAT_PLAIN, false),
    BlockKind::JackOLantern => (0xE0A03A, 0x000000, PAT_PLAIN, false),
    BlockKind::Melon => (0x7EA83A, 0x5E8A2A, PAT_SPOTS, false),
    BlockKind::Glass | BlockKind::GlassPane => {
      (0xD9F3FF, 0xB8D8E8, PAT_PANE, false)
    }
    BlockKind::StainedGlass(d) | BlockKind::StainedGlassPane(d) => {
      (dye(d), dye(d), PAT_PANE, false)
    }
    BlockKind::Wool(d)
    | BlockKind::WoolSlab(d)
    | BlockKind::WoolStairs(d)
    | BlockKind::Carpet(d)
    | BlockKind::Concrete(d)
    | BlockKind::ConcreteSlab(d)
    | BlockKind::ConcreteStairs(d)
    | BlockKind::ConcretePowder(d)
    | BlockKind::Bed(d) => (dye(d), 0x000000, PAT_PLAIN, false),
    BlockKind::Terracotta => (0x985A3E, 0x000000, PAT_PLAIN, false),
    BlockKind::DyedTerracotta(d) => (dye(d), 0x000000, PAT_PLAIN, false),
    BlockKind::GlazedTerracotta(d) => (dye(d), 0xE8E8E8, PAT_RINGS, false),
    BlockKind::IronBars => (0x8C8C8C, 0x6A6A6A, PAT_PANE, false),
    BlockKind::IronChain => (0x6A6A6A, 0x000000, PAT_PLAIN, false),
    BlockKind::CopperBlock(s)
    | BlockKind::CutCopper(s)
    | BlockKind::CutCopperStairs(s)
    | BlockKind::CutCopperSlab(s)
    | BlockKind::ChiseledCopper(s)
    | BlockKind::CopperChain(s)
    | BlockKind::LightningRod(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    BlockKind::CopperGrate(s) | BlockKind::CopperBars(s) => {
      (copper(s), 0x4A4A4A, PAT_PANE, false)
    }
    BlockKind::Torch | BlockKind::WallTorch => {
      (0xF2C15C, 0x000000, PAT_PLAIN, false)
    }
    BlockKind::Lantern => (0xC89A4E, 0x000000, PAT_PLAIN, false),
    BlockKind::SoulTorch | BlockKind::SoulWallTorch => {
      (0x5AD5DB, 0x000000, PAT_PLAIN, false)
    }
    BlockKind::SoulLantern => (0x47C6D6, 0x000000, PAT_PLAIN, false),
    BlockKind::CopperTorch | BlockKind::CopperWallTorch => {
      (copper(CopperStage::Unaffected), 0x000000, PAT_PLAIN, false)
    }
    BlockKind::CopperLantern(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    // [L1718][L1725] Copper Bulb: the copper of its stage, and a bright lit
    // role. APPROX colours, own art (R240).
    BlockKind::CopperBulb(s) => copper_bulb(s, role),
    // APPROX colour of undyed wax, own art (R235); the pack has the file.
    BlockKind::Candle => (0xF2EBD2, 0x000000, PAT_PLAIN, false),
    BlockKind::DyedCandle(d) => (dye(d), 0x000000, PAT_PLAIN, false),
    // APPROX colours, own art (R260): the pack has the cake and candle
    // files, which replace these by role (texture_pack.rs). Its top is wax.
    BlockKind::CandleCake => candle_cake(role, 0xF2EBD2),
    BlockKind::DyedCandleCake(d) => candle_cake(role, dye(d)),
    BlockKind::Chest => (0x9B6B30, 0x7A5224, PAT_GRAIN, false),
    // APPROX colours, own art (R242): the pack has the trapped chest sheet,
    // which replaces these faces. A redder wood, so it reads apart from the
    // Chest.
    BlockKind::TrappedChest => (0xA8452E, 0x6E2A1C, PAT_GRAIN, false),
    // [L1718] The copper of its stage (R242). APPROX: the pack has the
    // copper chest sheets, which replace these faces when present.
    BlockKind::CopperChest(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    // APPROX colours, own art (R223): the pack has the barrel textures.
    BlockKind::Barrel => (0x8A6230, 0x6A4A22, PAT_GRAIN, false),
    // APPROX colours, own art (R237): the pack has the box files, which
    // replace these faces. The purple of the undyed box is our own choice.
    BlockKind::ShulkerBox => (0x8E6E8E, 0x000000, PAT_PLAIN, false),
    BlockKind::DyedShulkerBox(d) => (dye(d), 0x000000, PAT_PLAIN, false),
    // APPROX colours, own art (R234): the pack has the front files of these
    // two, which replace the front by name. It has no top or side file, so
    // those faces show this look.
    BlockKind::Dispenser | BlockKind::Dropper => {
      (0x6E6E6E, 0x3B3B3B, PAT_BRICK, false)
    }
    BlockKind::CraftingTable => (0x8A5F30, 0x4A3316, PAT_SPOTS, false),
    BlockKind::Furnace => (0x7A7A7A, 0x3A3A3A, PAT_SPOTS, false),
    BlockKind::BlastFurnace => (0x5B5B5B, 0x7D6A4E, PAT_SPOTS, false),
    BlockKind::Smoker => (0x6F6553, 0x4E4538, PAT_SPOTS, false),
    // Own art, R190: a grey stone body with steel flecks. The pack's
    // own stonecutter textures replace this look by name.
    BlockKind::Stonecutter => (0x7D7F83, 0xB7C0C9, PAT_SPOTS, false),
    // APPROX colours, own art (R231): the pack has the composter textures.
    BlockKind::Composter => composter(role),
    // APPROX colours, own art (R245): the pack has the cauldron and brewing
    // stand textures, which replace these looks by name.
    BlockKind::Cauldron => cauldron(role),
    BlockKind::BrewingStand => brewing_stand(role),
    // APPROX colours, own art (R229): the pack has the spawner textures.
    // Spawner: a dark cage. Trial Spawner and Vault: the colours of their
    // resting files, which the pack replaces by name.
    BlockKind::Spawner => (0x303C44, 0x0B1216, PAT_HOLES, false),
    BlockKind::TrialSpawner => (0x4C5560, 0x2E3A44, PAT_SPOTS, false),
    BlockKind::Vault => (0x5E4A2C, 0xC9A23A, PAT_GRAIN, false),
    // APPROX colours, own art (R232): the pack has the bee nest and
    // beehive files, which replace these by name.
    BlockKind::BeeNest => (0xA8843F, 0x6B4E22, PAT_SPOTS, false),
    BlockKind::Beehive => (0xC29A5B, 0x8F6A3A, PAT_GRAIN, false),
    // APPROX colours, own art (R233): the pack has the files of these
    // utility blocks, which replace these by name.
    BlockKind::NoteBlock => (0x5C3F2A, 0xE0C8A0, PAT_SPOTS, false),
    BlockKind::Jukebox => (0x8A5A3B, 0x4B2E1E, PAT_GRAIN, false),
    BlockKind::SmithingTable => (0x5A4630, 0x9AA3AB, PAT_SPOTS, false),
    BlockKind::FletchingTable => (0x9C7B4F, 0x6E5532, PAT_GRAIN, false),
    BlockKind::CartographyTable => (0x8E6A44, 0x3F6C8A, PAT_GRAIN, false),
    BlockKind::Loom => (0x8C4F3A, 0xD9C7A6, PAT_HOLES, false),
    BlockKind::Grindstone => (0x8A8A8A, 0x5C4A36, PAT_RINGS, false),
    BlockKind::Bookshelf => (0x8E6B3C, 0x000000, PAT_GRAIN, false),
    // APPROX colours, own art (R239): the pack has the chiseled bookshelf
    // files, which replace these by name.
    BlockKind::ChiseledBookshelf => (0x7E5E34, 0x3B2C18, PAT_GRAIN, false),
    // APPROX colours, own art (R239): the pack has the cake files, which
    // replace these by name. The cream and red are our own choice.
    BlockKind::Cake => (0xF4EEDF, 0xE0584F, PAT_PLAIN, false),
    // APPROX colour, own art (R239): the pack has the flower pot file, which
    // replaces this by name.
    BlockKind::FlowerPot => (0xA5532F, 0x7A3A20, PAT_BRICK, false),
    // APPROX colour, own art (R377): a potted plant is the flower pot's box
    // with the pot's colours. The plant itself is not drawn (a gap, L1741).
    BlockKind::Potted(_) => (0xA5532F, 0x7A3A20, PAT_BRICK, false),
    BlockKind::Target => (0xE8DED0, 0xC33A3A, PAT_RINGS, false),
    // APPROX colours, own art (R234): the pack has the observer's front,
    // side, and top files, which replace these by name. Its back file is
    // not drawn.
    BlockKind::Observer => (0x7A7D80, 0x5A3A34, PAT_SPOTS, false),
    // APPROX colours, own art (R309): the pack has the piston files, which
    // replace these faces by name. The wood top and cobble sides are ours.
    BlockKind::Piston => (0x9C7B4E, 0x7A7A7A, PAT_PLAIN, false),
    BlockKind::StickyPiston => (0x9C7B4E, 0x6E9E4E, PAT_PLAIN, false),
    BlockKind::PistonHead => (0x9C7B4E, 0x8A6A3E, PAT_PLAIN, false),
    BlockKind::RedstoneLamp => redstone_lamp(role),
    BlockKind::RedstoneTorch | BlockKind::RedstoneWallTorch => {
      redstone_torch(role)
    }
    // APPROX (R300): the dot's base colour, before its power tint.
    // Grey, as the mesh gives it the colour of its power (R300, R556).
    BlockKind::RedstoneWire => (0xF2F2F2, 0x000000, PAT_PLAIN, true),
    // R301: the pack has a lever picture, which replaces these colours by
    // name (texture_pack.rs). APPROX: the built-in tile is a brown.
    BlockKind::Lever => (0x7B5B3A, 0x000000, PAT_PLAIN, false),
    // R311: the pack has a picture for each, which replaces these colours by
    // name. APPROX: the built-in tiles are a pale grey string and a brown
    // hook.
    BlockKind::Tripwire => (0xB4B4B4, 0x000000, PAT_PLAIN, false),
    BlockKind::TripwireHook => (0x9C7B4E, 0x000000, PAT_PLAIN, false),
    // R372, APPROX: the pack's door files are per half (`_top` and
    // `_bottom`), which the face lookup does not bind, so these are built-in
    // tiles (gap). A wooden door takes its planks, and the Iron Door a grey.
    BlockKind::WoodDoor(w) => wood_planks(w),
    BlockKind::IronDoor => (0xC8C8C8, 0x6E6E6E, PAT_PLAIN, false),
    // R373, APPROX: the pack has a picture for each trapdoor, bound by name
    // (texture_pack.rs), so these colours show only without a pack. A wooden
    // trapdoor takes its planks, and the Iron Trapdoor a grey, as the door.
    BlockKind::WoodTrapdoor(w) => wood_planks(w),
    BlockKind::IronTrapdoor => (0xC8C8C8, 0x6E6E6E, PAT_PLAIN, false),
    // R420, APPROX: the pack's `copper_door_top` and `copper_door_bottom`
    // bind by the face rule (texture_pack.rs) to the thin top and bottom of
    // the panel only, so its large faces are the copper of their stage (gap:
    // no per-half face picture). The copper trapdoor's picture is bound by
    // name, so this shows only without it.
    BlockKind::CopperDoor(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    BlockKind::CopperTrapdoor(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    // R423, APPROX: a waxed door or trapdoor is the copper of its stage, as
    // its unwaxed kind is here (texture_pack.rs `texture_base`).
    BlockKind::WaxedCopperDoor(s) => (copper(s), 0x000000, PAT_PLAIN, false),
    BlockKind::WaxedCopperTrapdoor(s) => {
      (copper(s), 0x000000, PAT_PLAIN, false)
    }
    // R374, APPROX: the pack's sign pictures are the entity files, which
    // bind to no block face, so these are built-in tiles (gap). A sign
    // takes its wood's planks, as the wooden door does. Its item icon is
    // the pack's.
    BlockKind::WoodSign(w)
    | BlockKind::WoodWallSign(w)
    | BlockKind::WoodHangingSign(w)
    | BlockKind::WoodWallHangingSign(w) => wood_planks(w),
    // R375, APPROX: the pack's banner pictures are the entity file and the
    // map icons, which bind to no block face, so both forms show the dye's
    // colour as a built-in tile (gap). Their item icon is built in too.
    BlockKind::Banner(d) | BlockKind::WallBanner(d) => {
      (dye(d), 0x000000, PAT_PLAIN, false)
    }
    // R301: the pack has no button picture, so these are built-in tiles.
    // APPROX colours: a stone grey and a dark blackstone.
    BlockKind::StoneButton => (0x8A8A8A, 0x000000, PAT_PLAIN, false),
    BlockKind::PolishedBlackstoneButton => (
      0x2A2631,
      0x000000,
      PAT_PLAIN,
      false,
    ),
    // R301, APPROX: the built-in tile of the wood's planks, since the pack
    // has no button picture.
    BlockKind::WoodButton(w) => wood_planks(w),
    // R302, APPROX: the pack has no plate picture, so these are built-in
    // tiles. A stone grey, a dark blackstone, the wood's planks, and the
    // gold and iron tones of the weighted plates.
    BlockKind::StonePressurePlate => (0x8A8A8A, 0x000000, PAT_PLAIN, false),
    BlockKind::PolishedBlackstonePressurePlate => {
      (0x2A2631, 0x000000, PAT_PLAIN, false)
    }
    BlockKind::WoodPressurePlate(w) => wood_planks(w),
    BlockKind::LightWeightedPressurePlate => {
      (0xE8C44A, 0x000000, PAT_PLAIN, false)
    }
    BlockKind::HeavyWeightedPressurePlate => {
      (0xC4CAD2, 0x000000, PAT_PLAIN, false)
    }
    // R304, APPROX: the pack has the diode pictures, which replace these
    // colours by name. The built-in tile is a grey slab, red when powered.
    BlockKind::Repeater | BlockKind::Comparator => diode(role),
    // R310, APPROX: the pack has the rail pictures, which replace these
    // colours by name. The built-in rail is a rusted iron; the powered
    // rails are red-gold while powered.
    BlockKind::Rail
    | BlockKind::PoweredRail
    | BlockKind::DetectorRail
    | BlockKind::ActivatorRail => rail(kind, role),
    BlockKind::HayBale => (0xC9A436, 0x9C7B22, PAT_GRAIN, false),
    BlockKind::Ladder => (0x9B7A4B, 0x000000, PAT_GRAIN, false),
    // APPROX colours, own art (R230): the pack has the scaffolding files.
    BlockKind::Scaffolding => (0xC9A95A, 0x8A6A2E, PAT_PANE, false),
    BlockKind::Cobweb => (0xEEEEEE, 0x000000, PAT_HOLES, false),
    BlockKind::Tnt => (0xC62E2E, 0xE8E8E8, PAT_BRICK, false),
    BlockKind::HoneyBlock => (0xE0A526, 0x000000, PAT_PLAIN, false),
    BlockKind::SlimeBlock => (0x6CC05B, 0x000000, PAT_PLAIN, false),
    BlockKind::HoneycombBlock => (0xE8B43C, 0x9A6A14, PAT_HOLES, false),
    BlockKind::Sponge => (0xD1C23B, 0x9C9330, PAT_HOLES, false),
    BlockKind::WetSponge => (0xA9A33A, 0x6E6A22, PAT_HOLES, false),
    BlockKind::DriedKelpBlock => (0x3B4A2A, 0x1E2A14, PAT_GRAIN, false),
    // [L1586] Crying Obsidian: APPROX colours, own art. Light
    // (L1730) and piston immovability (L2265) are outside this row.
    BlockKind::CryingObsidian => (0x231833, 0x6B4A9A, PAT_SPOTS, false),
    // [L1588] Resin Block: APPROX colour, own art. Resin Clump, a
    // separate placed growth, is outside this row.
    BlockKind::ResinBlock => (0xC9782A, 0x000000, PAT_PLAIN, false),
    // [L1586] Dead Tube Coral Block: APPROX colours, own art.
    BlockKind::DeadTubeCoralBlock => (0x6F7E86, 0x566268, PAT_SPOTS, false),
    // [L1586] Dead Brain Coral Block: APPROX colours, own art.
    BlockKind::DeadBrainCoralBlock => (0x8A8478, 0x6C675C, PAT_SPOTS, false),
    // [L1586] Dead Bubble Coral Block: APPROX colours, own art.
    BlockKind::DeadBubbleCoralBlock => {
      (0x7F8284, 0x5E6163, PAT_SPOTS, false)
    }
    // [L1586] Dead Fire Coral Block: APPROX colours, own art.
    BlockKind::DeadFireCoralBlock => (0x857A72, 0x635C56, PAT_SPOTS, false),
    // [L1586] Dead Horn Coral Block: APPROX colours, own art.
    BlockKind::DeadHornCoralBlock => (0x8C8A7C, 0x6A6860, PAT_SPOTS, false),
    // [L1753] Live Tube Coral Block: APPROX colours, own art. Dying
    // without adjacent water is R376 (coral.rs, APPROX delay).
    BlockKind::TubeCoralBlock => (0x2E6BE6, 0x1B3F9E, PAT_SPOTS, false),
    // [L1753] Live Brain Coral Block: APPROX colours, own art. Dying
    // without adjacent water is R376 (coral.rs, APPROX delay).
    BlockKind::BrainCoralBlock => (0xE95CA8, 0xA8337A, PAT_SPOTS, false),
    // [L1753] Live Bubble Coral Block: APPROX colours, own art. Dying
    // without adjacent water is R376 (coral.rs, APPROX delay).
    BlockKind::BubbleCoralBlock => (0x9B4DDB, 0x5E2A8F, PAT_SPOTS, false),
    // [L1753] Live Fire Coral Block: APPROX colours, own art. Dying
    // without adjacent water is R376 (coral.rs, APPROX delay).
    BlockKind::FireCoralBlock => (0xE23B32, 0x8F1F1A, PAT_SPOTS, false),
    // [L1753] Live Horn Coral Block: APPROX colours, own art. Dying
    // without adjacent water is R376 (coral.rs, APPROX delay).
    BlockKind::HornCoralBlock => (0xF7F0B8, 0xD8C75A, PAT_SPOTS, false),
    // [L1753] The coral plants, fans, and wall fans, live and dead, take
    // their type's coral colours (APPROX, R376; see `coral_look`).
    BlockKind::CoralPlant(k) | BlockKind::CoralFan(k) => {
      coral_look(k, false)
    }
    BlockKind::CoralWallFan(k) => coral_look(k, false),
    BlockKind::DeadCoralPlant(k) | BlockKind::DeadCoralFan(k) => {
      coral_look(k, true)
    }
    BlockKind::DeadCoralWallFan(k) => coral_look(k, true),
    // [L1582] Crimson Nylium: APPROX colours, own art. Spread onto
    // Netherrack (a random tick) is not built.
    BlockKind::CrimsonNylium => (0x5E2A20, 0x8A3B2C, PAT_SPOTS, false),
    // [L1582] Warped Nylium: APPROX colours, own art. Spread onto
    // Netherrack (a random tick) is not built.
    BlockKind::WarpedNylium => (0x2A7F78, 0x145C57, PAT_SPOTS, false),
    // [L1759] Nether Wart Block: APPROX colours, own art. Slow sliding
    // (L3804) is outside this row.
    BlockKind::NetherWartBlock => (0x741E1E, 0x561414, PAT_SPOTS, false),
    // [L1759] Warped Wart Block: APPROX colours, own art.
    BlockKind::WarpedWartBlock => (0x1B6B61, 0x14504A, PAT_SPOTS, false),
    // [L1759] Shroomlight: APPROX colours, own art. Light 15 (L1725)
    // and slow sliding (L3804) are outside this row.
    BlockKind::Shroomlight => (0xF0A860, 0xC9803F, PAT_SPOTS, false),
    // [L1637] Ancient Debris: APPROX colours, own art. Furnace and
    // blast smelting (L2932, L2940) are outside this row.
    BlockKind::AncientDebris => (0x5B4A44, 0x9A7762, PAT_SPOTS, false),
    // [L1627] Nether Gold Ore: APPROX colours, own art, gold flecks.
    // Smelting to Gold Ingot (L2932) is outside this row.
    BlockKind::NetherGoldOre => (0x7A3B36, 0xE8C542, PAT_SPOTS, false),
    // [L1636][L2620] Nether Quartz Ore: APPROX base, own art, netherrack
    // red. The accent is the Quartz colour of the trim table (E3D4C4).
    // Smelting to Quartz (L2932) is outside this row (R255).
    BlockKind::NetherQuartzOre => (0x7A3B36, 0xE3D4C4, PAT_SPOTS, false),
    BlockKind::BoneBlock => (0xE3DCC4, 0xB5AC8A, PAT_RINGS, false),
    // [L1541][L1751] Creaking Heart: APPROX colours, own art (R227).
    BlockKind::CreakingHeart => (0x5E3F2A, 0xC7743A, PAT_RINGS, false),
    BlockKind::MossBlock => (0x5F7D2F, 0x41571E, PAT_SPOTS, false),
    BlockKind::AmethystBlock => (0x9A6BC8, 0x6B4A96, PAT_BRICK, false),
    BlockKind::RootedDirt => (0x7A5A3A, 0x5A4129, PAT_SPOTS, false),
    BlockKind::TintedGlass => (0x3A3145, 0x1E1826, PAT_PANE, false),
    BlockKind::SoulSoil => (0x4D3B2E, 0x2E221A, PAT_SPOTS, false),
    BlockKind::PaleMossBlock => (0x8A9182, 0x6C7566, PAT_SPOTS, false),
    BlockKind::MossCarpet => (0x5F7D2F, 0x41571E, PAT_PLAIN, false),
    // APPROX colours, own art (R222): the pack has the textures.
    BlockKind::PaleMossCarpet => (0x8A9182, 0x6C7566, PAT_PLAIN, false),
    BlockKind::Sculk => (0x122B31, 0x0B1C21, PAT_SPOTS, false),
    // APPROX colours, own art (R228): the pack has the textures.
    BlockKind::SculkCatalyst => sculk_catalyst(role),
    BlockKind::SculkShrieker => (0x1F3B42, 0x0D2328, PAT_HOLES, false),
    BlockKind::SculkSensor => (0x14363D, 0x0A2026, PAT_SPOTS, false),
    BlockKind::CalibratedSculkSensor => {
      (0x1B3F4A, 0x0C2A33, PAT_SPOTS, false)
    }
    // APPROX colours, own art (R224): the pack has the textures.
    BlockKind::HangingRoots => (0x8C6E4E, 0x6A5236, PAT_PLAIN, false),
    BlockKind::PaleHangingMoss => (0x9AA08F, 0x7C8270, PAT_SPOTS, false),
    BlockKind::SporeBlossom => (0xE6CF7A, 0xC4A957, PAT_SPOTS, false),
    BlockKind::AmethystCluster => (0xA878D0, 0x7A4FA8, PAT_SPOTS, false),
    BlockKind::LargeAmethystBud => (0xB58AE0, 0x8A5FB8, PAT_SPOTS, false),
    BlockKind::MediumAmethystBud => (0xA878D0, 0x7A4FA8, PAT_SPOTS, false),
    BlockKind::SmallAmethystBud => (0xC8A2E8, 0x9A74C8, PAT_SPOTS, false),
    // APPROX colours, own art (R225): the pack has the textures.
    BlockKind::PinkPetals => (0xE8A8B8, 0xC98497, PAT_SPOTS, false),
    BlockKind::OpenEyeblossom => (0x7A6FC0, 0x5A4F9A, PAT_SPOTS, false),
    BlockKind::ClosedEyeblossom => (0x6F7A8A, 0x505A68, PAT_SPOTS, false),
    BlockKind::GlowLichen => (0xB5D96B, 0x86A848, PAT_SPOTS, false),
    BlockKind::ResinClump => (0xD9762C, 0xA85418, PAT_SPOTS, false),
    BlockKind::SculkVein => (0x122B31, 0x0B1C21, PAT_SPOTS, false),
    // [L817][L1669] Shelf Mushroom: APPROX colours, own art (R226).
    BlockKind::ShelfMushroom => (0xC9B38A, 0x9C8660, PAT_PLAIN, false),
    BlockKind::RedShrub => (0x6B5B2A, 0x000000, PAT_GRASS_EDGE, true),
    BlockKind::ReinforcedDeepslate => (0x3E3E42, 0x25252A, PAT_BRICK, false),
    // APPROX colours, own art (R220): the pack has both textures.
    BlockKind::BuddingAmethyst => (0xA878D0, 0x7A4FA8, PAT_SPOTS, false),
    BlockKind::HeavyCore => (0x4A4C56, 0x2D2F38, PAT_BRICK, false),
    BlockKind::Barrier => (0x000000, 0x000000, PAT_PLAIN, false),
    // [L1725][L1726] End Rod: a pale rod, APPROX colours, own art.
    BlockKind::EndRod => (0xF2EDE2, 0xDCD5C6, PAT_PLAIN, false),
    // [L1716] Lodestone: APPROX colours, own art.
    BlockKind::Lodestone => (0x8C8C8C, 0xB0A9A0, PAT_PLAIN, false),
    // [L1725] Respawn Anchor: APPROX colours, own art (R240). The pack's
    // textures replace it.
    BlockKind::RespawnAnchor => (0x2B1B3D, 0x9B5CFF, PAT_SPOTS, false),
    // [L1679][L1683] Azalea and Flowering Azalea: APPROX colours, own art.
    BlockKind::Azalea => (0x5E7A2E, 0x000000, PAT_BLADE, true),
    BlockKind::FloweringAzalea => (0x7A8F3A, 0xD59BD0, PAT_BLADE, true),
    // [L1687][L1759] The nether plants: APPROX colours, own art.
    BlockKind::CrimsonFungus => (0xB0392A, 0x6B2A20, PAT_SPOTS, false),
    BlockKind::WarpedFungus => (0x2AA69A, 0x1A6F66, PAT_SPOTS, false),
    BlockKind::CrimsonRoots => (0x8A3B2C, 0x5E2A20, PAT_BLADE, false),
    BlockKind::WarpedRoots => (0x2A7F78, 0x145C57, PAT_BLADE, false),
    BlockKind::NetherSprouts => (0x2E8A7A, 0x1F5F55, PAT_BLADE, false),
    BlockKind::Glowstone => (0xF0C46A, 0xB98A34, PAT_SPOTS, false),
    BlockKind::SeaLantern => (0xA6DDD2, 0x5FB3A6, PAT_BRICK, false),
    BlockKind::OchreFroglight => (0xE9B872, 0xB8843F, PAT_GRAIN, false),
    BlockKind::VerdantFroglight => (0xB5D66A, 0x7C9E3A, PAT_GRAIN, false),
    BlockKind::PearlescentFroglight => {
      (0xE7C9E0, 0x9DB6E0, PAT_GRAIN, false)
    }
    // [L1735] Dragon Egg: APPROX colours, own art (R240).
    BlockKind::DragonEgg => (0x1E1B24, 0x6B3FA0, PAT_SPOTS, false),
    // [L1716] Anvil, Chipped Anvil, and Damaged Anvil: APPROX dark iron
    // colours, own art (R243). The pack's top files replace the tops by
    // name, and the anvil file is the side of all three.
    BlockKind::Anvil => (0x4A4A50, 0x2F2F35, PAT_PLAIN, false),
    BlockKind::ChippedAnvil => (0x55534F, 0x34322F, PAT_BRICK, false),
    BlockKind::DamagedAnvil => (0x5E5A55, 0x3B3834, PAT_SPOTS, false),
    // APPROX colours, own art (R244): the pack has the enchanting table's
    // top, side, and bottom files, which replace these by name. The book is
    // a special model that is not built (L6110).
    BlockKind::EnchantingTable => (0x6B1E24, 0x2D1B3D, PAT_SPOTS, false),
    // APPROX colours, own art (R244): the pack has the crafter's top,
    // bottom, and north front files, which replace these by name. Its sides
    // keep these colours.
    BlockKind::Crafter => (0x6F6A63, 0x4B4640, PAT_BRICK, false),
    // APPROX colours, own art (R246): the spec gives no colours, and the
    // pack has the hopper, lectern, and bell files, which replace these by
    // name. The hopper's inside is its inner role, which is darker.
    BlockKind::Hopper => hopper(role),
    BlockKind::Lectern => (0x9C7447, 0x6B4D2C, PAT_GRAIN, false),
    BlockKind::Bell => (0xD9A93A, 0x9A7422, PAT_PLAIN, false),
    // APPROX colours, own art (R258): the pack has beacon.png and
    // conduit.png, which replace these tiles by name, so these colours show
    // only where the pack has no picture.
    BlockKind::Beacon => (0xB8F2F0, 0x6ED3DE, PAT_PLAIN, false),
    BlockKind::Conduit => (0x2E6F80, 0x17434F, PAT_SPOTS, false),
    // APPROX colours, own art (R250): the pack has a picture for each state
    // of the pointed dripstone and the sulfur spike, which replace these by
    // role. Without them the tiles keep these colours.
    BlockKind::PointedDripstone => (0x8C7A6A, 0x5E4F41, PAT_GRAIN, false),
    BlockKind::SulfurSpike => (0xD6C24C, 0x9E8F2E, PAT_SPOTS, false),
    // APPROX colours, own art (R250): the pack has one picture for the dry
    // Potent Sulfur, which replaces these by name.
    BlockKind::PotentSulfur => (0xE2D55A, 0x8F7F2C, PAT_SPOTS, false),
    // APPROX colours, own art (R253): the pack has the campfire log files,
    // which replace these by name, and the lit role is the lit log.
    BlockKind::Campfire => campfire(role),
    BlockKind::SoulCampfire => soul_campfire(role),
    // APPROX colours, own art (R253): the pack's pot pictures are the
    // entity files, which replace these tiles (texture_pack.rs).
    BlockKind::DecoratedPot => (0x8C4A2A, 0x5A2C18, PAT_BRICK, false),
    // APPROX colours, own art (R253): the pack has the four hydration
    // states' pictures, which replace these tiles by role (texture_pack.rs).
    BlockKind::DriedGhast => (0xB8A070, 0x7A6A3E, PAT_SPOTS, false),
    // APPROX colours, own art (R306): the pack has the detector's top, side,
    // and inverted top, which replace these tiles by role (texture_pack.rs).
    BlockKind::DaylightDetector => daylight_detector(role),
    // APPROX colours, own art (R528): the pack has the files these blocks
    // alias (texture_pack.rs), so these are the built-in tiles for a pack
    // without them. A warded block looks as its ordinary counterpart.
    BlockKind::WardedStoneBricks | BlockKind::WardedStoneBrickStairs => {
      rock(RockKind::StoneBricks)
    }
    BlockKind::WardedMossyStoneBricks => rock(RockKind::MossyStoneBricks),
    BlockKind::WardedCrackedStoneBricks => {
      rock(RockKind::CrackedStoneBricks)
    }
    BlockKind::WardedDeepslateBricks
    | BlockKind::WardedDeepslateBrickStairs => {
      rock(RockKind::DeepslateBricks)
    }
    BlockKind::WardedCrackedDeepslateBricks => {
      rock(RockKind::CrackedDeepslateBricks)
    }
    BlockKind::WardedObsidian => (0x14101F, 0x2B2140, PAT_SPOTS, false),
    BlockKind::WardedGrate => {
      (copper(CopperStage::Unaffected), 0x4A4A4A, PAT_PANE, false)
    }
    // A violet glass, apart from the grate (R528).
    BlockKind::Ward => (0x9B4DDB, 0xD7B0F5, PAT_PANE, false),
    BlockKind::Brazier => brazier(role),
    BlockKind::Pedestal => rock(RockKind::QuartzBlock),
    BlockKind::KeystonePedestal => rock(RockKind::ChiseledQuartzBlock),
    BlockKind::ProvisionChest => (0x8A6230, 0x6A4A22, PAT_GRAIN, false),
    // The Warded Lamp looks as the Redstone Lamp (R531).
    BlockKind::WardedLamp => redstone_lamp(role),
    // The blocks of the great End ship (R600, APPROX): each looks as the
    // blocks whose files it takes (texture_pack.rs).
    BlockKind::ShipLamp => ship_crystal(role == ROLE_LIT),
    BlockKind::WingLoom => wing_loom(role),
    BlockKind::WingMount => {
      (mineral(MineralKind::Gold), 0x000000, PAT_PLAIN, false)
    }
    BlockKind::Helm => stripped_log(WoodType::Cherry, role),
    // Its metal. Its tiles are pictures of their own (`gate_art.rs`, R632).
    BlockKind::WingGate => (0x18_14_23, 0x27_20_37, PAT_PLAIN, false),
    // A tally gate is in no mesh, and its pictures lie in a section of their
    // own, so these tiles are seen nowhere (R695, APPROX): the stone of its
    // wall.
    BlockKind::TallyGate => rock(RockKind::StoneBricks),
  }
}

/// The look of the crystal of a great End ship, in her lamps and in the top
/// of her Wing Loom (R600, APPROX): violet stone while it is dark, so that
/// the vein in the floor is seen from the first visit, and a pale light
/// while it is lit.
fn ship_crystal(lit: bool) -> Look {
  if lit {
    look(BlockKind::PearlescentFroglight, ROLE_SIDE)
  } else {
    look(BlockKind::AmethystBlock, ROLE_SIDE)
  }
}

/// The look of a Wing Loom (R600, APPROX): purpur sides, and the crystal of
/// the ship on its top, which is the filled top while it works.
fn wing_loom(role: usize) -> Look {
  match role {
    ROLE_TOP => ship_crystal(false),
    ROLE_TOP_FILLED => ship_crystal(true),
    _ => rock(RockKind::PurpurPillar),
  }
}

/// The look of a Sculk Catalyst (R228, R679): APPROX colours, own art. In
/// bloom its top and its sides are bright.
fn sculk_catalyst(role: usize) -> Look {
  match role {
    ROLE_TOP_FILLED | ROLE_LIT => (0x2FA9A6, 0xB9F2E4, PAT_SPOTS, false),
    _ => (0x1B4E57, 0x0E3A42, PAT_SPOTS, false),
  }
}

/// The look of a Brazier (R528): APPROX colours, own art. Its bowl is dark
/// iron, and its lit role is a bright ember colour.
fn brazier(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xFF8A2A, 0xFFD15C, PAT_SPOTS, false)
  } else {
    (0x2E2E33, 0x55555C, PAT_SPOTS, false)
  }
}

/// The look of a Campfire (R253): APPROX colours, own art. Its logs are dark
/// wood, and its lit role is a bright fire colour, which the pack's lit log
/// file replaces.
fn campfire(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xFF8A2A, 0xFFD15C, PAT_SPOTS, false)
  } else {
    (0x5A3A1E, 0x2E1D0F, PAT_GRAIN, false)
  }
}

/// The look of a Soul Campfire (R253): APPROX colours, own art. Its logs are
/// dark stone-blue, and its lit role is a cyan fire colour.
fn soul_campfire(role: usize) -> Look {
  if role == ROLE_LIT {
    (0x5FD8E8, 0x9AF0FF, PAT_SPOTS, false)
  } else {
    (0x3D4A55, 0x1E2A33, PAT_GRAIN, false)
  }
}

/// The look of a Candle Cake (R260): APPROX colours, own art. Its sides are
/// the cake's cream and red, its top is the candle's wax (`wax`), and its
/// lit role is a bright flame.
fn candle_cake(role: usize, wax: u32) -> Look {
  match role {
    ROLE_TOP => (wax, 0x000000, PAT_PLAIN, false),
    ROLE_LIT => (0xFFD15C, 0xFF8A2A, PAT_SPOTS, false),
    _ => (0xF4EEDF, 0xE0584F, PAT_PLAIN, false),
  }
}

/// The look of a Hopper (R246): APPROX colours, own art. Its inside (the
/// inner role, seen through the top of its bowl) is darker than its outside.
fn hopper(role: usize) -> Look {
  match role {
    ROLE_INNER => (0x3B3B3F, 0x2A2A2E, PAT_PLAIN, false),
    _ => (0x6E6E74, 0x4B4B50, PAT_PLAIN, false),
  }
}

/// The look of an End Portal Frame (R229): APPROX colours, own art. Its
/// filled top is its top with a bright eye in the middle.
fn end_portal_frame(role: usize) -> Look {
  match role {
    ROLE_TOP => (0x3E6B5C, 0x2A4A40, PAT_PLAIN, false),
    ROLE_TOP_FILLED => (0x3E6B5C, 0x4FE3B5, PAT_SPOTS, false),
    _ => (0xD8D49A, 0x8E8B57, PAT_SPOTS, false),
  }
}

/// The look of a Composter (R231): APPROX colours, own art. Its filled top
/// (level 8) is green, for the compost it holds.
fn composter(role: usize) -> Look {
  match role {
    ROLE_TOP => (0x7C5A32, 0x4B3420, PAT_GRAIN, false),
    ROLE_TOP_FILLED => (0x5E8A2E, 0x3E6B1C, PAT_SPOTS, false),
    _ => (0x8B6B3E, 0x5A4026, PAT_GRAIN, false),
  }
}

/// The look of a Daylight Detector (R306): APPROX colours, own art. Its top
/// is a pale sensor, and its inverted top (`ROLE_TOP_FILLED`) a dark blue.
fn daylight_detector(role: usize) -> Look {
  match role {
    ROLE_TOP => (0xB9AE8A, 0x6E6650, PAT_PLAIN, false),
    ROLE_TOP_FILLED => (0x2C3A66, 0x7FA3E8, PAT_PLAIN, false),
    _ => (0x8C7C60, 0x564A38, PAT_GRAIN, false),
  }
}

/// The look of a Cauldron (R245): APPROX colours, own art. Its inside floor
/// is a dark iron-grey, and its walls and top are a lighter grey.
fn cauldron(role: usize) -> Look {
  match role {
    ROLE_INNER => (0x3A3E44, 0x2A2D32, PAT_PLAIN, false),
    _ => (0x6A6F76, 0x4A4E54, PAT_PLAIN, false),
  }
}

/// The look of a Brewing Stand (R245): APPROX colours, own art. Its base is
/// a grey stone and its rod a brass tone.
fn brewing_stand(role: usize) -> Look {
  match role {
    ROLE_BASE => (0x6E6E6E, 0x4A4A4A, PAT_BRICK, false),
    _ => (0xB08A4E, 0x6B4E2A, PAT_PLAIN, false),
  }
}

/// The look of a Cave Vines (R251): APPROX colours, own art. The plain
/// strands are green, and the lit role shows red berries.
fn cave_vines(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xD9552B, 0x8E2F1A, PAT_SPOTS, false)
  } else {
    (0x5E8C3A, 0x3D5E26, PAT_BLADE, false)
  }
}

/// The look of a Turtle Egg (R238): APPROX colours, own art. The plain egg
/// is a pale green-white, and the two cracked stages show darker spots.
fn turtle_egg(role: usize) -> Look {
  match role {
    ROLE_CRACKED_SLIGHT => (0xD9D6B0, 0x6E6A3C, PAT_SPOTS, false),
    ROLE_CRACKED_VERY => (0xC4BE94, 0x4A4628, PAT_SPOTS, false),
    _ => (0xE4E6C8, 0x9AA27A, PAT_SPOTS, false),
  }
}

/// The look of a Copper Bulb (R240): APPROX colours, own art. Its lit role
/// is bright, and its other roles are the copper of its stage.
fn copper_bulb(s: CopperStage, role: usize) -> Look {
  if role == ROLE_LIT {
    (0xFFE9A8, 0xF2C15C, PAT_PLAIN, false)
  } else {
    (copper(s), 0x000000, PAT_PLAIN, false)
  }
}

/// The look of a Repeater or a Comparator (R304): APPROX colours, own art,
/// for a pack without its pictures. The powered role is a bright red, and
/// the other roles a grey.
fn diode(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xC23A2E, 0xFFB0A0, PAT_PLAIN, false)
  } else {
    (0x8A8A8A, 0x000000, PAT_PLAIN, false)
  }
}

/// The look of a rail (R310): APPROX colours, own art, for a pack without
/// its pictures. The plain rails are a rusted iron. A Powered, Detector, or
/// Activator Rail is red-gold in the lit role (its powered picture), and
/// rusted iron otherwise.
fn rail(kind: BlockKind, role: usize) -> Look {
  let powered_kind = kind.is_chain_rail() || kind.is_detector_rail();
  if powered_kind && role == ROLE_LIT {
    (0xD9A23A, 0x6B4A10, PAT_PLAIN, false)
  } else {
    (0x8C6B3E, 0x4A3A22, PAT_PLAIN, false)
  }
}

/// The look of a Redstone Torch (R303): APPROX colours, own art, for a pack
/// without its pictures. The lit role is bright red, and the unlit roles a
/// dark red.
fn redstone_torch(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xFF4B3A, 0xFFB0A0, PAT_PLAIN, false)
  } else {
    (0x4A1A16, 0x000000, PAT_PLAIN, false)
  }
}

/// The look of a Redstone Lamp (R233): APPROX colours, own art. Its lit
/// role is bright, and its other roles are a dull cube.
fn redstone_lamp(role: usize) -> Look {
  if role == ROLE_LIT {
    (0xFFE08A, 0xFFB347, PAT_SPOTS, false)
  } else {
    (0x6E5A4A, 0x8F3A2A, PAT_SPOTS, false)
  }
}

/// The grass block: a grey top for the tint, a dirt side with green
/// edge, and plain dirt below.
fn grass_block(role: usize) -> Look {
  match role {
    ROLE_TOP => (0xB8B8B8, 0x000000, PAT_PLAIN, true),
    ROLE_SIDE => (0x866043, 0x6DA13A, PAT_GRASS_EDGE, false),
    _ => (0x866043, 0x000000, PAT_PLAIN, false),
  }
}

/// A log: bark on the sides, rings on the ends.
fn log(w: WoodType, role: usize) -> Look {
  let (bark, rings, _) = wood(w);
  if role == ROLE_SIDE {
    (bark, 0x000000, PAT_GRAIN, false)
  } else {
    (rings, bark, PAT_RINGS, false)
  }
}

/// A stripped log: the pale wood inside, rings on the ends.
fn stripped_log(w: WoodType, role: usize) -> Look {
  let (_, rings, planks) = wood(w);
  if role == ROLE_SIDE {
    (planks, 0x000000, PAT_GRAIN, false)
  } else {
    (rings, planks, PAT_RINGS, false)
  }
}

/// The planks colour of `w` with grain.
fn wood_planks(w: WoodType) -> Look {
  (wood(w).2, 0x000000, PAT_GRAIN, false)
}

/// The bark, ring, and planks colours of a wood (R21).
fn wood(w: WoodType) -> (u32, u32, u32) {
  match w {
    WoodType::Oak => (0x6B5230, 0xB89A60, 0xB8945F),
    WoodType::Spruce => (0x4A3620, 0x8A6A3E, 0x7A5B35),
    WoodType::Birch => (0xD9D5CB, 0xC8B47F, 0xD2BD8A),
    WoodType::Jungle => (0x5B4424, 0xA27A4A, 0xB08A5C),
    WoodType::Acacia => (0x6F6257, 0xB06A3E, 0xB36A3C),
    WoodType::Cherry => (0x5B3A44, 0xE5B3C2, 0xE2B2C3),
    WoodType::DarkOak => (0x3B2A18, 0x5E4429, 0x4A3318),
    WoodType::PaleOak => (0xD0CBC5, 0xB5ADA6, 0xD9D4CE),
    WoodType::Mangrove => (0x4D2D24, 0x9B4C40, 0x7C3A32),
    WoodType::Poplar => (0x7B7A4F, 0xC4B86F, 0xB7A863),
    // [L1649][L1650] Bamboo: APPROX colours, own art.
    WoodType::Bamboo => (0x7D9B3A, 0xE0D08A, 0xD9C77E),
    // [L1650][L1759] Crimson: APPROX colours, own art.
    WoodType::Crimson => (0x5E2C3F, 0x9E5673, 0x8A4663),
    // [L1650][L1759] Warped: APPROX colours, own art.
    WoodType::Warped => (0x1F4E4B, 0x3F978A, 0x3A8A7E),
  }
}

/// The base colour and tint flag of a leaf block (Spec 13.1.7).
///
/// Most leaves are greyscale and take the foliage tint; cherry and the
/// poplar colours are fixed.
fn leaves(l: LeafType) -> Look {
  let (base, tinted) = match l {
    LeafType::Oak
    | LeafType::Spruce
    | LeafType::Birch
    | LeafType::Jungle
    | LeafType::Acacia
    | LeafType::DarkOak
    | LeafType::PaleOak
    | LeafType::Mangrove => (0xB5B5B5, true),
    LeafType::Cherry => (0xE7A9C0, false),
    LeafType::RedPoplar => (0xB5382A, false),
    LeafType::OrangePoplar => (0xD9822B, false),
    LeafType::YellowPoplar => (0xE0C23A, false),
    LeafType::Azalea => (0x6F8F2F, true),
    LeafType::FloweringAzalea => (0x8FA03A, true),
  };
  (base, 0x000000, PAT_HOLES, tinted)
}

/// The colour and pattern of a stone or rock block (Spec 4.4.1, R21).
fn rock(r: RockKind) -> Look {
  let (base, accent, pattern) = match r {
    RockKind::Stone => (0x7D7D7D, 0x000000, PAT_PLAIN),
    RockKind::Cobblestone => (0x6E6E6E, 0x4A4A4A, PAT_SPOTS),
    RockKind::MossyCobblestone => (0x6B7A60, 0x4F5C46, PAT_SPOTS),
    // [L1581] Blackstone: APPROX colours, own art.
    RockKind::Blackstone => (0x2B2730, 0x1A171E, PAT_SPOTS),
    // [L1581] Polished Blackstone: APPROX colour, own art.
    RockKind::PolishedBlackstone => (0x3A3540, 0x000000, PAT_PLAIN),
    // [L1581] Polished Blackstone Bricks: APPROX colours, own art.
    RockKind::PolishedBlackstoneBricks => (0x332D38, 0x221E26, PAT_BRICK),
    // [L1581] Cracked Polished Blackstone Bricks: APPROX colours, own
    // art. Worldgen cracking (L1127) is outside this row.
    RockKind::CrackedPolishedBlackstoneBricks => {
      (0x2A2530, 0x1B171E, PAT_BRICK)
    }
    // [L1581] Chiseled Polished Blackstone: APPROX colour, own art.
    RockKind::ChiseledPolishedBlackstone => (0x3D3745, 0x000000, PAT_PLAIN),
    // [L1581] Gilded Blackstone: APPROX colours, own art, gold flecks.
    RockKind::GildedBlackstone => (0x2B2730, 0xE8C542, PAT_SPOTS),
    // [L1582] Basalt: APPROX colours, own art.
    RockKind::Basalt => (0x47474D, 0x2F2F35, PAT_SPOTS),
    // [L1582] Polished Basalt: APPROX colour, own art.
    RockKind::PolishedBasalt => (0x5A5A62, 0x000000, PAT_PLAIN),
    // [L1582] Smooth Basalt: APPROX colour, own art. Geode shell
    // (L883) is outside this row.
    RockKind::SmoothBasalt => (0x4E4E56, 0x000000, PAT_PLAIN),
    // [L1582] Netherrack: APPROX colours, own art. Infiniburn
    // (L90, L2023) is not built.
    RockKind::Netherrack => (0x7A3B36, 0x4E2420, PAT_SPOTS),
    // [L1583] End Stone: APPROX colours, own art.
    RockKind::EndStone => (0xDCD9A2, 0xC7C38C, PAT_SPOTS),
    // [L1583] End Stone Bricks: APPROX colours, own art.
    RockKind::EndStoneBricks => (0xDCD8A0, 0xB9B57F, PAT_BRICK),
    // [L1583] Purpur Block: APPROX colour, own art.
    RockKind::PurpurBlock => (0xA57EA6, 0x000000, PAT_PLAIN),
    // [L1583] Purpur Pillar: APPROX colour, own art. Axis block.
    RockKind::PurpurPillar => (0xA67DA5, 0x000000, PAT_GRAIN),
    // [L1584] Quartz Block: APPROX colour, own art.
    RockKind::QuartzBlock => (0xEDE8E0, 0x000000, PAT_PLAIN),
    // [L1584] Chiseled Quartz Block: APPROX colour, own art.
    RockKind::ChiseledQuartzBlock => (0xE3DED6, 0x000000, PAT_PLAIN),
    // [L1584] Quartz Pillar: APPROX colour, own art. Axis block.
    RockKind::QuartzPillar => (0xE6E1D8, 0x000000, PAT_GRAIN),
    // [L1584] Quartz Bricks: APPROX colours, own art.
    RockKind::QuartzBricks => (0xE8E3DB, 0xD2CCC2, PAT_BRICK),
    // [L1576] Smooth Quartz Block: APPROX colour, own art (R219). Its
    // textures come from the Quartz Block's bottom file.
    RockKind::SmoothQuartz => (0xEDE8E0, 0x000000, PAT_PLAIN),
    // [L1577] The infested blocks look like their hosts: the same colours
    // and patterns as the host (R220).
    RockKind::InfestedStone => (0x7D7D7D, 0x000000, PAT_PLAIN),
    RockKind::InfestedCobblestone => (0x6E6E6E, 0x4A4A4A, PAT_SPOTS),
    RockKind::InfestedStoneBricks => (0x767676, 0x5C5C5C, PAT_BRICK),
    RockKind::InfestedMossyStoneBricks => (0x6A7560, 0x535C4A, PAT_BRICK),
    RockKind::InfestedCrackedStoneBricks => (0x707070, 0x575757, PAT_BRICK),
    RockKind::InfestedChiseledStoneBricks => (0x7A7A7A, 0x000000, PAT_PLAIN),
    RockKind::InfestedDeepslate => (0x4E4E54, 0x000000, PAT_PLAIN),
    // [L1585] Prismarine: APPROX colours, own art.
    RockKind::Prismarine => (0x63A597, 0x4B8C7F, PAT_SPOTS),
    // [L1585] Prismarine Bricks: APPROX colours, own art.
    RockKind::PrismarineBricks => (0x6AB0A0, 0x3F8A7C, PAT_BRICK),
    // [L1585] Dark Prismarine: APPROX colours, own art.
    RockKind::DarkPrismarine => (0x2F5E54, 0x1E4139, PAT_SPOTS),
    // [L1585] Nether Bricks: APPROX colours, own art.
    RockKind::NetherBricks => (0x3E2226, 0x2A1518, PAT_BRICK),
    // [L1585] Red Nether Bricks: APPROX colours, own art.
    RockKind::RedNetherBricks => (0x5A1B1F, 0x3D1114, PAT_BRICK),
    // [L1585] Chiseled Nether Bricks: APPROX colour, own art.
    RockKind::ChiseledNetherBricks => (0x3A2024, 0x000000, PAT_PLAIN),
    // [L1585] Cracked Nether Bricks: APPROX colours, own art.
    RockKind::CrackedNetherBricks => (0x372025, 0x241216, PAT_BRICK),
    // [L1585] Resin Bricks: APPROX colours, own art.
    RockKind::ResinBricks => (0xC96F2A, 0x9E5420, PAT_BRICK),
    // [L1585] Chiseled Resin Bricks: APPROX colour, own art.
    RockKind::ChiseledResinBricks => (0xC56B26, 0x000000, PAT_PLAIN),
    // [L1587] Sulfur: APPROX colours, own art. Potent Sulfur and
    // Sulfur Spike are separate and not in this row.
    RockKind::Sulfur => (0xD5C44A, 0xB5A335, PAT_SPOTS),
    // [L1587] Polished Sulfur: APPROX colour, own art.
    RockKind::PolishedSulfur => (0xD8CB5E, 0x000000, PAT_PLAIN),
    // [L1587] Sulfur Bricks: APPROX colours, own art.
    RockKind::SulfurBricks => (0xD2C24E, 0xAEA13A, PAT_BRICK),
    // [L1587] Chiseled Sulfur: APPROX colour, own art.
    RockKind::ChiseledSulfur => (0xCCBD4A, 0x000000, PAT_PLAIN),
    // [L1587] Cinnabar: APPROX colours, own art.
    RockKind::Cinnabar => (0xA93A2A, 0x7A2519, PAT_SPOTS),
    // [L1587] Polished Cinnabar: APPROX colour, own art.
    RockKind::PolishedCinnabar => (0xB24430, 0x000000, PAT_PLAIN),
    // [L1587] Cinnabar Bricks: APPROX colours, own art.
    RockKind::CinnabarBricks => (0xA8402E, 0x7E2C20, PAT_BRICK),
    // [L1587] Chiseled Cinnabar: APPROX colour, own art.
    RockKind::ChiseledCinnabar => (0xA3402C, 0x000000, PAT_PLAIN),
    RockKind::SmoothStone => (0x9A9A9A, 0x000000, PAT_PLAIN),
    RockKind::StoneBricks => (0x767676, 0x5C5C5C, PAT_BRICK),
    RockKind::MossyStoneBricks => (0x6A7560, 0x535C4A, PAT_BRICK),
    RockKind::CrackedStoneBricks => (0x707070, 0x575757, PAT_BRICK),
    RockKind::ChiseledStoneBricks => (0x7A7A7A, 0x000000, PAT_PLAIN),
    RockKind::Granite => (0x9A6B55, 0x000000, PAT_PLAIN),
    RockKind::PolishedGranite => (0xA56F58, 0x000000, PAT_PLAIN),
    RockKind::Diorite => (0xBDBDBD, 0x000000, PAT_PLAIN),
    RockKind::PolishedDiorite => (0xC4C4C4, 0x000000, PAT_PLAIN),
    RockKind::Andesite => (0x8A8A8A, 0x000000, PAT_PLAIN),
    RockKind::PolishedAndesite => (0x919191, 0x000000, PAT_PLAIN),
    RockKind::Deepslate => (0x4E4E54, 0x000000, PAT_PLAIN),
    RockKind::CobbledDeepslate => (0x47474D, 0x3A3A40, PAT_SPOTS),
    RockKind::PolishedDeepslate => (0x505057, 0x000000, PAT_PLAIN),
    RockKind::DeepslateBricks => (0x44444A, 0x36363B, PAT_BRICK),
    RockKind::CrackedDeepslateBricks => (0x3F3F45, 0x33333A, PAT_BRICK),
    RockKind::DeepslateTiles => (0x3A3A40, 0x2E2E33, PAT_BRICK),
    RockKind::CrackedDeepslateTiles => (0x393940, 0x2D2D32, PAT_BRICK),
    RockKind::ChiseledDeepslate => (0x4B4B51, 0x000000, PAT_PLAIN),
    RockKind::Tuff => (0x6C6F68, 0x000000, PAT_PLAIN),
    RockKind::PolishedTuff => (0x717468, 0x000000, PAT_PLAIN),
    RockKind::ChiseledTuff => (0x6D7068, 0x000000, PAT_PLAIN),
    RockKind::TuffBricks => (0x66695F, 0x575A51, PAT_BRICK),
    RockKind::ChiseledTuffBricks => (0x686B62, 0x000000, PAT_PLAIN),
    RockKind::Calcite => (0xDCE0DA, 0x000000, PAT_PLAIN),
    RockKind::DripstoneBlock => (0x8A6F5A, 0x000000, PAT_PLAIN),
    RockKind::Sandstone => (0xD9CB94, 0x000000, PAT_PLAIN),
    RockKind::ChiseledSandstone => (0xD6C98E, 0x000000, PAT_PLAIN),
    RockKind::CutSandstone => (0xDCD09C, 0x000000, PAT_PLAIN),
    RockKind::SmoothSandstone => (0xDED3A0, 0x000000, PAT_PLAIN),
    RockKind::RedSandstone => (0xB7622C, 0x000000, PAT_PLAIN),
    RockKind::ChiseledRedSandstone => (0xB26129, 0x000000, PAT_PLAIN),
    RockKind::CutRedSandstone => (0xBA6A34, 0x000000, PAT_PLAIN),
    RockKind::SmoothRedSandstone => (0xBD6E36, 0x000000, PAT_PLAIN),
    RockKind::Bricks => (0x966050, 0x7A4D3D, PAT_BRICK),
    RockKind::MudBricks => (0x6E5843, 0x5A4836, PAT_BRICK),
  };
  (base, accent, pattern, false)
}

/// The speckle colour of an ore in stone (Spec 4.4.4, R21).
fn ore_accent(o: OreKind) -> u32 {
  match o {
    OreKind::Coal => 0x202020,
    OreKind::Iron => 0xD3A88B,
    OreKind::Copper => 0xC77A4C,
    OreKind::Gold => 0xE8C542,
    OreKind::Redstone => 0xB82424,
    OreKind::Lapis => 0x2D5DB8,
    OreKind::Diamond => 0x6DE3E8,
    OreKind::Emerald => 0x2DBE5B,
  }
}

/// The colour of a mineral block (Spec 4.4.4, R21).
fn mineral(m: MineralKind) -> u32 {
  match m {
    MineralKind::Coal => 0x1B1B1B,
    MineralKind::Iron => 0xD8D8D8,
    MineralKind::Gold => 0xF5DD4F,
    MineralKind::Redstone => 0xA81E1E,
    MineralKind::Lapis => 0x2A54A8,
    MineralKind::Diamond => 0x63D8DF,
    MineralKind::Emerald => 0x27B05A,
    MineralKind::RawIron => 0xB58E70,
    MineralKind::RawCopper => 0xB8714A,
    MineralKind::RawGold => 0xDCB640,
    MineralKind::Netherite => 0x42393D,
  }
}

/// The colour of a flower, one per variant (Spec 4.4.7, R21).
fn small_flower(f: SmallFlower) -> u32 {
  match f {
    SmallFlower::Dandelion => 0xF2D21A,
    SmallFlower::Poppy => 0xD0211E,
    SmallFlower::BlueOrchid => 0x3FB6D9,
    SmallFlower::Allium => 0xB05AE0,
    SmallFlower::AzureBluet => 0xE3EEEB,
    SmallFlower::RedTulip => 0xC02A22,
    SmallFlower::OrangeTulip => 0xE27B2B,
    SmallFlower::WhiteTulip => 0xE8E8E8,
    SmallFlower::PinkTulip => 0xE890A4,
    SmallFlower::OxeyeDaisy => 0xF3F3F3,
    SmallFlower::Cornflower => 0x3A5BD0,
    SmallFlower::LilyOfTheValley => 0xF5F5F5,
    SmallFlower::Torchflower => 0xE8A13A,
    SmallFlower::GoldenDandelion => 0xF8D048,
    // APPROX: a near-black plum for the Wither Rose, as its pack picture
    // is a dark red bloom on a dark stem (R259).
    SmallFlower::WitherRose => 0x2B1B1F,
  }
}

/// The colour of a two-block flower (Spec 4.4.7, R21).
fn tall_flower(t: TallFlower) -> u32 {
  match t {
    TallFlower::Sunflower => 0xF6CD1E,
    TallFlower::Lilac => 0xB58DD6,
    TallFlower::RoseBush => 0xB8222A,
    TallFlower::Peony => 0xE9A3C8,
  }
}

/// The built-in colour of a crop (Spec 4.4.7, R21), which its stage tiles
/// take where the pack has no picture of the stage (R468).
fn crop(c: CropKind) -> u32 {
  match c {
    CropKind::Wheat => 0xC9A94A,
    CropKind::Carrots => 0xE0802B,
    CropKind::Potatoes => 0xB48B44,
    CropKind::Beetroots => 0x8A2A3A,
    // APPROX: own colour for Nether Wart (R256), a dark red stalk.
    CropKind::NetherWart => 0x7A1E24,
  }
}

/// The number of crop stage tiles: one for each stage of each crop, from
/// stage 0 to the crop's `max_age` (L1689, L1687, R468).
fn crop_stage_count() -> usize {
  CropKind::ALL
    .iter()
    .map(|kind| usize::from(kind.max_age()) + 1)
    .sum()
}

/// The offset of the first stage tile of `kind` among the crop stage
/// tiles, the crops taken in `CropKind::ALL` order (R468).
fn crop_stage_offset(kind: CropKind) -> usize {
  CropKind::ALL
    .iter()
    .take_while(|other| **other != kind)
    .map(|other| usize::from(other.max_age()) + 1)
    .sum()
}

/// The dye colour of a dyed block (Spec 4.4.9, R21).
pub(crate) fn dye(d: DyeColor) -> u32 {
  match d {
    DyeColor::White => 0xE9ECEC,
    DyeColor::Orange => 0xF07613,
    DyeColor::Magenta => 0xBD44B3,
    DyeColor::LightBlue => 0x3AA8D8,
    DyeColor::Yellow => 0xF8C627,
    DyeColor::Lime => 0x70B919,
    DyeColor::Pink => 0xED8DAC,
    DyeColor::Gray => 0x3E4447,
    DyeColor::LightGray => 0x8E8E86,
    DyeColor::Cyan => 0x158991,
    DyeColor::Purple => 0x792AAC,
    DyeColor::Blue => 0x35399D,
    DyeColor::Brown => 0x724728,
    DyeColor::Green => 0x546D1B,
    DyeColor::Red => 0xA12722,
    DyeColor::Black => 0x141519,
  }
}

/// The colour of copper at one oxidation stage (Spec 4.4.10, R21).
fn copper(s: CopperStage) -> u32 {
  match s {
    CopperStage::Unaffected => 0xC0734B,
    CopperStage::Exposed => 0xA0805E,
    CopperStage::Weathered => 0x6FA58B,
    CopperStage::Oxidized => 0x52B39A,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::glass_art::GLASS_EDGE;
  use crate::texture_pack_image::encode_png;

  #[test]
  fn r254_the_portal_swirl_moves_and_is_translucent() {
    let content = Content::get();
    let mut atlas = TextureAtlas::build(content);
    let portal = content.blocks.id(BlockKind::NetherPortal);
    let id = TextureId::for_face(portal, Direction::North, None);
    let sheet = |atlas: &TextureAtlas| -> Vec<u32> {
      (0..TILE_SIDE)
        .flat_map(|y| (0..TILE_SIDE).map(move |x| (x, y)))
        .map(|(x, y)| atlas.texel(id, x, y))
        .collect()
    };
    let before = sheet(&atlas);
    let changed = atlas.animate(1.0);
    assert_eq!(changed, vec![atlas.tile_origin(id)], "one slot moves");
    let after = sheet(&atlas);
    assert_ne!(before, after, "the swirl must move");
    assert!(
      after.iter().all(|t| (t >> 24) == PORTAL_ALPHA),
      "every texel is translucent"
    );
  }

  #[test]
  fn r586_the_portal_tile_moves_and_that_of_stone_does_not() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let moves = |kind: BlockKind| {
      let block = content.blocks.id(kind);
      atlas.moves(TextureId::for_face(block, Direction::North, None))
    };
    assert!(moves(BlockKind::NetherPortal));
    assert!(!moves(BlockKind::Rock(haiku_content::RockKind::Stone)));
  }

  #[test]
  fn atlas_has_one_tile_per_block_and_role() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let tiles = content.blocks.defs().len() * ROLES_PER_BLOCK;
    // R537 adds the 33 compass pictures after the item sprites, of which
    // a build without a pack has none.
    let sheet =
      tiles
        + DESTROY_STAGES
        + crop_stage_count()
        + COMPASS_TILES
        + LIQUID_TILES
        + BOW_TILES
        + ENTITY_TILES
        + LOOK_TILES
        + GLASS_SETS * GLASS_SET_TILES
        + TALLY_TILES;
    assert_eq!(atlas.tile_count(), sheet);
    assert!(atlas.width() >= TILE_SIDE);
    assert!(atlas.height() >= TILE_SIDE);
    let len = atlas.pixels().len();
    assert_eq!(len, (atlas.width() * atlas.height()) as usize);
  }

  #[test]
  fn r537_the_atlas_holds_the_32_needle_pictures_and_the_glow() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let mut seen = std::collections::BTreeSet::new();
    for frame in 0..COMPASS_TILES {
      let tile = atlas.compass_tile(frame);
      assert!(tile.index() < atlas.tile_count(), "frame {frame}");
      assert!(seen.insert(tile.index()), "frame {frame} shares a tile");
      // The model draws the tile its picture is in.
      let model = atlas.compass_model(frame);
      assert!(
        model.triangles().iter().all(|t| t.tile == tile.index() as u32),
        "frame {frame}"
      );
    }
    assert_eq!(seen.len(), 33);
    // The needle pictures differ from one another, and the last tile is
    // the brighter copy of picture 16.
    let texels = |frame: usize| -> Vec<u32> {
      let id = atlas.compass_tile(frame);
      (0..TILE_SIDE * TILE_SIDE)
        .map(|i| atlas.texel(id, i % TILE_SIDE, i / TILE_SIDE))
        .collect()
    };
    for a in 0..NEEDLE_FRAMES {
      for b in a + 1..NEEDLE_FRAMES {
        assert_ne!(texels(a), texels(b), "pictures {a} and {b} match");
      }
    }
    assert_ne!(texels(16), texels(32));
  }

  #[test]
  fn r537_a_pack_gives_the_compass_pictures_its_own_files() {
    let content = Content::get();
    let files: Vec<(String, Vec<u8>)> = (0..NEEDLE_FRAMES)
      .map(|frame| {
        let grey = (frame * 8) as u8;
        let count = (TILE_SIDE * TILE_SIDE) as usize;
        let data = [grey, grey, grey, 0xFF].repeat(count);
        let png =
          crate::texture_pack_image::encode_png(
            TILE_SIDE,
            TILE_SIDE,
            png::ColorType::Rgba,
            &data,
          );
        (format!("compass_{frame:02}.png"), png)
      })
      .collect();
    let pack = TexturePack::from_files(content, Vec::new(), files)
      .expect("the pictures load");
    assert!(
      pack.item_unmatched().iter().all(|n| !n.starts_with("compass_")),
      "the compass files are used, not left unmatched"
    );
    let atlas = TextureAtlas::with_pack(content, &pack);
    let a = atlas.texel(atlas.compass_tile(4), 8, 8);
    let b = atlas.texel(atlas.compass_tile(20), 8, 8);
    assert_ne!(a, b, "each frame shows its own file");
    // The built-in pictures are not in their place: the middle texel of
    // a pack picture is the file's grey, tinted.
    assert_eq!(a >> 24, 0xFF);
  }

  #[test]
  fn issue_crop_textures_each_crop_stage_has_its_own_tile() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let blocks = content.blocks.defs().len() * ROLES_PER_BLOCK;
    let first = blocks + DESTROY_STAGES;
    let mut seen = std::collections::BTreeSet::new();
    for kind in CropKind::ALL {
      for stage in 0..=kind.max_age() {
        let index = atlas.crop_stage_tile(kind, stage).index();
        assert!(index >= first, "{kind:?} stage {stage} is a block tile");
        assert!(index < atlas.tile_count(), "{kind:?} stage {stage}");
        assert!(seen.insert(index), "{kind:?} stage {stage} is shared");
      }
    }
    assert_eq!(seen.len(), crop_stage_count());
  }

  #[test]
  fn issue_crop_textures_stage_count_is_the_age_range() {
    let content = Content::get();
    for kind in CropKind::ALL {
      let id = content.blocks.id(BlockKind::Crop(kind));
      let def = content.blocks.def(id);
      let age = def
        .properties
        .iter()
        .find(|spec| matches!(spec.key, haiku_content::PropertyKey::Age))
        .expect("a crop has an age");
      assert_eq!(age.max, kind.max_age(), "{kind:?} age range");
    }
  }

  #[test]
  fn r450_the_sheet_fits_the_texel_limit() {
    const LIMIT: u32 = 8192;
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    assert!(
      atlas.width() <= LIMIT,
      "the sheet is {} texels wide, over {LIMIT}",
      atlas.width()
    );
    assert!(
      atlas.height() <= LIMIT,
      "the sheet is {} texels tall, over {LIMIT}",
      atlas.height()
    );
    let tiles = content.blocks.defs().len() * ROLES_PER_BLOCK;
    // R537 adds the 33 compass pictures after the item sprites, of which
    // a build without a pack has none.
    let sheet =
      tiles
        + DESTROY_STAGES
        + crop_stage_count()
        + COMPASS_TILES
        + LIQUID_TILES
        + BOW_TILES
        + ENTITY_TILES
        + LOOK_TILES
        + GLASS_SETS * GLASS_SET_TILES
        + TALLY_TILES;
    assert_eq!(atlas.tile_count(), sheet);
    for index in 0..atlas.tile_count() {
      let (x, y) = atlas.tile_origin(TextureId::from_index(index));
      assert!(
        x + TILE_SIDE <= atlas.width() && y + TILE_SIDE <= atlas.height(),
        "tile {index} lies outside the sheet"
      );
    }
  }

  #[test]
  fn grass_top_is_tinted_and_side_is_not() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let grass = content.blocks.id(BlockKind::GrassBlock);
    let top = TextureId::for_face(grass, haiku_core::Direction::Up, None);
    let side =
      TextureId::for_face(grass, haiku_core::Direction::North, None);
    assert!(atlas.is_tinted(top));
    assert!(!atlas.is_tinted(side));
  }

  #[test]
  fn leaves_have_holes_and_stone_is_opaque() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let leaves = content.blocks.id(BlockKind::Leaves(LeafType::Oak));
    let leaf_tile =
      TextureId::for_face(leaves, haiku_core::Direction::North, None);
    let mut holes = 0;
    for y in 0..TILE_SIDE {
      for x in 0..TILE_SIDE {
        if atlas.texel(leaf_tile, x, y) >> 24 == 0 {
          holes += 1;
        }
      }
    }
    assert!(holes > 0, "leaf tile has no alpha holes");
    let stone = content.blocks.id(BlockKind::Rock(RockKind::Stone));
    let stone_tile =
      TextureId::for_face(stone, haiku_core::Direction::North, None);
    for y in 0..TILE_SIDE {
      for x in 0..TILE_SIDE {
        assert_eq!(atlas.texel(stone_tile, x, y) >> 24, 0xFF);
      }
    }
  }

  #[test]
  fn each_destroy_stage_covers_more_of_the_tile() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let covered = |stage: u8| -> usize {
      let tile = atlas.destroy_tile(stage);
      let mut count = 0;
      for y in 0..TILE_SIDE {
        for x in 0..TILE_SIDE {
          if atlas.texel(tile, x, y) >> 24 != 0 {
            count += 1;
          }
        }
      }
      count
    };
    let first = covered(0);
    let last = covered(9);
    assert!(
      first > 0 && first < last,
      "stage 0 covers {first} texels, stage 9 {last}"
    );
  }

  #[test]
  fn a_pack_replaces_only_the_tiles_it_names() {
    let content = Content::get();
    let stone = content.blocks.id(BlockKind::Rock(RockKind::Stone));
    let dirt = content.blocks.id(BlockKind::Dirt);
    let data: Vec<u8> =
      (0..256).flat_map(|_| [0xFF_u8, 0x00, 0xFF, 0xFF]).collect();
    let png = encode_png(16, 16, png::ColorType::Rgba, &data);
    let files = vec![("stone.png".to_string(), png)];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let built = TextureAtlas::build(content);
    let packed = TextureAtlas::with_pack(content, &pack);
    let stone_up =
      TextureId::for_face(stone, haiku_core::Direction::Up, None);
    let dirt_up = TextureId::for_face(dirt, haiku_core::Direction::Up, None);
    for y in 0..TILE_SIDE {
      for x in 0..TILE_SIDE {
        assert_eq!(packed.texel(stone_up, x, y), 0xFFFF_00FF);
        assert_eq!(packed.texel(dirt_up, x, y), built.texel(dirt_up, x, y));
      }
    }
  }

  #[test]
  fn r547_the_atlas_holds_the_liquid_and_arrow_head_layers_of_a_pack() {
    let content = Content::get();
    let data: Vec<u8> =
      (0..256).flat_map(|_| [0x80_u8, 0x80, 0x80, 0xFF]).collect();
    let png = encode_png(16, 16, png::ColorType::Rgba, &data);
    let files = vec![("potion_overlay.png".to_string(), png)];
    let pack =
      TexturePack::from_files(content, Vec::new(), files).expect("loads");
    let built = TextureAtlas::build(content);
    assert!(built.liquid(0).is_none(), "no pack, no layer");
    let packed = TextureAtlas::with_pack(content, &pack);
    let (tile, model) = packed.liquid(0).expect("the liquid layer");
    assert_eq!(packed.texel(tile, 5, 5), 0xFF80_8080);
    assert_eq!(model.triangles().len(), 4, "a front and a back");
    let drawn = tile.index();
    assert!(model.triangles().iter().all(|t| t.tile as usize == drawn));
    assert!(packed.liquid(1).is_none(), "the pack has no arrow head");
  }

  #[test]
  fn r231_a_ready_composter_top_differs_from_its_plain_top() {
    let top = look(BlockKind::Composter, ROLE_TOP);
    let filled = look(BlockKind::Composter, ROLE_TOP_FILLED);
    assert_ne!(top, filled, "the ready top must show on the built-in tile");
  }

  #[test]
  fn r306_an_inverted_detector_top_differs_from_its_plain_top() {
    let top = look(BlockKind::DaylightDetector, ROLE_TOP);
    let inverted = look(BlockKind::DaylightDetector, ROLE_TOP_FILLED);
    assert_ne!(top, inverted, "the inverted top shows on the built-in tile");
  }

  #[test]
  fn r229_a_filled_frame_top_differs_from_the_plain_top() {
    let top = look(BlockKind::EndPortalFrame, ROLE_TOP);
    let filled = look(BlockKind::EndPortalFrame, ROLE_TOP_FILLED);
    assert_ne!(top, filled, "the eye must show on the built-in tile");
  }

  #[test]
  fn r233_a_redstone_lamp_is_bright_only_in_its_lit_role() {
    let off = look(BlockKind::RedstoneLamp, ROLE_SIDE);
    let lit = look(BlockKind::RedstoneLamp, ROLE_LIT);
    assert_ne!(off, lit, "the lit role differs from the unlit side");
    assert_eq!(off, look(BlockKind::RedstoneLamp, ROLE_TOP));
  }

  #[test]
  fn r304_a_diode_is_bright_only_in_its_powered_role() {
    for kind in [BlockKind::Repeater, BlockKind::Comparator] {
      let off = look(kind, ROLE_SIDE);
      let lit = look(kind, ROLE_LIT);
      assert_ne!(off, lit, "{kind:?}: the powered role differs");
      let top = look(kind, ROLE_TOP);
      assert_eq!(off, top, "{kind:?}: the top is unpowered");
    }
  }

  #[test]
  fn r310_a_powered_rail_is_bright_only_in_its_powered_role() {
    for kind in [
      BlockKind::PoweredRail,
      BlockKind::DetectorRail,
      BlockKind::ActivatorRail,
    ] {
      let off = look(kind, ROLE_SIDE);
      let lit = look(kind, ROLE_LIT);
      assert_ne!(off, lit, "{kind:?}: the powered role differs");
      let top = look(kind, ROLE_TOP);
      assert_eq!(off, top, "{kind:?}: the top is unpowered");
    }
    let plain = look(BlockKind::Rail, ROLE_LIT);
    assert_eq!(plain, look(BlockKind::Rail, ROLE_SIDE), "a plain rail");
  }

  #[test]
  fn r303_a_redstone_torch_is_bright_only_in_its_lit_role() {
    for kind in [BlockKind::RedstoneTorch, BlockKind::RedstoneWallTorch] {
      let off = look(kind, ROLE_SIDE);
      let lit = look(kind, ROLE_LIT);
      assert_ne!(off, lit, "{kind:?}: the lit role differs from the side");
      assert_eq!(off, look(kind, ROLE_TOP), "{kind:?}: the top is unlit");
    }
  }

  #[test]
  fn r240_a_lit_copper_bulb_is_bright_and_its_unlit_side_is_copper() {
    for stage in CopperStage::ALL {
      let kind = BlockKind::CopperBulb(stage);
      let lit = look(kind, ROLE_LIT);
      let side = look(kind, ROLE_SIDE);
      assert_ne!(lit, side, "{stage:?}: the lit role differs");
      assert_eq!(side, look(kind, ROLE_TOP), "{stage:?}: a cube of copper");
    }
  }

  #[test]
  fn r242_chest_kinds_have_their_own_colours() {
    let chest = look(BlockKind::Chest, ROLE_SIDE);
    assert_ne!(look(BlockKind::TrappedChest, ROLE_SIDE), chest);
    let unaffected = BlockKind::CopperChest(CopperStage::Unaffected);
    assert_ne!(look(unaffected, ROLE_SIDE), chest);
    let oxidized = BlockKind::CopperChest(CopperStage::Oxidized);
    assert_ne!(look(unaffected, ROLE_SIDE), look(oxidized, ROLE_SIDE));
  }

  #[test]
  fn r240_the_anchor_and_dragon_egg_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [BlockKind::RespawnAnchor, BlockKind::DragonEgg] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
  }

  #[test]
  fn r243_the_anvils_have_their_own_colours_not_the_placeholder() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    let kinds = [
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
    ];
    for kind in kinds {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
    let anvil = look(BlockKind::Anvil, ROLE_SIDE);
    let chipped = look(BlockKind::ChippedAnvil, ROLE_SIDE);
    assert_ne!(anvil, chipped, "the chipped anvil differs from the anvil");
  }

  #[test]
  fn r244_the_crafter_and_enchanting_table_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [BlockKind::Crafter, BlockKind::EnchantingTable] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
  }

  #[test]
  fn r245_the_cauldron_and_brewing_stand_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [BlockKind::Cauldron, BlockKind::BrewingStand] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
    let inner = look(BlockKind::Cauldron, ROLE_INNER);
    assert_ne!(inner, look(BlockKind::Cauldron, ROLE_TOP), "the inside");
    let base = look(BlockKind::BrewingStand, ROLE_BASE);
    assert_ne!(base, look(BlockKind::BrewingStand, ROLE_SIDE), "the base");
  }

  #[test]
  fn r246_the_hopper_lectern_and_bell_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [BlockKind::Hopper, BlockKind::Lectern, BlockKind::Bell] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
    // The inside is darker than the outside (APPROX, R246).
    let inner = look(BlockKind::Hopper, ROLE_INNER);
    let outside = look(BlockKind::Hopper, ROLE_SIDE);
    assert!(inner.0 < outside.0, "the inside is darker");
  }

  #[test]
  fn r253_a_lit_campfire_is_bright_and_its_unlit_side_is_dark_wood() {
    let lit = look(BlockKind::Campfire, ROLE_LIT);
    let side = look(BlockKind::Campfire, ROLE_SIDE);
    assert_ne!(lit, side, "the lit role differs from the logs");
    assert_ne!(
      look(BlockKind::SoulCampfire, ROLE_LIT),
      lit,
      "the soul fire is its own colour"
    );
  }

  #[test]
  fn r256_nether_wart_has_its_own_colour_apart_from_beetroots() {
    let wart = look(BlockKind::Crop(CropKind::NetherWart), ROLE_TOP);
    let beet = look(BlockKind::Crop(CropKind::Beetroots), ROLE_TOP);
    assert_ne!(wart, beet, "APPROX own colour (R256)");
    assert_eq!(wart.0, 0x7A1E24, "APPROX colour (R256)");
  }

  #[test]
  fn r259_the_wither_rose_has_its_own_dark_colour() {
    let rose = BlockKind::Flower(SmallFlower::WitherRose);
    let rose_look = look(rose, ROLE_TOP);
    let poppy = look(BlockKind::Flower(SmallFlower::Poppy), ROLE_TOP);
    assert_ne!(rose_look, poppy, "APPROX own colour (R259)");
    assert_eq!(rose_look.0, 0x2B1B1F, "APPROX colour (R259)");
  }

  #[test]
  fn r253_the_pot_and_the_dried_ghast_have_their_own_colours() {
    let pot = look(BlockKind::DecoratedPot, ROLE_SIDE);
    let ghast = look(BlockKind::DriedGhast, ROLE_SIDE);
    assert_ne!(pot, ghast, "the pot is brick, the ghast is tan");
    assert_ne!(pot, look(BlockKind::Campfire, ROLE_SIDE), "not the log");
  }

  #[test]
  fn r258_the_beacon_and_conduit_have_their_own_colours() {
    let beacon = look(BlockKind::Beacon, ROLE_SIDE);
    let conduit = look(BlockKind::Conduit, ROLE_SIDE);
    assert_ne!(beacon, conduit, "a pale cyan beacon, a deep teal conduit");
    assert_ne!(beacon, look(BlockKind::Glass, ROLE_SIDE), "not clear glass");
  }

  #[test]
  fn r241_suspicious_sand_and_gravel_differ_from_their_plain_blocks() {
    let pairs = [
      (BlockKind::SuspiciousSand, BlockKind::Sand),
      (BlockKind::SuspiciousGravel, BlockKind::Gravel),
    ];
    for (suspicious, plain) in pairs {
      let (body, accent, _, _) = look(suspicious, ROLE_SIDE);
      let (plain_body, plain_accent, _, _) = look(plain, ROLE_SIDE);
      let msg = "its colours differ from the plain block";
      assert_ne!((body, accent), (plain_body, plain_accent), "{msg}");
      let top = look(suspicious, ROLE_TOP);
      assert_eq!((body, accent), (top.0, top.1), "{suspicious:?} is a cube");
    }
  }

  #[test]
  fn r233_utility_blocks_have_their_own_colours_not_the_placeholder() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [
      BlockKind::NoteBlock,
      BlockKind::Jukebox,
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::CartographyTable,
      BlockKind::Loom,
      BlockKind::Grindstone,
      BlockKind::Target,
    ] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
  }

  #[test]
  fn r234_dispensers_droppers_and_observers_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Observer,
    ] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      let msg = "keeps the placeholder colours";
      assert_ne!((body, accent), placeholder, "{kind:?} {msg}");
    }
  }

  #[test]
  fn stonecutter_has_its_own_colours_not_the_placeholder() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for role in [ROLE_SIDE, ROLE_TOP] {
      let (body, accent, _, _) = look(BlockKind::Stonecutter, role);
      assert_ne!(
        (body, accent),
        placeholder,
        "the stonecutter role {role} keeps the placeholder colours"
      );
    }
  }

  #[test]
  fn modulate_scales_and_clamps_channels() {
    assert_eq!(modulate(0x808080, 2.0), 0xFFFFFF);
    assert_eq!(modulate(0x102030, 0.5), 0x081018);
  }

  #[test]
  fn the_built_in_sheet_has_no_interface_pictures() {
    let content = Content::get();
    let sheet = TextureAtlas::build(content);
    assert!(sheet.ui(UiSprite::Crosshair).is_none());
    assert!(sheet.ui(UiSprite::MenuListBackground).is_none());
  }

  #[test]
  fn r237_shulker_boxes_take_their_dye_colour_and_a_purple_plain_one() {
    let (plain, _, _, _) = look(BlockKind::ShulkerBox, ROLE_SIDE);
    assert_eq!(plain, 0x8E6E8E, "undyed box");
    for color in DyeColor::ALL {
      let (body, _, _, tinted) =
        look(BlockKind::DyedShulkerBox(color), ROLE_SIDE);
      assert_eq!(body, dye(color), "{color:?} shulker box");
      assert!(!tinted, "{color:?} shulker box is not biome-tinted");
    }
  }

  #[test]
  fn r238_turtle_eggs_crack_to_their_own_darker_looks() {
    let (plain, _, _, _) = look(BlockKind::TurtleEgg, ROLE_SIDE);
    let (slight, _, _, _) = look(BlockKind::TurtleEgg, ROLE_CRACKED_SLIGHT);
    let (very, _, _, _) = look(BlockKind::TurtleEgg, ROLE_CRACKED_VERY);
    assert_ne!(plain, slight, "slightly cracked");
    assert_ne!(slight, very, "very cracked");
    assert_ne!(plain, very, "very cracked");
  }

  #[test]
  fn r251_a_lit_cave_vine_is_bright_and_its_plain_side_is_green() {
    for kind in [BlockKind::CaveVines, BlockKind::CaveVinesPlant] {
      let lit = look(kind, ROLE_LIT);
      let side = look(kind, ROLE_SIDE);
      assert_ne!(lit, side, "{kind:?}: the lit role differs");
      assert_eq!(side, look(kind, ROLE_TOP), "{kind:?}: one plain colour");
    }
    let (vine, _, _, _) = look(BlockKind::CaveVines, ROLE_SIDE);
    assert_eq!(vine >> 8 & 0xFF, 0x8C, "the green is the strand colour");
  }

  #[test]
  fn r251_weeping_and_twisting_vines_have_their_own_colours() {
    let (weep, _, _, _) = look(BlockKind::WeepingVines, ROLE_SIDE);
    let (twist, _, _, _) = look(BlockKind::TwistingVines, ROLE_SIDE);
    let (vine, _, _, _) = look(BlockKind::Vine, ROLE_SIDE);
    assert_ne!(weep, twist, "weeping and twisting differ");
    assert_ne!(weep, vine, "weeping is not the grey vine");
    assert_ne!(twist, vine, "twisting is not the grey vine");
  }

  #[test]
  fn r252_the_dripleaves_and_chorus_have_their_own_colours() {
    let kinds = [
      BlockKind::SmallDripleaf,
      BlockKind::BigDripleaf,
      BlockKind::BigDripleafStem,
      BlockKind::ChorusPlant,
      BlockKind::ChorusFlower,
    ];
    for (i, kind) in kinds.iter().enumerate() {
      let (side, _, _, _) = look(*kind, ROLE_SIDE);
      for other in &kinds[i + 1..] {
        let (theirs, _, _, _) = look(*other, ROLE_SIDE);
        assert_ne!(side, theirs, "{kind:?} and {other:?} differ");
      }
      let (vine, _, _, _) = look(BlockKind::Vine, ROLE_SIDE);
      assert_ne!(side, vine, "{kind:?} is not the grey vine");
    }
  }

  #[test]
  fn r238_water_life_blocks_are_untinted_and_have_their_own_colours() {
    for kind in [
      BlockKind::SeaPickle,
      BlockKind::TurtleEgg,
      BlockKind::Frogspawn,
    ] {
      let (base, _, _, tinted) = look(kind, ROLE_SIDE);
      assert!(!tinted, "{kind:?} is not biome-tinted");
      assert_ne!(base, 0, "{kind:?} has a colour");
    }
    let (pickle, _, _, _) = look(BlockKind::SeaPickle, ROLE_SIDE);
    let (frog, _, _, _) = look(BlockKind::Frogspawn, ROLE_SIDE);
    assert_ne!(pickle, frog, "pickle and frogspawn differ");
  }

  #[test]
  fn r376_coral_looks_are_untinted_and_dead_differs_from_live() {
    for kind in CoralKind::ALL {
      let live = BlockKind::CoralPlant(kind);
      let dead = BlockKind::DeadCoralPlant(kind);
      let (lit, _, _, tinted) = look(live, ROLE_SIDE);
      let (dry, _, _, _) = look(dead, ROLE_SIDE);
      assert!(!tinted, "coral is not biome-tinted (APPROX, R376)");
      assert_ne!(lit, dry, "live and dead coral differ (R208)");
      for form in [
        BlockKind::CoralFan(kind),
        BlockKind::CoralWallFan(kind),
      ] {
        let (fan, _, _, _) = look(form, ROLE_SIDE);
        assert_eq!(fan, lit, "a fan keeps its type's colour (APPROX)");
      }
    }
  }

  #[test]
  fn r239_cake_pot_and_bookshelf_have_untinted_colours_of_their_own() {
    for kind in [
      BlockKind::Cake,
      BlockKind::FlowerPot,
      BlockKind::ChiseledBookshelf,
    ] {
      let (base, _, _, tinted) = look(kind, ROLE_SIDE);
      assert!(!tinted, "{kind:?} is not biome-tinted");
      assert_ne!(base, 0, "{kind:?} has a colour");
    }
    let (cake, _, _, _) = look(BlockKind::Cake, ROLE_SIDE);
    let (pot, _, _, _) = look(BlockKind::FlowerPot, ROLE_SIDE);
    assert_ne!(cake, pot, "cake and pot differ");
  }

  #[test]
  fn r260_a_candle_cake_has_cake_sides_a_wax_top_and_a_flame_when_lit() {
    let (side, _, _, tinted) = look(BlockKind::CandleCake, ROLE_SIDE);
    assert!(!tinted, "a candle cake is not biome-tinted");
    let (cake, _, _, _) = look(BlockKind::Cake, ROLE_SIDE);
    assert_eq!(side, cake, "the cake's sides");
    let (top, _, _, _) = look(BlockKind::CandleCake, ROLE_TOP);
    let (wax, _, _, _) = look(BlockKind::Candle, ROLE_SIDE);
    assert_eq!(top, wax, "the candle's wax on top");
    let (lit, _, _, _) = look(BlockKind::CandleCake, ROLE_LIT);
    assert_ne!(lit, top, "the lit role differs");
  }

  #[test]
  fn r260_a_dyed_candle_cake_tops_with_its_dye() {
    for color in DyeColor::ALL {
      let kind = BlockKind::DyedCandleCake(color);
      let (top, _, _, _) = look(kind, ROLE_TOP);
      assert_eq!(top, dye(color), "{color:?} candle cake top");
    }
  }

  #[test]
  fn r235_candles_take_their_dye_colour_and_undyed_wax_colour() {
    let (plain, _, _, _) = look(BlockKind::Candle, ROLE_SIDE);
    assert_eq!(plain, 0xF2EBD2, "undyed wax");
    for color in DyeColor::ALL {
      let (body, _, _, tinted) =
        look(BlockKind::DyedCandle(color), ROLE_SIDE);
      assert_eq!(body, dye(color), "{color:?} candle");
      assert!(!tinted, "{color:?} candle is not biome-tinted");
    }
  }

  #[test]
  fn r309_pistons_and_their_heads_have_their_own_colours() {
    let placeholder = (0x7E7E7E, 0x5C5C5C);
    for kind in [
      BlockKind::Piston,
      BlockKind::StickyPiston,
      BlockKind::PistonHead,
    ] {
      let (body, accent, _, _) = look(kind, ROLE_SIDE);
      assert_ne!((body, accent), placeholder, "{kind:?} has its colours");
    }
    let (_, sticky, _, _) = look(BlockKind::StickyPiston, ROLE_SIDE);
    let (_, plain, _, _) = look(BlockKind::Piston, ROLE_SIDE);
    assert_ne!(sticky, plain, "the sticky piston has its own accent");
  }

  #[test]
  fn r632_the_tiles_of_a_wing_gate_are_its_picture() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let first = first_tile(content, BlockKind::WingGate);
    for role in 0..ROLES_PER_BLOCK {
      let tile = TextureId::from_index(first + role);
      let shown: Vec<u32> = (0..TILE_SIDE * TILE_SIDE)
        .map(|i| atlas.texel(tile, i % TILE_SIDE, i / TILE_SIDE))
        .collect();
      assert_eq!(shown, gate_texels(role), "role {role}");
      assert!(!atlas.is_tinted(tile), "role {role}");
    }
  }

  #[test]
  fn r696_the_last_tiles_are_the_gates_before_the_challenge_rooms() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let last = atlas.tally_tile(TALLY_TILES - 1);
    assert_eq!(last.index() + 1, atlas.tile_count());
    let pictures = TallyTiles::make().pictures;
    for (number, picture) in pictures.iter().enumerate() {
      let tile = atlas.tally_tile(number);
      let shown = (0..TILE_SIDE * TILE_SIDE)
        .map(|i| atlas.texel(tile, i % TILE_SIDE, i / TILE_SIDE));
      assert!(shown.eq(picture.iter().copied()), "tile {number}");
      assert!(!atlas.is_tinted(tile) && !atlas.is_veiled(tile));
    }
  }

  #[test]
  fn r556_the_sheet_holds_each_picture_once() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..atlas.tile_count() {
      seen.insert(atlas.tile_origin(TextureId::from_index(index)));
    }
    let used = seen.len();
    assert!(used * 4 < atlas.tile_count(), "{used} slots");
    let slots = (atlas.width() / TILE_SIDE) * (atlas.height() / TILE_SIDE);
    assert!(slots as usize - used < TILES_PER_ROW, "{slots} for {used}");
  }

  #[test]
  fn r615_the_tiles_of_joined_glass_come_before_those_of_the_gates() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let first = |kind| atlas.glass(content.blocks.id(kind));
    let clear = first(BlockKind::Glass).expect("clear glass");
    let tiles = GLASS_SETS * GLASS_SET_TILES;
    assert_eq!(clear.index() + tiles, atlas.tally_tile(0).index());
    assert_eq!(first(BlockKind::GlassPane), Some(clear));
    assert_eq!(first(BlockKind::Rock(RockKind::Stone)), None);
    for set in 0..GLASS_SETS {
      let (kind, _) = glass_kinds(set);
      let first = first(kind).expect("a kind of glass");
      // Picture 0 is that of a lone block, which the icon shows too.
      let block = content.blocks.id(kind);
      let lone = TextureId::for_face(block, Direction::North, None);
      assert_eq!(atlas.tile_origin(first), atlas.tile_origin(lone));
      let open = TextureId::from_index(first.index() + 26);
      assert_eq!(atlas.texel(open, 0, 0), atlas.texel(lone, 16, 16));
    }
  }

  #[test]
  fn r615_a_pack_gives_the_edge_of_a_pane() {
    let content = Content::get();
    let grey = |shade: u8| {
      encode_png(16, 16, png::ColorType::Grayscale, &[shade; 256])
    };
    let files = vec![
      ("glass.png".to_string(), grey(0x10)),
      ("glass_pane_top.png".to_string(), grey(0x20)),
    ];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let pane = content.blocks.id(BlockKind::GlassPane);
    let first = atlas.glass(pane).expect("a pane is glass");
    let edge = TextureId::from_index(first.index() + GLASS_EDGE);
    assert_eq!(atlas.texel(edge, 5, 5), 0xFF20_2020);
    assert_eq!(atlas.texel(first, 5, 5), 0xFF10_1010);
  }

  #[test]
  fn r556_a_half_texel_is_the_average_of_its_square() {
    let content = Content::get();
    let mut data = Vec::new();
    for _y in 0..32 {
      for x in 0..32 {
        let v = if x % 2 == 0 { 0xFF_u8 } else { 0x00 };
        data.extend_from_slice(&[v, v, v, 0xFF]);
      }
    }
    let png = encode_png(32, 32, png::ColorType::Rgba, &data);
    let files = vec![("stone.png".to_string(), png)];
    let pack =
      TexturePack::from_files(content, files, Vec::new()).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let stone = content.blocks.id(BlockKind::Rock(RockKind::Stone));
    let id = TextureId::for_face(stone, Direction::North, None);
    assert_eq!(atlas.half_texel(id, 3, 4), 0xFF80_8080);
  }
}
