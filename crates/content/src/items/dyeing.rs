//! Dyeing: which items take a dye colour, and how colours mix (elytra
//! spec, "Leather armor dyeing (vanilla)" and "Addition: dyeable elytra";
//! R565).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{ArmorMaterial, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether an item of `kind` stores a dye colour (elytra spec, "Which
/// items"): the four leather armour pieces, and the Elytra, which the
/// spec adds. Leather horse armour and wolf armour, the other two items
/// of the spec, are not in the catalog. Each dyeable item has one dye
/// recipe in catalog/recipes/dye_recipes.rs.
pub fn is_dyeable(kind: ItemKind) -> bool {
  matches!(
    kind,
    ItemKind::Armor(_, ArmorMaterial::Leather) | ItemKind::Elytra
  )
}

/// The colour that `colors` mix to (elytra spec, "Colour mixing"). The
/// caller lists the stored colour of the item first, when it has one,
/// then the colour of each dye.
///
/// For n colours the channels are averaged with a floor each, giving
/// (r, g, b). M is the sum of each colour's largest channel divided by n,
/// and m is the largest of r, g and b. The result is the floor of r M / m,
/// of g M / m and of b M / m.
///
/// APPROX: the spec writes the formula in real numbers. Each channel is
/// evaluated here as one whole division, the floor of r S / (n m) with S
/// the sum of the largest channels, which is the exact value of the
/// formula, so no rounding of a float takes part. APPROX: colours so
/// dark that every average floors to 0, such as all black ones, leave m
/// at 0, where the formula divides by nothing; the result is black.
///
/// # Panics
///
/// When `colors` is empty, since the recipe always gives one dye.
pub fn mix_dye_colors(colors: &[Rgb]) -> Rgb {
  assert!(!colors.is_empty(), "a dye mix needs at least one colour");
  let n = u32::try_from(colors.len()).expect("a grid holds few colours");
  let mut red: u32 = 0;
  let mut green: u32 = 0;
  let mut blue: u32 = 0;
  let mut brightest: u32 = 0;
  for color in colors {
    red += u32::from(color.r);
    green += u32::from(color.g);
    blue += u32::from(color.b);
    brightest += u32::from(color.r.max(color.g).max(color.b));
  }
  let (red, green, blue) = (red / n, green / n, blue / n);
  let most = red.max(green).max(blue);
  if most == 0 {
    return Rgb { r: 0, g: 0, b: 0 };
  }
  let scaled = |channel: u32| -> u8 {
    let value = channel * brightest / (n * most);
    u8::try_from(value).expect("a mixed channel is at most 255")
  };
  Rgb {
    r: scaled(red),
    g: scaled(green),
    b: scaled(blue),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ArmorPiece, DyeColor, HeadKind};

  /// The mix of the diffuse colours of `dyes`, with no stored colour.
  fn mix_of(dyes: &[DyeColor]) -> Rgb {
    let colors: Vec<Rgb> = dyes.iter().map(|d| d.diffuse()).collect();
    mix_dye_colors(&colors)
  }

  #[test]
  fn r565_the_leather_pieces_and_the_elytra_are_dyeable() {
    for piece in ArmorPiece::ALL {
      let leather = ItemKind::Armor(piece, ArmorMaterial::Leather);
      assert!(is_dyeable(leather), "{leather:?}");
      let iron = ItemKind::Armor(piece, ArmorMaterial::Iron);
      assert!(!is_dyeable(iron), "{iron:?}");
    }
    assert!(is_dyeable(ItemKind::Elytra), "the addition");
    assert!(!is_dyeable(ItemKind::Leather));
    assert!(!is_dyeable(ItemKind::Head(HeadKind::Creeper)));
    assert!(!is_dyeable(ItemKind::Dye(DyeColor::Red)));
  }

  #[test]
  fn r565_one_dye_gives_its_own_colour() {
    // n = 1: the averages are the dye, and M equals m, so nothing moves.
    for dye in DyeColor::ALL {
      assert_eq!(mix_of(&[dye]), dye.diffuse(), "{dye:?}");
    }
    assert_eq!(mix_of(&[DyeColor::Red]), Rgb::from_hex(0xB02E26));
  }

  #[test]
  fn r565_red_and_yellow_mix_to_d78331() {
    // Red (176, 46, 38) and Yellow (254, 216, 61). Averages: 430 / 2 =
    // 215, 262 / 2 = 131, 99 / 2 = 49 (floor of 49.5). M = (176 + 254) /
    // 2 = 215 and m = 215, so the averages stand: (215, 131, 49).
    let mixed = mix_of(&[DyeColor::Red, DyeColor::Yellow]);
    assert_eq!(mixed, Rgb::from_hex(0xD78331));
    let turned = mix_of(&[DyeColor::Yellow, DyeColor::Red]);
    assert_eq!(turned, mixed, "the order of the dyes does not matter");
  }

  #[test]
  fn r565_red_and_blue_mix_to_ad5398_by_the_rescale() {
    // Red (176, 46, 38) and Blue (60, 68, 170). Averages: 236 / 2 = 118,
    // 114 / 2 = 57, 208 / 2 = 104. M = (176 + 170) / 2 = 173, m = 118.
    // R = 118 * 173 / 118 = 173. G = 57 * 173 / 118 = 83.56, floor 83.
    // B = 104 * 173 / 118 = 152.47, floor 152.
    let mixed = mix_of(&[DyeColor::Red, DyeColor::Blue]);
    assert_eq!(
      mixed,
      Rgb {
        r: 173,
        g: 83,
        b: 152
      }
    );
    assert_eq!(mixed, Rgb::from_hex(0xAD5398));
  }

  #[test]
  fn r565_a_half_in_m_is_kept_until_the_last_floor() {
    // Red (176, 46, 38) and Orange (249, 128, 29). Averages: 425 / 2 =
    // 212, 174 / 2 = 87, 67 / 2 = 33. M = (176 + 249) / 2 = 212.5, which
    // is not floored, and m = 212. R = 212 * 212.5 / 212 = 212.5, floor
    // 212. G = 87 * 212.5 / 212 = 87.2, floor 87. B = 33 * 212.5 / 212 =
    // 33.07, floor 33.
    let mixed = mix_of(&[DyeColor::Red, DyeColor::Orange]);
    assert_eq!(mixed, Rgb::from_hex(0xD45721));
  }

  #[test]
  fn r565_three_dyes_mix_to_7d8968() {
    // White (249, 255, 254), Black (29, 29, 33), Green (94, 124, 22).
    // Averages: 372 / 3 = 124, 408 / 3 = 136, 309 / 3 = 103. M = (255 +
    // 33 + 124) / 3 = 412 / 3, m = 136. R = 124 * 412 / 408 = 125.2,
    // floor 125. G = 136 * 412 / 408 = 137.3, floor 137. B = 103 * 412 /
    // 408 = 104.009, floor 104.
    let mixed =
      mix_of(&[DyeColor::White, DyeColor::Black, DyeColor::Green]);
    assert_eq!(mixed, Rgb::from_hex(0x7D8968));
  }

  #[test]
  fn r565_a_dye_onto_a_stored_colour_counts_the_stored_one() {
    // Stored AD5398 (173, 83, 152), the mix of red and blue, then White
    // (249, 255, 254). Averages: 422 / 2 = 211, 338 / 2 = 169, 406 / 2 =
    // 203. M = (173 + 255) / 2 = 214, m = 211. R = 211 * 214 / 211 = 214.
    // G = 169 * 214 / 211 = 171.4, floor 171. B = 203 * 214 / 211 =
    // 205.88, floor 205.
    let stored = Rgb::from_hex(0xAD5398);
    let mixed = mix_dye_colors(&[stored, DyeColor::White.diffuse()]);
    assert_eq!(mixed, Rgb::from_hex(0xD6ABCD));
    // The stored colour is one colour of the mix, not a start to return
    // to: white alone would give white.
    assert_ne!(mixed, DyeColor::White.diffuse());
  }

  #[test]
  fn r565_colours_whose_averages_floor_to_zero_mix_to_black() {
    let black = Rgb { r: 0, g: 0, b: 0 };
    assert_eq!(mix_dye_colors(&[black, black]), black);
    // (0, 0, 1) and black: every average floors to 0, so m is 0.
    let nearly = Rgb { r: 0, g: 0, b: 1 };
    assert_eq!(mix_dye_colors(&[nearly, black]), black);
  }

  #[test]
  #[should_panic(expected = "at least one colour")]
  fn r565_a_mix_of_nothing_is_refused() {
    mix_dye_colors(&[]);
  }
}
