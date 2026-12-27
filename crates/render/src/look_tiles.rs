//! Look tiles: the pictures that the icons of dyed and trimmed items are
//! put together from (elytra spec, "Leather armor dyeing", "Addition:
//! dyeable elytra" and "Armor trims", Item model; R565, R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, ArmorPiece, Content, ItemKind};

use crate::dye_look::{pale_texels, tinted_texels, LEATHER_RGB};
use crate::item_model::ItemModel;
use crate::trim_look::trim_shades;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of armour pieces.
const PIECES: usize = ArmorPiece::ALL.len();

/// The place of the wings that a dye colours, after the leather pieces.
pub(crate) const WINGS_LOOK: usize = PIECES;

/// The place of the torn wings that a dye colours.
pub(crate) const TORN_LOOK: usize = WINGS_LOOK + 1;

/// The place of the stitches of the first leather piece.
const STITCHES: usize = TORN_LOOK + 1;

/// The place of the trim of the first armour piece.
const TRIMS: usize = STITCHES + PIECES;

/// The number of look pictures: the four leather pieces, the wings and the
/// torn wings, all in light grey, the four stitches, and the four trims.
pub(crate) const LOOK_TILES: usize = TRIMS + PIECES;

/// The files of the stitches of leather icons in the item folder of a
/// pack, by `ArmorPiece::index`. Each lies over the icon of its piece.
pub(crate) const STITCH_FILES: [&str; PIECES] = [
  "leather_helmet_overlay.png",
  "leather_chestplate_overlay.png",
  "leather_leggings_overlay.png",
  "leather_boots_overlay.png",
];

/// The files of the trims of armour icons in the trim folder of a pack, by
/// `ArmorPiece::index`.
pub(crate) const TRIM_FILES: [&str; PIECES] = [
  "helmet_trim.png",
  "chestplate_trim.png",
  "leggings_trim.png",
  "boots_trim.png",
];

/// The lowest alpha of a texel that lies over the picture below it, as the
/// cutout of an item keeps it.
const SOLID_ALPHA: u32 = 0x80;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The place of the light leather of `piece`.
pub(crate) fn leather_look(piece: ArmorPiece) -> usize {
  piece.index()
}

/// The place of the stitches of the leather `piece`.
pub(crate) fn stitches_look(piece: ArmorPiece) -> usize {
  STITCHES + piece.index()
}

/// The place of the trim on `piece`.
pub(crate) fn trim_look(piece: ArmorPiece) -> usize {
  TRIMS + piece.index()
}

/// The model of the look picture at `place`: a solid sprite for what a dye
/// colours, a solid one a step further out for the stitches, which fill
/// holes of the leather and are part of its outline, and a layer further
/// out still for a trim, which lies over both.
pub(crate) fn look_model(
  place: usize,
  texels: &[u32],
  tile: u32,
) -> ItemModel {
  if place < STITCHES {
    ItemModel::from_texels(texels, tile)
  } else if place < TRIMS {
    ItemModel::from_texels(texels, tile).raised()
  } else {
    ItemModel::layer_from_texels(texels, tile).raised()
  }
}

/// The look pictures of a pack, by place, from its item `sprites` (by item
/// id), the picture `torn` of torn wings, and its `stitches` and `trims`
/// (by `ArmorPiece::index`). A picture the pack lacks is None.
///
/// The light icon of a leather piece becomes a look picture, with holes
/// where the stitches cover it, and the sprite of the piece becomes the
/// undyed one: in the brown of the spec, under its stitches. So undyed
/// leather is drawn as any other item.
pub(crate) fn bake_looks(
  content: &Content,
  sprites: &mut [Option<Vec<u32>>],
  torn: Option<&[u32]>,
  stitches: Vec<Option<Vec<u32>>>,
  trims: Vec<Option<Vec<u32>>>,
) -> Vec<Option<Vec<u32>>> {
  let id_of = |kind: ItemKind| content.items.id(kind).0 as usize;
  let mut looks: Vec<Option<Vec<u32>>> = vec![None; LOOK_TILES];
  for piece in ArmorPiece::ALL {
    let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
    let sprite = &mut sprites[id_of(kind)];
    let Some(light) = sprite.take() else {
      continue;
    };
    let brown = tinted_texels(&light, LEATHER_RGB);
    let (undyed, bare) = match &stitches[piece.index()] {
      Some(over) => (sewn(&brown, over), cut_out(&light, over)),
      None => (brown, light),
    };
    *sprite = Some(undyed);
    looks[leather_look(piece)] = Some(bare);
  }
  let wings = sprites[id_of(ItemKind::Elytra)].as_deref();
  looks[WINGS_LOOK] = wings.map(pale_texels);
  looks[TORN_LOOK] = torn.map(pale_texels);
  for (place, layer) in stitches.into_iter().enumerate() {
    looks[STITCHES + place] = layer;
  }
  for (place, layer) in trims.into_iter().enumerate() {
    looks[TRIMS + place] = layer.map(|texels| trim_shades(&texels));
  }
  looks
}

/// The texels of `under` with the solid ones of `over` laid on them.
fn sewn(under: &[u32], over: &[u32]) -> Vec<u32> {
  under
    .iter()
    .zip(over)
    .map(|(&below, &above)| {
      if above >> 24 >= SOLID_ALPHA {
        above
      } else {
        below
      }
    })
    .collect()
}

/// The texels of `under` with a hole under each solid one of `over`. The
/// stitches and the leather are both solid models, so a texel that both
/// had would give two side faces in one plane, which flicker (R565).
fn cut_out(under: &[u32], over: &[u32]) -> Vec<u32> {
  under
    .iter()
    .zip(over)
    .map(|(&low, &high)| if high >> 24 >= SOLID_ALPHA { 0 } else { low })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use haiku_core::Rgb;

  use super::*;
  use crate::texture_atlas::TILE_SIDE;
  use crate::textured_triangle::TexturedTriangle;

  /// A tile whose left half is `left` and whose right half is `right`.
  fn halves(left: u32, right: u32) -> Vec<u32> {
    (0..TILE_SIDE * TILE_SIDE)
      .map(|i| if i % TILE_SIDE < TILE_SIDE / 2 { left } else { right })
      .collect()
  }

  #[test]
  fn r566_every_look_has_a_place_of_its_own() {
    let mut places = vec![WINGS_LOOK, TORN_LOOK];
    for piece in ArmorPiece::ALL {
      places.push(leather_look(piece));
      places.push(stitches_look(piece));
      places.push(trim_look(piece));
      // The files stand in the order of the pieces.
      let name = piece.name();
      assert!(STITCH_FILES[piece.index()].contains(name), "{name}");
      assert!(TRIM_FILES[piece.index()].starts_with(name), "{name}");
    }
    assert_eq!(places.len(), LOOK_TILES);
    let own: HashSet<usize> = places.iter().copied().collect();
    assert_eq!(own.len(), LOOK_TILES, "no two looks share a place");
    assert!(own.iter().all(|&place| place < LOOK_TILES));
  }

  #[test]
  fn r565_the_undyed_sprite_is_brown_under_its_stitches() {
    let c = Content::get();
    let helmet = ArmorPiece::Helmet;
    let id_of = |kind: ItemKind| c.items.id(kind).0 as usize;
    let leather = id_of(ItemKind::Armor(helmet, ArmorMaterial::Leather));
    let iron = id_of(ItemKind::Armor(helmet, ArmorMaterial::Iron));
    let white = halves(0xFF_FF_FF_FF, 0xFF_FF_FF_FF);
    let mut sprites = vec![None; c.items.len()];
    sprites[leather] = Some(white.clone());
    sprites[iron] = Some(white.clone());
    let mut stitches = vec![None; PIECES];
    stitches[helmet.index()] = Some(halves(0, 0xFF_07_04_03));
    let trims = vec![None; PIECES];
    let looks =
      bake_looks(c, &mut sprites, None, stitches.clone(), trims);
    let brown = 0xFF00_0000 | LEATHER_RGB.to_u32();
    let undyed = halves(brown, 0xFF_07_04_03);
    assert_eq!(sprites[leather].as_ref(), Some(&undyed));
    assert_eq!(sprites[iron].as_ref(), Some(&white), "iron is as it was");
    // The light picture and the stitches are kept apart for a dyed one,
    // and no texel is solid in both.
    let bare = halves(0xFF_FF_FF_FF, 0);
    assert_eq!(looks[leather_look(helmet)].as_ref(), Some(&bare));
    let kept = &looks[stitches_look(helmet)];
    assert_eq!(kept, &stitches[helmet.index()]);
    assert!(looks[trim_look(helmet)].is_none());
    assert!(looks[WINGS_LOOK].is_none() && looks[TORN_LOOK].is_none());
    let boots = leather_look(ArmorPiece::Boots);
    assert!(looks[boots].is_none(), "the pack has no leather boots");
  }

  #[test]
  fn r565_the_wings_of_an_icon_are_made_pale_and_the_sprite_is_kept() {
    let c = Content::get();
    let elytra = c.items.id(ItemKind::Elytra).0 as usize;
    let slate = halves(0xFF_40_40_40, 0xFF_80_80_80);
    let mut sprites = vec![None; c.items.len()];
    sprites[elytra] = Some(slate.clone());
    let none = || vec![None; PIECES];
    let looks =
      bake_looks(c, &mut sprites, Some(&slate), none(), none());
    let pale = halves(0xFF_80_80_80, 0xFF_FF_FF_FF);
    assert_eq!(looks[WINGS_LOOK].as_ref(), Some(&pale));
    assert_eq!(looks[TORN_LOOK].as_ref(), Some(&pale));
    assert_eq!(sprites[elytra].as_ref(), Some(&slate), "undyed as before");
    let dye = Rgb::from_hex(0x16_9C_9C);
    let last = tinted_texels(&pale, dye)[TILE_SIDE as usize - 1];
    assert_eq!(last, 0xFF_16_9C_9C, "the dye in its own colour");
  }

  #[test]
  fn r565_the_stitches_of_a_dyed_piece_have_a_thickness() {
    // One stitched texel: a front, a back and its four edges.
    let mut texels = vec![0; (TILE_SIDE * TILE_SIDE) as usize];
    texels[(5 * TILE_SIDE + 5) as usize] = 0xFF_07_04_03;
    let model = look_model(stitches_look(ArmorPiece::Boots), &texels, 7);
    assert_eq!(model.triangles().len(), 12);
    // The edges reach from the front to the back, with no gap between.
    let depths = |tri: &TexturedTriangle| tri.corners.map(|p| p.z);
    let edges = model.triangles().iter().map(depths);
    let edges = edges.filter(|z| z.iter().any(|&d| d != z[0])).count();
    assert_eq!(edges, 8);
    let front = model.triangles()[0].corners[0].z;
    let mut all = model.triangles().iter().flat_map(depths);
    assert!(all.all(|z| z.abs() == front), "the sides reach both faces");
  }

  #[test]
  fn r566_a_trim_lies_outside_the_stitches_and_these_outside_the_sprite() {
    let texels = halves(0xFF_FF_FF_FF, 0xFF_FF_FF_FF);
    let reach = |place: usize| {
      look_model(place, &texels, 7)
        .triangles()
        .iter()
        .flat_map(|tri| tri.corners)
        .map(|p| p.z)
        .fold(f64::MIN, f64::max)
    };
    let helmet = ArmorPiece::Helmet;
    let (base, sewn, trim) = (
      reach(leather_look(helmet)),
      reach(stitches_look(helmet)),
      reach(trim_look(helmet)),
    );
    assert!(base < sewn && sewn < trim, "{base} {sewn} {trim}");
    let model = look_model(trim_look(helmet), &texels, 7);
    assert_eq!(model.triangles().len(), 4, "a front and a back");
    let low = model.triangles().iter().flat_map(|tri| tri.corners);
    let back = low.map(|p| p.z).fold(f64::MAX, f64::min);
    assert_eq!(back, -trim, "raised on both sides alike");
  }
}
