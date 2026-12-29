//! IslandShot: a picture of the islands of the dream over saved land, for
//! the eye of the owner (docs/aether_design.md, 13 and 14; R619). Compiled
//! for tests only.
//!
//! The test `r619_an_island_over_saved_land_is_written_as_a_picture` is run
//! by hand. It changes nothing in the world, which may be open in the game:
//!
//! ```text
//! HAIKU_LAND_WORLD=/path/to/saves/World \
//! HAIKU_LAND_PLACE="overworld 120 64 -300" \
//! cargo test -p haiku_craft --release r619_an_island -- \
//!   --ignored --nocapture
//! ```
//!
//! The place is the folder of a dimension, `overworld` or `the_nether`, and
//! the cell of a bed or an anchor, or any other cell. The picture goes into
//! the folder for temporary files, and the test prints its name.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use haiku_content::{BlockKind, Content};
use haiku_core::{BlockPos, DimensionId, Rgb};
use haiku_render::{Framebuffer, PackImage};
use haiku_world::LandMap;

use crate::texture_setup::default_layers;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The variable that names the folder of the world.
const WORLD_VAR: &str = "HAIKU_LAND_WORLD";

/// The variable that names the place, such as `overworld 120 64 -300`.
const PLACE_VAR: &str = "HAIKU_LAND_PLACE";

/// Pixels along one side of a texel, as on a large card
/// (docs/aether_design.md, 11.1).
const SCALE: u32 = 4;

/// Texels of sky round each picture (APPROX, R619).
const MARGIN: u32 = 8;

/// The sky behind the pictures at the top and at the foot (APPROX, R619):
/// half way up to the zenith of the dream, and its horizon
/// (docs/aether_design.md, 4).
const SKY: (Rgb, Rgb) = (Rgb::from_hex(0xA09EC8), Rgb::from_hex(0xE4D6E4));

/// The light of a bed, of an anchor, and of any other place, which counts
/// as the spawn of the world (docs/aether_design.md, 10.3).
const LIGHTS: [u32; 3] = [0xFFE7A0, 0xE7A6FF, 0xC9F4FF];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The dimension and the cell that `text` names, or `None` when it is not
/// the folder of a dimension and three whole numbers.
fn place_of(text: &str) -> Option<(DimensionId, BlockPos)> {
  let mut words = text.split_whitespace();
  let folder = words.next()?;
  let dimension =
    DimensionId::ALL.into_iter().find(|d| d.folder() == folder)?;
  let mut number = || words.next()?.parse::<i32>().ok();
  let pos = BlockPos::new(number()?, number()?, number()?);
  words.next().is_none().then_some((dimension, pos))
}

/// The light of the point of `map`, by the block that stands there.
fn light_of(map: &LandMap, c: &Content) -> u32 {
  let [bed, anchor, spawn] = LIGHTS;
  match map.mark().map(|mark| c.blocks.kind_of(mark)) {
    Some(BlockKind::Bed(_)) => bed,
    Some(BlockKind::RespawnAnchor) => anchor,
    _ => spawn,
  }
}

/// The default resource packs of the nearest folder above the working one
/// that holds them, or none, which it prints: the built-in pictures have
/// other colours.
fn layers() -> Vec<PathBuf> {
  let start = std::env::current_dir().expect("there is a working folder");
  let wanted = default_layers();
  let found = start
    .ancestors()
    .find(|dir| wanted.iter().all(|layer| dir.join(layer).is_dir()));
  match found {
    Some(dir) => wanted.iter().map(|layer| dir.join(layer)).collect(),
    None => {
      println!("no resource packs were found: the built-in pictures");
      Vec::new()
    }
  }
}

/// The pictures beside each other over the sky, each texel as a square of
/// `SCALE` pixels and never smoothed.
fn over_the_sky(pictures: &[&PackImage]) -> Framebuffer {
  let across = pictures.iter().map(|p| p.width() + MARGIN).sum::<u32>();
  let down = pictures.iter().map(|p| p.height()).max();
  let width = MARGIN + across;
  let height = 2 * MARGIN + down.expect("there is a picture to show");
  let (above, below) = SKY;
  let sky = |y: u32| above.lerp(below, y as f32 / height as f32);
  let mut cells: Vec<Rgb> =
    (0..width * height).map(|i| sky(i / width)).collect();
  let mut left = MARGIN;
  for picture in pictures {
    for y in 0..picture.height() {
      for x in 0..picture.width() {
        let texel = picture.texel(x, y);
        let share = (texel >> 24) as f32 / 255.0;
        let colour = Rgb::from_hex(texel & 0x00FF_FFFF);
        let at = ((MARGIN + y) * width + left + x) as usize;
        cells[at] = cells[at].lerp(colour, share);
      }
    }
    left += picture.width() + MARGIN;
  }
  let wide = width * SCALE;
  let mut shot = Framebuffer::new(wide, height * SCALE);
  for (i, pixel) in shot.color.iter_mut().enumerate() {
    let (row, column) = (i as u32 / wide, i as u32 % wide);
    let at = row / SCALE * width + column / SCALE;
    *pixel = cells[at as usize].to_u32();
  }
  shot
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use haiku_game::read_land;
  use haiku_render::{write_png, RenderSettings, Renderer};

  use super::*;
  use crate::texture_setup::load_textures;

  #[test]
  fn r619_a_place_is_a_dimension_and_a_cell() {
    let place = place_of("overworld 120 64 -300");
    let cell = BlockPos::new(120, 64, -300);
    assert_eq!(place, Some((DimensionId::Overworld, cell)));
    let nether = place_of("  the_nether 1 2 3 ").map(|(d, _)| d);
    assert_eq!(nether, Some(DimensionId::Nether));
    for wrong in ["", "overworld", "nether 1 2 3", "overworld 1 2 x"] {
      assert_eq!(place_of(wrong), None, "{wrong}");
    }
    assert_eq!(place_of("overworld 1 2 3 4"), None);
  }

  #[test]
  fn r619_a_bank_of_cloud_stands_before_the_sky() {
    let c = Content::get();
    let mut renderer = Renderer::new(c, RenderSettings::default(), 4, 4);
    let cloud = renderer.island(None, LIGHTS[0]);
    let shot = over_the_sky(&[&cloud, &cloud]);
    assert_eq!((shot.width, shot.height), (282 * 4, 160 * 4));
    let pixel = |x: u32, y: u32| shot.color[(y * shot.width + x) as usize];
    // The corner is sky, and the middle of both islands is cloud.
    assert_eq!(pixel(0, 0), SKY.0.to_u32());
    let middle = cloud.texel(30, 72);
    assert_eq!(middle >> 24, 0xFF);
    for left in [8, 8 + 129 + 8] {
      let (x, y) = ((left + 30) * 4, (8 + 72) * 4);
      for (x, y) in [(x, y), (x + 3, y + 3)] {
        assert_eq!(pixel(x, y), middle & 0x00FF_FFFF);
      }
    }
  }

  /// Run by hand, as the head of this file tells.
  #[test]
  #[ignore = "needs a saved world, named by two variables"]
  fn r619_an_island_over_saved_land_is_written_as_a_picture() {
    let world = std::env::var_os(WORLD_VAR)
      .map(PathBuf::from)
      .expect("HAIKU_LAND_WORLD names the folder of a world");
    let place = std::env::var(PLACE_VAR)
      .expect("HAIKU_LAND_PLACE names a place, as overworld 120 64 -300");
    let (dimension, at) =
      place_of(&place).expect("a place reads like overworld 120 64 -300");
    let c = Content::get();
    let begun = Instant::now();
    let map = read_land(&world, dimension, at, c);
    println!("read the land in {:?}", begun.elapsed());
    let mark = map.mark().unwrap_or_else(|| {
      panic!("{} holds no chunk at {place}", world.display())
    });
    println!(
      "{} in {:?}, {} blocks under the land",
      c.blocks.describe(mark),
      map.biome(),
      map.depth_of_point()
    );
    let sheet = load_textures(c, &layers()).expect("the packs load").sheet;
    let settings = RenderSettings::default();
    let mut renderer = Renderer::with_atlas(c, settings, 4, 4, sheet);
    let light = light_of(&map, c);
    // The first picture looks at the blocks, the others know their colours.
    for time in ["the first time", "again"] {
      let begun = Instant::now();
      renderer.island(Some(&map), light);
      println!("painted {time} in {:?}", begun.elapsed());
    }
    let island = renderer.island(Some(&map), light);
    let flat = renderer.flat_land(&map, light);
    let file = std::env::temp_dir().join(format!(
      "haiku_island_{}_{}_{}.png",
      dimension.folder(),
      at.x,
      at.z
    ));
    write_png(&over_the_sky(&[&island, &flat]), &file)
      .expect("the picture is written");
    println!("wrote {}", file.display());
  }
}
