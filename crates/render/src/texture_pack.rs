//! TexturePack: the block and item textures of a resource pack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

use haiku_content::{BlockKind, Content, ItemId, WoodType};

use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_atlas::DESTROY_STAGES;
use crate::texture_id::{ROLES_PER_BLOCK, ROLE_BOTTOM, ROLE_SIDE, ROLE_TOP};
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::{decode_image, decode_tile};
use crate::texture_pack_source::{layer_file, read_pack_files, PackFiles};
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The start of a destroy stage file name in the block folder (R155).
const DESTROY_PREFIX: &str = "destroy_stage_";

/// The suffix of a texture file name (R149).
const PNG_SUFFIX: &str = ".png";

/// The face role of each file suffix a block texture may carry, in role
/// order (R149). The plain `<block>.png` serves every role that has no
/// suffixed file.
const FACE_FILES: [(usize, &str); 3] = [
  (ROLE_SIDE, "side"),
  (ROLE_TOP, "top"),
  (ROLE_BOTTOM, "bottom"),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The texels of each tile or item, by index, or None where the pack has
/// no texture (R149, R152).
type TexelTable = Vec<Option<Vec<u32>>>;

/// The block and item textures of a resource pack (spec 11.7.2, R149,
/// R152).
///
/// A block `<name>` takes `<name>_top.png`, `<name>_side.png`, and
/// `<name>_bottom.png` for its face roles, and `<name>.png` for any role
/// without its own file. An item `<name>` takes `<name>.png` as its
/// 16 by 16 sprite in the inventory. Files that name no block or item are
/// listed, not used.
#[derive(Clone, Debug, PartialEq)]
pub struct TexturePack {
  /// The 256 texels of each tile the pack replaces, by tile index.
  tiles: Vec<Option<Vec<u32>>>,
  /// The file names that name no block, sorted.
  unmatched: Vec<String>,
  /// The 256 texels of each item sprite, by item id.
  sprites: Vec<Option<Vec<u32>>>,
  /// The file names that name no item, sorted.
  item_unmatched: Vec<String>,
  /// The 256 texels of each destroy stage, from 0 to 9 (R155).
  destroy: TexelTable,
  /// The interface pictures the stack gives, by `UiSprite` index (R195).
  ui: Vec<Option<PackImage>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TexturePack {
  /// Reads the resource pack stack `stack` for the blocks, items, and
  /// interface pictures of `content`. Each file comes from the first pack
  /// of the stack that has it (R195).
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
    let mut pack = TexturePack::from_files(content, blocks, items)?;
    pack.ui = read_ui(stack)?;
    Ok(pack)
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
    let (tiles, unmatched) = block_tiles(content, blocks)?;
    let unmatched = unmatched
      .into_iter()
      .filter(|name| destroy_stage_index(name).is_none())
      .collect();
    let (sprites, item_unmatched) = item_sprites(content, items)?;
    Ok(TexturePack {
      tiles,
      unmatched,
      sprites,
      item_unmatched,
      destroy,
      ui: vec![None; UiSprite::ALL.len()],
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

  /// The number of interface pictures the stack gives.
  pub fn ui_applied(&self) -> usize {
    self.ui.iter().flatten().count()
  }

  /// The 256 texels of destroy stage `stage`, or None when the pack has
  /// no file for it (R155).
  pub(crate) fn destroy_stage(&self, stage: usize) -> Option<&[u32]> {
    self.destroy.get(stage).and_then(Option::as_deref)
  }

  /// The number of destroy stages the pack gives.
  pub fn destroy_applied(&self) -> usize {
    self.destroy.iter().flatten().count()
  }

  /// The 256 texels that replace tile `index`, as 0xAARRGGBB, or None
  /// when the pack has no texture for that tile.
  pub fn tile(&self, index: usize) -> Option<&[u32]> {
    self.tiles.get(index).and_then(Option::as_deref)
  }

  /// The 256 texels of the sprite of `item`, as 0xAARRGGBB, or None when
  /// the pack has no texture for that item.
  pub(crate) fn sprite(&self, item: ItemId) -> Option<&[u32]> {
    self.sprites.get(item.0 as usize).and_then(Option::as_deref)
  }

  /// The number of tiles the pack replaces.
  pub fn applied(&self) -> usize {
    self.tiles.iter().filter(|tile| tile.is_some()).count()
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

/// The tile texels of the block files, by tile index, and the names of
/// the files that name no block.
///
/// # Errors
///
/// The decode errors of any block file that a block uses.
fn block_tiles(
  content: &Content,
  files: PackFiles,
) -> Result<(TexelTable, Vec<String>), TexturePackError> {
  let defs = content.blocks.defs();
  let bytes_of: BTreeMap<String, Vec<u8>> = files.into_iter().collect();
  let mut named: BTreeSet<String> = BTreeSet::new();
  let mut decoded: BTreeMap<String, Vec<u32>> = BTreeMap::new();
  let mut tiles = vec![None; defs.len() * ROLES_PER_BLOCK];
  for (block, def) in defs.iter().enumerate() {
    let own = def.name.to_string();
    let base = texture_base(def.kind).map(|kind| {
      content.blocks.def(content.blocks.id(kind)).name.to_string()
    });
    named.insert(format!("{own}.png"));
    for (_, suffix) in FACE_FILES {
      named.insert(format!("{own}_{suffix}.png"));
    }
    let names: Vec<&str> = std::iter::once(own.as_str())
      .chain(base.as_deref())
      .collect();
    for (role, suffix) in FACE_FILES {
      let Some(file) = texture_file(&bytes_of, &names, suffix) else {
        continue;
      };
      if !decoded.contains_key(&file) {
        let texels = decode_tile(&file, &bytes_of[&file])?;
        decoded.insert(file.clone(), texels);
      }
      tiles[block * ROLES_PER_BLOCK + role] = Some(decoded[&file].clone());
    }
  }
  let unmatched: Vec<String> = bytes_of
    .keys()
    .filter(|name| !named.contains(*name))
    .cloned()
    .collect();
  Ok((tiles, unmatched))
}

/// The block whose texture a slab, stairs, or wall takes when the pack has
/// no file of its own. Stairs and slabs copy their base block (Spec 4.4.2,
/// L1597 and L1598; wool and concrete, L1702 and L1704); a wall is made of
/// its rock (R187).
fn texture_base(kind: BlockKind) -> Option<BlockKind> {
  match kind {
    BlockKind::RockStairs(r)
    | BlockKind::RockSlab(r)
    | BlockKind::RockWall(r) => Some(BlockKind::Rock(r)),
    BlockKind::WoodStairs(w) | BlockKind::WoodSlab(w) => {
      Some(BlockKind::Planks(w))
    }
    BlockKind::PetrifiedOakSlab => Some(BlockKind::Planks(WoodType::Oak)),
    BlockKind::CutCopperStairs(s) | BlockKind::CutCopperSlab(s) => {
      Some(BlockKind::CutCopper(s))
    }
    BlockKind::WoolSlab(c) | BlockKind::WoolStairs(c) => {
      Some(BlockKind::Wool(c))
    }
    BlockKind::ConcreteSlab(c) | BlockKind::ConcreteStairs(c) => {
      Some(BlockKind::Concrete(c))
    }
    _ => None,
  }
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

/// The texels of the destroy stage files in `files`, by stage (R155).
///
/// # Errors
///
/// `Png`, `Colour`, or `Shape` for a stage file the loader cannot read.
fn destroy_stages(
  files: &PackFiles,
) -> Result<TexelTable, TexturePackError> {
  let mut stages = vec![None; DESTROY_STAGES];
  for (name, bytes) in files {
    if let Some(stage) = destroy_stage_index(name) {
      stages[stage] = Some(decode_tile(name, bytes)?);
    }
  }
  Ok(stages)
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
    let file = format!("{}.png", def.name);
    named.insert(file.clone());
    if let Some(bytes) = bytes_of.get(&file) {
      let texels = decode_tile(&file, bytes)?;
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
  use haiku_content::{BlockKind, DyeColor, ItemKind, WoodType};
  use haiku_core::Direction;

  const RED: u32 = 0xFFFF_0000;
  const GREEN: u32 = 0xFF00_FF00;
  const BLUE: u32 = 0xFF00_00FF;

  /// The PNG of a 16 by 16 texture with every texel `colour`.
  fn solid(colour: u32) -> Vec<u8> {
    let rgb = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8];
    let data: Vec<u8> = (0..256)
      .flat_map(|_| [rgb[0], rgb[1], rgb[2], 255])
      .collect();
    encode_png(16, 16, png::ColorType::Rgba, &data)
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
    assert!(all_texels(pack.tile(bottom.index()), GREEN));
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
    // Stone, its slab, and its stairs take the stone file (R187), three
    // faces each. The catalog has no stone wall.
    let rock = haiku_content::RockKind::Stone;
    let taking_stone = content
      .blocks
      .defs()
      .iter()
      .filter(|d| {
        d.kind == BlockKind::Rock(rock)
          || texture_base(d.kind) == Some(BlockKind::Rock(rock))
      })
      .count();
    assert_eq!(taking_stone, 3, "stone, its slab, and its stairs");
    assert_eq!(pack.applied(), 3 * taking_stone);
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
}
