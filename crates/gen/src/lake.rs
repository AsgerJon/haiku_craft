//! Lake: the lava lakes of Spec 2.10.5, a basin with a solid rim (R369).
//!
//! A lake is a basin of lava in Stone. The lava fills the bottom of the
//! basin up to one flat level, and the basin is enclosed by Stone on its
//! sides and floor [L875]. A surface lake is open to the sky, and its lava
//! is level with the lowest ground of its basin, its rim and the columns
//! beside the rim (the owner's rule, R505, R657). Higher ground is cut away
//! to meet it: over basin and rim all of it, and beyond them in a bank that
//! climbs outward (`BANK`). So the rim never stands above the ground beside
//! it. An underground lake is sealed in Stone, with its ceiling 5 blocks or
//! more under the surface [L875, L683].
//!
//! Each chunk rolls each kind for the chunks around it (1 in 200 for
//! surface, 1 in 9 for underground, [L875]). A lake belongs to the chunk
//! its roll came from. Its shape is a pure function of the seed, that chunk
//! and the land as the terrain makes it, so every chunk that the lake
//! reaches writes the same blocks in its own columns, and the lake agrees
//! across chunk borders. Only the centre chunk is written.
//!
//! The land of a surface lake is `TerrainShaper::land_surface`, the real
//! top of each column. Until R657 it was the preliminary surface (Spec
//! 2.3.3), which leaves the fine noise out: the real ground lies up to ten
//! blocks higher or lower, so most lakes stood out of the ground or lay in
//! a pit. An underground lake still goes by the preliminary surface. What
//! the carvers cut is not counted: a ravine or the mouth of a cave right
//! beside a rim can still lay it bare.
//!
//! What grows in a chunk reaches into the chunks beside it, and stands on
//! the ground that it finds there. If that chunk is decorated first, a lake
//! would take the ground away under it. So the columns that a lake changes
//! are closed to all that grows from another chunk (`columns_beside`;
//! R657), and the land is the same whichever chunk comes first.
//!
//! APPROX values, where the spec gives none: the basin radii (3 to 6
//! blocks), the basin depth (lava 1 to 5 blocks), the bank, the greatest
//! cut, and the air of an underground lake (3 blocks). The level of a
//! surface lake is the owner's rule (R505): the spec gives none. The
//! underground rule reads "below -5 relative to the surface" as a ceiling 5
//! blocks under the lowest ground of the basin.
//! The lower limit of the lake level keeps the floor above the unbreakable
//! layer, which is gone at Y -59 and above [L426].
//!
//! Gaps: the spec names no surface water lake and no water basin, so no
//! water lake is built. The water of the sea-level fill (L423, L499) and
//! of the aquifers (Spec 2.4) is the water that exists. A surface lake
//! lies only where all the ground that it is level with is at or above sea
//! level (APPROX: the spec does not say how a lake meets the sea), so no
//! lava is ever placed beside the sea. No fluid flow is simulated at
//! generation. The sulfur springs and pools of the Sulfur Caves (L889,
//! L897) are not built. A superflat world has no lakes, as it has no step
//! of the decoration at all (R665).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::cell_box::CellBox;
use crate::lake_cut::{open_to_sky, LakeCut};
use crate::lake_kind::LakeKind;
use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks in each direction that are searched for the underground lakes
/// that cut the centre chunk.
///
/// A lake with its bank reaches at most 13 blocks from its centre column
/// (`RADIUS_MAX`, the rim, `BANK`). A start two chunks away has its centre
/// 17 blocks or more from the centre chunk, so the 3 by 3 chunks around the
/// centre are all that can cut it (R369, R657).
const SOURCE_RADIUS: i32 = 1;

/// Chunks in each direction that are searched for surface lakes: those that
/// cut a chunk beside the centre count too, since what grows in the centre
/// chunk reaches there (R657).
const BESIDE_RADIUS: i32 = SOURCE_RADIUS + 1;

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
/// lava takes the place of the lowest ground block of the basin, the rim
/// and the columns beside the rim, and the lava surface is level with the
/// terrain there (the owner's rule of 2026-12-03, R505, R657; the spec
/// gives no level for a surface lake). Until R505 the level lay 2 blocks
/// under the lowest ground, so the lava sat in a pit. The rim is Stone up
/// to the same block, so the lava is held on every side.
const SURFACE_LEVEL_OVER_GROUND: i32 = 1;

/// Steps from the basin to the columns beside the rim, whose ground counts
/// for the level: a rim that is level with them never stands out (R657).
const SHORE: i32 = 2;

/// How far the ground may stand over the rim, in blocks, in the columns
/// beside it and in each ring farther out (APPROX, R657).
///
/// The owner asks for higher ground to be "cut away to meet it". The first
/// two steps are of one block, so he can walk out of it, and then the bank
/// grows steep, or it would not catch up with a hillside.
const BANK: [i32; 6] = [1, 2, 4, 6, 8, 10];

/// The most that is cut away over the rim, in blocks (APPROX, R657).
///
/// Where the ground of basin, rim and shore is more uneven, no lake is
/// made: it would be a quarry in the side of a mountain.
const MAX_CUT: i32 = 10;

/// Blocks of air over the lava of an underground lake (APPROX).
const UNDERGROUND_AIR: i32 = 3;

/// Blocks the underground ceiling lies under the lowest ground (L875).
///
/// The spec gives the rule as "below -5 relative to the surface".
const UNDERGROUND_DEPTH: i32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One lava lake: a basin of lava in Stone, drawn from a chunk's roll.
///
/// The level is the Y of the surface of the lava: the lava fills every
/// block of the basin below it, and the air above it is open (surface) or
/// sealed (underground).
#[derive(Clone, Debug, PartialEq, Eq)]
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
  /// The columns of the bank whose ground is too high, row by row; none
  /// for an underground lake (R657).
  cuts: Vec<LakeCut>,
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

  /// How many steps from column to column, by their sides, lie between
  /// column (`x`, `z`) and the basin: 0 in the basin, 1 on the rim. `None`
  /// when it is farther than `most` steps (R657).
  fn steps(&self, x: i32, z: i32, most: i32) -> Option<i32> {
    (0..=most).find(|&n| {
      (-n..=n).any(|a| {
        let b = n - a.abs();
        self.depth(x + a, z + b).is_some()
          || self.depth(x + a, z - b).is_some()
      })
    })
  }

  /// The lowest Y the lake writes, in every column.
  fn bottom(&self) -> i32 {
    self.level - FLOOR_REACH
  }

  /// The highest Y the lake writes in every column of basin and rim: the
  /// top of the lava, or the ceiling of an underground lake.
  fn top(&self) -> i32 {
    match self.kind {
      LakeKind::Surface => self.level - 1,
      LakeKind::Underground => self.level + UNDERGROUND_AIR,
    }
  }

  /// How far the columns of basin and rim reach from the centre column.
  fn reach(&self) -> i32 {
    self.radius_x.max(self.radius_z) + 1
  }

  /// The columns of the square that reaches `reach` blocks from the centre
  /// column, row by row.
  fn square(&self, reach: i32) -> impl Iterator<Item = (i32, i32)> {
    let (cx, cz) = (self.centre_x, self.centre_z);
    (cz - reach..=cz + reach)
      .flat_map(move |z| (cx - reach..=cx + reach).map(move |x| (x, z)))
  }

  /// The lowest ground under the basin, for an underground lake.
  ///
  /// Every column the lake uses is read from `ground`, which is pure, so
  /// the value agrees in every chunk.
  fn lowest_ground(&self, ground: &dyn Fn(i32, i32) -> i32) -> i32 {
    self
      .square(self.reach())
      .filter(|&(x, z)| self.depth(x, z).is_some())
      .map(|(x, z)| ground(x, z))
      .min()
      .expect("the basin holds its centre column")
  }

  /// The lowest ground under the basin, the rim and the columns beside the
  /// rim, for a surface lake (R657). `None` where no such lake can lie:
  /// some of that ground is under the sea, or it is too uneven (`MAX_CUT`).
  fn shore_ground(
    &self,
    ground: &dyn Fn(i32, i32) -> i32,
  ) -> Option<i32> {
    let (mut lowest, mut highest) = (i32::MAX, i32::MIN);
    for (x, z) in self.square(self.reach() + 1) {
      if self.steps(x, z, SHORE).is_none() {
        continue;
      }
      let here = ground(x, z);
      if here < SEA_LEVEL {
        return None;
      }
      lowest = lowest.min(here);
      highest = highest.max(here);
    }
    (highest - lowest <= MAX_CUT).then_some(lowest)
  }

  /// The columns of the bank whose ground stands higher than it may, for
  /// the level that the lake has now (R657).
  fn bank(&self, ground: &dyn Fn(i32, i32) -> i32) -> Vec<LakeCut> {
    let rings = BANK.len() as i32;
    let mut cuts = Vec::new();
    for (x, z) in self.square(self.reach() + rings) {
      // Basin and rim are cleared whole, and come before the first ring.
      let ring = self
        .steps(x, z, 1 + rings)
        .and_then(|steps| usize::try_from(steps - SHORE).ok());
      let Some(ring) = ring else {
        continue;
      };
      let limit = self.level - 1 + BANK[ring];
      let here = ground(x, z);
      if here > limit {
        cuts.push(LakeCut {
          x,
          z,
          ground: here,
          limit,
        });
      }
    }
    cuts
  }

  /// The block the lake puts at (`x`, `y`, `z`), a cell of basin or rim
  /// between `bottom` and `top`.
  ///
  /// A basin column is stone under its lava, lava up to the level, and air
  /// above that. A rim column is stone. The ceiling of an underground lake
  /// is stone.
  fn block_at(&self, x: i32, y: i32, z: i32) -> BlockKind {
    let stone = BlockKind::Rock(RockKind::Stone);
    let Some(depth) = self.depth(x, z) else {
      return stone;
    };
    if y < self.level - depth {
      stone
    } else if y < self.level {
      BlockKind::Lava
    } else if y < self.top() {
      BlockKind::Air
    } else {
      stone
    }
  }

  /// Writes the lake into the centre chunk of `region` (R369).
  ///
  /// Only the columns of the centre chunk are written, so a lake that
  /// starts in a neighbouring chunk is written by that chunk's own step.
  /// Blocks are written raw, the lava as its default source state. A
  /// surface lake is opened to the sky and its bank is cut (R657).
  pub(crate) fn write(&self, region: &mut ChunkRegion) {
    let centre = region.center();
    let content = region.content();
    for (x, z) in self.square(self.reach()) {
      let here = BlockPos::new(x, 0, z).chunk() == centre;
      if !here || self.steps(x, z, 1).is_none() {
        continue;
      }
      for y in self.bottom()..=self.top() {
        let state = content.blocks.default_state(self.block_at(x, y, z));
        region.set_block(BlockPos::new(x, y, z), state);
      }
      if self.kind == LakeKind::Surface {
        open_to_sky(region, x, z, self.top());
      }
    }
    for cut in self.cuts.iter().filter(|cut| cut.chunk() == centre) {
      cut.write(region);
    }
  }

  /// The columns that a surface lake changes in the eight chunks beside
  /// `centre`, as boxes of one row each, of which only x and z count
  /// (R657).
  ///
  /// Nothing that grows in the chunk `centre` may take a cell there: if
  /// this chunk is decorated before the other, that would stand on ground
  /// that the lake then takes away. An underground lake closes nothing.
  pub(crate) fn columns_beside(&self, centre: ChunkPos) -> Vec<CellBox> {
    if self.kind == LakeKind::Underground {
      return Vec::new();
    }
    let mut columns: Vec<(i32, i32)> = self
      .square(self.reach())
      .filter(|&(x, z)| self.steps(x, z, 1).is_some())
      .chain(self.cuts.iter().map(|cut| (cut.x, cut.z)))
      .filter(|&(x, z)| {
        let chunk = BlockPos::new(x, 0, z).chunk();
        let (dx, dz) = (chunk.x - centre.x, chunk.z - centre.z);
        dx.abs().max(dz.abs()) == 1
      })
      .collect();
    columns.sort_unstable_by_key(|&(x, z)| (z, x));
    let mut rows: Vec<CellBox> = Vec::new();
    for (x, z) in columns {
      match rows.last_mut() {
        Some(row) if row.lo[2] == z && row.hi[0] + 1 == x => row.hi[0] = x,
        _ => {
          let cell = [x, self.level, z];
          rows.push(CellBox::new(cell, cell));
        }
      }
    }
    rows
  }

  /// The lake that `kind` starts in `source`, if its roll passes (R369).
  ///
  /// `rng` is the source chunk's stream for this kind. The draws are the
  /// chance, the centre column, the two radii, and for an underground lake
  /// one level. The level of a surface lake is `SURFACE_LEVEL_OVER_GROUND`
  /// over its lowest ground (`shore_ground`), so its lava is level with
  /// that ground (R505, R657). An underground lake's ceiling lies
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
      cuts: Vec::new(),
    };
    match kind {
      LakeKind::Surface => {
        let lowest = lake.shore_ground(ground)?;
        lake.level = lowest + SURFACE_LEVEL_OVER_GROUND;
        lake.cuts = lake.bank(ground);
      }
      LakeKind::Underground => {
        let lowest = lake.lowest_ground(ground);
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

/// The lava lakes of Spec 2.10.5 that change the chunk `centre`, and the
/// surface lakes that change one beside it, in the order in which they are
/// written.
///
/// Each kind rolls in every chunk around the centre (L875). The lakes come
/// in the order of `LakeKind::ALL`, then by source chunk, so the result
/// depends only on the seed and the ground. `land` is the real top of a
/// column, for the surface lakes (R657), and `ground` the preliminary
/// surface, for the underground ones.
pub(crate) fn lakes_near(
  seed: i64,
  centre: ChunkPos,
  ground: &dyn Fn(i32, i32) -> i32,
  land: &dyn Fn(i32, i32) -> i32,
) -> Vec<Lake> {
  let mut lakes = Vec::new();
  for kind in LakeKind::ALL {
    let (radius, top) = match kind {
      LakeKind::Surface => (BESIDE_RADIUS, land),
      LakeKind::Underground => (SOURCE_RADIUS, ground),
    };
    for dz in -radius..=radius {
      for dx in -radius..=radius {
        let source = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut rng = Rng::for_chunk(seed, kind.salt(), source);
        lakes.extend(Lake::draw(kind, &mut rng, source, top));
      }
    }
  }
  lakes
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    lakes_near, Lake, LakeKind, BANK, MAX_CUT, MIN_LEVEL, SEA_LEVEL,
    UNDERGROUND_AIR, UNDERGROUND_DEPTH,
  };
  use crate::cell_box::CellBox;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, HeightmapKind, World};

  /// The height of the flat ground of the test regions (R369).
  const GROUND: i32 = 70;

  /// A region whose nine chunks are stone up to `GROUND`, with air above.
  fn stone_region() -> ChunkRegion {
    region_at(ChunkPos::new(0, 0), &flat)
  }

  /// The nine chunks around `centre`: stone up to the height that `ground`
  /// gives each column, with air above.
  fn region_at(
    centre: ChunkPos,
    ground: &dyn Fn(i32, i32) -> i32,
  ) -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            let x = pos.min_block_x() + i32::from(lx);
            let z = pos.min_block_z() + i32::from(lz);
            for y in -64..=ground(x, z) {
              chunk.set_raw(lx, y, lz, stone, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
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
      cuts: Vec::new(),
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
    surface_lake().write(&mut region);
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
    lake.write(&mut region);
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

  /// The surface lake of the first seed that starts one in chunk (0, 0) on
  /// the land `ground`.
  fn drawn_on(ground: &dyn Fn(i32, i32) -> i32) -> Lake {
    let source = ChunkPos::new(0, 0);
    (1..=1_000_000_i64)
      .find_map(|seed| {
        let kind = LakeKind::Surface;
        let mut rng = Rng::for_chunk(seed, kind.salt(), source);
        Lake::draw(kind, &mut rng, source, ground)
      })
      .expect("a seed of 1 to 1000000 starts a lake")
  }

  /// A hillside that climbs one block in two columns to the east.
  fn slope(x: i32, _z: i32) -> i32 {
    GROUND + x.div_euclid(2)
  }

  /// A steep hillside that climbs toward the south and the east.
  fn steep(x: i32, z: i32) -> i32 {
    GROUND + 20 + (x + z).div_euclid(3)
  }

  /// The Y of the top block of column (`x`, `z`) of `region`.
  fn top_of(region: &ChunkRegion, x: i32, z: i32) -> i32 {
    region.height(HeightmapKind::WorldSurface, x, z) - 1
  }

  #[test]
  fn r657_a_surface_lake_is_level_with_the_lowest_ground_round_it() {
    for ground in [&slope as &dyn Fn(i32, i32) -> i32, &steep] {
      let lake = drawn_on(ground);
      let reach = lake.reach() + 1;
      let lowest = lake
        .square(reach)
        .filter(|&(x, z)| lake.steps(x, z, 2).is_some())
        .map(|(x, z)| ground(x, z))
        .min();
      assert_eq!(lowest, Some(lake.level - 1));
    }
  }

  #[test]
  fn r657_no_rim_on_a_slope_stands_above_the_ground_beside_it() {
    // The owner's picture: flush uphill, a block too high downhill. The
    // lake is written by every chunk that it reaches, each on its own.
    for ground in [&slope as &dyn Fn(i32, i32) -> i32, &steep] {
      let lake = drawn_on(ground);
      let (mut lava, mut rims) = (0, 0);
      for cz in -1..=1 {
        for cx in -1..=1 {
          let centre = ChunkPos::new(cx, cz);
          let mut region = region_at(centre, ground);
          lake.write(&mut region);
          for (x, z) in lake.square(lake.reach() + 6) {
            if BlockPos::new(x, 0, z).chunk() != centre {
              continue;
            }
            let top = top_of(&region, x, z);
            let over = top - (lake.level - 1);
            match lake.steps(x, z, 7) {
              Some(0) => {
                lava += 1;
                assert_eq!(over, 0, "lava at ({x}, {z})");
                assert!(is_lava(&region, BlockPos::new(x, top, z)));
              }
              Some(1) => {
                rims += 1;
                assert_eq!(over, 0, "rim at ({x}, {z})");
              }
              Some(2) => {
                assert!((0..=1).contains(&over), "beside: {over}");
              }
              Some(n) => {
                let most = BANK[n as usize - 2];
                assert!(over <= most, "{n} steps out: {over}");
                assert!(top <= ground(x, z), "nothing is heaped up");
              }
              None => assert_eq!(top, ground(x, z), "({x}, {z})"),
            }
          }
        }
      }
      assert!(lava > 10 && rims > 10, "{lava} of lava, {rims} of rim");
    }
  }

  #[test]
  fn r657_no_lake_lies_where_the_ground_is_too_uneven() {
    // A cliff through every lake that starts in the chunk.
    let cliff = |over: i32| move |x: i32, _: i32| {
      if x.rem_euclid(4) < 2 {
        GROUND
      } else {
        GROUND + over
      }
    };
    let source = ChunkPos::new(0, 0);
    let made = |over: i32| {
      let ground = cliff(over);
      (1..=4_000_i64)
        .filter(|&seed| {
          let kind = LakeKind::Surface;
          let mut rng = Rng::for_chunk(seed, kind.salt(), source);
          Lake::draw(kind, &mut rng, source, &ground).is_some()
        })
        .count()
    };
    assert!(made(MAX_CUT) > 0, "the greatest cut is still made");
    assert_eq!(made(MAX_CUT + 1), 0, "one block more is too much");
  }

  #[test]
  fn r657_the_columns_that_a_lake_changes_are_closed_from_beside() {
    let lake = drawn_on(&steep);
    let mut closed = 0;
    for cz in -1..=1 {
      for cx in -1..=1 {
        let centre = ChunkPos::new(cx, cz);
        let rows = lake.columns_beside(centre);
        for z in centre.min_block_z() - 16..centre.min_block_z() + 32 {
          for x in centre.min_block_x() - 16..centre.min_block_x() + 32 {
            let at = BlockPos::new(x, lake.level, z);
            let held = rows.iter().any(|r: &CellBox| r.contains(at));
            let basin = lake.steps(x, z, 1).is_some();
            let cut = lake.cuts.iter().any(|c| (c.x, c.z) == (x, z));
            let own = at.chunk() == centre;
            assert_eq!(held, !own && (basin || cut), "{at:?}, {centre:?}");
            closed += u32::from(held);
          }
        }
      }
    }
    assert!(closed > 0, "the lake reaches no neighbour");
    let under = underground_lake().columns_beside(ChunkPos::new(1, 0));
    assert!(under.is_empty(), "nothing over an underground lake is closed");
  }

  #[test]
  fn r657_every_chunk_near_a_lake_knows_the_same_lake() {
    // The seed starts a lake in chunk (0, 0). All chunks that it may
    // reach, and those beside them, draw it alike.
    let seed = seed_with_a_lake(LakeKind::Surface);
    let source = ChunkPos::new(0, 0);
    let mut rng = Rng::for_chunk(seed, LakeKind::Surface.salt(), source);
    let lake = Lake::draw(LakeKind::Surface, &mut rng, source, &flat)
      .expect("the seed draws a surface lake");
    for dz in -2..=2 {
      for dx in -2..=2 {
        let near = lakes_near(seed, ChunkPos::new(dx, dz), &flat, &flat);
        assert!(near.contains(&lake), "from ({dx}, {dz})");
      }
    }
  }

  #[test]
  fn r505_the_rim_of_a_level_lake_holds_the_lava() {
    // Beside every lava block of the top layer lies lava or a solid
    // block, in all four directions, so the lake cannot run out.
    let mut region = stone_region();
    let lake = surface_lake();
    lake.write(&mut region);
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
    underground_lake().write(&mut region);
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
    surface_lake().write(&mut region);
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
    underground_lake().write(&mut region);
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
    for region in [&mut a, &mut b] {
      for lake in lakes_near(seed, source, &flat, &flat) {
        lake.write(region);
      }
    }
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
    edge.write(&mut region);
    assert_eq!(outside(&region), before, "a neighbour chunk changed");
  }

  #[test]
  fn r369_a_lake_leaves_the_unbreakable_layer_alone() {
    let mut region = stone_region();
    let deepest = lake_at(LakeKind::Underground, 8, 8, 4, MIN_LEVEL);
    deepest.write(&mut region);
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
