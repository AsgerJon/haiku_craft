//! TextureAtlas: procedural 16 by 16 tiles packed into one sheet (Spec
//! 13.2.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, CopperStage, CropKind, DyeColor, ItemId, ItemKind,
  LeafType, MineralKind, OreKind, RockKind, SmallFlower, TallFlower,
  WoodType,
};
use haiku_core::{mix64, Direction};

use crate::item_model::ItemModel;
use crate::pack_image::PackImage;
use crate::texture_id::{TextureId, ROLES_PER_BLOCK, ROLE_SIDE, ROLE_TOP};
use crate::texture_pack::TexturePack;
use crate::textured_items::is_box_model;
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Side of one tile in texels (architecture section 8).
pub const TILE_SIDE: u32 = 16;

/// Tiles in one row of the sheet (own layout value, R122).
const TILES_PER_ROW: usize = 32;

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

/// Width of a glass frame in texels (R21).
const FRAME: u32 = 2;

/// Rows of green along the top of a grass side (R21).
const GRASS_EDGE_ROWS: u32 = 3;

/// Fully opaque alpha byte (structural, R123).
const OPAQUE: u32 = 0xFF;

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
/// Tiles are laid out in rows of `TILES_PER_ROW`, tile `i` at column
/// `i % 32` and row `i / 32`. Each texel is 0xAARRGGBB, where alpha 0
/// marks a hole that cutout drawing discards (Spec 13.1.6).
#[derive(Clone, Debug, PartialEq)]
pub struct TextureAtlas {
  width: u32,
  height: u32,
  pixels: Vec<u32>,
  tinted: Vec<bool>,
  /// The tile of each item's sprite, by item id, where the pack gives one.
  item_tiles: Vec<Option<TextureId>>,
  /// The extruded model of each item's sprite, by item id (R161).
  item_models: Vec<Option<ItemModel>>,
  /// The index of the first destroy stage tile (R155).
  destroy_base: usize,
  /// The interface pictures of the pack, by `UiSprite` index (R195).
  ui: Vec<Option<PackImage>>,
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
    let sprite_count = sprites.iter().flatten().count();
    let tiles = block_tiles + DESTROY_STAGES + sprite_count;
    let rows = tiles.div_ceil(TILES_PER_ROW);
    let width = TILES_PER_ROW as u32 * TILE_SIDE;
    let height = rows as u32 * TILE_SIDE;
    let mut pixels = vec![0_u32; (width * height) as usize];
    let mut tinted = Vec::with_capacity(tiles);
    for index in 0..block_tiles {
      let kind = blocks[index / ROLES_PER_BLOCK].kind;
      let role = index % ROLES_PER_BLOCK;
      let (base, accent, pattern, is_tinted) = look(kind, role);
      let seed = mix64(index as u64 + 1);
      let replaced = pack.and_then(|p| p.tile(index));
      put_tile(&mut pixels, width, index, |x, y| match replaced {
        Some(texels) => texels[(y * TILE_SIDE + x) as usize],
        None => texel(pattern, base, accent, seed, x, y),
      });
      tinted.push(is_tinted);
    }
    for stage in 0..DESTROY_STAGES {
      let replaced = pack.and_then(|p| p.destroy_stage(stage));
      put_tile(
        &mut pixels,
        width,
        block_tiles + stage,
        |x, y| match replaced {
          Some(texels) => texels[(y * TILE_SIDE + x) as usize],
          None => crack_texel(stage, x, y),
        },
      );
      tinted.push(false);
    }
    let mut item_tiles = vec![None; sprites.len()];
    let mut item_models = vec![None; sprites.len()];
    let mut next = block_tiles + DESTROY_STAGES;
    for (item, sprite) in sprites.iter().enumerate() {
      let Some(texels) = sprite else {
        continue;
      };
      put_tile(&mut pixels, width, next, |x, y| {
        texels[(y * TILE_SIDE + x) as usize]
      });
      item_tiles[item] = Some(TextureId::from_index(next));
      item_models[item] = Some(ItemModel::from_texels(texels, next as u32));
      tinted.push(false);
      next += 1;
    }
    let ui = match pack {
      Some(pack) => pack.ui_images().to_vec(),
      None => vec![None; UiSprite::ALL.len()],
    };
    TextureAtlas {
      width,
      height,
      pixels,
      tinted,
      item_tiles,
      item_models,
      destroy_base: block_tiles,
      ui,
    }
  }

  /// The interface picture `sprite` of the resource pack, at its own
  /// size, or None when the pack gives none (R195). The built-in sheet
  /// has none.
  pub fn ui(&self, sprite: UiSprite) -> Option<&PackImage> {
    self.ui.get(sprite.index()).and_then(Option::as_ref)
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

  /// The tile of the 16 by 16 sprite of `item`, when the pack gives one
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

  /// The top-left texel of tile `id` in the sheet.
  ///
  /// # Panics
  ///
  /// When `id` is not a tile of this sheet.
  pub fn tile_origin(&self, id: TextureId) -> (u32, u32) {
    assert!(id.index() < self.tinted.len(), "{id:?} is not in the sheet");
    origin(id.index())
  }

  /// The texel at (`x`, `y`) inside tile `id`, as 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is 16 or more, or `id` is not in the sheet.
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
}

/// Writes the 16 by 16 texels of tile `index` as `texel_at(x, y)` gives
/// them.
fn put_tile<F>(pixels: &mut [u32], width: u32, index: usize, texel_at: F)
where
  F: Fn(u32, u32) -> u32,
{
  let (ox, oy) = origin(index);
  for y in 0..TILE_SIDE {
    for x in 0..TILE_SIDE {
      let at = (oy + y) * width + ox + x;
      pixels[at as usize] = texel_at(x, y);
    }
  }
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

/// The top-left texel of the tile at index `index`.
fn origin(index: usize) -> (u32, u32) {
  let column = (index % TILES_PER_ROW) as u32;
  let row = (index / TILES_PER_ROW) as u32;
  (column * TILE_SIDE, row * TILE_SIDE)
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
      let last = TILE_SIDE - FRAME;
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
        let factor = 1.0 + (y as f32 / TILE_SIDE as f32 - 0.5) * 0.3;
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
    other => panic!("texture pattern {other} is not defined"),
  }
}

/// Smooth value noise in [0, 1) at texel (`x`, `y`) of a tile.
///
/// Corners sit on a lattice of `cell` texels, interpolated with a smooth
/// step. The lattice wraps at the tile edge, so tiles repeat without
/// seams (R147).
fn smooth(seed: u64, x: u32, y: u32, cell: u32) -> f32 {
  let lattice = TILE_SIDE / cell;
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

/// The look of one block face role (Spec 4.4, 13.1.7, R21).
///
/// `role` is `ROLE_TOP`, `ROLE_SIDE`, or `ROLE_BOTTOM`. Every block kind
/// is listed, so a new kind fails to compile until it has a colour.
fn look(kind: BlockKind, role: usize) -> Look {
  match kind {
    BlockKind::Air => (0x000000, 0x000000, PAT_PLAIN, false),
    BlockKind::Water => (0xD0D0D0, 0x000000, PAT_WAVE, true),
    BlockKind::Lava => (0xE35A14, 0xFFB347, PAT_WAVE, false),
    BlockKind::Fire => (0xFF9A1F, 0xFFE070, PAT_SPOTS, false),
    BlockKind::Bedrock => (0x565656, 0x2A2A2A, PAT_SPOTS, false),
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
    BlockKind::LilyPad => (0x2F7A2D, 0x000000, PAT_PLAIN, false),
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
    BlockKind::Chest => (0x9B6B30, 0x7A5224, PAT_GRAIN, false),
    BlockKind::CraftingTable => (0x8A5F30, 0x4A3316, PAT_SPOTS, false),
    BlockKind::Furnace => (0x7A7A7A, 0x3A3A3A, PAT_SPOTS, false),
    BlockKind::BlastFurnace => (0x5B5B5B, 0x7D6A4E, PAT_SPOTS, false),
    BlockKind::Smoker => (0x6F6553, 0x4E4538, PAT_SPOTS, false),
    // Own art, R190: a grey stone body with steel flecks. The pack's
    // own stonecutter textures replace this look by name.
    BlockKind::Stonecutter => (0x7D7F83, 0xB7C0C9, PAT_SPOTS, false),
    BlockKind::Bookshelf => (0x8E6B3C, 0x000000, PAT_GRAIN, false),
    BlockKind::HayBale => (0xC9A436, 0x9C7B22, PAT_GRAIN, false),
    BlockKind::Ladder => (0x9B7A4B, 0x000000, PAT_GRAIN, false),
    BlockKind::Cobweb => (0xEEEEEE, 0x000000, PAT_HOLES, false),
    BlockKind::Tnt => (0xC62E2E, 0xE8E8E8, PAT_BRICK, false),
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
  };
  (base, 0x000000, PAT_HOLES, tinted)
}

/// The colour and pattern of a stone or rock block (Spec 4.4.1, R21).
fn rock(r: RockKind) -> Look {
  let (base, accent, pattern) = match r {
    RockKind::Stone => (0x7D7D7D, 0x000000, PAT_PLAIN),
    RockKind::Cobblestone => (0x6E6E6E, 0x4A4A4A, PAT_SPOTS),
    RockKind::MossyCobblestone => (0x6B7A60, 0x4F5C46, PAT_SPOTS),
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
    SmallFlower::GoldenDandelion => 0xF8D048,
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

/// The colour of a crop at its ripe stage (Spec 4.4.7, R21).
fn crop(c: CropKind) -> u32 {
  match c {
    CropKind::Wheat => 0xC9A94A,
    CropKind::Carrots => 0xE0802B,
    CropKind::Potatoes => 0xB48B44,
    CropKind::Beetroots => 0x8A2A3A,
  }
}

/// The dye colour of a dyed block (Spec 4.4.9, R21).
fn dye(d: DyeColor) -> u32 {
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
  use crate::texture_pack_image::encode_png;

  #[test]
  fn atlas_has_one_tile_per_block_and_role() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let tiles = content.blocks.defs().len() * ROLES_PER_BLOCK;
    assert_eq!(atlas.tile_count(), tiles + DESTROY_STAGES);
    assert!(atlas.width() >= TILE_SIDE);
    assert!(atlas.height() >= TILE_SIDE);
    let len = atlas.pixels().len();
    assert_eq!(len, (atlas.width() * atlas.height()) as usize);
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
}
