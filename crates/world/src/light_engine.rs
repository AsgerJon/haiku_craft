//! LightEngine: breadth-first block and sky light updates (Spec 1.7.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::nibble_array::MAX_LIGHT;
use crate::{Chunk, ChunkStatus, LightLayer};
use haiku_content::Content;
use haiku_core::{
  BlockPos, ChunkPos, Direction, CHUNK_WIDTH, SECTION_SIZE, SECTION_VOLUME,
};
use std::collections::{HashMap, VecDeque};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Layer index of block light.
/// Light-layer index, exempt from C7 (R85).
const BLOCK: usize = 0;

/// Layer index of sky light.
/// Light-layer index, exempt from C7 (R85).
const SKY: usize = 1;

/// The smallest loss per step (Spec 1.7.1 (L291)).
const MIN_LOSS: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Pending light work for the loaded `Full` chunks (architecture 3.3).
///
/// Each step loses max(1, opacity) of the cell entered; sky light 15
/// falls without loss through opacity 0 (Spec 1.7.1 (L291-L292)).
/// Decreases run before increases; an increase whose cell has changed
/// since it was queued is stale and skipped.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LightEngine {
  decrease: [VecDeque<(BlockPos, u8)>; 2],
  increase: [VecDeque<(BlockPos, u8)>; 2],
  recheck: VecDeque<BlockPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightEngine {
  /// No pending work.
  pub(crate) fn new() -> LightEngine {
    LightEngine {
      decrease: [VecDeque::new(), VecDeque::new()],
      increase: [VecDeque::new(), VecDeque::new()],
      recheck: VecDeque::new(),
    }
  }

  /// Queues the cell whose block changed.
  pub(crate) fn recheck(&mut self, pos: BlockPos) {
    self.recheck.push_back(pos);
  }

  /// The number of queued entries.
  pub(crate) fn pending(&self) -> usize {
    self.recheck.len()
      + self.decrease.iter().map(VecDeque::len).sum::<usize>()
      + self.increase.iter().map(VecDeque::len).sum::<usize>()
  }

  /// Runs up to `max_steps` queue entries; returns the entries left.
  pub(crate) fn process(
    &mut self,
    chunks: &mut HashMap<ChunkPos, Chunk>,
    c: &Content,
    max_steps: usize,
  ) -> usize {
    for _ in 0..max_steps {
      if let Some(p) = self.recheck.pop_front() {
        self.recheck_cell(chunks, c, p);
        continue;
      }
      if let Some((layer, p, l)) = pop(&mut self.decrease) {
        self.decrease_step(chunks, c, layer, p, l);
        continue;
      }
      if let Some((layer, p, l)) = pop(&mut self.increase) {
        self.increase_step(chunks, c, layer, p, l);
        continue;
      }
      break;
    }
    self.pending()
  }

  /// The first light of chunk `pos`, which must be loaded and `Full`:
  /// sky columns, emitters, and seeds where light must still spread,
  /// inside the chunk and across its borders.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded or not `Full`.
  pub(crate) fn light_chunk(
    &mut self,
    chunks: &mut HashMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
  ) {
    let chunk = chunks
      .get_mut(&pos)
      .unwrap_or_else(|| panic!("chunk {pos:?} to light is not loaded"));
    assert_eq!(chunk.status, ChunkStatus::Full, "only Full chunks are lit");
    let emitters = light_columns(chunk, c);
    for (p, e) in emitters {
      self.increase[BLOCK].push_back((p, e));
    }
    self.seed_inside(chunks, c, pos);
    self.seed_borders(chunks, c, pos);
    bump_chunk_and_borders(chunks, pos);
  }

  /// Queues light that must cross between chunk `pos` and its loaded
  /// `Full` neighbours (a chunk loaded from disk next to changed ones).
  pub(crate) fn seed_borders(
    &mut self,
    chunks: &HashMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
  ) {
    let Some(chunk) = full(chunks, pos) else {
      return;
    };
    let heights = chunk.heights();
    for d in Direction::HORIZONTAL {
      let (dx, _, dz) = d.offset();
      let npos = ChunkPos::new(pos.x + dx, pos.z + dz);
      let Some(other) = full(chunks, npos) else {
        continue;
      };
      for si in 0..chunk.section_count() {
        for layer in [BLOCK, SKY] {
          let a = layer_of(chunk, si, layer).uniform();
          let b = layer_of(other, si, layer).uniform();
          if a.is_some() && a == b {
            continue;
          }
          let y0 = heights.min_y + si as i32 * SECTION_SIZE;
          for ly in 0..SECTION_SIZE {
            for t in 0..CHUNK_WIDTH {
              let inner = border_cell(pos, d, t, y0 + ly);
              let outer = inner.offset(d);
              self.seed_pair(chunks, c, layer, inner, outer);
              self.seed_pair(chunks, c, layer, outer, inner);
            }
          }
        }
      }
    }
  }

  /// Queues `from` when its light would raise `to` (both loaded).
  fn seed_pair(
    &mut self,
    chunks: &HashMap<ChunkPos, Chunk>,
    c: &Content,
    layer: usize,
    from: BlockPos,
    to: BlockPos,
  ) {
    let (Some(lf), Some(lt)) =
      (level(chunks, layer, from), level(chunks, layer, to))
    else {
      return;
    };
    let reached = through(lf, opacity(chunks, c, to), false);
    if reached > lt {
      self.increase[layer].push_back((from, lf));
    }
  }

  /// Queues the cells of mixed sections of chunk `pos` whose light
  /// would raise a neighbour inside the chunk.
  fn seed_inside(
    &mut self,
    chunks: &HashMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
  ) {
    let chunk = full(chunks, pos).expect("lit just now");
    let min_y = chunk.heights().min_y;
    for si in 0..chunk.section_count() {
      if layer_of(chunk, si, SKY).uniform().is_some() {
        continue;
      }
      for i in 0..SECTION_VOLUME {
        let l = layer_of(chunk, si, SKY).get(i);
        if l <= MIN_LOSS {
          continue;
        }
        let p = cell_pos(pos, min_y, si, i);
        for d in Direction::ALL {
          let n = p.offset(d);
          if n.chunk() != pos {
            continue;
          }
          let Some(ln) = level(chunks, SKY, n) else {
            continue;
          };
          let down = d == Direction::Down;
          if through(l, opacity(chunks, c, n), down) > ln {
            self.increase[SKY].push_back((p, l));
            break;
          }
        }
      }
    }
  }

  /// Recomputes a changed cell from its emission and neighbours.
  fn recheck_cell(
    &mut self,
    chunks: &mut HashMap<ChunkPos, Chunk>,
    c: &Content,
    p: BlockPos,
  ) {
    for layer in [BLOCK, SKY] {
      let Some(old) = level(chunks, layer, p) else {
        continue;
      };
      let src = source(chunks, c, layer, p);
      let own = opacity(chunks, c, p);
      let mut best = src;
      for d in Direction::ALL {
        if let Some(ln) = level(chunks, layer, p.offset(d)) {
          let falling = layer == SKY && d == Direction::Up;
          best = best.max(through(ln, own, falling));
        }
      }
      if best > old {
        write(chunks, layer, p, best);
        self.increase[layer].push_back((p, best));
      } else if best < old {
        write(chunks, layer, p, src);
        if src > 0 {
          self.increase[layer].push_back((p, src));
        }
        self.decrease[layer].push_back((p, old));
      }
    }
  }

  /// Darkens the cells that took their light from `p` (level `l`).
  fn decrease_step(
    &mut self,
    chunks: &mut HashMap<ChunkPos, Chunk>,
    c: &Content,
    layer: usize,
    p: BlockPos,
    l: u8,
  ) {
    for d in Direction::ALL {
      let n = p.offset(d);
      let Some(ln) = level(chunks, layer, n) else {
        continue;
      };
      if ln == 0 {
        continue;
      }
      let column =
        layer == SKY && d == Direction::Down && l == MAX_LIGHT && ln == l;
      if ln < l || column {
        let src = source(chunks, c, layer, n);
        write(chunks, layer, n, src);
        if src > 0 {
          self.increase[layer].push_back((n, src));
        }
        self.decrease[layer].push_back((n, ln));
      } else {
        self.increase[layer].push_back((n, ln));
      }
    }
  }

  /// Spreads level `l` from `p` to darker neighbours.
  fn increase_step(
    &mut self,
    chunks: &mut HashMap<ChunkPos, Chunk>,
    c: &Content,
    layer: usize,
    p: BlockPos,
    l: u8,
  ) {
    if level(chunks, layer, p) != Some(l) {
      return;
    }
    for d in Direction::ALL {
      let n = p.offset(d);
      let Some(ln) = level(chunks, layer, n) else {
        continue;
      };
      let falling = layer == SKY && d == Direction::Down;
      let reached = through(l, opacity(chunks, c, n), falling);
      if reached > ln {
        write(chunks, layer, n, reached);
        self.increase[layer].push_back((n, reached));
      }
    }
  }
}

/// The first entry of the first non-empty layer queue.
fn pop(
  queues: &mut [VecDeque<(BlockPos, u8)>; 2],
) -> Option<(usize, BlockPos, u8)> {
  for (layer, q) in queues.iter_mut().enumerate() {
    if let Some((p, l)) = q.pop_front() {
      return Some((layer, p, l));
    }
  }
  None
}

/// The level after entering a cell of `opacity` from level `l`; sky
/// light 15 falls without loss through opacity 0 (Spec 1.7.1).
pub(crate) fn through(l: u8, opacity: u8, falling_sky: bool) -> u8 {
  if falling_sky && l == MAX_LIGHT && opacity == 0 {
    return MAX_LIGHT;
  }
  l.saturating_sub(opacity.max(MIN_LOSS))
}

/// Chunk `pos` when loaded and `Full`.
fn full(chunks: &HashMap<ChunkPos, Chunk>, pos: ChunkPos) -> Option<&Chunk> {
  chunks.get(&pos).filter(|c| c.status == ChunkStatus::Full)
}

/// Section index and cell index of `p` in its chunk, if in height.
fn locate(chunk: &Chunk, p: BlockPos) -> Option<(usize, usize)> {
  let h = chunk.heights();
  if !h.contains_y(p.y) {
    return None;
  }
  let si = ((p.y - h.min_y) / SECTION_SIZE) as usize;
  Some((si, p.local_index()))
}

/// One light layer of section `si`.
fn layer_of(chunk: &Chunk, si: usize, layer: usize) -> &LightLayer {
  let s = chunk.section(si);
  if layer == SKY {
    s.sky_light()
  } else {
    s.block_light()
  }
}

/// The light of `p` in a loaded `Full` chunk, `None` otherwise or
/// outside the height range.
fn level(
  chunks: &HashMap<ChunkPos, Chunk>,
  layer: usize,
  p: BlockPos,
) -> Option<u8> {
  let chunk = full(chunks, p.chunk())?;
  let (si, i) = locate(chunk, p)?;
  Some(layer_of(chunk, si, layer).get(i))
}

/// Sets the light of `p` and raises the revisions around it.
///
/// # Panics
///
/// When `p` is not in a loaded chunk's height range.
fn write(
  chunks: &mut HashMap<ChunkPos, Chunk>,
  layer: usize,
  p: BlockPos,
  v: u8,
) {
  let chunk = chunks.get_mut(&p.chunk()).expect("light write in a chunk");
  let (si, i) = locate(chunk, p).expect("light write in height");
  let s = chunk.section_mut(si);
  if layer == SKY {
    s.sky_light_mut().set(i, v);
  } else {
    s.block_light_mut().set(i, v);
  }
  bump_around(chunks, p);
}

/// The opacity of the state at `p` (loaded).
fn opacity(
  chunks: &HashMap<ChunkPos, Chunk>,
  c: &Content,
  p: BlockPos,
) -> u8 {
  let chunk = chunks.get(&p.chunk()).expect("opacity of a loaded cell");
  let (si, i) = locate(chunk, p).expect("opacity in height");
  c.blocks.info(chunk.section(si).get(i)).opacity
}

/// The light `p` makes itself: its emission, or for sky light at the
/// top layer, the open sky above it.
fn source(
  chunks: &HashMap<ChunkPos, Chunk>,
  c: &Content,
  layer: usize,
  p: BlockPos,
) -> u8 {
  let chunk = chunks.get(&p.chunk()).expect("source of a loaded cell");
  let (si, i) = locate(chunk, p).expect("source in height");
  let info = c.blocks.info(chunk.section(si).get(i));
  if layer == BLOCK {
    info.emission
  } else if p.y == chunk.heights().max_y() {
    through(MAX_LIGHT, info.opacity, true)
  } else {
    0
  }
}

/// Raises the revision of `p`'s section and of each section it
/// borders (architecture 4.3).
pub(crate) fn bump_around(
  chunks: &mut HashMap<ChunkPos, Chunk>,
  p: BlockPos,
) {
  bump_section(chunks, p);
  let edge = SECTION_SIZE - 1;
  let (x, y, z) = (
    p.x.rem_euclid(SECTION_SIZE),
    p.y.rem_euclid(SECTION_SIZE),
    p.z.rem_euclid(SECTION_SIZE),
  );
  for d in Direction::ALL {
    let at_edge = match d {
      Direction::West => x == 0,
      Direction::East => x == edge,
      Direction::Down => y == 0,
      Direction::Up => y == edge,
      Direction::North => z == 0,
      Direction::South => z == edge,
    };
    if at_edge {
      bump_section(chunks, p.offset(d));
    }
  }
}

/// Raises the revision of the section holding `p`, if loaded.
fn bump_section(chunks: &mut HashMap<ChunkPos, Chunk>, p: BlockPos) {
  if let Some(chunk) = chunks.get_mut(&p.chunk()) {
    if let Some((si, _)) = locate(chunk, p) {
      chunk.section_mut(si).bump_revision();
    }
  }
}

/// Raises every section revision of chunk `pos` and its neighbours.
fn bump_chunk_and_borders(
  chunks: &mut HashMap<ChunkPos, Chunk>,
  pos: ChunkPos,
) {
  for dz in -1..=1 {
    for dx in -1..=1 {
      if let Some(chunk) =
        chunks.get_mut(&ChunkPos::new(pos.x + dx, pos.z + dz))
      {
        for si in 0..chunk.section_count() {
          chunk.section_mut(si).bump_revision();
        }
      }
    }
  }
}

/// Writes the sky columns and finds the emitters of `chunk`; returns
/// each emitter with its level, already written.
fn light_columns(chunk: &mut Chunk, c: &Content) -> Vec<(BlockPos, u8)> {
  let heights = chunk.heights();
  let mut top = heights.min_y;
  for lz in 0..16 {
    for lx in 0..16 {
      top =
        top.max(chunk.height(crate::HeightmapKind::WorldSurface, lx, lz));
    }
  }
  for si in 0..chunk.section_count() {
    let y0 = heights.min_y + si as i32 * SECTION_SIZE;
    let sky = if y0 >= top { MAX_LIGHT } else { 0 };
    let s = chunk.section_mut(si);
    *s.sky_light_mut() = LightLayer::Uniform(sky);
    *s.block_light_mut() = LightLayer::Uniform(0);
  }
  // The top cell of the highest section that is not uniform sky.
  let start = if top > heights.min_y {
    let highest = (top - 1 - heights.min_y) / SECTION_SIZE;
    heights.min_y + (highest + 1) * SECTION_SIZE - 1
  } else {
    heights.min_y - 1
  };
  for lz in 0..16_u8 {
    for lx in 0..16_u8 {
      let mut l = MAX_LIGHT;
      let mut y = start;
      while y >= heights.min_y && l > 0 {
        let info = c.blocks.info(chunk.block(lx, y, lz));
        l = through(l, info.opacity, true);
        let si = ((y - heights.min_y) / SECTION_SIZE) as usize;
        let i = cell_index(lx, y, lz);
        chunk.section_mut(si).sky_light_mut().set(i, l);
        y -= 1;
      }
    }
  }
  let mut emitters = Vec::new();
  let pos = chunk.pos;
  for si in 0..chunk.section_count() {
    let Some(states) = chunk.section(si).states() else {
      continue;
    };
    let lit: Vec<(usize, u8)> = states
      .iter()
      .enumerate()
      .map(|(i, &s)| (i, c.blocks.info(s).emission))
      .filter(|&(_, e)| e > 0)
      .collect();
    for (i, e) in lit {
      chunk.section_mut(si).block_light_mut().set(i, e);
      emitters.push((cell_pos(pos, heights.min_y, si, i), e));
    }
  }
  emitters
}

/// The cell index of local (`lx`, `y`, `lz`).
fn cell_index(lx: u8, y: i32, lz: u8) -> usize {
  let ly = y.rem_euclid(SECTION_SIZE) as usize;
  (ly << 8) | (usize::from(lz) << 4) | usize::from(lx)
}

/// The world position of cell `i` of section `si` in chunk `pos`.
fn cell_pos(pos: ChunkPos, min_y: i32, si: usize, i: usize) -> BlockPos {
  let lx = (i & 15) as i32;
  let lz = ((i >> 4) & 15) as i32;
  let ly = (i >> 8) as i32;
  BlockPos::new(
    pos.min_block_x() + lx,
    min_y + si as i32 * SECTION_SIZE + ly,
    pos.min_block_z() + lz,
  )
}

/// Cell `t` along the side `d` of chunk `pos` at height `y`.
fn border_cell(pos: ChunkPos, d: Direction, t: i32, y: i32) -> BlockPos {
  let (x0, z0) = (pos.min_block_x(), pos.min_block_z());
  let far = CHUNK_WIDTH - 1;
  match d {
    Direction::North => BlockPos::new(x0 + t, y, z0),
    Direction::South => BlockPos::new(x0 + t, y, z0 + far),
    Direction::West => BlockPos::new(x0, y, z0 + t),
    Direction::East => BlockPos::new(x0 + far, y, z0 + t),
    Direction::Up | Direction::Down => {
      panic!("chunk borders are horizontal")
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_7_1_each_step_loses_at_least_1() {
    assert_eq!(through(14, 0, false), 13);
    assert_eq!(through(14, 3, false), 11);
    assert_eq!(through(1, 0, false), 0);
    assert_eq!(through(0, 0, false), 0);
  }

  #[test]
  fn spec_1_7_1_sky_15_falls_without_loss_through_clear_cells() {
    assert_eq!(through(15, 0, true), 15);
    assert_eq!(through(15, 1, true), 14);
    assert_eq!(through(14, 0, true), 13);
    assert_eq!(through(15, 0, false), 14);
  }

  #[test]
  fn spec_1_7_1_opaque_blocks_stop_light() {
    assert_eq!(through(15, 15, true), 0);
    assert_eq!(through(15, 15, false), 0);
  }

  #[test]
  fn cell_pos_inverts_cell_index() {
    let p = cell_pos(ChunkPos::new(-1, 2), -64, 5, cell_index(3, 20, 9));
    assert_eq!(p, BlockPos::new(-13, 20, 41));
  }
}
