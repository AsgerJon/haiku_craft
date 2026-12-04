//! The layout of a Nether Fortress (Nether Fortress spec 4 to 7).
//!
//! `layout` grows one fortress from its plan seed: the pieces (`grow`),
//! then the floor (`shift`), then the boxes and fills of every piece in
//! layout-local coordinates. The framework writes the fills chunk by chunk
//! (`structure_starts`), so every chunk derives the same layout (spec 7.5).
//!
//! The layout lies in an envelope of `ENVELOPE` cells. Its x and z run
//! from 0 at the envelope's low corner, and its y runs from 0 at the bottom
//! of the overall box. APPROX: the envelope size is ours, since the spec
//! gives no limit beyond its distance rule (spec 4.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

use crate::fortress_bridge::bridge_fills;
use crate::fortress_box::Box3;
use crate::fortress_corridor::corridor_fills;
use crate::fortress_family::Family;
use crate::fortress_growth::{grow, ENVELOPE_H, ENVELOPE_XZ};
use crate::fortress_piece::FortressPiece;
use crate::fortress_shift::shift;
use crate::fortress_supports::support_fills;
use crate::layout_fill::LayoutFill;
use crate::planned_layout::PlannedLayout;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The envelope of a fortress layout: its width along x, its height and
/// its depth along z, in cells.
///
/// APPROX: the spec gives no limit beyond its distance rule (spec 4.3), so
/// the envelope is ours. The growth code checks its pieces against the
/// same sizes (`fortress_growth::ENVELOPE_XZ` and `ENVELOPE_H`).
pub(crate) const ENVELOPE: [i32; 3] = [ENVELOPE_XZ, ENVELOPE_H, ENVELOPE_XZ];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The layout of the fortress whose plan seed is `plan` (spec 4).
///
/// Growth, the floor and every fill come from one sequence seeded by
/// `plan`, so the layout is a pure function of `plan` (spec 7.5). The
/// overall box is taken before the shift, and the floor is the absolute
/// height of the layout's bottom.
///
/// # Panics
///
/// When the overall box is taller than `ENVELOPE`, or when a box or fill
/// lies outside the envelope (see `PlannedLayout::new`).
pub(crate) fn layout(plan: u64) -> PlannedLayout {
  let mut rng = Rng::new(plan);
  let pieces = grow(&mut rng);
  let overall = overall_of(&pieces);
  let base = overall.bottom();
  let height = overall.top() - base + 1;
  assert!(
    height <= ENVELOPE[1],
    "a fortress of height {height} leaves the envelope {:?}",
    ENVELOPE
  );
  let overall_local = local_box(&overall, base);
  let floor = shift(&mut rng, overall);
  let mut boxes = Vec::with_capacity(pieces.len());
  let mut fills = Vec::new();
  for piece in &pieces {
    let origin = piece_origin(piece, base);
    boxes.push(local_box(&piece.bounds(), base));
    fills.extend(piece_fills(piece, origin));
  }
  PlannedLayout::new(ENVELOPE, floor, overall_local, boxes, fills)
}

/// The union of the boxes of `pieces`, in growth coordinates.
///
/// # Panics
///
/// When `pieces` is empty, which never happens since the start piece is
/// always placed.
fn overall_of(pieces: &[FortressPiece]) -> Box3 {
  pieces
    .iter()
    .map(FortressPiece::bounds)
    .reduce(|a, b| a.union(&b))
    .expect("the start piece is always placed")
}

/// The inclusive layout-local box of `b`, whose bottom lies at `base` in
/// growth coordinates.
fn local_box(b: &Box3, base: i32) -> [i32; 6] {
  [b.lo[0], b.lo[1] - base, b.lo[2], b.hi[0], b.hi[1] - base, b.hi[2]]
}

/// The layout-local low corner of `piece`: its growth x and z, and its
/// growth y less `base`.
fn piece_origin(piece: &FortressPiece, base: i32) -> [i32; 3] {
  [piece.lo[0], piece.lo[1] - base, piece.lo[2]]
}

/// The fills of `piece`, moved to layout-local coordinates from `origin`.
///
/// The recipe of its family comes first, then its supports, which are
/// empty unless the piece is a span (spec 7.4). A stub has no family, and
/// is built with the bridge recipes (spec 5.3).
fn piece_fills(piece: &FortressPiece, origin: [i32; 3]) -> Vec<LayoutFill> {
  let recipe = match piece.kind.family() {
    Some(Family::Corridor) => {
      corridor_fills(piece.kind, piece.facing, piece.chest)
    }
    Some(Family::Bridge) | None => {
      bridge_fills(piece.kind, piece.facing, piece.rows)
    }
  };
  let supports = support_fills(piece.kind, piece.facing);
  recipe
    .into_iter()
    .chain(supports)
    .map(|fill| place(fill, origin))
    .collect()
}

/// The fill `fill`, whose offsets run from a piece's low corner, moved by
/// `origin` into layout-local coordinates.
///
/// A support's `top` is an offset in y from the piece's box bottom, so it
/// moves by the y of `origin` as well (spec 7.4).
fn place(fill: LayoutFill, origin: [i32; 3]) -> LayoutFill {
  match fill {
    LayoutFill::Block { lo, hi, cell } => LayoutFill::Block {
      lo: add(lo, origin),
      hi: add(hi, origin),
      cell,
    },
    LayoutFill::Support { x, z, top } => LayoutFill::Support {
      x: x + origin[0],
      z: z + origin[2],
      top: top + origin[1],
    },
  }
}

/// The componentwise sum of two cells.
fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
  [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{layout, ENVELOPE};
  use crate::feature_step::FeatureStep;
  use crate::fortress_growth::grow;
  use crate::fortress_kind::FortressKind;
  use crate::fortress_piece::FortressPiece;
  use crate::fortress_shift::{FORTRESS_HIGH, FORTRESS_LOW};
  use crate::layout_fill::LayoutFill;
  use crate::placement::Placement;
  use crate::planned_layout::PlannedLayout;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_with, write_step};
  use crate::structure_type::StructureType;
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionType, Rng, CHUNK_WIDTH,
  };
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};
  use std::collections::BTreeSet;
  use std::ops::Range;

  /// The seed of the end-to-end tests, as the framework's tests use.
  const SEED: i64 = 7;

  /// The most chests that one layout may hold: 10 right turns and 10 left
  /// turns (spec 5 and 6.2).
  const MOST_CHESTS: i32 = 20;

  /// Whether the inclusive layout-local box `b` lies inside the envelope.
  fn inside_envelope(b: [i32; 6]) -> bool {
    (0..3).all(|a| b[a] >= 0 && b[a] <= b[a + 3] && b[a + 3] < ENVELOPE[a])
  }

  /// Whether the inclusive box `b` holds both corners `lo` and `hi`, and
  /// so every cell between them.
  fn holds_both(b: [i32; 6], lo: [i32; 3], hi: [i32; 3]) -> bool {
    (0..3).all(|a| b[a] <= lo[a] && hi[a] <= b[a + 3])
  }

  /// The number of cells of the inclusive box from `lo` to `hi`.
  fn volume(lo: [i32; 3], hi: [i32; 3]) -> i32 {
    (0..3).map(|a| hi[a] - lo[a] + 1).product()
  }

  /// The number of cells that the block fills of `planned` set to `want`.
  fn cells_of(planned: &PlannedLayout, want: BlockKind) -> i32 {
    planned
      .fills()
      .iter()
      .map(|fill| match *fill {
        LayoutFill::Block { lo, hi, cell } if cell.kind == want => {
          volume(lo, hi)
        }
        _ => 0,
      })
      .sum()
  }

  /// The number of pieces of `pieces` of `kind`.
  fn count_kind(pieces: &[FortressPiece], kind: FortressKind) -> usize {
    pieces.iter().filter(|p| p.kind == kind).count()
  }

  /// Whether the world column (`x`, `z`) lies in the chunk `centre`.
  fn in_centre(x: i32, z: i32, centre: ChunkPos) -> bool {
    let (x0, z0) = (centre.min_block_x(), centre.min_block_z());
    (x0..x0 + CHUNK_WIDTH).contains(&x)
      && (z0..z0 + CHUNK_WIDTH).contains(&z)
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

  /// The table row of the Nether Fortress, the one type these tests place.
  fn fortress_types() -> Vec<StructureType> {
    let types: Vec<StructureType> = STRUCTURE_TYPES
      .iter()
      .copied()
      .filter(|t| t.name == "Nether Fortress")
      .collect();
    assert_eq!(types.len(), 1, "the table has one fortress row");
    types
  }

  /// A region of empty Nether chunks, every cell of one biome, around
  /// `centre`.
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

  /// Sets every cell of the column (`x`, `z`) within `ys` to `kind`.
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

  /// The kind of the cell at `pos`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// The biome of every column, for the tests whose candidates are all
  /// nether wastes.
  fn nether_biome(_: BlockPos) -> Option<Biome> {
    Some(Biome::NetherWastes)
  }

  /// The ground of a Nether start, which never reads it (spec 3).
  fn no_ground(_: i32, _: i32) -> i32 {
    panic!("a Nether start read the overworld ground")
  }

  #[test]
  fn f1_the_same_plan_gives_the_same_layout() {
    for plan in 0..50_u64 {
      assert_eq!(layout(plan), layout(plan), "plan {plan}");
    }
  }

  #[test]
  fn f4_the_start_piece_is_a_plain_crossing_at_local_146_to_164() {
    for plan in 0..50_u64 {
      let pieces = grow(&mut Rng::new(plan));
      let start = &pieces[0];
      assert_eq!(start.kind, FortressKind::PlainCrossing, "plan {plan}");
      let b = start.bounds();
      assert_eq!((b.lo[0], b.hi[0]), (146, 164), "plan {plan} x");
      assert_eq!((b.lo[2], b.hi[2]), (146, 164), "plan {plan} z");
      assert_eq!((b.lo[0] + b.hi[0]) / 2, 155, "plan {plan} centre");
      let planned = layout(plan);
      let first = planned.boxes()[0];
      let flat = [first[0], first[2], first[3], first[5]];
      assert_eq!(flat, [146, 146, 164, 164], "plan {plan} layout box");
    }
  }

  #[test]
  fn f5_the_floor_keeps_the_layout_in_the_band() {
    for plan in 0..200_u64 {
      let planned = layout(plan);
      let overall = planned.overall();
      assert_eq!(overall[1], 0, "plan {plan}: the bottom is local 0");
      let height = overall[4] + 1;
      let floor = planned.floor();
      if height <= 23 {
        assert!(
          floor >= FORTRESS_LOW && floor + height - 1 < FORTRESS_HIGH,
          "plan {plan}: floor {floor} of height {height}"
        );
      } else {
        assert_eq!(floor, FORTRESS_LOW, "plan {plan}: height {height}");
      }
    }
  }

  #[test]
  fn u7_the_boxes_lie_in_the_envelope_and_span_the_overall_box() {
    for plan in 0..200_u64 {
      let planned = layout(plan);
      assert_eq!(planned.size(), ENVELOPE, "plan {plan}");
      let boxes = planned.boxes();
      for b in boxes {
        assert!(inside_envelope(*b), "plan {plan}: box {b:?}");
      }
      let overall = planned.overall();
      for a in 0..3 {
        let low = boxes.iter().map(|b| b[a]).min();
        let high = boxes.iter().map(|b| b[a + 3]).max();
        assert_eq!(low, Some(overall[a]), "plan {plan} low {a}");
        assert_eq!(high, Some(overall[a + 3]), "plan {plan} high {a}");
      }
    }
  }

  #[test]
  fn u7_every_block_fill_lies_inside_one_box() {
    for plan in 0..50_u64 {
      let planned = layout(plan);
      for fill in planned.fills() {
        if let LayoutFill::Block { lo, hi, .. } = *fill {
          let inside = planned
            .boxes()
            .iter()
            .any(|b| holds_both(*b, lo, hi));
          assert!(inside, "plan {plan}: fill {lo:?} to {hi:?}");
        }
      }
    }
  }

  #[test]
  fn u7_supports_come_only_from_bridge_and_corridor_spans() {
    for plan in 0..100_u64 {
      let pieces = grow(&mut Rng::new(plan));
      let want: usize = pieces
        .iter()
        .map(|p| match p.kind {
          FortressKind::BridgeSpan => 30_usize,
          FortressKind::CorridorSpan => 25_usize,
          _ => 0_usize,
        })
        .sum();
      let got = layout(plan)
        .fills()
        .iter()
        .filter(|f| matches!(f, LayoutFill::Support { .. }))
        .count();
      assert_eq!(got, want, "plan {plan}");
    }
  }

  #[test]
  fn f16_lava_and_spawners_match_the_well_rooms_and_platforms() {
    for plan in 0..300_u64 {
      let pieces = grow(&mut Rng::new(plan));
      let wells = count_kind(&pieces, FortressKind::WellRoom);
      let platforms = count_kind(&pieces, FortressKind::BlazePlatform);
      let planned = layout(plan);
      let lava = cells_of(&planned, BlockKind::Lava);
      let spawners = cells_of(&planned, BlockKind::Spawner);
      assert_eq!(lava, wells as i32, "plan {plan}: lava cells");
      assert_eq!(spawners, platforms as i32, "plan {plan}: spawners");
    }
  }

  #[test]
  fn f11_the_layouts_hold_chests_inside_their_boxes() {
    let mut total = 0;
    for plan in 0..64_u64 {
      let planned = layout(plan);
      let mut chests = 0;
      for fill in planned.fills() {
        if let LayoutFill::Block { lo, hi, cell } = *fill {
          if cell.kind == BlockKind::Chest {
            chests += 1;
            assert_eq!(cell.loot, Some(ChestLoot::NetherBridge), "{plan}");
            let inside = planned
              .boxes()
              .iter()
              .any(|b| holds_both(*b, lo, hi));
            assert!(inside, "plan {plan}: chest at {lo:?}");
          }
        }
      }
      assert!(chests <= MOST_CHESTS, "plan {plan} holds {chests} chests");
      total += chests;
    }
    assert!(total > 0, "no chest in 64 layouts");
  }

  #[test]
  fn f13_a_buried_fortress_clears_its_boxes_and_keeps_the_rock() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = fortress_types();
    let mut region = nether_region(k, Biome::NetherWastes);
    let stone = BlockKind::Rock(RockKind::Stone);
    let (x0, z0) = (k.min_block_x(), k.min_block_z());
    for z in z0..z0 + CHUNK_WIDTH {
      for x in x0..x0 + CHUNK_WIDTH {
        fill(&mut region, x, z, 0..200, stone);
      }
    }
    let starts =
      collect_with(&region, SEED, &no_ground, &nether_biome, &types);
    let start = starts
      .iter()
      .find(|s| s.candidate == k)
      .expect("the candidate's start reaches its own centre");
    let planned = layout(start.plan);
    let step = FeatureStep::UndergroundDecoration;
    write_step(&mut region, &starts, step, &no_ground);
    let supports: BTreeSet<(i32, i32)> = planned
      .fills()
      .iter()
      .filter_map(|fill| match *fill {
        LayoutFill::Support { x, z, .. } => Some((x, z)),
        LayoutFill::Block { .. } => None,
      })
      .collect();
    let b = planned.boxes()[0];
    for lz in b[2]..=b[5] {
      for lx in b[0]..=b[3] {
        for ly in b[1]..=b[4] {
          let (x, z) = (start.origin.x + lx, start.origin.z + lz);
          let pos = BlockPos::new(x, start.origin.y + ly, z);
          if in_centre(x, z, k) && region.contains(pos) {
            let at = (pos.x, pos.y, pos.z);
            assert_ne!(kind(&region, pos), stone, "box cell {at:?}");
          }
        }
      }
    }
    let height = ENVELOPE[1];
    for z in z0..z0 + CHUNK_WIDTH {
      for x in x0..x0 + CHUNK_WIDTH {
        let (lx, lz) = (x - start.origin.x, z - start.origin.z);
        if supports.contains(&(lx, lz)) {
          continue;
        }
        for ly in 0..height {
          let pos = BlockPos::new(x, start.origin.y + ly, z);
          if region.contains(pos) && !planned.covers(lx, ly, lz) {
            let at = (pos.x, pos.y, pos.z);
            assert_eq!(kind(&region, pos), stone, "rock at {at:?}");
          }
        }
      }
    }
  }

  #[test]
  fn f14_a_span_support_runs_down_through_lava_to_stone() {
    let k = candidate_of(SetKind::NetherComplexes, SEED);
    let types = fortress_types();
    let mut region = nether_region(k, Biome::NetherWastes);
    let starts =
      collect_with(&region, SEED, &no_ground, &nether_biome, &types);
    let start = starts
      .iter()
      .find(|s| s.candidate == k)
      .expect("the candidate's start reaches its own centre");
    let planned = layout(start.plan);
    let found = planned.fills().iter().find_map(|fill| match *fill {
      LayoutFill::Support { x, z, top }
        if in_centre(start.origin.x + x, start.origin.z + z, k)
          && (top - 10..=top).all(|y| !planned.covers(x, y, z)) =>
      {
        Some((x, z, top))
      }
      _ => None,
    });
    let (x, z, top) = found.expect("a support of the centre chunk");
    let (wx, wz) = (start.origin.x + x, start.origin.z + z);
    let top_y = start.origin.y + top;
    let low = top_y - 10;
    let stone = BlockKind::Rock(RockKind::Stone);
    fill(&mut region, wx, wz, 1..low, stone);
    fill(&mut region, wx, wz, low..top_y + 1, BlockKind::Lava);
    let step = FeatureStep::UndergroundDecoration;
    write_step(&mut region, &starts, step, &no_ground);
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    for y in low..=top_y {
      let pos = BlockPos::new(wx, y, wz);
      assert_eq!(kind(&region, pos), bricks, "lava at {y} was not walked");
    }
    let stop = BlockPos::new(wx, low - 1, wz);
    assert_eq!(kind(&region, stop), stone, "the stone was passed");
  }
}
