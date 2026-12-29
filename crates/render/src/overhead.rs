//! Overhead: what the clouds over a place of the world are about to do
//! (R710): `shaders/overhead.wgsl` on the processor, with the same names.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_world::{CLOUD_WIND_WAY, LEAN};

use crate::cloud_map::{CloudMap, CELL_BLOCKS, MAP_CELLS};
use crate::cloud_sky::{CloudSky, CLOUD_BASE};
use crate::shower::Shower;
use crate::sky_mood::SkyMood;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clouds of one frame as the land under them asks for them (R710).
///
/// Places are given from the eye, in blocks. While nothing has gathered
/// there is no answer, and nothing of the map is read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Overhead<'a> {
  /// The map of the clouds, or None where there are none: in the Nether, in
  /// the End, and while the map of a world is still being made.
  map: Option<&'a CloudMap>,
  /// The place of the eye on the map, east and south, in blocks.
  at: (f64, f64),
  /// The height of the eye over the underside of the clouds, in blocks.
  height: f64,
  /// What the hour and the weather make of the frame.
  mood: &'a SkyMood,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> Overhead<'a> {
  /// The clouds `clouds`, a map and where the wind has moved it, over an eye
  /// at `eye` in the mood `mood`. With None there are no clouds.
  pub(crate) fn new(
    clouds: Option<(&'a CloudMap, &CloudSky)>,
    eye: Vec3,
    mood: &'a SkyMood,
  ) -> Overhead<'a> {
    let (east, south) = clouds.map_or((0.0, 0.0), |(_, sky)| sky.drift());
    Overhead {
      map: clouds.map(|(map, _)| map),
      at: (eye.x - east, eye.z - south),
      height: eye.y - CLOUD_BASE,
      mood,
    }
  }

  /// What the hour and the weather make of the frame.
  pub(crate) fn mood(&self) -> &'a SkyMood {
    self.mood
  }

  /// The place of the eye on the map, east and south in cells, and its
  /// height over the underside of the clouds in blocks: the first three
  /// lanes of `map_eye` in `struct Frame`. All 0 without a map.
  ///
  /// The place is one of the map itself, which repeats, so that it keeps its
  /// accuracy in single precision far from the middle of the world.
  pub(crate) fn map_eye(&self) -> [f64; 3] {
    if self.map.is_none() {
      return [0.0; 3];
    }
    let cells =
      |blocks: f64| (blocks / CELL_BLOCKS).rem_euclid(MAP_CELLS as f64);
    [cells(self.at.0), cells(self.at.1), self.height]
  }

  /// How deep in a shower the clouds straight over `place` lie, or None
  /// while nothing has gathered (`ready_over` in the shader, then
  /// `depth_of`).
  pub(crate) fn depth_over(&self, place: Vec3) -> Option<f64> {
    let (map, shower) = self.gathered()?;
    let cell =
      |at: f64, offset: f64| ((at + offset) / CELL_BLOCKS).floor() as i64;
    let (_, ready) =
      map.bytes(cell(self.at.0, place.x), cell(self.at.1, place.z));
    Some(shower.depth(ready))
  }

  /// How far the clouds straight over `place` have swollen, from 0 to 1, or
  /// None while nothing has gathered.
  pub(crate) fn swell_over(&self, place: Vec3) -> Option<f64> {
    let (_, shower) = self.gathered()?;
    self.depth_over(place).map(|depth| shower.swell(depth))
  }

  /// How deep in a shower the clouds lie out of which the rain at `place`
  /// has fallen, or None while nothing has gathered (`ready_of_rain`, then
  /// `depth_of`). The wind has carried it along on its way down, as in the
  /// rules (`World::rain_depth`).
  pub(crate) fn depth_of_rain(&self, place: Vec3) -> Option<f64> {
    let drift = LEAN * (self.height + place.y).min(0.0);
    let (east, south) = CLOUD_WIND_WAY;
    self.depth_over(place + Vec3::new(east * drift, 0.0, south * drift))
  }

  /// The map and the showers, once the clouds have begun to gather.
  fn gathered(&self) -> Option<(&'a CloudMap, &'a Shower)> {
    self.map.zip(self.mood.shower.as_ref())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::sky_hour::SkyHour;
  use haiku_core::Rng;
  use haiku_world::{Clock, SkyLevels, World};

  /// The mood of the reference at noon, in rain over `cover` of the land.
  fn rain(cover: f32) -> SkyMood {
    let mut clock = Clock::new();
    clock.set(6_000);
    let levels = SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover,
      ..SkyLevels::CLEAR
    };
    SkyMood::of(levels, &SkyHour::reference(&clock))
  }

  #[test]
  fn r710_the_picture_rains_where_the_rules_say() {
    let content = haiku_content::Content::get();
    let mut world = World::new(77, Rng::new(1), content);
    world.game_time = 123_456;
    let map = CloudMap::of(world.seed);
    let ticks = world.game_time as f64;
    let sky = CloudSky::under(ticks, 0.0, &world.clock, 0.0);
    let eye = Vec3::new(-310.25, 71.62, 95.5);
    let mood = rain(world.weather.shown(1.0).cover);
    let over = Overhead::new(Some((&map, &sky)), eye, &mood);
    for step in 0..400 {
      let way = f64::from(step);
      let y = 60.0 + way % 160.0;
      let place = eye + Vec3::new(way * 3.7 - 700.0, 0.0, 500.0 - way * 2.3);
      let place = Vec3::new(place.x, y, place.z);
      let want = world.rain_depth(place.x, place.y, place.z);
      let got = over.depth_of_rain(place - eye).expect("it rains");
      assert!((got - want).abs() < 1e-6, "{got} and {want} at {place:?}");
    }
  }

  #[test]
  fn r710_nothing_is_asked_of_the_clouds_while_none_has_gathered() {
    let map = CloudMap::title();
    let sky = CloudSky::dream(0.0, false);
    let clouds = Some((map, &sky));
    let clear = Overhead::new(clouds, Vec3::ZERO, &SkyMood::PLAIN);
    assert_eq!(clear.swell_over(Vec3::ZERO), None);
    assert_eq!(clear.depth_of_rain(Vec3::ZERO), None);
    let wet = rain(1.15);
    let none = Overhead::new(None, Vec3::ZERO, &wet);
    assert_eq!(none.swell_over(Vec3::ZERO), None);
    assert_eq!(none.map_eye(), [0.0; 3]);
    let all = Overhead::new(clouds, Vec3::ZERO, &wet);
    assert_eq!(all.swell_over(Vec3::ZERO), Some(1.0));
  }

  #[test]
  fn r710_the_eye_of_the_land_is_the_eye_of_the_clouds() {
    let map = CloudMap::title();
    let sky = CloudSky::dream(200.0, false);
    // 9.6 blocks east and 2.8 south the wind has gone, and the world begins
    // again after 4,096 blocks.
    let eye = Vec3::new(17.6 - 4_096.0, 100.0, 42.8 + 8_192.0);
    let over = Overhead::new(Some((map, &sky)), eye, &SkyMood::PLAIN);
    let [east, south, height] = over.map_eye();
    assert!((east - 2.0).abs() < 1e-9 && (south - 10.0).abs() < 1e-9);
    assert_eq!(height, -92.0);
  }
}
