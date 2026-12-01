//! The structure starts stage: placing the structures that reach a chunk
//! (Spec 3.1.4, L1048 to L1058).
//!
//! Before a chunk's decoration runs its steps, `collect` fixes every start
//! that reaches the centre chunk. The candidates of the nine chunks around
//! the centre are tested through their set's placement, frequency and
//! exclusion, then through the biome gate of their types, and the origin
//! of each footprint is drawn from the seed. A footprint may cross into a
//! neighbour. That neighbour derives the same start from the same seed
//! and writes its own columns, so a footprint is written on every chunk
//! it crosses, each chunk by its own decoration (R351).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::{Biome, BlockKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::adaptation::Adaptation;
use crate::feature_step::FeatureStep;
use crate::placement::Placement;
use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;
use crate::set_kind::SetKind;
use crate::structure_set::TYPE_STREAM;
use crate::structure_start::StructureStart;
use crate::structure_type::{CellRule, StructureType};
use crate::structure_types::STRUCTURE_TYPES;
use crate::village;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks on each side of the centre whose candidates may reach it (R351).
///
/// A footprint lies within one chunk of its candidate's own columns (see
/// `ORIGIN_SPAN`), so only the nine chunks of the region can reach the
/// centre. Wider chains (Villages, L1000 and S7) need a wider region.
const REACH: i32 = 1;

/// The width of the band a footprint origin is drawn from, in blocks (R351).
///
/// The band runs from one chunk west of the candidate to one chunk east of
/// it, so a footprint of width `w` takes an origin from `ORIGIN_SPAN - w`
/// values, and never reaches past the band. APPROX: the margin of one chunk
/// is ours; the spec's jigsaw footprints are read by their own units.
const ORIGIN_SPAN: i32 = 3 * CHUNK_WIDTH;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The starts that reach the centre chunk of `region`, for the built types.
///
/// Uses the table `STRUCTURE_TYPES`. Only the centre chunk's columns are
/// written later, so the starts of a neighbour's footprint are included
/// here whenever they cross into the centre. `biome` gives the biome at a
/// column, and `None` where it is not known (see `collect_with`).
pub(crate) fn collect(
  region: &ChunkRegion,
  seed: i64,
  ground: &dyn Fn(i32, i32) -> i32,
  biome: &dyn Fn(BlockPos) -> Option<Biome>,
) -> Vec<StructureStart<'static>> {
  collect_with(region, seed, ground, biome, &STRUCTURE_TYPES)
}

/// The starts that reach the centre chunk of `region`, for `types`, with
/// the biomes of `region` alone (R351).
///
/// A candidate outside `region` has no biome that the region knows, so it
/// is not placed here. Tests that need such a candidate call
/// `collect_with` with the biome they want.
#[cfg(test)]
pub(crate) fn collect_from<'a>(
  region: &ChunkRegion,
  seed: i64,
  ground: &dyn Fn(i32, i32) -> i32,
  types: &'a [StructureType],
) -> Vec<StructureStart<'a>> {
  let biome = |at: BlockPos| region.contains(at).then(|| region.biome(at));
  collect_with(region, seed, ground, &biome, types)
}

/// The starts that reach the centre chunk of `region`, for `types`.
///
/// Only types with a shape or a plan take part. Starts come out sorted by
/// candidate and set, so every chunk lists the same starts in the same
/// order. `biome` gives the biome of a column, or `None` when the biome is
/// not known; a candidate whose biome is not known is not placed.
///
/// # Panics
///
/// When a footprint is not narrower than its band, which no drawn type is
/// (R351).
pub(crate) fn collect_with<'a>(
  region: &ChunkRegion,
  seed: i64,
  ground: &dyn Fn(i32, i32) -> i32,
  biome: &dyn Fn(BlockPos) -> Option<Biome>,
  types: &'a [StructureType],
) -> Vec<StructureStart<'a>> {
  let centre = region.center();
  let mut out = Vec::new();
  for set in SetKind::ALL {
    let members: Vec<&'a StructureType> = types
      .iter()
      .filter(|t| t.set == set && t.is_built())
      .collect();
    if members.is_empty() {
      continue;
    }
    let reach = members.iter().map(|t| reach_of(t)).max().unwrap_or(REACH);
    for dz in -reach..=reach {
      for dx in -reach..=reach {
        let k = ChunkPos::new(centre.x + dx, centre.z + dz);
        if !places_at(seed, set, k) {
          continue;
        }
        let mut rng = Rng::for_chunk(seed, set.salt() + TYPE_STREAM, k);
        let at = BlockPos::new(
          k.min_block_x() + CHUNK_WIDTH / 2,
          0,
          k.min_block_z() + CHUNK_WIDTH / 2,
        );
        let Some(here) = biome(at) else {
          continue;
        };
        let Some(ty) = pick(&members, here, &mut rng) else {
          continue;
        };
        let Some(size) = ty.footprint() else {
          continue;
        };
        let origin = origin_of(&mut rng, k, size, ty, ground);
        let plan = if ty.plan.is_some() { rng.next_u64() } else { 0 };
        if meets(origin, size, centre) {
          out.push(StructureStart {
            ty,
            candidate: k,
            origin,
            plan,
          });
        }
      }
    }
  }
  out.sort_by_key(|s| (s.candidate.x, s.candidate.z, s.ty.set.salt()));
  out
}

/// How many chunks from the centre a candidate may lie and still reach
/// it (R351, R357).
///
/// Every drawn type reads the nine chunks around the centre (`REACH`). A
/// centred footprint reaches as far as its half width plus one chunk, so
/// a village of radius 80 [L1077] is read from six chunks away.
fn reach_of(ty: &StructureType) -> i32 {
  if !ty.centred {
    return REACH;
  }
  let Some(size) = ty.footprint() else {
    return REACH;
  };
  let half = size[0].max(size[2]) / 2;
  (half + CHUNK_WIDTH) / CHUNK_WIDTH
}

/// Whether set `set` has a start at candidate `k`, before its type is
/// chosen: `k` is the candidate of its region (or a ring point), it passes
/// the frequency roll, and it is not excluded (Spec 3.1.2, L964 to L974).
///
/// A village is also refused where an earlier village candidate lies close
/// enough for their footprints to meet (R357).
fn places_at(seed: i64, set: SetKind, k: ChunkPos) -> bool {
  let candidate = match set.placement() {
    Placement::Spread(spread) => {
      spread.candidate_at(seed, k).is_some()
        && spread.passes_frequency(seed, k)
    }
    Placement::Rings(layout) => layout.points(seed).contains(&k),
  };
  let excluded = match set.exclusion() {
    Some(rule) => rule.excludes(seed, k),
    None => false,
  };
  if !candidate || excluded {
    return false;
  }
  !(set == SetKind::Villages && village::overlaps_earlier(seed, k))
}

/// The type of a candidate: one of `members` whose biomes take `biome`,
/// chosen by weight (Spec 3.1.1, L938).
///
/// Returns `None` when no member takes the biome.
fn pick<'a>(
  members: &[&'a StructureType],
  biome: Biome,
  rng: &mut Rng,
) -> Option<&'a StructureType> {
  let eligible: Vec<&'a StructureType> = members
    .iter()
    .copied()
    .filter(|t| t.biomes.contains(biome))
    .collect();
  let total: u32 = eligible.iter().map(|t| t.weight).sum();
  if total == 0 {
    return None;
  }
  let mut roll = rng.below(total);
  for ty in eligible {
    if roll < ty.weight {
      return Some(ty);
    }
    roll -= ty.weight;
  }
  None
}

/// The origin of a footprint of `ty` at candidate `k`, drawn from `rng`.
///
/// The west and north corners come from `ORIGIN_SPAN` values around `k`,
/// unless the type names a locate offset inside `k` (R352), which fixes
/// them and draws nothing. An in-chunk type draws them from the chunk's
/// columns instead (R356). A centred type puts its middle column on the
/// middle column of `k` (R357), and draws nothing. The floor follows the
/// type's vertical rule, over the raw ground under the footprint's middle
/// column when the rule reads the ground.
///
/// # Panics
///
/// When a locate offset lies outside the candidate chunk.
fn origin_of(
  rng: &mut Rng,
  k: ChunkPos,
  size: [i32; 3],
  ty: &StructureType,
  ground: &dyn Fn(i32, i32) -> i32,
) -> BlockPos {
  let [w, _, d] = size;
  let (x, z) = match ty.locate {
    Some((dx, dz)) => {
      assert!(
        (0..CHUNK_WIDTH).contains(&dx) && (0..CHUNK_WIDTH).contains(&dz),
        "{} locates outside its candidate chunk",
        ty.name
      );
      (k.min_block_x() + dx, k.min_block_z() + dz)
    }
    None if ty.centred => (
      k.min_block_x() + CHUNK_WIDTH / 2 - w / 2,
      k.min_block_z() + CHUNK_WIDTH / 2 - d / 2,
    ),
    None if ty.in_chunk => (
      k.min_block_x() + draw(rng, CHUNK_WIDTH),
      k.min_block_z() + draw(rng, CHUNK_WIDTH),
    ),
    None => (
      k.min_block_x() - CHUNK_WIDTH + draw(rng, ORIGIN_SPAN - w),
      k.min_block_z() - CHUNK_WIDTH + draw(rng, ORIGIN_SPAN - d),
    ),
  };
  // A floor that reads no ground takes 0, which `Vertical::floor` ignores
  // (R356). A Nether start passes a ground that panics, so a mistaken read
  // fails loudly instead of using the overworld surface.
  let raw = if ty.vertical.needs_ground() {
    ground(x + w / 2, z + d / 2)
  } else {
    0
  };
  let y = ty.vertical.floor(rng, raw);
  BlockPos::new(x, y, z)
}

/// A draw from `0..span`, as an `i32`.
///
/// # Panics
///
/// When `span` is not positive.
fn draw(rng: &mut Rng, span: i32) -> i32 {
  assert!(span > 0, "a footprint must be narrower than its band");
  let span = u32::try_from(span).expect("a positive span fits in u32");
  i32::try_from(rng.below(span)).expect("a draw below a span fits in i32")
}

/// Whether the footprint at `origin` with `size` shares a column with the
/// chunk `centre`.
fn meets(origin: BlockPos, size: [i32; 3], centre: ChunkPos) -> bool {
  let xs = span_in(origin.x, size[0], centre.min_block_x());
  let zs = span_in(origin.z, size[2], centre.min_block_z());
  !xs.is_empty() && !zs.is_empty()
}

/// The columns of `lo..lo + len` that lie in the chunk starting at
/// `chunk_lo`. Empty when they do not meet.
fn span_in(lo: i32, len: i32, chunk_lo: i32) -> Range<i32> {
  lo.max(chunk_lo)..(lo + len).min(chunk_lo + CHUNK_WIDTH)
}

/// Writes the starts of `step` into the centre chunk of `region`.
///
/// Only the columns of the centre chunk are written: a footprint's other
/// columns belong to the chunk that generates them (R351). Each cell is
/// written only inside the region's height range.
///
/// # Panics
///
/// When a start uses an adaptation the spec names and the code does not
/// build yet (see `Adaptation`).
pub(crate) fn write_step(
  region: &mut ChunkRegion,
  starts: &[StructureStart<'_>],
  step: FeatureStep,
  ground: &dyn Fn(i32, i32) -> i32,
) {
  for start in starts {
    if start.ty.step != step {
      continue;
    }
    let Some(size) = start.ty.footprint() else {
      continue;
    };
    if let Some((_, cell)) = start.ty.shape {
      write_cells(region, start, size, cell);
    } else if let Some((_, rule)) = start.ty.plan {
      let grid = rule(start.plan);
      if start.ty.adaptation == Adaptation::ThinBeard {
        thin_beard(region, start, size, &grid, ground);
      }
      if start.ty.adaptation == Adaptation::Encapsulate {
        encapsulate(region, start, size, &grid);
      }
      write_grid(region, start, size, &grid);
    }
    adapt(region, start, size, ground);
  }
}

/// Writes the cells of a planned grid that lie in the centre chunk (R355).
///
/// The grid comes from the start's plan seed, so every chunk that the start
/// reaches builds the same grid and writes its own columns from it. A chest
/// cell is recorded with the loot it names, so the session fills it.
///
/// # Panics
///
/// When the grid is not of the footprint's `size`, or a chest cell names no
/// loot.
fn write_grid(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  grid: &PlanGrid,
) {
  assert_eq!(
    grid.size(),
    size,
    "{} grows a grid of another size",
    start.ty.name
  );
  let origin = start.origin;
  let centre = region.center();
  let content = region.content();
  let [w, h, d] = size;
  for y in 0..h {
    for z in span_in(origin.z, d, centre.min_block_z()) {
      for x in span_in(origin.x, w, centre.min_block_x()) {
        let Some(cell) = grid.get(x - origin.x, y, z - origin.z) else {
          continue;
        };
        let pos = BlockPos::new(x, origin.y + y, z);
        if !region.contains(pos) {
          continue;
        }
        let state = cell.props.iter().flatten().fold(
          content.blocks.default_state(cell.kind),
          |s, &(key, v)| content.blocks.with_value(s, key, v),
        );
        region.set_block(pos, state);
        match (PlannedCell::holds_loot(cell.kind), cell.loot) {
          (true, Some(loot)) => region.push_pending_chest(pos, loot),
          (true, None) if cell.arrows.is_none() => {
            panic!("{} places a container with no loot", start.ty.name)
          }
          (true, None) => {}
          (false, Some(_)) => {
            panic!("{} names loot for a {:?}", start.ty.name, cell.kind)
          }
          (false, None) => {}
        }
        if let Some(fill) = cell.arrows {
          assert!(
            PlannedCell::holds_arrows(cell.kind) && cell.loot.is_none(),
            "{} gives a {:?} fixed arrows and no other content",
            start.ty.name,
            cell.kind
          );
          region.push_pending_arrows(pos, fill);
        }
      }
    }
  }
}

/// Writes the cells of a footprint that lie in the centre chunk.
///
/// A chest cell is recorded as a pending chest under the type's loot, so
/// the session fills it (R352). The centre chunk owns every cell written
/// here, since the columns are restricted to it.
///
/// # Panics
///
/// When a cell is a chest and the type names no loot for it.
fn write_cells(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  cell: CellRule,
) {
  let origin = start.origin;
  let centre = region.center();
  let content = region.content();
  let [w, h, d] = size;
  for y in 0..h {
    for z in span_in(origin.z, d, centre.min_block_z()) {
      for x in span_in(origin.x, w, centre.min_block_x()) {
        let Some(kind) = cell(x - origin.x, y, z - origin.z) else {
          continue;
        };
        let pos = BlockPos::new(x, origin.y + y, z);
        if !region.contains(pos) {
          continue;
        }
        region.set_block(pos, content.blocks.default_state(kind));
        if kind == BlockKind::Chest {
          let loot = start.ty.loot_of(x - origin.x, y, z - origin.z);
          region.push_pending_chest(pos, loot);
        }
      }
    }
  }
}

/// Reshapes the terrain around the footprint of `start` in the centre
/// chunk (Spec 3.1.5, L1058 to L1065).
///
/// Bury fills stone from the top of the footprint up to the raw ground
/// (L1063). Box beard fills stone under the footprint up to the ground
/// when the ground is below its floor, and clears air above it when the
/// ground is above its top (L1062, APPROX: the spec says "shaped within
/// the box", which is read this way).
///
/// # Panics
///
/// When a fixed-shape type names thin beard or encapsulate, since the code
/// builds those two only for a planned footprint (L1061, L1064, R357, R358).
fn adapt(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  ground: &dyn Fn(i32, i32) -> i32,
) {
  let ty = start.ty;
  let beard = matches!(
    ty.adaptation,
    Adaptation::ThinBeard | Adaptation::Encapsulate
  );
  if beard && ty.plan.is_some() {
    // A planned footprint's beard or encapsulation is written before its
    // cells (R357, R358).
    return;
  }
  if beard {
    panic!(
      "{} needs {:?}, which is not built (Spec 3.1.5)",
      ty.name, ty.adaptation
    );
  }
  if ty.adaptation == Adaptation::Unchanged {
    return;
  }
  let [w, h, d] = size;
  let floor = start.origin.y;
  let top = floor + h - 1;
  let centre = region.center();
  let stone = BlockKind::Rock(RockKind::Stone);
  for z in span_in(start.origin.z, d, centre.min_block_z()) {
    for x in span_in(start.origin.x, w, centre.min_block_x()) {
      let g = ground(x, z);
      if ty.adaptation == Adaptation::Bury {
        fill(region, x, z, top + 1..g + 1, stone);
      } else if g < floor {
        fill(region, x, z, g + 1..floor, stone);
      } else if g > top {
        fill(region, x, z, top + 1..g + 1, BlockKind::Air);
      }
    }
  }
}

/// Cuts the thin beard of a planned footprint in the centre chunk (Spec
/// 3.1.5, L1061, R357).
///
/// Only the columns whose floor layer holds a cell are reshaped, so the
/// open ground of a village keeps its terrain. Under a cell, the ground
/// below the floor is filled with dirt (APPROX: the spec names no beard
/// block). Where the ground stands above the floor, the air is cut from
/// the floor up to the ground, or to the top of the footprint if that is
/// lower (APPROX: the spec gives no depth for the carve).
fn thin_beard(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  grid: &PlanGrid,
  ground: &dyn Fn(i32, i32) -> i32,
) {
  let [w, h, d] = size;
  let origin = start.origin;
  let floor = origin.y;
  let top = floor + h - 1;
  let centre = region.center();
  for z in span_in(origin.z, d, centre.min_block_z()) {
    for x in span_in(origin.x, w, centre.min_block_x()) {
      if grid.get(x - origin.x, 0, z - origin.z).is_none() {
        continue;
      }
      let g = ground(x, z);
      if g < floor {
        fill(region, x, z, g + 1..floor, BlockKind::Dirt);
      } else if g > floor {
        fill(region, x, z, floor..g.min(top) + 1, BlockKind::Air);
      }
    }
  }
}

/// Encapsulates a planned footprint in the centre chunk (Spec 3.1.5, L1064,
/// R358).
///
/// Every cell of the footprint's box that the plan leaves empty becomes
/// stone, so the planned cells sit inside solid ground, even where the box
/// lies in water or open air (APPROX: the spec says "solid terrain is formed
/// around the structure" and names neither a block nor a depth). It runs
/// before `write_grid`, so the planned cells overwrite the stone where they
/// stand.
fn encapsulate(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  grid: &PlanGrid,
) {
  let [w, h, d] = size;
  let origin = start.origin;
  let centre = region.center();
  let content = region.content();
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  for y in 0..h {
    for z in span_in(origin.z, d, centre.min_block_z()) {
      for x in span_in(origin.x, w, centre.min_block_x()) {
        if grid.get(x - origin.x, y, z - origin.z).is_some() {
          continue;
        }
        let pos = BlockPos::new(x, origin.y + y, z);
        if region.contains(pos) {
          region.set_block(pos, stone);
        }
      }
    }
  }
}

/// Writes `kind` at every height in `ys` of column (`x`, `z`), inside the
/// region.
fn fill(
  region: &mut ChunkRegion,
  x: i32,
  z: i32,
  ys: Range<i32>,
  kind: BlockKind,
) {
  let state = region.content().blocks.default_state(kind);
  for y in ys {
    let pos = BlockPos::new(x, y, z);
    if region.contains(pos) {
      region.set_block(pos, state);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{collect_from, places_at, span_in, write_step};
  use crate::adaptation::Adaptation;
  use crate::biome_group::BiomeGroup;
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_start::StructureStart;
  use crate::structure_type::{CellRule, StructureType};
  use crate::structure_types::STRUCTURE_TYPES;
  use crate::vertical::{Vertical, UNDERGROUND_HIGH, UNDERGROUND_LOW};
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionType, Rng, CHUNK_WIDTH,
  };
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the tests that do not search for one.
  const SEED: i64 = 7;

  /// The ground the tests stand on: a flat floor at Y 64.
  const GROUND: i32 = 64;

  /// A cell rule that fills the whole footprint with snow.
  fn solid(_: i32, _: i32, _: i32) -> Option<BlockKind> {
    Some(BlockKind::SnowBlock)
  }

  /// A region of empty chunks, every cell of one biome, around `centre`.
  fn biome_region(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let mut world = World::new(SEED, Rng::new(SEED as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for cz in 0..4 {
          for cx in 0..4 {
            chunk.set_biome(cx, cz, biome);
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// A built type of `set` in `biomes`, a 12 by 3 by 12 solid footprint.
  fn solid_type(
    name: &'static str,
    set: SetKind,
    biomes: BiomeGroup,
    step: FeatureStep,
  ) -> StructureType {
    let mut ty = StructureType::new(
      name,
      set,
      1,
      biomes,
      Vertical::Surface,
      Adaptation::Unchanged,
      step,
    );
    let cell: CellRule = solid;
    ty.shape = Some(([12, 3, 12], cell));
    ty
  }

  /// The candidate chunk of region (0, 0) of a spread set for `seed`.
  fn candidate_of(set: SetKind, seed: i64) -> ChunkPos {
    match set.placement() {
      Placement::Spread(spread) => {
        spread.candidate(seed, ChunkPos::new(0, 0))
      }
      Placement::Rings(_) => panic!("{set:?} is not a spread set"),
    }
  }

  /// The centres around the candidate of `set`, with the starts each one
  /// collects, for `seed` in a region of `biome`.
  fn grid<'a>(
    set: SetKind,
    seed: i64,
    biome: Biome,
    types: &'a [StructureType],
  ) -> Vec<(ChunkPos, Vec<StructureStart<'a>>)> {
    let k = candidate_of(set, seed);
    let ground = |_: i32, _: i32| GROUND;
    let mut out = Vec::new();
    for dz in -2..=2 {
      for dx in -2..=2 {
        let centre = ChunkPos::new(k.x + dx, k.z + dz);
        let region = biome_region(centre, biome);
        out.push((centre, collect_from(&region, seed, &ground, types)));
      }
    }
    out
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  #[test]
  fn r351_starts_are_the_same_for_the_same_seed_and_region() {
    let types = [solid_type(
      "Test Plains",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::SurfaceStructures,
    )];
    let ground = |_: i32, _: i32| GROUND;
    let mut found = 0;
    for (centre, starts) in
      grid(SetKind::TrailRuins, SEED, Biome::Plains, &types)
    {
      let region = biome_region(centre, Biome::Plains);
      let again = collect_from(&region, SEED, &ground, &types);
      assert_eq!(starts, again, "starts of {centre:?} changed");
      for s in &starts {
        assert!(
          (s.candidate.x - centre.x).abs() <= 1
            && (s.candidate.z - centre.z).abs() <= 1,
          "a start of {:?} reached {centre:?}",
          s.candidate
        );
      }
      found += starts.len();
    }
    assert!(found > 0, "no start reached any centre in the grid");
  }

  #[test]
  fn r351_a_set_places_only_in_its_biome_group() {
    let types = [
      solid_type(
        "Test Plains",
        SetKind::TrailRuins,
        BiomeGroup::new(&[&[Biome::Plains]]),
        FeatureStep::SurfaceStructures,
      ),
      solid_type(
        "Test Desert",
        SetKind::TrailRuins,
        BiomeGroup::new(&[&[Biome::Desert]]),
        FeatureStep::SurfaceStructures,
      ),
    ];
    let mut plains = 0;
    for (_, starts) in grid(SetKind::TrailRuins, SEED, Biome::Plains, &types)
    {
      for s in starts {
        assert_eq!(s.ty.name, "Test Plains", "a desert type on plains");
        plains += 1;
      }
    }
    let mut desert = 0;
    for (_, starts) in grid(SetKind::TrailRuins, SEED, Biome::Desert, &types)
    {
      for s in starts {
        assert_eq!(s.ty.name, "Test Desert", "a plains type on desert");
        desert += 1;
      }
    }
    assert!(plains > 0 && desert > 0, "a biome had no start to check");
  }

  #[test]
  fn r351_a_structure_outside_its_biome_is_not_placed() {
    let types = [solid_type(
      "Test Desert",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Desert]]),
      FeatureStep::SurfaceStructures,
    )];
    let on_plains: usize =
      grid(SetKind::TrailRuins, SEED, Biome::Plains, &types)
        .iter()
        .map(|(_, starts)| starts.len())
        .sum();
    assert_eq!(on_plains, 0, "a desert type was placed on plains");
    let on_desert: usize =
      grid(SetKind::TrailRuins, SEED, Biome::Desert, &types)
        .iter()
        .map(|(_, starts)| starts.len())
        .sum();
    assert!(on_desert > 0, "the desert type never placed on desert");
  }

  #[test]
  fn r352_the_built_table_places_only_portals_on_plains() {
    // R351 asserted that the table placed nothing at all. R352 builds
    // Buried Treasure, which takes beaches only. R356 builds the seven
    // Ruined Portals, and the standard one takes plains (L1024), so plains
    // may now get a start, but only of that type. The beach start is in
    // buried_treasure.rs.
    // R357 adds the plains village, which takes plains too [L1037].
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    for start in collect_from(&region, SEED, &ground, &STRUCTURE_TYPES) {
      let named = start.ty.name;
      assert!(
        named == "Ruined Portal, standard" || named == "Village, plains",
        "{named} is placed on plains"
      );
    }
  }

  #[test]
  fn r351_a_footprint_across_a_chunk_edge_is_written_on_both_chunks() {
    let types = [solid_type(
      "Test Ridge",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::SurfaceStructures,
    )];
    let ground = |_: i32, _: i32| GROUND;
    // A seed whose footprint lies in the candidate and its east neighbour,
    // with its z range inside the candidate's row, so that the two chunks
    // share every column of the footprint between them.
    let (seed, k) = (0..512)
      .find_map(|seed| {
        let k = candidate_of(SetKind::TrailRuins, seed);
        let region = biome_region(k, Biome::Plains);
        let starts = collect_from(&region, seed, &ground, &types);
        let (x0, z0) = (k.min_block_x(), k.min_block_z());
        let fits = starts.iter().any(|s| {
          let o = s.origin;
          s.candidate == k
            && o.x > x0 + 4
            && o.x < x0 + 16
            && o.x + 12 <= x0 + 32
            && o.z >= z0
            && o.z + 12 <= z0 + 16
        });
        fits.then_some((seed, k))
      })
      .expect("some seed crosses an edge");
    let east = ChunkPos::new(k.x + 1, k.z);
    let mut left = biome_region(k, Biome::Plains);
    let mut right = biome_region(east, Biome::Plains);
    let starts_left = collect_from(&left, seed, &ground, &types);
    let starts_right = collect_from(&right, seed, &ground, &types);
    let of = |starts: &[StructureStart<'_>]| {
      starts
        .iter()
        .find(|s| s.candidate == k)
        .expect("the candidate's start reaches both chunks")
        .origin
    };
    assert_eq!(of(&starts_left), of(&starts_right), "the chunks disagree");
    let origin = of(&starts_left);
    let stage = FeatureStep::SurfaceStructures;
    write_step(&mut left, &starts_left, stage, &ground);
    write_step(&mut right, &starts_right, stage, &ground);
    let edge = k.min_block_x() + 16;
    for z in origin.z..origin.z + 12 {
      for x in origin.x..origin.x + 12 {
        let pos = BlockPos::new(x, GROUND, z);
        let owner = if x < edge { &left } else { &right };
        assert_eq!(kind(owner, pos), BlockKind::SnowBlock, "at {pos:?}");
      }
    }
    let beyond = BlockPos::new(edge, GROUND, origin.z);
    assert_eq!(kind(&left, beyond), BlockKind::Air, "left wrote east");
    let back = BlockPos::new(edge - 1, GROUND, origin.z);
    assert_eq!(kind(&right, back), BlockKind::Air, "right wrote west");
  }

  #[test]
  fn r351_an_underground_structure_is_written_in_its_step_only() {
    let mut types = [solid_type(
      "Test Cave",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::UndergroundStructures,
    )];
    types[0].vertical = Vertical::Underground;
    let ground = |_: i32, _: i32| GROUND;
    let mut tested = 0;
    for (centre, starts) in
      grid(SetKind::TrailRuins, SEED, Biome::Plains, &types)
    {
      let Some(start) = starts.first().copied() else {
        continue;
      };
      let y = start.origin.y;
      assert!((UNDERGROUND_LOW..UNDERGROUND_HIGH).contains(&y), "y {y}");
      // A cell of the footprint that lies in the centre chunk.
      let x = start.origin.x.max(centre.min_block_x());
      let z = start.origin.z.max(centre.min_block_z());
      let here = BlockPos::new(x, y, z);
      let mut region = biome_region(centre, Biome::Plains);
      let surface = FeatureStep::SurfaceStructures;
      write_step(&mut region, &starts, surface, &ground);
      assert_eq!(kind(&region, here), BlockKind::Air, "surface wrote");
      let below = FeatureStep::UndergroundStructures;
      write_step(&mut region, &starts, below, &ground);
      assert_eq!(kind(&region, here), BlockKind::SnowBlock, "not written");
      tested += 1;
    }
    assert!(tested > 0, "no underground start to test");
  }

  #[test]
  fn r351_bury_covers_the_footprint_with_stone() {
    let mut ty = solid_type(
      "Test Buried",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::SurfaceStructures,
    );
    ty.adaptation = Adaptation::Bury;
    let cell: CellRule = solid;
    ty.shape = Some(([4, 2, 4], cell));
    let start = StructureStart {
      ty: &ty,
      candidate: ChunkPos::new(0, 0),
      origin: BlockPos::new(2, 40, 2),
      plan: 0,
    };
    let ground = |_: i32, _: i32| 44;
    let mut region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    write_step(
      &mut region,
      &[start],
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(kind(&region, BlockPos::new(3, 40, 3)), BlockKind::SnowBlock);
    assert_eq!(kind(&region, BlockPos::new(3, 43, 3)), stone);
    assert_eq!(kind(&region, BlockPos::new(3, 44, 3)), stone);
    assert_eq!(kind(&region, BlockPos::new(3, 45, 3)), BlockKind::Air);
  }

  #[test]
  fn r351_box_beard_fills_below_and_clears_above() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut ty = solid_type(
      "Test Box",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::SurfaceStructures,
    );
    ty.adaptation = Adaptation::BoxBeard;
    let start = StructureStart {
      ty: &ty,
      candidate: ChunkPos::new(0, 0),
      origin: BlockPos::new(2, 60, 2),
      plan: 0,
    };
    let low = |_: i32, _: i32| 50;
    let mut under = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    write_step(&mut under, &[start], FeatureStep::SurfaceStructures, &low);
    assert_eq!(kind(&under, BlockPos::new(3, 55, 3)), stone, "no fill");
    assert_eq!(kind(&under, BlockPos::new(3, 50, 3)), BlockKind::Air);
    assert_eq!(kind(&under, BlockPos::new(3, 60, 3)), BlockKind::SnowBlock);

    let high = |_: i32, _: i32| 80;
    let mut over = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let state = over.content().blocks.default_state(stone);
    for y in 63..=80 {
      over.set_block(BlockPos::new(3, y, 3), state);
    }
    write_step(&mut over, &[start], FeatureStep::SurfaceStructures, &high);
    assert_eq!(kind(&over, BlockPos::new(3, 70, 3)), BlockKind::Air);
    assert_eq!(kind(&over, BlockPos::new(3, 62, 3)), BlockKind::SnowBlock);
  }

  #[test]
  #[should_panic(expected = "is not built")]
  fn r351_a_thin_beard_is_refused_until_it_is_built() {
    let mut ty = solid_type(
      "Test Thin",
      SetKind::Villages,
      BiomeGroup::new(&[&[Biome::Plains]]),
      FeatureStep::SurfaceStructures,
    );
    ty.adaptation = Adaptation::ThinBeard;
    let start = StructureStart {
      ty: &ty,
      candidate: ChunkPos::new(0, 0),
      origin: BlockPos::new(2, 60, 2),
      plan: 0,
    };
    let ground = |_: i32, _: i32| GROUND;
    let mut region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    write_step(
      &mut region,
      &[start],
      FeatureStep::SurfaceStructures,
      &ground,
    );
  }

  /// The first `count` candidates of `set` in the `side` by `side` square
  /// of chunks from the origin, each with a start for `SEED` (R355).
  fn candidates_of(set: SetKind, side: i32, count: usize) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    for z in 0..side {
      for x in 0..side {
        let k = ChunkPos::new(x, z);
        if places_at(SEED, set, k) {
          out.push(k);
          if out.len() == count {
            return out;
          }
        }
      }
    }
    out
  }

  /// The points of the stronghold rings for `SEED` (R355).
  fn stronghold_points() -> Vec<ChunkPos> {
    match SetKind::Strongholds.placement() {
      Placement::Rings(layout) => layout.points(SEED),
      Placement::Spread(_) => panic!("strongholds are placed on rings"),
    }
  }

  /// The ring of the `index`th point of a stronghold layout, counting the
  /// points ring by ring: 3 on the first ring, and 3 more on each ring
  /// after it (R355, ring_layout.rs).
  fn ring_of(index: usize) -> i32 {
    let mut left = index;
    let mut ring = 0;
    let mut size = 3;
    while left >= size {
      left -= size;
      size += 3;
      ring += 1;
    }
    ring
  }

  #[test]
  fn r355_a_stronghold_ring_places_128_starts_in_its_bands() {
    let points = stronghold_points();
    assert_eq!(points.len(), 128, "the rings hold 128 strongholds");
    let ground = |_: i32, _: i32| GROUND;
    for (n, &k) in points.iter().enumerate() {
      let region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
      let mut holds =
        starts.iter().filter(|s| s.ty.set == SetKind::Strongholds);
      let start = holds
        .next()
        .unwrap_or_else(|| panic!("ring point {k:?} has no stronghold"));
      assert!(holds.next().is_none(), "ring point {k:?} holds two");
      assert_eq!(start.candidate, k, "point {n} keeps its place");
      let radius = f64::from(k.x).hypot(f64::from(k.z));
      let want = f64::from(32 * (ring_of(n) + 1));
      assert!(
        (radius - want).abs() <= 1.0,
        "point {n} lies at {radius}, not at ring distance {want}"
      );
    }
  }

  #[test]
  fn r355_a_stronghold_is_not_placed_in_the_nether() {
    let k = stronghold_points()[0];
    let ground = |_: i32, _: i32| GROUND;
    let plains = biome_region(k, Biome::Plains);
    let starts = collect_from(&plains, SEED, &ground, &STRUCTURE_TYPES);
    assert!(
      starts.iter().any(|s| s.ty.set == SetKind::Strongholds),
      "the overworld ring point {k:?} has no stronghold"
    );
    let nether = biome_region(k, Biome::NetherWastes);
    let starts = collect_from(&nether, SEED, &ground, &STRUCTURE_TYPES);
    assert!(
      starts.iter().all(|s| s.ty.set != SetKind::Strongholds),
      "a stronghold was placed in the nether at {k:?}"
    );
  }

  #[test]
  fn r355_a_mineshaft_is_placed_in_plains_and_not_in_the_nether() {
    let k = candidates_of(SetKind::Mineshafts, 200, 1)[0];
    let ground = |_: i32, _: i32| GROUND;
    let plains = biome_region(k, Biome::Plains);
    let starts = collect_from(&plains, SEED, &ground, &STRUCTURE_TYPES);
    assert!(
      starts.iter().any(|s| {
        s.ty.set == SetKind::Mineshafts && s.ty.name == "Mineshaft"
      }),
      "no mineshaft in plains at {k:?}"
    );
    let nether = biome_region(k, Biome::NetherWastes);
    let starts = collect_from(&nether, SEED, &ground, &STRUCTURE_TYPES);
    assert!(
      starts.iter().all(|s| s.ty.set != SetKind::Mineshafts),
      "a mineshaft was placed in the nether at {k:?}"
    );
  }

  #[test]
  fn r355_a_mesa_mineshaft_is_placed_only_in_badlands() {
    let k = candidates_of(SetKind::Mineshafts, 200, 1)[0];
    let ground = |_: i32, _: i32| GROUND;
    let plains = biome_region(k, Biome::Plains);
    let starts = collect_from(&plains, SEED, &ground, &STRUCTURE_TYPES);
    assert!(
      starts.iter().all(|s| s.ty.name != "Mesa Mineshaft"),
      "a mesa mineshaft was placed in plains at {k:?}"
    );
    let badlands = biome_region(k, Biome::Badlands);
    let starts = collect_from(&badlands, SEED, &ground, &STRUCTURE_TYPES);
    let mines: Vec<&str> = starts
      .iter()
      .filter(|s| s.ty.set == SetKind::Mineshafts)
      .map(|s| s.ty.name)
      .collect();
    assert_eq!(mines, ["Mesa Mineshaft"], "badlands at {k:?}");
  }

  #[test]
  fn r355_a_planned_start_is_the_same_for_the_same_seed_and_place() {
    let k = stronghold_points()[0];
    let ground = |_: i32, _: i32| GROUND;
    let region = biome_region(k, Biome::Plains);
    let first = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the starts at {k:?} changed");
    let stronghold = first
      .iter()
      .find(|s| s.ty.set == SetKind::Strongholds)
      .expect("the ring point holds a stronghold");
    assert_ne!(stronghold.plan, 0, "a planned start draws its seed");
  }

  #[test]
  fn r355_a_planned_mineshaft_writes_its_chests_with_the_mineshaft_table() {
    let ground = |_: i32, _: i32| GROUND;
    let mut found = 0;
    for k in candidates_of(SetKind::Mineshafts, 200, 12) {
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
      let step = FeatureStep::UndergroundStructures;
      write_step(&mut region, &starts, step, &ground);
      for (_, loot) in region.take_pending_chests() {
        assert_eq!(loot, ChestLoot::Mineshaft, "a chest at {k:?}");
        found += 1;
      }
    }
    assert!(found > 0, "no mineshaft chest in the twelve centre chunks");
  }

  #[test]
  fn r355_a_planned_stronghold_writes_its_chests_with_stronghold_tables() {
    let ground = |_: i32, _: i32| GROUND;
    let mut found = 0;
    for k in stronghold_points().into_iter().take(40) {
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
      let step = FeatureStep::SurfaceStructures;
      write_step(&mut region, &starts, step, &ground);
      for (_, loot) in region.take_pending_chests() {
        let stronghold = matches!(
          loot,
          ChestLoot::StrongholdCorridor
            | ChestLoot::StrongholdCrossing
            | ChestLoot::StrongholdLibrary
        );
        assert!(stronghold, "a chest at {k:?} takes {loot:?}");
        found += 1;
      }
    }
    assert!(found > 0, "no stronghold chest in the first 40 points");
  }

  /// A region of empty Nether chunks of `biome`, around `centre`, held
  /// by a Nether world so that the chunk heights match (R356).
  fn nether_region(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let mut world = World::new_in(
      DimensionType::NETHER,
      SEED,
      Rng::new(SEED as u64),
      content,
    );
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::NETHER);
        for cz in 0..4 {
          for cx in 0..4 {
            chunk.set_biome(cx, cz, biome);
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// The table rows named `name`, for a test that places one structure
  /// (R356).
  fn only(name: &str) -> Vec<StructureType> {
    STRUCTURE_TYPES
      .iter()
      .copied()
      .filter(|t| t.name == name)
      .collect()
  }

  /// The ground of a plains test: a flat floor at `GROUND` (R356).
  fn plains_ground(_: i32, _: i32) -> i32 {
    GROUND
  }

  /// The ground of a Nether test. A Nether start reads no ground, so this
  /// panics if one does (R356).
  fn no_ground(_: i32, _: i32) -> i32 {
    panic!("a Nether start read the overworld ground")
  }

  #[test]
  fn r356_a_nether_complex_is_not_placed_in_plains() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let plains = biome_region(k, Biome::Plains);
    let types = &STRUCTURE_TYPES;
    let starts = collect_from(&plains, SEED, &plains_ground, types);
    assert!(
      starts.iter().all(|s| s.ty.set != SetKind::NetherComplexes),
      "a Nether complex was placed in plains"
    );
  }

  #[test]
  fn r356_the_fortress_is_placed_in_a_nether_biome() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = only("Nether Fortress");
    let wastes = nether_region(k, Biome::NetherWastes);
    let starts = collect_from(&wastes, SEED, &no_ground, &types);
    assert!(!starts.is_empty(), "no fortress at the candidate {k:?}");
    assert!(starts.iter().all(|s| s.ty.name == "Nether Fortress"));
  }

  #[test]
  fn r356_a_fortress_is_not_placed_outside_its_biome() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = only("Nether Fortress");
    let plains = biome_region(k, Biome::Plains);
    let starts = collect_from(&plains, SEED, &plains_ground, &types);
    assert!(starts.is_empty(), "a fortress was placed in plains");
  }

  #[test]
  fn r356_a_fossil_is_placed_in_soul_sand_valley_only() {
    let k = candidate_of(SetKind::NetherFossils, SEED);
    let types = only("Nether Fossil");
    let valley = nether_region(k, Biome::SoulSandValley);
    let starts = collect_from(&valley, SEED, &no_ground, &types);
    assert!(!starts.is_empty(), "no fossil at the candidate {k:?}");
    let wastes = nether_region(k, Biome::NetherWastes);
    let elsewhere = collect_from(&wastes, SEED, &no_ground, &types);
    assert!(elsewhere.is_empty(), "a fossil was placed off soul sand");
  }

  #[test]
  fn r356_a_fossil_origin_is_drawn_inside_its_candidate_chunk() {
    for seed in 0..32_i64 {
      let k = candidate_of(SetKind::NetherFossils, seed);
      let types = only("Nether Fossil");
      let region = nether_region(k, Biome::SoulSandValley);
      for start in collect_from(&region, seed, &no_ground, &types) {
        let o = start.origin;
        let (x0, z0) = (k.min_block_x(), k.min_block_z());
        let inside = (x0..x0 + CHUNK_WIDTH).contains(&o.x);
        assert!(inside, "seed {seed} origin x {}", o.x);
        assert!((z0..z0 + CHUNK_WIDTH).contains(&o.z), "seed {seed}");
      }
    }
  }

  #[test]
  fn r356_the_same_seed_gives_the_same_nether_start() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = only("Nether Fortress");
    let wastes = nether_region(k, Biome::NetherWastes);
    let a = collect_from(&wastes, SEED, &no_ground, &types);
    let b = collect_from(&wastes, SEED, &no_ground, &types);
    assert_eq!(a, b);
  }

  #[test]
  fn r356_a_fortress_chest_takes_the_nether_bridge_table() {
    let mut chests = 0;
    for seed in 0..64_i64 {
      let k = candidate_of(SetKind::NetherComplexes, seed);
      let types = only("Nether Fortress");
      let mut region = nether_region(k, Biome::NetherWastes);
      let starts = collect_from(&region, seed, &no_ground, &types);
      write_step(
        &mut region,
        &starts,
        FeatureStep::UndergroundDecoration,
        &no_ground,
      );
      for (_, loot) in region.take_pending_chests() {
        assert_eq!(loot, ChestLoot::NetherBridge, "seed {seed}");
        chests += 1;
      }
    }
    assert!(chests > 0, "no fortress chest in the centre chunks");
  }

  #[test]
  fn r356_a_ruined_portal_writes_an_obsidian_frame_and_a_chest() {
    let mut frames = 0;
    let mut chests = 0;
    for seed in 0..48_i64 {
      let k = candidate_of(SetKind::RuinedPortals, seed);
      let types = only("Ruined Portal, standard");
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, seed, &plains_ground, &types);
      write_step(
        &mut region,
        &starts,
        FeatureStep::SurfaceStructures,
        &plains_ground,
      );
      let content = region.content();
      for start in &starts {
        let o = start.origin;
        for y in 0..7 {
          for z in 0..3 {
            for x in 0..6 {
              let pos = BlockPos::new(o.x + x, o.y + y, o.z + z);
              if !region.contains(pos) {
                continue;
              }
              let kind = content.blocks.kind_of(region.block(pos));
              if kind == BlockKind::Obsidian {
                frames += 1;
              }
            }
          }
        }
      }
      for (_, loot) in region.take_pending_chests() {
        assert_eq!(loot, ChestLoot::RuinedPortal, "seed {seed}");
        chests += 1;
      }
    }
    assert!(frames > 0, "no obsidian frame in 48 seeds");
    assert!(chests > 0, "no ruined portal chest in 48 seeds");
  }

  /// Whether `loot` is a Trial Chamber table, a chest or a dispenser (R358,
  /// R359).
  fn trial_loot(loot: ChestLoot) -> bool {
    matches!(
      loot,
      ChestLoot::TrialChamberEntrance
        | ChestLoot::TrialChamberSupply
        | ChestLoot::TrialChamberCorridor
        | ChestLoot::TrialChamberIntersection
        | ChestLoot::TrialChamberIntersectionBarrel
        | ChestLoot::TrialChamberCorridorDispenser
        | ChestLoot::TrialChamberChamberDispenser
    )
  }

  #[test]
  fn r358_a_planned_outpost_is_the_same_for_the_same_seed_and_place() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Pillager Outpost");
    let k = candidates_of(SetKind::PillagerOutposts, 300, 1)[0];
    let region = biome_region(k, Biome::Plains);
    let first = collect_from(&region, SEED, &ground, &types);
    let again = collect_from(&region, SEED, &ground, &types);
    assert_eq!(first, again, "the outpost at {k:?} changed");
    assert!(!first.is_empty(), "no outpost at {k:?}");
  }

  #[test]
  fn r358_a_planned_outpost_writes_its_chests_with_the_outpost_table() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Pillager Outpost");
    let mut found = 0;
    for k in candidates_of(SetKind::PillagerOutposts, 300, 40) {
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &types);
      let step = FeatureStep::SurfaceStructures;
      write_step(&mut region, &starts, step, &ground);
      for (_, loot) in region.take_pending_chests() {
        assert_eq!(loot, ChestLoot::PillagerOutpost, "a chest at {k:?}");
        found += 1;
      }
    }
    assert!(found > 0, "no outpost chest in forty candidates");
  }

  #[test]
  fn r358_a_pillager_outpost_is_placed_in_plains_and_not_in_the_nether() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Pillager Outpost");
    let mut placed = 0;
    for k in candidates_of(SetKind::PillagerOutposts, 300, 40) {
      let plains = biome_region(k, Biome::Plains);
      placed += collect_from(&plains, SEED, &ground, &types).len();
      let nether = nether_region(k, Biome::NetherWastes);
      let starts = collect_from(&nether, SEED, &ground, &types);
      assert!(starts.is_empty(), "an outpost at {k:?} in the Nether");
    }
    assert!(placed > 0, "no outpost in forty candidates");
  }

  #[test]
  fn r358_a_camp_is_placed_only_in_its_own_biome() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Abandoned Camp, Meadow");
    let mut meadow = 0;
    for k in candidates_of(SetKind::AbandonedCamps, 300, 20) {
      let plains = biome_region(k, Biome::Plains);
      let starts = collect_from(&plains, SEED, &ground, &types);
      assert!(starts.is_empty(), "a meadow camp at {k:?} in plains");
      let meadows = biome_region(k, Biome::Meadow);
      meadow += collect_from(&meadows, SEED, &ground, &types).len();
    }
    assert!(meadow > 0, "no meadow camp in twenty candidates");
  }

  #[test]
  fn r358_a_planned_camp_writes_a_container_with_a_camp_table() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Abandoned Camp, Meadow");
    let mut found = 0;
    for k in candidates_of(SetKind::AbandonedCamps, 300, 40) {
      let mut region = biome_region(k, Biome::Meadow);
      let starts = collect_from(&region, SEED, &ground, &types);
      let step = FeatureStep::SurfaceStructures;
      write_step(&mut region, &starts, step, &ground);
      for (_, loot) in region.take_pending_chests() {
        let camp = matches!(
          loot,
          ChestLoot::AbandonedCampChest
            | ChestLoot::AbandonedCampBarrel
            | ChestLoot::AbandonedCampSecret
        );
        assert!(camp, "a container at {k:?} takes {loot:?}");
        found += 1;
      }
    }
    assert!(found > 0, "no camp container in forty candidates");
  }

  #[test]
  fn r358_a_planned_chamber_writes_its_chests_with_the_trial_tables() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Trial Chambers");
    let mut found = 0;
    for k in candidates_of(SetKind::TrialChambers, 300, 12) {
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &types);
      let step = FeatureStep::UndergroundStructures;
      write_step(&mut region, &starts, step, &ground);
      for (_, loot) in region.take_pending_chests() {
        assert!(trial_loot(loot), "a chest at {k:?} takes {loot:?}");
        found += 1;
      }
    }
    assert!(found > 0, "no trial chamber chest in twelve candidates");
  }

  #[test]
  fn r358_a_chamber_is_enclosed_in_stone_where_its_plan_is_empty() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Trial Chambers");
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut checked = 0;
    for k in candidates_of(SetKind::TrialChambers, 300, 40) {
      let mut region = biome_region(k, Biome::Plains);
      let starts = collect_from(&region, SEED, &ground, &types);
      let step = FeatureStep::UndergroundStructures;
      write_step(&mut region, &starts, step, &ground);
      let centre = region.center();
      for start in &starts {
        let Some((size, rule)) = start.ty.plan else {
          continue;
        };
        let grid = rule(start.plan);
        let o = start.origin;
        let [w, h, d] = size;
        for y in 0..h {
          for z in span_in(o.z, d, centre.min_block_z()) {
            for x in span_in(o.x, w, centre.min_block_x()) {
              if grid.get(x - o.x, y, z - o.z).is_some() {
                continue;
              }
              let pos = BlockPos::new(x, o.y + y, z);
              if !region.contains(pos) {
                continue;
              }
              assert_eq!(kind(&region, pos), stone, "{k:?} at {pos:?}");
              checked += 1;
            }
          }
        }
      }
    }
    assert!(checked > 0, "no empty chamber cell in the centre chunks");
  }

  #[test]
  fn r358_a_trial_chamber_is_placed_in_its_biome_group_only() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Trial Chambers");
    let k = candidates_of(SetKind::TrialChambers, 300, 1)[0];
    let plains = biome_region(k, Biome::Plains);
    assert!(!collect_from(&plains, SEED, &ground, &types).is_empty());
    let nether = nether_region(k, Biome::NetherWastes);
    assert!(collect_from(&nether, SEED, &ground, &types).is_empty());
  }

  #[test]
  fn r358_the_ancient_city_is_never_placed() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Ancient City");
    for k in candidates_of(SetKind::AncientCities, 300, 12) {
      for biome in [Biome::Plains, Biome::Taiga, Biome::DarkForest] {
        let region = biome_region(k, biome);
        let starts = collect_from(&region, SEED, &ground, &types);
        assert!(starts.is_empty(), "a city at {k:?} in {biome:?}");
      }
    }
  }

  #[test]
  fn r358_a_mansion_is_placed_in_dark_forest_and_not_in_plains() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Woodland Mansion");
    let mut dark = 0;
    for k in candidates_of(SetKind::WoodlandMansions, 300, 30) {
      let forest = biome_region(k, Biome::DarkForest);
      dark += collect_from(&forest, SEED, &ground, &types).len();
      let plains = biome_region(k, Biome::Plains);
      let starts = collect_from(&plains, SEED, &ground, &types);
      assert!(starts.is_empty(), "a mansion at {k:?} in plains");
    }
    assert!(dark > 0, "no mansion in thirty candidates");
  }

  #[test]
  fn r358_a_trail_ruin_is_placed_in_taiga_and_not_in_plains() {
    let ground = |_: i32, _: i32| GROUND;
    let types = only("Trail Ruins");
    let mut taiga = 0;
    for k in candidates_of(SetKind::TrailRuins, 300, 30) {
      let forest = biome_region(k, Biome::Taiga);
      taiga += collect_from(&forest, SEED, &ground, &types).len();
      let plains = biome_region(k, Biome::Plains);
      let starts = collect_from(&plains, SEED, &ground, &types);
      assert!(starts.is_empty(), "a ruin at {k:?} in plains");
    }
    assert!(taiga > 0, "no trail ruin in thirty candidates");
  }
}
