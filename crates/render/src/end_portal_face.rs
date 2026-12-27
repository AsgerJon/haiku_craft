//! The top face of the End Portal, cut from the picture that a resource
//! pack gives the portal (R570).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_atlas::TILE_SIDE;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::{decode_image, tile_of};
use crate::texture_pack_source::layer_file;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The picture of the End Portal in a pack: the star field that the
/// portal's surface shows (Spec 13.6 [L6225]). It is an entity picture,
/// not a block file. Faithful has none, and chill-pack under it has
/// (R556).
const PORTAL_FILE: &str =
  "assets/minecraft/textures/entity/end_portal/end_portal.png";

/// The sides of the squares of equal texels that a picture is looked
/// over for, largest first (own values, R570): a picture drawn at 16
/// texels a block and stored larger is made of such squares.
const SQUARE_SIDES: [u32; 3] = [8, 4, 2];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The tile of the top face of the End Portal from the stack `stack`,
/// or None when no pack has the portal's picture, which leaves the
/// built-in tile.
///
/// The tile is still. Spec 13.3 [L6144] says the portal is no moving
/// picture but a shader of many layers of this picture (13.6 [L6225]),
/// which is not built, and no pack of the stack marks the picture as
/// moving.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
pub(crate) fn end_portal_face(
  stack: &ResourcePackStack,
) -> Result<Option<Vec<u32>>, TexturePackError> {
  match layer_file(stack, PORTAL_FILE)? {
    Some(bytes) => {
      let picture = decode_image(PORTAL_FILE, &bytes)?;
      Ok(Some(portal_tile(&picture)))
    }
    None => Ok(None),
  }
}

/// The tile that shows the top left corner of `picture`, one texel of
/// the tile for each texel the picture was drawn with (APPROX: the
/// documents give the portal a shader over this picture and no still
/// look; R570).
///
/// The picture is a star field far larger than a tile. Shrunk to one
/// tile its stars would fade into the dark, so a part of it is shown
/// at its own grain instead. A picture stored as squares of equal
/// texels counts each square as one texel. A picture too small to fill
/// the tile so is stretched over it.
fn portal_tile(picture: &PackImage) -> Vec<u32> {
  let side = (TILE_SIDE * square_side(picture))
    .min(picture.width())
    .min(picture.height());
  tile_of(picture, (0, 0, side, side))
}

/// The side of the largest square of `SQUARE_SIDES` such that `picture`
/// is made of squares of that side with one colour each, or 1 when it
/// is made of none of them.
fn square_side(picture: &PackImage) -> u32 {
  for side in SQUARE_SIDES {
    if made_of_squares(picture, side) {
      return side;
    }
  }
  1
}

/// Whether `picture` divides into squares of `side` texels a side that
/// hold one colour each.
fn made_of_squares(picture: &PackImage, side: u32) -> bool {
  let (width, height) = (picture.width(), picture.height());
  if !width.is_multiple_of(side) || !height.is_multiple_of(side) {
    return false;
  }
  (0..height).all(|y| {
    (0..width).all(|x| {
      picture.texel(x, y) == picture.texel(x - x % side, y - y % side)
    })
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use haiku_content::{BlockKind, Content};
  use haiku_core::Direction;

  use super::*;
  use crate::sky_art::SkyArt;
  use crate::texture_atlas::TextureAtlas;
  use crate::texture_id::{
    TextureId, ROLES_PER_BLOCK, ROLE_BOTTOM, ROLE_SIDE, ROLE_TOP,
  };
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;

  /// A dark texel of the test pictures.
  const DARK: u32 = 0xFF1D_2431;

  /// A star texel of the test pictures.
  const STAR: u32 = 0xFFEE_F2F6;

  /// A picture of `side` by `side` texels made of squares of `square`
  /// texels a side, with a star in every square whose column and row,
  /// counted in squares, are both multiples of three.
  fn star_field(side: u32, square: u32) -> PackImage {
    let mut texels = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
      for x in 0..side {
        let star = (x / square).is_multiple_of(3)
          && (y / square).is_multiple_of(3);
        texels.push(if star { STAR } else { DARK });
      }
    }
    PackImage::new(side, side, texels)
  }

  /// The texel of `tile` at column `x` and row `y`.
  fn at(tile: &[u32], x: u32, y: u32) -> u32 {
    tile[(y * TILE_SIDE + x) as usize]
  }

  #[test]
  fn r570_the_squares_of_a_stored_picture_are_found() {
    assert_eq!(square_side(&star_field(256, 4)), 4);
    assert_eq!(square_side(&star_field(64, 8)), 8);
    assert_eq!(square_side(&star_field(64, 2)), 2);
    assert_eq!(square_side(&star_field(64, 1)), 1);
  }

  #[test]
  fn r570_a_picture_of_squares_shows_one_square_a_texel() {
    // The picture of the stack: 256 texels a side in squares of 4. The
    // tile shows its top left 128 texels, so the stars stay whole
    // texels and none is blurred into the dark.
    let tile = portal_tile(&star_field(256, 4));
    assert_eq!(tile.len(), (TILE_SIDE * TILE_SIDE) as usize);
    for y in 0..TILE_SIDE {
      for x in 0..TILE_SIDE {
        let star = x.is_multiple_of(3) && y.is_multiple_of(3);
        let want = if star { STAR } else { DARK };
        assert_eq!(at(&tile, x, y), want, "texel ({x}, {y})");
      }
    }
  }

  #[test]
  fn r570_a_picture_at_its_own_grain_shows_its_corner_texel_by_texel() {
    let picture = star_field(256, 1);
    let tile = portal_tile(&picture);
    for y in 0..TILE_SIDE {
      for x in 0..TILE_SIDE {
        assert_eq!(at(&tile, x, y), picture.texel(x, y), "({x}, {y})");
      }
    }
  }

  /// A pack folder named `name` in the temp directory, with a textures
  /// folder and, when `portal` is true, the End Portal's picture: 64 by
  /// 64 texels, every one `DARK`.
  fn pack_with(name: &str, portal: bool) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_end_portal_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    fs::create_dir_all(dir.join("assets/minecraft/textures"))
      .expect("make the textures folder");
    if portal {
      let file = dir.join(PORTAL_FILE);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the picture folder");
      let [alpha, red, green, blue] = DARK.to_be_bytes();
      let data: Vec<u8> = (0..64 * 64)
        .flat_map(|_| [red, green, blue, alpha])
        .collect();
      let png = encode_png(64, 64, png::ColorType::Rgba, &data);
      fs::write(&file, png).expect("write the picture");
    }
    dir
  }

  #[test]
  fn r570_the_top_of_the_end_portal_is_the_picture_of_the_pack() {
    let content = Content::get();
    let dir = pack_with("with", true);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let block = content.blocks.id(BlockKind::EndPortal);
    let first = block.index() * ROLES_PER_BLOCK;
    let top = pack.tile(first + ROLE_TOP).expect("the top has a tile");
    assert!(top.iter().all(|&texel| texel == DARK));
    // The sides and the bottom keep the built-in look.
    assert!(pack.tile(first + ROLE_SIDE).is_none());
    assert!(pack.tile(first + ROLE_BOTTOM).is_none());
    let atlas = TextureAtlas::with_pack(content, &pack);
    let up = TextureId::for_face(block, Direction::Up, None);
    assert_eq!(atlas.texel(up, 5, 7), DARK);
    // An opaque picture is not a veil, so the face hides what is under
    // it, and the built-in sides stay the veil they were.
    assert!(!atlas.is_veiled(up));
    let north = TextureId::for_face(block, Direction::North, None);
    assert!(atlas.is_veiled(north));
    assert_ne!(atlas.texel(north, 5, 7), DARK);
  }

  #[test]
  fn r570_without_the_picture_the_end_portal_keeps_its_built_in_top() {
    let content = Content::get();
    let dir = pack_with("without", false);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    let face = end_portal_face(&stack);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    assert!(face.expect("nothing to read").is_none());
    let block = content.blocks.id(BlockKind::EndPortal);
    assert!(pack.tile(block.index() * ROLES_PER_BLOCK + ROLE_TOP).is_none());
    // Such a pack has no picture of the sky either.
    assert_eq!(pack.sky(), &SkyArt::default());
    let atlas = TextureAtlas::with_pack(content, &pack);
    let built_in = TextureAtlas::build(content);
    let up = TextureId::for_face(block, Direction::Up, None);
    assert_eq!(atlas.texel(up, 5, 7), built_in.texel(up, 5, 7));
    assert!(atlas.is_veiled(up), "the built-in top is a veil");
  }

  #[test]
  fn r570_a_small_picture_is_stretched_over_the_tile() {
    let picture = PackImage::new(2, 2, vec![STAR, DARK, DARK, STAR]);
    let tile = portal_tile(&picture);
    let half = TILE_SIDE / 2;
    assert_eq!(at(&tile, 0, 0), STAR);
    assert_eq!(at(&tile, half - 1, half - 1), STAR);
    assert_eq!(at(&tile, half, 0), DARK);
    assert_eq!(at(&tile, 0, half), DARK);
    assert_eq!(at(&tile, TILE_SIDE - 1, TILE_SIDE - 1), STAR);
  }
}
