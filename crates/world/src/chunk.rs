//! Chunk: a 16 by 16 column of sections (Spec 1.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::RangeInclusive;

use crate::heightmap::Heightmap;
use crate::nibble_array::{MAX_LIGHT, NIBBLE_BYTES};
use crate::saved_state;
use crate::{ChunkStatus, HeightmapKind, LightLayer, NibbleArray, Section};
use haiku_content::{
  Biome, BlockStateId, Content, ContentCodec, DecodeContext, StateParseError,
};
use haiku_core::{
  BinReader, BinWriter, ChunkPos, CodecError, DimensionHeights, CHUNK_WIDTH,
  SECTION_SIZE, SECTION_VOLUME,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Biome cells per chunk side: 4 cells of 4 by 4 columns
/// (architecture 4.3).
const BIOME_CELLS: usize = 4;

/// Columns per biome cell side (architecture 4.3: 4 by 4 columns).
const BIOME_CELL_SIZE: u8 = 4;

/// The biome of every cell of a new chunk until the generator sets it.
/// Our own value (R85).
const DEFAULT_BIOME: Biome = Biome::Plains;

/// The most sections a decoded chunk may declare: 256 sections, which
/// is 4,096 blocks of height. Our own decode limit (R84); the Overworld
/// has 24 (architecture 4.3).
const MAX_SECTIONS: u32 = 256;

/// The longest state or biome name text a decoder accepts. Our own
/// tunable (R84).
const MAX_NAME_BYTES: usize = 1_024;

/// The widest palette index (architecture section 7: 1 to 16 bits).
const MAX_INDEX_BITS: u32 = 16;

/// Bits in one packed word, a `u64`: the word size of the bit-packed
/// palette indices of architecture section 7.
const WORD_BITS: u32 = 64;

/// Light layer tag: one level for the whole section (architecture
/// section 7).
const LIGHT_UNIFORM: u8 = 0;

/// Light layer tag: 2,048 raw nibble bytes follow (architecture section
/// 7).
const LIGHT_NIBBLES: u8 = 1;

/// How many values the byte of a status can take, so that the status and
/// the count of the raised revisions share one number (structural, R583).
const STATUS_VALUES: u64 = 1 << 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chunk: sections bottom to top, status, dirty flag, three
/// heightmaps, and 16 biome cells (architecture 4.3).
///
/// Local coordinates `lx` and `lz` run 0..=15; `y` is absolute. The
/// surface biome applies at every depth. `ContentCodec` writes the
/// layout of architecture section 7; decoding turns unknown block
/// names into air and records them (Spec 11.9, R13), and recomputes
/// the heightmaps.
///
/// The revision of a section rises whenever the world changes a block or
/// light in or beside the section, so the renderer remeshes by comparing
/// numbers. The revisions are kept here and not in the sections, so that
/// none of them can rise without `changes` (R583).
#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
  /// The chunk's position.
  pub pos: ChunkPos,
  /// The lifecycle stage.
  pub status: ChunkStatus,
  /// Changed since it was last saved.
  pub dirty: bool,
  heights: DimensionHeights,
  sections: Vec<Section>,
  /// The revision of each section, bottom to top (R583).
  revisions: Vec<u32>,
  /// How often a revision was raised, all sections together (R583).
  raises: u32,
  heightmaps: [Heightmap; 3],
  biomes: [Biome; BIOME_CELLS * BIOME_CELLS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Chunk {
  /// An all-air `Terrain` chunk with dark sky light and Plains biomes.
  pub fn new(pos: ChunkPos, heights: DimensionHeights) -> Chunk {
    let count = heights.section_count();
    Chunk {
      pos,
      status: ChunkStatus::Terrain,
      dirty: false,
      heights,
      sections: (0..count).map(|_| Section::empty(0)).collect(),
      revisions: vec![0; count],
      raises: 0,
      heightmaps: [
        Heightmap::new(heights.min_y),
        Heightmap::new(heights.min_y),
        Heightmap::new(heights.min_y),
      ],
      biomes: [DEFAULT_BIOME; BIOME_CELLS * BIOME_CELLS],
    }
  }

  /// This chunk in a dimension that has grown upward since it was saved
  /// (docs/dragon_design.md, 4.3; R640). The missing sections come on top:
  /// air, under the open sky in a `Full` chunk, and dark in one that is not
  /// lit yet, as `new` makes them. All that was there stays as it is, its
  /// light too, and the chunk does not count as changed. The highest layer
  /// of old lay under the open sky as well, so no light has to move.
  ///
  /// A chunk that is not lower than `heights`, or begins at another layer,
  /// is given back as it is.
  pub fn grown_to(mut self, heights: DimensionHeights) -> Chunk {
    let count = heights.section_count();
    if self.heights.min_y != heights.min_y || count <= self.sections.len() {
      return self;
    }
    let sky = if self.status == ChunkStatus::Full {
      MAX_LIGHT
    } else {
      0
    };
    self.sections.resize_with(count, || Section::empty(sky));
    self.revisions.resize(count, 0);
    self.heights = heights;
    self
  }

  /// The height range this chunk covers.
  pub(crate) fn heights(&self) -> DimensionHeights {
    self.heights
  }

  /// The state at local (`lx`, `y`, `lz`).
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is above 15 or `y` is outside the height range.
  pub fn block(&self, lx: u8, y: i32, lz: u8) -> BlockStateId {
    let (s, i) = self.locate(lx, y, lz);
    self.sections[s].get(i)
  }

  /// Writes `s` at local (`lx`, `y`, `lz`) without light or neighbour
  /// work; keeps heightmaps and counts and marks the chunk dirty.
  /// Returns the old state.
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is above 15, `y` is outside the height range,
  /// or `s` is not registered.
  pub fn set_raw(
    &mut self,
    lx: u8,
    y: i32,
    lz: u8,
    s: BlockStateId,
    c: &Content,
  ) -> BlockStateId {
    let (si, i) = self.locate(lx, y, lz);
    let old = self.sections[si].set(i, s, c);
    if old == s {
      return old;
    }
    self.dirty = true;
    let info = c.blocks.info(s);
    for kind in HeightmapKind::ALL {
      let top = self.heightmaps[kind.index()].get(lx, lz);
      if kind.matches(info) {
        if y + 1 > top {
          self.heightmaps[kind.index()].set(lx, lz, y + 1);
        }
      } else if y + 1 == top {
        let new_top = self.scan_down(kind, lx, y - 1, lz, c);
        self.heightmaps[kind.index()].set(lx, lz, new_top);
      }
    }
    old
  }

  /// Section `i`, 0 at the bottom.
  ///
  /// # Panics
  ///
  /// When `i` is not below `section_count`.
  pub fn section(&self, i: usize) -> &Section {
    &self.sections[i]
  }

  /// Section `i`, writable.
  ///
  /// # Panics
  ///
  /// When `i` is not below `section_count`.
  pub fn section_mut(&mut self, i: usize) -> &mut Section {
    &mut self.sections[i]
  }

  /// Whether the sections `sections`, counted from the bottom, hold nothing
  /// but air (docs/dragon_design.md, 14.2; R644).
  ///
  /// # Panics
  ///
  /// When the last of them is not below `section_count`.
  pub fn is_bare_in(&self, sections: RangeInclusive<usize>) -> bool {
    self.sections[sections].iter().all(Section::is_empty)
  }

  /// Puts `lid` in the place of the sections from `from` up, one for one,
  /// and works the heightmaps out (docs/dragon_design.md, 14.2; R644). The
  /// chunk counts as changed. The light is the caller's: the sections come
  /// with the light that they have.
  ///
  /// # Panics
  ///
  /// When the chunk has not so many sections over `from`.
  pub fn put_lid(&mut self, from: usize, lid: Vec<Section>, c: &Content) {
    let top = from + lid.len();
    assert!(
      top <= self.sections.len(),
      "a lid of {} sections from section {from} on does not fit {}",
      lid.len(),
      self.sections.len()
    );
    for (i, section) in (from..).zip(lid) {
      self.sections[i] = section;
      self.bump_revision(i);
    }
    self.dirty = true;
    self.recompute_heightmaps(c);
  }

  /// The change counter of section `i`, which the renderer compares.
  ///
  /// # Panics
  ///
  /// When `i` is not below `section_count`.
  pub fn revision(&self, i: usize) -> u32 {
    self.revisions[i]
  }

  /// Raises the change counter of section `i` (wrapping), and `changes`
  /// with it. This is the only way to raise one (R583).
  ///
  /// # Panics
  ///
  /// When `i` is not below `section_count`.
  pub(crate) fn bump_revision(&mut self, i: usize) {
    self.revisions[i] = self.revisions[i].wrapping_add(1);
    self.raises = self.raises.wrapping_add(1);
  }

  /// A number that is another one after the revision of any section was
  /// raised and after the status changed (R583). The renderer compares
  /// this one number for each chunk of a frame, and looks at the sections
  /// only when it differs.
  ///
  /// The status is part of the number itself, so a status that is written
  /// straight into the field is seen as well.
  pub fn changes(&self) -> u64 {
    let status = u64::from(self.status.index());
    u64::from(self.raises) * STATUS_VALUES + status
  }

  /// The number of sections (24 in the Overworld, Spec 1.1.3).
  pub fn section_count(&self) -> usize {
    self.sections.len()
  }

  /// The top of column (`lx`, `lz`) in heightmap `kind`: the top
  /// tracked block's y + 1, or the lowest layer.
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is above 15.
  pub fn height(&self, kind: HeightmapKind, lx: u8, lz: u8) -> i32 {
    self.heightmaps[kind.index()].get(lx, lz)
  }

  /// Rebuilds all three heightmaps from the blocks.
  pub fn recompute_heightmaps(&mut self, c: &Content) {
    let top = self.heights.max_y();
    for lz in 0..16 {
      for lx in 0..16 {
        for kind in HeightmapKind::ALL {
          let t = self.scan_down(kind, lx, top, lz, c);
          self.heightmaps[kind.index()].set(lx, lz, t);
        }
      }
    }
  }

  /// The biome of column (`lx`, `lz`).
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is above 15.
  pub fn biome(&self, lx: u8, lz: u8) -> Biome {
    assert!(
      lx < CHUNK_WIDTH as u8 && lz < CHUNK_WIDTH as u8,
      "column {lx}, {lz} is outside 0..16"
    );
    self.biomes[biome_cell(lx / BIOME_CELL_SIZE, lz / BIOME_CELL_SIZE)]
  }

  /// Sets the biome of 4 by 4 column cell (`cell_x`, `cell_z`).
  ///
  /// # Panics
  ///
  /// When `cell_x` or `cell_z` is above 3.
  pub fn set_biome(&mut self, cell_x: u8, cell_z: u8, biome: Biome) {
    self.biomes[biome_cell(cell_x, cell_z)] = biome;
    self.dirty = true;
  }

  /// The section index and cell index of a local position.
  fn locate(&self, lx: u8, y: i32, lz: u8) -> (usize, usize) {
    assert!(
      lx < CHUNK_WIDTH as u8 && lz < CHUNK_WIDTH as u8,
      "column {lx}, {lz} is outside 0..16"
    );
    assert!(
      self.heights.contains_y(y),
      "y {y} is outside {}..={}",
      self.heights.min_y,
      self.heights.max_y()
    );
    let dy = y - self.heights.min_y;
    let section = (dy / SECTION_SIZE) as usize;
    let ly = (dy % SECTION_SIZE) as usize;
    let cell = (ly << 8) | (usize::from(lz) << 4) | usize::from(lx);
    (section, cell)
  }

  /// The top for `kind` of column (`lx`, `lz`) at or below `from`. A section
  /// of air holds none and is passed over in one step (R640).
  fn scan_down(
    &self,
    kind: HeightmapKind,
    lx: u8,
    from: i32,
    lz: u8,
    c: &Content,
  ) -> i32 {
    let min_y = self.heights.min_y;
    let mut y = from;
    while y >= min_y {
      let above = (y - min_y) % SECTION_SIZE;
      let section = ((y - min_y) / SECTION_SIZE) as usize;
      if self.sections[section].is_empty() {
        y -= above + 1;
        continue;
      }
      if kind.matches(c.blocks.info(self.block(lx, y, lz))) {
        return y + 1;
      }
      y -= 1;
    }
    min_y
  }
}

/// The index of biome cell (`x`, `z`).
///
/// # Panics
///
/// When either is above 3.
fn biome_cell(x: u8, z: u8) -> usize {
  assert!(
    usize::from(x) < BIOME_CELLS && usize::from(z) < BIOME_CELLS,
    "biome cell {x}, {z} is outside 0..4"
  );
  usize::from(z) * BIOME_CELLS + usize::from(x)
}

/// Architecture section 7: `min_y`, section count, position, status,
/// 16 biome names, then per section a palette of state names, the
/// index width, the packed index words, and the block and sky layers.
impl ContentCodec for Chunk {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    w.i32(self.heights.min_y);
    w.u32(self.sections.len() as u32);
    w.i32(self.pos.x);
    w.i32(self.pos.z);
    w.u8(self.status.index());
    for b in &self.biomes {
      w.str(b.name());
    }
    for s in &self.sections {
      encode_section(s, w, content);
    }
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Chunk, CodecError> {
    let min_y = r.i32()?;
    if min_y % SECTION_SIZE != 0 {
      return Err(CodecError::InvalidValue {
        what: "chunk min_y",
        value: u64::from(min_y as u32),
      });
    }
    let count = r.u32()?;
    if count == 0 || count > MAX_SECTIONS {
      return Err(CodecError::InvalidValue {
        what: "chunk section count",
        value: u64::from(count),
      });
    }
    let height = count as i32 * SECTION_SIZE;
    // R619: a heightmap keeps its layers as `i16`. Layers that do not fit
    // are refused, since a file may hold anything, and the thread that reads
    // the maps of the dream must not end by it.
    let over = i64::from(min_y) + i64::from(height);
    if i16::try_from(min_y).is_err() || i16::try_from(over).is_err() {
      return Err(CodecError::InvalidValue {
        what: "chunk height range",
        value: u64::from(min_y as u32),
      });
    }
    let heights = DimensionHeights {
      min_y,
      height,
      logical_height: height,
    };
    let pos = ChunkPos::new(r.i32()?, r.i32()?);
    let status_byte = r.u8()?;
    let status = ChunkStatus::from_index(status_byte).ok_or(
      CodecError::InvalidValue {
        what: "chunk status",
        value: u64::from(status_byte),
      },
    )?;
    let mut chunk = Chunk::new(pos, heights);
    chunk.status = status;
    for (i, slot) in chunk.biomes.iter_mut().enumerate() {
      let name = r.str(MAX_NAME_BYTES)?;
      *slot = Biome::ALL.into_iter().find(|b| b.name() == name).ok_or(
        CodecError::InvalidValue {
          what: "biome",
          value: i as u64,
        },
      )?;
    }
    for slot in chunk.sections.iter_mut() {
      *slot = decode_section(r, ctx)?;
    }
    chunk.recompute_heightmaps(ctx.content);
    chunk.dirty = false;
    Ok(chunk)
  }
}

/// Writes one section: palette, packed indices, two light layers.
fn encode_section(s: &Section, w: &mut BinWriter, c: &Content) {
  let mut palette: Vec<BlockStateId> = Vec::new();
  let mut indices = vec![0_u32; SECTION_VOLUME];
  match s.states() {
    None => palette.push(BlockStateId::AIR),
    Some(states) => {
      for (i, &state) in states.iter().enumerate() {
        let at = match palette.iter().position(|&p| p == state) {
          Some(at) => at,
          None => {
            palette.push(state);
            palette.len() - 1
          }
        };
        indices[i] = at as u32;
      }
    }
  }
  w.u32(palette.len() as u32);
  for &state in &palette {
    w.str(&saved_state::text_of(&c.blocks, state));
  }
  let bits = index_bits(palette.len());
  w.u8(bits as u8);
  let words = pack(&indices, bits);
  w.u32(words.len() as u32);
  for word in words {
    w.u64(word);
  }
  encode_light(s.block_light(), w);
  encode_light(s.sky_light(), w);
}

/// Reads one section written by `encode_section`.
fn decode_section(
  r: &mut BinReader<'_>,
  ctx: &mut DecodeContext,
) -> Result<Section, CodecError> {
  let len = r.u32()? as usize;
  if len == 0 || len > SECTION_VOLUME {
    return Err(CodecError::InvalidValue {
      what: "palette length",
      value: len as u64,
    });
  }
  let mut palette = Vec::with_capacity(len);
  for i in 0..len {
    let text = r.str(MAX_NAME_BYTES)?;
    let state = match saved_state::state_of(&ctx.content.blocks, text) {
      Ok(s) => s,
      Err(StateParseError::UnknownBlock { name }) => {
        if !ctx.unknown_blocks.contains(&name) {
          ctx.unknown_blocks.push(name);
        }
        BlockStateId::AIR
      }
      Err(_) => {
        return Err(CodecError::InvalidValue {
          what: "block state",
          value: i as u64,
        })
      }
    };
    palette.push(state);
  }
  let bits = u32::from(r.u8()?);
  if bits != index_bits(len) {
    return Err(CodecError::InvalidValue {
      what: "palette index bits",
      value: u64::from(bits),
    });
  }
  let word_count = r.u32()? as usize;
  if word_count != words_for(bits) {
    return Err(CodecError::InvalidValue {
      what: "palette word count",
      value: word_count as u64,
    });
  }
  let mut words = Vec::with_capacity(word_count);
  for _ in 0..word_count {
    words.push(r.u64()?);
  }
  let mut states = Box::new([BlockStateId::AIR; SECTION_VOLUME]);
  for (i, slot) in states.iter_mut().enumerate() {
    let at = unpack(&words, bits, i) as usize;
    *slot = *palette.get(at).ok_or(CodecError::InvalidValue {
      what: "palette index",
      value: at as u64,
    })?;
  }
  let block_light = decode_light(r)?;
  let sky_light = decode_light(r)?;
  Ok(Section::from_parts(
    states,
    block_light,
    sky_light,
    ctx.content,
  ))
}

/// Writes a light layer: tag 0 and one level, or tag 1 and 2,048
/// nibble bytes.
fn encode_light(l: &LightLayer, w: &mut BinWriter) {
  match l {
    LightLayer::Uniform(v) => {
      w.u8(LIGHT_UNIFORM);
      w.u8(*v);
    }
    LightLayer::Nibbles(n) => {
      w.u8(LIGHT_NIBBLES);
      w.raw(&n.0);
    }
  }
}

/// Reads a light layer written by `encode_light`.
fn decode_light(r: &mut BinReader<'_>) -> Result<LightLayer, CodecError> {
  match r.u8()? {
    LIGHT_UNIFORM => {
      let v = r.u8()?;
      if v > MAX_LIGHT {
        return Err(CodecError::InvalidValue {
          what: "light level",
          value: u64::from(v),
        });
      }
      Ok(LightLayer::Uniform(v))
    }
    LIGHT_NIBBLES => {
      let raw = r.raw(NIBBLE_BYTES)?;
      let mut bytes = [0_u8; NIBBLE_BYTES];
      bytes.copy_from_slice(raw);
      Ok(LightLayer::Nibbles(Box::new(NibbleArray(bytes))))
    }
    tag => Err(CodecError::InvalidValue {
      what: "light layer tag",
      value: u64::from(tag),
    }),
  }
}

/// Index width for a palette of `len` states: 1 to 16 bits.
fn index_bits(len: usize) -> u32 {
  let needed = usize::BITS - (len.max(2) - 1).leading_zeros();
  assert!(needed <= MAX_INDEX_BITS, "palette of {len} is too large");
  needed.max(1)
}

/// Words needed for 4,096 indices of `bits` bits, none split.
fn words_for(bits: u32) -> usize {
  let per_word = (WORD_BITS / bits) as usize;
  SECTION_VOLUME.div_ceil(per_word)
}

/// Packs indices `bits` wide, low bits first, none split over words.
fn pack(indices: &[u32], bits: u32) -> Vec<u64> {
  let per_word = (WORD_BITS / bits) as usize;
  let mut words = vec![0_u64; words_for(bits)];
  for (i, &v) in indices.iter().enumerate() {
    let shift = (i % per_word) as u32 * bits;
    words[i / per_word] |= u64::from(v) << shift;
  }
  words
}

/// Index `i` from words written by `pack`.
fn unpack(words: &[u64], bits: u32, i: usize) -> u64 {
  let per_word = (WORD_BITS / bits) as usize;
  let shift = (i % per_word) as u32 * bits;
  (words[i / per_word] >> shift) & ((1_u64 << bits) - 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, BlockRegistry, RockKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn state(r: &BlockRegistry, k: BlockKind) -> BlockStateId {
    r.default_state(k)
  }

  #[test]
  fn spec_1_1_3_overworld_chunk_has_24_sections() {
    let c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    assert_eq!(c.section_count(), 24);
    assert_eq!(c.status, ChunkStatus::Terrain);
    assert_eq!(c.block(15, 319, 15), BlockStateId::AIR);
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn block_panics_above_the_top() {
    let c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    c.block(0, 320, 0);
  }

  #[test]
  fn set_raw_keeps_heightmaps() {
    let ct = content();
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::Stone));
    let water = state(&ct.blocks, BlockKind::Water);
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    assert_eq!(c.height(HeightmapKind::WorldSurface, 1, 1), -64);
    c.set_raw(1, 60, 1, stone, ct);
    c.set_raw(1, 61, 1, water, ct);
    assert!(c.dirty);
    assert_eq!(c.height(HeightmapKind::WorldSurface, 1, 1), 62);
    assert_eq!(c.height(HeightmapKind::MotionBlocking, 1, 1), 62);
    assert_eq!(c.height(HeightmapKind::OceanFloor, 1, 1), 61);
    c.set_raw(1, 61, 1, BlockStateId::AIR, ct);
    assert_eq!(c.height(HeightmapKind::WorldSurface, 1, 1), 61);
    c.set_raw(1, 60, 1, BlockStateId::AIR, ct);
    assert_eq!(c.height(HeightmapKind::OceanFloor, 1, 1), -64);
    let mut d = c.clone();
    d.recompute_heightmaps(ct);
    assert_eq!(d, c);
  }

  #[test]
  fn r583_a_raised_revision_raises_the_changes_of_the_chunk() {
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    let mut met = vec![c.changes()];
    for i in [0, 5, 5, 23] {
      let before = c.revision(i);
      c.bump_revision(i);
      assert_eq!(c.revision(i), before + 1);
      assert!(!met.contains(&c.changes()), "section {i} went unseen");
      met.push(c.changes());
    }
    assert_eq!(c.revision(1), 0, "the other sections keep theirs");
  }

  #[test]
  fn r583_a_status_change_changes_the_number_of_the_chunk() {
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    c.bump_revision(3);
    let mut met = Vec::new();
    for status in [
      ChunkStatus::Terrain,
      ChunkStatus::Decorated,
      ChunkStatus::Full,
    ] {
      c.status = status;
      assert!(!met.contains(&c.changes()), "{status:?} went unseen");
      met.push(c.changes());
    }
    // A raise is never the number of another status.
    c.status = ChunkStatus::Terrain;
    c.bump_revision(3);
    assert!(!met.contains(&c.changes()));
  }

  #[test]
  fn biomes_cover_4_by_4_columns() {
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    c.set_biome(1, 2, Biome::Desert);
    assert_eq!(c.biome(4, 8), Biome::Desert);
    assert_eq!(c.biome(7, 11), Biome::Desert);
    assert_eq!(c.biome(8, 8), Biome::Plains);
  }

  #[test]
  fn index_bits_cover_the_palette() {
    assert_eq!(index_bits(1), 1);
    assert_eq!(index_bits(2), 1);
    assert_eq!(index_bits(3), 2);
    assert_eq!(index_bits(16), 4);
    assert_eq!(index_bits(17), 5);
    assert_eq!(index_bits(4_096), 12);
  }

  #[test]
  fn pack_round_trips() {
    for bits in [1, 3, 5, 12, 16] {
      let max = (1_u32 << bits) - 1;
      let v: Vec<u32> =
        (0..SECTION_VOLUME as u32).map(|i| (i * 7) & max).collect();
      let words = pack(&v, bits);
      for (i, &x) in v.iter().enumerate() {
        assert_eq!(unpack(&words, bits, i), u64::from(x));
      }
    }
  }

  #[test]
  fn codec_round_trip() {
    let ct = content();
    let mut c =
      Chunk::new(ChunkPos::new(-3, 7), DimensionHeights::OVERWORLD);
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::Stone));
    let water = state(&ct.blocks, BlockKind::Water);
    for x in 0..16 {
      for z in 0..16 {
        c.set_raw(x, -64, z, stone, ct);
        c.set_raw(x, 62, z, water, ct);
      }
    }
    c.set_biome(3, 3, Biome::Swamp);
    c.status = ChunkStatus::Full;
    c.section_mut(5).sky_light_mut().set(9, 7);
    c.section_mut(5).block_light_mut().set(10, 3);
    c.dirty = false;
    let mut w = BinWriter::new();
    c.encode(&mut w, ct);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(ct);
    let d = Chunk::decode(&mut r, &mut ctx).expect("decodes");
    assert_eq!(r.finish(), Ok(()));
    assert_eq!(d, c);
    assert!(ctx.unknown_blocks.is_empty());
  }

  #[test]
  fn r619_layers_that_no_heightmap_holds_are_refused() {
    let ct = content();
    let c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    let mut w = BinWriter::new();
    c.encode(&mut w, ct);
    let whole = w.into_bytes();
    // The first four bytes are the lowest layer. The 384 layers over 32,512
    // would end above the last `i16`.
    for min_y in [i32::MIN, -65_536, 32_512, 65_536, i32::MAX - 15] {
      let mut bytes = whole.clone();
      bytes[..4].copy_from_slice(&min_y.to_be_bytes());
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(ct);
      let read = Chunk::decode(&mut r, &mut ctx);
      assert!(
        matches!(
          read,
          Err(CodecError::InvalidValue {
            what: "chunk height range",
            ..
          })
        ),
        "{min_y}: {read:?}"
      );
    }
  }

  #[test]
  fn codec_rejects_a_bad_status() {
    let ct = content();
    let c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    let mut w = BinWriter::new();
    c.encode(&mut w, ct);
    let mut bytes = w.into_bytes();
    bytes[16] = 9;
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(ct);
    assert!(matches!(
      Chunk::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: "chunk status",
        ..
      })
    ));
  }

  /// The top for `kind` of column (`lx`, `lz`) at or below `from`, looked
  /// for cell by cell.
  fn top_by_cells(
    chunk: &Chunk,
    kind: HeightmapKind,
    (lx, lz): (u8, u8),
    from: i32,
  ) -> i32 {
    let min_y = chunk.heights.min_y;
    let blocks = &content().blocks;
    (min_y..=from)
      .rev()
      .find(|&y| kind.matches(blocks.info(chunk.block(lx, y, lz))))
      .map_or(min_y, |y| y + 1)
  }

  #[test]
  fn r640_the_tops_are_those_that_a_walk_through_all_cells_finds() {
    let ct = content();
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::Stone));
    let water = state(&ct.blocks, BlockKind::Water);
    let mut rng = haiku_core::Rng::new(640);
    let limits = [DimensionHeights::END, DimensionHeights::OVERWORLD];
    for (round, heights) in limits.into_iter().cycle().take(6).enumerate() {
      let mut c = Chunk::new(ChunkPos::new(0, 0), heights);
      let (low, high) = (heights.min_y, heights.max_y());
      // Few enough that most sections stay empty, and the ends of the range
      // and of a section among them.
      let mut cells =
        vec![(0, low), (1, high), (2, low + 15), (3, low + 16)];
      for _ in 0..round * 40 {
        cells.push((rng.below(256), rng.range_i32(low, high)));
      }
      for &(column, y) in &cells {
        let (lx, lz) = ((column % 16) as u8, (column / 16) as u8);
        let what = if rng.chance(0.5) { stone } else { water };
        c.set_raw(lx, y, lz, what, ct);
      }
      // Half of them go again, so that sections with a past are empty too.
      for &(column, y) in cells.iter().step_by(2) {
        let (lx, lz) = ((column % 16) as u8, (column / 16) as u8);
        c.set_raw(lx, y, lz, BlockStateId::AIR, ct);
      }
      for lz in 0..16 {
        for lx in 0..16 {
          for kind in HeightmapKind::ALL {
            for from in [high, low + 40, low + 16, low + 15, low, low - 1] {
              let want = top_by_cells(&c, kind, (lx, lz), from);
              let got = c.scan_down(kind, lx, from, lz, ct);
              assert_eq!(got, want, "{kind:?} {lx} {lz} from {from}");
            }
            let top = top_by_cells(&c, kind, (lx, lz), high);
            assert_eq!(c.height(kind, lx, lz), top, "{kind:?} {lx} {lz}");
          }
        }
      }
    }
  }

  /// `chunk` written to a file and read from it.
  fn read_back(chunk: &Chunk) -> Chunk {
    let mut w = BinWriter::new();
    chunk.encode(&mut w, content());
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    let back = Chunk::decode(&mut r, &mut ctx).expect("decodes");
    assert_eq!(r.finish(), Ok(()));
    back
  }

  #[test]
  fn r681_a_chunk_of_an_older_file_has_its_shulker_boxes_facing_up() {
    let ct = content();
    let up = state(&ct.blocks, BlockKind::ShulkerBox);
    let key = haiku_content::PropertyKey::Facing;
    let west = ct.blocks.with_value(up, key, 4);
    let mut c = Chunk::new(ChunkPos::new(2, 2), DimensionHeights::OVERWORLD);
    c.set_raw(1, 70, 1, west, ct);
    c.dirty = false;
    assert_eq!(read_back(&c), c, "a box of today keeps its way");
    // The same chunk as it was written before R681: the text has the word
    // `facing`, and the four bytes before a text are its length.
    let mut w = BinWriter::new();
    c.encode(&mut w, ct);
    let bytes = w.into_bytes();
    let [new, old] = ["lid", "facing"].map(|word| {
      let mut text = BinWriter::new();
      text.str(&format!("shulker_box[{word}=west,open=false]"));
      text.into_bytes()
    });
    let at = bytes
      .windows(new.len())
      .position(|part| part == new)
      .expect("the text of the box is in the file");
    let rest = &bytes[at + new.len()..];
    let older = [&bytes[..at], &old[..], rest].concat();
    let mut r = BinReader::new(&older);
    let mut ctx = DecodeContext::new(ct);
    let read = Chunk::decode(&mut r, &mut ctx).expect("an older file");
    assert_eq!(read.block(1, 70, 1), up);
    assert!(ctx.unknown_blocks.is_empty());
  }

  #[test]
  fn r640_a_chunk_of_16_sections_grows_to_the_20_of_the_end() {
    let ct = content();
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::EndStone));
    for (status, sky) in [
      (ChunkStatus::Terrain, 0),
      (ChunkStatus::Decorated, 0),
      (ChunkStatus::Full, 15),
    ] {
      let pos = ChunkPos::new(-116, 220);
      let mut old = Chunk::new(pos, DimensionHeights::AETHER);
      old.set_raw(3, 72, 4, stone, ct);
      old.set_raw(5, 255, 6, stone, ct);
      old.set_biome(2, 1, Biome::Desert);
      for i in 0..16 {
        old.section_mut(i).sky_light_mut().set(i * 9, 7);
        old.section_mut(i).block_light_mut().set(i * 11, 3);
      }
      old.status = status;
      old.dirty = false;
      let read = read_back(&old);
      assert_eq!(read.section_count(), 16);
      let grown = read.clone().grown_to(DimensionHeights::END);
      assert_eq!(grown.heights(), DimensionHeights::END);
      assert_eq!(grown.section_count(), 20);
      assert!(!grown.dirty, "{status:?} counts as changed");
      assert_eq!((grown.status, grown.pos), (status, pos));
      assert_eq!(grown.biome(8, 4), Biome::Desert);
      for i in 0..16 {
        assert_eq!(grown.section(i), old.section(i), "{status:?} {i}");
        assert_eq!(grown.revision(i), read.revision(i));
      }
      for i in 16..20 {
        assert_eq!(grown.section(i), &Section::empty(sky), "{status:?} {i}");
        assert_eq!(grown.revision(i), 0);
      }
      assert_eq!(grown.changes(), read.changes(), "nothing is meshed anew");
      assert_eq!(grown.block(5, 255, 6), stone);
      assert_eq!(grown.block(5, 319, 6), BlockStateId::AIR);
      let top = grown.height(HeightmapKind::WorldSurface, 5, 6);
      assert_eq!(top, 256);
      // Written and read again it is the same, and grows no more.
      let again = read_back(&grown);
      assert_eq!(again, grown);
      assert_eq!(again.clone().grown_to(DimensionHeights::END), again);
    }
  }

  #[test]
  fn r640_a_chunk_that_fits_or_begins_elsewhere_does_not_grow() {
    let pos = ChunkPos::new(0, 0);
    for (own, dimension) in [
      (DimensionHeights::END, DimensionHeights::END),
      (DimensionHeights::END, DimensionHeights::AETHER),
      (DimensionHeights::OVERWORLD, DimensionHeights::END),
      (DimensionHeights::AETHER, DimensionHeights::OVERWORLD),
    ] {
      let chunk = Chunk::new(pos, own);
      assert_eq!(chunk.clone().grown_to(dimension), chunk);
    }
  }

  #[test]
  fn r644_a_chunk_is_bare_in_the_sections_that_hold_air_alone() {
    let ct = content();
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::EndStone));
    let mut c = Chunk::new(ChunkPos::new(3, -4), DimensionHeights::END);
    assert!(c.is_bare_in(0..=19));
    // The last layer under the stage and its first one.
    c.set_raw(5, 143, 6, stone, ct);
    assert!(c.is_bare_in(9..=19) && !c.is_bare_in(8..=19));
    c.set_raw(5, 144, 6, stone, ct);
    assert!(!c.is_bare_in(9..=19) && c.is_bare_in(10..=19));
    c.set_raw(5, 144, 6, BlockStateId::AIR, ct);
    assert!(c.is_bare_in(9..=19), "a section that has a past is bare too");
    c.set_raw(5, 319, 6, stone, ct);
    assert!(!c.is_bare_in(9..=19));
    assert!(!c.is_bare_in(19..=19));
  }

  #[test]
  fn r644_a_lid_takes_the_place_of_the_sections_from_one_up() {
    let ct = content();
    let stone = state(&ct.blocks, BlockKind::Rock(RockKind::EndStone));
    let water = state(&ct.blocks, BlockKind::Water);
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::END);
    c.set_raw(1, 72, 2, stone, ct);
    c.set_raw(1, 250, 2, stone, ct);
    c.dirty = false;
    let changes = c.changes();
    let mut lid: Vec<Section> = (9..20).map(|_| Section::empty(0)).collect();
    // Layer 199 is the eighth of section 12, the fourth of the lid.
    let cell = |y: i32| haiku_core::BlockPos::new(4, y, 7).local_index();
    lid[3].set(cell(199), stone, ct);
    lid[10].set(cell(319), water, ct);
    c.put_lid(9, lid, ct);
    assert!(c.dirty, "it is to be saved");
    assert_ne!(c.changes(), changes, "and to be meshed");
    assert_eq!(c.block(1, 72, 2), stone, "what lies below stays");
    assert_eq!(c.block(1, 250, 2), BlockStateId::AIR, "and this is gone");
    assert_eq!((c.block(4, 199, 7), c.block(4, 319, 7)), (stone, water));
    assert_eq!(c.height(HeightmapKind::WorldSurface, 1, 2), 73);
    assert_eq!(c.height(HeightmapKind::WorldSurface, 4, 7), 320);
    assert_eq!(c.height(HeightmapKind::OceanFloor, 4, 7), 200);
    let empty = vec![Section::empty(15); 5];
    c.put_lid(15, empty, ct);
    assert_eq!(c.height(HeightmapKind::WorldSurface, 4, 7), 200);
    assert!(c.is_bare_in(15..=19));
  }

  #[test]
  #[should_panic(expected = "does not fit")]
  fn r644_a_lid_that_is_too_high_is_refused() {
    let mut c = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::END);
    c.put_lid(10, vec![Section::empty(0); 11], content());
  }
}
