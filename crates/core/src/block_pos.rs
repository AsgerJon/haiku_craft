//! BlockPos: an integer block coordinate (Spec 1.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BinReader, BinWriter, ChunkPos, Codec, CodecError, Direction, SectionPos,
  Vec3, CHUNK_WIDTH, SECTION_SIZE,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half a block edge: the centre of the cube [x, x+1) (Spec 1.1.1).
const HALF_BLOCK: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The whole-number position of one block.
///
/// Spec 1.1.1: the block at (x, y, z) fills the cube from x to x+1, y
/// to y+1, and z to z+1. Axes follow architecture section 4.4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockPos {
  /// East-west coordinate (+X is east).
  pub x: i32,
  /// Vertical coordinate (+Y is up).
  pub y: i32,
  /// North-south coordinate (+Z is south).
  pub z: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockPos {
  /// Build a position from its three coordinates.
  pub const fn new(x: i32, y: i32, z: i32) -> BlockPos {
    BlockPos { x, y, z }
  }

  /// The neighbouring position one step towards `d`.
  ///
  /// # Panics
  ///
  /// When a coordinate would leave the `i32` range.
  pub fn offset(self, d: Direction) -> BlockPos {
    let (dx, dy, dz) = d.offset();
    self.add(dx, dy, dz)
  }

  /// This position moved by the given amounts.
  ///
  /// # Panics
  ///
  /// When a coordinate would leave the `i32` range.
  pub fn add(self, dx: i32, dy: i32, dz: i32) -> BlockPos {
    BlockPos::new(shift(self.x, dx), shift(self.y, dy), shift(self.z, dz))
  }

  /// The chunk column holding this block, floor(x / 16), floor(z / 16).
  pub fn chunk(self) -> ChunkPos {
    ChunkPos::new(
      self.x.div_euclid(CHUNK_WIDTH),
      self.z.div_euclid(CHUNK_WIDTH),
    )
  }

  /// The section holding this block; each coordinate is floor(c / 16).
  pub fn section(self) -> SectionPos {
    SectionPos {
      x: self.x.div_euclid(SECTION_SIZE),
      y: self.y.div_euclid(SECTION_SIZE),
      z: self.z.div_euclid(SECTION_SIZE),
    }
  }

  /// The index inside its section, `(y&15)<<8 | (z&15)<<4 | x&15`.
  ///
  /// Architecture section 4.3: the result is in 0..4096.
  pub fn local_index(self) -> usize {
    let lx = self.x.rem_euclid(SECTION_SIZE);
    let ly = self.y.rem_euclid(SECTION_SIZE);
    let lz = self.z.rem_euclid(SECTION_SIZE);
    ((ly * SECTION_SIZE + lz) * SECTION_SIZE + lx) as usize
  }

  /// The centre point of this block.
  pub fn center(self) -> Vec3 {
    Vec3::new(
      f64::from(self.x) + HALF_BLOCK,
      f64::from(self.y) + HALF_BLOCK,
      f64::from(self.z) + HALF_BLOCK,
    )
  }

  /// The block whose cube contains the point `v` (floor of each part).
  ///
  /// # Panics
  ///
  /// When a component is not finite or floors outside the `i32` range.
  pub fn containing(v: Vec3) -> BlockPos {
    BlockPos::new(floor_to_i32(v.x), floor_to_i32(v.y), floor_to_i32(v.z))
  }

  /// The squared Euclidean distance to `o`, in blocks squared.
  ///
  /// # Panics
  ///
  /// When the result exceeds `i64`, which needs the two positions more
  /// than about 1.7 billion blocks apart.
  pub fn distance_sq(self, o: BlockPos) -> i64 {
    let dx = i64::from(self.x) - i64::from(o.x);
    let dy = i64::from(self.y) - i64::from(o.y);
    let dz = i64::from(self.z) - i64::from(o.z);
    [dx, dy, dz]
      .into_iter()
      .try_fold(0_i64, |sum, d| sum.checked_add(d.checked_mul(d)?))
      .expect("BlockPos::distance_sq overflows i64")
  }
}

impl Codec for BlockPos {
  fn encode(&self, w: &mut BinWriter) {
    w.i32(self.x);
    w.i32(self.y);
    w.i32(self.z);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<BlockPos, CodecError> {
    let x = r.i32()?;
    let y = r.i32()?;
    let z = r.i32()?;
    Ok(BlockPos::new(x, y, z))
  }
}

/// One coordinate moved by `d`, panicking when it leaves `i32`.
fn shift(v: i32, d: i32) -> i32 {
  v.checked_add(d)
    .unwrap_or_else(|| panic!("block coordinate {v} + {d} leaves i32"))
}

/// The floor of `c` as a block coordinate.
fn floor_to_i32(c: f64) -> i32 {
  let f = c.floor();
  assert!(
    (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&f),
    "coordinate {c} is outside the block grid"
  );
  f as i32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_1_1_block_fills_x_to_x_plus_1() {
    let p = BlockPos::new(3, -7, -1);
    assert_eq!(BlockPos::containing(Vec3::new(3.0, -7.0, -1.0)), p);
    assert_eq!(BlockPos::containing(Vec3::new(3.999, -6.001, -0.001)), p);
    assert_eq!(
      BlockPos::containing(Vec3::new(4.0, -7.0, -1.0)),
      BlockPos::new(4, -7, -1)
    );
    assert_eq!(BlockPos::containing(p.center()), p);
    assert_eq!(p.center(), Vec3::new(3.5, -6.5, -0.5));
  }

  #[test]
  #[should_panic(expected = "outside the block grid")]
  fn containing_panics_on_nan() {
    BlockPos::containing(Vec3::new(f64::NAN, 0.0, 0.0));
  }

  #[test]
  fn spec_1_1_3_chunk_is_floor_of_block_over_16() {
    assert_eq!(BlockPos::new(0, 0, 15).chunk(), ChunkPos::new(0, 0));
    assert_eq!(BlockPos::new(16, 0, -1).chunk(), ChunkPos::new(1, -1));
    assert_eq!(BlockPos::new(-16, 0, -17).chunk(), ChunkPos::new(-1, -2));
  }

  #[test]
  fn spec_1_1_3_overworld_sections_run_from_minus_4_to_19() {
    assert_eq!(BlockPos::new(0, -64, 0).section().y, -4);
    assert_eq!(BlockPos::new(0, -1, 0).section().y, -1);
    assert_eq!(BlockPos::new(0, 0, 0).section().y, 0);
    assert_eq!(BlockPos::new(0, 319, 0).section().y, 19);
    let s = BlockPos::new(-1, 17, 33).section();
    assert_eq!(s, SectionPos { x: -1, y: 1, z: 2 });
  }

  #[test]
  fn local_index_matches_the_bit_layout() {
    assert_eq!(
      BlockPos::new(1, 2, 3).local_index(),
      (2 << 8) | (3 << 4) | 1
    );
    assert_eq!(BlockPos::new(-1, -1, -1).local_index(), 4_095);
    assert_eq!(BlockPos::new(16, 32, -16).local_index(), 0);
  }

  #[test]
  fn spec_1_1_3_local_index_covers_4096_cells_once() {
    let mut seen = vec![false; crate::SECTION_VOLUME];
    for y in 0..SECTION_SIZE {
      for z in 0..SECTION_SIZE {
        for x in 0..SECTION_SIZE {
          let i = BlockPos::new(x - 32, y + 48, z + 16).local_index();
          assert!(!seen[i], "index {i} repeats");
          seen[i] = true;
        }
      }
    }
    assert!(seen.into_iter().all(|s| s));
  }

  #[test]
  fn offset_and_add() {
    let p = BlockPos::new(5, 64, -3);
    assert_eq!(p.offset(Direction::North), BlockPos::new(5, 64, -4));
    assert_eq!(p.offset(Direction::East), BlockPos::new(6, 64, -3));
    assert_eq!(p.offset(Direction::Down), BlockPos::new(5, 63, -3));
    assert_eq!(p.add(-5, 1, 3), BlockPos::new(0, 65, 0));
    for d in Direction::ALL {
      assert_eq!(p.offset(d).offset(d.opposite()), p);
    }
  }

  #[test]
  #[should_panic(expected = "leaves i32")]
  fn add_panics_on_overflow() {
    BlockPos::new(i32::MAX, 0, 0).add(1, 0, 0);
  }

  #[test]
  fn distance_sq_sums_squares() {
    let a = BlockPos::new(1, 2, 3);
    let b = BlockPos::new(4, -2, 3);
    assert_eq!(a.distance_sq(b), 25);
    assert_eq!(b.distance_sq(a), 25);
    let far = BlockPos::new(-30_000_000, 0, 30_000_000);
    let other = BlockPos::new(30_000_000, 0, -30_000_000);
    assert_eq!(far.distance_sq(other), 7_200_000_000_000_000);
  }

  #[test]
  fn codec_round_trip() {
    let p = BlockPos::new(-29_999_999, -64, 123_456);
    let mut w = BinWriter::new();
    p.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), 12);
    let mut r = BinReader::new(&bytes);
    assert_eq!(BlockPos::decode(&mut r), Ok(p));
    assert_eq!(r.finish(), Ok(()));
  }
}
