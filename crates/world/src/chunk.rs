//! Chunk: a 16 by 16 column of sections (Spec 1.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::heightmap::Heightmap;
use crate::nibble_array::{MAX_LIGHT, NIBBLE_BYTES};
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
      heightmaps: [
        Heightmap::new(heights.min_y),
        Heightmap::new(heights.min_y),
        Heightmap::new(heights.min_y),
      ],
      biomes: [DEFAULT_BIOME; BIOME_CELLS * BIOME_CELLS],
    }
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

  /// The top for `kind` of column (`lx`, `lz`) at or below `from`.
  fn scan_down(
    &self,
    kind: HeightmapKind,
    lx: u8,
    from: i32,
    lz: u8,
    c: &Content,
  ) -> i32 {
    let mut y = from;
    while y >= self.heights.min_y {
      if kind.matches(c.blocks.info(self.block(lx, y, lz))) {
        return y + 1;
      }
      y -= 1;
    }
    self.heights.min_y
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
    w.str(&c.blocks.describe(state));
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
    let state = match ctx.content.blocks.parse_state(text) {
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
}
