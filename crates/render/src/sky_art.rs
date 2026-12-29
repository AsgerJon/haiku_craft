//! SkyArt: the pictures of the sky that a resource pack gives, in one
//! sheet that both ways of drawing the sky read (R570).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_mobs::EndMood;
use haiku_world::MoonPhase;

use crate::gpu_skins::fit_places;
use crate::pack_image::PackImage;
use crate::renderer::scale_channels;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_image;
use crate::texture_pack_source::layer_file;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of moon phases, 8 (Spec 1.8.2 [L321]).
pub(crate) const MOON_PHASES: usize = 8;

/// The pictures a sheet can hold: the sun, the moon in each phase, and
/// the End sky (structural).
const SLOTS: usize = MOON_PHASES + 2;

/// The picture of the sun in a pack (Spec 13.1.5 [L6028]; the path is
/// the one the packs of the stack use).
const SUN_FILE: &str =
  "assets/minecraft/textures/environment/celestial/sun.png";

/// The folder of the moon's pictures in a pack, one file for each phase
/// (Spec 13.1.5 [L6028]: "one picture per phase (8 pictures)").
const MOON_FOLDER: &str =
  "assets/minecraft/textures/environment/celestial/moon";

/// The file of the moon's picture in each phase, in the order of the
/// cycle from the full moon of day 0 (Spec 1.8.2 [L321]). The names are
/// the spec's names of the phases, as the packs of the stack spell them.
const MOON_FILES: [&str; MOON_PHASES] = [
  "full_moon",
  "waning_gibbous",
  "third_quarter",
  "waning_crescent",
  "new_moon",
  "waxing_crescent",
  "first_quarter",
  "waxing_gibbous",
];

/// The picture of the End sky in a pack (Spec 11.7 [L5337], 13.1.5
/// [L6030]).
const END_SKY_FILE: &str =
  "assets/minecraft/textures/environment/end_sky.png";

/// The least width of the sheet in texels (own tunable, R570).
const SHEET_WIDTH: u32 = 512;

/// The widest and tallest sheet in texels, 8192: the largest texture of
/// a GPU device with the default limits, which is what the game asks
/// for (structural, R570).
const SHEET_LIMIT: u32 = 8192;

/// The bytes of one texel of the sheet: red, green, blue, and alpha.
const TEXEL_BYTES: usize = 4;

/// The largest value of a colour channel, 255.
const BYTE_MAX: u32 = 255;

/// How many times the End sky picture lies along each side of a face of
/// the sky box, 4 (APPROX: Spec 1.8.3 [L325] calls the End sky a sky
/// box and 13.1.5 [L6030] a fixed sky texture, and neither says how
/// often the picture repeats; R570). At 4 a texel of the 256 texel
/// picture of the stack is about a pixel wide in a frame 720 pixels
/// high.
pub(crate) const END_SKY_TILES: f64 = 4.0;

/// The strength the End sky picture is shown at, 0.16 (APPROX: Spec
/// 1.2.3 [L106] and 13.1.5 [L6030] call the End sky black with a
/// near-black fog, and the picture of the stack is a bright violet
/// grain; at 0.16 its brightest texel is about 35 of 255, near the End
/// fog; R570).
///
/// The moods of the End have their own since R646, and that of every place
/// without the dragon is this one. It stays here for the tests, which hold
/// `EndMood::STILL` to it.
#[cfg(test)]
pub(crate) const END_SKY_STRENGTH: f32 = 0.16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where a picture lies in the sheet: the column and row of its top
/// left texel, then its width and height, all in texels.
pub(crate) type SkyPlace = [u32; 4];

/// The pictures of the sky that a resource pack gives: the sun, the
/// moon in each phase, and the End sky (R570).
///
/// The pictures lie in one sheet of RGBA bytes. The CPU sky reads the
/// sheet and the GPU sky uploads it as it is, so both draw from the
/// same texels. The colour of a texel is stored multiplied by its
/// alpha, since the sun and the moon are light over the sky. A picture
/// the pack lacks has no place, and the sky draws its built-in art for
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkyArt {
  /// The width of the sheet in texels.
  width: u32,
  /// The height of the sheet in texels.
  height: u32,
  /// The texels of the sheet, row by row, four bytes each.
  bytes: Vec<u8>,
  /// Where the sun lies, or None for the built-in disc.
  sun: Option<SkyPlace>,
  /// Where the moon of each phase lies, in the order of the cycle, or
  /// None for the built-in moon of that phase.
  moon: [Option<SkyPlace>; MOON_PHASES],
  /// Where the End sky lies, or None for the built-in star field.
  end_sky: Option<SkyPlace>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyArt {
  /// The sheet of the pictures given: the sun, the moon of each phase
  /// in the order of the cycle from the full moon, and the End sky.
  /// None stands for a picture the pack lacks.
  ///
  /// # Panics
  ///
  /// When the pictures do not fit a sheet of `SHEET_LIMIT` texels a
  /// side, which ten pictures that the loader reads always do.
  pub(crate) fn new(
    sun: Option<&PackImage>,
    moon: [Option<&PackImage>; MOON_PHASES],
    end_sky: Option<&PackImage>,
  ) -> SkyArt {
    let mut slots: [Option<&PackImage>; SLOTS] = [None; SLOTS];
    slots[0] = sun;
    slots[1..=MOON_PHASES].copy_from_slice(&moon);
    slots[SLOTS - 1] = end_sky;
    let sizes: Vec<(u32, u32)> = slots
      .iter()
      .flatten()
      .map(|picture| (picture.width(), picture.height()))
      .collect();
    let (origins, (width, height)) =
      fit_places(&sizes, SHEET_WIDTH, SHEET_LIMIT)
        .expect("the pictures of the sky fit one sheet");
    let stride = width as usize;
    let mut bytes = vec![0_u8; stride * height as usize * TEXEL_BYTES];
    let mut places: [Option<SkyPlace>; SLOTS] = [None; SLOTS];
    let mut origin = origins.iter();
    for (place, slot) in places.iter_mut().zip(&slots) {
      let Some(picture) = slot else {
        continue;
      };
      let &(x, y) = origin.next().expect("an origin for each picture");
      let (w, h) = (picture.width(), picture.height());
      for row in 0..h {
        for col in 0..w {
          let at =
            ((y + row) as usize * stride + (x + col) as usize) * TEXEL_BYTES;
          let texel = premultiplied(picture.texel(col, row));
          bytes[at..at + TEXEL_BYTES].copy_from_slice(&texel);
        }
      }
      *place = Some([x, y, w, h]);
    }
    let mut moon_places = [None; MOON_PHASES];
    moon_places.copy_from_slice(&places[1..=MOON_PHASES]);
    SkyArt {
      width,
      height,
      bytes,
      sun: places[0],
      moon: moon_places,
      end_sky: places[SLOTS - 1],
    }
  }

  /// The sky pictures of the stack `stack`, each from the first pack
  /// that has its file (R195). A file that no pack has leaves the
  /// built-in art of its part of the sky.
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, and the decode errors of a picture.
  pub(crate) fn load(
    stack: &ResourcePackStack,
  ) -> Result<SkyArt, TexturePackError> {
    let sun = picture(stack, SUN_FILE)?;
    let mut phases = Vec::with_capacity(MOON_PHASES);
    for name in MOON_FILES {
      phases.push(picture(stack, &format!("{MOON_FOLDER}/{name}.png"))?);
    }
    let end_sky = picture(stack, END_SKY_FILE)?;
    let mut moon = [None; MOON_PHASES];
    for (slot, phase) in moon.iter_mut().zip(&phases) {
      *slot = phase.as_ref();
    }
    Ok(SkyArt::new(sun.as_ref(), moon, end_sky.as_ref()))
  }

  /// The width and height of the sheet in texels.
  pub(crate) fn size(&self) -> (u32, u32) {
    (self.width, self.height)
  }

  /// The texels of the sheet, row by row: red, green, blue, and alpha
  /// of each, the colour multiplied by the alpha.
  pub(crate) fn bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// Where the picture of the sun lies, or None when the pack has none.
  pub(crate) fn sun(&self) -> Option<SkyPlace> {
    self.sun
  }

  /// Where the picture of the moon in `phase` lies, or None when the
  /// pack has none for that phase.
  pub(crate) fn moon(&self, phase: MoonPhase) -> Option<SkyPlace> {
    self.moon[phase_index(phase)]
  }

  /// Where the picture of the End sky lies, or None when the pack has
  /// none.
  pub(crate) fn end_sky(&self) -> Option<SkyPlace> {
    self.end_sky
  }

  /// The colour of the texel at column `col` and row `row` of the
  /// picture at `place`, multiplied by its alpha.
  ///
  /// # Panics
  ///
  /// When the texel is outside the picture, or `place` is not a place
  /// of this sheet.
  pub(crate) fn texel(&self, place: SkyPlace, col: u32, row: u32) -> Rgb {
    let [x, y, width, height] = place;
    assert!(
      col < width && row < height,
      "texel ({col}, {row}) is outside a {width} by {height} sky picture"
    );
    let at = ((y + row) as usize * self.width as usize
      + (x + col) as usize)
      * TEXEL_BYTES;
    Rgb {
      r: self.bytes[at],
      g: self.bytes[at + 1],
      b: self.bytes[at + 2],
    }
  }

  /// The texel of the picture at `place` under the point (`u`, `v`) of
  /// it, where `u` runs from -1 at the left edge to 1 at the right edge
  /// and `v` from -1 at the bottom edge to 1 at the top edge.
  pub(crate) fn picture_texel(
    &self,
    place: SkyPlace,
    u: f64,
    v: f64,
  ) -> Rgb {
    let [_, _, width, height] = place;
    let col = ((u + 1.0) * 0.5 * f64::from(width)).floor() as u32;
    let row = ((1.0 - v) * 0.5 * f64::from(height)).floor() as u32;
    self.texel(place, col.min(width - 1), row.min(height - 1))
  }

  /// The colour of the End sky along the unit direction `dir`, from the
  /// picture at `place` (Spec 1.8.3 [L325], 13.1.5 [L6030]).
  ///
  /// The picture lies on the six faces of a box around the eye,
  /// `END_SKY_TILES` times along each side of a face. The box does not move,
  /// so the sky is fixed. `mood` says how strong it is shown and what its
  /// red, green and blue are multiplied by; that of `EndMood::STILL` is the
  /// picture as it always was, texel for texel (R646).
  pub(crate) fn end_colour(
    &self,
    place: SkyPlace,
    dir: Vec3,
    mood: &EndMood,
  ) -> Rgb {
    let (ax, ay, az) = (dir.x.abs(), dir.y.abs(), dir.z.abs());
    let (s, t, major) = if ax >= ay && ax >= az {
      (dir.z, dir.y, ax)
    } else if ay >= az {
      (dir.x, dir.z, ay)
    } else {
      (dir.x, dir.y, az)
    };
    let [_, _, width, height] = place;
    let along = |across: f64, side: u32| -> u32 {
      let turns = (across / major + 1.0) * 0.5 * END_SKY_TILES;
      let part = turns - turns.floor();
      ((part * f64::from(side)).floor() as u32).min(side - 1)
    };
    let texel = self.texel(place, along(s, width), along(t, height));
    scale_channels(texel, mood.tint.map(|tint| mood.sky * tint))
  }
}

impl Default for SkyArt {
  /// The art of no pack: no picture, so the whole sky is built-in.
  fn default() -> SkyArt {
    SkyArt::new(None, [None; MOON_PHASES], None)
  }
}

/// The place of `phase` in the order of the cycle, from the full moon
/// of day 0 (Spec 1.8.2 [L321]).
fn phase_index(phase: MoonPhase) -> usize {
  match phase {
    MoonPhase::FullMoon => 0,
    MoonPhase::WaningGibbous => 1,
    MoonPhase::ThirdQuarter => 2,
    MoonPhase::WaningCrescent => 3,
    MoonPhase::NewMoon => 4,
    MoonPhase::WaxingCrescent => 5,
    MoonPhase::FirstQuarter => 6,
    MoonPhase::WaxingGibbous => 7,
  }
}

/// The picture `file` of the stack, from the root of a pack, or None
/// when no pack has it.
fn picture(
  stack: &ResourcePackStack,
  file: &str,
) -> Result<Option<PackImage>, TexturePackError> {
  match layer_file(stack, file)? {
    Some(bytes) => Ok(Some(decode_image(file, &bytes)?)),
    None => Ok(None),
  }
}

/// The sheet bytes of the texel `texel`, 0xAARRGGBB: red, green, and
/// blue multiplied by the alpha and rounded, then the alpha.
fn premultiplied(texel: u32) -> [u8; TEXEL_BYTES] {
  let [alpha, red, green, blue] = texel.to_be_bytes();
  let scale = |channel: u8| -> u8 {
    let product = u32::from(channel) * u32::from(alpha);
    ((product + BYTE_MAX / 2) / BYTE_MAX) as u8
  };
  [scale(red), scale(green), scale(blue), alpha]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use super::*;
  use crate::texture_pack_image::encode_png;

  /// A picture of `side` by `side` texels, every one `argb`.
  fn solid(side: u32, argb: u32) -> PackImage {
    PackImage::new(side, side, vec![argb; (side * side) as usize])
  }

  /// A pack folder named `name` in the temp directory, with a textures
  /// folder and an opaque 2 by 2 picture of the colour `rgb` at each
  /// path of `pictures`, from the root of the pack.
  fn pack_with(name: &str, pictures: &[(&str, [u8; 3])]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_sky_art_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    fs::create_dir_all(dir.join("assets/minecraft/textures"))
      .expect("make the textures folder");
    for (relative, rgb) in pictures {
      let file = dir.join(relative);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the picture folder");
      let data: Vec<u8> = (0..4)
        .flat_map(|_| [rgb[0], rgb[1], rgb[2], 0xFF])
        .collect();
      let png = encode_png(2, 2, png::ColorType::Rgba, &data);
      fs::write(&file, png).expect("write the picture");
    }
    dir
  }

  #[test]
  fn r570_the_art_of_no_pack_has_no_picture() {
    let art = SkyArt::default();
    assert!(art.sun().is_none());
    assert!(art.end_sky().is_none());
    for day in 0..8 {
      assert!(art.moon(MoonPhase::from_day(day)).is_none());
    }
    let (width, height) = art.size();
    assert!(width > 0 && height > 0, "the sheet is never empty");
    assert_eq!(art.bytes().len(), (width * height) as usize * 4);
    assert!(art.bytes().iter().all(|&byte| byte == 0));
  }

  #[test]
  fn r570_each_picture_reads_back_from_its_own_place() {
    // Ten pictures of ten colours and three sizes: no place may lie
    // over another, or a picture would read a neighbour's texels.
    let sun = solid(4, 0xFF10_2030);
    let moons: Vec<PackImage> = (0..8_u32)
      .map(|phase| solid(2 + phase % 2, 0xFF00_0040 + phase))
      .collect();
    let end = solid(8, 0xFF50_6070);
    let mut moon = [None; MOON_PHASES];
    for (slot, picture) in moon.iter_mut().zip(&moons) {
      *slot = Some(picture);
    }
    let art = SkyArt::new(Some(&sun), moon, Some(&end));
    let sun_place = art.sun().expect("the sun has a place");
    assert_eq!(sun_place[2..], [4, 4]);
    assert_eq!(art.texel(sun_place, 3, 3), Rgb::from_hex(0x10_2030));
    for day in 0..8_u64 {
      let place = art.moon(MoonPhase::from_day(day)).expect("a place");
      let side = 2 + day as u32 % 2;
      assert_eq!(place[2..], [side, side], "day {day}");
      let want = Rgb::from_hex(0x00_0040 + day as u32);
      assert_eq!(art.texel(place, 0, 0), want, "day {day}");
      assert_eq!(art.texel(place, side - 1, side - 1), want, "day {day}");
    }
    let end_place = art.end_sky().expect("the End sky has a place");
    assert_eq!(art.texel(end_place, 7, 0), Rgb::from_hex(0x50_6070));
  }

  #[test]
  fn r570_a_missing_phase_has_no_place_and_the_others_keep_theirs() {
    let full = solid(2, 0xFFAA_AAAA);
    let new = solid(2, 0xFF11_1111);
    let mut moon = [None; MOON_PHASES];
    moon[0] = Some(&full);
    moon[4] = Some(&new);
    let art = SkyArt::new(None, moon, None);
    assert!(art.sun().is_none());
    assert!(art.moon(MoonPhase::WaningGibbous).is_none());
    let full_place = art.moon(MoonPhase::FullMoon).expect("full");
    let new_place = art.moon(MoonPhase::NewMoon).expect("new");
    assert_eq!(art.texel(full_place, 1, 1), Rgb::from_hex(0xAA_AAAA));
    assert_eq!(art.texel(new_place, 0, 1), Rgb::from_hex(0x11_1111));
  }

  #[test]
  fn r570_a_texel_is_stored_multiplied_by_its_alpha() {
    // The sun and the moon are light over the sky, so a clear texel
    // gives nothing and a half clear one gives half its colour.
    assert_eq!(premultiplied(0xFF_C8_64_0A), [0xC8, 0x64, 0x0A, 0xFF]);
    assert_eq!(premultiplied(0x00_C8_64_0A), [0, 0, 0, 0]);
    assert_eq!(premultiplied(0x80_FF_64_00), [0x80, 0x32, 0, 0x80]);
    let picture = solid(2, 0x80_FF_64_00);
    let art = SkyArt::new(Some(&picture), [None; MOON_PHASES], None);
    let place = art.sun().expect("the sun has a place");
    assert_eq!(art.texel(place, 0, 0), Rgb::from_hex(0x80_3200));
  }

  #[test]
  fn r570_a_picture_is_read_from_its_top_left_to_its_bottom_right() {
    // Four texels: red at the top left, green at the top right, blue at
    // the bottom left, and white at the bottom right.
    let texels = vec![0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF, 0xFFFF_FFFF];
    let picture = PackImage::new(2, 2, texels);
    let art = SkyArt::new(Some(&picture), [None; MOON_PHASES], None);
    let place = art.sun().expect("the sun has a place");
    let at = |u: f64, v: f64| art.picture_texel(place, u, v);
    assert_eq!(at(-0.5, 0.5), Rgb::from_hex(0xFF_0000));
    assert_eq!(at(0.5, 0.5), Rgb::from_hex(0x00_FF00));
    assert_eq!(at(-0.5, -0.5), Rgb::from_hex(0x00_00FF));
    assert_eq!(at(0.5, -0.5), Rgb::from_hex(0xFF_FFFF));
    // The edges belong to the picture: the corners read corner texels.
    assert_eq!(at(-1.0, 1.0), Rgb::from_hex(0xFF_0000));
    assert_eq!(at(1.0, -1.0), Rgb::from_hex(0xFF_FFFF));
  }

  #[test]
  fn r570_the_end_sky_repeats_along_a_face_and_covers_every_side() {
    // A picture of two columns: bright on the left, dark on the right.
    let texels = vec![0xFFC8_C8C8, 0xFF32_3232, 0xFFC8_C8C8, 0xFF32_3232];
    let picture = PackImage::new(2, 2, texels);
    let art = SkyArt::new(None, [None; MOON_PHASES], Some(&picture));
    let place = art.end_sky().expect("the End sky has a place");
    let bright = Rgb::from_hex(0xC8_C8C8).scale(END_SKY_STRENGTH);
    let dark = Rgb::from_hex(0x32_3232).scale(END_SKY_STRENGTH);
    // Across the face that looks along +z, x runs from -1 to 1 over
    // four pictures, so each picture is half a unit wide and each of
    // its two columns a quarter.
    let at = |x: f64| {
      let dir = Vec3::new(x, 0.1, 1.0).normalized();
      art.end_colour(place, dir, &EndMood::STILL)
    };
    assert_eq!(at(-0.9), bright);
    assert_eq!(at(-0.6), dark);
    assert_eq!(at(-0.4), bright);
    assert_eq!(at(0.1), bright);
    assert_eq!(at(0.3), dark);
    // Every side of the box shows the picture, down as well as up.
    for dir in [
      Vec3::new(1.0, 0.2, 0.3),
      Vec3::new(-1.0, 0.2, 0.3),
      Vec3::new(0.2, 1.0, 0.3),
      Vec3::new(0.2, -1.0, 0.3),
      Vec3::new(0.2, 0.3, -1.0),
    ] {
      let still = EndMood::STILL;
      let colour = art.end_colour(place, dir.normalized(), &still);
      assert!(colour == bright || colour == dark, "{dir:?}");
    }
  }

  #[test]
  fn r570_the_end_sky_is_shown_dark() {
    // The End sky is black over a near-black fog (L106, L6030), so the
    // brightest texel a picture can hold stays a dark one.
    let picture = solid(2, 0xFFFF_FFFF);
    let art = SkyArt::new(None, [None; MOON_PHASES], Some(&picture));
    let place = art.end_sky().expect("the End sky has a place");
    let up = Vec3::new(0.0, 1.0, 0.0);
    let colour = art.end_colour(place, up, &EndMood::STILL);
    assert_eq!(colour, Rgb::from_hex(0x29_2929));
  }

  #[test]
  fn r570_a_pack_gives_the_pictures_it_has_and_no_others() {
    let dir = pack_with(
      "some",
      &[
        (SUN_FILE, [0xF0, 0xE0, 0x10]),
        (
          "assets/minecraft/textures/environment/celestial/moon/\
           new_moon.png",
          [0x10, 0x20, 0x30],
        ),
      ],
    );
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = SkyArt::load(&stack);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let art = loaded.expect("the pictures load");
    let sun = art.sun().expect("the sun has a place");
    assert_eq!(art.texel(sun, 1, 1), Rgb::from_hex(0xF0_E010));
    let new = art.moon(MoonPhase::NewMoon).expect("the new moon");
    assert_eq!(art.texel(new, 0, 0), Rgb::from_hex(0x10_2030));
    assert!(art.moon(MoonPhase::FullMoon).is_none());
    assert!(art.end_sky().is_none());
  }

  #[test]
  fn r570_each_sky_picture_comes_from_the_first_pack_that_has_it() {
    let first = pack_with("first", &[(SUN_FILE, [1, 2, 3])]);
    let second = pack_with(
      "second",
      &[(SUN_FILE, [9, 9, 9]), (END_SKY_FILE, [4, 5, 6])],
    );
    let stack = ResourcePackStack::new(vec![first.clone(), second.clone()])
      .expect("two packs");
    let loaded = SkyArt::load(&stack);
    fs::remove_dir_all(&first).expect("remove the first pack");
    fs::remove_dir_all(&second).expect("remove the second pack");
    let art = loaded.expect("the pictures load");
    let sun = art.sun().expect("the sun has a place");
    assert_eq!(art.texel(sun, 0, 0), Rgb::from_hex(0x01_0203));
    let end = art.end_sky().expect("the End sky has a place");
    assert_eq!(art.texel(end, 0, 0), Rgb::from_hex(0x04_0506));
  }

  #[test]
  fn r570_a_stack_without_sky_pictures_gives_the_art_of_no_pack() {
    let dir = pack_with("bare", &[]);
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = SkyArt::load(&stack);
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    assert_eq!(loaded.expect("nothing to load"), SkyArt::default());
  }

  #[test]
  fn r646_the_still_end_is_the_picture_as_it_always_was() {
    // A picture of the 256 values that a channel can have, and each of them
    // seen once: a row of a face is four pictures wide.
    let grey = |value: u32| 0xFF00_0000 | (value * 0x01_0101);
    let texels = (0..256).map(grey).collect();
    let picture = PackImage::new(256, 1, texels);
    let art = SkyArt::new(None, [None; MOON_PHASES], Some(&picture));
    let place = art.end_sky().expect("the End sky has a place");
    let seen = |value: u32, mood: &EndMood| {
      let turns = (f64::from(value) + 0.5) / 256.0;
      let x = turns * 2.0 / END_SKY_TILES - 1.0;
      art.end_colour(place, Vec3::new(x, 0.1, 1.0).normalized(), mood)
    };
    for value in 0..256_u32 {
      let texel = Rgb::from_hex(value * 0x01_0101);
      let was = texel.scale(END_SKY_STRENGTH);
      assert_eq!(seen(value, &EndMood::STILL), was, "the value {value}");
    }
    // The tint takes each channel by its own share, and no channel runs
    // over.
    let anger = seen(200, &EndMood::ANGER);
    assert_eq!(anger, Rgb { r: 77, g: 29, b: 45 });
    let glaring = EndMood {
      sky: 4.0,
      ..EndMood::STILL
    };
    assert_eq!(seen(200, &glaring), Rgb::from_hex(0xFF_FFFF));
  }
}
