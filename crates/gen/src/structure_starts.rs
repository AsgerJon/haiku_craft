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
use crate::layout_fill::LayoutFill;
use crate::nether_terrain::ROOF_LAYER;
use crate::placement::Placement;
use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;
use crate::planned_layout::PlannedLayout;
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
/// Only types with a shape, a plan or a layout take part. Starts come out
/// sorted by candidate and set, so every chunk lists the same starts in the
/// same order. `biome` gives the biome of a column, or `None` when the
/// biome is not known; a candidate whose biome is not known is not placed.
///
/// A layout type draws its plan seed before its origin, and its origin
/// takes no draw, so the seed is the first draw after the type (R356).
/// The layout is grown only for a candidate that meets the centre,
/// and the origin's height is then the layout's floor.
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
  collect_at(region.center(), seed, ground, biome, types, true)
}

/// The starts that reach the chunk `centre`, for `types` (R351, R526).
///
/// This is `collect_with` without a region: it reads nothing but the seed,
/// so a query that holds no loaded chunk can derive the same starts that
/// generation does. A layout start has the floor of its layout as the
/// height of its origin when `floors` is true. With `floors` false the
/// layout is not grown here and the origin's height is 0, which a caller
/// that grows the layout once per start (`FortressMap`) uses to avoid
/// growing it again for every chunk.
///
/// # Panics
///
/// As `collect_with`.
pub(crate) fn collect_at<'a>(
  centre: ChunkPos,
  seed: i64,
  ground: &dyn Fn(i32, i32) -> i32,
  biome: &dyn Fn(BlockPos) -> Option<Biome>,
  types: &'a [StructureType],
  floors: bool,
) -> Vec<StructureStart<'a>> {
  let mut out = Vec::new();
  for set in SetKind::ALL {
    let members: Vec<&'a StructureType> = types
      .iter()
      .filter(|t| t.set == set && t.is_built())
      .collect();
    if members.is_empty() {
      continue;
    }
    let reach = members
      .iter()
      .map(|t| reach_of(t))
      .max()
      .expect("members is not empty, as checked above");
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
        if let Some((_, rule)) = ty.layout {
          let plan = rng.next_u64();
          let origin = origin_of(&mut rng, k, size, ty, ground);
          if meets(origin, size, centre) {
            let floor = if floors { rule(plan).floor() } else { 0 };
            out.push(StructureStart {
              ty,
              candidate: k,
              origin: BlockPos::new(origin.x, floor, origin.z),
              plan,
            });
          }
          continue;
        }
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
/// a village of radius 80 [L1077] is read from six chunks away. A layout
/// is always centred (see `origin_of`), so it reads as a centred type does:
/// its envelope of 304 cells reaches ten chunks (R357).
fn reach_of(ty: &StructureType) -> i32 {
  if !ty.centred && ty.layout.is_none() {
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
/// A layout type is centred whatever its `centred` flag says, draws
/// nothing, and reads no ground. Its height is 0 here: its layout sets the
/// floor, which the caller writes into the origin (R356).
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
    None if ty.centred || ty.layout.is_some() => (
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
  if ty.layout.is_some() {
    return BlockPos::new(x, 0, z);
  }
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
/// written only inside the region's height range. The pending contents of
/// containers that no longer stand are dropped at the end (R572).
///
/// # Panics
///
/// When a start uses an adaptation the spec names and the code does not
/// build yet (see `Adaptation`), or a layout names an adaptation at all,
/// since no layout adaptation is built.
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
    } else if let Some((_, rule)) = start.ty.layout {
      assert!(
        start.ty.adaptation == Adaptation::Unchanged,
        "{} is a layout with {:?}, which is not built",
        start.ty.name,
        start.ty.adaptation
      );
      write_layout(region, start, size, &rule(start.plan));
    }
    adapt(region, start, size, ground);
  }
  drop_overwritten(region);
}

/// Drops the pending chests and arrow fills whose container is gone
/// (R572).
///
/// A monster room stands in the rock before any structure is written, so
/// a mineshaft, a trial chamber or an underground portal may be written
/// over one of its chests. The cell then holds another block, or a
/// container with a record of its own. The last record of a cell belongs
/// to the block that stands there, and the session refuses two contents
/// for one cell.
fn drop_overwritten(region: &mut ChunkRegion) {
  let blocks = &region.content().blocks;
  let arrows: Vec<_> = region
    .take_pending_arrows()
    .into_iter()
    .filter(|&(at, _)| {
      PlannedCell::holds_arrows(blocks.kind_of(region.block(at)))
    })
    .collect();
  let chests = region.take_pending_chests();
  for (i, &(at, loot)) in chests.iter().enumerate() {
    let stands = PlannedCell::holds_loot(blocks.kind_of(region.block(at)));
    let replaced = chests[i + 1..].iter().any(|&(p, _)| p == at)
      || arrows.iter().any(|&(p, _)| p == at);
    if stands && !replaced {
      region.push_pending_chest(at, loot);
    }
  }
  for (at, fill) in arrows {
    region.push_pending_arrows(at, fill);
  }
}

/// Writes the cells of a planned layout that lie in the centre chunk
/// (Nether Fortress spec 7.5).
///
/// The layout comes from the start's plan seed, so every chunk that the
/// start reaches writes the same cells in its own columns. The block fills
/// are written first, in order, and then the supports, so a support sees
/// the cells of every piece. A support stops at any box cell, so it never
/// overwrites a piece (spec 7.4).
///
/// # Panics
///
/// When the layout is not of the footprint's `size`, when it does not stand
/// at the start's floor, or when a cell names loot it cannot hold.
fn write_layout(
  region: &mut ChunkRegion,
  start: &StructureStart<'_>,
  size: [i32; 3],
  layout: &PlannedLayout,
) {
  assert_eq!(
    layout.size(),
    size,
    "{} grows a layout of another size",
    start.ty.name
  );
  assert_eq!(
    layout.floor(),
    start.origin.y,
    "{} grows a layout with another floor",
    start.ty.name
  );
  let origin = start.origin;
  for fill in layout.fills() {
    if let LayoutFill::Block { lo, hi, cell } = *fill {
      write_block(region, origin, lo, hi, cell, start.ty.name);
    }
  }
  for fill in layout.fills() {
    if let LayoutFill::Support { x, z, top } = *fill {
      write_support(region, origin, layout, x, z, top);
    }
  }
}

/// Writes `cell` into every cell of the layout-local box from `lo` to `hi`
/// that lies in the centre chunk, with `origin` the layout's origin.
///
/// The columns are tested with `span_in`, as `write_grid` tests them, and
/// the height range is tested by `ChunkRegion::contains`.
fn write_block(
  region: &mut ChunkRegion,
  origin: BlockPos,
  lo: [i32; 3],
  hi: [i32; 3],
  cell: PlannedCell,
  name: &str,
) {
  let centre = region.center();
  let len_x = hi[0] - lo[0] + 1;
  let len_z = hi[2] - lo[2] + 1;
  let xs = span_in(origin.x + lo[0], len_x, centre.min_block_x());
  let zs = span_in(origin.z + lo[2], len_z, centre.min_block_z());
  for ly in lo[1]..=hi[1] {
    for z in zs.clone() {
      for x in xs.clone() {
        let pos = BlockPos::new(x, origin.y + ly, z);
        if region.contains(pos) {
          write_cell(region, pos, cell, name);
        }
      }
    }
  }
}

/// Walks one support column down from its top, in world coordinates
/// (Nether Fortress spec 7.4).
///
/// The column at layout-local `(x, z)` belongs to the chunk whose columns
/// hold it, so the walk runs only in the centre chunk and only when the
/// world column lies there. Each cell from `top` down is tested in this
/// order: a cell of a piece box stops the walk, a cell below world height
/// 1 stops it, a cell outside the region's height range stops it, and a
/// cell that is not `passable` stops it. Any other cell takes nether
/// bricks and the walk goes on.
///
/// APPROX: the stop at the region's height range is ours. The spec gives
/// only the bottom of the world, and a walk that starts above the range
/// writes nothing, the same in every chunk of the column.
fn write_support(
  region: &mut ChunkRegion,
  origin: BlockPos,
  layout: &PlannedLayout,
  x: i32,
  z: i32,
  top: i32,
) {
  let (wx, wz) = (origin.x + x, origin.z + z);
  let centre = region.center();
  let owned = !span_in(wx, 1, centre.min_block_x()).is_empty()
    && !span_in(wz, 1, centre.min_block_z()).is_empty();
  if !owned {
    return;
  }
  let content = region.content();
  let bricks = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::NetherBricks));
  let mut y = origin.y + top;
  loop {
    if layout.covers(x, y - origin.y, z) || y < 1 {
      break;
    }
    let pos = BlockPos::new(wx, y, wz);
    if !region.contains(pos) {
      break;
    }
    let kind = content.blocks.kind_of(region.block(pos));
    if !passable(kind) {
      break;
    }
    region.set_block(pos, bricks);
    y -= 1;
  }
}

/// Whether a support column passes through a block of `kind` (Nether
/// Fortress spec 7.4): empty cells, liquids, glow lichen and seagrass.
fn passable(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Air
      | BlockKind::Water
      | BlockKind::Lava
      | BlockKind::GlowLichen
      | BlockKind::Seagrass
      | BlockKind::TallSeagrass
  )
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
        write_cell(region, pos, cell, start.ty.name);
      }
    }
  }
}

/// Writes one planned cell at `pos`: its block with the states it sets,
/// and its loot or its fixed arrows when it holds them (R355, R358, R359).
/// A cell in bedrock or above the Nether's roof is left out (R572).
///
/// `name` is the spec's name of the structure, for messages.
///
/// # Panics
///
/// When a container cell names no loot, a cell that holds no loot names
/// one, or fixed arrows go to a kind that does not hold them.
fn write_cell(
  region: &mut ChunkRegion,
  pos: BlockPos,
  cell: PlannedCell,
  name: &str,
) {
  if behind_bedrock(region, pos) {
    return;
  }
  let content = region.content();
  let state = cell.props.iter().flatten().fold(
    content.blocks.default_state(cell.kind),
    |s, &(key, v)| content.blocks.with_value(s, key, v),
  );
  region.set_block(pos, state);
  match (PlannedCell::holds_loot(cell.kind), cell.loot) {
    (true, Some(loot)) => region.push_pending_chest(pos, loot),
    (true, None) if cell.arrows.is_none() => {
      panic!("{name} places a container with no loot")
    }
    (true, None) => {}
    (false, Some(_)) => {
      panic!("{name} names loot for a {:?}", cell.kind)
    }
    (false, None) => {}
  }
  if let Some(fill) = cell.arrows {
    assert!(
      PlannedCell::holds_arrows(cell.kind) && cell.loot.is_none(),
      "{name} gives a {:?} fixed arrows and no other content",
      cell.kind
    );
    region.push_pending_arrows(pos, fill);
  }
}

/// Whether `pos` is closed to a planned cell: it holds bedrock, which
/// nothing breaks or overwrites (L95, L1110), or it lies above the bedrock
/// of the Nether's roof (R572).
fn behind_bedrock(region: &ChunkRegion, pos: BlockPos) -> bool {
  let blocks = &region.content().blocks;
  let bedrock = |y: i32| {
    let at = BlockPos::new(pos.x, y, pos.z);
    blocks.kind_of(region.block(at)) == BlockKind::Bedrock
  };
  bedrock(pos.y) || (pos.y > ROOF_LAYER && bedrock(ROOF_LAYER))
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
  use super::{
    collect_from, collect_with, fill, origin_of, passable, pick, places_at,
    span_in, write_layout, write_step, ROOF_LAYER,
  };
  use crate::adaptation::Adaptation;
  use crate::biome_group::BiomeGroup;
  use crate::feature_step::FeatureStep;
  use crate::layout_fill::LayoutFill;
  use crate::placement::Placement;
  use crate::planned_cell::PlannedCell;
  use crate::planned_layout::PlannedLayout;
  use crate::set_kind::SetKind;
  use crate::structure_start::StructureStart;
  use crate::structure_type::{CellRule, StructureType};
  use crate::structure_types::STRUCTURE_TYPES;
  use crate::vertical::{
    Vertical, FOSSIL_HIGH, UNDERGROUND_HIGH, UNDERGROUND_LOW,
  };
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionType, Rng, CHUNK_WIDTH,
  };
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};
  use std::collections::BTreeMap;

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

  #[test]
  fn r531_the_old_stronghold_is_placed_at_no_ring_point() {
    // R355 placed a 41 by 5 by 41 labyrinth at each of the 128 ring points
    // and chose its chests with the stronghold tables. R531 retires that
    // type: the stronghold is written from its own sites by
    // `stronghold_writer.rs`, so no start of the old set is collected.
    let points = stronghold_points();
    assert_eq!(points.len(), 128, "the rings still hold 128 points");
    let ground = |_: i32, _: i32| GROUND;
    for &k in points.iter().take(24) {
      for biome in [Biome::Plains, Biome::NetherWastes] {
        let region = biome_region(k, biome);
        let starts =
          collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
        assert!(
          starts.iter().all(|s| s.ty.set != SetKind::Strongholds),
          "an old stronghold start at {k:?} in {biome:?}"
        );
      }
    }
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
    // R355 used the first stronghold ring point; R531 retired that type,
    // so the test takes the first Mineshaft candidate, which is planned.
    let k = candidates_of(SetKind::Mineshafts, 200, 1)[0];
    let ground = |_: i32, _: i32| GROUND;
    let region = biome_region(k, Biome::Plains);
    let first = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, SEED, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the starts at {k:?} changed");
    let mine = first
      .iter()
      .find(|s| s.ty.set == SetKind::Mineshafts)
      .expect("the candidate holds a mineshaft");
    assert_ne!(mine.plan, 0, "a planned start draws its seed");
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
  fn r572_a_fossil_at_the_ceiling_leaves_the_roof_whole() {
    // The highest floor of the band is 126 (L1414), and a fossil is up to
    // 7 blocks tall, so its box reaches into the roof and out of its top.
    let k = ChunkPos::new(0, 0);
    let types = only("Nether Fossil");
    let mut region = nether_region(k, Biome::SoulSandValley);
    let bedrock = region.content().blocks.default_state(BlockKind::Bedrock);
    // Layer 125 stands for the ragged bedrock under the top layer.
    for y in [125, ROOF_LAYER] {
      for z in 0..CHUNK_WIDTH {
        for x in 0..CHUNK_WIDTH {
          region.set_block(BlockPos::new(x, y, z), bedrock);
        }
      }
    }
    let step = FeatureStep::UndergroundDecoration;
    for floor in [121, 124, FOSSIL_HIGH - 1] {
      for plan in 0..32_u64 {
        let start = StructureStart {
          ty: &types[0],
          candidate: k,
          origin: BlockPos::new(4, floor, 4),
          plan,
        };
        write_step(&mut region, &[start], step, &no_ground);
      }
    }
    let mut bones = 0;
    for z in 0..CHUNK_WIDTH {
      for x in 0..CHUNK_WIDTH {
        for y in 121..=ROOF_LAYER + 6 {
          let at = BlockPos::new(x, y, z);
          let here = kind(&region, at);
          if y == 125 || y == ROOF_LAYER {
            assert_eq!(here, BlockKind::Bedrock, "the roof at {at:?}");
          } else if y > ROOF_LAYER {
            assert_eq!(here, BlockKind::Air, "over the roof at {at:?}");
          } else if here == BlockKind::BoneBlock {
            bones += 1;
          }
        }
      }
    }
    assert!(bones > 0, "no fossil was written under the roof");
  }

  #[test]
  fn r572_a_structure_over_a_chest_drops_its_pending_loot() {
    let k = ChunkPos::new(0, 0);
    let step = FeatureStep::UndergroundStructures;
    let types = [solid_type(
      "Test Slab",
      SetKind::TrailRuins,
      BiomeGroup::new(&[&[Biome::Plains]]),
      step,
    )];
    let mut region = biome_region(k, Biome::Plains);
    let chest = region.content().blocks.default_state(BlockKind::Chest);
    let room = ChestLoot::MonsterRoom;
    // The slab covers the first chest and lies under the second.
    let covered = BlockPos::new(2, GROUND, 2);
    let clear = BlockPos::new(2, GROUND + 20, 2);
    for at in [covered, clear] {
      region.set_block(at, chest);
      region.push_pending_chest(at, room);
    }
    let start = StructureStart {
      ty: &types[0],
      candidate: k,
      origin: BlockPos::new(0, GROUND, 0),
      plan: 0,
    };
    write_step(&mut region, &[start], step, &plains_ground);
    assert_eq!(kind(&region, covered), BlockKind::SnowBlock);
    assert_eq!(region.take_pending_chests(), vec![(clear, room)]);
    // A chest written over a chest: the later record is the one kept.
    region.push_pending_chest(clear, room);
    region.push_pending_chest(clear, ChestLoot::Mineshaft);
    write_step(&mut region, &[], step, &plains_ground);
    let left = region.take_pending_chests();
    assert_eq!(left, vec![(clear, ChestLoot::Mineshaft)]);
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

  /// The envelope of the synthetic layouts of these tests, as wide as the
  /// fortress envelope (R356).
  const TEST_SIZE: [i32; 3] = [304, 80, 304];

  /// The layout-local box of the start piece of `test_layout`, inclusive.
  const START_BOX: [i32; 6] = [146, 0, 146, 164, 3, 164];

  /// A synthetic layout: an air box over the start box, a floor of nether
  /// bricks at its bottom, and one support under the middle of the box.
  /// The floor is 60 to 63, drawn from the plan seed, so that the layout
  /// depends on the seed as a grown layout does (R356).
  fn test_layout(plan: u64) -> PlannedLayout {
    let floor = 60 + (plan % 4) as i32;
    let [x0, y0, z0, x1, y1, z1] = START_BOX;
    let air = PlannedCell::block(BlockKind::Air);
    let bricks = PlannedCell::block(BlockKind::Rock(RockKind::NetherBricks));
    let fills = vec![
      LayoutFill::Block {
        lo: [x0, y0, z0],
        hi: [x1, y1, z1],
        cell: air,
      },
      LayoutFill::Block {
        lo: [x0, y0, z0],
        hi: [x1, y0, z1],
        cell: bricks,
      },
      LayoutFill::Support { x: 155, z: 155, top: -1 },
    ];
    PlannedLayout::new(TEST_SIZE, floor, START_BOX, vec![START_BOX], fills)
  }

  /// The test type: one layout of `test_layout`, centred, in nether wastes.
  fn layout_type() -> StructureType {
    let biomes = BiomeGroup::new(&[&[Biome::NetherWastes]]);
    StructureType::new(
      "Test Layout",
      SetKind::NetherComplexes,
      1,
      biomes,
      Vertical::Surface,
      Adaptation::Unchanged,
      FeatureStep::UndergroundDecoration,
    )
    .with_layout(TEST_SIZE, test_layout)
    .with_centred_origin()
  }

  /// The biome of every column, for the tests whose candidates are all
  /// nether wastes (R356).
  fn nether_biome(_: BlockPos) -> Option<Biome> {
    Some(Biome::NetherWastes)
  }

  /// The kinds of every cell of the centre chunks in `centres`, keyed by
  /// world position, with each chunk written by `write_step` in the
  /// order the chunks are given (spec 7.5).
  fn fortress_map(
    centres: &[ChunkPos],
    types: &[StructureType],
  ) -> BTreeMap<(i32, i32, i32), BlockKind> {
    let mut cells = BTreeMap::new();
    for &centre in centres {
      let mut region = biome_region(centre, Biome::NetherWastes);
      let starts =
        collect_with(&region, SEED, &no_ground, &nether_biome, types);
      let step = FeatureStep::UndergroundDecoration;
      write_step(&mut region, &starts, step, &no_ground);
      let (x0, z0) = (centre.min_block_x(), centre.min_block_z());
      for z in z0..z0 + CHUNK_WIDTH {
        for x in x0..x0 + CHUNK_WIDTH {
          for y in 0..80 {
            let pos = BlockPos::new(x, y, z);
            cells.insert((x, y, z), kind(&region, pos));
          }
        }
      }
    }
    cells
  }

  #[test]
  fn c1_a_chest_cell_is_recorded_in_the_chunk_that_holds_it() {
    let k = ChunkPos::new(10, 10);
    let loot = ChestLoot::NetherBridge;
    let fills = vec![LayoutFill::Block {
      lo: [155, 1, 155],
      hi: [155, 1, 155],
      cell: PlannedCell::chest(loot),
    }];
    let layout =
      PlannedLayout::new(TEST_SIZE, 60, START_BOX, vec![START_BOX], fills);
    let ty = layout_type();
    let origin =
      BlockPos::new(k.min_block_x() - 144, 60, k.min_block_z() - 144);
    let start = StructureStart {
      ty: &ty,
      candidate: k,
      origin,
      plan: 0,
    };
    let mut own = biome_region(k, Biome::NetherWastes);
    write_layout(&mut own, &start, TEST_SIZE, &layout);
    let at = BlockPos::new(origin.x + 155, 61, origin.z + 155);
    assert_eq!(own.take_pending_chests(), vec![(at, loot)]);
    let mut east = biome_region(ChunkPos::new(11, 10), Biome::NetherWastes);
    write_layout(&mut east, &start, TEST_SIZE, &layout);
    let chests = east.take_pending_chests();
    assert!(chests.is_empty(), "the neighbour wrote {chests:?}");
  }

  #[test]
  fn u2_a_support_is_walked_by_the_chunk_that_owns_its_column() {
    let k = ChunkPos::new(10, 10);
    let fills = vec![LayoutFill::Support { x: 171, z: 155, top: -1 }];
    let layout = PlannedLayout::new(
      TEST_SIZE,
      60,
      [0, 0, 0, 0, 0, 0],
      vec![[0, 0, 0, 0, 0, 0]],
      fills,
    );
    let ty = layout_type();
    let origin =
      BlockPos::new(k.min_block_x() - 144, 60, k.min_block_z() - 144);
    let start = StructureStart {
      ty: &ty,
      candidate: k,
      origin,
      plan: 0,
    };
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    let mut home = biome_region(k, Biome::NetherWastes);
    write_layout(&mut home, &start, TEST_SIZE, &layout);
    let (x0, z0) = (k.min_block_x(), k.min_block_z());
    for z in z0..z0 + CHUNK_WIDTH {
      for x in x0..x0 + CHUNK_WIDTH {
        for y in 0..80 {
          let pos = BlockPos::new(x, y, z);
          let got = kind(&home, pos);
          assert_ne!(got, bricks, "the home chunk wrote {pos:?}");
        }
      }
    }
    let east = ChunkPos::new(k.x + 1, k.z);
    let mut own = biome_region(east, Biome::NetherWastes);
    write_layout(&mut own, &start, TEST_SIZE, &layout);
    let (wx, wz) = (origin.x + 171, origin.z + 155);
    for y in 1..=59 {
      let pos = BlockPos::new(wx, y, wz);
      assert_eq!(kind(&own, pos), bricks, "the support missed {y}");
    }
    let bottom = BlockPos::new(wx, 0, wz);
    assert_eq!(kind(&own, bottom), BlockKind::Air, "below height 1");
    let above = BlockPos::new(wx, 60, wz);
    assert_eq!(kind(&own, above), BlockKind::Air, "above the top");
  }

  #[test]
  fn u2_passable_lets_a_support_through_fluids_and_plants_only() {
    let open = [
      BlockKind::Air,
      BlockKind::Water,
      BlockKind::Lava,
      BlockKind::GlowLichen,
      BlockKind::Seagrass,
      BlockKind::TallSeagrass,
    ];
    for block in open {
      assert!(passable(block), "{block:?} stops a support");
    }
    let closed = [
      BlockKind::Rock(RockKind::Stone),
      BlockKind::Dirt,
      BlockKind::SoulSand,
      BlockKind::Rock(RockKind::NetherBricks),
    ];
    for block in closed {
      assert!(!passable(block), "{block:?} lets a support through");
    }
  }

  #[test]
  fn f13_a_layout_clears_its_boxes_and_leaves_the_rock_outside() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = [layout_type()];
    let mut region = biome_region(k, Biome::NetherWastes);
    let stone = BlockKind::Rock(RockKind::Stone);
    let (x0, z0) = (k.min_block_x(), k.min_block_z());
    for z in z0..z0 + CHUNK_WIDTH {
      for x in x0..x0 + CHUNK_WIDTH {
        fill(&mut region, x, z, 40..90, stone);
      }
    }
    let starts =
      collect_with(&region, SEED, &no_ground, &nether_biome, &types);
    let start = starts
      .iter()
      .find(|s| s.candidate == k)
      .expect("the candidate's start reaches its own centre");
    let floor = start.origin.y;
    let step = FeatureStep::UndergroundDecoration;
    write_step(&mut region, &starts, step, &no_ground);
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    for z in z0 + 2..z0 + CHUNK_WIDTH {
      for x in x0 + 2..x0 + CHUNK_WIDTH {
        let at = |y: i32| BlockPos::new(x, y, z);
        assert_eq!(kind(&region, at(floor)), bricks, "floor at {x}, {z}");
        for y in floor + 1..=floor + 3 {
          assert_eq!(kind(&region, at(y)), BlockKind::Air, "walkway {y}");
        }
        assert_eq!(kind(&region, at(floor + 4)), stone, "above the box");
        assert_eq!(kind(&region, at(floor - 1)), stone, "under the box");
      }
    }
    let beside = BlockPos::new(x0, floor, z0);
    assert_eq!(kind(&region, beside), stone, "rock beside the box");
  }

  #[test]
  fn f14_a_support_runs_down_through_lava_and_stops_on_stone() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = [layout_type()];
    let mut region = biome_region(k, Biome::NetherWastes);
    let starts =
      collect_with(&region, SEED, &no_ground, &nether_biome, &types);
    let start = starts
      .iter()
      .find(|s| s.candidate == k)
      .expect("the candidate's start reaches its own centre");
    let floor = start.origin.y;
    let (x, z) = (k.min_block_x() + 11, k.min_block_z() + 11);
    let stone = BlockKind::Rock(RockKind::Stone);
    fill(&mut region, x, z, 1..floor - 10, stone);
    fill(&mut region, x, z, floor - 10..floor, BlockKind::Lava);
    let step = FeatureStep::UndergroundDecoration;
    write_step(&mut region, &starts, step, &no_ground);
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    for y in floor - 10..floor {
      let pos = BlockPos::new(x, y, z);
      assert_eq!(kind(&region, pos), bricks, "lava at {y} was not walked");
    }
    let stop = BlockPos::new(x, floor - 11, z);
    assert_eq!(kind(&region, stop), stone, "the stone was passed");
  }

  #[test]
  fn f1_a_fortress_is_written_the_same_from_every_chunk_and_order() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = [layout_type()];
    let east = ChunkPos::new(k.x + 1, k.z);
    let from_k = collect_with(
      &biome_region(k, Biome::NetherWastes),
      SEED,
      &no_ground,
      &nether_biome,
      &types,
    );
    let from_east = collect_with(
      &biome_region(east, Biome::NetherWastes),
      SEED,
      &no_ground,
      &nether_biome,
      &types,
    );
    let start_k = from_k
      .iter()
      .find(|s| s.candidate == k)
      .expect("the start reaches its own centre");
    let start_e = from_east
      .iter()
      .find(|s| s.candidate == k)
      .expect("the start reaches the centre to the east");
    assert_eq!(start_k, start_e, "the start differs between two centres");
    let (_, rule) = start_k.ty.layout.expect("the test type is a layout");
    assert_eq!(rule(start_k.plan), rule(start_e.plan), "the layouts differ");
    let mut centres = Vec::new();
    for dz in -1..=1 {
      for dx in -1..=1 {
        centres.push(ChunkPos::new(k.x + dx, k.z + dz));
      }
    }
    let forward = fortress_map(&centres, &types);
    let mut reversed = centres.clone();
    reversed.reverse();
    let backward = fortress_map(&reversed, &types);
    assert_eq!(forward, backward, "the chunk order changes the cells");
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    assert!(forward.values().any(|cell| *cell == bricks), "nothing written");
  }

  #[test]
  fn f2_candidates_are_uniform_on_each_axis_and_the_start_stays_inside() {
    let spread = match SetKind::NetherComplexes.placement() {
      Placement::Spread(spread) => spread,
      Placement::Rings(_) => panic!("nether complexes are placed on a grid"),
    };
    let ty = layout_type();
    let mut rng = Rng::new(SEED as u64);
    // APPROX reading of spec 3.2: each coordinate is drawn on its own, so
    // every value of one axis is counted over the 23000 regions, and the
    // 2D square itself would hold only about 43 regions per cell.
    let mut on_x = [0_u32; 23];
    let mut on_z = [0_u32; 23];
    for rz in 0..115 {
      for rx in 0..200 {
        let region = ChunkPos::new(rx, rz);
        let k = spread.candidate(SEED, region);
        let (ox, oz) = (k.x - rx * 27, k.z - rz * 27);
        assert!((0..23).contains(&ox), "{region:?} gave {k:?}");
        assert!((0..23).contains(&oz), "{region:?} gave {k:?}");
        on_x[ox as usize] += 1;
        on_z[oz as usize] += 1;
        let origin = origin_of(&mut rng, k, TEST_SIZE, &ty, &no_ground);
        let ex = origin.x + 155 - rx * 27 * CHUNK_WIDTH;
        let ez = origin.z + 155 - rz * 27 * CHUNK_WIDTH;
        assert!((0..=363).contains(&ex), "start at {ex} in {region:?}");
        assert!((0..=363).contains(&ez), "start at {ez} in {region:?}");
      }
    }
    for &count in on_x.iter().chain(on_z.iter()) {
      assert!((900..=1100).contains(&count), "an offset drew {count}");
    }
  }

  #[test]
  fn f3_the_fortress_takes_two_fifths_of_four_biomes_and_all_deltas() {
    let members: Vec<&StructureType> = STRUCTURE_TYPES
      .iter()
      .filter(|t| t.set == SetKind::NetherComplexes && t.is_built())
      .collect();
    let mut rng = Rng::new(SEED as u64);
    let biomes = [
      Biome::NetherWastes,
      Biome::SoulSandValley,
      Biome::CrimsonForest,
      Biome::WarpedForest,
    ];
    let mut fortresses = 0_u32;
    let mut total = 0_u32;
    for biome in biomes {
      for _ in 0..5000 {
        let ty = pick(&members, biome, &mut rng).expect("a member fits");
        total += 1;
        if ty.name == "Nether Fortress" {
          fortresses += 1;
        }
      }
    }
    let share = f64::from(fortresses) / f64::from(total);
    assert!((share - 0.4).abs() <= 0.02, "the fortress share is {share}");
    for _ in 0..2000 {
      let deltas = Biome::BasaltDeltas;
      let ty = pick(&members, deltas, &mut rng).expect("a member fits");
      assert_eq!(ty.name, "Nether Fortress", "a bastion in basalt deltas");
    }
    // Spec 3.4: only the fortress group holds basalt deltas, so every site
    // there is a fortress.
  }

  /// The origin and the plan of one bastion start, or `None` for no start.
  type GoldenStart = Option<([i32; 3], u64)>;

  /// The bastion starts of sixty seeds, as the build's capture recorded
  /// them. Each entry gives the origin and the plan of the one bastion
  /// that its seed places, or `None` where the seed places none (R356).
  const BASTION_GOLDEN: [(i64, GoldenStart); 60] = [
    (0, Some(([259, 33, 146], 3843536868050631082))),
    (1, Some(([277, 33, 71], 12182882733237059637))),
    (2, None),
    (3, Some(([336, 33, 242], 9499694428867665714))),
    (4, Some(([272, 33, 68], 11486528728102990433))),
    (5, Some(([294, 33, 274], 4479247179861891608))),
    (6, None),
    (7, Some(([225, 33, 308], 6435833634014578088))),
    (8, None),
    (9, None),
    (10, Some(([210, 33, 34], 8371625064340815124))),
    (11, Some(([227, 33, 117], 15161192001981644957))),
    (12, Some(([291, 33, 36], 748699707071767569))),
    (13, None),
    (14, Some(([2, 33, 5], 1867530147224188958))),
    (15, None),
    (16, Some(([213, 33, 86], 7203629189364394817))),
    (17, None),
    (18, Some(([324, 33, 114], 15013619260684386544))),
    (19, Some(([195, 33, 199], 1680154357898379629))),
    (20, Some(([304, 33, 176], 13745326167959595673))),
    (21, None),
    (22, Some(([244, 33, -10], 7738105979977391021))),
    (23, None),
    (24, Some(([242, 33, 305], 11434914837553170426))),
    (25, Some(([228, 33, 208], 8815434222382507178))),
    (26, Some(([278, 33, 35], 3039191629408279275))),
    (27, Some(([3, 33, 146], 12776606502115973175))),
    (28, None),
    (29, None),
    (30, Some(([182, 33, 295], 9767337733631945129))),
    (31, None),
    (32, None),
    (33, Some(([-15, 33, 210], 11949845409872620787))),
    (34, None),
    (35, None),
    (36, Some(([243, 33, 337], 6458640653662527979))),
    (37, None),
    (38, None),
    (39, Some(([-14, 33, -12], 810530622410513010))),
    (40, Some(([134, 33, 208], 9172888111338215363))),
    (41, Some(([277, 33, 213], 3237318939286762142))),
    (42, None),
    (43, None),
    (44, Some(([211, 33, 48], 17166561238566028844))),
    (45, Some(([102, 33, 198], 14659646867901358876))),
    (46, Some(([19, 33, 50], 15416200939971293675))),
    (47, None),
    (48, Some(([196, 33, 164], 13943512244132684641))),
    (49, None),
    (50, None),
    (51, Some(([85, 33, 148], 10939418824385198539))),
    (52, Some(([322, 33, 98], 11847728798481234284))),
    (53, None),
    (54, Some(([307, 33, 214], 7286702687376806985))),
    (55, None),
    (56, None),
    (57, None),
    (58, None),
    (59, Some(([195, 33, 326], 7813893915497070909))),
  ];

  #[test]
  fn u2_the_bastion_keeps_its_plan_and_its_band_origin() {
    let types: Vec<StructureType> = STRUCTURE_TYPES
      .iter()
      .copied()
      .filter(|t| t.set == SetKind::NetherComplexes)
      .collect();
    for (seed, golden) in BASTION_GOLDEN {
      let k = candidate_of(SetKind::NetherComplexes, seed);
      let region = nether_region(k, Biome::NetherWastes);
      let starts = collect_from(&region, seed, &no_ground, &types);
      // The name is the filter: only the bastion's starts are kept.
      let bastions: Vec<_> = starts
        .iter()
        .filter(|s| s.ty.name == "Bastion Remnant")
        .collect();
      let Some(([x, y, z], plan)) = golden else {
        assert!(bastions.is_empty(), "seed {seed} places no bastion");
        continue;
      };
      assert_eq!(bastions.len(), 1, "seed {seed}");
      let start = bastions[0];
      let origin = (start.origin.x, start.origin.y, start.origin.z);
      assert_eq!(origin, (x, y, z), "seed {seed}");
      assert_eq!(start.plan, plan, "seed {seed}");
      let Vertical::Absolute(floor) = start.ty.vertical else {
        panic!("a bastion has an absolute floor");
      };
      assert_eq!(start.origin.y, floor, "seed {seed}");
      let c = start.candidate;
      let (x0, z0) = (c.min_block_x(), c.min_block_z());
      assert!((x0 - 16..x0 - 8).contains(&start.origin.x), "seed {seed}");
      assert!((z0 - 16..z0 - 8).contains(&start.origin.z), "seed {seed}");
    }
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
