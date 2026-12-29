//! GlintArt: the pictures of the shimmer over enchanted items and over worn
//! armour, as the light that they add to what lies under them (L6169,
//! L6220; R590).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_image;
use crate::texture_pack_source::{first_layer, layer_file};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The texels on each side of the shimmer: the size of Faithful's picture,
/// which the picture of any other size is sampled to (own tunable, R590).
pub(crate) const GLINT_SIDE: u32 = 256;

/// The strength of the shimmer, the default of the option "glint strength"
/// (L5978), which this game does not offer.
const GLINT_STRENGTH: f32 = 0.75;

/// The files that may hold the picture for items, in the order they are
/// taken from one pack: the name that chill-pack has, and that of Faithful
/// (R590).
const GLINT_FILES: [&str; 2] = [
  "assets/minecraft/textures/misc/enchanted_glint_item.png",
  "assets/minecraft/textures/misc/enchanted_item_glint.png",
];

/// The file that holds the picture for worn armour and wings (R590). Where
/// no pack has it, they take the picture for items.
const ARMOUR_FILE: &str =
  "assets/minecraft/textures/misc/enchanted_glint_armor.png";

/// The colour of the brightest texels of the built-in stripes (own art,
/// APPROX, R590): red, green, blue.
const STRIPE_RGB: [f32; 3] = [172.0, 100.0, 255.0];

/// The share of `STRIPE_RGB` between the built-in stripes (own art, APPROX,
/// R590).
const STRIPE_REST: f32 = 0.4;

/// The largest value of a colour channel.
const BYTE_MAX: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The picture of the shimmer that lies over enchanted items, and the one
/// for worn armour (R590).
///
/// A texel holds the light that the shimmer adds to an opaque texel under
/// it: the square of the picture's colour (L6169, L6220) times the glint
/// strength. The processor's way and the composite pass of the GPU read the
/// same table. The picture repeats along both of its sides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlintArt {
  /// The light of each texel, row by row, as 0x00RRGGBB: `GLINT_SIDE` rows
  /// of `GLINT_SIDE` texels.
  light: Vec<u32>,
  /// The light over worn armour and wings in the same layout, or None when
  /// they shimmer as items do.
  armour: Option<Vec<u32>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GlintArt {
  /// The shimmer of the picture `image`, which is sampled to `GLINT_SIDE`
  /// texels a side, over items and over armour. A texel that is not opaque
  /// gives its share.
  pub(crate) fn of(image: &PackImage) -> GlintArt {
    GlintArt {
      light: table_of(image),
      armour: None,
    }
  }

  /// The same shimmer over items, with that of the picture `image` over
  /// worn armour and wings.
  pub(crate) fn with_armour(self, image: &PackImage) -> GlintArt {
    GlintArt {
      armour: Some(table_of(image)),
      ..self
    }
  }

  /// The shimmer of the resource pack stack `stack`: over items the picture
  /// of the first pack that has it under either of its names
  /// (`GLINT_FILES`), or the built-in stripes when no pack has it, and over
  /// worn armour that of the first pack that has `ARMOUR_FILE`, or the one
  /// for items.
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of the pictures.
  pub(crate) fn load(
    stack: &ResourcePackStack,
  ) -> Result<GlintArt, TexturePackError> {
    let items = GlintArt::load_items(stack)?;
    match layer_file(stack, ARMOUR_FILE)? {
      Some(bytes) => {
        Ok(items.with_armour(&decode_image(ARMOUR_FILE, &bytes)?))
      }
      None => Ok(items),
    }
  }

  /// The shimmer over items that `load` gives.
  ///
  /// # Errors
  ///
  /// As for `load`.
  fn load_items(
    stack: &ResourcePackStack,
  ) -> Result<GlintArt, TexturePackError> {
    let first = GLINT_FILES
      .into_iter()
      .filter_map(|file| first_layer(stack, file).map(|at| (at, file)))
      .min_by_key(|&(at, _)| at);
    let Some((_, file)) = first else {
      return Ok(GlintArt::default());
    };
    match layer_file(stack, file)? {
      Some(bytes) => Ok(GlintArt::of(&decode_image(file, &bytes)?)),
      None => Ok(GlintArt::default()),
    }
  }

  /// The light of the texel at column `x` and row `y` over an item, as
  /// 0x00RRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is `GLINT_SIDE` or more.
  pub(crate) fn light(&self, x: u32, y: u32) -> u32 {
    texel_of(&self.light, x, y)
  }

  /// The light of the texel at column `x` and row `y` over worn armour and
  /// wings, as 0x00RRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is `GLINT_SIDE` or more.
  pub(crate) fn armour_light(&self, x: u32, y: u32) -> u32 {
    texel_of(self.armour_table(), x, y)
  }

  /// The texels over items as bytes for the GPU, row by row: red, green,
  /// blue, and an alpha of 255.
  pub(crate) fn bytes(&self) -> Vec<u8> {
    bytes_of(&self.light)
  }

  /// The texels over worn armour and wings as `bytes` gives those over
  /// items.
  pub(crate) fn armour_bytes(&self) -> Vec<u8> {
    bytes_of(self.armour_table())
  }

  /// The light over worn armour and wings: its own, or that over items.
  fn armour_table(&self) -> &[u32] {
    self.armour.as_deref().unwrap_or(&self.light)
  }
}

impl Default for GlintArt {
  /// The built-in stripes, for a stack in which no pack has the picture:
  /// broad ones that rise to the right, and narrow steep ones across them.
  /// They go on over every edge of the picture (own art, APPROX, R590).
  fn default() -> GlintArt {
    let mut texels =
      Vec::with_capacity((GLINT_SIDE * GLINT_SIDE) as usize);
    for y in 0..GLINT_SIDE {
      for x in 0..GLINT_SIDE {
        let broad = stripe((x + y) % 128, 30.0);
        let steep = stripe((GLINT_SIDE + 2 * x - y) % 128, 8.0);
        let lit = STRIPE_REST + (1.0 - STRIPE_REST) * broad.max(steep);
        let [r, g, b] = STRIPE_RGB.map(|c| (c * lit).round() as u32);
        texels.push(0xFF00_0000 | (r << 16) | (g << 8) | b);
      }
    }
    GlintArt::of(&PackImage::new(GLINT_SIDE, GLINT_SIDE, texels))
  }
}

/// The light of the picture `image`, sampled to `GLINT_SIDE` texels a side,
/// row by row.
fn table_of(image: &PackImage) -> Vec<u32> {
  let (wide, high) = (image.width(), image.height());
  // The middle of each span, so a picture of the size itself is taken
  // texel for texel. A side has at most 2048 texels (`decode_image`).
  let source = |at: u32, side: u32| (2 * at + 1) * side / (2 * GLINT_SIDE);
  let mut light = Vec::with_capacity((GLINT_SIDE * GLINT_SIDE) as usize);
  for y in 0..GLINT_SIDE {
    for x in 0..GLINT_SIDE {
      light.push(light_of(image.texel(source(x, wide), source(y, high))));
    }
  }
  light
}

/// The texel of `table` at column `x` and row `y`.
///
/// # Panics
///
/// When `x` or `y` is `GLINT_SIDE` or more.
fn texel_of(table: &[u32], x: u32, y: u32) -> u32 {
  assert!(
    x < GLINT_SIDE && y < GLINT_SIDE,
    "({x}, {y}) is outside the shimmer"
  );
  table[(y * GLINT_SIDE + x) as usize]
}

/// The texels of `table` as red, green, blue, and an alpha of 255.
fn bytes_of(table: &[u32]) -> Vec<u8> {
  table
    .iter()
    .flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8, u8::MAX])
    .collect()
}

/// How bright a stripe is at the place `at` of its 128 texels, from 1 in its
/// middle to 0 at `reach` texels from it.
fn stripe(at: u32, reach: f32) -> f32 {
  let away = (at as f32 - 64.0).abs();
  (1.0 - away / reach).max(0.0)
}

/// The light that a texel of the picture (0xAARRGGBB) adds at the most.
fn light_of(texel: u32) -> u32 {
  let part = |shift: u32| ((texel >> shift) & 0xFF) as f32 / BYTE_MAX;
  let scale = GLINT_STRENGTH * part(24) * BYTE_MAX;
  let channel = |shift: u32| (part(shift).powi(2) * scale).round() as u32;
  (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use super::*;
  use crate::texture_pack_image::encode_png;

  /// A pack folder `name` with one picture of 2 by 2 texels of the grey
  /// `value` at each path of `files`.
  fn pack(name: &str, files: &[(&str, u8)]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_glint_{name}_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    fs::create_dir_all(dir.join("assets/minecraft/textures/misc"))
      .expect("make the pack folder");
    for (file, value) in files {
      let png = encode_png(2, 2, png::ColorType::Rgb, &[*value; 12]);
      fs::write(dir.join(file), png).expect("write the picture");
    }
    dir
  }

  /// The light of the first texel of the stack of the folders `packs`.
  fn first_light(packs: &[&Path]) -> u32 {
    let layers = packs.iter().map(|dir| dir.to_path_buf()).collect();
    let stack = ResourcePackStack::new(layers).expect("the packs");
    GlintArt::load(&stack).expect("the picture loads").light(0, 0)
  }

  #[test]
  fn r590_the_light_is_the_square_of_the_colour_times_the_strength() {
    // White gives 0.75 of 255, half as bright a colour a quarter of that,
    // and a clear texel none.
    assert_eq!(light_of(0xFF_FF_00_80), 0x00_BF_00_30);
    assert_eq!(light_of(0x00_FF_FF_FF), 0);
    assert_eq!(light_of(0x80_FF_FF_FF), 0x00_60_60_60);
  }

  #[test]
  fn r590_a_picture_of_another_size_is_sampled_to_the_table() {
    let (black, white) = (0xFF00_0000, 0xFFFF_FFFF);
    let image = PackImage::new(2, 1, vec![black, white]);
    let art = GlintArt::of(&image);
    for y in [0, 255] {
      assert_eq!((art.light(0, y), art.light(127, y)), (0, 0));
      let lit = (art.light(128, y), art.light(255, y));
      assert_eq!(lit, (0x00BF_BFBF, 0x00BF_BFBF));
    }
    let bytes = art.bytes();
    assert_eq!(bytes.len(), 256 * 256 * 4);
    assert_eq!(bytes[..4], [0, 0, 0, 255]);
    assert_eq!(bytes[128 * 4..129 * 4], [0xBF, 0xBF, 0xBF, 255]);
  }

  #[test]
  fn r590_the_first_pack_with_either_name_gives_the_picture() {
    let [item, faithful] = GLINT_FILES;
    let top = pack("top", &[(faithful, 0xFF)]);
    let under = pack("under", &[(item, 0x80), (faithful, 0x40)]);
    let bare = pack("bare", &[]);
    let lights = [
      first_light(&[&top, &under]),
      first_light(&[&bare, &under, &top]),
      first_light(&[&bare]),
    ];
    for dir in [top, under, bare] {
      fs::remove_dir_all(&dir).expect("remove the pack folder");
    }
    assert_eq!(lights[0], 0x00BF_BFBF, "the name that Faithful has");
    assert_eq!(lights[1], 0x0030_3030, "the other name comes first");
    assert_eq!(lights[2], GlintArt::default().light(0, 0), "own stripes");
  }

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r590_the_default_packs_give_the_shimmer_of_faithful() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures");
    let layers =
      vec![root.join("Faithful 32x - 26.3"), root.join("chill-pack")];
    let stack = ResourcePackStack::new(layers).expect("the default packs");
    let art = GlintArt::load(&stack).expect("the picture loads");
    assert_ne!(art, GlintArt::default());
    // The blue of Faithful's picture goes from 50 to 254, that of
    // chill-pack from 176 to 238.
    let range = |table: &[u32]| {
      let blues = || table.iter().map(|light| light & 0xFF);
      (blues().min(), blues().max())
    };
    assert_eq!(range(&art.light), (Some(7), Some(190)));
    // The picture for armour is in chill-pack alone, whose blue goes from
    // 80 to 192 there.
    let armour = art.armour.as_deref().expect("chill-pack has it");
    assert_eq!(range(armour), (Some(19), Some(108)));
  }

  #[test]
  fn r590_armour_has_a_picture_of_its_own_where_a_pack_has_one() {
    // The pictures come from two packs, each from the first that has it.
    let top = pack("armour_top", &[(GLINT_FILES[1], 0xFF)]);
    let under =
      pack("armour_under", &[(GLINT_FILES[0], 0x40), (ARMOUR_FILE, 0x80)]);
    let load = |layers: Vec<PathBuf>| {
      let stack = ResourcePackStack::new(layers).expect("the packs");
      GlintArt::load(&stack).expect("the pictures load")
    };
    let both = load(vec![top.clone(), under.clone()]);
    let bare = load(vec![top.clone()]);
    for dir in [top, under] {
      fs::remove_dir_all(&dir).expect("remove the pack folder");
    }
    assert_eq!(both.light(3, 5), 0x00BF_BFBF);
    assert_eq!(both.armour_light(3, 5), 0x0030_3030);
    assert_eq!(both.armour_bytes()[..4], [0x30, 0x30, 0x30, 255]);
    assert_eq!(bare.armour_light(3, 5), bare.light(3, 5), "as items");
    assert_eq!(bare.armour_bytes(), bare.bytes());
  }

  #[test]
  fn r590_the_built_in_stripes_are_bright_dark_and_go_on_at_the_edges() {
    let art = GlintArt::default();
    let blue = |x: u32, y: u32| art.light(x, y) & 0xFF;
    // The middle of a broad stripe is as bright as the strength allows, and
    // no place is without light.
    assert_eq!(blue(64, 0), 191);
    let least = (0..256).map(|x| blue(x, 0)).min().expect("a row");
    assert_eq!(least, 31);
    // From one texel to the next, over the edges too, the light changes by
    // little: the steepest is the narrow stripe, two texels at a time.
    for at in 0..256 {
      for (x, y) in [(at, 255), (255, at)] {
        let beside = blue((x + 1) % 256, y).abs_diff(blue(x, y));
        let below = blue(x, (y + 1) % 256).abs_diff(blue(x, y));
        assert!(beside <= 60 && below <= 60, "({x}, {y})");
      }
    }
  }
}
