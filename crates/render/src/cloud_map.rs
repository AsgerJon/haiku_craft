//! CloudMap: where the cumulus clouds and the haze of a world lie (R587).
//!
//! The map is worked out once for a world, from its seed, while the world
//! loads (`CloudStore`, R710). It is a square of 4,096 blocks a side that
//! repeats without a seam, and it holds three tables: the strength of the
//! cumulus clouds and how ready each is to rain, the most of both in each
//! lump of 8 by 8 cells, over which a ray may step at once, and the haze.
//! `CloudSky` says what the weather makes of a strength, and moves the map
//! with the wind. Both ways of drawing read the same tables.
//!
//! Everything about the look of the clouds is our own design (APPROX,
//! R587): the documents give the layer and its colours only (Spec 1.8.1
//! (L317), 13.1.5 (L6032)).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::OnceLock;

use haiku_core::{mix64, RingNoise, Rng};
use haiku_world::{
  ShowerField, CLOUD_CELL_BLOCKS, CLOUD_MAP_CELLS, CLOUD_SALT,
  CLOUD_WIDE_WAVES,
};

use crate::cloud_puff::{CloudPuff, MOST_RISE, STRENGTH_FLOOR};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of a cell of the cumulus clouds in blocks: the clouds are
/// built of blocks, as the world is, and of larger ones (APPROX, R587). The
/// rules of the world count in the same cells (R710).
pub(crate) const CELL_BLOCKS: f64 = CLOUD_CELL_BLOCKS;

/// The cells along a side of the map, a power of two (APPROX, R587).
pub(crate) const MAP_CELLS: usize = CLOUD_MAP_CELLS;

/// The cells along a side of a lump, a power of two (APPROX, R587).
pub(crate) const LUMP_CELLS: i64 = 8;

/// The lumps along a side of the map, which follows from the two above.
pub(crate) const MAP_LUMPS: usize = MAP_CELLS / LUMP_CELLS as usize;

/// The width of a cell of the haze in blocks. The haze is read between
/// the cells, so none of them shows (APPROX, R587).
pub(crate) const HAZE_BLOCKS: f64 = 16.0;

/// The cells of the haze along a side of the map, a power of two, which
/// follows from the widths above.
pub(crate) const HAZE_CELLS: usize = 256;

/// The width of the map in blocks, after which the sky repeats: 4,096.
pub(crate) const MAP_BLOCKS: f64 = MAP_CELLS as f64 * CELL_BLOCKS;

/// The largest value of a table (structural, R123).
const TABLE_MOST: f64 = 255.0;

/// The seed of the sky of the title screen (own value, R587).
const TITLE_SEED: i64 = 587;

/// The waves of the middle noise, some 240 blocks each, which draws the
/// haze out into sheets (APPROX, R587).
const MIDDLE_WAVES: usize = 17;

/// The waves of the noise that bends the outlines, 64 blocks each
/// (APPROX, R587).
const BEND_WAVES: usize = 64;

/// The waves of the noise that rain fills the gaps by, some 190 blocks
/// each (APPROX, R587).
const RAIN_WAVES: usize = 22;

/// How far the bending noise moves an outline, in blocks (APPROX, R587).
const BEND_BLOCKS: f64 = 8.0;

/// The places a cumulus may stand along a side of the map (APPROX, R587).
const SITES: u32 = 32;

/// The width in blocks of the square that holds one such place.
const SITE_BLOCKS: f64 = MAP_BLOCKS / SITES as f64;

/// The share of the places that hold a cumulus where the wide noise is 0,
/// and how much a noise of 1 adds to it (APPROX, R587).
const SITE_SHARE: (f64, f64) = (0.62, 1.2);

/// The reach of the smallest and of the largest cumulus from its middle,
/// in blocks (APPROX, R587).
const HEAP_REACH: (f64, f64) = (27.0, 66.0);

/// The height of the middle of the smallest and of the largest cumulus,
/// in blocks (APPROX, R587).
const HEAP_RISE: (f64, f64) = (8.0, 16.0);

/// The reach of the middle puff as a share of that of its cumulus
/// (APPROX, R587).
const CORE_REACH: f64 = 0.62;

/// The fewest lobes around the middle, and how many more there may be
/// (APPROX, R587).
const LOBES: (u32, u32) = (4, 4);

/// How far from the middle a lobe may stand along the wind and across it,
/// as a share of the reach (APPROX, R587).
const LOBE_PLACE: (f64, f64) = (0.85, 0.6);

/// The nearest a lobe comes to the middle, squared, as a share of the
/// farthest (APPROX, R587).
const LOBE_NEAREST: f64 = 0.25;

/// The reach of a lobe as a share of that of its cumulus (APPROX, R587).
const LOBE_REACH: (f64, f64) = (0.30, 0.52);

/// The height of a lobe as a share of that of its cumulus (APPROX, R587).
const LOBE_RISE: (f64, f64) = (0.5, 0.85);

/// The fewest knobs a cumulus is given, and how many more there may be
/// (APPROX, R587).
const KNOBS: (u32, u32) = (6, 5);

/// How far from the middle a knob may stand along the wind and across it,
/// as a share of the reach (APPROX, R587).
const KNOB_PLACE: (f64, f64) = (1.05, 0.8);

/// The reach of a knob in blocks (APPROX, R587).
const KNOB_REACH: (f64, f64) = (9.0, 18.0);

/// How far a knob stands out of the cloud under it, in blocks (APPROX,
/// R587).
const KNOB_RISE: (f64, f64) = (2.0, 6.0);

/// The least strength of the cloud that a knob is put on, that of 3
/// blocks: none stands apart from its cumulus (APPROX, R587).
const KNOB_GROUND: f64 = 0.0225;

/// The strength of the sky between the clouds where the rain noise is 0,
/// and how much a noise of 1 adds to it (APPROX, R587).
const GAP_STRENGTH: (f64, f64) = (-0.42, 0.6);

/// The most strength of the sky between the clouds: under 0, so that it
/// holds no cloud until it rains (APPROX, R587).
const GAP_MOST: f64 = -0.08;

/// How much the middle noise adds to the wide one for the haze (APPROX,
/// R587).
const HAZE_MIDDLE: f64 = 0.45;

/// The noise at which the haze begins, and that at which it is thickest
/// (APPROX, R587).
const HAZE_RAMP: (f64, f64) = (-0.12, 0.36);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clouds and the haze of one world, as tables that repeat (R587).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CloudMap {
  /// The seed of the world the map was made for.
  seed: i64,
  /// The strength of each cell, 0 for `STRENGTH_FLOOR` and 255 for 1, and
  /// how ready it is to rain (`ShowerField::ready`, R710), row by row from
  /// the north.
  cells: Vec<[u8; 2]>,
  /// The most of each of the two in each lump, row by row from the north.
  /// They may be those of two cells: both only ever raise a cloud, so
  /// together they bound the lump.
  lumps: Vec<[u8; 2]>,
  /// The haze over the middle of each cell of the haze, row by row from
  /// the north, 0 for none and 255 for the thickest.
  haze: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudMap {
  /// The map of the world with the seed `seed`.
  pub(crate) fn of(seed: i64) -> CloudMap {
    let mut rng = Rng::new(mix64(seed as u64 ^ CLOUD_SALT));
    // The wide noise gathers the clouds into fields with open sky between
    // them, and lays the haze about them.
    let wide = RingNoise::new(&mut rng, CLOUD_WIDE_WAVES);
    let middle = RingNoise::new(&mut rng, MIDDLE_WAVES);
    let bend_x = RingNoise::new(&mut rng, BEND_WAVES);
    let bend_z = RingNoise::new(&mut rng, BEND_WAVES);
    let rain = RingNoise::new(&mut rng, RAIN_WAVES);
    let puffs = puffs_of(&mut rng, &wide);
    let field = strength_field(&puffs, (&bend_x, &bend_z), &rain);
    let raw: Vec<u8> = field.into_iter().map(table_value).collect();
    let cells = with_readiness(&closed(&raw), &ShowerField::of(seed));
    let mut haze = Vec::with_capacity(HAZE_CELLS * HAZE_CELLS);
    for iz in 0..HAZE_CELLS {
      for ix in 0..HAZE_CELLS {
        let x = (ix as f64 + 0.5) / HAZE_CELLS as f64;
        let z = (iz as f64 + 0.5) / HAZE_CELLS as f64;
        let noise = wide.sample(x, z) + HAZE_MIDDLE * middle.sample(x, z);
        let share = smooth_step(HAZE_RAMP, noise);
        haze.push((share * TABLE_MOST).round() as u8);
      }
    }
    CloudMap {
      seed,
      lumps: lumps_of(&cells),
      cells,
      haze,
    }
  }

  /// The map of the sky behind the title screen, made at the first call.
  pub(crate) fn title() -> &'static CloudMap {
    static TITLE: OnceLock<CloudMap> = OnceLock::new();
    TITLE.get_or_init(|| CloudMap::of(TITLE_SEED))
  }

  /// The seed of the world the map was made for.
  pub(crate) fn seed(&self) -> i64 {
    self.seed
  }

  /// The table value of the cell `(ix, iz)`: its strength. Any cell may be
  /// asked for, since the map repeats. The tests alone ask for it without
  /// the readiness (R714).
  #[cfg(test)]
  pub(crate) fn cell(&self, ix: i64, iz: i64) -> u8 {
    self.bytes(ix, iz).0
  }

  /// The largest table value of the cells of the lump `(ix, iz)`, any
  /// lump, since the map repeats. For the tests, as `cell`.
  #[cfg(test)]
  pub(crate) fn lump(&self, ix: i64, iz: i64) -> u8 {
    self.lump_bytes(ix, iz).0
  }

  /// The strength of the cell `(ix, iz)` and how ready it is to rain, any
  /// cell (`cloud_bytes` in the shader, R710).
  pub(crate) fn bytes(&self, ix: i64, iz: i64) -> (u8, u8) {
    self.cells[wrapped(ix, iz, MAP_CELLS)].into()
  }

  /// The most of each of the two in the lump `(ix, iz)`, any lump (R710).
  pub(crate) fn lump_bytes(&self, ix: i64, iz: i64) -> (u8, u8) {
    self.lumps[wrapped(ix, iz, MAP_LUMPS)].into()
  }

  /// The tables as the GPU holds them, each with the cells along its side:
  /// the cells and the lumps with two bytes each, the strength and the
  /// readiness (R710), and the haze with one.
  pub(crate) fn tables(&self) -> [(&[u8], usize); 3] {
    [
      (self.cells.as_flattened(), MAP_CELLS),
      (self.lumps.as_flattened(), MAP_LUMPS),
      (&self.haze, HAZE_CELLS),
    ]
  }

  /// How thick the haze is over the place `(x, z)` of the map in blocks,
  /// from 0 to 1: the values of the four nearest cells, mixed by their
  /// distance, so that no cell of the haze shows.
  pub(crate) fn haze(&self, x: f64, z: f64) -> f64 {
    let (across, down) = (x / HAZE_BLOCKS - 0.5, z / HAZE_BLOCKS - 0.5);
    let (ix, iz) = (across.floor() as i64, down.floor() as i64);
    let (u, w) = (across - across.floor(), down - down.floor());
    let at = |dx: i64, dz: i64| -> f64 {
      f64::from(self.haze[wrapped(ix + dx, iz + dz, HAZE_CELLS)])
    };
    let north = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let south = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    (north + (south - north) * w) / TABLE_MOST
  }
}

/// The strength that the table value `value` stands for.
pub(crate) fn strength_of(value: u8) -> f64 {
  STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * f64::from(value) / TABLE_MOST
}

/// The smooth step of `value` over `ramp`: 0 before its start and 1 past
/// its end, with no crease at either.
pub(crate) fn smooth_step(ramp: (f64, f64), value: f64) -> f64 {
  let t = ((value - ramp.0) / (ramp.1 - ramp.0)).clamp(0.0, 1.0);
  t * t * (3.0 - 2.0 * t)
}

/// The index of the cell `(ix, iz)` in a table of `side` by `side` cells
/// that repeats. `side` is a power of two.
fn wrapped(ix: i64, iz: i64, side: usize) -> usize {
  let mask = side as i64 - 1;
  (iz & mask) as usize * side + (ix & mask) as usize
}

/// The value `share` of the way from the first of `span` to the second.
fn between(span: (f64, f64), share: f64) -> f64 {
  span.0 + (span.1 - span.0) * share
}

/// The table value of the strength `strength`.
fn table_value(strength: f64) -> u8 {
  let share = (strength.clamp(STRENGTH_FLOOR, 1.0) - STRENGTH_FLOOR)
    / (1.0 - STRENGTH_FLOOR);
  (share * TABLE_MOST).round() as u8
}

/// `cells` with every hole and cleft closed that is narrower than three
/// cells, at every strength: where two puffs almost meet, a lone cell of
/// sky would show in the middle of a cloud.
fn closed(cells: &[u8]) -> Vec<u8> {
  around(&around(cells, u8::max), u8::min)
}

/// What `pick` takes of each cell of `cells` and its eight neighbours, on
/// the map that repeats: first along the rows, then along the columns.
fn around(cells: &[u8], pick: fn(u8, u8) -> u8) -> Vec<u8> {
  let along = |from: &[u8], dx: i64, dz: i64| -> Vec<u8> {
    let mut out = Vec::with_capacity(from.len());
    for (index, &own) in from.iter().enumerate() {
      let ix = (index % MAP_CELLS) as i64;
      let iz = (index / MAP_CELLS) as i64;
      let before = from[wrapped(ix - dx, iz - dz, MAP_CELLS)];
      let after = from[wrapped(ix + dx, iz + dz, MAP_CELLS)];
      out.push(pick(pick(before, own), after));
    }
    out
  };
  along(&along(cells, 1, 0), 0, 1)
}

/// Each of `strengths`, the cells of a map row by row, with how ready the
/// cell is to rain in the field `showers`: the same numbers that the rules
/// of the world ask for (R710).
fn with_readiness(strengths: &[u8], showers: &ShowerField) -> Vec<[u8; 2]> {
  let cells = strengths.iter().enumerate();
  cells
    .map(|(index, &strength)| {
      let (ix, iz) = (index % MAP_CELLS, index / MAP_CELLS);
      [strength, showers.ready(ix as i64, iz as i64)]
    })
    .collect()
}

/// The most of each of the two values in each lump of `cells`.
fn lumps_of(cells: &[[u8; 2]]) -> Vec<[u8; 2]> {
  let side = LUMP_CELLS as usize;
  let mut lumps = vec![[0_u8; 2]; MAP_LUMPS * MAP_LUMPS];
  for (index, cell) in cells.iter().enumerate() {
    let (ix, iz) = (index % MAP_CELLS, index / MAP_CELLS);
    let lump = &mut lumps[iz / side * MAP_LUMPS + ix / side];
    for (most, &value) in lump.iter_mut().zip(cell) {
      *most = (*most).max(value);
    }
  }
  lumps
}

/// The puffs of every cumulus of a map whose wide noise is `wide`.
///
/// Each square of `SITE_BLOCKS` holds one place, anywhere in it, and a
/// cumulus stands there more often where the noise is high, so that the
/// clouds come in fields and neighbours grow into groups.
fn puffs_of(rng: &mut Rng, wide: &RingNoise) -> Vec<CloudPuff> {
  let mut puffs = Vec::new();
  for sz in 0..SITES {
    for sx in 0..SITES {
      let x = (f64::from(sx) + rng.next_f64()) * SITE_BLOCKS;
      let z = (f64::from(sz) + rng.next_f64()) * SITE_BLOCKS;
      let luck = rng.next_f64();
      let size = rng.next_f64();
      let noise = wide.sample(x / MAP_BLOCKS, z / MAP_BLOCKS);
      if luck < SITE_SHARE.0 + SITE_SHARE.1 * noise {
        puffs.extend(heap_of(rng, (x, z), size));
      }
    }
  }
  puffs
}

/// The puffs of one cumulus with its middle at `middle`, of the size
/// `size` from 0 to 1: a wide one in the middle, lobes around it, which
/// make the outline bulge, and small knobs, which stand out of the top.
fn heap_of(
  rng: &mut Rng,
  middle: (f64, f64),
  size: f64,
) -> Vec<CloudPuff> {
  let reach = between(HEAP_REACH, size);
  let rise = between(HEAP_RISE, size);
  let mut heap = vec![CloudPuff::new(middle, reach * CORE_REACH, rise)];
  for _ in 0..LOBES.0 + rng.below(LOBES.1) {
    let (a, b) = in_ring(rng, LOBE_NEAREST);
    let place = (
      middle.0 + a * reach * LOBE_PLACE.0,
      middle.1 + b * reach * LOBE_PLACE.1,
    );
    let wide = reach * between(LOBE_REACH, rng.next_f64());
    let high = rise * between(LOBE_RISE, rng.next_f64());
    heap.push(CloudPuff::new(place, wide, high));
  }
  let body = heap.clone();
  for _ in 0..KNOBS.0 + rng.below(KNOBS.1) {
    let (a, b) = in_ring(rng, 0.0);
    let place = (
      middle.0 + a * reach * KNOB_PLACE.0,
      middle.1 + b * reach * KNOB_PLACE.1,
    );
    let wide = between(KNOB_REACH, rng.next_f64());
    let more = between(KNOB_RISE, rng.next_f64());
    let ground = body
      .iter()
      .map(|puff| puff.strength(place.0 - puff.x, place.1 - puff.z))
      .fold(STRENGTH_FLOOR, f64::max);
    if ground > KNOB_GROUND {
      let high = (ground.sqrt() * MOST_RISE + more).min(MOST_RISE);
      heap.push(CloudPuff::new(place, wide, high));
    }
  }
  heap
}

/// A place in the circle of radius 1, drawn evenly, whose squared
/// distance from the middle is at least `nearest`.
fn in_ring(rng: &mut Rng, nearest: f64) -> (f64, f64) {
  loop {
    let a = rng.next_f64() * 2.0 - 1.0;
    let b = rng.next_f64() * 2.0 - 1.0;
    if (nearest..=1.0).contains(&(a * a + b * b)) {
      return (a, b);
    }
  }
}

/// The strength of every cell of the map, row by row: the strongest puff
/// there, or the sky between the clouds, which the `rain` noise gives.
///
/// The cells look for the puffs from a place that the two noises of
/// `bend` move a little, so that no outline is made of circles.
fn strength_field(
  puffs: &[CloudPuff],
  bend: (&RingNoise, &RingNoise),
  rain: &RingNoise,
) -> Vec<f64> {
  let mut field = Vec::with_capacity(MAP_CELLS * MAP_CELLS);
  let mut places = Vec::with_capacity(MAP_CELLS * MAP_CELLS);
  for iz in 0..MAP_CELLS {
    for ix in 0..MAP_CELLS {
      let x = (ix as f64 + 0.5) / MAP_CELLS as f64;
      let z = (iz as f64 + 0.5) / MAP_CELLS as f64;
      places.push((
        x * MAP_BLOCKS + BEND_BLOCKS * bend.0.sample(x, z),
        z * MAP_BLOCKS + BEND_BLOCKS * bend.1.sample(x, z),
      ));
      let gap = GAP_STRENGTH.0 + GAP_STRENGTH.1 * rain.sample(x, z);
      field.push(gap.clamp(STRENGTH_FLOOR, GAP_MOST));
    }
  }
  for puff in puffs {
    let reach = puff.far_reach() + BEND_BLOCKS;
    let first = |middle: f64| ((middle - reach) / CELL_BLOCKS) as i64 - 1;
    let last = |middle: f64| ((middle + reach) / CELL_BLOCKS) as i64 + 1;
    for iz in first(puff.z)..=last(puff.z) {
      for ix in first(puff.x)..=last(puff.x) {
        let index = wrapped(ix, iz, MAP_CELLS);
        let (x, z) = places[index];
        let own = puff.strength(shortest(x - puff.x), shortest(z - puff.z));
        field[index] = field[index].max(own);
      }
    }
  }
  field
}

/// The way `along` one side of the map, in blocks, taken the short way
/// round, since the map repeats: half the map at the most.
fn shortest(along: f64) -> f64 {
  along - MAP_BLOCKS * (along / MAP_BLOCKS + 0.5).floor()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The height in blocks of the cloud of a cell in clear weather, 0 for
  /// none.
  fn fair_rise(value: u8) -> f64 {
    let strength = strength_of(value);
    if strength <= 0.0 {
      return 0.0;
    }
    (strength.sqrt() * MOST_RISE).round().max(3.0)
  }

  /// The bodies of the cells of `map` for which `cloud` holds, each as the
  /// heights of its cells and its width in blocks, the larger of the two
  /// ways. Cells belong together when they share a side.
  fn bodies(
    map: &CloudMap,
    cloud: fn(u8) -> bool,
  ) -> Vec<(Vec<f64>, f64)> {
    let mut seen = vec![false; MAP_CELLS * MAP_CELLS];
    let mut out = Vec::new();
    for index in 0..seen.len() {
      if seen[index] || !cloud(map.cells[index][0]) {
        continue;
      }
      let first = ((index % MAP_CELLS) as i64, (index / MAP_CELLS) as i64);
      let (mut low, mut high) = (first, first);
      let mut heights = Vec::new();
      let mut open = vec![first];
      seen[index] = true;
      while let Some((ix, iz)) = open.pop() {
        heights.push(fair_rise(map.cell(ix, iz)));
        low = (low.0.min(ix), low.1.min(iz));
        high = (high.0.max(ix), high.1.max(iz));
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
          let next = (ix + dx, iz + dz);
          let at = wrapped(next.0, next.1, MAP_CELLS);
          if !seen[at] && cloud(map.cells[at][0]) {
            seen[at] = true;
            open.push(next);
          }
        }
      }
      let cells = (high.0 - low.0).max(high.1 - low.1) + 1;
      out.push((heights, cells as f64 * CELL_BLOCKS));
    }
    out
  }

  #[test]
  fn r587_the_clouds_are_bodies_with_clear_sky_between_them() {
    for seed in [1, 2_026] {
      let map = CloudMap::of(seed);
      let clouds = bodies(&map, |value| fair_rise(value) > 0.0);
      let cells: usize = clouds.iter().map(|(cells, _)| cells.len()).sum();
      let share = cells as f64 / (MAP_CELLS * MAP_CELLS) as f64;
      assert!((0.17..0.23).contains(&share), "a fifth, got {share}");
      // No cloud is a single cell, nor a few: the smallest is a heap of
      // 50 blocks across.
      for (heights, width) in &clouds {
        assert!(heights.len() >= 90, "a cloud of {} cells", heights.len());
        assert!(*width >= 48.0, "a cloud {width} blocks wide");
      }
      // Three in four are single heaps, and the others are groups.
      let single = clouds
        .iter()
        .filter(|(_, width)| (48.0..=150.0).contains(width))
        .count();
      assert!(single * 4 >= clouds.len() * 3, "{single} single heaps");
      assert!(single < clouds.len(), "no cloud is a group");
      // The sky between them is one, but for a few holes, and no hole is
      // a lone cell.
      let gaps = bodies(&map, |value| fair_rise(value) == 0.0);
      assert!(gaps.len() < 20, "{} pieces of sky", gaps.len());
      assert!(gaps.iter().all(|(cells, _)| cells.len() >= 9));
    }
  }

  #[test]
  fn r587_a_cloud_is_a_heap_and_not_a_cone_nor_a_slab() {
    let clouds =
      bodies(CloudMap::title(), |value| fair_rise(value) > 0.0);
    let mut fullness = 0.0;
    for (heights, _) in &clouds {
      let most = heights.iter().copied().fold(0.0, f64::max);
      assert!((6.0..=MOST_RISE).contains(&most), "{most} blocks high");
      let mean = heights.iter().sum::<f64>() / heights.len() as f64;
      fullness += mean / most;
    }
    // A cone fills a third of the box around it, a half ball two thirds,
    // and a slab all of it. Lobes and knobs on a half ball make it less.
    let fullness = fullness / clouds.len() as f64;
    assert!((0.45..0.67).contains(&fullness), "filled to {fullness}");
  }

  #[test]
  fn r587_the_map_repeats_without_a_seam() {
    let map = CloudMap::title();
    let side = MAP_CELLS as i64;
    let jump = |a: u8, b: u8| a.abs_diff(b);
    let (mut inner, mut edge) = (0, 0);
    for k in 0..side {
      assert_eq!(map.cell(k, 7), map.cell(k - side, 7 + 3 * side));
      edge = edge.max(jump(map.cell(-1, k), map.cell(0, k)));
      edge = edge.max(jump(map.cell(k, side - 1), map.cell(k, side)));
      inner = inner.max(jump(map.cell(300, k), map.cell(301, k)));
      inner = inner.max(jump(map.cell(k, 700), map.cell(k, 701)));
    }
    assert!(edge <= 60, "a step of {edge} over the edge");
    assert!(inner > 0, "the clouds are flat");
    for k in 0..200 {
      let z = f64::from(k) * 20.48;
      let (east, west) = (map.haze(-0.01, z), map.haze(0.01, z));
      assert!((east - west).abs() < 0.001, "the haze has an edge at {z}");
      let round = map.haze(100.0 + MAP_BLOCKS, z - MAP_BLOCKS);
      assert!((round - map.haze(100.0, z)).abs() < 1e-9);
    }
  }

  #[test]
  fn r587_the_haze_lies_in_wide_sheets_with_no_edge() {
    let map = CloudMap::title();
    let (mut sum, mut none, mut most) = (0.0, 0, 0.0_f64);
    let mut last = map.haze(0.0, 1_000.0);
    for x in 0..4_096_i32 {
      let here = map.haze(f64::from(x), 1_000.0);
      assert!((0.0..=1.0).contains(&here));
      // At the most a sixtieth of the haze is gained in one block.
      assert!((here - last).abs() < 1.0 / 60.0, "an edge at {x}");
      sum += here;
      none += i32::from(here == 0.0);
      most = most.max(here);
      last = here;
    }
    let mean = sum / 4_096.0;
    assert!((0.1..0.6).contains(&mean), "the mean is {mean}");
    assert!(none > 400, "{none} blocks of clear sky");
    assert!(most > 0.8, "the thickest haze is {most}");
  }

  #[test]
  fn r587_the_map_is_that_of_its_seed() {
    let map = CloudMap::of(TITLE_SEED);
    assert!(map == *CloudMap::title(), "the same clouds again");
    assert_eq!(map.seed(), TITLE_SEED);
    let other = CloudMap::of(TITLE_SEED + 1);
    assert!(map.cells != other.cells, "the same clouds");
    assert!(map.haze != other.haze, "the same haze");
  }

  #[test]
  fn r587_a_lump_holds_its_strongest_cell() {
    let map = CloudMap::title();
    for (lx, lz) in [(0, 0), (5, 90), (-3, -40), (127, 127), (200, 1)] {
      let mut most = (0, 0);
      for dz in 0..LUMP_CELLS {
        for dx in 0..LUMP_CELLS {
          let cell = (lx * LUMP_CELLS + dx, lz * LUMP_CELLS + dz);
          let (strength, ready) = map.bytes(cell.0, cell.1);
          most = (most.0.max(strength), most.1.max(ready));
        }
      }
      assert_eq!(map.lump(lx, lz), most.0, "lump {lx} {lz}");
      assert_eq!(map.lump_bytes(lx, lz), most, "lump {lx} {lz}");
    }
  }

  #[test]
  fn r710_the_map_holds_the_readiness_that_the_world_asks_for() {
    for seed in [TITLE_SEED, 2_026] {
      let (map, showers) = (CloudMap::of(seed), ShowerField::of(seed));
      for iz in -3..MAP_CELLS as i64 {
        for ix in -3..MAP_CELLS as i64 {
          let (_, ready) = map.bytes(ix, iz);
          assert_eq!(ready, showers.ready(ix, iz), "the cell {ix}, {iz}");
        }
      }
    }
  }

  #[test]
  fn r710_the_tables_have_the_strength_and_then_the_readiness() {
    let map = CloudMap::title();
    let [(cells, side), (lumps, wide), (haze, _)] = map.tables();
    let at = 2 * (5 * side + 7);
    assert_eq!((cells[at], cells[at + 1]), map.bytes(7, 5));
    let at = 2 * (90 * wide + 5);
    assert_eq!((lumps[at], lumps[at + 1]), map.lump_bytes(5, 90));
    assert_eq!(cells.len(), 2 * MAP_CELLS * MAP_CELLS);
    assert_eq!(lumps.len(), 2 * MAP_LUMPS * MAP_LUMPS);
    assert_eq!(haze.len(), HAZE_CELLS * HAZE_CELLS);
  }
}
