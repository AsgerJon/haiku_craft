//! Island: paints the land round a point of the dream as a small island that
//! hangs in the air, with the light of the point on it
//! (docs/aether_design.md, 10.3; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_content::{BlockKind, FluidKind, RockKind};
use haiku_core::{mix64, GradientNoise, Rgb, Rng};
use haiku_world::{LandMap, LandTop};

use crate::map_colours::MapColours;
use crate::pack_image::PackImage;
use crate::texture_atlas::TextureAtlas;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the picture in texels, one to a block of the land (APPROX,
/// R619).
const WIDTH: i32 = 2 * REACH + 1;

/// The height of the picture in texels (APPROX, R619): room for the land,
/// for hills and for the earth under it.
const HEIGHT: i32 = 144;

/// How far the map reaches, and the column of the picture that shows the
/// point.
const REACH: i32 = LandMap::REACH;

/// The row of the picture that shows the point when it lies in the layer in
/// the middle of its land (APPROX, R619).
const POINT_ROW: i32 = 72;

/// The rows that so many blocks to the south are lower in the picture, the
/// rows first (APPROX, R619): the land is seen from above and a little from
/// the south.
const SLANT: (i32, i32) = (3, 4);

/// The layers that lift the land by one row (APPROX, R619). The land is
/// flat on purpose: with heights twice as large the hills hide more of it,
/// and he looks for a place that he knows.
const LAYERS_PER_ROW: i32 = 4;

/// The rows that land is lifted by at the least and at the most (APPROX,
/// R619): a mountain stays in the picture, and so does the earth under a
/// valley.
const LIFTS: (i32, i32) = (-6, 12);

/// How far the rim lies from the point, in blocks (APPROX, R619). With its
/// bend it stays on the map, which reaches 64.
const RIM: f64 = 61.0;

/// How far the rim bends in and out, in blocks (APPROX, R619).
const RIM_BEND: f64 = 2.5;

/// The size of the circle of noise that bends the rim, in waves (APPROX,
/// R619): some 19 bends go round the island.
const RIM_WAVES: f64 = 3.0;

/// The seed of the noise of all islands (APPROX, R619). One for all of them:
/// each island has the same outline, and only its land tells it apart.
const NOISE_SEED: u64 = 0x0D3E_A619;

/// The colour that the land fades to, and that of land nobody has seen, the
/// mist of the clouds (APPROX, R619).
const MIST: Rgb = Rgb::from_hex(0xF1F4FD);

/// From how many blocks on the land turns to mist, and how much of it is
/// mist at the rim (APPROX, R619).
const RIM_MIST: (f64, f64) = (52.0, 0.55);

/// Over how many blocks the rim at the back grows clear (APPROX, R619), so
/// that no hard edge stands before the sky.
const BACK_FADE: f64 = 4.0;

/// How much brighter each layer over its neighbours in the west and in the
/// north makes the land, and the most layers that count (APPROX, R619). It
/// is the light of an evening sun in the north west of the picture.
const SLOPE: (f32, i32) = (0.055, 4);

/// How much brighter each row of height makes the land (APPROX, R619).
const HEIGHT_LIGHT: f32 = 0.010;

/// The three grains of the land, one for each column (APPROX, R619): a
/// plain of one block is not one flat colour.
const GRAINS: [f32; 3] = [0.97, 1.00, 1.03];

/// The seed of the grains (APPROX, R619).
const GRAIN_SEED: u64 = 0x6EA1_D5EE_D619;

/// The light on a side of the land, in its first row and in those below
/// (APPROX, R619). Rock that is cut open has its own.
const SIDE_LIGHT: (f32, f32) = (0.72, 0.60);

/// The rows that rock which is cut open stands over the land (APPROX, R619).
const ROCK_ROWS: i32 = 2;

/// The noise of land that nobody has seen, in waves to a block (APPROX,
/// R619): its heaps are some 11 blocks wide.
const CLOUD_WAVES: f64 = 0.09;

/// How much that noise is stretched, so that each height comes up (APPROX,
/// R619).
const CLOUD_STRETCH: f64 = 0.8;

/// The rows that land nobody has seen is high at the most (APPROX, R619).
const CLOUD_ROWS: f64 = 3.0;

/// The share of the mist that the darkest place of such land has (APPROX,
/// R619).
const CLOUD_DARK: f64 = 0.94;

/// The light on the side of land that nobody has seen (APPROX, R619): hardly
/// less than on its top, or it would look like rock.
const CLOUD_SIDE: f32 = 0.96;

/// The rows of earth that hang under the middle of the island (APPROX,
/// R619).
const EARTH_ROWS: f64 = 23.0;

/// How round the earth is (APPROX, R619): at 0.5 its foot is half an
/// ellipse, and above that it is more pointed.
const EARTH_ROUND: f64 = 0.7;

/// The rows by which noise makes the earth longer or shorter at the most
/// (APPROX, R619).
const EARTH_BEND: f64 = 2.0;

/// The noise of the foot of the earth, in waves to a block (APPROX, R619).
const EARTH_WAVES: f64 = 0.15;

/// The row in which the earth has ended (APPROX, R619). Where the south rim
/// lies low the earth is shortened to what is left over it, or it would be
/// cut off in a straight line.
const EARTH_END: i32 = 142;

/// The rows of the side of the ground over the stone (APPROX, R619).
const EARTH_CRUST: i32 = 3;

/// The light on the stone in the first row of the earth, and how much less
/// each row under it has (APPROX, R619).
const STONE_LIGHT: (f32, f32) = (0.62, 0.012);

/// The share of its length from which on the earth fades (APPROX, R619).
const EARTH_FADES: f64 = 0.4;

/// The land over whose highest row the beam begins, in blocks to the west
/// and east of the point, and to the north and south (APPROX, R619). A small
/// house lies in it, and he knows the place by his house.
const HOUSE: (i32, i32) = (4, 8);

/// The layers by which land may lie higher and still be a step of the ground
/// (APPROX, R619). A roof lies more layers over his bed and over the lawn.
const STEP: i32 = 1;

/// How far round the point the land lies whose middle layer is taken for the
/// ground round his house, in blocks to each side (APPROX, R619). A house of
/// 34 by 34 blocks is less than half of it.
const GROUND_REACH: i32 = 24;

/// The rows from the top of the house up to the beam (APPROX, R619).
const BEAM_OVER: i32 = 4;

/// The rows of the beam (APPROX, R619).
const BEAM_ROWS: i32 = 16;

/// The highest row that the beam may have (APPROX, R619).
const BEAM_TOP: i32 = 2;

/// How far the ring of light lies from the point, in blocks (APPROX, R619).
/// It is outside a small house, and it leaves a larger one out.
const RING: (f64, f64) = (11.5, 12.5);

/// How much light the ring has (APPROX, R619).
const RING_SHARE: f32 = 0.5;

/// The row of the star of a point that lies just under the surface (APPROX,
/// R619).
const STAR_ROW: i32 = 124;

/// The blocks of depth that hang the star one row lower (APPROX, R619).
const STAR_BLOCKS: i32 = 6;

/// The rows that the star may hang lower (APPROX, R619).
const STAR_ROWS: i32 = 14;

/// The light of the star, by how many texels it lies aside and over or under
/// the middle (APPROX, R619). It is 5 by 5 texels.
const STAR: [[f32; 3]; 3] =
  [[1.0, 0.85, 0.5], [0.85, 0.35, 0.0], [0.5, 0.0, 0.0]];

/// The texels that the star needs over and under its middle.
const STAR_REACH: i32 = 2;

/// How far the glow round the star reaches, in texels, and its light in the
/// middle (APPROX, R619).
const GLOW: (i32, f32) = (6, 0.5);

/// How far south of the point the dots of light begin, which lead down to
/// the star, in blocks (APPROX, R619): just outside the ring, so that his
/// house has none of them.
const DOTS_FROM: i32 = 13;

/// The rows from one dot of light to the next on the way down to the star
/// (APPROX, R619).
const DOT_ROWS: usize = 3;

/// How much light a dot has (APPROX, R619).
const DOT_SHARE: f32 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One island while it is painted (R619).
///
/// The land is painted slice by slice, each from the south rim to the north
/// one. What lies farther north is painted only where it stands higher in
/// the picture than all before it, so nothing is painted twice, and between
/// the top and the foot of a slice there is no hole.
struct Island<'a> {
  /// The land, or `None` while it has not been read.
  map: Option<&'a LandMap>,
  /// The colour of the light of the point.
  light: Rgb,
  /// The pictures of the blocks.
  atlas: &'a TextureAtlas,
  /// The mean colours of those pictures.
  colours: &'a mut MapColours,
  /// The noise that bends the rim and the foot and heaps up the clouds.
  noise: GradientNoise,
  /// The layer in the middle of the land, which is not lifted.
  middle: i32,
  /// The texels of the picture, row by row, as 0xAARRGGBB. Those that are 0
  /// are holes.
  texels: Vec<u32>,
  /// The columns of his house that lie within the ring of light, which stay
  /// free of it.
  house: HashSet<(i32, i32)>,
  /// The highest row that shows a top of the house or of the land round it.
  roof: i32,
  /// The texels that the ring of light lies on, as slice and row, each
  /// once.
  ring: Vec<(i32, i32)>,
  /// The first row of the earth under the point, and the one after its last.
  earth: (i32, i32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The picture of the land round a point as an island, 129 by 144 texels
/// with holes, one texel to a block. `light` is the colour of the light on
/// the point.
///
/// Without a `map` the whole island is a bank of cloud with its light, and
/// land that the map does not have is cloud too: nothing is made up. The
/// same map gives the same picture each time.
pub(crate) fn island(
  map: Option<&LandMap>,
  light: Rgb,
  atlas: &TextureAtlas,
  colours: &mut MapColours,
) -> PackImage {
  let mut island = Island::new(map, light, atlas, colours);
  for dx in -REACH..=REACH {
    island.paint_slice(dx);
  }
  island.paint_light();
  PackImage::new(WIDTH as u32, HEIGHT as u32, island.texels)
}

/// The same land flat from above, 129 by 129 texels, north at the top: the
/// other way to draw a map, which the owner sees beside the island before he
/// decides (docs/aether_design.md, 15). It has the ring of light alone, and
/// his house stays free of it here too.
pub(crate) fn flat_land(
  map: &LandMap,
  light: Rgb,
  atlas: &TextureAtlas,
  colours: &mut MapColours,
) -> PackImage {
  let mut island = Island::new(Some(map), light, atlas, colours);
  let mut texels = Vec::with_capacity((WIDTH * WIDTH) as usize);
  for dz in -REACH..=REACH {
    for dx in -REACH..=REACH {
      let far = distance(dx, dz);
      if far > f64::from(REACH) {
        texels.push(0);
        continue;
      }
      let [top, _, _] = island.colours_of(dx, dz);
      let ringed = in_ring(far) && !island.house.contains(&(dx, dz));
      let share = if ringed { RING_SHARE } else { 0.0 };
      texels.push(texel(top.lerp(light, share), 1.0));
    }
  }
  PackImage::new(WIDTH as u32, WIDTH as u32, texels)
}

impl<'a> Island<'a> {
  /// The empty picture of the land `map`.
  fn new(
    map: Option<&'a LandMap>,
    light: Rgb,
    atlas: &'a TextureAtlas,
    colours: &'a mut MapColours,
  ) -> Island<'a> {
    let mut island = Island {
      map,
      light,
      atlas,
      colours,
      noise: GradientNoise::new(&mut Rng::new(NOISE_SEED)),
      middle: map.map_or(0, |map| middle_of(map, REACH, |_| true)),
      texels: vec![0; (WIDTH * HEIGHT) as usize],
      house: map.map_or_else(HashSet::new, house_of),
      roof: 0,
      ring: Vec::new(),
      earth: (0, 0),
    };
    // Where higher land in the south hides the house and all round it, the
    // beam stands over the place itself.
    island.roof = island.row(0, 0);
    island
  }

  // ---- heights and rim ----

  /// The land `dx` blocks east and `dz` blocks south of the point, or `None`
  /// for land that nobody has seen.
  fn land(&self, dx: i32, dz: i32) -> Option<LandTop> {
    self.map.and_then(|map| map.top(dx, dz))
  }

  /// The rows that this column is lifted by.
  fn lift(&self, dx: i32, dz: i32) -> i32 {
    match self.land(dx, dz) {
      Some(land) => {
        let lift = lift_of(i32::from(land.y) - self.middle);
        if land.rock {
          (lift + ROCK_ROWS).min(LIFTS.1)
        } else {
          lift
        }
      }
      None => (self.cloud(dx, dz) * CLOUD_ROWS).round() as i32,
    }
  }

  /// The row of the picture that shows the top of this column.
  fn row(&self, dx: i32, dz: i32) -> i32 {
    let (rows, blocks) = SLANT;
    POINT_ROW + (rows * dz).div_euclid(blocks) - self.lift(dx, dz)
  }

  /// How thick the cloud is over land that nobody has seen, from 0 to 1.
  fn cloud(&self, dx: i32, dz: i32) -> f64 {
    // Another part of the noise than the one that bends the rim.
    let (x, z) = (f64::from(dx) * CLOUD_WAVES, f64::from(dz) * CLOUD_WAVES);
    let noise = self.noise.sample2(x - 40.0, z + 40.0);
    (0.5 + CLOUD_STRETCH * noise).clamp(0.0, 1.0)
  }

  /// How far this column lies within the rim, in blocks, or `None` for one
  /// beyond it. More than `BACK_FADE` blocks are not told apart.
  fn within(&self, dx: i32, dz: i32) -> Option<f64> {
    let far = distance(dx, dz);
    if far <= RIM - RIM_BEND - BACK_FADE {
      return Some(BACK_FADE);
    }
    // The bend goes by the direction alone, so the rim is one closed line.
    let (east, south) = (f64::from(dx) / far, f64::from(dz) / far);
    let bend = self.noise.sample2(RIM_WAVES * east, RIM_WAVES * south);
    let within = RIM + RIM_BEND * bend - far;
    (within >= 0.0).then_some(within.min(BACK_FADE))
  }

  // ---- colours ----

  /// The colours of this column without the mist of the rim: of its top, of
  /// the first row of its side, and of the rows below that.
  fn colours_of(&mut self, dx: i32, dz: i32) -> [Rgb; 3] {
    let Some(land) = self.land(dx, dz) else {
      let light = CLOUD_DARK + (1.0 - CLOUD_DARK) * self.cloud(dx, dz);
      let top = MIST.scale(light as f32);
      let side = top.scale(CLOUD_SIDE);
      return [top, side, side];
    };
    let light = self.light_on(dx, dz, &land);
    let at = self.column(dx, dz);
    let (top, side) = self.colours.land(self.atlas, &land, at);
    let top = top.scale(light);
    if land.rock {
      return [top, side, side];
    }
    let (first, below) = SIDE_LIGHT;
    [top, side.scale(first), side.scale(below)]
  }

  /// The light on the top of `land`, which lies in this column: by its
  /// slope, its height and its grain. Lava shines by itself, and a lake has
  /// no slope.
  fn light_on(&self, dx: i32, dz: i32, land: &LandTop) -> f32 {
    let fluid = self.colours.fluid_of(land);
    if fluid == Some(FluidKind::Lava) {
      return 1.0;
    }
    let over = |dx: i32, dz: i32| {
      let beside = self.land(dx, dz).map_or(land.y, |beside| beside.y);
      i32::from(land.y) - i32::from(beside)
    };
    let (each, most) = SLOPE;
    let slope = match fluid {
      Some(_) => 0,
      None => (over(dx - 1, dz) + over(dx, dz - 1)).clamp(-most, most),
    };
    let (x, z) = self.column(dx, dz);
    let key = (u64::from(x as u32) << 32) | u64::from(z as u32);
    let grain = mix64(key ^ GRAIN_SEED) % GRAINS.len() as u64;
    (1.0 + each * slope as f32)
      * (1.0 + HEIGHT_LIGHT * self.lift(dx, dz) as f32)
      * GRAINS[grain as usize]
  }

  /// This column in the world, or round the origin without a map.
  fn column(&self, dx: i32, dz: i32) -> (i32, i32) {
    let (x, z) = self.map.map_or((0, 0), |map| {
      let centre = map.centre();
      (centre.x, centre.z)
    });
    // A point at the end of all numbers is no reason to stop.
    (x.wrapping_add(dx), z.wrapping_add(dz))
  }

  // ---- the land from the south to the north ----

  /// Paints the slice of the island that lies `dx` blocks east of the point,
  /// from the south rim to the north one, and the earth under it.
  fn paint_slice(&mut self, dx: i32) {
    // The highest row painted so far, and the column that it shows.
    let mut high: Option<(i32, i32)> = None;
    for dz in (-REACH..=REACH).rev() {
      let Some(within) = self.within(dx, dz) else {
        continue;
      };
      let row = self.row(dx, dz);
      let far = distance(dx, dz);
      let shown = high.is_none_or(|(high, south)| {
        row < high || (row == high && self.shares_row(dx, dz, south))
      });
      let ringed = in_ring(far) && shown && !self.house.contains(&(dx, dz));
      if ringed && self.ring.last() != Some(&(dx, row)) {
        self.ring.push((dx, row));
      }
      if high.is_some_and(|(high, _)| row >= high) {
        continue;
      }
      let alpha = rim_alpha(dz, far, within);
      let bare = self.colours_of(dx, dz);
      let mist = rim_mist(far);
      let [top, side, below] = bare.map(|colour| colour.lerp(MIST, mist));
      self.put(dx, row, top, alpha);
      for under in row + 1..high.map_or(row, |(high, _)| high) {
        let colour = if under == row + 1 { side } else { below };
        self.put(dx, under, colour, alpha);
      }
      if high.is_none() {
        self.hang_earth((dx, dz), row + 1, [bare[1], bare[2]], alpha);
      }
      // APPROX (R619): a house that goes on in the north is under the beam
      // too, which would else begin on its roof.
      let near = dz.abs() <= HOUSE.1 || self.house.contains(&(dx, dz));
      if dx.abs() <= HOUSE.0 && near {
        self.roof = self.roof.min(row);
      }
      high = Some((row, dz));
    }
  }

  /// Whether the ring of light goes over the row of the column `dz`, though
  /// the column `south` before it has the same row and is seen there.
  ///
  /// Of level land four blocks share three rows, and the ring would have
  /// gaps without it. But where the column before it is higher by more than
  /// a step, or is his house, this one is hidden behind a wall or a roof.
  fn shares_row(&self, dx: i32, dz: i32, south: i32) -> bool {
    if self.house.contains(&(dx, south)) {
      return false;
    }
    let Some(seen) = self.land(dx, south) else {
      return true;
    };
    let layer = i32::from(seen.y);
    self
      .land(dx, dz)
      .is_some_and(|land| layer <= i32::from(land.y) + STEP)
  }

  // ---- the hanging earth ----

  /// Hangs the earth under the column `at` of the south rim, from the row
  /// `first` on. `sides` are the colours of the side of that column, in its
  /// first row and below, and `alpha` is its alpha.
  fn hang_earth(
    &mut self,
    at: (i32, i32),
    first: i32,
    sides: [Rgb; 2],
    alpha: f32,
  ) {
    let (dx, dz) = at;
    let [side, below] = sides;
    // Under a cloud hangs more of the cloud.
    let stone = self.land(dx, dz).is_some().then(|| {
      let roofed = self.map.is_some_and(LandMap::is_roofed);
      let rock = if roofed {
        RockKind::Netherrack
      } else {
        RockKind::Stone
      };
      self.colours.side_of(self.atlas, BlockKind::Rock(rock))
    });
    // It is shortened before its alpha is worked out.
    let length = self.earth_rows(dx).min(EARTH_END - first);
    if dx == 0 {
      self.earth = (first, first + length);
    }
    for row in 0..length {
      let colour = match stone {
        Some(stone) if row >= EARTH_CRUST => {
          let (light, less) = STONE_LIGHT;
          stone.scale(light - less * row as f32)
        }
        _ if row == 0 => side,
        _ => below,
      };
      let faded = earth_fade(row, length);
      let left = 1.0 - faded * faded;
      let colour = colour.lerp(MIST, faded);
      self.put(dx, first + row, colour, alpha * left);
    }
  }

  /// The rows of earth that hang under the slice `dx`, where there is room
  /// for them.
  fn earth_rows(&self, dx: i32) -> i32 {
    let aside = f64::from(dx) / f64::from(REACH);
    let round = (1.0 - aside * aside).powf(EARTH_ROUND);
    let bend = self.noise.sample2(f64::from(dx) * EARTH_WAVES + 40.0, 0.5);
    let rows = (EARTH_ROWS * round + EARTH_BEND * bend).round() as i32;
    rows.max(0)
  }

  // ---- the light ----

  /// Lays the light of the point over the island: the ring round it, and
  /// the beam over it or, for a point deep in the earth, the star under it.
  fn paint_light(&mut self) {
    for (dx, row) in std::mem::take(&mut self.ring) {
      self.shine(dx, row, RING_SHARE);
    }
    let depth = self.map.map_or(0, LandMap::depth_of_point);
    if depth > 0 {
      self.paint_star(depth);
    } else {
      self.paint_beam();
    }
  }

  /// The beam of light over the house, which fades upward.
  fn paint_beam(&mut self) {
    let foot = self.roof - BEAM_OVER;
    for up in 0..BEAM_ROWS.min(foot - BEAM_TOP + 1) {
      let share = 1.0 - up as f32 / BEAM_ROWS as f32;
      self.shine(0, foot - up, share);
      self.shine(-1, foot - up, share / 2.0);
      self.shine(1, foot - up, share / 2.0);
    }
  }

  /// The star of a point that lies `depth` blocks under its land. It hangs
  /// in the earth of the island, the deeper the lower, and a row of dots
  /// leads down to it from the land south of the house and of the ring.
  fn paint_star(&mut self, depth: i32) {
    let deep = STAR_ROW + (depth / STAR_BLOCKS).min(STAR_ROWS);
    // APPROX (R619): where the south rim lies high or low the earth ends
    // sooner or begins later, and the star stays in it.
    let (first, end) = self.earth;
    let row = deep.min(end - 2 * STAR_REACH).max(first + STAR_REACH);
    let from = self.row(0, DOTS_FROM) + DOT_ROWS as i32;
    for dot in (from..row - STAR_REACH).step_by(DOT_ROWS) {
      self.shine(0, dot, DOT_SHARE);
    }
    let (reach, middle) = GLOW;
    for dy in -reach..=reach {
      for dx in -reach..=reach {
        let far = distance(dx, dy) as f32 / (reach + 1) as f32;
        let glow = middle * (1.0 - far).max(0.0).powi(2);
        let star = STAR
          .get(dy.unsigned_abs() as usize)
          .and_then(|line| line.get(dx.unsigned_abs() as usize))
          .copied()
          .unwrap_or(0.0);
        self.shine(dx, row + dy, glow.max(star));
      }
    }
  }

  // ---- texels ----

  /// Paints the texel of the slice `dx` in `row` with `colour`.
  fn put(&mut self, dx: i32, row: i32, colour: Rgb, alpha: f32) {
    self.texels[index(dx, row)] = texel(colour, alpha);
  }

  /// Lays `share` of the light, from 0 to 1, over the texel of the slice
  /// `dx` in `row`, over land as over the sky behind a hole. The glow of a
  /// star low in the earth may reach under the picture.
  fn shine(&mut self, dx: i32, row: i32, share: f32) {
    if row >= HEIGHT || share == 0.0 {
      return;
    }
    let at = index(dx, row);
    let under = self.texels[at];
    let alpha = share + (under >> 24) as f32 / 255.0 * (1.0 - share);
    let colour = Rgb::from_hex(under & 0x00FF_FFFF);
    self.texels[at] = texel(colour.lerp(self.light, share / alpha), alpha);
  }
}

/// The layer in the middle of the land of `map` that lies within `reach`
/// blocks of the point to each side and that `counts`: as much of it lies
/// higher as lies lower. 0 where there is no such land.
fn middle_of(
  map: &LandMap,
  reach: i32,
  counts: fn(&LandTop) -> bool,
) -> i32 {
  let mut layers: Vec<i16> = (-reach..=reach)
    .flat_map(|dz| (-reach..=reach).map(move |dx| (dx, dz)))
    .filter_map(|(dx, dz)| map.top(dx, dz))
    .filter(counts)
    .map(|land| land.y)
    .collect();
  if layers.is_empty() {
    return 0;
  }
  let half = layers.len() / 2;
  i32::from(*layers.select_nth_unstable(half).1)
}

/// The columns of his house, as far as the ring of light reaches (APPROX,
/// R619): the roof over the point and all that is joined to it, where it
/// lies more than a step over the point and over the ground round the house.
/// The ground counts since a bed in a cellar has the lawn over it as well.
///
/// So a hill or a wood is no house unless it touches one, and the ring goes
/// over it. A point deep in the earth has no house here, for what lies over
/// it is mostly a mountain, and rock that is cut open is none either.
fn house_of(map: &LandMap) -> HashSet<(i32, i32)> {
  let mut house = HashSet::new();
  if map.depth_of_point() > 0 {
    return house;
  }
  let ground = middle_of(map, GROUND_REACH, |land| !land.rock);
  let floor = map.centre().y.max(ground).saturating_add(STEP);
  let stands = |dx: i32, dz: i32| {
    distance(dx, dz) <= RING.1
      && map
        .top(dx, dz)
        .is_some_and(|land| !land.rock && i32::from(land.y) > floor)
  };
  let mut next = vec![(0, 0)];
  while let Some((dx, dz)) = next.pop() {
    if stands(dx, dz) && house.insert((dx, dz)) {
      next.extend([(dx - 1, dz), (dx + 1, dz), (dx, dz - 1), (dx, dz + 1)]);
    }
  }
  house
}

/// The rows that land `over` layers over the middle one is lifted by: one
/// for each four layers, to the nearest, so that the small bumps of a plain
/// round the middle layer leave it flat.
fn lift_of(over: i32) -> i32 {
  let near = LAYERS_PER_ROW / 2;
  (over + near).div_euclid(LAYERS_PER_ROW).clamp(LIFTS.0, LIFTS.1)
}

/// How far a column lies from the point, in blocks.
fn distance(dx: i32, dz: i32) -> f64 {
  f64::from(dx * dx + dz * dz).sqrt()
}

/// Whether the ring of light goes over land so many blocks from the point.
fn in_ring(far: f64) -> bool {
  (RING.0..=RING.1).contains(&far)
}

/// How much mist lies over land so many blocks from the point.
fn rim_mist(far: f64) -> f32 {
  let (from, most) = RIM_MIST;
  let near = ((far - from) / (RIM - from)).clamp(0.0, 1.0);
  (most * near) as f32
}

/// The alpha, from 0 to 1, of land `far` blocks from the point and `within`
/// blocks inside the rim. It grows clear toward the rim in the north, less
/// toward the west and the east, and not at all in the southern half, which
/// stands before the earth.
fn rim_alpha(dz: i32, far: f64, within: f64) -> f32 {
  if dz >= 0 {
    return 1.0;
  }
  let north = f64::from(-dz) / far;
  let clear = 1.0 - (within / BACK_FADE).min(1.0);
  (1.0 - north * clear) as f32
}

/// How far the row `row` of earth that is `length` rows long has faded, from
/// 0 to 1. The last row has faded away.
fn earth_fade(row: i32, length: i32) -> f32 {
  let down = f64::from(row + 1) / f64::from(length);
  ((down - EARTH_FADES) / (1.0 - EARTH_FADES)).max(0.0) as f32
}

/// The place among the texels of the slice `dx` in `row`.
///
/// # Panics
///
/// When it lies outside the picture. Land does not: it is painted in the
/// rows 12 to 125, and its earth ends in row `EARTH_END`.
fn index(dx: i32, row: i32) -> usize {
  assert!(
    dx.abs() <= REACH && (0..HEIGHT).contains(&row),
    "slice {dx}, row {row} is outside the picture of an island"
  );
  (row * WIDTH + dx + REACH) as usize
}

/// `colour` with an alpha from 0 to 1, as 0xAARRGGBB. What is quite clear is
/// a hole.
fn texel(colour: Rgb, alpha: f32) -> u32 {
  let alpha = (alpha * 255.0).round() as u32;
  if alpha == 0 {
    0
  } else {
    (alpha << 24) | colour.to_u32()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::land_fixture::{hill_with_house, map_of, Run, BED_IN_HOUSE};
  use haiku_content::{Content, DyeColor};
  use haiku_core::BlockPos;

  /// The light of the tests, that of a bed.
  const LIGHT: Rgb = Rgb::from_hex(0xFFE7A0);

  const GRASS: BlockKind = BlockKind::GrassBlock;
  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);
  const NETHERRACK: BlockKind = BlockKind::Rock(RockKind::Netherrack);

  /// The point of the small lands of the tests, deep under a plain in layer
  /// 70.
  const DEEP: BlockPos = BlockPos::new(200, 22, -90);

  /// The built-in sheet and its colours.
  fn sheet() -> (TextureAtlas, MapColours) {
    let c = Content::get();
    (TextureAtlas::build(c), MapColours::new(c))
  }

  /// Paints all slices of `land` and leaves the light away.
  fn paint_land(land: &mut Island<'_>) {
    for dx in -REACH..=REACH {
      land.paint_slice(dx);
    }
  }

  /// The alpha of the texel of slice `dx` in `row`, 0 to 255.
  fn alpha(texels: &[u32], dx: i32, row: i32) -> u32 {
    texels[index(dx, row)] >> 24
  }

  /// A plain with a bed 48 blocks under it.
  fn over_a_deep_bed(dx: i32, dz: i32) -> Vec<Run> {
    if (dx, dz) != (0, 0) {
      return vec![(70, 70, GRASS)];
    }
    let bed = (DEEP.y, DEEP.y, BlockKind::Bed(DyeColor::Red));
    vec![(20, 21, STONE), bed, (25, 69, STONE), (70, 70, GRASS)]
  }

  /// The column of a lawn in layer 70 on which a house stands. `walls` are
  /// its first and last columns in the west, north, east and south, and its
  /// flat roof lies `over` layers over the lawn.
  fn lawn_with_house(
    (dx, dz): (i32, i32),
    walls: [i32; 4],
    over: i32,
  ) -> Vec<Run> {
    let [west, north, east, south] = walls;
    let mut runs = vec![(70, 70, GRASS)];
    if (west..=east).contains(&dx) && (north..=south).contains(&dz) {
      runs.push((70 + over, 70 + over, STONE));
    }
    runs
  }

  /// The rows in which the slice `dx` shows the house between `walls`, from
  /// the north edge of its roof to the foot of its south wall.
  fn rows_of_house(
    land: &Island<'_>,
    dx: i32,
    walls: [i32; 4],
  ) -> std::ops::Range<i32> {
    let [_, north, _, south] = walls;
    land.row(dx, north)..land.row(dx, south + 1)
  }

  /// Land that jumps up and down by up to 89 layers every five blocks.
  fn wild(dx: i32, dz: i32) -> Vec<Run> {
    let key = ((dx + 64) / 5 * 100 + (dz + 64) / 5) as u64;
    let top = 40 + (mix64(key) % 90) as i32;
    vec![(top, top, GRASS)]
  }

  /// Land of which nobody has seen what lies more than 10 blocks east.
  fn half_seen(dx: i32, dz: i32) -> Vec<Run> {
    if dx > 10 {
      return Vec::new();
    }
    let top = if dx < -20 { 70 + dz.abs() / 2 } else { 70 };
    vec![(top, top, GRASS)]
  }

  #[test]
  fn r619_four_layers_lift_the_land_by_one_row() {
    let lifts = [-2, 0, 1, 2, 5, 6, 24].map(lift_of);
    assert_eq!(lifts, [0, 0, 0, 1, 1, 2, 6]);
    assert_eq!([-3, -6, -7].map(lift_of), [-1, -1, -2]);
    assert_eq!([-900, 900].map(lift_of), [-6, 12], "it stays flat");
  }

  #[test]
  fn r619_the_house_stands_where_the_point_is() {
    let (atlas, mut colours) = sheet();
    let map = hill_with_house();
    let land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    assert_eq!(land.middle, 70, "most of the land is the plain");
    // The roof lies 24 layers over the plain, the lawn before it 19.
    assert_eq!(land.row(0, 0), 72 - 6);
    assert_eq!(land.row(0, 5), 72 + 3 - 6);
    assert_eq!(land.row(0, 6), 72 + 4 - 5);
    assert_eq!(land.row(0, -5), 72 - 4 - 6);
    assert_eq!(land.row(0, 40), 72 + 30, "the plain in the south");
    assert_eq!(land.row(30, -40), 72 - 30, "and in the north");
  }

  #[test]
  fn r619_the_rim_is_bent_and_stays_on_the_map() {
    let (atlas, mut colours) = sheet();
    let land = Island::new(None, LIGHT, &atlas, &mut colours);
    let mut rim = 0;
    for dz in -REACH..=REACH {
      for dx in -REACH..=REACH {
        let far = distance(dx, dz);
        let on_it = land.within(dx, dz).is_some();
        if far <= 58.5 {
          assert!(on_it, "({dx}, {dz})");
        } else if far > 63.5 {
          assert!(!on_it, "({dx}, {dz})");
        } else {
          rim += i32::from(on_it);
        }
      }
    }
    // Of 1,900 columns between the two circles some are land.
    assert!((200..1_700).contains(&rim), "{rim}");
    // At the back it grows clear, in the south and beside it it does not.
    assert_eq!(rim_alpha(-60, 60.0, 4.0), 1.0);
    assert_eq!(rim_alpha(-60, 60.0, 1.0), 0.25);
    assert_eq!(rim_alpha(-60, 60.0, 0.0), 0.0);
    assert_eq!(rim_alpha(0, 60.0, 0.0), 1.0);
    assert_eq!(rim_alpha(60, 60.0, 0.0), 1.0);
    // The mist lies on the last blocks alone.
    let mists = [0.0, 52.0, 61.0, 63.0].map(rim_mist);
    assert_eq!(mists, [0.0, 0.0, 0.55, 0.55]);
  }

  /// What comes out of the hill with the house, one letter for two texels
  /// beside each other in four rows: `.` grass, `~` the lake, `#` the
  /// house, `&` trees, `:` the hanging earth, `o` the ring of light and `|`
  /// the beam.
  ///
  /// ```text
  ///                            .........
  ///                    ..........................
  ///                 .................................
  ///              .......................................
  ///          .......................|.......................
  ///        ........................||.........................
  ///       .........................||..........................
  ///      ..........................||...........................
  ///    ..........................oo.|.o..........................
  ///   .........................ooo#####ooo.................&&&....
  ///   ........................o..######..oo.......................
  ///   ........................o..######..oo........................
  ///  ..........................ooo.....ooo...................&&&...
  ///  ............................oooooo...........................:
  ///  :............................................................:
  ///   :......~~~~~~~~~....................................&&&....:
  ///   ::...~~~~~~~~~~~~~........................................:
  ///    ::.~~~~~~~~~~~~~~.......................................::
  ///     :::~~~~~~~~~~~~~.....................................:::
  ///      ::::~~~~~~~~~~....................................:::::
  ///       ::::::........................................::::::
  ///        ::::::::..................................::::::::
  ///          ::::::::::::.......................:::::::::::
  ///            :::::::::::::::::........::::::::::::::::::
  ///             ::::::::::::::::::::::::::::::::::::::::
  ///               ::::::::::::::::::::::::::::::::::::
  ///                  ::::::::::::::::::::::::::::::
  ///                      :::::::::::::::::::::
  ///                            :::::::::::
  /// ```
  #[test]
  fn r619_no_hole_lies_between_top_and_foot() {
    let (atlas, mut colours) = sheet();
    let maps = [
      ("the hill", Some(hill_with_house())),
      ("wild land", Some(map_of(DEEP, false, wild))),
      ("half seen", Some(map_of(DEEP, false, half_seen))),
      ("no map", None),
    ];
    for (name, map) in &maps {
      let picture = island(map.as_ref(), LIGHT, &atlas, &mut colours);
      assert_eq!((picture.width(), picture.height()), (129, 144));
      let texels = picture.texels();
      for dx in -REACH..=REACH {
        let rows: Vec<i32> =
          (0..HEIGHT).filter(|&row| alpha(texels, dx, row) > 0).collect();
        let (Some(top), Some(foot)) = (rows.first(), rows.last()) else {
          assert!(dx.abs() > 58, "{name}: slice {dx} is empty");
          continue;
        };
        let high = foot - top + 1;
        assert_eq!(rows.len() as i32, high, "{name}: a hole in {dx}");
      }
    }
  }

  #[test]
  fn r619_the_earth_fades_away_over_the_foot_of_the_picture() {
    let (atlas, mut colours) = sheet();
    let sides = [MIST, MIST];
    for lift in LIFTS.0..=LIFTS.1 {
      let mut land = Island::new(None, LIGHT, &atlas, &mut colours);
      for dx in -60..=60_i32 {
        // The south rim lies some 60 blocks from the point.
        let dz = f64::from(60 * 60 - dx * dx).sqrt() as i32;
        let first = POINT_ROW + (3 * dz).div_euclid(4) - lift + 1;
        land.hang_earth((dx, dz), first, sides, 1.0);
        let foot = alpha(&land.texels, dx, HEIGHT - 1);
        assert!(foot < 16, "lift {lift}, slice {dx}: {foot}");
        let down: Vec<u32> =
          (first..HEIGHT).map(|row| alpha(&land.texels, dx, row)).collect();
        assert!(down.windows(2).all(|pair| pair[0] >= pair[1]), "{down:?}");
        assert_eq!(down.last(), Some(&0), "it ends in the picture");
      }
      // However deep the point is, its star hangs in that earth.
      for depth in [13, 48, 90, 5_000] {
        let before = land.texels.clone();
        land.paint_star(depth);
        let lit = 0xFF00_0000 | LIGHT.to_u32();
        let star = (100..HEIGHT)
          .find(|&row| land.texels[index(0, row)] == lit)
          .expect("the star is there");
        let earth = alpha(&before, 0, star);
        assert!(earth > 64, "lift {lift}, depth {depth}: {earth}");
        land.texels = before;
      }
    }
  }

  #[test]
  fn r619_his_house_stays_free_of_the_light() {
    let (atlas, mut colours) = sheet();
    let map = hill_with_house();
    let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    paint_land(&mut land);
    assert_eq!(land.roof, 61, "a step of the hill behind the roof");
    // The roof one block south of the point shares its row and is seen.
    let roof = land.colours_of(0, 1)[0];
    assert_eq!(land.row(0, 1), 66);
    assert_eq!(land.texels[index(0, 66)], texel(roof, 1.0));
    let before = land.texels.clone();
    land.paint_light();
    // The roof is seen in the rows 62 to 69 and the wall under it in 70.
    for dx in -5..=5 {
      for row in 62..=70 {
        let at = index(dx, row);
        assert_eq!(land.texels[at], before[at], "slice {dx}, row {row}");
      }
    }
    // The beam begins 4 rows over it, is 16 rows high and fades.
    let lit = 0xFF00_0000 | LIGHT.to_u32();
    assert_eq!(land.texels[index(0, 57)], lit);
    let changed: Vec<i32> = (0..58)
      .filter(|&row| land.texels[index(0, row)] != before[index(0, row)])
      .collect();
    assert_eq!(changed, (42..=57).collect::<Vec<i32>>());
    assert_ne!(land.texels[index(1, 57)], lit, "half as bright beside it");
    assert_eq!(land.texels[index(2, 57)], before[index(2, 57)]);
    // The ring goes round it, in the south over the slope.
    let (at, grass) = (index(0, 78), index(0, 77));
    let ringed = Rgb::from_hex(before[at] & 0x00FF_FFFF).lerp(LIGHT, 0.5);
    assert_eq!(land.texels[at], texel(ringed, 1.0));
    assert_eq!(land.texels[grass], before[grass]);
  }

  #[test]
  fn r619_a_large_house_stays_free_of_the_light() {
    let (atlas, mut colours) = sheet();
    // The walls, the roof over the lawn, the layer of the bed, and the
    // texels of the ring that are left. The bed stands in the middle of the
    // house, turned both ways, then beside two walls in three corners, and
    // in the cellar. The ring behind the first house would be on its roof,
    // and so would the beam of the fifth.
    let houses = [
      ([-9, -7, 9, 6], 10, 71, 45),
      ([-7, -9, 6, 9], 6, 71, 50),
      ([-2, -2, 16, 11], 4, 71, 48),
      ([-16, -11, 2, 2], 10, 71, 43),
      ([-7, -16, 6, 2], 4, 71, 50),
      ([-2, -2, 16, 11], 4, 66, 48),
    ];
    for (walls, over, bed, ring) in houses {
      let at = BlockPos::new(200, bed, -90);
      let house = |dx, dz| lawn_with_house((dx, dz), walls, over);
      let map = map_of(at, false, house);
      let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
      paint_land(&mut land);
      assert_eq!(land.ring.len(), ring, "{walls:?}: the ring on the lawn");
      let before = land.texels.clone();
      land.paint_light();
      for dx in walls[0]..=walls[2] {
        for row in rows_of_house(&land, dx, walls) {
          let at = index(dx, row);
          let same = land.texels[at] == before[at];
          assert!(same, "{walls:?}, bed {bed}: light in {dx}, {row}");
        }
      }
    }
  }

  #[test]
  fn r619_the_ring_goes_over_a_slope_and_over_a_cellar() {
    let (atlas, mut colours) = sheet();
    // The land falls to the north, lies level and rises to the north. In
    // layer 60 the bed is in a cellar, and all the land lies over his head.
    for (rise, ring) in [(-1, 62), (0, 64), (1, 64)] {
      for bed in [71, 60] {
        let slope = |_: i32, dz: i32| {
          let top = 70 - rise * dz.div_euclid(2);
          vec![(top, top, GRASS)]
        };
        let map = map_of(BlockPos::new(200, bed, -90), false, slope);
        let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
        paint_land(&mut land);
        assert!(land.house.is_empty(), "a hill is no house");
        assert_eq!(land.ring.len(), ring, "rise {rise}, bed {bed}");
        // It is closed: no slice between its ends is without it.
        let slices: HashSet<i32> =
          land.ring.iter().map(|&(dx, _)| dx).collect();
        assert_eq!(slices, (-12..=12).collect::<HashSet<i32>>());
      }
    }
  }

  #[test]
  fn r619_without_land_all_is_cloud() {
    let (atlas, mut colours) = sheet();
    let mut cloud = Island::new(None, LIGHT, &atlas, &mut colours);
    paint_land(&mut cloud);
    let darkest = MIST.scale(0.94 * 0.96 - 0.01);
    let mut seen = 0;
    for &texel in cloud.texels.iter().filter(|&&texel| texel != 0) {
      let colour = Rgb::from_hex(texel & 0x00FF_FFFF);
      let near = |c: u8, dark: u8, mist: u8| (dark..=mist).contains(&c);
      assert!(near(colour.r, darkest.r, MIST.r), "{colour:?}");
      assert!(near(colour.g, darkest.g, MIST.g), "{colour:?}");
      assert!(near(colour.b, darkest.b, MIST.b), "{colour:?}");
      seen += 1;
    }
    assert!(seen > 8_000, "a whole island: {seen}");
    // It has its light, and a map without land is the same.
    let bank = island(None, LIGHT, &atlas, &mut colours);
    let lit = 0xFF00_0000 | LIGHT.to_u32();
    assert!(bank.texels().contains(&lit));
    let empty = LandMap::new(BED_IN_HOUSE, false);
    assert_eq!(island(Some(&empty), LIGHT, &atlas, &mut colours), bank);
  }

  #[test]
  fn r619_the_light_of_a_deep_bed_hangs_in_the_earth() {
    let (atlas, mut colours) = sheet();
    let map = map_of(DEEP, false, over_a_deep_bed);
    assert_eq!(map.depth_of_point(), 48);
    let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    paint_land(&mut land);
    let before = land.texels.clone();
    land.paint_light();
    let changed = |row: i32| {
      let at = index(0, row);
      land.texels[at] != before[at]
    };
    // 48 blocks are 8 rows.
    let lit = 0xFF00_0000 | LIGHT.to_u32();
    assert_eq!(land.texels[index(0, 132)], lit);
    assert!(alpha(&before, 0, 132) > 128, "there is earth");
    assert!((0..63).all(|row| !changed(row)), "there is no beam");
    // The ring lies in row 81, and the dots lead from there to the star.
    let dots = (72..125).filter(|&row| changed(row)).collect::<Vec<i32>>();
    assert_eq!(dots, (81..125).step_by(3).collect::<Vec<i32>>());
  }

  #[test]
  fn r619_the_dots_of_a_deep_bed_begin_south_of_his_house() {
    let (atlas, mut colours) = sheet();
    let houses = [
      ([-4, -4, 4, 4], 4),
      ([-9, -7, 9, 6], 6),
      ([-2, -2, 16, 11], 10),
    ];
    for (walls, over) in houses {
      // Under the lawn is stone, or the bed would not be deep.
      let mine = |dx: i32, dz: i32| {
        let mut runs = lawn_with_house((dx, dz), walls, over);
        if (dx, dz) == (0, 0) {
          runs.push((25, 69, STONE));
        }
        runs
      };
      let map = map_of(DEEP, false, mine);
      assert_eq!(map.depth_of_point(), 48 + over);
      let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
      paint_land(&mut land);
      let before = land.texels.clone();
      land.paint_light();
      for row in rows_of_house(&land, 0, walls) {
        let at = index(0, row);
        assert_eq!(land.texels[at], before[at], "{walls:?}, row {row}");
      }
      let (above, dot) = (index(0, 83), index(0, 84));
      assert_eq!(land.texels[above], before[above], "{walls:?}");
      assert_ne!(land.texels[dot], before[dot], "{walls:?}: the first dot");
    }
  }

  /// A hall of the Nether, 20 blocks wide, in rock.
  fn hall(dx: i32, dz: i32) -> Vec<Run> {
    if dx.abs() <= 10 && dz.abs() <= 10 {
      return vec![(40, 40, NETHERRACK), (60, 126, NETHERRACK)];
    }
    vec![(39, 126, NETHERRACK)]
  }

  #[test]
  fn r619_rock_that_is_cut_open_stands_over_the_hall_and_is_dark() {
    let (atlas, mut colours) = sheet();
    let map = map_of(BlockPos::new(7, 41, 7), true, hall);
    let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    // The cut lies 6 blocks over the point, and most of the land is rock.
    assert_eq!(land.middle, 47);
    assert_eq!((land.lift(0, 0), land.lift(20, 0)), (-2, 2));
    let floor = land.colours_of(3, 3)[0];
    let rock = land.colours_of(20, 0)[0];
    assert!(rock.r < floor.r / 2 + 16, "{rock:?} beside {floor:?}");
    paint_land(&mut land);
    // Netherrack hangs under it, and not stone.
    let (first, end) = land.earth;
    assert!(end - first >= 16, "{first} to {end}");
    let rack = land.colours.side_of(land.atlas, NETHERRACK);
    let light = STONE_LIGHT.0 - STONE_LIGHT.1 * 5.0;
    let under = land.texels[index(0, first + 5)];
    assert_eq!(under, texel(rack.scale(light), 1.0));
  }

  #[test]
  fn r619_a_slope_to_the_evening_sun_is_brighter() {
    let (atlas, mut colours) = sheet();
    let map = hill_with_house();
    let land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    let light = |dx: i32, dz: i32| {
      let top = land.land(dx, dz).expect("there is land");
      land.light_on(dx, dz, &top)
    };
    // The grain changes the light by 3 in 100 at most.
    for (west, east) in [(-15, 15), (-9, 9), (-20, 20)] {
      assert!(light(west, 2) > light(east, 2), "{west} and {east}");
    }
    // The lake is level and lies in the middle layer: only the grain.
    assert!(GRAINS.contains(&light(-38, 30)), "{}", light(-38, 30));
  }

  #[test]
  fn r619_the_same_map_gives_the_same_picture() {
    let (atlas, mut colours) = sheet();
    let map = hill_with_house();
    let first = island(Some(&map), LIGHT, &atlas, &mut colours);
    let again = island(Some(&map), LIGHT, &atlas, &mut colours);
    assert_eq!(first, again);
    let (_, mut fresh) = sheet();
    assert_eq!(first, island(Some(&map), LIGHT, &atlas, &mut fresh));
    // Another place has another picture, and another light too.
    let deep = map_of(DEEP, false, over_a_deep_bed);
    assert_ne!(first, island(Some(&deep), LIGHT, &atlas, &mut colours));
    let anchor = Rgb::from_hex(0xE7A6FF);
    assert_ne!(first, island(Some(&map), anchor, &atlas, &mut colours));
  }

  #[test]
  fn r619_the_flat_map_shows_the_same_land_from_above() {
    let (atlas, mut colours) = sheet();
    let map = hill_with_house();
    let flat = flat_land(&map, LIGHT, &atlas, &mut colours);
    assert_eq!((flat.width(), flat.height()), (129, 129));
    assert_eq!((flat.texel(0, 0), flat.texel(128, 128)), (0, 0));
    let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    let shown = |dx: i32, dz: i32| {
      flat.texel((dx + REACH) as u32, (dz + REACH) as u32)
    };
    for (dx, dz) in [(0, 0), (-38, 30), (52, 4), (0, -64), (64, 0)] {
      let top = land.colours_of(dx, dz)[0];
      assert_eq!(shown(dx, dz), texel(top, 1.0), "({dx}, {dz})");
    }
    let ringed = land.colours_of(12, 0)[0].lerp(LIGHT, RING_SHARE);
    assert_eq!(shown(12, 0), texel(ringed, 1.0));
  }

  #[test]
  fn r619_the_ring_of_the_flat_map_spares_a_large_house_too() {
    let (atlas, mut colours) = sheet();
    let walls = [-2, -2, 16, 11];
    let house = |dx, dz| lawn_with_house((dx, dz), walls, 4);
    let map = map_of(BlockPos::new(200, 71, -90), false, house);
    let flat = flat_land(&map, LIGHT, &atlas, &mut colours);
    let mut land = Island::new(Some(&map), LIGHT, &atlas, &mut colours);
    for (dx, share) in [(12, 0.0), (-12, RING_SHARE)] {
      let shown = flat.texel((dx + REACH) as u32, REACH as u32);
      let top = land.colours_of(dx, 0)[0].lerp(LIGHT, share);
      assert_eq!(shown, texel(top, 1.0), "{dx} blocks east");
    }
  }
}
