//! Lake: the lava lakes of Spec 2.10.5, a basin with a solid rim (R369).
//!
//! A lake is a basin of lava in Stone. The lava fills the bottom of the
//! basin up to one flat level, and the basin is enclosed by Stone on its
//! sides and floor [L875]. A surface lake is open to the sky above the
//! lava, and its lava is level with the lowest ground of its basin and
//! rim (the owner's rule, R505). An underground lake is sealed
//! in Stone, with its ceiling 5 blocks or more under the surface [L875,
//! L683].
//!
//! Each chunk rolls each kind for the chunks within `SOURCE_RADIUS` of it
//! (1 in 200 for surface, 1 in 9 for underground, [L875]). A lake belongs
//! to the chunk its roll came from. Its shape is a pure function of the
//! seed, that chunk and the preliminary surface (Spec 2.3.3), so every
//! chunk that the lake reaches writes the same blocks in its own columns,
//! and the lake agrees across chunk borders. Only the centre chunk is
//! written.
//!
//! APPROX values, where the spec gives none: the basin radii (3 to 6
//! blocks), the basin depth (lava 1 to 5 blocks), the headroom of the
//! surface basin over the ground (4 blocks), and the air of an
//! underground lake (3 blocks). The level of a surface lake is the
//! owner's rule (R505): the spec gives none. The underground rule reads
//! "below -5 relative to the surface" as a ceiling 5 blocks under the
//! lowest ground of the basin.
//! The lower limit of the lake level keeps the floor above the unbreakable
//! layer, which is gone at Y -59 and above [L426].
//!
//! Gaps: the spec names no surface water lake and no water basin, so no
//! water lake is built. The water of the sea-level fill (L423, L499) and
//! of the aquifers (Spec 2.4) is the water that exists. A surface lake
//! lies only where the ground of its basin and rim is at or above sea
//! level (APPROX: the spec does not say how a lake meets the sea), so no
//! lava is ever placed beside the sea. No fluid flow is simulated at
//! generation. The sulfur springs and pools of the Sulfur Caves (L889,
//! L897) are not built. The presets with no lakes (L356, L368) are not
//! built, so every overworld world has lakes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::lake_kind::LakeKind;
use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks in each direction that a lake kind searches for its start.
///
/// A lake reaches at most `RADIUS_MAX + 1` = 7 blocks from its centre
/// column. A start two chunks away has its centre at least 32 blocks out,
/// so its columns stay at least 25 blocks out, past the centre chunk's
/// edge at 15. The 3 by 3 chunks around the centre are all that can cut
/// the centre chunk (R369).
const SOURCE_RADIUS: i32 = 1;

/// Smallest horizontal radius of a basin, in blocks (APPROX, R369).
///
/// The spec gives no size for a lake.
const RADIUS_MIN: i32 = 3;

/// Largest horizontal radius of a basin, in blocks (APPROX, R369).
const RADIUS_MAX: i32 = 6;

/// The basin's extra depth at its centre column, in blocks (APPROX).
///
/// A column holds `1 + floor(BASIN_DEPTH * (1 - scaled))` blocks of lava,
/// where `scaled` is its squared distance from the centre, scaled by the
/// radii. So the rim holds 1 block and the centre holds `BASIN_DEPTH + 1`.
const BASIN_DEPTH: i32 = 4;

/// Blocks from the lava level down to the lowest block of the basin.
///
/// The deepest lava is `BASIN_DEPTH + 1` blocks under the level, and the
/// floor is one block under that (R369).
const FLOOR_REACH: i32 = BASIN_DEPTH + 2;

/// Lowest Y of a lake's floor, where the unbreakable layer ends [L426].
///
/// The spec says none is left at Y -59 and above, so a floor at this Y
/// never writes into the unbreakable layer.
const LOWEST_FLOOR_Y: i32 = -59;

/// Lowest level a lake may take, so its floor stays at `LOWEST_FLOOR_Y`
/// or above (R369).
const MIN_LEVEL: i32 = LOWEST_FLOOR_Y + FLOOR_REACH;

/// Blocks from the lowest ground of a surface lake up to its level: 1.
///
/// The level is the first block above the lava, so the top block of the
/// lava takes the place of the lowest ground block of the basin and rim,
/// and the lava surface is level with the terrain there (the owner's
/// rule of 2026-12-03, R505; the spec gives no level for a surface
/// lake). Until R505 the level lay 2 blocks under the lowest ground, so
/// the lava sat in a pit. The rim is Stone up to the same block, so the
/// lava is held on every side.
const SURFACE_LEVEL_OVER_GROUND: i32 = 1;

/// Blocks a surface basin is carved above the ground (APPROX).
///
/// The preliminary surface (Spec 2.3.3) is close to the top block, so
/// this clears the air over the basin.
const SURFACE_HEADROOM: i32 = 4;

/// Blocks of air over the lava of an underground lake (APPROX).
const UNDERGROUND_AIR: i32 = 3;

/// Blocks the underground ceiling lies under the lowest ground (L875).
///
/// The spec gives the rule as "below -5 relative to the surface".
const UNDERGROUND_DEPTH: i32 = 5;

/// The four horizontal steps from a column to its neighbours.
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One lava lake: a basin of lava in Stone, drawn from a chunk's roll.
///
/// The level is the Y of the surface of the lava: the lava fills every
/// block of the basin below it, and the air above it is open (surface) or
/// sealed (underground).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lake {
  /// Which of the two kinds this lake is.
  kind: LakeKind,
  /// The centre column, in block coordinates.
  centre_x: i32,
  /// The centre column, in block coordinates.
  centre_z: i32,
  /// The horizontal radius of the basin along x, in blocks.
  radius_x: i32,
  /// The horizontal radius of the basin along z, in blocks.
  radius_z: i32,
  /// The Y of the lava surface: the first block above the lava.
  level: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lake {
  /// The lava depth of column (`x`, `z`), or `None` outside the basin.
  ///
  /// The basin is an ellipse in the columns and a bowl in height, so the
  /// lava is deepest at the centre column and one block deep at the rim.
  fn depth(&self, x: i32, z: i32) -> Option<i32> {
    let dx = f64::from(x - self.centre_x) / f64::from(self.radius_x);
    let dz = f64::from(z - self.centre_z) / f64::from(self.radius_z);
    let scaled = dx * dx + dz * dz;
    if scaled >= 1.0 {
      return None;
    }
    let bowl = f64::from(BASIN_DEPTH) * (1.0 - scaled);
    Some(1 + bowl.floor() as i32)
  }

  /// Whether column (`x`, `z`) is outside the basin and beside it.
  fn is_rim(&self, x: i32, z: i32) -> bool {
    self.depth(x, z).is_none()
      && SIDES
        .iter()
        .any(|&(a, b)| self.depth(x + a, z + b).is_some())
  }

  /// The lowest Y the lake writes, in every column.
  fn bottom(&self) -> i32 {
    self.level - FLOOR_REACH
  }

  /// How far the lake's columns reach from its centre column.
  fn reach(&self) -> i32 {
    self.radius_x.max(self.radius_z) + 1
  }

  /// The lowest ground under the basin, and under its rim if `rim`.
  ///
  /// Every column the lake uses is read from `ground`, which is pure, so
  /// the value agrees in every chunk.
  fn lowest_ground(
    &self,
    ground: &dyn Fn(i32, i32) -> i32,
    rim: bool,
  ) -> i32 {
    let reach = self.reach();
    let mut lowest = i32::MAX;
    for z in self.centre_z - reach..=self.centre_z + reach {
      for x in self.centre_x - reach..=self.centre_x + reach {
        let counted =
          self.depth(x, z).is_some() || (rim && self.is_rim(x, z));
        if counted {
          lowest = lowest.min(ground(x, z));
        }
      }
    }
    lowest
  }

  /// The highest Y the lake writes in column (`x`, `z`), if any.
  ///
  /// A surface basin column is open to the ground plus the headroom. An
  /// underground one ends at its ceiling. A surface rim column is stone up
  /// to the level under the lava's surface, and an underground rim column
  /// is stone up to the ceiling.
  fn column_top(
    &self,
    x: i32,
    z: i32,
    ground: &dyn Fn(i32, i32) -> i32,
  ) -> Option<i32> {
    let ceiling = self.level + UNDERGROUND_AIR;
    if self.depth(x, z).is_some() {
      return Some(match self.kind {
        LakeKind::Surface => ground(x, z) + SURFACE_HEADROOM,
        LakeKind::Underground => ceiling,
      });
    }
    if !self.is_rim(x, z) {
      return None;
    }
    Some(match self.kind {
      LakeKind::Surface => self.level - 1,
      LakeKind::Underground => ceiling,
    })
  }

  /// The block the lake puts at (`x`, `y`, `z`), or `None` to keep it.
  ///
  /// `top` is the column's highest block from `column_top`. A basin column
  /// is stone under its lava, lava up to the level, and air above that. A
  /// rim column is stone. The ceiling of an underground lake is stone.
  fn block_at(&self, x: i32, y: i32, z: i32, top: i32) -> Option<BlockKind> {
    let stone = BlockKind::Rock(RockKind::Stone);
    if y < self.bottom() || y > top {
      return None;
    }
    let Some(depth) = self.depth(x, z) else {
      return Some(stone);
    };
    let floor = self.level - depth;
    if y < floor {
      Some(stone)
    } else if y < self.level {
      Some(BlockKind::Lava)
    } else if self.kind == LakeKind::Surface || y < top {
      Some(BlockKind::Air)
    } else {
      Some(stone)
    }
  }

  /// Writes the lake into the centre chunk of `region` (R369).
  ///
  /// Only the columns of the centre chunk are written, so a lake that
  /// starts in a neighbouring chunk is written by that chunk's own step.
  /// Blocks are written raw, the lava as its default source state.
  pub(crate) fn write(
    &self,
    region: &mut ChunkRegion,
    ground: &dyn Fn(i32, i32) -> i32,
  ) {
    let centre = region.center();
    let content = region.content();
    let reach = self.reach();
    let x0 = (self.centre_x - reach).max(centre.min_block_x());
    let x1 =
      (self.centre_x + reach).min(centre.min_block_x() + CHUNK_WIDTH - 1);
    let z0 = (self.centre_z - reach).max(centre.min_block_z());
    let z1 =
      (self.centre_z + reach).min(centre.min_block_z() + CHUNK_WIDTH - 1);
    let max_y = DimensionHeights::OVERWORLD.max_y();
    for z in z0..=z1 {
      for x in x0..=x1 {
        let Some(top) = self.column_top(x, z, ground) else {
          continue;
        };
        let top = top.min(max_y);
        for y in self.bottom()..=top {
          if let Some(kind) = self.block_at(x, y, z, top) {
            let state = content.blocks.default_state(kind);
            region.set_block(BlockPos::new(x, y, z), state);
          }
        }
      }
    }
  }

  /// The lake that `kind` starts in `source`, if its roll passes (R369).
  ///
  /// `rng` is the source chunk's stream for this kind. The draws are the
  /// chance, the centre column, the two radii, and for an underground lake
  /// one level. A surface lake needs its basin and rim at or above sea
  /// level (APPROX), and its level is `SURFACE_LEVEL_OVER_GROUND` over
  /// the lowest ground of its basin and rim, so its lava is level with
  /// that ground (R505). An underground lake's ceiling lies
  /// `UNDERGROUND_DEPTH` under the lowest ground of its basin (L875).
  pub(crate) fn draw(
    kind: LakeKind,
    rng: &mut Rng,
    source: ChunkPos,
    ground: &dyn Fn(i32, i32) -> i32,
  ) -> Option<Lake> {
    if !rng.chance(kind.chance()) {
      return None;
    }
    let width = CHUNK_WIDTH as u32;
    let centre_x = source.min_block_x() + rng.below(width) as i32;
    let centre_z = source.min_block_z() + rng.below(width) as i32;
    let radius_x = rng.range_i32(RADIUS_MIN, RADIUS_MAX);
    let radius_z = rng.range_i32(RADIUS_MIN, RADIUS_MAX);
    let mut lake = Lake {
      kind,
      centre_x,
      centre_z,
      radius_x,
      radius_z,
      level: 0,
    };
    match kind {
      LakeKind::Surface => {
        let lowest = lake.lowest_ground(ground, true);
        if lowest < SEA_LEVEL {
          return None;
        }
        lake.level = lowest + SURFACE_LEVEL_OVER_GROUND;
        if lake.level < MIN_LEVEL {
          return None;
        }
      }
      LakeKind::Underground => {
        let lowest = lake.lowest_ground(ground, false);
        let highest = lowest - UNDERGROUND_DEPTH - UNDERGROUND_AIR;
        if MIN_LEVEL > highest {
          return None;
        }
        lake.level = rng.range_i32(MIN_LEVEL, highest);
      }
    }
    Some(lake)
  }
}

/// Places the lava lakes of Spec 2.10.5 into the centre chunk of `region`.
///
/// Each kind rolls in every chunk within `SOURCE_RADIUS` of the centre
/// (L875). The lakes are placed in the order of `LakeKind::ALL`, then by
/// source chunk, so the result depends only on the seed and the ground.
pub(crate) fn place(
  region: &mut ChunkRegion,
  seed: i64,
  ground: &dyn Fn(i32, i32) -> i32,
) {
  let centre = region.center();
  for kind in LakeKind::ALL {
    for dz in -SOURCE_RADIUS..=SOURCE_RADIUS {
      for dx in -SOURCE_RADIUS..=SOURCE_RADIUS {
        let source = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut rng = Rng::for_chunk(seed, kind.salt(), source);
        if let Some(lake) = Lake::draw(kind, &mut rng, source, ground) {
          lake.write(region, ground);
        }
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    place, Lake, LakeKind, MIN_LEVEL, SEA_LEVEL, UNDERGROUND_AIR,
    UNDERGROUND_DEPTH,
  };
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// The height of the flat ground of the test regions (R369).
  const GROUND: i32 = 70;

  /// A region whose nine chunks are stone up to `GROUND`, with air above.
  fn stone_region() -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=GROUND {
              chunk.set_raw(lx, y, lz, stone, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  /// The flat ground of the test regions.
  fn flat(_x: i32, _z: i32) -> i32 {
    GROUND
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// Whether the block at `pos` is lava.
  fn is_lava(region: &ChunkRegion, pos: BlockPos) -> bool {
    kind(region, pos) == BlockKind::Lava
  }

  /// Whether `k` is a solid block: neither air, water nor lava.
  fn is_solid(k: BlockKind) -> bool {
    !matches!(k, BlockKind::Air | BlockKind::Water | BlockKind::Lava)
  }

  /// A lake built from its fields, for the tests of this module.
  ///
  /// The radius along x is `radius`, and along z it is one less, so the
  /// basin is not round.
  fn lake_at(
    kind: LakeKind,
    centre_x: i32,
    centre_z: i32,
    radius: i32,
    level: i32,
  ) -> Lake {
    Lake {
      kind,
      centre_x,
      centre_z,
      radius_x: radius,
      radius_z: radius - 1,
      level,
    }
  }

  /// A surface lake at column (8, 8), radii 4 and 3, level 71: its lava
  /// is level with the flat ground at 70, as `Lake::draw` places it
  /// (R505).
  fn surface_lake() -> Lake {
    lake_at(LakeKind::Surface, 8, 8, 4, GROUND + 1)
  }

  /// An underground lake at column (8, 8), radii 4 and 3, level 50.
  ///
  /// Its ceiling is Y 53, which is 17 blocks under the flat ground.
  fn underground_lake() -> Lake {
    lake_at(LakeKind::Underground, 8, 8, 4, 50)
  }

  /// The first seed whose `kind` lake starts in chunk (0, 0), on flat
  /// ground. The chunk's own stream decides it, so the search is cheap.
  fn seed_with_a_lake(kind: LakeKind) -> i64 {
    let source = ChunkPos::new(0, 0);
    (1..=1_000_000_i64)
      .find(|&seed| {
        let mut rng = Rng::for_chunk(seed, kind.salt(), source);
        Lake::draw(kind, &mut rng, source, &flat).is_some()
      })
      .expect("a seed of 1 to 1000000 starts a lake")
  }

  #[test]
  fn r369_a_surface_lake_has_one_flat_level() {
    let mut region = stone_region();
    surface_lake().write(&mut region, &flat);
    let level = surface_lake().level;
    let mut lava_columns = 0;
    for z in 0..16 {
      for x in 0..16 {
        let top = (0..=GROUND)
          .rev()
          .find(|&y| is_lava(&region, BlockPos::new(x, y, z)));
        let Some(top) = top else {
          continue;
        };
        lava_columns += 1;
        assert_eq!(top, level - 1, "column ({x}, {z}) tops out at {top}");
        let above = BlockPos::new(x, top + 1, z);
        assert_eq!(kind(&region, above), BlockKind::Air);
      }
    }
    assert!(lava_columns > 0, "the surface lake placed no lava");
  }

  #[test]
  fn r505_a_drawn_surface_lake_is_level_with_flat_ground() {
    // The owner's rule: the surface of a lava lake is level with the
    // terrain. On flat ground the top lava block is the ground block.
    let seed = seed_with_a_lake(LakeKind::Surface);
    let source = ChunkPos::new(0, 0);
    let mut rng = Rng::for_chunk(seed, LakeKind::Surface.salt(), source);
    let lake = Lake::draw(LakeKind::Surface, &mut rng, source, &flat)
      .expect("the seed draws a surface lake");
    assert_eq!(lake.level, GROUND + 1);
    let mut region = stone_region();
    lake.write(&mut region, &flat);
    let mut lava_columns = 0;
    for z in 0..16 {
      for x in 0..16 {
        if lake.depth(x, z).is_none() {
          continue;
        }
        lava_columns += 1;
        let top = BlockPos::new(x, GROUND, z);
        assert!(is_lava(&region, top), "no lava at the ground in {top:?}");
        let above = BlockPos::new(x, GROUND + 1, z);
        assert_eq!(kind(&region, above), BlockKind::Air, "{above:?}");
      }
    }
    assert!(lava_columns > 0, "the lake has no column in the centre chunk");
  }

  #[test]
  fn r505_a_surface_lake_takes_the_lowest_ground_of_basin_and_rim() {
    // On a slope the level follows the lowest column the lake uses, so
    // no rim column lies under the lava.
    let slope = |x: i32, _: i32| GROUND + x.div_euclid(2);
    let seed = seed_with_a_lake(LakeKind::Surface);
    let source = ChunkPos::new(0, 0);
    let mut rng = Rng::for_chunk(seed, LakeKind::Surface.salt(), source);
    let lake = Lake::draw(LakeKind::Surface, &mut rng, source, &slope)
      .expect("the seed draws a surface lake on the slope");
    let lowest = lake.lowest_ground(&slope, true);
    assert_eq!(lake.level, lowest + 1);
    let reach = lake.reach();
    for z in lake.centre_z - reach..=lake.centre_z + reach {
      for x in lake.centre_x - reach..=lake.centre_x + reach {
        if lake.is_rim(x, z) {
          let top = lake.column_top(x, z, &slope).expect("a rim column");
          assert_eq!(top, lake.level - 1, "the rim holds the lava");
          assert!(slope(x, z) >= top, "rim ({x}, {z}) is under the lava");
        }
      }
    }
  }

  #[test]
  fn r505_the_rim_of_a_level_lake_holds_the_lava() {
    // Beside every lava block of the top layer lies lava or a solid
    // block, in all four directions, so the lake cannot run out.
    let mut region = stone_region();
    let lake = surface_lake();
    lake.write(&mut region, &flat);
    let top = lake.level - 1;
    assert_eq!(top, GROUND);
    for z in 1..15 {
      for x in 1..15 {
        if !is_lava(&region, BlockPos::new(x, top, z)) {
          continue;
        }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
          let side = kind(&region, BlockPos::new(x + dx, top, z + dz));
          assert!(
            side == BlockKind::Lava || is_solid(side),
            "the lava at ({x}, {z}) is open toward ({dx}, {dz})"
          );
        }
      }
    }
  }

  #[test]
  fn r369_an_underground_lake_has_one_flat_level() {
    let mut region = stone_region();
    underground_lake().write(&mut region, &flat);
    let level = underground_lake().level;
    let mut lava_columns = 0;
    for z in 0..16 {
      for x in 0..16 {
        let top = (0..=GROUND)
          .rev()
          .find(|&y| is_lava(&region, BlockPos::new(x, y, z)));
        let Some(top) = top else {
          continue;
        };
        lava_columns += 1;
        assert_eq!(top, level - 1, "column ({x}, {z}) tops out at {top}");
      }
    }
    assert!(lava_columns > 0, "the underground lake placed no lava");
  }

  #[test]
  fn r369_the_rim_of_a_surface_lake_is_solid() {
    let mut region = stone_region();
    surface_lake().write(&mut region, &flat);
    let level = surface_lake().level;
    for z in 0..16 {
      for x in 0..16 {
        for y in level - 6..level {
          let here = BlockPos::new(x, y, z);
          if kind(&region, here) != BlockKind::Lava {
            continue;
          }
          let below = BlockPos::new(x, y - 1, z);
          let under = kind(&region, below);
          let held = is_solid(under) || under == BlockKind::Lava;
          assert!(held, "open floor at {below:?}");
          for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let side = BlockPos::new(x + a, y, z + b);
            let k = kind(&region, side);
            assert!(!matches!(k, BlockKind::Air), "open side at {side:?}");
            assert_ne!(k, BlockKind::Water, "water beside lava at {side:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r369_an_underground_lake_is_sealed_in_stone() {
    let mut region = stone_region();
    underground_lake().write(&mut region, &flat);
    let level = underground_lake().level;
    let mut chamber = 0;
    for z in 0..16 {
      for x in 0..16 {
        for y in level..level + UNDERGROUND_AIR {
          let here = BlockPos::new(x, y, z);
          if kind(&region, here) != BlockKind::Air {
            continue;
          }
          chamber += 1;
          let above = BlockPos::new(x, y + 1, z);
          if y + 1 == level + UNDERGROUND_AIR {
            let ceiling = kind(&region, above);
            assert!(is_solid(ceiling), "no ceiling at {above:?}");
          }
          for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let side = BlockPos::new(x + a, y, z + b);
            let k = kind(&region, side);
            let open = matches!(k, BlockKind::Lava | BlockKind::Water);
            assert!(!open, "the chamber opens at {side:?}");
          }
        }
      }
    }
    assert!(chamber > 0, "the underground lake left no air");
    let ceiling = BlockPos::new(8, level + UNDERGROUND_AIR, 8);
    assert!(is_solid(kind(&region, ceiling)), "no stone ceiling");
  }

  #[test]
  fn r369_the_same_seed_gives_the_same_lake() {
    let seed = seed_with_a_lake(LakeKind::Surface);
    let source = ChunkPos::new(0, 0);
    let first = Lake::draw(
      LakeKind::Surface,
      &mut Rng::for_chunk(seed, LakeKind::Surface.salt(), source),
      source,
      &flat,
    );
    let second = Lake::draw(
      LakeKind::Surface,
      &mut Rng::for_chunk(seed, LakeKind::Surface.salt(), source),
      source,
      &flat,
    );
    assert_eq!(first, second, "one seed drew two different lakes");
    let mut a = stone_region();
    let mut b = stone_region();
    place(&mut a, seed, &flat);
    place(&mut b, seed, &flat);
    let mut lava = 0;
    for y in -64..=GROUND {
      for z in 0..16 {
        for x in 0..16 {
          let pos = BlockPos::new(x, y, z);
          assert_eq!(kind(&a, pos), kind(&b, pos), "at {pos:?}");
          if kind(&a, pos) == BlockKind::Lava {
            lava += 1;
          }
        }
      }
    }
    assert!(lava > 0, "the seeded lake did not reach the centre");
  }

  #[test]
  fn r369_an_underground_lake_sits_five_blocks_under_the_surface() {
    let seed = seed_with_a_lake(LakeKind::Underground);
    let source = ChunkPos::new(0, 0);
    let rolling = |x: i32, z: i32| 80 + (x + z).rem_euclid(5);
    let mut rng = Rng::for_chunk(seed, LakeKind::Underground.salt(), source);
    let lake = Lake::draw(LakeKind::Underground, &mut rng, source, &rolling)
      .expect("the seeded underground lake is drawn");
    let reach = lake.reach();
    let mut checked = 0;
    for z in lake.centre_z - reach..=lake.centre_z + reach {
      for x in lake.centre_x - reach..=lake.centre_x + reach {
        if lake.depth(x, z).is_none() {
          continue;
        }
        checked += 1;
        let ceiling = lake.level + UNDERGROUND_AIR;
        assert!(
          ceiling <= rolling(x, z) - UNDERGROUND_DEPTH,
          "ceiling {ceiling} is not 5 under the ground at ({x}, {z})"
        );
      }
    }
    assert!(checked > 0, "the basin has no columns");
  }

  #[test]
  fn r369_no_surface_lake_lies_under_the_sea() {
    let seed = seed_with_a_lake(LakeKind::Surface);
    let source = ChunkPos::new(0, 0);
    let low = |_: i32, _: i32| SEA_LEVEL - 1;
    let mut rng = Rng::for_chunk(seed, LakeKind::Surface.salt(), source);
    let lake = Lake::draw(LakeKind::Surface, &mut rng, source, &low);
    assert!(lake.is_none(), "a surface lake was drawn under the sea");
  }

  #[test]
  fn r369_a_lake_writes_only_the_centre_chunk() {
    let mut region = stone_region();
    let edge = lake_at(LakeKind::Surface, 0, 0, 4, GROUND - 2);
    let outside = |region: &ChunkRegion| -> Vec<BlockKind> {
      let mut kinds = Vec::new();
      for z in -16..32 {
        for x in -16..32 {
          if (0..16).contains(&x) && (0..16).contains(&z) {
            continue;
          }
          for y in -64..=GROUND {
            kinds.push(kind(region, BlockPos::new(x, y, z)));
          }
        }
      }
      kinds
    };
    let before = outside(&region);
    edge.write(&mut region, &flat);
    assert_eq!(outside(&region), before, "a neighbour chunk changed");
  }

  #[test]
  fn r369_a_lake_leaves_the_unbreakable_layer_alone() {
    let mut region = stone_region();
    let deepest = lake_at(LakeKind::Underground, 8, 8, 4, MIN_LEVEL);
    deepest.write(&mut region, &flat);
    for y in -64..-59 {
      for z in 0..16 {
        for x in 0..16 {
          let pos = BlockPos::new(x, y, z);
          assert_eq!(
            kind(&region, pos),
            BlockKind::Rock(RockKind::Stone),
            "the layer at {pos:?} changed"
          );
        }
      }
    }
  }
}
