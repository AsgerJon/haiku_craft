//! WornPiece: an armour piece as a model wears it, and the pictures that
//! are drawn over each other for it (R565, R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, ArmorTrim, Content, ItemKind,
};
use haiku_core::Rgb;
use haiku_items::ItemStack;

use crate::armour_looks::ArmourLooks;
use crate::skin_key::SkinKey;
use crate::trim_look::trim_tint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a picture lies outside the one below it, in texels of the body,
/// so that it wins the depth test (APPROX, own value: too little to see).
const LAYER_LIFT: f64 = 0.05;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One picture of a worn piece: its key, the colour it is multiplied by or
/// None, and how far it lies outside the piece, in texels of the body.
pub(crate) type ArmourLayer = (SkinKey, Option<Rgb>, f64);

/// An armour piece that a player or a creature wears, with its dye colour
/// and its trim (R565, R566).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WornPiece {
  /// The piece.
  pub(crate) piece: ArmorPiece,
  /// The material of the piece.
  pub(crate) material: ArmorMaterial,
  /// The dye colour, or None for an undyed piece.
  pub(crate) dyed: Option<Rgb>,
  /// The trim, or None.
  pub(crate) trim: Option<ArmorTrim>,
  /// Whether the shimmer of an enchanted item lies over it (R590).
  pub(crate) shimmers: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WornPiece {
  /// The worn piece of `stack`, or None when it is no armour, such as a
  /// head or the wings.
  pub(crate) fn of(stack: &ItemStack, content: &Content) -> Option<Self> {
    let ItemKind::Armor(piece, material) = stack.def(content).kind else {
      return None;
    };
    Some(WornPiece {
      piece,
      material,
      dyed: stack.dyed,
      trim: stack.trim,
      shimmers: stack.shimmers(content),
    })
  }

  /// The pictures of the piece from the body outward (elytra spec,
  /// "Leather armor dyeing" and "Armor trims", Worn model). An undyed
  /// piece is its ordinary picture, in which leather has its brown and its
  /// stitches already. A dyed one is the light leather in the colour of
  /// the dye, under the stitches in their own colour. The trim is on top
  /// of either. Stitches and trims that `looks` has no picture of, as
  /// without a resource pack, are left out.
  ///
  /// # Panics
  ///
  /// When the piece is dyed and not of leather, which no recipe gives and
  /// no save holds.
  pub(crate) fn layers(&self, looks: &ArmourLooks) -> Vec<ArmourLayer> {
    let mut layers = Vec::with_capacity(3);
    match self.dyed {
      Some(color) => {
        assert_eq!(
          self.material,
          ArmorMaterial::Leather,
          "only leather armour is dyed"
        );
        layers.push((SkinKey::Leather(self.piece), Some(color), 0.0));
        let stitches = SkinKey::Stitches(self.piece);
        if looks.picture(stitches).is_some() {
          layers.push((stitches, None, LAYER_LIFT));
        }
      }
      None => {
        let key = SkinKey::Armour(self.piece, self.material);
        layers.push((key, None, 0.0));
      }
    }
    if let Some(trim) = self.trim {
      let key = SkinKey::Trim(self.piece, trim.pattern);
      if looks.picture(key).is_some() {
        let tint = trim_tint(trim.material, self.material);
        layers.push((key, Some(tint), 2.0 * LAYER_LIFT));
      }
    }
    layers
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{TrimMaterial, TrimPattern};

  use super::*;
  use crate::pack_image::PackImage;

  /// The dye colour of the tests.
  const DYE: Rgb = Rgb::from_hex(0x3C_44_AA);

  /// The trim of the tests.
  const TRIM: ArmorTrim = ArmorTrim {
    pattern: TrimPattern::Coast,
    material: TrimMaterial::Gold,
  };

  /// Looks with the stitches of a chestplate and the trim of `TRIM` on it.
  fn looks() -> ArmourLooks {
    let mut looks = ArmourLooks::default();
    let piece = ArmorPiece::Chestplate;
    let picture = PackImage::new(1, 1, vec![0xFF_FF_FF_FF]);
    looks.set(SkinKey::Stitches(piece), picture.clone());
    looks.set(SkinKey::Trim(piece, TRIM.pattern), picture);
    looks
  }

  /// A worn chestplate of `material`.
  fn chestplate(material: ArmorMaterial) -> WornPiece {
    WornPiece {
      piece: ArmorPiece::Chestplate,
      material,
      dyed: None,
      trim: None,
      shimmers: false,
    }
  }

  #[test]
  fn r565_a_stack_gives_its_piece_with_its_colour_and_its_trim() {
    let c = Content::get();
    let kind = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather);
    let boots = ItemStack::of(kind, 1, c);
    let plain = WornPiece::of(&boots, c).expect("boots are armour");
    assert_eq!((plain.dyed, plain.trim), (None, None));
    let stack = boots.with_dyed(DYE, c).with_trim(TRIM, c);
    let worn = WornPiece::of(&stack, c).expect("boots are armour");
    assert_eq!(worn.piece, ArmorPiece::Boots);
    assert_eq!(worn.material, ArmorMaterial::Leather);
    assert_eq!((worn.dyed, worn.trim), (Some(DYE), Some(TRIM)));
    let wings = ItemStack::of(ItemKind::Elytra, 1, c);
    assert_eq!(WornPiece::of(&wings, c), None, "wings are no armour");
  }

  #[test]
  fn r590_an_enchanted_piece_shimmers_and_a_plain_one_does_not() {
    let c = Content::get();
    let kind = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let boots = ItemStack::of(kind, 1, c);
    let worn = |stack: &ItemStack| {
      WornPiece::of(stack, c).expect("boots are armour").shimmers
    };
    assert!(!worn(&boots));
    let falling = haiku_content::Enchantment::FeatherFalling;
    assert!(worn(&boots.with_enchants(vec![(falling, 4)], c)));
  }

  #[test]
  fn r565_undyed_armour_is_its_one_ordinary_picture() {
    for material in [ArmorMaterial::Leather, ArmorMaterial::Iron] {
      let key = SkinKey::Armour(ArmorPiece::Chestplate, material);
      let layers = chestplate(material).layers(&looks());
      assert_eq!(layers, vec![(key, None, 0.0)]);
    }
  }

  #[test]
  fn r565_dyed_leather_lies_under_its_stitches_and_its_trim() {
    let worn = WornPiece {
      dyed: Some(DYE),
      trim: Some(TRIM),
      ..chestplate(ArmorMaterial::Leather)
    };
    let layers = worn.layers(&looks());
    let piece = ArmorPiece::Chestplate;
    let gold = trim_tint(TrimMaterial::Gold, ArmorMaterial::Leather);
    let drawn: Vec<(SkinKey, Option<Rgb>)> =
      layers.iter().map(|&(key, tint, _)| (key, tint)).collect();
    assert_eq!(
      drawn,
      vec![
        (SkinKey::Leather(piece), Some(DYE)),
        (SkinKey::Stitches(piece), None),
        (SkinKey::Trim(piece, TRIM.pattern), Some(gold)),
      ]
    );
    // Each lies outside the one before it.
    assert_eq!(layers[0].2, 0.0);
    assert!(layers.windows(2).all(|w| w[0].2 < w[1].2));
    // Without the pictures of a pack the colour alone is left.
    let bare = worn.layers(&ArmourLooks::default());
    assert_eq!(bare, vec![(SkinKey::Leather(piece), Some(DYE), 0.0)]);
  }

  #[test]
  #[should_panic(expected = "only leather armour is dyed")]
  fn r565_a_dyed_iron_piece_is_refused() {
    let worn = WornPiece {
      dyed: Some(DYE),
      ..chestplate(ArmorMaterial::Iron)
    };
    worn.layers(&ArmourLooks::default());
  }
}
