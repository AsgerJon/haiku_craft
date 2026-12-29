//! LightEngine: breadth-first block and sky light updates (Spec 1.7.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::nibble_array::MAX_LIGHT;
use crate::{Chunk, ChunkStatus, LightLayer, Section};
use haiku_content::Content;
use haiku_core::{
  BlockPos, ChunkPos, Direction, PosMap, PosSet, SectionPos, CHUNK_WIDTH,
  SECTION_SIZE, SECTION_VOLUME,
};
use std::collections::VecDeque;
use std::ops::RangeInclusive;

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

/// The faces of a cell, one neighbour each: the length of
/// `Direction::ALL`.
const FACES: usize = Direction::ALL.len();

/// The largest local coordinate of a cell in its section (Spec 1.1.3).
const LAST: usize = SECTION_SIZE as usize - 1;

/// The cell index distance of one step along z: the cell index is
/// `(y << 8) | (z << 4) | x` (architecture 4.3).
const Z_STRIDE: usize = SECTION_SIZE as usize;

/// The cell index distance of one step along y (architecture 4.3).
const Y_STRIDE: usize = Z_STRIDE * Z_STRIDE;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Pending light work for the loaded `Full` chunks (architecture 3.3).
///
/// Each step loses max(1, opacity) of the cell entered; sky light 15
/// falls without loss through opacity 0 (Spec 1.7.1 (L291-L292)).
/// Decreases run before increases; an increase whose cell has changed
/// since it was queued is stale and skipped.
///
/// A light write does not raise a section revision at once. It records
/// the sections that `bump_around` names for its cell, and `process` and
/// `light_chunk` raise each recorded section once before they return. So
/// one call makes a section stale once, however many of its cells
/// changed, and the renderer rebuilds its mesh once. Nothing stays
/// recorded between calls.
///
/// The light layers are part of a saved chunk, so each light write marks
/// its chunk dirty (R572). A block change marks its own chunk only, and
/// its light may reach the chunks beside it. The queue itself is not saved
/// (`World::process_light`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LightEngine {
  /// The cells whose light fell, per layer, each with the level it had.
  decrease: [VecDeque<(BlockPos, u8)>; 2],
  /// The cells whose light must spread, per layer, each with its level
  /// when it was queued.
  increase: [VecDeque<(BlockPos, u8)>; 2],
  /// The cells whose block changed.
  recheck: VecDeque<BlockPos>,
  /// The sections whose revision the running call has yet to raise.
  touched: PosSet<SectionPos>,
  /// The section recorded last, so that a run of writes inside one
  /// section is hashed once. Always a member of `touched`.
  last_touched: Option<SectionPos>,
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
      touched: PosSet::default(),
      last_touched: None,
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

  /// Runs up to `max_steps` queue entries, then raises the revision of
  /// each section their light writes touched, once; returns the entries
  /// left.
  pub(crate) fn process(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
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
    self.raise_revisions(chunks);
    self.pending()
  }

  /// The first light of chunk `pos`, which must be loaded and `Full`:
  /// sky columns, emitters, and seeds where light must still spread,
  /// inside the chunk and across its borders. Every section of the
  /// chunk and of its loaded neighbours then has its revision raised
  /// once.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded or not `Full`.
  pub(crate) fn light_chunk(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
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
    self.seed_inside(chunk, c, pos);
    self.seed_borders(chunks, c, pos);
    self.touch_chunk_and_borders(chunks, pos);
    self.raise_revisions(chunks);
  }

  /// Brings the light of the loaded chunk `pos` along with its `sections`,
  /// whose blocks were just taken away but for a few (`World::raze`; R644).
  /// `before` holds the old sections, bottom to top. The new ones have their
  /// old sky light and no block light.
  ///
  /// Every lamp that is gone takes its light with it, also what of it lies
  /// outside of `sections`, and what stays keeps its own. Its first step is
  /// in the queue when this returns, and so is that of the light under and
  /// over `sections`, which comes in where rock kept it out. What comes from
  /// the side waits for `even_chunk`, and so does the sky, but for the open
  /// columns, down which it falls at once.
  ///
  /// Taking blocks away makes no cell darker under the sky, so its light is
  /// only raised here.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(crate) fn light_razed(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
    sections: &RangeInclusive<usize>,
    before: &[Section],
  ) {
    let chunk = chunks
      .get_mut(&pos)
      .unwrap_or_else(|| panic!("chunk {pos:?} to clear is not loaded"));
    let min_y = chunk.heights().min_y;
    let (first, last) = (*sections.start(), *sections.end());
    for (si, old) in sections.clone().zip(before) {
      for (i, e) in emitters_in(chunk, si, c) {
        chunk.section_mut(si).block_light_mut().set(i, e);
        let lamp = cell_pos(pos, min_y, si, i);
        self.increase[BLOCK].push_back((lamp, e));
      }
      let light = old.block_light();
      if light.uniform() == Some(0) {
        continue;
      }
      // What was lit inside is dark now, and so is all beside it. Only the
      // outermost cells have neighbours that may still shine by them.
      for i in 0..SECTION_VOLUME {
        let l = light.get(i);
        let ly = i / Y_STRIDE;
        let ends = (si == first && ly == 0) || (si == last && ly == LAST);
        if l > 0 && (ends || is_at_side(i)) {
          let cell = cell_pos(pos, min_y, si, i);
          self.decrease[BLOCK].push_back((cell, l));
        }
      }
    }
    // A block that stopped the light had none itself, so nothing above asks
    // for what shines right under and right over the sections. An entry
    // whose cell goes dark by the steps above is stale, and is skipped.
    let beyond = [
      first.checked_sub(1).map(|si| (si, LAST * Y_STRIDE)),
      (last + 1 < chunk.section_count()).then_some((last + 1, 0)),
    ];
    for (si, from) in beyond.into_iter().flatten() {
      let light = chunk.section(si).block_light();
      for i in from..from + Y_STRIDE {
        let l = light.get(i);
        if l > MIN_LOSS {
          let cell = cell_pos(pos, min_y, si, i);
          self.increase[BLOCK].push_back((cell, l));
        }
      }
    }
    open_sky(chunk, c);
    self.raise_round(chunks, pos, sections);
  }

  /// Raises the revision of the sections `sections` of the loaded chunk
  /// `pos` and of all that touch them, once each: their blocks were changed
  /// in one go (R644).
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(crate) fn raise_round(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    pos: ChunkPos,
    sections: &RangeInclusive<usize>,
  ) {
    let chunk = chunks
      .get(&pos)
      .unwrap_or_else(|| panic!("chunk {pos:?} to draw is not loaded"));
    let bottom = chunk.heights().min_section();
    let low = bottom + *sections.start() as i32 - 1;
    let high = bottom + *sections.end() as i32 + 1;
    for dz in -1..=1 {
      for dx in -1..=1 {
        for y in low..=high {
          self.touched.insert(SectionPos {
            x: pos.x + dx,
            y,
            z: pos.z + dz,
          });
        }
      }
    }
    self.raise_revisions(chunks);
  }

  /// Queues the light that must still spread in the chunk `pos` and across
  /// its borders, after the sky was opened over it (`light_razed`), and
  /// raises the revision of each of its sections that holds a block. Does
  /// nothing for a chunk that is not loaded and `Full` (R644).
  pub(crate) fn even_chunk(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
  ) {
    let Some(chunk) = full(chunks, pos) else {
      return;
    };
    self.seed_inside(chunk, c, pos);
    self.seed_borders(chunks, c, pos);
    let bottom = chunk.heights().min_section();
    for si in 0..chunk.section_count() {
      if !chunk.section(si).is_empty() {
        self.touched.insert(SectionPos {
          x: pos.x,
          y: bottom + si as i32,
          z: pos.z,
        });
      }
    }
    self.raise_revisions(chunks);
  }

  /// Queues light that must cross between chunk `pos` and its loaded
  /// `Full` neighbours (a chunk loaded from disk next to changed ones).
  /// Both chunks of a border are looked up once and read directly.
  pub(crate) fn seed_borders(
    &mut self,
    chunks: &PosMap<ChunkPos, Chunk>,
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
              self.seed_pair(c, layer, (chunk, inner), (other, outer));
              self.seed_pair(c, layer, (other, outer), (chunk, inner));
            }
          }
        }
      }
    }
  }

  /// Queues the cell `from` when its light would raise the cell `to`.
  /// Each cell comes with the chunk that holds it; a cell outside its
  /// chunk's height range has no light and seeds nothing.
  fn seed_pair(
    &mut self,
    c: &Content,
    layer: usize,
    from: (&Chunk, BlockPos),
    to: (&Chunk, BlockPos),
  ) {
    let (Some(lf), Some((si, i))) =
      (level_in(from.0, layer, from.1), locate(to.0, to.1))
    else {
      return;
    };
    let lt = layer_of(to.0, si, layer).get(i);
    let reached = through(lf, opacity_in(to.0, c, si, i), false);
    if reached > lt {
      self.increase[layer].push_back((from.1, lf));
    }
  }

  /// Queues the cells of mixed sections of `chunk`, the chunk at `pos`,
  /// whose light would raise a neighbour inside the chunk. The chunk's
  /// own sections are read directly, by section and cell index.
  fn seed_inside(&mut self, chunk: &Chunk, c: &Content, pos: ChunkPos) {
    let min_y = chunk.heights().min_y;
    let count = chunk.section_count();
    for si in 0..count {
      let sky = layer_of(chunk, si, SKY);
      if sky.uniform().is_some() {
        continue;
      }
      for i in 0..SECTION_VOLUME {
        let l = sky.get(i);
        if l <= MIN_LOSS {
          continue;
        }
        for d in Direction::ALL {
          let Some((nsi, ni)) = inside_neighbour(count, si, i, d) else {
            continue;
          };
          let ln = layer_of(chunk, nsi, SKY).get(ni);
          let down = d == Direction::Down;
          if through(l, opacity_in(chunk, c, nsi, ni), down) > ln {
            let p = cell_pos(pos, min_y, si, i);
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
    chunks: &mut PosMap<ChunkPos, Chunk>,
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
        self.write(chunks, layer, p, best);
        self.increase[layer].push_back((p, best));
      } else if best < old {
        self.write(chunks, layer, p, src);
        if src > 0 {
          self.increase[layer].push_back((p, src));
        }
        self.decrease[layer].push_back((p, old));
      }
    }
  }

  /// Darkens the cells that took their light from `p` (level `l`).
  ///
  /// The chunk of `p` is looked up once and serves every neighbour
  /// inside it; a neighbour across a chunk border costs one lookup of
  /// its own. What happens to a neighbour depends on that cell alone,
  /// so the neighbours are handled chunk by chunk and their queue
  /// entries are then added in the order of `Direction::ALL`.
  fn decrease_step(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    layer: usize,
    p: BlockPos,
    l: u8,
  ) {
    let home_pos = p.chunk();
    let cells = Direction::ALL.map(|d| p.offset(d));
    let mut found = [None; FACES];
    if let Some(home) = full_mut(chunks, home_pos) {
      for (k, d) in Direction::ALL.into_iter().enumerate() {
        if cells[k].chunk() == home_pos {
          found[k] = darken(home, c, layer, cells[k], l, d);
        }
      }
    }
    for (k, d) in Direction::ALL.into_iter().enumerate() {
      let there = cells[k].chunk();
      if there == home_pos {
        continue;
      }
      if let Some(other) = full_mut(chunks, there) {
        found[k] = darken(other, c, layer, cells[k], l, d);
      }
    }
    for (n, outcome) in cells.into_iter().zip(found) {
      let Some((ln, darkened)) = outcome else {
        continue;
      };
      let Some(src) = darkened else {
        self.increase[layer].push_back((n, ln));
        continue;
      };
      self.touch_around(n);
      if src > 0 {
        self.increase[layer].push_back((n, src));
      }
      self.decrease[layer].push_back((n, ln));
    }
  }

  /// Spreads level `l` from `p` to darker neighbours.
  ///
  /// The chunk of `p` is looked up once and serves every neighbour
  /// inside it; a neighbour across a chunk border costs one lookup of
  /// its own. What happens to a neighbour depends on that cell alone,
  /// so the neighbours are handled chunk by chunk and their queue
  /// entries are then added in the order of `Direction::ALL`.
  fn increase_step(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    layer: usize,
    p: BlockPos,
    l: u8,
  ) {
    let home_pos = p.chunk();
    let Some(home) = full_mut(chunks, home_pos) else {
      return;
    };
    if level_in(home, layer, p) != Some(l) {
      return;
    }
    let cells = Direction::ALL.map(|d| p.offset(d));
    let mut raised = [None; FACES];
    for (k, d) in Direction::ALL.into_iter().enumerate() {
      if cells[k].chunk() == home_pos {
        raised[k] = raise(home, c, layer, cells[k], l, d);
      }
    }
    for (k, d) in Direction::ALL.into_iter().enumerate() {
      let there = cells[k].chunk();
      if there == home_pos {
        continue;
      }
      if let Some(other) = full_mut(chunks, there) {
        raised[k] = raise(other, c, layer, cells[k], l, d);
      }
    }
    for (n, reached) in cells.into_iter().zip(raised) {
      if let Some(reached) = reached {
        self.touch_around(n);
        self.increase[layer].push_back((n, reached));
      }
    }
  }

  /// Sets the light of `p` and records the sections around it.
  ///
  /// # Panics
  ///
  /// When `p` is not in a loaded chunk's height range.
  fn write(
    &mut self,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    layer: usize,
    p: BlockPos,
    v: u8,
  ) {
    let chunk = chunks.get_mut(&p.chunk()).expect("light write in a chunk");
    let (si, i) = locate(chunk, p).expect("light write in height");
    layer_mut(chunk, si, layer).set(i, v);
    chunk.dirty = true;
    self.touch_around(p);
  }

  /// Records the section of `p` and each section whose border holds `p`:
  /// the sections whose revision `bump_around` raises for a block write
  /// at `p` (architecture 4.3). A recorded section that turns out not to
  /// be loaded is dropped when the revisions are raised.
  fn touch_around(&mut self, p: BlockPos) {
    let own = p.section();
    if self.last_touched != Some(own) {
      self.touched.insert(own);
      self.last_touched = Some(own);
    }
    each_beside(p, |q| {
      self.touched.insert(q.section());
    });
  }

  /// Records every section of chunk `pos` and of its loaded neighbours:
  /// the first light of a chunk changes how each of them looks.
  fn touch_chunk_and_borders(
    &mut self,
    chunks: &PosMap<ChunkPos, Chunk>,
    pos: ChunkPos,
  ) {
    for dz in -1..=1 {
      for dx in -1..=1 {
        let at = ChunkPos::new(pos.x + dx, pos.z + dz);
        let Some(chunk) = chunks.get(&at) else {
          continue;
        };
        let bottom = chunk.heights().min_section();
        for si in 0..chunk.section_count() {
          self.touched.insert(SectionPos {
            x: at.x,
            y: bottom + si as i32,
            z: at.z,
          });
        }
      }
    }
  }

  /// Raises the revision of every recorded section once and forgets
  /// the record. A recorded section without a loaded chunk, or outside
  /// its chunk's height range, has no revision to raise: `bump_around`
  /// names the sections beside a cell whether or not they exist.
  fn raise_revisions(&mut self, chunks: &mut PosMap<ChunkPos, Chunk>) {
    self.last_touched = None;
    for at in self.touched.drain() {
      let Some(chunk) = chunks.get_mut(&at.chunk()) else {
        continue;
      };
      let above_bottom = at.y - chunk.heights().min_section();
      let Ok(si) = usize::try_from(above_bottom) else {
        continue;
      };
      if si < chunk.section_count() {
        chunk.bump_revision(si);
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
fn full(chunks: &PosMap<ChunkPos, Chunk>, pos: ChunkPos) -> Option<&Chunk> {
  chunks.get(&pos).filter(|c| c.status == ChunkStatus::Full)
}

/// Chunk `pos`, writable, when loaded and `Full`.
fn full_mut(
  chunks: &mut PosMap<ChunkPos, Chunk>,
  pos: ChunkPos,
) -> Option<&mut Chunk> {
  chunks
    .get_mut(&pos)
    .filter(|c| c.status == ChunkStatus::Full)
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

/// One light layer of section `si`, writable.
fn layer_mut(chunk: &mut Chunk, si: usize, layer: usize) -> &mut LightLayer {
  let s = chunk.section_mut(si);
  if layer == SKY {
    s.sky_light_mut()
  } else {
    s.block_light_mut()
  }
}

/// The light of `p` in a loaded `Full` chunk, `None` otherwise or
/// outside the height range.
fn level(
  chunks: &PosMap<ChunkPos, Chunk>,
  layer: usize,
  p: BlockPos,
) -> Option<u8> {
  level_in(full(chunks, p.chunk())?, layer, p)
}

/// The light of `p`, a cell of `chunk`; `None` outside the height
/// range.
fn level_in(chunk: &Chunk, layer: usize, p: BlockPos) -> Option<u8> {
  let (si, i) = locate(chunk, p)?;
  Some(layer_of(chunk, si, layer).get(i))
}

/// The opacity of the state at `p` (loaded).
fn opacity(
  chunks: &PosMap<ChunkPos, Chunk>,
  c: &Content,
  p: BlockPos,
) -> u8 {
  let chunk = chunks.get(&p.chunk()).expect("opacity of a loaded cell");
  let (si, i) = locate(chunk, p).expect("opacity in height");
  opacity_in(chunk, c, si, i)
}

/// The opacity of the state in cell `i` of section `si` of `chunk`.
fn opacity_in(chunk: &Chunk, c: &Content, si: usize, i: usize) -> u8 {
  c.blocks.info(chunk.section(si).get(i)).opacity
}

/// The light `p` makes itself: its emission, or for sky light at the
/// top layer, the open sky above it.
fn source(
  chunks: &PosMap<ChunkPos, Chunk>,
  c: &Content,
  layer: usize,
  p: BlockPos,
) -> u8 {
  let chunk = chunks.get(&p.chunk()).expect("source of a loaded cell");
  source_in(chunk, c, layer, p)
}

/// The light that `p`, a cell of `chunk`, makes itself (see `source`).
///
/// # Panics
///
/// When `p` is outside the chunk's height range.
fn source_in(chunk: &Chunk, c: &Content, layer: usize, p: BlockPos) -> u8 {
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

/// Raises the light of `n`, a cell of `chunk`, to what level `l`
/// reaches when it enters `n` in direction `d`. Returns the new level,
/// or `None` when `n` is outside the height range or at least as
/// bright already.
fn raise(
  chunk: &mut Chunk,
  c: &Content,
  layer: usize,
  n: BlockPos,
  l: u8,
  d: Direction,
) -> Option<u8> {
  let (si, i) = locate(chunk, n)?;
  let ln = layer_of(chunk, si, layer).get(i);
  let falling = layer == SKY && d == Direction::Down;
  let reached = through(l, opacity_in(chunk, c, si, i), falling);
  if reached <= ln {
    return None;
  }
  layer_mut(chunk, si, layer).set(i, reached);
  chunk.dirty = true;
  Some(reached)
}

/// Judges `n`, a cell of `chunk` that a cell of level `l` reached in
/// direction `d`, after that cell lost its light. Returns `None` when
/// `n` is outside the height range or dark. Otherwise returns the level
/// of `n` and, when `n` took its light from that cell, the light `n`
/// makes itself, which is written to `n`. A cell with a lower level
/// took its light from there, and so did a cell of sky light 15 right
/// below a cell of sky light 15.
fn darken(
  chunk: &mut Chunk,
  c: &Content,
  layer: usize,
  n: BlockPos,
  l: u8,
  d: Direction,
) -> Option<(u8, Option<u8>)> {
  let (si, i) = locate(chunk, n)?;
  let ln = layer_of(chunk, si, layer).get(i);
  if ln == 0 {
    return None;
  }
  let column =
    layer == SKY && d == Direction::Down && l == MAX_LIGHT && ln == l;
  if ln < l || column {
    let src = source_in(chunk, c, layer, n);
    layer_mut(chunk, si, layer).set(i, src);
    chunk.dirty = true;
    Some((ln, Some(src)))
  } else {
    Some((ln, None))
  }
}

/// The section index and cell index of the neighbour of cell `i` of
/// section `si` in direction `d`, in a chunk of `count` sections.
/// `None` when that neighbour lies in another chunk or outside the
/// height range.
fn inside_neighbour(
  count: usize,
  si: usize,
  i: usize,
  d: Direction,
) -> Option<(usize, usize)> {
  let lx = i % Z_STRIDE;
  let lz = (i / Z_STRIDE) % Z_STRIDE;
  let ly = i / Y_STRIDE;
  match d {
    Direction::Down if ly > 0 => Some((si, i - Y_STRIDE)),
    Direction::Down if si > 0 => Some((si - 1, i + LAST * Y_STRIDE)),
    Direction::Up if ly < LAST => Some((si, i + Y_STRIDE)),
    Direction::Up if si + 1 < count => Some((si + 1, i - LAST * Y_STRIDE)),
    Direction::North if lz > 0 => Some((si, i - Z_STRIDE)),
    Direction::South if lz < LAST => Some((si, i + Z_STRIDE)),
    Direction::West if lx > 0 => Some((si, i - 1)),
    Direction::East if lx < LAST => Some((si, i + 1)),
    _ => None,
  }
}

/// The steps along one axis from the cell coordinate `v` to the sections
/// within one cell of it: 0 to its own, and -1 or 1 to the next one when
/// `v` is in the outermost layer of its section on that side.
fn edge_steps(v: i32) -> &'static [i32] {
  match v.rem_euclid(SECTION_SIZE) {
    0 => &[0, -1],
    at if at == SECTION_SIZE - 1 => &[0, 1],
    _ => &[0],
  }
}

/// Calls `visit` with one cell of each other section whose mesh reads the
/// cell `p`: those that share a face, an edge, or a corner with the
/// section of `p` there, up to 7 (R572).
///
/// A mesh is built from its section and a border one cell wide, corners
/// included. The smooth light and the shade of a face corner read the cell
/// diagonal to it, and so does the height of a corner of a fluid.
fn each_beside(p: BlockPos, mut visit: impl FnMut(BlockPos)) {
  for &dx in edge_steps(p.x) {
    for &dy in edge_steps(p.y) {
      for &dz in edge_steps(p.z) {
        if (dx, dy, dz) != (0, 0, 0) {
          visit(p.add(dx, dy, dz));
        }
      }
    }
  }
}

/// Raises the revision of `p`'s section and of each section whose border
/// holds `p` (architecture 4.3).
pub(crate) fn bump_around(
  chunks: &mut PosMap<ChunkPos, Chunk>,
  p: BlockPos,
) {
  bump_section(chunks, p);
  each_beside(p, |q| bump_section(chunks, q));
}

/// Raises the revision of the section holding `p`, if loaded.
fn bump_section(chunks: &mut PosMap<ChunkPos, Chunk>, p: BlockPos) {
  if let Some(chunk) = chunks.get_mut(&p.chunk()) {
    if let Some((si, _)) = locate(chunk, p) {
      chunk.bump_revision(si);
    }
  }
}

/// Writes the sky columns and finds the emitters of `chunk`; returns
/// each emitter with its level, already written.
fn light_columns(chunk: &mut Chunk, c: &Content) -> Vec<(BlockPos, u8)> {
  chunk.dirty = true;
  for si in 0..chunk.section_count() {
    let s = chunk.section_mut(si);
    *s.sky_light_mut() = LightLayer::Uniform(0);
    *s.block_light_mut() = LightLayer::Uniform(0);
  }
  open_sky(chunk, c);
  let min_y = chunk.heights().min_y;
  let mut emitters = Vec::new();
  let pos = chunk.pos;
  for si in 0..chunk.section_count() {
    for (i, e) in emitters_in(chunk, si, c) {
      chunk.section_mut(si).block_light_mut().set(i, e);
      emitters.push((cell_pos(pos, min_y, si, i), e));
    }
  }
  emitters
}

/// The cells of section `si` of `chunk` that shine, each with its level.
fn emitters_in(chunk: &Chunk, si: usize, c: &Content) -> Vec<(usize, u8)> {
  let Some(states) = chunk.section(si).states() else {
    return Vec::new();
  };
  states
    .iter()
    .enumerate()
    .map(|(i, &s)| (i, c.blocks.info(s).emission))
    .filter(|&(_, e)| e > 0)
    .collect()
}

/// Lets the light of the sky fall down the columns of `chunk`, as far as it
/// comes straight from above. It raises a cell to that and darkens none, so
/// what was lit from the side stays so (R644).
fn open_sky(chunk: &mut Chunk, c: &Content) {
  chunk.dirty = true;
  let heights = chunk.heights();
  let mut top = heights.min_y;
  for lz in 0..16 {
    for lx in 0..16 {
      top =
        top.max(chunk.height(crate::HeightmapKind::WorldSurface, lx, lz));
    }
  }
  for si in 0..chunk.section_count() {
    if heights.min_y + si as i32 * SECTION_SIZE >= top {
      let sky = LightLayer::Uniform(MAX_LIGHT);
      *chunk.section_mut(si).sky_light_mut() = sky;
    }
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
        let layer = chunk.section_mut(si).sky_light_mut();
        if l > layer.get(i) {
          layer.set(i, l);
        }
        y -= 1;
      }
    }
  }
}

/// Whether cell `i` of a section lies at one of its four upright sides.
fn is_at_side(i: usize) -> bool {
  let (lx, lz) = (i % Z_STRIDE, (i / Z_STRIDE) % Z_STRIDE);
  lx == 0 || lx == LAST || lz == 0 || lz == LAST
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
  use haiku_content::BlockStateId;
  use haiku_core::{DimensionHeights, Rng};
  use std::collections::HashSet;

  /// The height range of the test worlds: two sections, the lower one
  /// below y 0, so that a section border, the top layer, and negative
  /// heights are all close together. Our own choice for the tests.
  const HEIGHTS: DimensionHeights = DimensionHeights {
    min_y: -16,
    height: 32,
    logical_height: 32,
  };

  /// The lowest chunk index of a test world on both axes, so that the
  /// world has negative block coordinates. Our own choice.
  const FIRST_CHUNK: i32 = -1;

  /// The chunks of a test world along x and along z: 3 by 3 chunks, the
  /// smallest world in which a chunk has a neighbour on every side.
  const CHUNKS_ACROSS: i32 = 3;

  /// The lowest block coordinate of a test world on x and on z.
  const WORLD_MIN: i32 = FIRST_CHUNK * CHUNK_WIDTH;

  /// The cells of a test world along x and along z.
  const WORLD_SPAN: i32 = CHUNKS_ACROSS * CHUNK_WIDTH;

  /// The random worlds compared with the brute-force light. Our own
  /// choice: enough to meet many shapes, few enough to stay quick.
  const SEEDS: u64 = 24;

  /// The block changes of one round of the brute-force comparison.
  /// Our own choice.
  const CHANGES: usize = 12;

  /// The queue entries run between two block changes when changes
  /// arrive during unfinished light work. Our own choice: far fewer
  /// than one change needs, so that work is always left over.
  const SLICE: usize = 40;

  /// The seed of the random world of the revision tests. Our own
  /// choice.
  const REVISION_SEED: u64 = 77;

  /// The ground level of the first chunk of a random world above the
  /// lowest layer. Our own choice: low enough to leave the chunk's
  /// upper section all air, which gives it uniform sky light.
  const LOW_GROUND: i32 = 5;

  /// The layers above the ground of a column that may hold floating
  /// blocks. Our own choice: together with `LOW_GROUND` it stays below
  /// the upper section.
  const FLOAT_BAND: i32 = 6;

  /// One column in this many of a random world is an open shaft, with
  /// sky down to the lowest layer. Our own choice.
  const SHAFT_ODDS: u32 = 8;

  /// The chunk positions of a test world, sorted.
  fn world_chunks() -> Vec<ChunkPos> {
    let mut out = Vec::new();
    for x in FIRST_CHUNK..FIRST_CHUNK + CHUNKS_ACROSS {
      for z in FIRST_CHUNK..FIRST_CHUNK + CHUNKS_ACROSS {
        out.push(ChunkPos::new(x, z));
      }
    }
    out
  }

  /// All-air chunks at `positions`, none of them lit.
  fn air_chunks(positions: &[ChunkPos]) -> PosMap<ChunkPos, Chunk> {
    positions
      .iter()
      .map(|&p| (p, Chunk::new(p, HEIGHTS)))
      .collect()
  }

  /// Marks each chunk at `positions` `Full` and gives it its first
  /// light, in the given order, as `World::finish_chunk` does. The
  /// queue is not run.
  fn finish_all(
    engine: &mut LightEngine,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    positions: &[ChunkPos],
  ) {
    for &pos in positions {
      let chunk = chunks.get_mut(&pos).expect("a chunk of the world");
      chunk.status = ChunkStatus::Full;
      engine.light_chunk(chunks, c, pos);
    }
  }

  /// Writes state `s` at `p` as a block change does: the state first,
  /// then a recheck when the state changed.
  fn change(
    engine: &mut LightEngine,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    p: BlockPos,
    s: BlockStateId,
  ) {
    let chunk = chunks.get_mut(&p.chunk()).expect("a chunk of the world");
    let lx = p.x.rem_euclid(CHUNK_WIDTH) as u8;
    let lz = p.z.rem_euclid(CHUNK_WIDTH) as u8;
    if chunk.set_raw(lx, p.y, lz, s, c) != s {
      engine.recheck(p);
    }
  }

  /// The opacity and the emission of state `s`.
  fn facts(c: &Content, s: BlockStateId) -> (u8, u8) {
    let info = c.blocks.info(s);
    (info.opacity, info.emission)
  }

  /// The opacity and the emission of the block at `p`, a cell of the
  /// test world.
  fn cell_facts(
    chunks: &PosMap<ChunkPos, Chunk>,
    c: &Content,
    p: BlockPos,
  ) -> (u8, u8) {
    let chunk = chunks.get(&p.chunk()).expect("a chunk of the world");
    let lx = p.x.rem_euclid(CHUNK_WIDTH) as u8;
    let lz = p.z.rem_euclid(CHUNK_WIDTH) as u8;
    facts(c, chunk.block(lx, p.y, lz))
  }

  /// The states the random worlds are built from, by what they do to
  /// light: first the blocks that stop it, then the blocks that let it
  /// through (clear ones and ones that dim it), then the light sources.
  /// One state stands for each pair of opacity and emission that the
  /// catalog holds; air is left out.
  ///
  /// # Panics
  ///
  /// When the catalog lacks an opaque block, a block that lets light
  /// through, or light sources of at least three levels.
  fn palette(c: &Content) -> [Vec<BlockStateId>; 3] {
    let mut seen = HashSet::new();
    let mut kinds = [Vec::new(), Vec::new(), Vec::new()];
    for index in 1..c.blocks.state_count() {
      let id = u16::try_from(index).expect("a state id is a u16");
      let s = BlockStateId(id);
      let (opacity, emission) = facts(c, s);
      if !seen.insert((opacity, emission)) {
        continue;
      }
      let kind: usize = if emission > 0 {
        2
      } else if opacity < MAX_LIGHT {
        1
      } else {
        0
      };
      kinds[kind].push(s);
    }
    let [rocks, veils, lights] = &kinds;
    assert!(!rocks.is_empty(), "the catalog has no opaque block");
    assert!(!veils.is_empty(), "the catalog has no clear block");
    let levels: HashSet<u8> =
      lights.iter().map(|&s| facts(c, s).1).collect();
    assert!(levels.len() >= 3, "light sources of {levels:?} only");
    kinds
  }

  /// A random member of `states`.
  fn any(rng: &mut Rng, states: &[BlockStateId]) -> BlockStateId {
    states[rng.below(states.len() as u32) as usize]
  }

  /// A random state for a cell in the ground: of 1,000 cells about 6
  /// hold a light source, 44 a block that lets light through, 650 an
  /// opaque block, and 300 air, which makes caves. Our own mixture.
  fn ground_state(
    rng: &mut Rng,
    kinds: &[Vec<BlockStateId>; 3],
  ) -> BlockStateId {
    let [rocks, veils, lights] = kinds;
    match rng.below(1_000) {
      0..=5 => any(rng, lights),
      6..=49 => any(rng, veils),
      50..=699 => any(rng, rocks),
      _ => BlockStateId::AIR,
    }
  }

  /// A random state for a cell just above the ground: of 1,000 cells
  /// about 4 hold a light source, 10 a block that lets light through,
  /// and 30 an opaque block, which makes overhangs. Our own mixture.
  fn floating_state(
    rng: &mut Rng,
    kinds: &[Vec<BlockStateId>; 3],
  ) -> BlockStateId {
    let [rocks, veils, lights] = kinds;
    match rng.below(1_000) {
      0..=3 => any(rng, lights),
      4..=13 => any(rng, veils),
      14..=43 => any(rng, rocks),
      _ => BlockStateId::AIR,
    }
  }

  /// Fills the chunks of a test world from `rng`. One column in
  /// `SHAFT_ODDS` stays an open shaft. Every other column gets porous
  /// ground up to a height near its chunk's level, and a few floating
  /// blocks in the `FLOAT_BAND` layers above. The first chunk lies
  /// low, so its upper section is open sky; the ground of the last
  /// chunk reaches past the top layer.
  fn scatter(
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    rng: &mut Rng,
    kinds: &[Vec<BlockStateId>; 3],
  ) {
    let (bottom, top) = (HEIGHTS.min_y, HEIGHTS.max_y());
    let positions = world_chunks();
    let last = positions.len() - 1;
    for (n, pos) in positions.into_iter().enumerate() {
      let base = if n == 0 {
        bottom + LOW_GROUND
      } else if n == last {
        top + 2
      } else {
        rng.range_i32(bottom + 2, top + 2)
      };
      let chunk = chunks.get_mut(&pos).expect("a chunk of the world");
      for lz in 0..16_u8 {
        for lx in 0..16_u8 {
          if rng.below(SHAFT_ODDS) == 0 {
            continue;
          }
          let ground = base + rng.range_i32(-2, 2);
          for y in bottom..=top.min(ground + FLOAT_BAND - 1) {
            let s = if y < ground {
              ground_state(rng, kinds)
            } else {
              floating_state(rng, kinds)
            };
            chunk.set_raw(lx, y, lz, s, c);
          }
        }
      }
    }
  }

  /// The index of `p` in the brute-force arrays, `None` outside the
  /// test world.
  fn slot(p: BlockPos) -> Option<usize> {
    let (x, z) = (p.x - WORLD_MIN, p.z - WORLD_MIN);
    let y = p.y - HEIGHTS.min_y;
    let inside = (0..WORLD_SPAN).contains(&x)
      && (0..WORLD_SPAN).contains(&z)
      && (0..HEIGHTS.height).contains(&y);
    if !inside {
      return None;
    }
    Some(((y * WORLD_SPAN + z) * WORLD_SPAN + x) as usize)
  }

  /// Every cell of the test world, in `slot` order.
  fn world_cells() -> Vec<BlockPos> {
    let mut out = Vec::new();
    for y in HEIGHTS.min_y..=HEIGHTS.max_y() {
      for z in WORLD_MIN..WORLD_MIN + WORLD_SPAN {
        for x in WORLD_MIN..WORLD_MIN + WORLD_SPAN {
          out.push(BlockPos::new(x, y, z));
        }
      }
    }
    out
  }

  /// For each cell of `cells`, the slot of its neighbour in each
  /// direction of `Direction::ALL`; `None` outside the test world.
  fn neighbour_slots(cells: &[BlockPos]) -> Vec<[Option<usize>; FACES]> {
    cells
      .iter()
      .map(|&p| Direction::ALL.map(|d| slot(p.offset(d))))
      .collect()
  }

  /// The step rule, written out here apart from `through`, from the
  /// doc of `LightEngine` and Spec 1.7.1 (L291 to L293): a step loses
  /// the opacity of the cell entered and at least 1, and sky light 15
  /// falls without loss through a cell of opacity 0.
  fn enter(l: u8, opacity: u8, falling_sky: bool) -> u8 {
    if falling_sky && l == 15 && opacity == 0 {
      15
    } else {
      l.saturating_sub(opacity.max(1))
    }
  }

  /// The light of a test world by brute force: its block light and its
  /// sky light, each in `slot` order.
  ///
  /// Every cell starts at the light it makes itself: its emission, and
  /// on the top layer the open sky entering it (Spec 1.7.1 (L292)).
  /// Whole passes over the world then raise each cell to the most that
  /// a neighbour gives it under `enter`, until a pass raises nothing.
  /// Only light from the cell above counts as falling. The passes run
  /// down and up in turn, which only makes them fewer.
  fn brute_force(
    chunks: &PosMap<ChunkPos, Chunk>,
    c: &Content,
    cells: &[BlockPos],
    near: &[[Option<usize>; FACES]],
  ) -> [Vec<u8>; 2] {
    let made: Vec<(u8, u8)> =
      cells.iter().map(|&p| cell_facts(chunks, c, p)).collect();
    let mut light = [vec![0_u8; cells.len()], vec![0_u8; cells.len()]];
    for (s, &p) in cells.iter().enumerate() {
      let (opacity, emission) = made[s];
      light[BLOCK][s] = emission;
      if p.y == HEIGHTS.max_y() {
        light[SKY][s] = enter(15, opacity, true);
      }
    }
    let mut order: Vec<usize> = (0..cells.len()).rev().collect();
    loop {
      let mut rose = false;
      for &s in &order {
        let opacity = made[s].0;
        for layer in [BLOCK, SKY] {
          let mut best = light[layer][s];
          for (d, n) in Direction::ALL.into_iter().zip(near[s]) {
            let Some(n) = n else {
              continue;
            };
            let falling = layer == SKY && d == Direction::Up;
            best = best.max(enter(light[layer][n], opacity, falling));
          }
          if best > light[layer][s] {
            light[layer][s] = best;
            rose = true;
          }
        }
      }
      if !rose {
        return light;
      }
      order.reverse();
    }
  }

  /// Panics unless the engine's light equals the brute-force light in
  /// every cell of the test world.
  fn assert_brute_force(
    chunks: &PosMap<ChunkPos, Chunk>,
    c: &Content,
    cells: &[BlockPos],
    near: &[[Option<usize>; FACES]],
    what: &str,
  ) {
    let want = brute_force(chunks, c, cells, near);
    for (s, &p) in cells.iter().enumerate() {
      for layer in [BLOCK, SKY] {
        let got = level(chunks, layer, p);
        let want = Some(want[layer][s]);
        assert_eq!(got, want, "{what}: layer {layer} at {p:?}");
      }
    }
  }

  /// A random cell of the test world.
  fn random_cell(rng: &mut Rng) -> BlockPos {
    let far = WORLD_MIN + WORLD_SPAN - 1;
    let x = rng.range_i32(WORLD_MIN, far);
    let y = rng.range_i32(HEIGHTS.min_y, HEIGHTS.max_y());
    let z = rng.range_i32(WORLD_MIN, far);
    BlockPos::new(x, y, z)
  }

  /// Makes one random block change: a cell dug out, a block of any
  /// kind placed, the next light source after a random cell removed
  /// (a cell dug out when no source is left), or an opaque block put
  /// on the top layer of a column.
  fn random_change(
    engine: &mut LightEngine,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    rng: &mut Rng,
    kinds: &[Vec<BlockStateId>; 3],
    cells: &[BlockPos],
  ) {
    let at = random_cell(rng);
    let (p, s) = match rng.below(4) {
      0 => (at, BlockStateId::AIR),
      1 => {
        let kind = rng.below(3) as usize;
        (at, any(rng, &kinds[kind]))
      }
      2 => {
        let start = rng.below(cells.len() as u32) as usize;
        let lit = cells
          .iter()
          .cycle()
          .skip(start)
          .take(cells.len())
          .find(|&&q| cell_facts(chunks, c, q).1 > 0);
        match lit {
          Some(&lamp) => (lamp, BlockStateId::AIR),
          None => (at, BlockStateId::AIR),
        }
      }
      _ => {
        let roof = BlockPos::new(at.x, HEIGHTS.max_y(), at.z);
        (roof, any(rng, &kinds[0]))
      }
    };
    change(engine, chunks, c, p, s);
  }

  /// The revision of every section of `chunks`, by section position.
  fn revisions(
    chunks: &PosMap<ChunkPos, Chunk>,
  ) -> PosMap<SectionPos, u32> {
    let mut out = PosMap::default();
    for (&pos, chunk) in chunks {
      for si in 0..chunk.section_count() {
        let at = SectionPos {
          x: pos.x,
          y: HEIGHTS.min_section() + si as i32,
          z: pos.z,
        };
        out.insert(at, chunk.revision(si));
      }
    }
    out
  }

  /// The sections `bump_around` names for a write at `p`, worked out
  /// apart from it: the sections of the 27 cells around `p`, `p`
  /// included, each once (R572). Some of them may not exist.
  fn sections_around(p: BlockPos) -> Vec<SectionPos> {
    let mut out = Vec::new();
    for dx in -1..=1 {
      for dy in -1..=1 {
        for dz in -1..=1 {
          let near = p.add(dx, dy, dz).section();
          if !out.contains(&near) {
            out.push(near);
          }
        }
      }
    }
    out
  }

  /// The sections that `sections_around` names for the cells whose
  /// block or sky light differs between `before` and `after`.
  fn sections_of_changed_cells(
    before: &PosMap<ChunkPos, Chunk>,
    after: &PosMap<ChunkPos, Chunk>,
    cells: &[BlockPos],
  ) -> PosSet<SectionPos> {
    let mut out = PosSet::default();
    for &p in cells {
      let changed = [BLOCK, SKY]
        .into_iter()
        .any(|layer| level(before, layer, p) != level(after, layer, p));
      if changed {
        out.extend(sections_around(p));
      }
    }
    out
  }

  /// A random test world with every chunk given its first light and
  /// the queue not run yet, with its engine.
  fn random_world(
    c: &Content,
    rng: &mut Rng,
    kinds: &[Vec<BlockStateId>; 3],
  ) -> (LightEngine, PosMap<ChunkPos, Chunk>) {
    let positions = world_chunks();
    let mut chunks = air_chunks(&positions);
    scatter(&mut chunks, c, rng, kinds);
    let mut engine = LightEngine::new();
    finish_all(&mut engine, &mut chunks, c, &positions);
    (engine, chunks)
  }

  #[test]
  fn spec_1_7_1_the_engine_matches_a_brute_force_flood() {
    let c = Content::get();
    let kinds = palette(c);
    let cells = world_cells();
    let near = neighbour_slots(&cells);
    for seed in 0..SEEDS {
      let mut rng = Rng::new(seed);
      let (mut engine, mut chunks) = random_world(c, &mut rng, &kinds);
      engine.process(&mut chunks, c, usize::MAX);
      let what = format!("seed {seed}, first light");
      assert_brute_force(&chunks, c, &cells, &near, &what);
      // Several block changes that one call settles.
      for _ in 0..CHANGES {
        random_change(&mut engine, &mut chunks, c, &mut rng, &kinds, &cells);
      }
      engine.process(&mut chunks, c, usize::MAX);
      let what = format!("seed {seed}, changes in one call");
      assert_brute_force(&chunks, c, &cells, &near, &what);
      // Block changes that arrive while light work is still queued.
      for _ in 0..CHANGES {
        random_change(&mut engine, &mut chunks, c, &mut rng, &kinds, &cells);
        engine.process(&mut chunks, c, SLICE);
      }
      engine.process(&mut chunks, c, usize::MAX);
      let what = format!("seed {seed}, changes during light work");
      assert_brute_force(&chunks, c, &cells, &near, &what);
      assert_eq!(engine, LightEngine::new(), "seed {seed}: work is left");
    }
  }

  /// Takes the blocks of the `sections` of the chunk `pos` away, but for
  /// those that `stays` picks, and does the light work of `World::raze`.
  fn raze(
    engine: &mut LightEngine,
    chunks: &mut PosMap<ChunkPos, Chunk>,
    c: &Content,
    pos: ChunkPos,
    sections: RangeInclusive<usize>,
    stays: impl Fn(usize) -> bool,
  ) {
    let chunk = chunks.get_mut(&pos).expect("a chunk of the world");
    let mut before = Vec::new();
    for si in sections.clone() {
      let old = chunk.section(si).clone();
      let mut new = Section::empty(0);
      *new.sky_light_mut() = old.sky_light().clone();
      for i in (0..SECTION_VOLUME).filter(|i| stays(*i)) {
        new.set(i, old.get(i), c);
      }
      *chunk.section_mut(si) = new;
      before.push(old);
    }
    chunk.recompute_heightmaps(c);
    engine.light_razed(chunks, c, pos, &sections, &before);
  }

  #[test]
  fn r644_razed_sections_leave_the_light_of_a_brute_force_flood() {
    let c = Content::get();
    let kinds = palette(c);
    let cells = world_cells();
    let near = neighbour_slots(&cells);
    for seed in 0..SEEDS {
      let mut rng = Rng::new(seed);
      let (mut engine, mut chunks) = random_world(c, &mut rng, &kinds);
      engine.process(&mut chunks, c, usize::MAX);
      // One chunk in its upper half, as the top of a tower goes, with some
      // of its blocks left in the air; then three beside it, whole.
      let upper = ChunkPos::new(0, 0);
      let stays = |i: usize| i.is_multiple_of(97);
      raze(&mut engine, &mut chunks, c, upper, 1..=1, stays);
      engine.even_chunk(&mut chunks, c, upper);
      engine.process(&mut chunks, c, usize::MAX);
      let what = format!("seed {seed}, a top");
      assert_brute_force(&chunks, c, &cells, &near, &what);
      let whole = [(1, 0), (1, 1), (0, 1)].map(|(x, z)| ChunkPos::new(x, z));
      for pos in whole {
        raze(&mut engine, &mut chunks, c, pos, 0..=1, |_| false);
        engine.process(&mut chunks, c, SLICE);
      }
      for pos in whole {
        engine.even_chunk(&mut chunks, c, pos);
      }
      engine.process(&mut chunks, c, usize::MAX);
      let what = format!("seed {seed}, three chunks");
      assert_brute_force(&chunks, c, &cells, &near, &what);
      assert_eq!(engine, LightEngine::new(), "seed {seed}: work is left");
    }
  }

  #[test]
  fn r644_a_lamp_right_beside_what_is_razed_shines_into_its_place() {
    // The lamp stands on one side of the border of the two sections, and
    // the layer of rock on the other side kept all of its light out.
    let c = Content::get();
    let [rocks, _, lights] = palette(c);
    let shines = |s: &BlockStateId| facts(c, *s).1;
    let lamp = lights.iter().copied().max_by_key(shines);
    let lamp = lamp.expect("the catalog has a light source");
    let light = shines(&lamp);
    let home = ChunkPos::new(0, 0);
    for (razed, lamp_at, rock_at) in [(1, -1, 0), (0, 0, -1)] {
      let mut engine = LightEngine::new();
      let mut chunks = air_chunks(&world_chunks());
      let chunk = chunks.get_mut(&home).expect("a chunk of the world");
      for i in 0..=u8::MAX {
        chunk.set_raw(i % 16, rock_at, i / 16, rocks[0], c);
      }
      chunk.set_raw(8, lamp_at, 8, lamp, c);
      finish_all(&mut engine, &mut chunks, c, &world_chunks());
      engine.process(&mut chunks, c, usize::MAX);
      let beside = BlockPos::new(8, rock_at, 8);
      assert_eq!(level(&chunks, BLOCK, beside), Some(0), "rock is dark");
      raze(&mut engine, &mut chunks, c, home, razed..=razed, |_| false);
      engine.process(&mut chunks, c, usize::MAX);
      let now = level(&chunks, BLOCK, beside);
      assert_eq!(now, Some(light - 1), "the section {razed} is razed");
    }
  }

  #[test]
  fn inside_neighbour_agrees_with_block_positions() {
    let pos = ChunkPos::new(-1, 2);
    let chunk = Chunk::new(pos, HEIGHTS);
    let count = chunk.section_count();
    for si in 0..count {
      for i in 0..SECTION_VOLUME {
        let p = cell_pos(pos, HEIGHTS.min_y, si, i);
        for d in Direction::ALL {
          let n = p.offset(d);
          let want = if n.chunk() == pos {
            locate(&chunk, n)
          } else {
            None
          };
          let got = inside_neighbour(count, si, i, d);
          assert_eq!(got, want, "{p:?} towards {d:?}");
        }
      }
    }
  }

  #[test]
  fn light_chunk_raises_each_section_around_the_chunk_once() {
    let c = Content::get();
    // Five chunks along x and three along z. The chunks at x -2 and
    // x 2 do not touch the centre chunk, and no chunk but the centre
    // is `Full`.
    let mut positions = Vec::new();
    for x in -2..=2 {
      for z in -1..=1 {
        positions.push(ChunkPos::new(x, z));
      }
    }
    let mut chunks = air_chunks(&positions);
    let centre = ChunkPos::new(0, 0);
    let rock = palette(c)[0][0];
    let chunk = chunks.get_mut(&centre).expect("made above");
    chunk.set_raw(3, 4, 5, rock, c);
    let before = revisions(&chunks);
    let mut engine = LightEngine::new();
    finish_all(&mut engine, &mut chunks, c, &[centre]);
    let sky = level(&chunks, SKY, BlockPos::new(3, 5, 5));
    assert_eq!(sky, Some(15), "the centre chunk is lit");
    for (at, after) in revisions(&chunks) {
      let around = at.x.abs() <= 1;
      let rose = after - before[&at];
      assert_eq!(rose, u32::from(around), "section {at:?}");
    }
  }

  #[test]
  fn process_raises_the_sections_of_its_writes_once_a_call() {
    let c = Content::get();
    let kinds = palette(c);
    let cells = world_cells();
    let mut rng = Rng::new(REVISION_SEED);
    let (mut engine, mut chunks) = random_world(c, &mut rng, &kinds);
    // First light only raises levels, so the cells that a call wrote
    // are exactly the cells whose light differs after it.
    let mut raised = 0;
    for steps in [1, 7, 50, 400, 3_000, usize::MAX] {
      let before = chunks.clone();
      engine.process(&mut chunks, c, steps);
      let wrote = sections_of_changed_cells(&before, &chunks, &cells);
      let old = revisions(&before);
      for (at, after) in revisions(&chunks) {
        let rose = after - old[&at];
        let want = u32::from(wrote.contains(&at));
        assert_eq!(rose, want, "{steps} steps: section {at:?}");
        raised += rose;
      }
    }
    assert!(raised > 0, "the random world has light to spread");
    assert_eq!(engine.pending(), 0);
  }

  #[test]
  fn darkening_raises_a_section_at_most_once_a_call() {
    let c = Content::get();
    let kinds = palette(c);
    let cells = world_cells();
    let mut rng = Rng::new(REVISION_SEED);
    let (mut engine, mut chunks) = random_world(c, &mut rng, &kinds);
    engine.process(&mut chunks, c, usize::MAX);
    // An opaque roof over the whole top layer takes the open sky away
    // (Spec 1.7.1 (L292, L293)), so every sky level falls to 0.
    let rock = kinds[0][0];
    for &p in cells.iter().filter(|p| p.y == HEIGHTS.max_y()) {
      change(&mut engine, &mut chunks, c, p, rock);
    }
    let before = chunks.clone();
    engine.process(&mut chunks, c, usize::MAX);
    for &p in &cells {
      assert_eq!(level(&chunks, SKY, p), Some(0), "sky light at {p:?}");
    }
    let darkened = sections_of_changed_cells(&before, &chunks, &cells);
    let old = revisions(&before);
    let mut raised = 0;
    for (at, after) in revisions(&chunks) {
      let rose = after - old[&at];
      assert!(rose <= 1, "section {at:?} rose {rose} times in a call");
      if darkened.contains(&at) {
        assert_eq!(rose, 1, "section {at:?} changed, its revision not");
      }
      raised += rose;
    }
    assert!(raised > 0, "the random world had sky light to lose");
  }

  #[test]
  fn one_write_raises_the_sections_bump_around_names() {
    let c = Content::get();
    let kinds = palette(c);
    let rock = kinds[0][0];
    let glow = *kinds[2]
      .iter()
      .find(|&&s| facts(c, s).1 == 1)
      .expect("the catalog has a light source of level 1");
    let positions = world_chunks();
    let mut chunks = air_chunks(&positions);
    // A roof over the top layer keeps the sky out, and a source of
    // level 1 lights its own cell only, so each change below is one
    // light write.
    for p in world_cells() {
      if p.y == HEIGHTS.max_y() {
        let chunk = chunks.get_mut(&p.chunk()).expect("made above");
        let lx = p.x.rem_euclid(CHUNK_WIDTH) as u8;
        let lz = p.z.rem_euclid(CHUNK_WIDTH) as u8;
        chunk.set_raw(lx, p.y, lz, rock, c);
      }
    }
    let mut engine = LightEngine::new();
    finish_all(&mut engine, &mut chunks, c, &positions);
    engine.process(&mut chunks, c, usize::MAX);
    // An inner cell; a corner, where eight sections meet; a corner on
    // the lowest layer, with no section below; a cell on the world's
    // west side, with no chunk beyond. The two corners counted 4 and 3
    // before R572, without the sections that touch them only by an edge
    // or a corner, whose meshes read them too.
    for (p, want) in [
      (BlockPos::new(5, 5, 5), 1),
      (BlockPos::new(0, 0, 0), 8),
      (BlockPos::new(0, -16, 0), 4),
      (BlockPos::new(-16, 0, 8), 2),
    ] {
      let before = revisions(&chunks);
      change(&mut engine, &mut chunks, c, p, glow);
      engine.process(&mut chunks, c, usize::MAX);
      assert_eq!(level(&chunks, BLOCK, p), Some(1), "light at {p:?}");
      let named = sections_around(p);
      let mut raised = 0;
      for (at, after) in revisions(&chunks) {
        let rose = after - before[&at];
        let want = u32::from(named.contains(&at));
        assert_eq!(rose, want, "write at {p:?}: section {at:?}");
        raised += rose;
      }
      assert_eq!(raised, want, "sections raised by a write at {p:?}");
    }
  }

  #[test]
  fn r572_a_block_write_raises_every_section_whose_border_holds_it() {
    let positions = world_chunks();
    // The north-west corner column of chunk (0, 0), in the middle of the
    // height of a section: the chunk to the north-west meets it only by
    // an edge, and its mesh reads it.
    let p = BlockPos::new(0, 8, 0);
    let mut chunks = air_chunks(&positions);
    let before = revisions(&chunks);
    bump_around(&mut chunks, p);
    let mut raised: Vec<(i32, i32)> = Vec::new();
    for (at, after) in revisions(&chunks) {
      if after != before[&at] {
        assert_eq!((after - before[&at], at.y), (1, 0), "{at:?}");
        raised.push((at.x, at.z));
      }
    }
    raised.sort_unstable();
    assert_eq!(raised, vec![(-1, -1), (-1, 0), (0, -1), (0, 0)]);
    // Over a whole section the cells name 5832 sections, 1.42 each. The
    // sections across a face alone would be 5632, 1.38 each.
    let mut named = 0;
    for x in 0..SECTION_SIZE {
      for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
          named += 1;
          each_beside(BlockPos::new(x, y, z), |_| named += 1);
        }
      }
    }
    assert_eq!(named, 5_832);
  }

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
