//! StagePiece: the yard, the chunks far east of the docks in which the
//! pieces of the stage of the dragon lie that fall before the eyes of the
//! player, and the pieces themselves (docs/dragon_design.md, 8.3 and 14.3;
//! R640, R643).
//!
//! What falls is drawn with a drift, as the great End ships are. When she
//! explodes the island is razed, and eight copies of its outer parts stand
//! in its place and fly off. They lie here from the start, block for block,
//! with the ways, the hills and the ruins of the towers on them. The middle
//! one is what she blows to dust, so it has no copy.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::{ChunkPos, ChunkRect, TowerLook, Vec3, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::stage_book::StageBook;
use crate::stage_plan::StagePlan;
use crate::tower_site::{tower_near, PLACES};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The x of the first chunk of the yard (APPROX, R640): block 6,291,456. No
/// pier stands further east than block 2,097,152, and the docks of a ship
/// lie 4,194,304 blocks east of her pier, so all of them are west of it.
pub const YARD_FROM_CHUNK: i32 = 393_216;

/// The places for the tops of the towers, which come before the outer
/// pieces.
const TOPS: usize = 4;

/// The chunks from one place of the yard to the next, so that no light of
/// one reaches another (APPROX, R643).
const APART: i32 = 32;

/// The columns round which the nine parts of the island lie, east and south
/// of its middle: the middle one, then the eight outer ones from the east on
/// over the south, 92 blocks out (APPROX, R643). The program works them out.
const SEEDS: [(i32, i32); 9] = [
  (0, 0),
  (92, 0),
  (54, 74),
  (-28, 87),
  (-65, 65),
  (-91, -14),
  (-42, -82),
  (0, -92),
  (74, -54),
];

/// How much nearer the middle part counts, in square blocks: it reaches some
/// 46 blocks from the exit (APPROX, R643).
const MIDDLE_FIRST: f64 = 900.0;

/// The chunks of each outer part, counted from the middle of the stage: the
/// lowest x and z, then the highest. They follow from `shard`.
const PARTS: [[i32; 4]; StagePiece::COUNT - TOPS] = [
  [2, -3, 8, 3],
  [0, 1, 7, 7],
  [-4, 2, 1, 8],
  [-8, 1, -2, 6],
  [-9, -5, -3, 2],
  [-7, -9, -1, -3],
  [-3, -9, 3, -3],
  [1, -8, 7, -1],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the twelve places of the yard: 0 to 3 room for the tops of the
/// four towers, empty until the session lifts them into it, and 4 to 11 the
/// outer pieces of the island.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagePiece {
  /// Which of them it is.
  number: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the chunk `pos` of the End is one of the yard, which is made anew
/// each time and never saved. In every other dimension the same chunk is
/// ordinary land, so whoever asks has to be in the End.
pub fn is_yard(pos: ChunkPos) -> bool {
  pos.x >= YARD_FROM_CHUNK
}

/// To which of the nine parts of the island its column (`x`, `z`) belongs,
/// counted from the middle: 0 is the middle one. Two sines make the borders
/// ragged (`shard` of the program).
fn shard(x: i32, z: i32) -> usize {
  let (x, z) = (f64::from(x), f64::from(z));
  let a = x + 5.0 * (z / 7.0).sin();
  let b = z + 5.0 * (x / 9.0).sin();
  let mut nearest = (0, f64::INFINITY);
  for (part, (east, south)) in SEEDS.into_iter().enumerate() {
    let (dx, dz) = (a - f64::from(east), b - f64::from(south));
    let first = if part == 0 { MIDDLE_FIRST } else { 0.0 };
    let away = dx * dx + dz * dz - first;
    if away < nearest.1 {
      nearest = (part, away);
    }
  }
  nearest.0
}

impl StagePiece {
  /// The places of the yard.
  pub const COUNT: usize = 12;

  /// The piece with this number: 0 to 3 the tops of the towers, as
  /// `StagePlan::tower` counts them, 4 to 11 the outer pieces.
  ///
  /// # Panics
  ///
  /// When there is no such piece.
  pub fn new(number: usize) -> StagePiece {
    assert!(
      number < StagePiece::COUNT,
      "the yard has the places 0 to 11, and not {number}"
    );
    StagePiece { number }
  }

  /// The name under which it is drawn (`ShipSight::id`). No ship of the End
  /// has it: their ids are the places of their groups.
  pub fn id(&self) -> ChunkPos {
    ChunkPos::new(1 << 20, self.number as i32)
  }

  /// Its chunks in the yard, chunk for chunk as on the stage.
  pub fn chunks(&self) -> ChunkRect {
    let ChunkRect { lo, hi } = self.on_the_stage();
    let low = ChunkPos::new(YARD_FROM_CHUNK + APART * self.number as i32, 0);
    ChunkRect {
      lo: low,
      hi: ChunkPos::new(low.x + hi.x - lo.x, low.z + hi.z - lo.z),
    }
  }

  /// The drift with which it is seen in its place on the stage of `plan`: so
  /// many whole blocks lie from the yard to there.
  pub fn home(&self, plan: &StagePlan) -> Vec3 {
    let (stage, yard) = (self.on_the_stage().lo, self.chunks().lo);
    let middle = plan.middle().chunk();
    let blocks = |chunks: i32| f64::from(chunks * CHUNK_WIDTH);
    Vec3::new(
      blocks(middle.x + stage.x - yard.x),
      0.0,
      blocks(middle.z + stage.z - yard.z),
    )
  }

  /// The way it flies, away from the middle of the stage, 1 long and level.
  /// The top of a tower does not fly: it falls straight down, and this is
  /// the way from the middle to its tower.
  pub fn way(&self) -> Vec3 {
    let (x, z) = if self.number < TOPS {
      let (x, z, _) = PLACES[self.number];
      (x, z)
    } else {
      SEEDS[self.number - TOPS + 1]
    };
    let (x, z) = (f64::from(x), f64::from(z));
    let far = x.hypot(z);
    Vec3::new(x / far, 0.0, z / far)
  }

  /// Its chunks in its place, counted from the middle of the stage.
  fn on_the_stage(&self) -> ChunkRect {
    let [west, north, east, south] = if self.number < TOPS {
      // The middle of a tower is a corner of its four chunks.
      let (x, z, _) = PLACES[self.number];
      let (x, z) = (x.div_euclid(CHUNK_WIDTH), z.div_euclid(CHUNK_WIDTH));
      [x - 1, z - 1, x, z]
    } else {
      PARTS[self.number - TOPS]
    };
    ChunkRect {
      lo: ChunkPos::new(west, north),
      hi: ChunkPos::new(east, south),
    }
  }

  /// Writes the part of an outer piece that lies in the centre chunk of
  /// `region`, a chunk of the yard: its rock, the ruins of the towers and
  /// what stands on the island. The places of the tops stay empty, and so
  /// does all that lies between the pieces.
  ///
  /// The two gates that are not open in every world have no portal cells
  /// here, since the yard does not know which of them are.
  ///
  /// # Panics
  ///
  /// When the region does not have the heights of the End.
  pub(crate) fn decorate(region: &mut ChunkRegion) {
    let yard = region.center();
    let mut pieces = (TOPS..StagePiece::COUNT).map(StagePiece::new);
    let Some(piece) = pieces.find(|piece| piece.chunks().contains(yard))
    else {
      return;
    };
    let (book, c) = (StageBook::get(), region.content());
    let (stage, low) = (piece.on_the_stage().lo, piece.chunks().lo);
    // The same chunk on the stage, counted from its middle.
    let chunk =
      ChunkPos::new(stage.x + yard.x - low.x, stage.z + yard.z - low.z);
    let part = piece.number - TOPS + 1;
    let (east, south) = (
      yard.min_block_x() - chunk.min_block_x(),
      yard.min_block_z() - chunk.min_block_z(),
    );
    let stone = BlockKind::Rock(RockKind::EndStone);
    let stone = c.blocks.default_state(stone);
    for (place, rock) in (0..).zip(book.rock_in(chunk)) {
      let Some((lowest, highest)) = *rock else {
        continue;
      };
      let (lx, lz) = (place % CHUNK_WIDTH, place / CHUNK_WIDTH);
      let at = chunk.block(lx as u8, lowest, lz as u8);
      if shard(at.x, at.z) != part {
        continue;
      }
      for up in 0..=highest - lowest {
        region.set_block(at.add(east, up, south), stone);
      }
    }
    let ruin = match tower_near(chunk) {
      Some(tower) => book.tower(tower).cells_in(chunk, TowerLook::RUIN),
      None => Vec::new(),
    };
    // What stands on the island comes last, as in `StagePlan::lid`.
    for &(at, state) in ruin.iter().chain(book.dress().in_chunk(chunk)) {
      if shard(at.x, at.z) == part {
        region.set_block(at.add(east, 0, south), state);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockStateId, Content};
  use haiku_core::{
    BlockPos, DimensionHeights, DimensionId, Rng, DOCKS_FROM,
    DOCKS_FROM_CHUNK, DOCKS_SHIFT, HORIZONTAL_LIMIT,
  };
  use haiku_world::World;

  use super::*;
  use crate::generator::Generator;
  use crate::stage_island::{belly, crest};

  /// The seed of the worlds of these tests.
  const SEED: i64 = 7;

  /// Every column of the island, counted from the middle, with its part.
  fn columns() -> Vec<(i32, i32, usize)> {
    let mut out = Vec::new();
    for x in -146..=146 {
      for z in -146..=146 {
        if crest(x, z).is_some() {
          out.push((x, z, shard(x, z)));
        }
      }
    }
    out
  }

  /// The yard with `piece` and one ring of empty chunks round it, decorated
  /// in the order of its chunks or backward.
  fn yard_of(g: &Generator, piece: StagePiece, backward: bool) -> World {
    let kind = g.dimension().dimension_type();
    let mut world = World::new_in(kind, SEED, Rng::new(1), Content::get());
    for pos in piece.chunks().grown(1).positions() {
      world.insert_chunk(g.generate_terrain(pos));
    }
    let mut chunks: Vec<ChunkPos> = piece.chunks().positions().collect();
    if backward {
      chunks.reverse();
    }
    for pos in chunks {
      let mut region = world.take_region(pos).expect("the ring is loaded");
      g.decorate(&mut region);
      assert!(region.take_pending_chests().is_empty(), "no stock lies here");
      world.put_region(region);
    }
    world
  }

  #[test]
  fn r640_the_yard_begins_where_the_docks_of_the_last_ship_can_lie() {
    const {
      assert!(YARD_FROM_CHUNK * CHUNK_WIDTH == DOCKS_FROM + DOCKS_SHIFT);
      assert!(YARD_FROM_CHUNK * CHUNK_WIDTH < HORIZONTAL_LIMIT);
    };
    for (x, yard) in [
      (0, false),
      (-YARD_FROM_CHUNK, false),
      (DOCKS_FROM_CHUNK, false),
      (YARD_FROM_CHUNK - 1, false),
      (YARD_FROM_CHUNK, true),
      (YARD_FROM_CHUNK + 500, true),
    ] {
      for z in [-9_000, 0, 77] {
        assert_eq!(is_yard(ChunkPos::new(x, z)), yard, "{x} {z}");
      }
    }
  }

  #[test]
  fn r643_the_island_breaks_into_the_nine_parts_of_the_program() {
    let mut blocks = [0; 9];
    let mut boxes = [[i32::MAX, i32::MAX, i32::MIN, i32::MIN]; 9];
    let mut nearest = [f64::INFINITY; 9];
    for (x, z, part) in columns() {
      let high = crest(x, z).expect("a column of the island");
      blocks[part] += high - belly(x, z) + 1;
      let (cx, cz) = (x >> 4, z >> 4);
      let [west, north, east, south] = boxes[part];
      boxes[part] =
        [west.min(cx), north.min(cz), east.max(cx), south.max(cz)];
      let away = f64::from(x).hypot(f64::from(z));
      nearest[part] = nearest[part].min(away);
    }
    let want = [
      266_214, 117_791, 102_553, 76_422, 94_470, 122_811, 92_869, 105_504,
      94_654,
    ];
    assert_eq!(blocks, want);
    assert_eq!(boxes[1..], PARTS, "each in its chunks, and in no other");
    // Whoever stands in the middle has no piece near him.
    assert!(nearest[1..].iter().all(|&away| away > 45.0), "{nearest:?}");
  }

  #[test]
  fn r643_no_two_places_of_the_yard_touch() {
    let pieces: Vec<StagePiece> =
      (0..StagePiece::COUNT).map(StagePiece::new).collect();
    for (i, piece) in pieces.iter().enumerate() {
      let chunks = piece.chunks();
      assert!(is_yard(chunks.lo) && is_yard(chunks.hi), "{i}");
      assert_eq!(piece.id(), ChunkPos::new(1 << 20, i as i32));
      let way = piece.way();
      assert!((way.x.hypot(way.z) - 1.0).abs() < 1e-12, "{i}: {way:?}");
      assert_eq!(way.y, 0.0, "{i} flies level");
      for other in &pieces[..i] {
        let ring = chunks.grown(4);
        let near = other.chunks().positions().any(|at| ring.contains(at));
        assert!(!near, "{i} lies beside {other:?}");
      }
    }
    // The tops have the four chunks of their towers, and are seen in them.
    let plan = StagePlan::of_seed(SEED);
    for (tower, piece) in pieces[..TOPS].iter().enumerate() {
      let home = piece.home(&plan);
      let (dx, dz) = (home.x as i32 >> 4, home.z as i32 >> 4);
      let seen: Vec<ChunkPos> = piece
        .chunks()
        .positions()
        .map(|at| ChunkPos::new(at.x + dx, at.z + dz))
        .collect();
      assert_eq!(seen, plan.tower(tower).chunks(), "the tower {tower}");
    }
  }

  #[test]
  #[should_panic(expected = "the places 0 to 11")]
  fn r643_the_yard_has_twelve_places() {
    StagePiece::new(StagePiece::COUNT);
  }

  #[test]
  fn r643_the_places_of_the_tops_and_the_ground_between_stay_empty() {
    let g =
      Generator::for_dimension(DimensionId::End, SEED, Content::get());
    for number in 0..TOPS {
      let piece = StagePiece::new(number);
      let world = yard_of(&g, piece, false);
      for pos in piece.chunks().grown(1).positions() {
        let chunk = world.chunk(pos).expect("a chunk of the yard");
        let bare = (0..DimensionHeights::END.section_count())
          .all(|section| chunk.section(section).is_empty());
        assert!(bare, "{pos:?} of the top {number}");
      }
    }
  }

  #[test]
  fn r643_a_piece_in_its_place_is_the_stage_cell_for_cell() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, SEED, c);
    let plan = g.stage_plan();
    assert_eq!(plan, StagePlan::of_seed(SEED), "one stage in a world");
    let middle = plan.middle();
    for number in TOPS..StagePiece::COUNT {
      let piece = StagePiece::new(number);
      let world = yard_of(&g, piece, number % 2 == 1);
      let home = piece.home(&plan);
      let (dx, dz) = (home.x as i32, home.z as i32);
      let mut blocks = 0;
      for pos in piece.chunks().grown(1).positions() {
        // What the lid of the stage has in that place, its towers in ruins.
        let seen = ChunkPos::new(pos.x + (dx >> 4), pos.z + (dz >> 4));
        let lid = plan.lid(seen, TowerLook::RUIN, (false, false), c);
        let chunk = world.chunk(pos).expect("a chunk of the yard");
        let mut low = 0..StagePlan::LID;
        assert!(low.all(|section| chunk.section(section).is_empty()));
        for lz in 0..16 {
          for lx in 0..16 {
            let BlockPos { x, z, .. } = seen.block(lx, 0, lz);
            let part = shard(x - middle.x, z - middle.z);
            let is_its = part == number - TOPS + 1;
            for y in 144..320 {
              let at = seen.block(lx, y, lz);
              let there = lid.as_ref().filter(|_| is_its).map_or(
                BlockStateId::AIR,
                |lid| {
                  let section = (y / 16) as usize - StagePlan::LID;
                  lid[section].get(at.local_index())
                },
              );
              let here = chunk.block(lx, y, lz);
              assert_eq!(here, there, "piece {number} at {at:?}");
              blocks += u32::from(here != BlockStateId::AIR);
            }
          }
        }
      }
      assert!(blocks > 70_000, "piece {number} has {blocks} blocks");
    }
  }

  #[test]
  fn r643_a_piece_is_whole_in_any_order_of_its_chunks() {
    let g =
      Generator::for_dimension(DimensionId::End, SEED, Content::get());
    let piece = StagePiece::new(TOPS + 1);
    let one = yard_of(&g, piece, false);
    let other = yard_of(&g, piece, true);
    for pos in piece.chunks().grown(1).positions() {
      let chunk = one.chunk(pos).expect("a chunk of the yard");
      assert!(Some(chunk) == other.chunk(pos), "{pos:?}");
    }
  }
}
