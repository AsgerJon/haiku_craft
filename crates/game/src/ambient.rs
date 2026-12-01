//! Ambient: the surroundings of the player's cell, which pick the ambient
//! loop (architecture R387, L6339).
//!
//! `Session::update_ambient` reads the cell once a tick and gives the
//! result to `Audio::set_ambient`. The biome, the depth below the
//! surface, the sky light, and the rain all come from the world (R384).
//!
//! Gaps: the choice has no dimension input, so the cave drone also plays
//! in the Nether and the End, where the spec gives per-biome mood sounds
//! (L6341) that are not built. The spec names no snow sound (L6350 names
//! rain only), so snowfall plays no loop.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Surroundings;
use haiku_content::{Biome, Precipitation};
use haiku_core::BlockPos;
use haiku_world::{HeightmapKind, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The surroundings of `cell` that pick its ambient loop (R387).
///
/// The depth is the number of blocks from `cell` up to the top of its
/// column, the motion-blocking surface (L251), so it is 0 or less at and
/// above the surface. The sky light is the cell's own, before the time of
/// day and the weather darken it (`World::sky_light`). APPROX: the choice
/// reads how exposed the cell is, not the time of day, so a clear night
/// on open sand plays the wind as loudly as midday. The rain is the
/// weather's rain level, and only where the cell gets rain (see
/// `rain_at`).
///
/// Returns `None` when the chunk of `cell` is not loaded, since no biome,
/// light, or height is known there.
pub(crate) fn surroundings_at(
  world: &World,
  cell: BlockPos,
) -> Option<Surroundings> {
  let biome = world.biome(cell)?;
  let sky_light = world.sky_light(cell)?;
  let top = world.height(HeightmapKind::MotionBlocking, cell.x, cell.z)?;
  let rain = rain_at(world, cell)?;
  Some(Surroundings {
    desert: biome == Biome::Desert,
    depth: top - cell.y,
    sky_light,
    rain,
  })
}

/// The rain level that reaches `cell` (R384, L239).
///
/// A dimension without weather has no rain (L226). A cell whose biome
/// gives snow or no precipitation hears no rain (L250), since snow has
/// no loop. Returns `None` when the chunk of `cell` is not loaded.
fn rain_at(world: &World, cell: BlockPos) -> Option<f32> {
  if !world.dimension.has_weather {
    return Some(0.0);
  }
  match world.precipitation(cell)? {
    Precipitation::Rain => Some(world.weather.rain_level),
    Precipitation::None | Precipitation::Snow => Some(0.0),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{ChunkPos, DimensionType, Rng};
  use haiku_world::{Chunk, SetBlockFlags};

  /// A world with the chunk at (0, 0) loaded and every column in `biome`.
  fn world_with(dimension: DimensionType, biome: Biome) -> World {
    let heights = dimension.heights;
    let mut world = World::new_in(dimension, 7, Rng::new(3), Content::get());
    let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
    for cz in 0..4 {
      for cx in 0..4 {
        chunk.set_biome(cx, cz, biome);
      }
    }
    world.insert_chunk(chunk);
    world
  }

  /// Puts a stone block at `pos` in a loaded world.
  fn put_stone(world: &mut World, pos: BlockPos) {
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = Content::get().blocks.default_state(rock);
    world
      .set_block(pos, stone, SetBlockFlags::DEFAULT)
      .expect("a loaded block takes stone");
  }

  #[test]
  fn r387_a_cell_has_its_depth_below_the_surface() {
    let mut world = world_with(DimensionType::OVERWORLD, Biome::Plains);
    put_stone(&mut world, BlockPos::new(5, 60, 5));
    let depth = |y: i32| {
      let cell = BlockPos::new(5, y, 5);
      surroundings_at(&world, cell).expect("a loaded cell").depth
    };
    assert_eq!(depth(58), 3);
    assert_eq!(depth(61), 0);
    assert_eq!(depth(64), -3);
  }

  #[test]
  fn r387_a_desert_cell_is_a_desert() {
    let cell = BlockPos::new(3, 70, 3);
    let desert = world_with(DimensionType::OVERWORLD, Biome::Desert);
    let plains = world_with(DimensionType::OVERWORLD, Biome::Plains);
    let sand = surroundings_at(&desert, cell).expect("a loaded cell");
    let grass = surroundings_at(&plains, cell).expect("a loaded cell");
    assert!(sand.desert);
    assert!(!grass.desert);
  }

  #[test]
  fn r387_rain_reaches_a_plains_cell() {
    let cell = BlockPos::new(3, 70, 3);
    let mut world = world_with(DimensionType::OVERWORLD, Biome::Plains);
    world.weather.rain_level = 1.0;
    let place = surroundings_at(&world, cell).expect("a loaded cell");
    assert_eq!(place.rain, 1.0);
  }

  #[test]
  fn r387_a_desert_cell_hears_no_rain() {
    let cell = BlockPos::new(3, 70, 3);
    let mut world = world_with(DimensionType::OVERWORLD, Biome::Desert);
    world.weather.rain_level = 1.0;
    let place = surroundings_at(&world, cell).expect("a loaded cell");
    assert_eq!(place.rain, 0.0);
  }

  #[test]
  fn r387_a_cold_cell_hears_no_rain_since_it_snows() {
    let cell = BlockPos::new(3, 70, 3);
    let mut world = world_with(DimensionType::OVERWORLD, Biome::SnowyPlains);
    world.weather.rain_level = 1.0;
    let place = surroundings_at(&world, cell).expect("a loaded cell");
    assert_eq!(place.rain, 0.0);
  }

  #[test]
  fn r387_a_dimension_without_weather_hears_no_rain() {
    let cell = BlockPos::new(3, 70, 3);
    let mut world = world_with(DimensionType::NETHER, Biome::Plains);
    world.weather.rain_level = 1.0;
    let place = surroundings_at(&world, cell).expect("a loaded cell");
    assert_eq!(place.rain, 0.0);
  }

  #[test]
  fn r387_the_sky_light_is_the_cells_own() {
    let cell = BlockPos::new(3, 70, 3);
    let world = world_with(DimensionType::OVERWORLD, Biome::Plains);
    let place = surroundings_at(&world, cell).expect("a loaded cell");
    assert_eq!(Some(place.sky_light), world.sky_light(cell));
  }

  #[test]
  fn r387_a_cell_in_an_unloaded_chunk_has_no_surroundings() {
    let world = world_with(DimensionType::OVERWORLD, Biome::Plains);
    let far = BlockPos::new(100, 64, 100);
    assert!(surroundings_at(&world, far).is_none());
  }
}
