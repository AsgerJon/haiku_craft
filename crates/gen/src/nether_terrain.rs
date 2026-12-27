//! NetherTerrain: the Nether's caverns, lava sea, biomes, and surface
//! blocks (Spec 1.2.2, 2.13, R249).
//!
//! The spec gives the frame only: a 128 layer cave of Netherrack under a
//! bedrock roof, a lava sea at layer 32, and five biomes picked by
//! temperature and humidity noises plus an offset (L910). The noise
//! wavelengths, the shaping ramps, and the surface rules are our own
//! (APPROX, R249).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, BlockStateId, Content, RockKind};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, OctaveNoise, Rng, CHUNK_WIDTH,
};
use haiku_world::Chunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the Nether's noise stream (architecture 4.9, own value R249).
const NETHER_NOISE_SALT: u64 = 0x4E45_5448_4552;

/// Salt of the Nether's bedrock rolls (architecture 4.9, own value R249).
const NETHER_BEDROCK_SALT: u64 = 40_100;

/// The height of the Nether's cave: its logical height, 128 (Spec 1.1.2
/// (L68)). Above it the dimension is empty air.
const CAVE_HEIGHT: i32 = 128;

/// The top layer of the Nether's roof, which is bedrock in every column
/// (L95; see `bedrock_at`). Structures do not write past it (R572).
pub(crate) const ROOF_LAYER: i32 = CAVE_HEIGHT - 1;

/// The lava sea fills empty cells below this layer (Spec 1.2.2 (L97):
/// sea level 32).
const LAVA_SEA: i32 = 32;

/// Bedrock layers at the floor and under the roof that may hold bedrock,
/// with the outermost layer always bedrock (APPROX, R249).
const BEDROCK_LAYERS: i32 = 5;

/// Horizontal spacing of the density grid in blocks (APPROX, R249).
const GRID_XZ: i32 = 4;

/// Vertical spacing of the density grid in blocks (APPROX, R249).
const GRID_Y: i32 = 8;

/// The wavelength of the cave noise's first octave in blocks (APPROX,
/// R249).
const CAVE_WAVELENGTH: f64 = 56.0;

/// The amplitudes of the cave noise's octaves (APPROX, R249).
const CAVE_AMPLITUDES: [f64; 4] = [1.0, 0.6, 0.3, 0.15];

/// The cave noise is scaled by this before the ramps are added: its raw
/// spread is about 0.3 (APPROX, R249).
const CAVE_GAIN: f64 = 2.2;

/// A small push toward solid rock, so a little over half the cave is
/// Netherrack (APPROX, R249).
const CAVE_BIAS: f64 = 0.1;

/// Vertical samples are squeezed by this factor, so caverns stand taller
/// than they are wide (APPROX, R249).
const CAVE_VERTICAL_SQUEEZE: f64 = 0.6;

/// The layer below which the floor ramp makes the cave solid (APPROX,
/// R249).
const FLOOR_RAMP_TOP: i32 = 24;

/// The layer above which the roof ramp makes the cave solid (APPROX,
/// R249).
const ROOF_RAMP_BOTTOM: i32 = 100;

/// The density the floor and roof ramps add at their ends (APPROX, R249).
const RAMP_STRENGTH: f64 = 1.6;

/// The wavelength of the biome noises' first octave in blocks (APPROX,
/// R249).
const BIOME_WAVELENGTH: f64 = 320.0;

/// The amplitudes of the biome noises' octaves (APPROX, R249).
const BIOME_AMPLITUDES: [f64; 2] = [1.0, 0.5];

/// The wavelength of the surface patch noise in blocks (APPROX, R249).
const PATCH_WAVELENGTH: f64 = 24.0;

/// Width of a biome cell in blocks (architecture section 4.3).
const BIOME_CELL_WIDTH: i32 = 4;

/// The highest floor the biome surfaces cover, below the roof ramp.
const SURFACE_TOP: i32 = 120;

/// The deepest layer of soul sand, soil, basalt, or blackstone under a
/// floor (APPROX, R249).
const SURFACE_DEPTH: i32 = 3;

/// Nether Wastes floors this close to the lava sea take soul sand or
/// gravel patches (APPROX, R249).
const SHORE_SPAN: i32 = 4;

/// The five Nether biomes and their (temperature, humidity, offset)
/// points (Spec 2.13 (L910)).
const BIOME_POINTS: [(Biome, f64, f64, f64); 5] = [
  (Biome::NetherWastes, 0.0, 0.0, 0.0),
  (Biome::SoulSandValley, 0.0, -0.5, 0.0),
  (Biome::CrimsonForest, 0.4, 0.0, 0.0),
  (Biome::WarpedForest, 0.0, 0.5, 0.375),
  (Biome::BasaltDeltas, -0.5, 0.0, 0.175),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The seeded noises of the Nether (Spec 2.13, R249).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NetherTerrain {
  /// The world seed, which keys the bedrock rolls.
  seed: i64,
  /// The 3D cave density noise.
  cave: OctaveNoise,
  /// The 2D biome temperature noise.
  temperature: OctaveNoise,
  /// The 2D biome humidity noise.
  humidity: OctaveNoise,
  /// The 2D noise of surface patches.
  patches: OctaveNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NetherTerrain {
  /// The Nether noises of the world with `seed`.
  pub(crate) fn new(seed: i64) -> NetherTerrain {
    let mut rng = Rng::new(seed as u64 ^ NETHER_NOISE_SALT);
    NetherTerrain {
      seed,
      cave: OctaveNoise::new(&mut rng, CAVE_WAVELENGTH, &CAVE_AMPLITUDES),
      temperature: OctaveNoise::new(
        &mut rng,
        BIOME_WAVELENGTH,
        &BIOME_AMPLITUDES,
      ),
      humidity: OctaveNoise::new(
        &mut rng,
        BIOME_WAVELENGTH,
        &BIOME_AMPLITUDES,
      ),
      patches: OctaveNoise::new(&mut rng, PATCH_WAVELENGTH, &[1.0, 0.5]),
    }
  }

  /// The terrain of chunk `pos`: biomes, Netherrack caverns, the lava
  /// sea, bedrock, and the biome surfaces.
  ///
  /// # Panics
  ///
  /// When the catalog lacks a block this stage writes.
  pub(crate) fn generate(&self, pos: ChunkPos, c: &Content) -> Chunk {
    let mut chunk = Chunk::new(pos, DimensionHeights::NETHER);
    let cells = (CHUNK_WIDTH / BIOME_CELL_WIDTH) as u8;
    for cz in 0..cells {
      for cx in 0..cells {
        let x = pos.min_block_x() + cell_middle(cx);
        let z = pos.min_block_z() + cell_middle(cz);
        chunk.set_biome(cx, cz, self.biome(x, z));
      }
    }
    let grid = self.density_grid(pos);
    let netherrack = c
      .blocks
      .default_state(BlockKind::Rock(RockKind::Netherrack));
    let lava = c.blocks.default_state(BlockKind::Lava);
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    for lz in 0..CHUNK_WIDTH {
      for lx in 0..CHUNK_WIDTH {
        for y in 0..CAVE_HEIGHT {
          let at =
            BlockPos::new(pos.min_block_x() + lx, y, pos.min_block_z() + lz);
          let state = if self.bedrock_at(at) {
            bedrock
          } else if grid.at(lx, y, lz) > 0.0 {
            netherrack
          } else if y < LAVA_SEA {
            lava
          } else {
            continue;
          };
          chunk.set_raw(lx as u8, y, lz as u8, state, c);
        }
      }
    }
    self.surface(&mut chunk, c);
    chunk
  }

  /// The Nether biome of column (`x`, `z`): the point nearest the
  /// column's temperature and humidity, each point's offset squared added
  /// to its distance (Spec 2.13 (L910)).
  pub(crate) fn biome(&self, x: i32, z: i32) -> Biome {
    let (fx, fz) = (f64::from(x), f64::from(z));
    let t = self.temperature.sample2(fx, fz);
    let h = self.humidity.sample2(fx, fz);
    let mut best = (f64::INFINITY, Biome::NetherWastes);
    for (biome, pt, ph, offset) in BIOME_POINTS {
      let d = (t - pt).powi(2) + (h - ph).powi(2) + offset * offset;
      if d < best.0 {
        best = (d, biome);
      }
    }
    best.1
  }

  /// The cave density at the grid points of chunk `pos`.
  fn density_grid(&self, pos: ChunkPos) -> DensityGrid {
    let side = (CHUNK_WIDTH / GRID_XZ + 1) as usize;
    let rows = (CAVE_HEIGHT / GRID_Y + 1) as usize;
    let mut values = vec![0.0; side * side * rows];
    for gz in 0..side {
      for gx in 0..side {
        for gy in 0..rows {
          let x = pos.min_block_x() + gx as i32 * GRID_XZ;
          let z = pos.min_block_z() + gz as i32 * GRID_XZ;
          let y = gy as i32 * GRID_Y;
          values[(gz * side + gx) * rows + gy] = self.density(x, y, z);
        }
      }
    }
    DensityGrid { values, side, rows }
  }

  /// The cave density at block (`x`, `y`, `z`): positive is solid. The
  /// floor and roof ramps close the cave at both ends.
  fn density(&self, x: i32, y: i32, z: i32) -> f64 {
    let noise = self.cave.sample3(
      f64::from(x),
      f64::from(y) * CAVE_VERTICAL_SQUEEZE,
      f64::from(z),
    );
    let floor = f64::from(FLOOR_RAMP_TOP - y).max(0.0)
      / f64::from(FLOOR_RAMP_TOP)
      * RAMP_STRENGTH;
    let roof_span = CAVE_HEIGHT - 1 - ROOF_RAMP_BOTTOM;
    let roof = f64::from(y - ROOF_RAMP_BOTTOM).max(0.0)
      / f64::from(roof_span)
      * RAMP_STRENGTH;
    noise * CAVE_GAIN + CAVE_BIAS + floor + roof
  }

  /// Whether `at` holds bedrock: always on layers 0 and 127, and with a
  /// falling chance on the four layers inside each (APPROX, R249).
  fn bedrock_at(&self, at: BlockPos) -> bool {
    let depth = at.y.min(CAVE_HEIGHT - 1 - at.y);
    if depth >= BEDROCK_LAYERS {
      return false;
    }
    if depth == 0 {
      return true;
    }
    let chance =
      f64::from(BEDROCK_LAYERS - depth) / f64::from(BEDROCK_LAYERS);
    Rng::for_block(self.seed, NETHER_BEDROCK_SALT, at).chance(chance)
  }

  /// Rewrites the Netherrack floors of each column by its biome: nylium
  /// in the forests, soul sand and soul soil in the valley, basalt and
  /// blackstone in the deltas, and soul sand or gravel by the lava sea in
  /// the wastes (APPROX, R249).
  fn surface(&self, chunk: &mut Chunk, c: &Content) {
    let netherrack = c
      .blocks
      .default_state(BlockKind::Rock(RockKind::Netherrack));
    let air = BlockStateId::AIR;
    for lz in 0..CHUNK_WIDTH {
      for lx in 0..CHUNK_WIDTH {
        let x = chunk.pos.min_block_x() + lx;
        let z = chunk.pos.min_block_z() + lz;
        let biome = self.biome(x, z);
        let patch = self.patches.sample2(f64::from(x), f64::from(z));
        let (lx8, lz8) = (lx as u8, lz as u8);
        for y in (1..SURFACE_TOP).rev() {
          let floor = chunk.block(lx8, y, lz8) == netherrack
            && chunk.block(lx8, y + 1, lz8) == air;
          if !floor {
            continue;
          }
          let Some((top, under)) = floor_blocks(biome, patch, y) else {
            continue;
          };
          chunk.set_raw(lx8, y, lz8, c.blocks.default_state(top), c);
          let Some(under) = under else {
            continue;
          };
          let state = c.blocks.default_state(under);
          for d in 1..SURFACE_DEPTH {
            if chunk.block(lx8, y - d, lz8) != netherrack {
              break;
            }
            chunk.set_raw(lx8, y - d, lz8, state, c);
          }
        }
      }
    }
  }
}

/// The top block of a floor at layer `y` and the block under it, by
/// biome and the patch noise, or None for plain Netherrack.
fn floor_blocks(
  biome: Biome,
  patch: f64,
  y: i32,
) -> Option<(BlockKind, Option<BlockKind>)> {
  match biome {
    Biome::CrimsonForest => Some((BlockKind::CrimsonNylium, None)),
    Biome::WarpedForest => Some((BlockKind::WarpedNylium, None)),
    Biome::SoulSandValley => {
      let kind = if patch > 0.0 {
        BlockKind::SoulSand
      } else {
        BlockKind::SoulSoil
      };
      Some((kind, Some(kind)))
    }
    Biome::BasaltDeltas => {
      let kind = if patch > -0.2 {
        BlockKind::Rock(RockKind::Basalt)
      } else {
        BlockKind::Rock(RockKind::Blackstone)
      };
      Some((kind, Some(kind)))
    }
    _ if (y - LAVA_SEA).abs() <= SHORE_SPAN => {
      if patch > 0.4 {
        Some((BlockKind::SoulSand, Some(BlockKind::SoulSand)))
      } else if patch < -0.5 {
        Some((BlockKind::Gravel, Some(BlockKind::Gravel)))
      } else {
        None
      }
    }
    _ => None,
  }
}

/// The local offset of the middle column of biome cell `index`.
fn cell_middle(index: u8) -> i32 {
  i32::from(index) * BIOME_CELL_WIDTH + BIOME_CELL_WIDTH / 2
}

/// The cave density at the grid points of one chunk, read between them
/// by trilinear interpolation.
struct DensityGrid {
  /// Values in (z, x, y) order.
  values: Vec<f64>,
  /// Grid points along x and z.
  side: usize,
  /// Grid points along y.
  rows: usize,
}

impl DensityGrid {
  /// The value at grid point (`gx`, `gy`, `gz`).
  fn point(&self, gx: usize, gy: usize, gz: usize) -> f64 {
    self.values[(gz * self.side + gx) * self.rows + gy]
  }

  /// The interpolated density at local block (`lx`, `y`, `lz`).
  fn at(&self, lx: i32, y: i32, lz: i32) -> f64 {
    let (gx, fx) = split(lx, GRID_XZ);
    let (gz, fz) = split(lz, GRID_XZ);
    let (gy, fy) = split(y, GRID_Y);
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let mut corners = [0.0; 4];
    for (i, (dx, dz)) in [(0, 0), (1, 0), (0, 1), (1, 1)].iter().enumerate()
    {
      let low = self.point(gx + dx, gy, gz + dz);
      let high = self.point(gx + dx, gy + 1, gz + dz);
      corners[i] = lerp(low, high, fy);
    }
    let north = lerp(corners[0], corners[1], fx);
    let south = lerp(corners[2], corners[3], fx);
    lerp(north, south, fz)
  }
}

/// The grid cell of `v` at spacing `step`, and the fraction inside it.
fn split(v: i32, step: i32) -> (usize, f64) {
  let cell = v.div_euclid(step);
  let frac = f64::from(v.rem_euclid(step)) / f64::from(step);
  (cell as usize, frac)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn terrain() -> NetherTerrain {
    NetherTerrain::new(1234)
  }

  #[test]
  fn spec_1_2_2_the_cave_has_a_bedrock_floor_and_roof_and_air_above() {
    let c = Content::get();
    let chunk = terrain().generate(ChunkPos::new(0, 0), c);
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    for lz in 0..16 {
      for lx in 0..16 {
        assert_eq!(chunk.block(lx, 0, lz), bedrock);
        assert_eq!(chunk.block(lx, CAVE_HEIGHT - 1, lz), bedrock);
        assert_eq!(chunk.block(lx, CAVE_HEIGHT + 20, lz), BlockStateId::AIR);
      }
    }
  }

  #[test]
  fn spec_1_2_2_empty_cells_below_32_hold_lava() {
    let c = Content::get();
    let lava = c.blocks.default_state(BlockKind::Lava);
    let mut lava_seen = 0;
    for cx in -3..3 {
      let chunk = terrain().generate(ChunkPos::new(cx, 0), c);
      for lz in 0..16 {
        for lx in 0..16 {
          for y in 1..LAVA_SEA {
            assert_ne!(chunk.block(lx, y, lz), BlockStateId::AIR);
            if chunk.block(lx, y, lz) == lava {
              lava_seen += 1;
            }
          }
        }
      }
    }
    assert!(lava_seen > 0, "no lava sea in six chunks");
  }

  #[test]
  fn r249_the_cave_is_partly_open_and_partly_solid() {
    let c = Content::get();
    let mut air = 0;
    let mut total = 0;
    for i in 0..8 {
      let chunk = terrain().generate(ChunkPos::new(i * 7, -i * 5), c);
      for lz in 0..16 {
        for lx in 0..16 {
          for y in LAVA_SEA..100 {
            total += 1;
            if chunk.block(lx, y, lz) == BlockStateId::AIR {
              air += 1;
            }
          }
        }
      }
    }
    assert!(air > total / 5 && air < total * 4 / 5, "{air} of {total}");
  }

  #[test]
  fn spec_2_13_every_nether_biome_is_reachable() {
    let t = terrain();
    let mut seen = std::collections::HashSet::new();
    for i in -60..60 {
      for j in -60..60 {
        seen.insert(t.biome(i * 64, j * 64));
      }
    }
    for b in Biome::NETHER {
      assert!(seen.contains(&b), "{b:?} never chosen");
    }
  }

  #[test]
  fn spec_2_13_the_biome_offset_counts_against_its_point() {
    // On the Warped Forest's own point it wins, though its offset counts:
    // 0.375 squared is below the Nether Wastes' 0.5 squared.
    let mut best = (f64::INFINITY, Biome::NetherWastes);
    for (biome, pt, ph, offset) in BIOME_POINTS {
      let d = (0.0 - pt).powi(2) + (0.5 - ph).powi(2) + offset * offset;
      if d < best.0 {
        best = (d, biome);
      }
    }
    assert_eq!(best.1, Biome::WarpedForest);
  }
}
