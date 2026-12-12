//! ArenaLayout: the fifteen interiors of the arenas, three for each
//! theme (design 9.2, 9.3; R541).
//!
//! A theme has three variants, and a variant is drawn once for each arena
//! of a stronghold (`StrongholdSite::arena_variant`). The rank of the
//! arena, 0 first rank, 1 second rank, 2 champion, moves the pieces of
//! a variant by a cell or two, so that the three arenas of a level never
//! look alike even when they draw one variant.
//!
//! APPROX: the design names what each arena looks like and asks for
//! "different cover, heights and entry points for the defenders". It
//! gives no plan. The plans here are drawn in one place, in sketch
//! coordinates (see `ArenaSketch`). Cover is 1 to 9 cells high, a ledge
//! is one cell high with a ramp up, a basin is a kerb round water or
//! lava, and the places are where the defenders of a wave may stand.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::arena_sketch::{
  ArenaSketch, MIRROR_A, MIRROR_AB, MIRROR_B,
};
use crate::sketch_cell::SketchCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of variants of every theme (design 9.3).
pub(crate) const VARIANTS: u8 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The table of the arena interiors (R541). It holds no state.
pub(crate) struct ArenaLayout;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArenaLayout {
  /// The interior of the arena of `rank` (0 to 2) in the theme `theme`
  /// (1 to 5), as variant `variant` (0 to 2).
  ///
  /// # Panics
  ///
  /// When an argument is out of range, or the drawing breaks a rule of
  /// `ArenaSketch::finish`.
  pub(crate) fn sketch(theme: u8, rank: u8, variant: u8) -> ArenaSketch {
    assert!(rank < 3 && variant < VARIANTS, "no such arena interior");
    let k = i32::from(rank);
    match (theme, variant) {
      (1, 0) => ArenaLayout::night_bastions(k),
      (1, 1) => ArenaLayout::night_walls(k),
      (1, 2) => ArenaLayout::night_plinths(k),
      (2, 0) => ArenaLayout::depths_pillars(k),
      (2, 1) => ArenaLayout::depths_ledges(k),
      (2, 2) => ArenaLayout::depths_shelves(k),
      (3, 0) => ArenaLayout::raid_lines(k),
      (3, 1) => ArenaLayout::raid_platforms(k),
      (3, 2) => ArenaLayout::raid_boxes(k),
      (4, 0) => ArenaLayout::deep_island(k),
      (4, 1) => ArenaLayout::deep_islets(k),
      (4, 2) => ArenaLayout::deep_causeway(k),
      (5, 0) => ArenaLayout::fire_channels(k),
      (5, 1) => ArenaLayout::fire_cross(k),
      (5, 2) => ArenaLayout::fire_pits(k),
      _ => panic!("no theme {theme}"),
    }
    .finish()
  }

  /// Level 1, variant 0: four bastions at the corners and two low
  /// platforms in the middle, each with a ramp.
  fn night_bastions(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((4 + k, 5 + k), (2, 3), (2, 0), MIRROR_AB);
    s.solid((8, 12), (9, 11), (1, 1), MIRROR_B);
    s.ramp((7, 10), (-1, 0), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 2, 0, MIRROR_B),
      (6, 7, 0, MIRROR_A),
      (9, 7, 0, 0),
      (10, 10, 1, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 1, variant 1: two long walls along each side of the lane,
  /// with a gap in the middle, and two low pillars.
  fn night_walls(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((5, 8 - k), (4, 4), (2, 0), MIRROR_AB);
    s.solid((10, 10), (2, 2), (2, 1), MIRROR_B);
    for (a, b, sym) in [
      (7, 2, MIRROR_AB),
      (10, 5, MIRROR_B),
      (10, 7, 0),
      (6, 6, 0),
    ] {
      s.place((a, b), 0, sym);
    }
    s
  }

  /// Level 1, variant 2: pillars of cobblestone and a ledge along each
  /// long wall.
  fn night_plinths(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((5 + k, 5 + k), (3, 3), (2, 0), MIRROR_AB);
    s.solid((10, 10), (5, 5), (2, 1), MIRROR_B);
    s.solid((7, 13), (12, 13), (1, 1), MIRROR_B);
    s.ramp((6, 12), (-1, 0), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 3, 0, MIRROR_B),
      (8, 7, 0, MIRROR_A),
      (10, 12, 1, MIRROR_B),
      (4, 5, 0, MIRROR_AB),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 2, variant 0: pillars from floor to vault, tall pillars in
  /// the middle and a shelf along each long wall.
  fn depths_pillars(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((4, 5), (2, 3), (9, 0), MIRROR_AB);
    s.solid((8 + 2 * k, 8 + 2 * k), (4, 4), (9, 1), MIRROR_B);
    s.solid((9, 11), (1, 2), (1, 1), MIRROR_B);
    s.ramp((8, 2), (-1, 0), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 6, 0, MIRROR_B),
      (7, 5, 0, MIRROR_AB),
      (10, 2, 1, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 2, variant 1: two raised ledges with stalagmites, and a
  /// pillar between.
  fn depths_ledges(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((8, 12), (2, 4), (1, 0), MIRROR_B);
    s.ramp((7, 3), (-1, 0), MIRROR_AB);
    s.solid((6 + k, 6 + k), (6, 6), (4, 2), MIRROR_AB);
    s.solid((10, 10), (5, 5), (9, 0), MIRROR_B);
    for (a, b, dy, sym) in [
      (10, 3, 1, MIRROR_B),
      (5, 3, 0, MIRROR_AB),
      (9, 7, 0, 0),
      (12, 7, 0, 0),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 2, variant 2: a long shelf along each wall, reached by ramps
  /// at both ends, with pillars and low stalagmites between.
  fn depths_shelves(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((5, 15), (1, 2), (1, 1), MIRROR_B);
    s.ramp((4, 2), (-1, 0), MIRROR_AB);
    s.solid((10, 10), (4, 4), (9, 0), MIRROR_B);
    s.solid((7 + k, 7 + k), (5, 5), (3, 2), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 2, 1, MIRROR_B),
      (7, 2, 1, MIRROR_B),
      (13, 12, 1, 0),
      (8, 6, 0, 0),
      (12, 8, 0, 0),
      (4, 5, 0, MIRROR_A),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 3, variant 0: barricades across the hall, in a zigzag that
  /// leaves the lane open, and short walls behind them.
  fn raid_lines(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((6 + k, 6 + k), (1, 5), (2, 0), 0);
    s.solid((14 - k, 14 - k), (9, 13), (2, 0), 0);
    s.solid((10, 10), (1, 3), (2, 1), 0);
    s.solid((10, 10), (11, 13), (2, 1), 0);
    for (a, b, dy, sym) in [
      (4, 3, 0, 0),
      (9, 3, 0, 0),
      (16, 3, 0, 0),
      (16, 11, 0, 0),
      (11, 11, 0, 0),
      (4, 11, 0, 0),
      (10, 6, 0, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 3, variant 1: firing platforms with ramps, and barricades
  /// that stand in front of them.
  fn raid_platforms(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.solid((8, 12), (1, 3), (1, 0), MIRROR_B);
    s.ramp((7, 2), (-1, 0), MIRROR_B);
    s.ramp((13, 2), (1, 0), MIRROR_B);
    s.solid((5, 5 + k), (5, 5), (2, 1), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 2, 1, MIRROR_B),
      (9, 5, 0, MIRROR_B),
      (11, 5, 0, MIRROR_B),
      (4, 6, 0, 0),
      (16, 8, 0, 0),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 3, variant 2: four hollow boxes of barricade, each open
  /// toward the lane, with a defender inside.
  fn raid_boxes(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.hollow((5 + k, 7 + k), (2, 4), (2, 0), (6 + k, 4), MIRROR_AB);
    for (a, b, sym) in [(6 + k, 3, MIRROR_AB), (10, 5, MIRROR_B)] {
      s.place((a, b), 0, sym);
    }
    s
  }

  /// Level 4, variant 0: a lake on each side of the lane with one
  /// island each, and two crossings from the lane.
  fn deep_island(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((4, 16), (1, 5), SketchCell::Water, MIRROR_B);
    s.solid((9, 11), (2, 4), (1, 1), MIRROR_B);
    s.ramp((8, 3), (-1, 0), MIRROR_AB);
    s.crossing(6 + k, (5, 4), MIRROR_B);
    s.crossing(14 - k, (5, 4), MIRROR_B);
    for (a, b, dy, sym) in [
      (6 + k, 2, 0, MIRROR_B),
      (14 - k, 2, 0, MIRROR_B),
      (10, 3, 1, MIRROR_B),
      (10, 6, 0, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 4, variant 1: a lake on each side of the lane with four
  /// islets, and one crossing in the middle.
  fn deep_islets(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((4, 16), (1, 5), SketchCell::Water, MIRROR_B);
    s.solid((7, 8), (3, 3), (1, 1), MIRROR_AB);
    s.ramp((6, 3), (-1, 0), MIRROR_AB);
    s.crossing(10, (5, 4), MIRROR_B);
    for (a, b, dy, sym) in [
      (5, 3, 0, MIRROR_AB),
      (10, 3, 0, MIRROR_B),
      (7 + k.min(1), 3, 1, MIRROR_AB),
      (10, 6, 0, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 4, variant 2: a lake on each side of the lane with a long
  /// causeway island in it, reached from the lane by a crossing.
  fn deep_causeway(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((4, 16), (1, 5), SketchCell::Water, MIRROR_B);
    s.solid((6, 14), (3, 3), (1, 1), MIRROR_B);
    s.crossing(9 + k, (5, 4), MIRROR_B);
    for (a, b, dy, sym) in [
      (5, 3, 0, MIRROR_AB),
      (8, 4, 0, MIRROR_AB),
      (8, 2, 0, MIRROR_AB),
      (8, 3, 1, MIRROR_B),
      (12, 3, 1, MIRROR_B),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 5, variant 0: two long kerbed channels of lava, one on each
  /// side of the lane, and a ramp up to each kerb.
  fn fire_channels(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((5, 15), (1, 4), SketchCell::Lava, MIRROR_B);
    s.ramp((4, 2), (-1, 0), MIRROR_AB);
    s.solid((8 + 2 * k, 8 + 2 * k), (5, 5), (3, 2), MIRROR_B);
    for (a, b, dy, sym) in [
      (5, 6, 0, MIRROR_AB),
      (10, 1, 1, MIRROR_B),
      (10, 4, 1, MIRROR_B),
      (13, 8, 0, 0),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 5, variant 1: four kerbed pits of lava at the corners of the
  /// hall, across the lane from one another, each with a ramp.
  fn fire_cross(_k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((6, 9), (1, 5), SketchCell::Lava, MIRROR_AB);
    s.ramp((5, 3), (-1, 0), MIRROR_AB);
    for (a, b, dy, sym) in [
      (10, 2, 0, MIRROR_B),
      (4, 3, 0, MIRROR_AB),
      (10, 6, 0, MIRROR_B),
      (7, 1, 1, MIRROR_AB),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }

  /// Level 5, variant 2: four small kerbed pits and two tall pillars
  /// of blackstone brick between them.
  fn fire_pits(k: i32) -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.basin((5, 8), (2, 5), SketchCell::Lava, MIRROR_AB);
    s.ramp((4, 3), (-1, 0), MIRROR_AB);
    s.solid((9 + k, 9 + k), (3, 3), (9, 2), MIRROR_B);
    for (a, b, dy, sym) in [
      (10, 5, 0, MIRROR_B),
      (10, 1, 0, MIRROR_B),
      (4, 6, 0, MIRROR_AB),
      (5, 2, 1, MIRROR_AB),
    ] {
      s.place((a, b), dy, sym);
    }
    s
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{ArenaLayout, VARIANTS};
  use crate::sketch_cell::SketchCell;

  #[test]
  fn r541_every_theme_rank_and_variant_draws_a_whole_sketch() {
    // `sketch` finishes its drawing, which proves for each of the 45:
    // the ring, the lane and the zones free, no liquid beside open
    // floor, and every place reached from both gates by both walks.
    for theme in 1..=5 {
      for rank in 0..3 {
        for variant in 0..VARIANTS {
          let s = ArenaLayout::sketch(theme, rank, variant);
          assert!(s.places().len() >= 6, "{theme} {rank} {variant}");
        }
      }
    }
  }

  #[test]
  fn r541_the_three_variants_of_a_theme_differ() {
    for theme in 1..=5 {
      for rank in 0..3 {
        let draw = |v: u8| {
          let s = ArenaLayout::sketch(theme, rank, v);
          let mut cells = Vec::new();
          for a in 0..21 {
            for b in 0..15 {
              cells.push(s.cell(a, b));
            }
          }
          (cells, s.places().to_vec())
        };
        let (x, y, z) = (draw(0), draw(1), draw(2));
        assert!(x != y && y != z && x != z, "theme {theme} rank {rank}");
      }
    }
  }

  #[test]
  fn r541_the_ranks_of_a_variant_differ_where_the_plan_allows() {
    // Not every variant moves with the rank, but each theme has at least
    // one variant whose three ranks all differ.
    for theme in 1..=5 {
      let moves = (0..VARIANTS).any(|v| {
        let cells = |r: u8| {
          let s = ArenaLayout::sketch(theme, r, v);
          (0..21)
            .flat_map(|a| (0..15).map(move |b| (a, b)))
            .map(|(a, b)| s.cell(a, b))
            .collect::<Vec<_>>()
        };
        let (x, y, z) = (cells(0), cells(1), cells(2));
        x != y && y != z && x != z
      });
      assert!(moves, "theme {theme}: no variant moves with the rank");
    }
  }

  #[test]
  fn r541_the_water_theme_has_water_and_the_fire_theme_lava() {
    let has = |theme: u8, want: SketchCell| {
      (0..VARIANTS).all(|v| {
        let s = ArenaLayout::sketch(theme, 1, v);
        (0..21).any(|a| (0..15).any(|b| s.cell(a, b) == want))
      })
    };
    assert!(has(4, SketchCell::Water));
    assert!(has(5, SketchCell::Lava));
    assert!(!has(1, SketchCell::Water) && !has(1, SketchCell::Lava));
    assert!(!has(2, SketchCell::Lava) && !has(3, SketchCell::Water));
  }
}
