//! CloudRays: the clouds and the haze as one eye sees them, ray by ray
//! (R587).
//!
//! This is the way of the processor, and the shader follows it step by
//! step (shaders/clouds.wgsl, `GpuClouds`), with the constants written
//! here. The clouds are drawn over the finished land, whose depth ends
//! each ray: land before a cloud covers it, a cloud before land covers
//! the land, and the haze veils whatever lies behind it.
//!
//! A cloud has no hard faces. A ray that goes into it takes up its white
//! over a stretch: half a block for a cloud at a distance, which looks
//! solid, and more the nearer it is to the eye, up to 8 blocks for the
//! eye inside of one. So an eye goes into a cloud with no jump, and a
//! cloud and a mountain that touch melt into each other and do not
//! flicker.
//!
//! No ray knows what is under a roof. So what begins close to an eye that
//! has little of the light of the sky is thinner, and a cave or a house up
//! in the clouds holds no mist (`openness`).
//!
//! In the evening and under rain the clouds are those of the mood of the
//! frame (`in_mood`, R714): where a shower gathers they swell and grow to
//! towers, `cloud_light.rs` gives them the light of the low sun and the
//! shade of the rain, and shafts of light lie behind them. In a plain mood
//! nothing of that is asked for.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, BlockPos, Direction, Vec3};
use haiku_world::World;

use crate::camera::Camera;
use crate::cloud_light::{cloud_mist, cloud_tone, shafts, under_rain};
use crate::cloud_map::{smooth_step, CloudMap, CELL_BLOCKS};
use crate::cloud_puff::MOST_RISE;
use crate::cloud_sky::{CloudSky, CLOUD_BASE};
use crate::cloud_touch::CloudTouch;
use crate::cloud_veil::{mixed, CloudVeil};
use crate::cloud_walk::CloudWalk;
use crate::fog::ramp;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, pixel_ray, view_basis, Axes};
use crate::sky_constants::{RAIN_SHEET, SHADE_LEAST};
use crate::sky_look::light_mix;
use crate::sky_mood::SkyMood;
use crate::twilight_colour::TwilightColour;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most squares of the map one ray crosses before it is given up
/// (APPROX, R587, R714).
///
/// A ray over all the clouds of a lump crosses it in one step, and the ray
/// ends at the first cloud that fills it. The worst rays go flat between
/// the tops: of a million of them, from every height, the longest took 223
/// steps in clear weather and 263 between the towers of a storm.
pub(crate) const MOST_STEPS: u32 = 320;

/// The distances over the ground in blocks at which the clouds begin to
/// melt into the sky, and at which they are gone (APPROX, R587). It is
/// the same at every render distance. The end is under half of the map,
/// so that no eye sees a cloud twice.
pub(crate) const FAR_RAMP: (f64, f64) = (800.0, 2_000.0);

/// The distance in blocks under which a cloud begins to soften before the
/// eye (APPROX, R587).
pub(crate) const NEAR_BLOCKS: f64 = 12.0;

/// The blocks of cloud that hide what is behind them for an eye inside of
/// it (APPROX, R587).
pub(crate) const INNER_BLOCKS: f64 = 8.0;

/// The blocks of cloud that do so from `NEAR_BLOCKS` on (APPROX, R587).
pub(crate) const RIM_BLOCKS: f64 = 0.5;

/// How far the haze reaches over and under y 192, in blocks. It is the
/// densest in the middle (APPROX, R587).
pub(crate) const HAZE_HALF: f64 = 6.0;

/// The most haze a slanting ray meets, as a multiple of what a ray
/// straight up does (APPROX, R587).
pub(crate) const HAZE_SLANT: f64 = 1.5;

/// The least way over the ground for a block of distance that a ray counts
/// with, so that one straight up has an end to its way (structural, R714).
const LEAST_FLAT: f64 = 1e-9;

/// The slope under which a ray counts as level for the haze: the haze it
/// meets is then that of its height (APPROX, R587).
pub(crate) const LEVEL_SLOPE: f64 = 1e-4;

/// The slope under which the haze thins out toward the horizon for an eye
/// outside of it (APPROX, R587).
///
/// Close over or under its layer the haze goes on for 800 blocks within a
/// slope of a hundredth, so its far end alone would be a hard line. The
/// closed sheet of rain does not thin out: it is about as grey as the sky,
/// and the dark undersides behind it would be a line without it.
pub(crate) const HAZE_LEVEL: f64 = 0.08;

/// The distances in blocks from which a cloud or the haze begins to show
/// for an eye with no light of the sky, and from which it shows in full.
/// What begins nearer is not in the cave with that eye (APPROX, R587).
pub(crate) const SHELTER_RAMP: (f64, f64) = (8.0, 32.0);

/// The full level of the light of the sky, and the opacity of a cell that
/// lets no light in (structural, Spec 1.7.1).
const FULL_LIGHT: u8 = 15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clouds of one frame before one eye, for both ways of drawing them
/// (R587).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CloudRays<'a> {
  /// Where the clouds of the world lie.
  pub(crate) map: &'a CloudMap,
  /// What the time and the weather make of them.
  pub(crate) sky: &'a CloudSky,
  /// The place of the eye on the map, east and south, in blocks.
  pub(crate) at: (f64, f64),
  /// The height of the eye over the underside of the clouds, in blocks.
  pub(crate) height: f64,
  /// Whether the cumulus have a body (Fancy) or are flat (Fast).
  pub(crate) fancy: bool,
  /// How open the sky is over the eye, from 0 in a cave to 1 (`openness`).
  pub(crate) open: f64,
  /// The distances between which the land melts into the sky behind it
  /// (`Fog::melt`), or None where the fog has one colour for all, as by day
  /// and at night (R617, R713).
  pub(crate) melt: Option<(f64, f64)>,
  /// What the hour and the weather make of the frame. While it is plain the
  /// clouds are those of `sky` alone (`in_mood`, R710).
  pub(crate) mood: &'a SkyMood,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> CloudRays<'a> {
  /// The clouds of `map` in the state `sky`, before an eye at `eye`.
  ///
  /// `fancy` gives the cumulus their bodies. Without it they are flat
  /// white patches at y 192 (L5780). The haze is the same in both. The eye
  /// is under the open sky (`lit`).
  pub(crate) fn new(
    map: &'a CloudMap,
    sky: &'a CloudSky,
    eye: Vec3,
    fancy: bool,
  ) -> CloudRays<'a> {
    let (east, south) = sky.drift();
    CloudRays {
      map,
      sky,
      at: (eye.x - east, eye.z - south),
      height: eye.y - CLOUD_BASE,
      fancy,
      open: 1.0,
      melt: None,
      mood: &SkyMood::PLAIN,
    }
  }

  /// The same clouds before an eye over which the sky is as open as `open`
  /// says, from 0 to 1 (`openness`).
  pub(crate) fn lit(self, open: f64) -> CloudRays<'a> {
    CloudRays { open, ..self }
  }

  /// The same clouds over a land that melts into the sky between the two
  /// distances of `melt` (`Fog::melt`, R617).
  pub(crate) fn melting(self, melt: Option<(f64, f64)>) -> CloudRays<'a> {
    CloudRays { melt, ..self }
  }

  /// The same clouds in the light and the weather of `mood` (R710). Those of
  /// the dream and behind the menus have none.
  pub(crate) fn in_mood(self, mood: &'a SkyMood) -> CloudRays<'a> {
    CloudRays { mood, ..self }
  }

  /// The same clouds `by` blocks higher, with their map moved by `shift`
  /// blocks east and south: a second layer over the first (R617).
  pub(crate) fn raised(self, by: f64, shift: (f64, f64)) -> CloudRays<'a> {
    CloudRays {
      at: (self.at.0 - shift.0, self.at.1 - shift.1),
      height: self.height - by,
      ..self
    }
  }

  /// Whether the eye is under this layer and its haze. A layer that lies
  /// under this one is then nearer to the eye wherever a ray meets both,
  /// and further away when the eye is over it. In either case no ray meets
  /// the two in another order (R617).
  pub(crate) fn is_overhead(&self) -> bool {
    self.height < -HAZE_HALF
  }

  /// Lays the clouds and the haze over the frame `fb` that `cam` sees.
  ///
  /// The depth of `fb` is that of the land and the creatures in it, which
  /// are behind or before the clouds. A pixel that a cloud hides by half
  /// or more takes the depth at which it does, so that what is drawn
  /// later, as water and glass, is hidden by the cloud too.
  ///
  /// Every core draws a band of rows. No pixel reads another one, so the
  /// picture does not depend on their number.
  ///
  /// # Panics
  ///
  /// When the frame has no height, or the operating system reports no CPU
  /// count.
  pub(crate) fn draw(&self, fb: &mut Framebuffer, cam: &Camera) {
    let view = (view_basis(cam), half_tangents(cam, fb.width, fb.height));
    let size = (fb.width as usize, fb.height as usize);
    let cores = std::thread::available_parallelism()
      .expect("the operating system reports no CPU count")
      .get();
    let rows = size.1.div_ceil(cores);
    // A frame of no width has no band, but no band may be 0 pixels long.
    let length = (rows * size.0).max(1);
    std::thread::scope(|scope| {
      let colours = fb.color.chunks_mut(length);
      let bands = colours.zip(fb.depth.chunks_mut(length));
      for (index, band) in bands.enumerate() {
        scope.spawn(move || self.draw_rows(index * rows, band, view, size));
      }
    });
  }

  /// Lays the clouds over whole rows of a frame of `size` (width, height)
  /// pixels: those from the row `first` on, whose colours and depths are
  /// `band`. `view` is the axes and the half tangents of the camera.
  fn draw_rows(
    &self,
    first: usize,
    band: (&mut [u32], &mut [f32]),
    view: (Axes, (f64, f64)),
    size: (usize, usize),
  ) {
    let (width, height) = size;
    let (basis, tangents) = view;
    let (colours, depths) = band;
    let pixels = colours.iter_mut().zip(depths);
    for (index, (colour, depth)) in pixels.enumerate() {
      let (px, py) = (index % width, first + index / width);
      let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
      let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
      // The ray is as long as a view depth of one block takes.
      let ray = pixel_ray(basis, tangents, nx, ny);
      let length = ray.length();
      let land = if *depth > 0.0 {
        length / f64::from(*depth)
      } else {
        f64::INFINITY
      };
      let veil = self.cast_past(ray * (1.0 / length), land);
      if veil.share <= 0.0 {
        continue;
      }
      *colour = veil.over(*colour);
      if let Some(half) = veil.half {
        *depth = (length / half) as f32;
      }
    }
  }

  /// As `cast`, with the clouds behind the land where it has melted into the
  /// sky, as far as it has (R617), and with the shafts of light (R714).
  ///
  /// Land that has the colour of the sky behind it would else be a hole in
  /// the clouds behind it.
  fn cast_past(&self, dir: Vec3, land: f64) -> CloudVeil {
    let part = self.melted(dir, land);
    if part <= 0.0 {
      let bare = if land.is_finite() { 0.0 } else { 1.0 };
      return self.with_shafts(self.cast(dir, land), dir, bare);
    }
    let open = self.cast(dir, f64::INFINITY);
    let veil = if part >= 1.0 {
      open
    } else {
      self.cast(dir, land).toward(open, part)
    };
    self.with_shafts(veil, dir, part)
  }

  /// `veil` with the shafts of light of a low sun behind it along `dir`, as
  /// much of them as `bare` says: all over the open sky, and over land as
  /// far as it has melted into the sky (R714).
  fn with_shafts(&self, veil: CloudVeil, dir: Vec3, bare: f64) -> CloudVeil {
    if bare <= 0.0 || veil.share >= 1.0 {
      return veil;
    }
    let (colour, share) = shafts(self, dir);
    if share <= 0.0 {
      return veil;
    }
    veil.between(0.0, share * bare, colour)
  }

  /// How far the land at the distance `land` along the unit direction `dir`
  /// has melted into the sky behind it, from 0 to 1: as much of it as the
  /// fog has taken (`Fog::amount`, R617), and of that as much as the mood
  /// lets one see through it (`seen_through`). The rain asks for it too
  /// (R710).
  pub(crate) fn melted(&self, dir: Vec3, land: f64) -> f64 {
    match self.melt {
      Some((start, end)) if land.is_finite() => {
        let away = land * dir.horizontal_length().max(dir.y.abs());
        ramp(away, start, end) * self.seen_through()
      }
      _ => 0.0,
    }
  }

  /// How much of the clouds is seen through land that the fog has taken
  /// whole, from 0 to 1: all of them in the dream, by day none, and in an
  /// evening as much as there is of it (`SkyMood::seen_through`; the last
  /// lane of `view` in `struct CloudFrame`; R718).
  pub(crate) fn seen_through(&self) -> f64 {
    self.melt.map_or(0.0, |_| self.mood.seen_through())
  }

  /// What the clouds and the haze lay over the picture along the unit
  /// direction `dir`, before the land at the distance `land` in blocks,
  /// or before the open sky when that is infinite.
  pub(crate) fn cast(&self, dir: Vec3, land: f64) -> CloudVeil {
    let flat = dir.horizontal_length();
    let end = if flat > 0.0 {
      land.min(FAR_RAMP.1 / flat)
    } else {
      land
    };
    let mist = self.mist(dir, flat);
    let clouds = if self.fancy {
      self.heaps(dir, (flat, end), mist, MOST_STEPS)
    } else {
      self.patches(dir, flat, end, land)
    };
    self.with_haze(clouds, dir, (flat, end), mist)
  }

  /// The colour of the haze and of the inside of a cloud along `dir`, which
  /// goes `flat` blocks over the ground for each block, red, green and blue
  /// from 0 to 255 (`mist_along` in the shader, R714).
  ///
  /// In the evening it goes by the direction, and under rain by the cell
  /// where the ray meets y 192, or the one over the eye. In a plain mood it
  /// is that of the frame, and nothing is read.
  fn mist(&self, dir: Vec3, flat: f64) -> [f64; 3] {
    let own = self.sky.mist();
    if self.mood.is_plain() {
      return own;
    }
    let way = if dir.y == 0.0 {
      0.0
    } else {
      let most = FAR_RAMP.1 / flat.max(LEAST_FLAT);
      (-self.height / dir.y).clamp(0.0, most)
    };
    let (ix, iz) = self.cell_at(dir, way);
    let (_, ready) = self.map.bytes(ix, iz);
    cloud_mist(self, own, dir, ready)
  }

  /// The cell of the map over which one is `way` times `dir` away from the
  /// eye (R714).
  pub(crate) fn cell_at(&self, dir: Vec3, way: f64) -> (i64, i64) {
    let cell = |start: f64, slope: f64| -> i64 {
      ((start + slope * way) / CELL_BLOCKS).floor() as i64
    };
    (cell(self.at.0, dir.x), cell(self.at.1, dir.z))
  }

  /// The height in blocks of the cloud of a cell with the two values
  /// `bytes` of the map, or the largest of a lump with the most of each, 0
  /// for no cloud. Where a shower gathers it is higher than in clear weather
  /// (R714).
  pub(crate) fn rise(&self, bytes: (u8, u8)) -> f64 {
    let (value, ready) = bytes;
    let own = self.sky.rise(value);
    match &self.mood.shower {
      Some(shower) => shower.gathered_rise(own, value, ready),
      None => own,
    }
  }

  /// The cumulus clouds with their bodies along `dir`. `reach` is the blocks
  /// the ray goes over the ground for each block, and the distance at which
  /// it ends, and `mist` the colour of the inside of a cloud along it. A ray
  /// that has crossed `most` squares of the map is given up.
  fn heaps(
    &self,
    dir: Vec3,
    reach: (f64, f64),
    mist: [f64; 3],
    most: u32,
  ) -> CloudVeil {
    let (flat, end) = reach;
    let mut veil = CloudVeil::CLEAR;
    // How high the clouds reach, and how far one sees inside of one.
    let (high, inner) = match &self.mood.shower {
      Some(shower) => (shower.lane(1, 3), shower.lane(2, 1)),
      None => (MOST_RISE, INNER_BLOCKS),
    };
    let Some((start, stop)) = self.span(dir.y, (0.0, high), end) else {
      return veil;
    };
    let from = (self.at.0 / CELL_BLOCKS, self.at.1 / CELL_BLOCKS);
    let slope = (dir.x / CELL_BLOCKS, dir.z / CELL_BLOCKS);
    let mut walk = CloudWalk::new(from, slope, start);
    let mut t = start;
    // The stretch of cloud the ray is in: where it began, the colour of
    // the face there, and where the last cell of it ended.
    let (mut entry, mut tone) = (start, mist);
    let mut last = f64::NEG_INFINITY;
    for _ in 0..most {
      let (leave, axis) = walk.leave();
      let next = leave.clamp(t, stop);
      let rise = self.rise(walk.bytes(self.map));
      let (y0, y1) = (self.height + dir.y * t, self.height + dir.y * next);
      if rise > 0.0 && y0.min(y1) < rise {
        if walk.on_lump() {
          walk.go_down();
          continue;
        }
        // The part of the way through the cell that is under its top.
        let top = (rise - self.height) / dir.y;
        let sinks_in = dir.y < 0.0 && y0 > rise;
        let into = if sinks_in { top.clamp(t, next) } else { t };
        let rises_out = dir.y > 0.0 && y1 > rise;
        let out = if rises_out { top.clamp(into, next) } else { next };
        if into > last {
          entry = into;
          let face = if sinks_in {
            Direction::Up
          } else {
            face_of(walk.crossed(), dir)
          };
          let touch = CloudTouch {
            face,
            cell: walk.cell(),
            dir,
            rise,
            entry,
          };
          tone = cloud_tone(self, self.sky.tone(face, rise), &touch);
        }
        let near = (entry / NEAR_BLOCKS).min(1.0);
        let soft = inner + (RIM_BLOCKS - inner) * near;
        let colour = mixed(mist, tone, near);
        let gain = (out - into) / soft * self.shown(entry);
        veil.add((into, out), gain, far_share(entry * flat), colour);
        last = out;
        if veil.taken >= 1.0 {
          break;
        }
      }
      if next >= stop {
        break;
      }
      walk.go_on(next, axis);
      t = next;
    }
    veil
  }

  /// The cumulus clouds as flat patches at y 192 along `dir`, as `heaps`:
  /// white, or as `patch_tone` has them. A patch thins out close before the
  /// land, which is at the distance `land`, as a heap does.
  fn patches(
    &self,
    dir: Vec3,
    flat: f64,
    end: f64,
    land: f64,
  ) -> CloudVeil {
    let mut veil = CloudVeil::CLEAR;
    if dir.y == 0.0 {
      return veil;
    }
    let at = -self.height / dir.y;
    if at <= 0.0 || at >= end {
      return veil;
    }
    let (ix, iz) = self.cell_at(dir, at);
    let bytes = self.map.bytes(ix, iz);
    if self.rise(bytes) > 0.0 {
      let near = (at / NEAR_BLOCKS).min(1.0) * self.shown(at);
      let clear = ((land - at) / RIM_BLOCKS).min(1.0);
      let strength = far_share(at * flat);
      veil.add((at, at), near * clear, strength, self.patch_tone(bytes));
    }
    veil
  }

  /// The colour of a flat patch over a cell with the two values `bytes` of
  /// the map: white, and in rain darker, as an underside is from below and
  /// as a top from above. In the evening it has the mean light of both sides
  /// of the sky (`patch_tone` in the shader, R714).
  fn patch_tone(&self, bytes: (u8, u8)) -> [f64; 3] {
    let mut tone = self.sky.tone(Direction::Up, MOST_RISE);
    let mut left = 1.0;
    if let Some(shower) = &self.mood.shower {
      let face = if self.height > 0.0 {
        Direction::Up
      } else {
        Direction::Down
      };
      let (light, dense) = under_rain(shower, face, bytes, 0.0);
      left = 1.0 + (light - 1.0) * dense;
      tone = tone.map(|channel| channel * left);
    }
    if let Some(twilight) = &self.mood.twilight {
      let mean = |far: TwilightColour, near: TwilightColour| {
        mixed(twilight.colour(far), twilight.colour(near), 0.5)
      };
      let full = mean(TwilightColour::LitFar, TwilightColour::LitNear);
      let shade = mean(TwilightColour::ShadeFar, TwilightColour::ShadeNear);
      let stays = SHADE_LEAST + (1.0 - SHADE_LEAST) * left;
      let deep = shade.map(|channel| channel * stays);
      let dusk = light_mix(deep, full, left * left);
      tone = mixed(tone, dusk, twilight.level);
    }
    tone
  }

  /// `clouds` with the haze of the colour `mist` along `dir` before and
  /// behind them. `reach` is as in `heaps`.
  ///
  /// The haze is a thin layer about y 192, so an eye that passes it goes
  /// through a mist and not through a plane. Before an eye outside of it,
  /// it thins out toward the horizon (`HAZE_LEVEL`).
  fn with_haze(
    &self,
    clouds: CloudVeil,
    dir: Vec3,
    reach: (f64, f64),
    mist: [f64; 3],
  ) -> CloudVeil {
    let (flat, end) = reach;
    let layer = (-HAZE_HALF, HAZE_HALF);
    let Some((from, to)) = self.span(dir.y, layer, end) else {
      return clouds;
    };
    // The map is read once for the ray: where it crosses y 192, or as
    // near to that as it comes in the part that it sees best.
    let seen = to.min(from + HAZE_SLANT * 2.0 * HAZE_HALF);
    let middle = if dir.y == 0.0 {
      from
    } else {
      (-self.height / dir.y).clamp(from, seen)
    };
    let thick = self.map.haze(
      self.at.0 + dir.x * middle,
      self.at.1 + dir.z * middle,
    );
    let off = self.height / HAZE_HALF;
    let about = (1.0 - off * off).max(0.0);
    let steep = smooth_step((0.0, HAZE_LEVEL), dir.y.abs());
    let level = about + (1.0 - about) * steep;
    let cell = self.cell_at(dir, middle);
    let hidden = self.hidden(cell, thick * level) * self.shown(from);
    if hidden <= 0.0 {
      return clouds;
    }
    let whole = self.haze_met(dir.y, from, to).min(HAZE_SLANT);
    let front = match clouds.entry {
      Some(entry) => {
        let until = entry.clamp(from, to);
        self.haze_met(dir.y, from, until).min(HAZE_SLANT)
      }
      None => whole,
    };
    let far = far_share(middle * flat);
    let share = |met: f64| -> f64 {
      if met > 0.0 {
        far * (1.0 - (1.0 - hidden).powf(met))
      } else {
        0.0
      }
    };
    let back = whole - front;
    clouds.between(share(front), share(back), mist)
  }

  /// The share of the sky that the haze over `cell` hides, straight up, when
  /// that of clear weather is `thick` there, from 0 to 1: more of it where a
  /// shower gathers (`hidden_at` in the shader, R714).
  fn hidden(&self, cell: (i64, i64), thick: f64) -> f64 {
    let own = self.sky.haze(thick);
    let Some(shower) = &self.mood.shower else {
      return own;
    };
    let (_, ready) = self.map.bytes(cell.0, cell.1);
    let swell = shower.swell(shower.depth(ready));
    own + (1.0 - own) * RAIN_SHEET * swell
  }

  /// The share that an eye sees of what begins `from` blocks before it: all
  /// of it under the open sky, and in the dark only what is far away.
  fn shown(&self, from: f64) -> f64 {
    self.open + (1.0 - self.open) * smooth_step(SHELTER_RAMP, from)
  }

  /// The haze a ray of the slope `slope` meets between the distances
  /// `from` and `to`, as a multiple of what a ray straight up does.
  fn haze_met(&self, slope: f64, from: f64, to: f64) -> f64 {
    let layer = (-HAZE_HALF, HAZE_HALF);
    let low = self.height + slope * from;
    if slope.abs() < LEVEL_SLOPE {
      let off = low / HAZE_HALF;
      let dense = 1.5 / (2.0 * HAZE_HALF) * (1.0 - off * off).max(0.0);
      return dense * (to - from);
    }
    let high = self.height + slope * to;
    let crossed = smooth_step(layer, high) - smooth_step(layer, low);
    crossed.abs() / slope.abs()
  }

  /// The distances at which a ray of the slope `slope` goes into and out
  /// of the layer from the first to the second height of `layer` over the
  /// clouds' underside, cut off at `end`, or None when it does not meet
  /// it (`layer_span` in the shader, which the rain has as well, R710).
  pub(crate) fn span(
    &self,
    slope: f64,
    layer: (f64, f64),
    end: f64,
  ) -> Option<(f64, f64)> {
    let (low, high) = layer;
    if slope == 0.0 {
      let inside = low <= self.height && self.height < high;
      return inside.then_some((0.0, end));
    }
    let a = (low - self.height) / slope;
    let b = (high - self.height) / slope;
    let from = a.min(b).max(0.0);
    let to = a.max(b).min(end);
    (from < to).then_some((from, to))
  }
}

/// How open the sky is over `eye` in `world`: the light of the sky there as
/// a share of the full one, 0 in a dark cave and 1 outside (APPROX, R587).
///
/// It is mixed from the eight cells about the eye by the places of their
/// middles, so that it has no steps on the way into a cave. Cells that let
/// no light in are walls and do not count, nor do cells that are not
/// loaded. An eye with nothing but these about it is in the dark.
pub(crate) fn openness(world: &World, eye: Vec3) -> f64 {
  let blocks = &world.content().blocks;
  let spot = eye - Vec3::new(0.5, 0.5, 0.5);
  let first = BlockPos::containing(spot);
  let (mut light, mut counted) = (0.0, 0.0);
  for corner in 0..8_i32 {
    let pos = BlockPos::new(
      first.x + (corner & 1),
      first.y + ((corner >> 1) & 1),
      first.z + (corner >> 2),
    );
    let (Some(state), Some(level)) = (world.block(pos), world.sky_light(pos))
    else {
      continue;
    };
    if blocks.info(state).opacity >= FULL_LIGHT {
      continue;
    }
    let near = |cell: i32, at: f64| 1.0 - (at - f64::from(cell)).abs();
    let share =
      near(pos.x, spot.x) * near(pos.y, spot.y) * near(pos.z, spot.z);
    light += share * f64::from(level);
    counted += share;
  }
  if counted > 0.0 {
    light / (counted * f64::from(FULL_LIGHT))
  } else {
    0.0
  }
}

/// The share of a cloud that is seen `ground` blocks away over the
/// ground: all of it nearby, and none at the end of `FAR_RAMP`. The falling
/// rain goes by the same share (R710).
pub(crate) fn far_share(ground: f64) -> f64 {
  1.0 - smooth_step(FAR_RAMP, ground)
}

/// The face through which a ray along `dir` came into a column of cloud
/// that it did not sink into from above: the side it `crossed` last, or
/// on its first square the underside, unless it came from over the layer.
fn face_of(crossed: Option<Axis>, dir: Vec3) -> Direction {
  match crossed {
    Some(Axis::X) if dir.x > 0.0 => Direction::West,
    Some(Axis::X) => Direction::East,
    Some(_) if dir.z > 0.0 => Direction::North,
    Some(_) => Direction::South,
    None if dir.y < 0.0 => Direction::Up,
    None => Direction::Down,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::sky_hour::SkyHour;
  use crate::twilight_tones::TwilightTones;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights, Rgb, Rng};
  use haiku_world::{Chunk, Clock, SkyLevels, FALL_FROM};

  /// Straight up.
  const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

  /// Straight down.
  const DOWN: Vec3 = Vec3::new(0.0, -1.0, 0.0);

  /// No land before the ray.
  const OPEN: f64 = f64::INFINITY;

  /// The layer at noon, before any wind, in the weather `weather`.
  fn noon(weather: (f32, f32)) -> CloudSky {
    let mut clock = Clock::new();
    clock.set(6_000);
    CloudSky::of(0.0, weather, &clock, 0.0)
  }

  /// The clear layer at noon.
  fn fair() -> CloudSky {
    noon((0.0, 0.0))
  }

  /// The height of the cloud over the cell `(ix, iz)` of the title map.
  fn rise(sky: &CloudSky, ix: i64, iz: i64) -> f64 {
    sky.rise(CloudMap::title().cell(ix, iz))
  }

  /// The haze over the middle of the cell `(ix, iz)` of the title map.
  fn haze(ix: i64, iz: i64) -> f64 {
    let middle = |cell: i64| (cell as f64 + 0.5) * CELL_BLOCKS;
    CloudMap::title().haze(middle(ix), middle(iz))
  }

  /// Whether `want` holds for the height of every cell of the title map
  /// up to `far` cells from `(ix, iz)`.
  fn all_about(
    sky: &CloudSky,
    middle: (i64, i64),
    far: i64,
    want: fn(f64) -> bool,
  ) -> bool {
    (-far..=far).all(|dz| {
      (-far..=far).all(|dx| want(rise(sky, middle.0 + dx, middle.1 + dz)))
    })
  }

  /// The first cell of the title map for which `want` holds, row by row.
  fn find(want: impl Fn(i64, i64) -> bool) -> (i64, i64) {
    for iz in 0..1_024 {
      for ix in 0..1_024 {
        if want(ix, iz) {
          return (ix, iz);
        }
      }
    }
    panic!("the title map has no such place")
  }

  /// The middle of a heap: 16 blocks of cloud or more, 9 or more on every
  /// cell up to 24 blocks around it, and next to no haze.
  fn heap(sky: &CloudSky) -> (i64, i64) {
    find(|ix, iz| {
      rise(sky, ix, iz) >= 16.0
        && haze(ix, iz) < 0.05
        && all_about(sky, (ix, iz), 6, |rise| rise >= 9.0)
    })
  }

  /// A place in thick haze with no cloud up to 80 blocks around it.
  fn hazy(sky: &CloudSky) -> (i64, i64) {
    find(|ix, iz| {
      haze(ix, iz) > 0.9 && all_about(sky, (ix, iz), 20, |rise| rise == 0.0)
    })
  }

  /// The place at the height `y` over the middle of `cell`.
  fn over(cell: (i64, i64), y: f64) -> Vec3 {
    let middle = |cell: i64| (cell as f64 + 0.5) * CELL_BLOCKS;
    Vec3::new(middle(cell.0), y, middle(cell.1))
  }

  /// The clouds of the title map with their bodies before an eye at `eye`.
  fn rays(sky: &CloudSky, eye: Vec3) -> CloudRays<'_> {
    CloudRays::new(CloudMap::title(), sky, eye, true)
  }

  /// Whether no channel of the two colours is `gap` levels apart.
  fn alike(a: [f64; 3], b: [f64; 3], gap: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < gap)
  }

  /// Rain out of clouds that have gathered over two fifths of the land.
  const SHOWERS: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 0.0,
    gather: 1.0,
    tower: 0.0,
    cover: 0.4,
    trace: 0.0,
  };

  /// Half a storm out of clouds that have not all gathered.
  const HALF: SkyLevels = SkyLevels {
    rain: 0.5,
    thunder: 0.25,
    gather: 0.75,
    tower: 0.5,
    cover: 0.8,
    trace: 0.25,
  };

  /// A whole storm over most of the land.
  const STORM: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 1.0,
    gather: 1.0,
    tower: 1.0,
    cover: 0.7,
    trace: 0.0,
  };

  /// The mood at `levels` of the weather and the clear layer under it at the
  /// tick `time` of the day 4, in the hour of the drawing tool with the seed
  /// of the title map, for an eye at the height `y`.
  fn hour_of(levels: SkyLevels, time: u64, y: f64) -> (SkyMood, CloudSky) {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    let hour = SkyHour {
      seed: CloudMap::title().seed(),
      eye_y: y,
      ..SkyHour::reference(&clock)
    };
    let mood = SkyMood::of(levels, &hour);
    let ticks = (4 * 24_000 + time) as f64;
    (mood, CloudSky::under(ticks, mood.closed, &clock, 0.0))
  }

  /// The eye of the drawing tool at the height `y`.
  fn eye_at(y: f64) -> Vec3 {
    Vec3::new(40.0, y, -30.0)
  }

  /// A ray by the way it goes, and what the drawing tool lays over the
  /// picture along it: a colour and a share.
  type Look = ([f64; 3], [f64; 3], f64);

  /// Holds the clouds at `levels` and `time` for an eye at `y` against the
  /// values `looks` of the drawing tool, which may be `gap` levels off.
  fn hold(
    (levels, time, y, fancy): (SkyLevels, u64, f64, bool),
    looks: &[Look],
    gap: f64,
  ) {
    let (mood, sky) = hour_of(levels, time, y);
    let title = CloudMap::title();
    let eye = CloudRays::new(title, &sky, eye_at(y), fancy).in_mood(&mood);
    for &([x, up, z], colour, share) in looks {
      let veil = eye.cast_past(Vec3::new(x, up, z).normalized(), OPEN);
      let near = (veil.share - share).abs() < 1e-4;
      assert!(
        near && alike(veil.colour, colour, gap),
        "({x}, {up}, {z}) from {y} at {time}: {veil:?}"
      );
    }
  }

  #[test]
  fn r587_from_below_the_underside_is_flat_at_192() {
    let sky = fair();
    let (ix, iz) = heap(&sky);
    for (dx, dz) in [(0, 0), (-3, 0), (3, 3), (0, -3), (-3, 3)] {
      let cell = (ix + dx, iz + dz);
      let eye = rays(&sky, over(cell, 100.0));
      let veil = eye.cast(UP, OPEN);
      let entry = veil.entry.expect("there is cloud overhead");
      assert!((entry - 92.0).abs() < 1e-9, "at {entry}");
      assert!((veil.share - 1.0).abs() < 1e-9, "a heap is solid");
      let under = sky.tone(Direction::Down, rise(&sky, cell.0, cell.1));
      assert!(alike(veil.colour, under, 1.0), "{:?}", veil.colour);
      // A slanting ray meets the same plane.
      let slant = Vec3::new(0.1, 1.0, 0.05).normalized();
      let entry = eye.cast(slant, OPEN).entry.expect("still the heap");
      assert!((entry * slant.y - 92.0).abs() < 1e-9);
    }
  }

  #[test]
  fn r587_from_above_the_top_is_the_height_of_the_heap() {
    let sky = fair();
    let (ix, iz) = heap(&sky);
    for (dx, dz) in [(0, 0), (-6, 0), (6, 2), (1, -5)] {
      let cell = (ix + dx, iz + dz);
      let rise = rise(&sky, cell.0, cell.1);
      let veil = rays(&sky, over(cell, 300.0)).cast(DOWN, 236.0);
      let entry = veil.entry.expect("there is cloud below");
      assert!((entry - (108.0 - rise)).abs() < 1e-9, "at {entry}");
      assert_eq!(rise, rise.floor(), "whole blocks");
      // The land 236 blocks below does not show.
      assert!((veil.share - 1.0).abs() < 1e-9);
      let top = sky.tone(Direction::Up, rise);
      assert!(alike(veil.colour, top, 1.0), "{:?}", veil.colour);
    }
  }

  #[test]
  fn r587_from_the_side_the_ray_meets_the_face_it_looks_at() {
    let sky = fair();
    let (ix, iz) = heap(&sky);
    for (dx, dz, face) in [
      (1, 0, Direction::West),
      (-1, 0, Direction::East),
      (0, 1, Direction::North),
      (0, -1, Direction::South),
    ] {
      // The first cell on the way out of the heap that a ray 7 blocks
      // over the underside passes over, and the eye 30 blocks before the
      // side of the cell after it.
      let mut out = (ix, iz);
      while rise(&sky, out.0, out.1) > 7.0 {
        out = (out.0 - dx, out.1 - dz);
      }
      let back = 30.0 - CELL_BLOCKS / 2.0;
      let dir = Vec3::new(dx as f64, 0.0, dz as f64);
      let eye = over(out, 199.0) - dir * back;
      let veil = rays(&sky, eye).cast(dir, OPEN);
      let entry = veil.entry.expect("the ray meets the heap");
      assert!((entry - 30.0).abs() < 1e-9, "{face:?} at {entry}");
      assert!((veil.share - 1.0).abs() < 1e-9);
      assert!(alike(veil.colour, sky.tone(face, 8.0), 0.01), "{face:?}");
    }
  }

  #[test]
  fn r587_inside_a_heap_it_is_white_all_round_and_thin_nearby() {
    let sky = fair();
    // An eye over the haze, with 2.5 blocks of cloud and more above it.
    let eye = rays(&sky, over(heap(&sky), 198.5));
    for (x, y, z) in [
      (1.0, 0.0, 0.0),
      (-1.0, 0.0, 0.0),
      (0.0, 0.0, 1.0),
      (1.0, 0.1, -1.0),
      (0.0, 1.0, 0.0),
    ] {
      let dir = Vec3::new(x, y, z).normalized();
      for (land, share) in [(2.0, 0.25), (4.0, 0.5), (8.0, 1.0)] {
        let veil = eye.cast(dir, land);
        assert!((veil.share - share).abs() < 1e-9, "land at {land}");
        let white = sky.mist().map(|channel| channel * share);
        assert!(alike(veil.colour, white, 1e-6), "{:?}", veil.colour);
      }
      assert!((eye.cast(dir, OPEN).share - 1.0).abs() < 1e-9);
    }
  }

  #[test]
  fn r587_an_eye_goes_into_a_heap_without_a_jump() {
    let sky = fair();
    let (ix, iz) = heap(&sky);
    // From 30 blocks under the middle of the heap up through it and 10
    // blocks out of its top, looking up and to the side at land that is
    // 40 blocks away.
    let top = rise(&sky, ix, iz);
    let level = Vec3::new(1.0, 0.0, 0.0);
    let mut last = [0.0, 0.0];
    let steps = ((40.0 + top) * 10.0) as i32;
    for step in 0..=steps {
      let y = CLOUD_BASE - 30.0 + f64::from(step) * 0.1;
      let eye = rays(&sky, over((ix, iz), y));
      let up = eye.cast(UP, OPEN);
      let here = [up.colour[0], eye.cast(level, 40.0).colour[0]];
      if step > 0 && y < CLOUD_BASE - 0.2 {
        assert!((here[0] - last[0]).abs() < 2.0, "up at {y}");
        assert!((here[1] - last[1]).abs() < 2.0, "level at {y}");
      } else if y > CLOUD_BASE + 0.2 {
        // In the cloud the way out grows shorter by a tenth of a block.
        assert!((here[0] - last[0]).abs() < 5.0, "up at {y}");
      }
      last = here;
    }
    assert_eq!(last[0], 0.0, "over the heap the sky is open");
  }

  #[test]
  fn r587_a_mountain_hides_a_cloud_or_is_hidden_by_it() {
    let sky = fair();
    let (ix, iz) = heap(&sky);
    // A slanting look up, that meets the underside of the heap.
    let start = over((ix, iz), 120.0) - Vec3::new(30.0, 0.0, 0.0);
    let eye = rays(&sky, start);
    let dir = Vec3::new(30.0, 75.0, 0.0).normalized();
    let entry = eye.cast(dir, OPEN).entry.expect("the ray meets the heap");
    // Land before the cloud covers it, and land behind it is covered.
    assert!(eye.cast(dir, entry - 5.0).share < 0.02);
    assert!((eye.cast(dir, entry + 5.0).share - 1.0).abs() < 1e-9);
    // Land in the same place as the underside is not covered at all, by a
    // rounding to either side, so the two do not flicker.
    for off in [-0.001, 0.0, 0.001] {
      assert!(eye.cast(dir, entry + off).share < 0.02, "{off}");
    }
    // From there the cloud covers it bit by bit within half a block.
    let mut last = 0.0;
    for step in 0..=12 {
      let share = eye.cast(dir, entry + f64::from(step) * 0.05).share;
      assert!((-1e-9..0.12).contains(&(share - last)), "step {step}");
      last = share;
    }
    assert!((last - 1.0).abs() < 1e-9);
  }

  #[test]
  fn r587_the_haze_is_a_mist_to_pass_and_no_plane() {
    let sky = fair();
    let cell = hazy(&sky);
    let level = Vec3::new(1.0, 0.0, 0.0);
    let shares = |y: f64| -> [f64; 3] {
      let eye = rays(&sky, over(cell, y));
      [
        eye.cast(UP, OPEN).share,
        eye.cast(DOWN, y - 64.0).share,
        eye.cast(level, 10.0).share,
      ]
    };
    // Under it and over it the haze hides a little less than a third.
    let third = haze(cell.0, cell.1) / 3.0;
    let (under, above) = (shares(180.0), shares(204.0));
    assert!((under[0] - third).abs() < 1e-9 && third > 0.3);
    assert!((above[1] - third).abs() < 1e-9);
    assert_eq!([under[1], under[2], above[0], above[2]], [0.0; 4]);
    // On the way through, half is over the eye and half is under it, and
    // no step of a quarter of a block shows.
    let half = 1.0 - (1.0 - third).sqrt();
    let middle = shares(192.0);
    assert!((middle[0] - half).abs() < 1e-9);
    assert!((middle[1] - half).abs() < 1e-9);
    assert!((0.3..0.4).contains(&middle[2]), "a mist about the eye");
    let mut last = under;
    for step in 1..=96 {
      let here = shares(180.0 + f64::from(step) * 0.25);
      for (now, before) in here.iter().zip(last) {
        assert!((now - before).abs() < 0.04, "a jump at step {step}");
      }
      last = here;
    }
  }

  #[test]
  fn r587_the_haze_has_no_edge_at_the_horizon() {
    let sky = fair();
    let cell = hazy(&sky);
    let share = |sky: &CloudSky, y: f64, slope: f64| -> f64 {
      let eye = rays(sky, over(cell, y));
      let dir = Vec3::new(1.0, slope, 0.0).normalized();
      let flat = dir.horizontal_length();
      let reach = (flat, FAR_RAMP.1 / flat);
      eye.with_haze(CloudVeil::CLEAR, dir, reach, sky.mist()).share
    };
    // One row of a frame is a slope of about a thousandth. The haze used to
    // go from 0.45 on one row to nothing on the next.
    for y in [176.0, 184.0, 187.0, 190.0, 195.0, 198.5, 202.0, 210.0] {
      let mut last = share(&sky, y, -0.1);
      for step in -99..=100 {
        let here = share(&sky, y, f64::from(step) * 0.001);
        assert!((here - last).abs() < 0.03, "a line at y {y}, {step}");
        last = here;
      }
    }
    assert!(share(&sky, 184.0, 0.1) > 0.3, "a slope up it is all there");
    // The closed sheet of rain hides the dark undersides to the end.
    assert!(share(&noon((1.0, 0.0)), 184.0, 0.005) > 0.9);
  }

  #[test]
  fn r587_a_dark_cave_up_in_the_clouds_holds_no_mist() {
    let sky = fair();
    let (cell, thick) = (heap(&sky), hazy(&sky));
    let level = Vec3::new(1.0, 0.0, 0.0);
    for (open, share) in [(0.0, 0.0), (0.5, 0.25), (1.0, 0.5)] {
      // Rock 4 blocks away in the middle of a heap.
      let inside = rays(&sky, over(cell, 198.5)).lit(open);
      for dir in [level, UP] {
        let seen = inside.cast(dir, 4.0).share;
        assert!((seen - share).abs() < 1e-9, "{seen} at {open}");
      }
      // The clouds far over a cave are the same through its mouth.
      let under = rays(&sky, over(cell, 152.0));
      assert_eq!(under.lit(open).cast(UP, OPEN), under.cast(UP, OPEN));
      // The haze and the flat patches keep out of the dark too.
      let mist = rays(&sky, over(thick, 192.0)).lit(open);
      assert_eq!(mist.cast(level, 4.0).share > 0.0, open > 0.0);
      let place = over(cell, 188.0);
      let flat = CloudRays::new(CloudMap::title(), &sky, place, false);
      let seen = flat.lit(open).cast(UP, 8.0).share;
      assert_eq!(seen > 0.0, open > 0.0, "{seen} at {open}");
    }
  }

  #[test]
  fn r587_the_sky_closes_bit_by_bit_on_the_way_into_a_cave() {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let at = ChunkPos::new(0, 0);
    let mut chunk = Chunk::new(at, DimensionHeights::OVERWORLD);
    // A roof at y 200 over the west half of the chunk, and one stone.
    for x in 0..8 {
      for z in 0..16 {
        chunk.set_raw(x, 200, z, stone, content);
      }
    }
    chunk.set_raw(12, 195, 8, stone, content);
    let mut world = World::new(1, Rng::new(1), content);
    world.insert_chunk(chunk);
    // The light falls straight down here: none of it has spread yet.
    world.finish_chunk(at);
    let open = |x: f64, y: f64, z: f64| openness(&world, Vec3::new(x, y, z));
    for (x, share) in [
      (4.5, 0.0),
      (7.5, 0.0),
      (7.75, 0.25),
      (8.0, 0.5),
      (8.25, 0.75),
      (8.5, 1.0),
      (11.0, 1.0),
    ] {
      let got = open(x, 195.5, 4.5);
      assert!((got - share).abs() < 1e-9, "{got} at x {x}");
    }
    // A wall beside the eye takes nothing away, nor does the edge of what
    // is loaded, and over the roof and over the world the sky is open.
    for (x, y, z) in [
      (13.1, 195.5, 8.5),
      (15.9, 195.5, 4.5),
      (4.5, 201.6, 4.5),
      (4.5, 330.0, 4.5),
    ] {
      let got = open(x, y, z);
      assert!((got - 1.0).abs() < 1e-9, "{got} at ({x}, {y}, {z})");
    }
    // Right under the roof, and in the rock itself, it is dark.
    assert_eq!(open(4.5, 199.9, 4.5), 0.0);
    assert_eq!(open(4.5, 200.5, 4.5), 0.0);
  }

  #[test]
  fn r587_far_clouds_melt_into_the_sky() {
    assert_eq!(far_share(700.0), 1.0);
    assert!(far_share(1_000.0) > 0.9, "clouds reach 1,000 blocks");
    assert_eq!(far_share(2_000.0), 0.0);
    for ground in 700..2_100 {
      let ground = f64::from(ground);
      let step = far_share(ground) - far_share(ground + 1.0);
      assert!((0.0..0.002).contains(&step), "a ring at {ground}");
    }
    // Under the closed sheet of a storm the sky is hidden overhead, and
    // still 1,000 blocks away, and it is open at the horizon.
    let sky = noon((1.0, 1.0));
    let eye = rays(&sky, Vec3::new(0.0, 100.0, 0.0));
    let share = |degrees: f64| -> f64 {
      let (sin, cos) = degrees.to_radians().sin_cos();
      eye.cast(Vec3::new(cos, sin, 0.0), OPEN).share
    };
    assert!(share(90.0) > 0.9 && share(30.0) > 0.9);
    assert!(share(5.3) > 0.9, "{}", share(5.3));
    assert_eq!(share(1.0), 0.0);
  }

  #[test]
  fn r587_fast_clouds_are_flat_white_patches_at_192() {
    let sky = fair();
    let cell = heap(&sky);
    let flat = |y: f64| {
      CloudRays::new(CloudMap::title(), &sky, over(cell, y), false)
    };
    let white = sky.tone(Direction::Up, MOST_RISE);
    for (y, dir) in [(100.0, UP), (300.0, DOWN)] {
      let veil = flat(y).cast(dir, OPEN);
      let entry = veil.entry.expect("a patch is there");
      assert!((entry - (y - CLOUD_BASE).abs()).abs() < 1e-9);
      assert!((veil.share - 1.0).abs() < 1e-9);
      assert!(alike(veil.colour, white, 1.0), "{:?}", veil.colour);
    }
    // One block before the eye a patch is a twelfth of itself, so an eye
    // that goes through it sees no hard plane.
    let near = flat(191.0).cast(UP, OPEN).share;
    assert!((0.08..0.10).contains(&near), "{near}");
    // The haze is that of the thick clouds.
    let place = over(hazy(&sky), 80.0);
    let fast = CloudRays::new(CloudMap::title(), &sky, place, false);
    assert_eq!(fast.cast(UP, OPEN), rays(&sky, place).cast(UP, OPEN));
  }

  #[test]
  fn r587_the_wind_carries_clouds_and_haze_along() {
    let mut clock = Clock::new();
    clock.set(6_000);
    let ticks = 123_456.0;
    let (calm, windy) =
      (fair(), CloudSky::of(ticks, (0.0, 0.0), &clock, 0.0));
    // An eye that went with the wind sees the sky it saw before.
    let start = over(heap(&calm), 110.0);
    let gone = Vec3::new(0.048 * ticks, 0.0, 0.014 * ticks);
    let (before, after) = (rays(&calm, start), rays(&windy, start + gone));
    for step in 0..60 {
      let turn = f64::from(step);
      let dir = Vec3::new(turn.cos(), 0.1 + turn * 0.02, turn.sin());
      let dir = dir.normalized();
      let (a, b) = (before.cast(dir, OPEN), after.cast(dir, OPEN));
      assert!((a.share - b.share).abs() < 1e-6, "ray {step}");
      assert!(alike(a.colour, b.colour, 1e-3), "ray {step}");
    }
  }

  #[test]
  fn r587_a_frame_in_bands_is_the_frame_in_one() {
    let sky = fair();
    // From high over the clouds, which lie in rows all over the frame.
    let cam = Camera {
      eye: Vec3::new(500.0, 400.0, 500.0),
      yaw: 30.0,
      pitch: 55.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let paint = Rgb::from_hex(0x20_40_60);
    let mut fb = Framebuffer::new(16, 75);
    fb.clear(paint);
    let mut whole = fb.clone();
    let eye = rays(&sky, cam.eye);
    eye.draw(&mut fb, &cam);
    let view = (view_basis(&cam), half_tangents(&cam, 16, 75));
    let band = (&mut whole.color[..], &mut whole.depth[..]);
    eye.draw_rows(0, band, view, (16, 75));
    assert!(fb == whole, "the bands do not fit together");
    let cloudy = |row: &[u32]| row.iter().any(|&c| c != paint.to_u32());
    let rows = fb.color.chunks(16).filter(|row| cloudy(row)).count();
    assert!((30..75).contains(&rows), "{rows} rows with clouds");
    // A frame of no width is nothing to draw.
    eye.draw(&mut Framebuffer::new(0, 4), &cam);
  }

  #[test]
  fn r587_a_frame_has_the_clouds_before_and_behind_the_land() {
    let sky = fair();
    // The eye looks straight up at the heap. The left half of the frame
    // shows land 50 blocks away, before the heap, and the right half the
    // open sky.
    let cam = Camera {
      eye: over(heap(&sky), 100.0),
      yaw: 0.0,
      pitch: -90.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let (paint, side) = (0x20_40_60, 33_usize);
    let mut fb = Framebuffer::new(33, 33);
    fb.clear(Rgb::from_hex(paint));
    for (index, depth) in fb.depth.iter_mut().enumerate() {
      if index % side < side / 2 {
        *depth = 1.0 / 50.0;
      }
    }
    rays(&sky, cam.eye).draw(&mut fb, &cam);
    for (index, &colour) in fb.color.iter().enumerate() {
      if index % side < side / 2 {
        assert_eq!(colour, paint, "the land at {index}");
        assert_eq!(fb.depth[index], 1.0 / 50.0);
      }
    }
    // The middle pixel looks along the camera's own direction: grey cloud,
    // and it counts as there a quarter of a block into the heap.
    let middle = side * (side / 2) + side / 2;
    let seen = Rgb::from_hex(fb.color[middle]);
    assert!(seen.r > 0xB0 && seen.r < 0xD0, "{seen:?}");
    assert!((fb.depth[middle] - 1.0 / 92.25).abs() < 1e-6);
  }

  #[test]
  fn r617_the_sea_of_the_dream_has_no_hole_over_five_seeds() {
    let sea = CloudSky::dream(0.0, false);
    for seed in [1, 7, 616, 2_026, -98_765] {
      let map = CloudMap::of(seed);
      for place in 0..4_096_i32 {
        let (x, z) = (f64::from(place % 64), f64::from(place / 64));
        // The eye of one who stands on the lawn and looks down.
        let eye = Vec3::new(x * 64.0 + 2.0, 214.62, z * 64.0 + 2.0);
        let over = CloudRays::new(&map, &sea, eye, true);
        let share = over.cast(DOWN, OPEN).share;
        assert!(share > 0.999, "a hole at {eye:?} of the seed {seed}");
      }
    }
  }

  #[test]
  fn r617_no_cloud_of_the_sea_reaches_who_stands_on_the_lawn() {
    let sea = CloudSky::dream(0.0, false);
    let most = |y: f64, dir: Vec3| -> f64 {
      let shares = (0..400_i64).map(|cell| {
        rays(&sea, over((cell * 5, cell * 3), y)).cast(dir, OPEN).share
      });
      shares.fold(0.0, f64::max)
    };
    // From the feet up nothing of it is before him, nor beside him.
    let level = Vec3::new(1.0, 0.0, 0.0);
    let up = Vec3::new(0.6, 0.01, -0.8).normalized();
    for y in [213.0, 214.62] {
      for dir in [level, up, UP] {
        assert_eq!(most(y, dir), 0.0, "cloud at {y} along {dir:?}");
      }
    }
    // On the pier, 8 blocks lower, he walks through the tallest ones.
    assert!(most(205.62, level) > 0.9);
  }

  #[test]
  fn r617_a_raised_layer_is_the_layer_as_a_lower_eye_sees_it() {
    let sky = fair();
    let (by, shift) = (64.0, (2_048.0, 1_024.0));
    let cell = heap(&sky);
    // The heap that stood over `cell` now stands over the place that is
    // `shift` away from it, and 64 blocks higher.
    let moved = over(cell, 164.0) + Vec3::new(shift.0, 0.0, shift.1);
    let high = rays(&sky, moved).raised(by, shift);
    let low = rays(&sky, over(cell, 100.0));
    for step in 0..60 {
      let turn = f64::from(step);
      let dir = Vec3::new(turn.cos(), 0.1 + turn * 0.02, turn.sin());
      let dir = dir.normalized();
      assert_eq!(high.cast(dir, OPEN), low.cast(dir, OPEN), "ray {step}");
    }
    let entry = high.cast(UP, OPEN).entry.expect("the heap is overhead");
    assert!((entry - 92.0).abs() < 1e-9, "its underside is at 256");
  }

  #[test]
  fn r617_land_that_has_melted_into_the_sky_hides_no_cloud() {
    let sky = fair();
    // The haze over the eye begins 86 blocks up and the heap 92.
    let plain = rays(&sky, over(heap(&sky), 100.0));
    let dream = plain.melting(Some((28.8, 32.0)));
    let open = dream.cast(UP, OPEN);
    assert!(open.share > 0.9, "a heap is overhead");
    assert_eq!(dream.cast_past(UP, OPEN), open);
    let lands = [(20.0, 0.0), (30.4, 0.5), (32.0, 1.0), (60.0, 1.0)];
    for (land, part) in lands {
      let veil = dream.cast_past(UP, land);
      let gap = veil.share - open.share * part;
      assert!(gap.abs() < 1e-9, "{} at {land} blocks", veil.share);
      for (own, whole) in veil.colour.iter().zip(open.colour) {
        assert!((own - whole * part).abs() < 1e-6, "at {land} blocks");
      }
      // Everywhere else land ends the ray, however far away it is.
      assert_eq!(plain.cast_past(UP, land), CloudVeil::CLEAR);
    }
    // It is measured as the fog is, by the larger of the way over the ground
    // and the height.
    let slant = Vec3::new(0.6, 0.8, 0.0);
    assert!(dream.melted(slant, 39.0) < 1.0);
    assert_eq!(dream.melted(slant, 41.0), 1.0);
    assert_eq!(dream.melted(slant, OPEN), 0.0, "there is no land");
  }

  #[test]
  fn r617_the_two_layers_have_one_order_for_each_eye() {
    // The haze of the upper layer begins at 250. Under it a ray that meets
    // both layers meets the sea first, and from there on it meets it last.
    let sky = fair();
    for (y, overhead) in [
      (100.0, true),
      (205.62, true),
      (249.9, true),
      (250.0, false),
      (260.0, false),
      (300.0, false),
    ] {
      let eye = Vec3::new(0.0, y, 0.0);
      let high = rays(&sky, eye).raised(64.0, (0.0, 0.0));
      assert_eq!(high.is_overhead(), overhead, "an eye at {y}");
    }
  }

  #[test]
  fn r714_by_day_the_clouds_are_those_from_before_the_weather() {
    // The values of the tool that draws the game as it was before R710, in
    // greys: the way, the grey and the share, from under the clouds, from
    // between them and from over them, Fancy and then Fast.
    let clear = SkyLevels::CLEAR;
    let cases = [
      (
        (clear, 6_000, 75.0, true),
        [
          ([-1.0, 0.53, 0.67], 214.586, 1.0),
          ([1.0, 0.12, 0.38], 203.221, 0.885_5),
          ([1.0, 0.3, 0.91], 200.047, 1.0),
          ([1.0, 0.6, 0.98], 73.372, 0.296_63),
        ],
      ),
      (
        (clear, 6_000, 193.0, true),
        [
          ([1.0, 0.02, -0.57], 237.113, 1.0),
          ([-1.0, 0.01, 0.87], 229.769, 1.0),
          ([-1.0, 0.06, 0.41], 230.021, 1.0),
          ([-1.0, 0.05, -0.4], 106.847, 0.431_97),
        ],
      ),
      (
        (clear, 11_200, 240.0, true),
        [
          ([1.0, -0.13, 0.29], 216.75, 1.0),
          ([1.0, -0.17, -0.42], 222.935, 1.0),
          ([-1.0, -0.49, 0.66], 243.398, 1.0),
          ([1.0, -0.22, 0.44], 112.71, 0.455_67),
        ],
      ),
      (
        (clear, 6_000, 75.0, false),
        [
          ([-1.0, 0.56, 0.62], 252.353, 1.0),
          ([-1.0, 0.53, 0.96], 251.799, 1.0),
          ([1.0, 0.13, -0.6], 229.12, 0.902_28),
          ([1.0, 0.54, -0.36], 31.966, 0.129_23),
        ],
      ),
      (
        (clear, 11_200, 240.0, false),
        [
          ([1.0, -0.33, -0.06], 252.181, 1.0),
          ([-1.0, -0.62, 0.88], 254.703, 1.0),
          ([1.0, -0.4, -0.05], 252.387, 1.0),
          ([1.0, -0.22, 0.24], 108.052, 0.436_84),
        ],
      ),
    ];
    for (view, looks) in cases {
      let (mood, _) = hour_of(view.0, view.1, view.2);
      assert!(mood.is_plain(), "at {}", view.1);
      let looks = looks.map(|(way, grey, share)| (way, [grey; 3], share));
      hold(view, &looks, 0.01);
    }
  }

  #[test]
  fn r714_the_clouds_of_an_evening_are_those_of_the_drawing_tool() {
    let clear = SkyLevels::CLEAR;
    hold(
      (clear, 12_300, 90.0, true),
      &[
        ([1.0, 0.52, 0.11], [204.576, 97.913, 182.582], 1.0),
        ([1.0, 0.11, 0.81], [130.337, 61.741, 122.091], 0.673_18),
        ([1.0, 0.3, -0.29], [231.164, 107.165, 173.977], 1.0),
        // Haze with a shaft of light behind it.
        ([-1.0, 0.26, 0.74], [85.575, 46.116, 53.18], 0.375_62),
      ],
      0.01,
    );
    hold(
      (clear, 23_700, 240.0, true),
      &[
        ([-1.0, -0.27, -0.86], [228.201, 130.494, 187.839], 1.0),
        ([1.0, -0.11, -0.45], [193.223, 130.26, 168.58], 1.0),
        ([1.0, -0.26, 0.14], [186.806, 124.107, 166.86], 1.0),
        ([1.0, -0.51, 0.76], [38.285, 24.443, 27.664], 0.170_84),
      ],
      0.01,
    );
    hold(
      (clear, 12_300, 90.0, false),
      &[
        ([-1.0, 0.64, 0.21], [254.937, 152.532, 130.669], 1.0),
        ([-1.0, 0.12, -0.67], [231.789, 133.309, 128.043], 0.944_66),
        ([1.0, 0.09, 0.55], [162.728, 96.967, 86.976], 0.646_41),
        ([1.0, 0.3, 0.58], [92.799, 50.436, 88.381], 0.455_67),
      ],
      0.01,
    );
  }

  #[test]
  fn r714_the_clouds_of_a_shower_are_those_of_the_drawing_tool() {
    hold(
      (SHOWERS, 12_150, 90.0, true),
      &[
        ([1.0, 0.4, 0.92], [149.961, 97.112, 174.71], 1.0),
        ([1.0, 0.65, 0.1], [123.731, 86.598, 164.421], 1.0),
        ([1.0, 0.32, 0.29], [139.423, 93.838, 172.372], 1.0),
        ([-1.0, 0.27, 0.08], [129.297, 80.491, 86.883], 0.573_4),
      ],
      0.01,
    );
    hold(
      (SHOWERS, 12_150, 240.0, true),
      &[
        ([1.0, -0.09, -0.73], [181.673, 101.057, 176.923], 1.0),
        ([1.0, -0.7, 0.28], [229.761, 119.288, 174.107], 1.0),
        ([1.0, -0.57, -0.46], [216.769, 113.129, 177.52], 1.0),
        ([-1.0, -0.15, -0.36], [27.969, 17.509, 16.692], 0.119_17),
      ],
      0.01,
    );
    hold(
      (SHOWERS, 7_000, 90.0, true),
      &[
        ([-1.0, 0.42, 0.18], [95.381, 96.699, 99.071], 1.0),
        ([-1.0, 0.18, 0.13], [102.767, 104.029, 106.3], 1.0),
        ([1.0, 0.27, 0.53], [196.766; 3], 1.0),
        ([1.0, 0.13, -0.62], [74.243; 3], 0.300_15),
      ],
      0.01,
    );
    hold(
      (SHOWERS, 12_150, 90.0, false),
      &[
        ([-1.0, 0.11, -0.02], [182.905, 119.927, 145.379], 0.968_55),
        ([1.0, 0.26, 0.73], [161.651, 106.259, 164.606], 1.0),
        ([-1.0, 0.53, 0.04], [254.984, 166.552, 143.607], 1.0),
        ([-1.0, 0.37, -0.47], [51.72, 31.476, 36.503], 0.232_28),
      ],
      0.01,
    );
    hold(
      (SHOWERS, 12_150, 240.0, false),
      &[
        ([1.0, -0.16, -0.37], [224.759, 144.497, 171.474], 1.0),
        ([1.0, -0.36, -0.01], [219.623, 140.467, 177.385], 1.0),
        ([-1.0, -0.18, 0.37], [236.66, 152.385, 149.809], 1.0),
        ([-1.0, -0.41, 0.77], [20.985, 12.232, 14.353], 0.092),
      ],
      0.01,
    );
    // Half of this evening is the grey of the day, whose colours are whole
    // bytes before the mix, so a channel may round the other way.
    hold(
      (HALF, 12_400, 236.0, true),
      &[
        ([1.0, -0.47, -0.14], [171.981, 127.664, 170.172], 1.0),
        ([-1.0, -0.09, -0.41], [146.324, 106.598, 144.288], 1.0),
        ([-1.0, 0.04, 0.52], [154.131, 115.858, 154.416], 1.0),
        ([-1.0, -0.48, -0.98], [15.438, 10.763, 12.006], 0.076_32),
      ],
      1.5,
    );
  }

  #[test]
  fn r714_a_shaft_shows_through_land_as_far_as_it_has_melted() {
    let (mood, sky) = hour_of(SkyLevels::CLEAR, 12_300, 90.0);
    let title = CloudMap::title();
    let eye = CloudRays::new(title, &sky, eye_at(90.0), true)
      .in_mood(&mood)
      .melting(Some((345.6, 384.0)));
    // Beside the sun there is no cloud, but a shaft of light.
    let dir = Vec3::new(-1.0, 0.15, 0.1).normalized();
    let long = dir.horizontal_length();
    let whole = eye.cast_past(dir, OPEN);
    assert!((whole.share - 0.323_02).abs() < 1e-4, "{whole:?}");
    assert_eq!((whole.entry, whole.half), (None, None), "it has no depth");
    for (away, part) in [
      (200.0, 0.0),
      (345.0, 0.0),
      (355.2, 0.25),
      (364.8, 0.5),
      (384.0, 1.0),
      (500.0, 1.0),
    ] {
      let veil = eye.cast_past(dir, away / long);
      let want = whole.share * part;
      assert!((veil.share - want).abs() < 1e-9, "land at {away}: {veil:?}");
      let colour = whole.colour.map(|channel| channel * part);
      assert!(alike(veil.colour, colour, 1e-6), "land at {away}");
    }
  }

  #[test]
  fn r718_land_in_the_fog_opens_as_the_evening_comes() {
    let (mood, sky) = hour_of(SkyLevels::CLEAR, 12_300, 90.0);
    let evening = mood.twilight.expect("it is evening");
    // Into a cloud, and into a shaft of light beside the sun.
    let looks = [
      Vec3::new(-1.0, 0.15, 0.1).normalized(),
      Vec3::new(-0.6, 0.5, 0.7).normalized(),
    ];
    for level in [1e-6, 0.25, 1.0] {
      let early = SkyMood {
        twilight: Some(TwilightTones { level, ..evening }),
        ..mood
      };
      let bare = CloudRays::new(CloudMap::title(), &sky, eye_at(90.0), true)
        .in_mood(&early);
      assert_eq!(bare.seen_through(), 0.0, "the fog has one colour");
      let eye = bare.melting(Some((345.6, 384.0)));
      assert_eq!(eye.seen_through(), level);
      for dir in looks {
        let long = dir.horizontal_length();
        let half = eye.melted(dir, 364.8 / long);
        assert!((half - 0.5 * level).abs() < 1e-9, "{half} of {level}");
        assert_eq!(eye.melted(dir, 500.0 / long), level);
        // Of what is behind the land, the clouds and the shafts, as much is
        // seen as it has opened, so in the first moment it hides them as it
        // does by day, and in full evening nothing.
        let hidden = bare.cast_past(dir, 500.0 / long);
        let seen = eye.cast_past(dir, 500.0 / long);
        let most = 2.0 * level + 1e-9;
        assert!((seen.share - hidden.share).abs() <= most, "{seen:?}");
        if level == 1.0 {
          assert_eq!(seen, eye.cast_past(dir, OPEN));
        }
      }
    }
  }

  #[test]
  fn r714_a_cloud_lies_over_every_cell_on_which_rain_falls() {
    // All pairs of a strength and a readiness that a cell may have, so this
    // holds for the map of every seed.
    let gathering = SkyLevels {
      rain: 0.3,
      gather: 0.3,
      ..SHOWERS
    };
    let shut = SkyLevels {
      cover: 1.15,
      ..SHOWERS
    };
    for levels in [SHOWERS, HALF, STORM, gathering, shut] {
      let (mood, sky) = hour_of(levels, 9_000, 90.0);
      let shower = mood.shower.expect("the clouds have gathered");
      let title = CloudMap::title();
      let eye =
        CloudRays::new(title, &sky, eye_at(90.0), true).in_mood(&mood);
      let mut wet = 0;
      for ready in 0..=255_u8 {
        if shower.depth(ready) <= FALL_FROM {
          continue;
        }
        wet += 1;
        for value in 0..=255_u8 {
          let rise = eye.rise((value, ready));
          assert!((3.0..=96.0).contains(&rise), "{value} at {ready}");
        }
      }
      assert!(wet > 0, "it rains nowhere at {levels:?}");
    }
  }

  #[test]
  fn r714_no_lump_is_lower_than_a_cell_of_it() {
    let map = CloudMap::title();
    for levels in [SHOWERS, HALF, STORM] {
      let (mood, sky) = hour_of(levels, 9_000, 90.0);
      let eye = CloudRays::new(map, &sky, eye_at(90.0), true).in_mood(&mood);
      let mut higher = 0;
      for index in 0..4_096_i64 {
        let (lx, lz) = (index % 64 * 2, index / 64 * 2);
        let most = eye.rise(map.lump_bytes(lx, lz));
        for cell in 0..64 {
          let (ix, iz) = (lx * 8 + cell % 8, lz * 8 + cell / 8);
          let bytes = map.bytes(ix, iz);
          let rise = eye.rise(bytes);
          assert!(rise <= most, "the cell {ix}, {iz}");
          assert!(rise >= sky.rise(bytes.0), "lower than in clear weather");
          higher += i32::from(rise > MOST_RISE);
        }
      }
      assert!(higher > 1_000, "{higher} towers at {levels:?}");
    }
  }

  #[test]
  fn r714_no_ray_is_given_up_between_the_towers() {
    // Flat rays from under the clouds, from between the towers and from over
    // them. A longer walk would find nothing more.
    let far = SkyLevels {
      cover: 0.9,
      ..STORM
    };
    for levels in [STORM, far] {
      for y in [188.0, 207.0, 240.0, 282.0] {
        let (mood, sky) = hour_of(levels, 9_000, y);
        let eye = CloudRays::new(CloudMap::title(), &sky, eye_at(y), true)
          .in_mood(&mood);
        let toward = if y > CLOUD_BASE { -0.05 } else { 0.05 };
        for k in 0..500_i32 {
          let turn = f64::from(k) * 2.399_963;
          let up = f64::from(k % 41 - 20) * 0.004 + toward;
          let way = Vec3::new(turn.sin(), up, turn.cos()).normalized();
          let flat = way.horizontal_length();
          let reach = (flat, FAR_RAMP.1 / flat);
          let mist = eye.mist(way, flat);
          let veil = eye.heaps(way, reach, mist, MOST_STEPS);
          let longer = eye.heaps(way, reach, mist, 10 * MOST_STEPS);
          assert_eq!(veil, longer, "the ray {k} from {y}");
        }
      }
    }
  }
}
