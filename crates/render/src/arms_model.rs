//! What the entity models know of banners and of shields with arms: the page
//! of their composed pictures (R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::arms_key::ArmsKey;
use crate::arms_looks::ArmsLooks;
use crate::arms_page::ArmsPage;
use crate::entity_model::EntityModel;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityModel {
  /// Sets the pictures of banners and of shields with arms, those of a
  /// resource pack or our own (`ArmsLooks::default`). Every design is
  /// composed anew when it is next seen.
  pub fn set_arms_looks(&mut self, looks: ArmsLooks) {
    let page = self.arms.get_mut();
    // The page starts anew with a count of 0, and the sum must not come back
    // to a number that the GPU has seen (`skin_revision`).
    let grown = page.grown();
    *page = ArmsPage::new(looks);
    self.raise_revision(1 + grown);
  }

  /// Starts a frame: what no one looks at in it may give up its place on
  /// the page.
  pub(crate) fn begin_arms_frame(&self) {
    self.arms.borrow_mut().begin_frame();
  }

  /// The place of the picture of `key` on the page `SkinKey::Arms`, as the
  /// column and the row of its first texel. It is composed when it is not
  /// there, for which the page lies in a cell: what is drawn asks for its
  /// pictures while the models are only read.
  pub(crate) fn arms_origin(&self, key: ArmsKey) -> (u32, u32) {
    self.arms.borrow_mut().origin(key)
  }

  /// The texels to a unit of the picture of `key`.
  pub(crate) fn arms_fine(&self, key: ArmsKey) -> u32 {
    self.arms.borrow().fine(key)
  }

  /// The texels to a unit of the sheet with the wood of the banners.
  pub(crate) fn wood_fine(&self) -> u32 {
    self.arms.borrow().looks().cloth.fine()
  }

  /// The slots of the page that were filled since the last call.
  pub(crate) fn take_fresh_arms(&self) -> Vec<usize> {
    self.arms.borrow_mut().take_fresh()
  }

  /// What `read` makes of the page. It is not to ask the models for another
  /// picture meanwhile.
  pub(crate) fn with_arms<R>(&self, read: impl FnOnce(&ArmsPage) -> R) -> R {
    read(&self.arms.borrow())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BannerArms, Content, DyeColor};

  use crate::skin_key::SkinKey;

  #[test]
  fn r652_the_revision_of_the_pictures_never_comes_back() {
    let mut models = EntityModel::new(Content::get());
    let before = models.skin_revision();
    // Five full rows, and one design more.
    for dye in DyeColor::ALL {
      for field in &DyeColor::ALL[..4] {
        let layer = haiku_content::BannerLayer {
          pattern: haiku_content::BannerPattern::Fess,
          dye,
        };
        let arms = BannerArms::plain(*field).with_layer(layer);
        models.arms_origin(ArmsKey::Cloth(arms));
      }
    }
    let grown = models.skin_revision();
    assert_eq!(grown, before + 1, "64 designs need a sixth row");
    models.set_arms_looks(ArmsLooks::default());
    assert!(models.skin_revision() > grown);
  }

  #[test]
  fn r652_the_models_show_the_page_as_one_picture() {
    let models = EntityModel::new(Content::get());
    let red = ArmsKey::Cloth(BannerArms::plain(DyeColor::Red));
    let (x, y) = models.arms_origin(red);
    let size = models.skin_size(SkinKey::Arms);
    assert!(x < size.0 && y < size.1);
    let texel = models.skin_texel(SkinKey::Arms, x + 10, y + 20);
    assert_eq!(texel >> 24, 0xFF);
    assert_eq!(models.with_arms(|page| page.texel(x + 10, y + 20)), texel);
    let keys = models.skin_keys();
    assert!(keys.contains(&SkinKey::Arms));
    assert!(keys.contains(&SkinKey::Banner));
  }
}
