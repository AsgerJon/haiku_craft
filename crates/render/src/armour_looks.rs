//! ArmourLooks: the pictures that dyed and trimmed armour is drawn with
//! beside its ordinary ones (R565, R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorPiece, TrimPattern};

use crate::pack_image::PackImage;
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of armour pieces.
const PIECES: usize = ArmorPiece::ALL.len();

/// The place of the stitches of the first piece, after the leather.
const STITCHES: usize = PIECES;

/// The place of the pale wings, after the stitches.
const PALE_WINGS: usize = STITCHES + PIECES;

/// The place of the first trim, after the pale wings.
const TRIMS: usize = PALE_WINGS + 1;

/// The number of places: one for each key a look picture can have.
const PLACES: usize = TRIMS + PIECES * TrimPattern::ALL.len();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pictures of worn looks: the light leather that a dye colours, its
/// stitches, the pale wings, and the trims, each in the layout its key is
/// drawn with (R565, R566).
///
/// Every key has a fixed place, so that a texel is found at once: the GPU
/// path reads every texel of every picture for its skin sheet. A place is
/// empty when there is no picture, and nothing is drawn for it then.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmourLooks {
  /// The pictures with their keys, by `place_of`.
  pictures: Vec<Option<(SkinKey, PackImage)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for ArmourLooks {
  /// No pictures, as without a resource pack.
  fn default() -> ArmourLooks {
    ArmourLooks {
      pictures: vec![None; PLACES],
    }
  }
}

impl ArmourLooks {
  /// Puts `picture` in the place of `key`, over one that is there.
  ///
  /// # Panics
  ///
  /// When `key` is not one of a look: the leather and the stitches of a
  /// dyed piece, the pale wings, or a trim.
  pub(crate) fn set(&mut self, key: SkinKey, picture: PackImage) {
    let place = place_of(key)
      .unwrap_or_else(|| panic!("{key:?} is no picture of a look"));
    self.pictures[place] = Some((key, picture));
  }

  /// The picture of `key`, or None when there is none.
  pub(crate) fn picture(&self, key: SkinKey) -> Option<&PackImage> {
    let place = place_of(key)?;
    self.pictures[place].as_ref().map(|(_, picture)| picture)
  }

  /// The keys that have a picture, by place.
  pub(crate) fn keys(&self) -> impl Iterator<Item = SkinKey> + '_ {
    self.pictures.iter().flatten().map(|(key, _)| *key)
  }
}

/// The place of the picture of `key`, or None for a key of no look.
fn place_of(key: SkinKey) -> Option<usize> {
  match key {
    SkinKey::Leather(piece) => Some(piece.index()),
    SkinKey::Stitches(piece) => Some(STITCHES + piece.index()),
    SkinKey::PaleWings => Some(PALE_WINGS),
    SkinKey::Trim(piece, pattern) => {
      let first = TRIMS + piece.index() * TrimPattern::ALL.len();
      Some(first + pattern as usize)
    }
    SkinKey::Player
    | SkinKey::Armour(..)
    | SkinKey::Mob(_)
    | SkinKey::Wool(_)
    | SkinKey::Wings
    | SkinKey::Shield
    | SkinKey::Banner
    | SkinKey::Arms
    | SkinKey::Look(_)
    | SkinKey::BabyWool(_)
    | SkinKey::Crystal
    | SkinKey::Shade
    | SkinKey::Ball => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use haiku_content::ArmorMaterial;

  use super::*;

  /// Every key a look picture can have.
  fn all_keys() -> Vec<SkinKey> {
    let mut keys = vec![SkinKey::PaleWings];
    for piece in ArmorPiece::ALL {
      keys.push(SkinKey::Leather(piece));
      keys.push(SkinKey::Stitches(piece));
      for pattern in TrimPattern::ALL {
        keys.push(SkinKey::Trim(piece, pattern));
      }
    }
    keys
  }

  #[test]
  fn r566_every_look_key_has_a_place_of_its_own() {
    let keys = all_keys();
    assert_eq!(keys.len(), PLACES);
    let places: HashSet<usize> = keys
      .iter()
      .map(|&key| place_of(key).expect("a look has a place"))
      .collect();
    assert_eq!(places.len(), PLACES, "no two keys share a place");
    assert!(places.iter().all(|&place| place < PLACES));
    let iron = SkinKey::Armour(ArmorPiece::Helmet, ArmorMaterial::Iron);
    assert_eq!(place_of(iron), None, "ordinary armour is no look");
  }

  #[test]
  fn r566_a_picture_reads_back_by_its_key_and_replaces_the_old_one() {
    let mut looks = ArmourLooks::default();
    assert_eq!(looks.keys().count(), 0, "nothing without a pack");
    let key = SkinKey::Trim(ArmorPiece::Boots, TrimPattern::Wild);
    let other = SkinKey::Trim(ArmorPiece::Boots, TrimPattern::Ward);
    assert!(looks.picture(key).is_none());
    looks.set(key, PackImage::new(1, 1, vec![1]));
    looks.set(key, PackImage::new(1, 1, vec![2]));
    let texel = looks.picture(key).map(|p| p.texel(0, 0));
    assert_eq!(texel, Some(2));
    assert!(looks.picture(other).is_none());
    assert_eq!(looks.keys().collect::<Vec<_>>(), vec![key]);
  }

  #[test]
  #[should_panic(expected = "is no picture of a look")]
  fn r566_the_key_of_ordinary_wings_is_refused() {
    let picture = PackImage::new(1, 1, vec![0]);
    ArmourLooks::default().set(SkinKey::Wings, picture);
  }
}
