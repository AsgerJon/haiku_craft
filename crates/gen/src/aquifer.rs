//! Aquifer: underground fluid levels and the global fluid (Spec 2.4).
//!
//! Aquifers sit on a jittered grid of cells 16 blocks wide and 12 tall
//! (L500). A cell holds at most one aquifer, drawn from the hash of its
//! position, so the result depends only on the seed and the position
//! (APPROX, architecture section 1). The spec blends neighbouring
//! aquifers by distance; we use the two nearest instead (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::FluidKind;
use haiku_core::{hash_block, mix64, BlockPos, OctaveNoise, Rng};

use crate::climate_sample::ClimateSample;
use crate::terrain_shaper::{LAVA_LEVEL, SEA_LEVEL};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Horizontal spacing of the aquifer grid (L500).
const CELL_X: i32 = 16;

/// Vertical spacing of the aquifer grid (L500).
const CELL_Y: i32 = 12;

/// Erosion below which aquifers are cancelled (L501).
const EXCLUSION_EROSION: f64 = -0.225;

/// Depth above which aquifers are cancelled (L501).
const EXCLUSION_DEPTH: f64 = 0.9;

/// Share of cells that hold an aquifer (APPROX, architecture section 1).
const AQUIFER_CHANCE: f64 = 0.8;

/// Lowest fluid level an aquifer takes, the lava boundary (L499).
const LEVEL_MIN: i32 = LAVA_LEVEL;

/// Highest fluid level an aquifer takes (APPROX, architecture
/// section 1).
const LEVEL_MAX: i32 = 30;

/// Blocks that the level noise moves a fluid level by (own tunable,
/// R90).
const LEVEL_SPREAD: f64 = 6.0;

/// Aquifers below this level may hold lava, which the spec prefers deep
/// (L500, APPROX threshold).
const LAVA_PREFERRED_BELOW: i32 = -20;

/// Lava noise above this value makes a deep aquifer lava (own tunable,
/// R90).
const LAVA_THRESHOLD: f64 = 0.0;

/// Flood noise below this value leaves an aquifer dry (APPROX, L500
/// "flooded fraction").
const FLOOD_THRESHOLD: f64 = -0.3;

/// Barrier noise above this value makes a wall of stone (APPROX, L500
/// "separating barrier noise").
const BARRIER_THRESHOLD: f64 = 0.5;

/// Wavelength of the barrier noise in blocks (own tunable, R90).
const BARRIER_WAVELENGTH: f64 = 8.0;

/// Wavelength of the level, flood, and lava noises in blocks (own
/// tunable, R90).
const SPREAD_WAVELENGTH: f64 = 16.0;

/// Hash salt of the aquifer cells (APPROX, architecture section 1).
const CELL_SALT: u64 = 0x6A71_F3E5_2B9D_4C07;

/// Stream of the aquifer barrier noise (APPROX, architecture section 1).
const STREAM_BARRIER: u64 = 101;

/// Stream of the level noise (APPROX, architecture section 1).
const STREAM_LEVEL: u64 = 102;

/// Stream of the flood noise (APPROX, architecture section 1).
const STREAM_FLOOD: u64 = 103;

/// Stream of the lava noise (APPROX, architecture section 1).
const STREAM_LAVA: u64 = 104;

/// Sub-stream drawing whether a cell holds an aquifer (own tunable,
/// R90).
const DRAW_EXISTS: u64 = 1;

/// Sub-stream drawing the x offset inside a cell (own tunable, R90).
const DRAW_X: u64 = 2;

/// Sub-stream drawing the y offset inside a cell (own tunable, R90).
const DRAW_Y: u64 = 3;

/// Sub-stream drawing the z offset inside a cell (own tunable, R90).
const DRAW_Z: u64 = 4;

/// Sub-stream drawing the base fluid level (own tunable, R90).
const DRAW_LEVEL: u64 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An aquifer cell seen from a block: squared distance, point, and
/// hash key.
type Site = (f64, [f64; 3], u64);

/// An aquifer seen from a block: squared distance, level, and fluid.
type Candidate = (f64, i32, Option<FluidKind>);

/// The underground fluids of one world (Spec 2.4, APPROX).
///
/// `fluid_at` answers the fluid of a block that the density has left
/// empty. The result has three cases, written as `Option<Option<_>>`:
/// `None` is a wall of stone, `Some(None)` is air, and `Some(Some(f))`
/// is the fluid `f`.
#[derive(Clone, Debug, PartialEq)]
pub struct Aquifer {
  /// The world seed, which keys every cell.
  seed: i64,
  /// Wall noise that splits neighbouring aquifers (L500).
  barrier: OctaveNoise,
  /// Noise that moves each fluid level (L500).
  level: OctaveNoise,
  /// Noise that decides which aquifers are dry (L500).
  flood: OctaveNoise,
  /// Noise that decides which deep aquifers hold lava (L500).
  lava: OctaveNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Aquifer {
  /// The aquifers of the world with `seed`.
  pub fn new(seed: i64) -> Aquifer {
    Aquifer {
      seed,
      barrier: spread_field(seed, STREAM_BARRIER, BARRIER_WAVELENGTH),
      level: spread_field(seed, STREAM_LEVEL, SPREAD_WAVELENGTH),
      flood: spread_field(seed, STREAM_FLOOD, SPREAD_WAVELENGTH),
      lava: spread_field(seed, STREAM_LAVA, SPREAD_WAVELENGTH),
    }
  }

  /// The fluid of the global default: lava below Y -54, water up to sea
  /// level, air above (L499).
  pub fn global_fluid(y: i32) -> Option<FluidKind> {
    if y < LAVA_LEVEL {
      Some(FluidKind::Lava)
    } else if y <= SEA_LEVEL {
      Some(FluidKind::Water)
    } else {
      None
    }
  }

  /// The fluid answer for a block the density left empty (Spec 2.4).
  ///
  /// `surface_y` is the preliminary surface of the column
  /// (`TerrainShaper::preliminary_surface`). Above it the global fluid
  /// applies, so ocean and lake water sit on the sea floor. Aquifers
  /// cancelled by the exclusion rule are dry. Below Y -54 every empty
  /// block is lava, whatever aquifer or wall lies there (L499, L778; R572).
  pub fn fluid_at(
    &self,
    pos: BlockPos,
    c: &ClimateSample,
    surface_y: i32,
  ) -> Option<Option<FluidKind>> {
    // The levels of the aquifers are never below `LEVEL_MIN`, so without
    // this each of them would keep its water or its air down here.
    if pos.y < LAVA_LEVEL {
      return Some(Some(FluidKind::Lava));
    }
    if pos.y > surface_y {
      return Some(Aquifer::global_fluid(pos.y));
    }
    if c.erosion < EXCLUSION_EROSION && c.depth > EXCLUSION_DEPTH {
      return Some(dry_fluid(pos.y));
    }
    let (near, second) = self.two_nearest(pos);
    match (near, second) {
      (None, _) => Some(Aquifer::global_fluid(pos.y)),
      (Some((_, level, fluid)), None) => Some(fluid_in(level, fluid, pos.y)),
      (Some((_, la, fa)), Some((_, lb, fb))) => {
        let here_a = fluid_in(la, fa, pos.y);
        let here_b = fluid_in(lb, fb, pos.y);
        let wall = self.barrier.sample3(
          f64::from(pos.x),
          f64::from(pos.y),
          f64::from(pos.z),
        ) > BARRIER_THRESHOLD;
        if here_a != here_b && wall {
          None
        } else {
          Some(here_a)
        }
      }
    }
  }

  /// The two aquifers nearest to `pos`, each as (squared distance,
  /// level, fluid), with the fluid `None` when the aquifer is dry.
  ///
  /// Distances come first, so the noise is read for two aquifers only.
  fn two_nearest(
    &self,
    pos: BlockPos,
  ) -> (Option<Candidate>, Option<Candidate>) {
    let cx = pos.x.div_euclid(CELL_X);
    let cy = pos.y.div_euclid(CELL_Y);
    let cz = pos.z.div_euclid(CELL_X);
    let mut best: Option<Site> = None;
    let mut second: Option<Site> = None;
    for dx in -1..=1 {
      for dy in -1..=1 {
        for dz in -1..=1 {
          let Some(found) = self.cell_site(cx + dx, cy + dy, cz + dz, pos)
          else {
            continue;
          };
          match best {
            Some(b) if found.0 < b.0 => {
              second = Some(b);
              best = Some(found);
            }
            None => best = Some(found),
            _ => {
              if second.is_none_or(|s| found.0 < s.0) {
                second = Some(found);
              }
            }
          }
        }
      }
    }
    (
      best.map(|site| self.describe(site)),
      second.map(|site| self.describe(site)),
    )
  }

  /// The aquifer site of grid cell `(cx, cy, cz)` as seen from `pos`,
  /// if the cell holds one.
  fn cell_site(
    &self,
    cx: i32,
    cy: i32,
    cz: i32,
    pos: BlockPos,
  ) -> Option<Site> {
    let key = hash_block(self.seed, CELL_SALT, BlockPos::new(cx, cy, cz));
    if unit(key, DRAW_EXISTS) >= AQUIFER_CHANCE {
      return None;
    }
    let px = f64::from(cx * CELL_X) + unit(key, DRAW_X) * f64::from(CELL_X);
    let py = f64::from(cy * CELL_Y) + unit(key, DRAW_Y) * f64::from(CELL_Y);
    let pz = f64::from(cz * CELL_X) + unit(key, DRAW_Z) * f64::from(CELL_X);
    let dx = px - (f64::from(pos.x) + 0.5);
    let dy = py - (f64::from(pos.y) + 0.5);
    let dz = pz - (f64::from(pos.z) + 0.5);
    Some((dx * dx + dy * dy + dz * dz, [px, py, pz], key))
  }

  /// The level and fluid of an aquifer site, read from the noises.
  fn describe(&self, site: Site) -> Candidate {
    let (dist, [px, py, pz], key) = site;
    let span = f64::from(LEVEL_MAX - LEVEL_MIN);
    let base = f64::from(LEVEL_MIN) + unit(key, DRAW_LEVEL) * span;
    let spread = LEVEL_SPREAD * self.level.sample3(px, py, pz);
    let level = (base + spread)
      .clamp(f64::from(LEVEL_MIN), f64::from(LEVEL_MAX))
      .floor() as i32;
    let lava_here = level < LAVA_PREFERRED_BELOW
      && self.lava.sample3(px, py, pz) > LAVA_THRESHOLD;
    let kind = if lava_here {
      FluidKind::Lava
    } else {
      FluidKind::Water
    };
    let flooded = self.flood.sample3(px, py, pz) >= FLOOD_THRESHOLD;
    let fluid = if flooded { Some(kind) } else { None };
    (dist, level, fluid)
  }
}

/// One spread field for `stream` of the world with `seed`.
fn spread_field(seed: i64, stream: u64, wavelength: f64) -> OctaveNoise {
  let mut rng = Rng::new(mix64((seed as u64) ^ mix64(stream)));
  OctaveNoise::new(&mut rng, wavelength, &[1.0, 0.5])
}

/// A uniform value in [0, 1) drawn from `key` on sub-stream `draw`.
fn unit(key: u64, draw: u64) -> f64 {
  let bits = mix64(key ^ mix64(draw)) >> 11;
  bits as f64 / (1_u64 << 53) as f64
}

/// The fluid of an aquifer at height `y`: its fluid below its level.
fn fluid_in(
  level: i32,
  fluid: Option<FluidKind>,
  y: i32,
) -> Option<FluidKind> {
  if y < level {
    fluid
  } else {
    None
  }
}

/// The dry global fluid: lava below Y -54, air above it (L499).
fn dry_fluid(y: i32) -> Option<FluidKind> {
  if y < LAVA_LEVEL {
    Some(FluidKind::Lava)
  } else {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn climate(erosion: f64, depth: f64) -> ClimateSample {
    ClimateSample {
      temperature: 0.0,
      humidity: 0.0,
      continentalness: 0.0,
      erosion,
      ridges: 0.0,
      peaks_valleys: 0.0,
      depth,
    }
  }

  #[test]
  fn spec_2_4_global_fluid_levels() {
    assert_eq!(Aquifer::global_fluid(-55), Some(FluidKind::Lava));
    assert_eq!(Aquifer::global_fluid(-54), Some(FluidKind::Water));
    assert_eq!(Aquifer::global_fluid(63), Some(FluidKind::Water));
    assert_eq!(Aquifer::global_fluid(64), None);
  }

  #[test]
  fn spec_2_4_above_the_surface_is_the_global_fluid() {
    let aq = Aquifer::new(11);
    let c = climate(0.0, 0.0);
    let at = |y: i32| aq.fluid_at(BlockPos::new(0, y, 0), &c, 50);
    assert_eq!(at(60), Some(Some(FluidKind::Water)));
    assert_eq!(at(70), Some(None));
  }

  #[test]
  fn spec_2_4_exclusion_keeps_the_deep_dark_dry() {
    let aq = Aquifer::new(12);
    let c = climate(-0.5, 1.0);
    let at = |y: i32| aq.fluid_at(BlockPos::new(3, y, 3), &c, 200);
    assert_eq!(at(0), Some(None));
    assert_eq!(at(-30), Some(None));
    assert_eq!(at(-60), Some(Some(FluidKind::Lava)));
  }

  #[test]
  fn r572_every_empty_block_below_minus_54_is_lava() {
    let aq = Aquifer::new(41);
    let c = climate(0.0, 1.0);
    for x in -40..40 {
      for y in -63..LAVA_LEVEL {
        let at = BlockPos::new(x, y, -x);
        let answer = aq.fluid_at(at, &c, 120);
        assert_eq!(answer, Some(Some(FluidKind::Lava)), "at {at:?}");
      }
    }
    // From Y -54 up the aquifers still decide: not every answer is lava.
    let above = (-40..40).any(|x| {
      let at = BlockPos::new(x, LAVA_LEVEL, -x);
      aq.fluid_at(at, &c, 120) != Some(Some(FluidKind::Lava))
    });
    assert!(above, "the aquifers no longer decide at Y {LAVA_LEVEL}");
  }

  #[test]
  fn spec_2_4_aquifers_are_deterministic_and_seeded() {
    let a = Aquifer::new(21);
    let b = Aquifer::new(21);
    let c = climate(0.0, 0.5);
    let mut differs = false;
    let other = Aquifer::new(22);
    for x in -40..40 {
      let pos = BlockPos::new(x, -20, 7);
      assert_eq!(a.fluid_at(pos, &c, 120), b.fluid_at(pos, &c, 120));
      differs |= a.fluid_at(pos, &c, 120) != other.fluid_at(pos, &c, 120);
    }
    assert!(differs);
  }

  #[test]
  fn spec_2_4_underground_fluid_is_one_of_three_answers() {
    let aq = Aquifer::new(31);
    let c = climate(0.1, 0.5);
    for x in -20..20 {
      for y in -60..10 {
        let answer = aq.fluid_at(BlockPos::new(x, y, -x), &c, 90);
        if let Some(Some(f)) = answer {
          assert!(matches!(f, FluidKind::Water | FluidKind::Lava));
        }
      }
    }
  }
}
