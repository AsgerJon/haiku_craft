//! Potion looks: which coloured layer a potion item draws, and its tint
//! (potion spec, Effect application, Colour; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::Rgb;
use haiku_items::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The coloured layer of the three potion bottles: the liquid in the
/// pack's `potion_overlay` (R547).
pub(crate) const LIQUID_LAYER: usize = 0;

/// The coloured layer of the tipped arrow: the head in the pack's
/// `tipped_arrow_head` (R547).
pub(crate) const ARROW_LAYER: usize = 1;

/// The largest value of a colour channel, as a float.
const CHANNEL_MAX: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The coloured layer and the colour of a potion item, or None for any
/// other stack. The three bottles draw the liquid layer and the tipped
/// arrow its head, each tinted with the colour of the potion the stack
/// holds, a custom colour included. No potion draws an enchantment glint
/// (the owner's rule, R547): there is no glint in the renderer.
pub(crate) fn potion_look(
  stack: &ItemStack,
  c: &Content,
) -> Option<(usize, Rgb)> {
  let color = stack.potion_color()?;
  let layer = match stack.def(c).kind {
    ItemKind::TippedArrow => ARROW_LAYER,
    ItemKind::Potion
    | ItemKind::SplashPotion
    | ItemKind::LingeringPotion => LIQUID_LAYER,
    _ => return None,
  };
  Some((layer, color))
}

/// A colour as the per-channel tint of textured geometry, each channel
/// from 0 to 1 (R547).
pub(crate) fn tint_of(color: Rgb) -> [f32; 3] {
  [
    f32::from(color.r) / CHANNEL_MAX,
    f32::from(color.g) / CHANNEL_MAX,
    f32::from(color.b) / CHANNEL_MAX,
  ]
}

/// The texel `argb` (0xAARRGGBB) with each colour channel multiplied by
/// the same channel of `color`, rounded; the alpha is kept (R547).
pub(crate) fn tint_texel(argb: u32, color: Rgb) -> u32 {
  let mul = |channel: u32, by: u8| (channel * u32::from(by) + 127) / 255;
  let r = mul((argb >> 16) & 0xFF, color.r);
  let g = mul((argb >> 8) & 0xFF, color.g);
  let b = mul(argb & 0xFF, color.b);
  (argb & 0xFF00_0000) | (r << 16) | (g << 8) | b
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{CustomPotion, PotionBase, PotionTier, PotionType};

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn r547_the_bottles_and_the_arrow_pick_their_layer_and_colour() {
    let c = content();
    let healing = PotionType::new(PotionBase::Healing, PotionTier::Normal);
    for kind in [
      ItemKind::Potion,
      ItemKind::SplashPotion,
      ItemKind::LingeringPotion,
    ] {
      let stack = ItemStack::of(kind, 1, c).with_potion(healing, c);
      let look = potion_look(&stack, c).expect("a potion look");
      assert_eq!(look, (LIQUID_LAYER, healing.color(None)), "{kind:?}");
    }
    let arrow = ItemStack::of(ItemKind::TippedArrow, 3, c)
      .with_potion(healing, c);
    assert_eq!(potion_look(&arrow, c).map(|l| l.0), Some(ARROW_LAYER));
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert_eq!(potion_look(&stick, c), None);
  }

  #[test]
  fn r547_a_custom_colour_tints_the_layer() {
    let c = content();
    let red = Rgb::from_hex(0xFF0000);
    let stack = ItemStack::of(ItemKind::Potion, 1, c).with_custom_potion(
      CustomPotion {
        color: Some(red),
        effects: Vec::new(),
      },
      c,
    );
    assert_eq!(potion_look(&stack, c), Some((LIQUID_LAYER, red)));
    assert_eq!(tint_of(red), [1.0, 0.0, 0.0]);
  }

  #[test]
  fn r547_water_and_awkward_bottles_take_the_base_colour() {
    let c = content();
    let stack = ItemStack::of(ItemKind::Potion, 1, c);
    assert_eq!(
      potion_look(&stack, c),
      Some((LIQUID_LAYER, PotionType::BASE_COLOR))
    );
  }

  #[test]
  fn r547_a_texel_is_multiplied_by_the_colour_and_keeps_its_alpha() {
    let white = 0xFF_FF_FF_FF;
    assert_eq!(tint_texel(white, Rgb::from_hex(0x336699)), 0xFF_33_66_99);
    let grey = 0x80_80_80_80;
    let tinted = tint_texel(grey, Rgb::from_hex(0xFF0000));
    assert_eq!(tinted >> 24, 0x80, "alpha kept");
    assert_eq!((tinted >> 16) & 0xFF, 0x80);
    assert_eq!(tinted & 0xFFFF, 0, "green and blue are zero");
  }
}
