//! GpuCloudUniform: the clouds of one frame as the cloud shader reads them
//! (R587).
//!
//! Every row is one vec4 of f32, so the WGSL struct CloudFrame in
//! shaders/cloud_base.wgsl has no gap. The rows must stay in the order
//! `rows` lists them, which is the order of that struct.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Direction, Vec3};

use crate::camera::Camera;
use crate::cloud_map::{CELL_BLOCKS, MAP_CELLS};
use crate::cloud_puff::MOST_RISE;
use crate::cloud_rays::CloudRays;
use crate::cloud_sky::MAP_VALUES;
use crate::gpu_frame::push_floats;
use crate::renderer::{half_tangents, view_basis};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lanes of one vec4 (structural, R123).
const LANES: usize = 4;

/// The rows before the table of heights (structural, R123).
const HEAD_ROWS: usize = 14;

/// The bytes of the uniform block: the rows and the heights, each value an
/// f32 (structural, R123).
pub(crate) const CLOUD_BYTES: usize = (HEAD_ROWS * LANES + MAP_VALUES) * 4;

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cloud uniform of one frame, in the layout of `struct CloudFrame`.
///
/// Colours go from 0 to 1. Everything is taken from the `CloudRays` that
/// the processor's way draws with, so the two cannot drift apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GpuCloudUniform {
  /// The forward view axis, then the near plane.
  pub(crate) forward: [f32; LANES],
  /// The right view axis, then the tangent of half the field of view.
  pub(crate) right: [f32; LANES],
  /// The up view axis, then the tangent of half the field of view.
  pub(crate) up: [f32; LANES],
  /// The frame width and height in pixels, then 1 for Fancy, 0 for Fast.
  /// Then how much of the clouds is seen through land that the fog has
  /// taken, 0 where they end at it (`CloudRays::seen_through`, R718).
  pub(crate) view: [f32; LANES],
  /// The eye on the map, east and south in cells, then its height over the
  /// underside of the clouds in blocks, and how open the sky is over it.
  pub(crate) eye: [f32; LANES],
  /// The share of the sky the haze hides where it is thinnest, and where
  /// it is thickest. Then the distances between which the land melts into
  /// the sky, both 0 where it does not (`CloudRays::melt`, R617).
  pub(crate) haze: [f32; LANES],
  /// The colours of a top, on the lowest cloud and on the highest.
  pub(crate) tops: [[f32; LANES]; 2],
  /// The colours of the underside, of the thinnest cloud and the thickest.
  pub(crate) unders: [[f32; LANES]; 2],
  /// The colours of a side that looks north or south, west, and east.
  pub(crate) sides: [[f32; LANES]; 3],
  /// The colour of the haze and of the inside of a cloud.
  pub(crate) mist: [f32; LANES],
  /// The height of the cloud in blocks for each value of the map.
  pub(crate) rises: [f32; MAP_VALUES],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuCloudUniform {
  /// The uniform of the clouds `rays` as `cam` sees them in a frame of
  /// `size` (width, height) pixels.
  ///
  /// The eye is taken to its place in the map, which repeats, before it
  /// becomes single precision, so that far from the middle of the world
  /// the clouds do not shake.
  ///
  /// # Panics
  ///
  /// When the frame has no height.
  pub(crate) fn of(
    rays: &CloudRays<'_>,
    cam: &Camera,
    size: (u32, u32),
  ) -> GpuCloudUniform {
    let sky = rays.sky;
    let (forward, right, up) = view_basis(cam);
    let (tan_x, tan_y) = half_tangents(cam, size.0, size.1);
    let place = |blocks: f64| -> f32 {
      (blocks / CELL_BLOCKS).rem_euclid(MAP_CELLS as f64) as f32
    };
    let tone = |face: Direction, rise: f64| row_of(sky.tone(face, rise));
    let (melt_start, melt_end) = rays.melt.unwrap_or((0.0, 0.0));
    GpuCloudUniform {
      forward: axis_row(forward, f64::from(cam.near)),
      right: axis_row(right, tan_x),
      up: axis_row(up, tan_y),
      view: [
        size.0 as f32,
        size.1 as f32,
        if rays.fancy { 1.0 } else { 0.0 },
        rays.seen_through() as f32,
      ],
      eye: [
        place(rays.at.0),
        place(rays.at.1),
        rays.height as f32,
        rays.open as f32,
      ],
      haze: [
        sky.haze(0.0) as f32,
        sky.haze(1.0) as f32,
        melt_start as f32,
        melt_end as f32,
      ],
      tops: [tone(Direction::Up, 0.0), tone(Direction::Up, MOST_RISE)],
      unders: [
        tone(Direction::Down, 0.0),
        tone(Direction::Down, MOST_RISE),
      ],
      sides: [
        tone(Direction::North, 0.0),
        tone(Direction::West, 0.0),
        tone(Direction::East, 0.0),
      ],
      mist: row_of(sky.mist()),
      rises: std::array::from_fn(|value| sky.rise(value as u8) as f32),
    }
  }

  /// The rows before the heights, in the order of `struct CloudFrame`.
  fn rows(&self) -> [[f32; LANES]; HEAD_ROWS] {
    [
      self.forward,
      self.right,
      self.up,
      self.view,
      self.eye,
      self.haze,
      self.tops[0],
      self.tops[1],
      self.unders[0],
      self.unders[1],
      self.sides[0],
      self.sides[1],
      self.sides[2],
      self.mist,
    ]
  }

  /// The uniform block as little-endian bytes: the rows, then the heights,
  /// four to a row.
  pub(crate) fn to_bytes(self) -> Vec<u8> {
    let mut out = Vec::with_capacity(CLOUD_BYTES);
    for row in self.rows() {
      push_floats(&mut out, &row);
    }
    push_floats(&mut out, &self.rises);
    out
  }
}

/// An axis of the view as a row with `last` in its last lane.
fn axis_row(axis: Vec3, last: f64) -> [f32; LANES] {
  [axis.x, axis.y, axis.z, last].map(|lane| lane as f32)
}

/// A colour with channels from 0 to 255 as a row with channels from 0 to 1.
fn row_of(colour: [f64; 3]) -> [f32; LANES] {
  let [red, green, blue] =
    colour.map(|channel| (channel / CHANNEL_MOST) as f32);
  [red, green, blue, 0.0]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cloud_map::{CloudMap, MAP_BLOCKS};
  use crate::cloud_sky::{CloudSky, CLOUD_BASE};
  use crate::sky_hour::SkyHour;
  use crate::sky_mood::SkyMood;
  use haiku_world::{Clock, SkyLevels};

  /// The camera of the tests, with its eye at `eye`.
  fn camera(eye: Vec3) -> Camera {
    Camera {
      eye,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 90.0,
      near: 0.05,
      far: 512.0,
    }
  }

  /// The clouds after `ticks` in the weather `weather` at noon.
  fn noon(ticks: f64, weather: (f32, f32)) -> CloudSky {
    let mut clock = Clock::new();
    clock.set(6_000);
    CloudSky::of(ticks, weather, &clock, 0.0)
  }

  /// The uniform of the title map in the state `sky` for an eye at `eye`,
  /// in a frame twice as wide as high.
  fn uniform(sky: &CloudSky, eye: Vec3, fancy: bool) -> GpuCloudUniform {
    let rays = CloudRays::new(CloudMap::title(), sky, eye, fancy);
    GpuCloudUniform::of(&rays, &camera(eye), (64, 32))
  }

  /// Whether two rows are the same but for the rounding of an f32.
  fn alike(a: [f32; LANES], b: [f32; LANES]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
  }

  #[test]
  fn r587_the_shader_reads_the_cloud_rows_in_the_order_written() {
    // The fields of the WGSL struct, each one vec4 of f32 but the heights.
    let source = include_str!("shaders/cloud_base.wgsl");
    let start = source
      .find("struct CloudFrame {")
      .expect("the shader has the struct CloudFrame");
    let body = &source[start..];
    let end = body.find('}').expect("the struct ends");
    let mut fields: Vec<&str> = body[..end]
      .lines()
      .skip(1)
      .map(str::trim)
      .filter(|line| !line.starts_with("//"))
      .collect();
    assert_eq!(fields.pop(), Some("rises: array<vec4<f32>, 64>,"));
    let names: Vec<&str> = fields
      .iter()
      .map(|line| {
        line
          .strip_suffix(": vec4<f32>,")
          .unwrap_or_else(|| panic!("{line:?} is not one vec4 of f32"))
      })
      .collect();
    let written = [
      "forward",
      "right",
      "up",
      "view",
      "eye",
      "haze",
      "top_low",
      "top_high",
      "under_thin",
      "under_thick",
      "across",
      "west",
      "east",
      "mist",
    ];
    assert_eq!(names, written);
    assert_eq!(names.len(), HEAD_ROWS);
    assert_eq!(64 * LANES, MAP_VALUES);
    assert_eq!((HEAD_ROWS + 64) * 16, CLOUD_BYTES);
  }

  #[test]
  fn r587_the_bytes_are_the_rows_and_then_the_heights() {
    let sky = noon(0.0, (0.0, 0.0));
    let u = uniform(&sky, Vec3::new(8.0, 100.0, 40.0), true);
    let bytes = u.to_bytes();
    assert_eq!(bytes.len(), CLOUD_BYTES);
    let words: Vec<f32> = bytes
      .as_chunks::<4>()
      .0
      .iter()
      .map(|word| f32::from_le_bytes(*word))
      .collect();
    let rows: Vec<f32> = u.rows().iter().flatten().copied().collect();
    let (head, heights) = words.split_at(HEAD_ROWS * LANES);
    assert_eq!(head, rows);
    assert_eq!(heights, u.rises);
    // 64 by 32 pixels at a field of view of a right angle.
    assert!(alike(u.right, [-1.0, 0.0, 0.0, 2.0]), "{:?}", u.right);
    assert!(alike(u.up, [0.0, 1.0, 0.0, 1.0]), "{:?}", u.up);
    assert!(alike(u.forward, [0.0, 0.0, 1.0, 0.05]), "{:?}", u.forward);
    assert_eq!(u.view, [64.0, 32.0, 1.0, 0.0]);
    assert_eq!(uniform(&sky, Vec3::ZERO, false).view[2], 0.0, "Fast");
  }

  #[test]
  fn r587_the_shader_gets_the_place_of_the_eye_on_the_map() {
    let calm = noon(0.0, (0.0, 0.0));
    let at = |sky: &CloudSky, x: f64, z: f64| -> [f32; LANES] {
      uniform(sky, Vec3::new(x, CLOUD_BASE - 92.0, z), true).eye
    };
    assert_eq!(at(&calm, 8.0, 40.0), [2.0, 10.0, -92.0, 1.0]);
    // West and north of the middle of the world, and one map further on,
    // the place is one of the same map.
    assert_eq!(at(&calm, -8.0, -40.0), [1_022.0, 1_014.0, -92.0, 1.0]);
    let far = 4_000.0 * MAP_BLOCKS;
    assert_eq!(at(&calm, 8.0 - far, 40.0 + far), at(&calm, 8.0, 40.0));
    // The wind has moved the sky by 9.6 blocks east and 2.8 blocks south,
    // which is 2.4 and 0.7 cells.
    let windy = at(&noon(200.0, (0.0, 0.0)), 10.0, 4.0);
    assert!(alike(windy, [0.1, 0.3, -92.0, 1.0]), "{windy:?}");
    // In a cave little of the sky is open over the eye.
    let rays = CloudRays::new(CloudMap::title(), &calm, Vec3::ZERO, true);
    let cam = camera(Vec3::ZERO);
    let dark = GpuCloudUniform::of(&rays.lit(0.25), &cam, (64, 32));
    assert_eq!(dark.eye, [0.0, 0.0, -192.0, 0.25]);
  }

  #[test]
  fn r587_the_shader_mixes_the_tones_and_the_haze_of_the_processor() {
    // The shader is given both ends of what goes evenly with the height or
    // with the thickness, and mixes them itself.
    for weather in [(0.0, 0.0), (0.4, 0.0), (1.0, 1.0)] {
      let sky = noon(0.0, weather);
      let u = uniform(&sky, Vec3::ZERO, true);
      let mix = |ends: [[f32; LANES]; 2], t: f32| -> [f32; LANES] {
        std::array::from_fn(|k| ends[0][k] + (ends[1][k] - ends[0][k]) * t)
      };
      for rise in [3.0, 7.0, 13.0, MOST_RISE] {
        let high = (rise / MOST_RISE) as f32;
        let top = row_of(sky.tone(Direction::Up, rise));
        assert!(alike(mix(u.tops, high), top), "a top of {rise}");
        let under = row_of(sky.tone(Direction::Down, rise));
        assert!(alike(mix(u.unders, high), under), "under {rise}");
      }
      assert_eq!(u.sides[0], row_of(sky.tone(Direction::South, 9.0)));
      assert_eq!(u.sides[1], row_of(sky.tone(Direction::West, 9.0)));
      assert_eq!(u.sides[2], row_of(sky.tone(Direction::East, 9.0)));
      for thick in [0.0_f32, 0.25, 0.9, 1.0] {
        let mixed = u.haze[0] + (u.haze[1] - u.haze[0]) * thick;
        let hidden = sky.haze(f64::from(thick)) as f32;
        assert!((mixed - hidden).abs() < 1e-6, "haze {thick}");
      }
      assert_eq!(u.rises[0], 0.0);
      assert_eq!(u.rises[255], MOST_RISE as f32);
    }
  }

  #[test]
  fn r714_the_evening_and_the_weather_are_not_in_this_uniform() {
    // They have uniforms of their own (`GpuMood`), so the bytes of this one
    // are those of clear weather in every mood.
    let mut clock = Clock::new();
    clock.set(12_300);
    let levels = SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover: 0.4,
      ..SkyLevels::CLEAR
    };
    let mood = SkyMood::of(levels, &SkyHour::reference(&clock));
    assert!(mood.twilight.is_some() && mood.shower.is_some());
    let sky = CloudSky::under(12_300.0, mood.closed, &clock, 0.0);
    for (y, fancy) in [(75.0, true), (193.0, true), (240.0, false)] {
      let eye = Vec3::new(3.0, y, 5.0);
      let rays = CloudRays::new(CloudMap::title(), &sky, eye, fancy);
      let bytes = |rays: &CloudRays<'_>| -> Vec<u8> {
        GpuCloudUniform::of(rays, &camera(eye), (64, 32)).to_bytes()
      };
      let plain = SkyMood::plain(mood.sun);
      assert_eq!(bytes(&rays.in_mood(&plain)), bytes(&rays), "at {y}");
      assert_eq!(bytes(&rays.in_mood(&mood)), bytes(&rays), "at {y}");
    }
  }

  #[test]
  fn r617_the_shader_learns_where_the_land_melts_into_the_sky() {
    let sky = noon(0.0, (0.0, 0.0));
    let rays = CloudRays::new(CloudMap::title(), &sky, Vec3::ZERO, true);
    let cam = camera(Vec3::ZERO);
    let lanes = |rays: &CloudRays<'_>| -> [f32; LANES] {
      GpuCloudUniform::of(rays, &cam, (64, 32)).haze
    };
    let plain = lanes(&rays);
    assert_eq!(plain[2..], [0.0, 0.0], "nowhere but in the dream");
    let dream = lanes(&rays.melting(Some((172.5, 192.0))));
    assert_eq!(dream, [plain[0], plain[1], 172.5, 192.0]);
  }

  #[test]
  fn r718_the_shader_learns_how_far_melted_land_has_opened() {
    let sky = noon(0.0, (0.0, 0.0));
    let cam = camera(Vec3::ZERO);
    let ramp = Some((172.5, 192.0));
    // By day there is no ramp, and in the dream one in a plain mood.
    let rays = CloudRays::new(CloudMap::title(), &sky, Vec3::ZERO, true);
    let opened = |rays: &CloudRays<'_>| -> f32 {
      GpuCloudUniform::of(rays, &cam, (64, 32)).view[3]
    };
    assert_eq!(opened(&rays), 0.0);
    assert_eq!(opened(&rays.melting(ramp)), 1.0);
    // In an evening it is the level of it, and all where that is full.
    let mut clock = Clock::new();
    for (time, all) in [(11_500, false), (12_300, true), (14_000, false)] {
      clock.set(time);
      let mood = SkyMood::twilight_alone(1, (&clock, 0.0), 0.0, 1.0);
      let level = mood.twilight.expect("it is evening").level as f32;
      let got = opened(&rays.in_mood(&mood).melting(ramp));
      assert_eq!(got, level, "tick {time}");
      assert_eq!(got == 1.0, all, "tick {time}");
    }
    let shader = include_str!("shaders/cloud_base.wgsl");
    let line =
      "clamp((away - cloud.haze.z) / way, 0.0, 1.0) * cloud.view.w;";
    assert!(shader.contains(line), "the shader holds: {line}");
  }
}
