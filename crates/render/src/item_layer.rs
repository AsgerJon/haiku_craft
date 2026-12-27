//! ItemLayer: the pictures that a dyed or a trimmed item is drawn with, as
//! an icon and as a model (elytra spec, Item model; R565, R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::Rgb;
use haiku_items::ItemStack;

use crate::item_model::ItemModel;
use crate::look_tiles::{
  leather_look, stitches_look, trim_look, TORN_LOOK, WINGS_LOOK,
};
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::trim_look::trim_tint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tint of a picture that keeps its own colours.
const OWN_COLOURS: Rgb = Rgb::from_hex(0xFF_FF_FF);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One picture of an item and the colour it is multiplied by, white for
/// one that keeps its own colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ItemLayer<'a> {
  /// The tile of the picture, for an icon.
  pub(crate) tile: TextureId,
  /// The model of the picture, for a held or a dropped item.
  pub(crate) model: &'a ItemModel,
  /// The colour that every texel is multiplied by.
  pub(crate) tint: Rgb,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> ItemLayer<'a> {
  /// The look picture at `place` of `atlas` in the colour `tint`, or None
  /// when the pack has none.
  fn look(
    atlas: &'a TextureAtlas,
    place: usize,
    tint: Rgb,
  ) -> Option<ItemLayer<'a>> {
    let (tile, model) = atlas.look_picture(place)?;
    Some(ItemLayer { tile, model, tint })
  }

  /// The ordinary sprite of the item of `kind`, or None when the pack has
  /// none.
  fn sprite(
    atlas: &'a TextureAtlas,
    kind: ItemKind,
    content: &Content,
  ) -> Option<ItemLayer<'a>> {
    let id = content.items.id(kind);
    Some(ItemLayer {
      tile: atlas.item_tile(id)?,
      model: atlas.item_model(id)?,
      tint: OWN_COLOURS,
    })
  }
}

/// The pictures of `stack` from the lowest to the topmost, or none for a
/// stack that is drawn as any other item: one that is neither dyed nor
/// trimmed, or one that the pack has no pictures for.
///
/// A dyed piece of leather is its light picture in the colour of the dye,
/// under its stitches; dyed wings are their pale picture, the torn one
/// when they carry no more (R565). A trimmed piece of armour has its trim
/// on top, in the colour of the trim material (R566). A trim on wings
/// shows nothing, since there is no picture of one (elytra spec, "Gaps").
pub(crate) fn look_layers<'a>(
  stack: &ItemStack,
  content: &Content,
  atlas: &'a TextureAtlas,
) -> Vec<ItemLayer<'a>> {
  let kind = stack.def(content).kind;
  let trim = match (kind, stack.trim) {
    (ItemKind::Armor(piece, material), Some(trim)) => {
      let tint = trim_tint(trim.material, material);
      ItemLayer::look(atlas, trim_look(piece), tint)
    }
    _ => None,
  };
  let (base, stitches) = match (stack.dyed, kind) {
    (Some(color), ItemKind::Armor(piece, _)) => (
      ItemLayer::look(atlas, leather_look(piece), color),
      ItemLayer::look(atlas, stitches_look(piece), OWN_COLOURS),
    ),
    (Some(color), _) => {
      let whole = || ItemLayer::look(atlas, WINGS_LOOK, color);
      let wings = if stack.is_worn_out(content) {
        ItemLayer::look(atlas, TORN_LOOK, color).or_else(whole)
      } else {
        whole()
      };
      (wings, None)
    }
    (None, _) if trim.is_some() => {
      (ItemLayer::sprite(atlas, kind, content), None)
    }
    (None, _) => (None, None),
  };
  let Some(base) = base else {
    return Vec::new();
  };
  std::iter::once(base).chain(stitches).chain(trim).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    ArmorMaterial, ArmorPiece, ArmorTrim, TrimMaterial, TrimPattern,
  };

  use super::*;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;

  /// The dye colour of the tests.
  const DYE: Rgb = Rgb::from_hex(0x5E_7C_16);

  /// The trim of the tests.
  const TRIM: ArmorTrim = ArmorTrim {
    pattern: TrimPattern::Eye,
    material: TrimMaterial::Diamond,
  };

  /// The sheet of a pack of the item files `names`, each a picture of one
  /// grey of its own.
  fn atlas_of(names: &[&str]) -> TextureAtlas {
    let files = names
      .iter()
      .zip(0x40_u8..)
      .map(|(name, grey)| {
        let data: Vec<u8> =
          (0..256).flat_map(|_| [grey, grey, grey, 0xFF]).collect();
        let png = encode_png(16, 16, png::ColorType::Rgba, &data);
        (name.to_string(), png)
      })
      .collect();
    let content = Content::get();
    let pack =
      TexturePack::from_files(content, Vec::new(), files).expect("loads");
    TextureAtlas::with_pack(content, &pack)
  }

  /// One helmet of `material`.
  fn helmet(material: ArmorMaterial) -> ItemStack {
    let kind = ItemKind::Armor(ArmorPiece::Helmet, material);
    ItemStack::of(kind, 1, Content::get())
  }

  /// The tiles and tints of the layers of `stack`.
  fn drawn(
    stack: &ItemStack,
    atlas: &TextureAtlas,
  ) -> Vec<(TextureId, Rgb)> {
    let layers = look_layers(stack, Content::get(), atlas);
    layers.iter().map(|layer| (layer.tile, layer.tint)).collect()
  }

  /// The tile of the look picture at `place`.
  fn tile(atlas: &TextureAtlas, place: usize) -> TextureId {
    atlas.look_picture(place).expect("the pack has the picture").0
  }

  #[test]
  fn r565_a_plain_item_has_no_layers_of_its_own() {
    let atlas = atlas_of(&["leather_helmet.png", "iron_helmet.png"]);
    for material in [ArmorMaterial::Leather, ArmorMaterial::Iron] {
      assert!(drawn(&helmet(material), &atlas).is_empty(), "{material:?}");
    }
  }

  #[test]
  fn r565_a_dyed_helmet_is_its_leather_its_stitches_and_its_trim() {
    let c = Content::get();
    let atlas = atlas_of(&[
      "leather_helmet.png",
      "leather_helmet_overlay.png",
      "helmet_trim.png",
    ]);
    let piece = ArmorPiece::Helmet;
    let dyed = helmet(ArmorMaterial::Leather).with_dyed(DYE, c);
    let leather = (tile(&atlas, leather_look(piece)), DYE);
    let stitches = (tile(&atlas, stitches_look(piece)), OWN_COLOURS);
    assert_eq!(drawn(&dyed, &atlas), vec![leather, stitches]);
    let both = dyed.with_trim(TRIM, c);
    let tint = trim_tint(TrimMaterial::Diamond, ArmorMaterial::Leather);
    let trim = (tile(&atlas, trim_look(piece)), tint);
    assert_eq!(drawn(&both, &atlas), vec![leather, stitches, trim]);
  }

  #[test]
  fn r566_a_trimmed_helmet_is_its_sprite_under_the_trim() {
    let c = Content::get();
    let atlas = atlas_of(&["iron_helmet.png", "helmet_trim.png"]);
    let iron = helmet(ArmorMaterial::Iron);
    let sprite = atlas.item_tile(iron.item).expect("the sprite");
    let trimmed = iron.with_trim(TRIM, c);
    let tint = trim_tint(TrimMaterial::Diamond, ArmorMaterial::Iron);
    let trim = (tile(&atlas, trim_look(ArmorPiece::Helmet)), tint);
    assert_eq!(drawn(&trimmed, &atlas), vec![(sprite, OWN_COLOURS), trim]);
    // Without the pictures the stack is drawn as any other.
    let bare = TextureAtlas::build(c);
    assert!(drawn(&trimmed, &bare).is_empty());
    let untrimmed = atlas_of(&["iron_helmet.png"]);
    assert!(drawn(&trimmed, &untrimmed).is_empty());
  }

  #[test]
  fn r565_dyed_wings_are_pale_and_torn_ones_show_the_torn_picture() {
    let c = Content::get();
    let atlas = atlas_of(&["elytra.png"]);
    let mut wings = ItemStack::of(ItemKind::Elytra, 1, c).with_dyed(DYE, c);
    let whole = (tile(&atlas, WINGS_LOOK), DYE);
    assert_eq!(drawn(&wings, &atlas), vec![whole]);
    wings.damage = 431;
    assert!(wings.is_worn_out(c));
    assert_eq!(drawn(&wings, &atlas), vec![whole], "no torn picture");
    let atlas = atlas_of(&["elytra.png", "elytra_broken.png"]);
    let torn = (tile(&atlas, TORN_LOOK), DYE);
    assert_eq!(drawn(&wings, &atlas), vec![torn]);
  }

  #[test]
  fn r566_a_trim_on_wings_shows_nothing() {
    let c = Content::get();
    let atlas = atlas_of(&["elytra.png", "chestplate_trim.png"]);
    let wings = ItemStack::of(ItemKind::Elytra, 1, c).with_trim(TRIM, c);
    assert!(drawn(&wings, &atlas).is_empty());
  }
}
