//! The shape of an End ship and of the pier that leads to it (Spec
//! 3.17.2, L1410; R567).
//!
//! The spec gives the ship as one template of an End City, 13 by 24 by
//! 29, and says that it holds an Elytra in a frame. It gives no block of
//! the template. APPROX: the hull, its two masts, the hold with its one
//! chest and the pier are our own, built from the purple and End Stone
//! blocks of the catalog, and the three sizes are read as width, height
//! and length. The frame and its guards are gaps (see `end_ship.rs`), so
//! the Elytra lies in the chest of the hold.
//!
//! The cells are local to a box of `SIZE`. Local x runs east from the
//! centre column of the island, local y up from the keel, and local z
//! south from the bow.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the hull across x, in blocks (R567).
///
/// STATED: 13 [L1410]. APPROX: that the first size is the width.
const WIDTH: i32 = 13;

/// The height from the keel to the lamps of the masts, in blocks (R567).
///
/// STATED: 24 [L1410]. APPROX: that the second size is the height.
const HEIGHT: i32 = 24;

/// The length of the hull along z, in blocks (R567).
///
/// STATED: 29 [L1410]. APPROX: that the third size is the length.
const LENGTH: i32 = 29;

/// The length of the pier, from the centre column of the island to the
/// side of the hull, in blocks (R567). APPROX: the largest island is 20
/// blocks in radius with an edge wobble of at most 4.5 (R391), so 26
/// keeps the hull clear of its own island.
pub(crate) const PIER: i32 = 26;

/// The box of the pier and the ship as width, height and length, in
/// blocks (R567).
pub(crate) const SIZE: [i32; 3] = [PIER + WIDTH, HEIGHT, LENGTH];

/// The middle column of the hull (R567).
const MID: i32 = PIER + WIDTH / 2;

/// The layer of the deck floor, which lies level with the top of the
/// island (R567). APPROX.
pub(crate) const DECK: i32 = 7;

/// The layer of the hold floor (R567). APPROX.
const HOLD: i32 = 3;

/// The layers of open air kept above the deck and the pier (R567).
/// APPROX.
const CLEAR: i32 = 3;

/// The row of the pier, which meets the hull amidships (R567). APPROX.
pub(crate) const PIER_Z: i32 = 14;

/// The rows of the two masts (R567). APPROX.
const MAST_ROWS: [i32; 2] = [9, 20];

/// The highest layer of a mast, under its lamp (R567). APPROX.
const MAST_TOP: i32 = HEIGHT - 2;

/// The layer and the half length of the lower yard of a mast (R567).
/// APPROX.
const LOWER_YARD: (i32, i32) = (14, 3);

/// The layer and the half length of the upper yard of a mast (R567).
/// APPROX.
const UPPER_YARD: (i32, i32) = (19, 2);

/// The two columns of the hatch that leads into the hold (R567). APPROX.
const HATCH_X: [i32; 2] = [MID + 2, MID + 3];

/// The first and the last row of the hatch (R567). APPROX. The steps
/// under it rise toward the first row.
const HATCH_Z: (i32, i32) = (12, 15);

/// The cell of the chest, on the floor of the hold near the stern
/// (R567). APPROX: the spec puts the Elytra in a frame on the ship
/// [L1410] and names no cell.
pub(crate) const CHEST: (i32, i32, i32) = (MID, HOLD + 1, 23);

/// The cells of the End Rods, the lamps of the ship (R567). APPROX: two
/// on the masts, four on the ends of the lower yards, one on the bow, two
/// on the stern, four in the hold and two beside the chest.
const RODS: [(i32, i32, i32); 15] = [
  (MID, HEIGHT - 1, MAST_ROWS[0]),
  (MID, HEIGHT - 1, MAST_ROWS[1]),
  (MID - LOWER_YARD.1, LOWER_YARD.0 + 1, MAST_ROWS[0]),
  (MID + LOWER_YARD.1, LOWER_YARD.0 + 1, MAST_ROWS[0]),
  (MID - LOWER_YARD.1, LOWER_YARD.0 + 1, MAST_ROWS[1]),
  (MID + LOWER_YARD.1, LOWER_YARD.0 + 1, MAST_ROWS[1]),
  (MID, DECK + 2, 0),
  (MID - 3, DECK + 2, LENGTH - 1),
  (MID + 3, DECK + 2, LENGTH - 1),
  (MID - 4, HOLD + 1, 7),
  (MID + 4, HOLD + 1, 7),
  (MID - 4, HOLD + 1, 21),
  (MID + 4, HOLD + 1, 21),
  (MID - 2, HOLD + 1, CHEST.2),
  (MID + 2, HOLD + 1, CHEST.2),
];

/// The Purpur Block of the hull (R567).
const PURPUR: BlockKind = BlockKind::Rock(RockKind::PurpurBlock);

/// The Purpur Pillar of the masts, whose default axis is upright (R567).
const PILLAR: BlockKind = BlockKind::Rock(RockKind::PurpurPillar);

/// The End Stone Bricks of the decks, the steps and the pier (R567).
const BRICKS: BlockKind = BlockKind::Rock(RockKind::EndStoneBricks);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The half width of the deck at row `z`, in blocks (R567).
///
/// APPROX: the deck is full width amidships, narrows to three blocks at
/// the bow and to seven at the stern.
fn half_width(z: i32) -> i32 {
  (WIDTH / 2).min(z + 1).min(LENGTH + 2 - z)
}

/// Whether the hull holds the cell (R567).
///
/// The hull runs from the keel up to the deck. Under the hold floor each
/// layer is one block narrower on every side than the layer above it, so
/// the keel is the narrowest layer (APPROX).
fn in_hull(x: i32, y: i32, z: i32) -> bool {
  if !(0..LENGTH).contains(&z) || !(0..=DECK).contains(&y) {
    return false;
  }
  let half = half_width(z) - (HOLD - y).max(0);
  half >= 0 && (x - MID).abs() <= half
}

/// Whether the column lies in the outline of the deck (R567).
fn on_deck(x: i32, z: i32) -> bool {
  in_hull(x, DECK, z)
}

/// Whether the column lies in the outline of the deck and not on its rim
/// (R567).
fn inside_rim(x: i32, z: i32) -> bool {
  on_deck(x, z)
    && on_deck(x - 1, z)
    && on_deck(x + 1, z)
    && on_deck(x, z - 1)
    && on_deck(x, z + 1)
}

/// Whether the column lies in the three rows of the pier (R567).
fn in_pier_rows(z: i32) -> bool {
  (z - PIER_Z).abs() <= 1
}

/// The block of a mast or of one of its yards, or `None` away from them
/// (R567).
fn rigging(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if !MAST_ROWS.contains(&z) {
    return None;
  }
  if x == MID && (HOLD + 1..=MAST_TOP).contains(&y) {
    return Some(PILLAR);
  }
  let reach = (x - MID).abs();
  let lower = y == LOWER_YARD.0 && reach <= LOWER_YARD.1;
  let upper = y == UPPER_YARD.0 && reach <= UPPER_YARD.1;
  (lower || upper).then_some(PURPUR)
}

/// The block of the pier, or `None` away from it (R567).
///
/// The pier is three blocks wide and replaces the top layer of the island
/// from its centre column to the hull. The cells above it are air, so the
/// way is open whatever the terrain put there.
fn pier(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if !(0..PIER).contains(&x) || !in_pier_rows(z) {
    return None;
  }
  if y == DECK {
    return Some(if z == PIER_Z { BRICKS } else { PURPUR });
  }
  (DECK + 1..=DECK + CLEAR)
    .contains(&y)
    .then_some(BlockKind::Air)
}

/// The block of the hull, of its decks and of the air it keeps open, or
/// `None` outside the hull (R567).
fn hull(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if (DECK + 1..=DECK + CLEAR).contains(&y) {
    return above_deck(x, y, z);
  }
  if !in_hull(x, y, z) {
    return None;
  }
  let inner = inside_rim(x, z);
  let hatch = HATCH_X.contains(&x) && (HATCH_Z.0..=HATCH_Z.1).contains(&z);
  if y == DECK {
    if hatch {
      return Some(BlockKind::Air);
    }
    return Some(if inner { BRICKS } else { PURPUR });
  }
  if y > HOLD {
    if !inner {
      return Some(PURPUR);
    }
    // The steps under the hatch: one block lower with each row, down to
    // the floor under the last row.
    let step = hatch && y <= HOLD + (HATCH_Z.1 - z);
    return Some(if step { BRICKS } else { BlockKind::Air });
  }
  if y == HOLD && inner {
    let dais = (x - MID).abs() <= 2 && (z - CHEST.2).abs() <= 1;
    return Some(if dais { BlockKind::Obsidian } else { BRICKS });
  }
  Some(PURPUR)
}

/// The block of a cell in the open layers above the deck: the rail on
/// the rim, with a gap where the pier comes aboard, and air inside it
/// (R567).
fn above_deck(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if !on_deck(x, z) {
    return None;
  }
  let gate = x == PIER && in_pier_rows(z);
  let rail = y == DECK + 1 && !inside_rim(x, z) && !gate;
  Some(if rail { PURPUR } else { BlockKind::Air })
}

/// The block of a cell of the box from its local `x`, `y` and `z`, or
/// `None` to leave the cell as the terrain has it (R567).
///
/// The chest and the lamps come first, then the masts, the pier and the
/// hull. An air cell is written too, so the hold, the deck and the pier
/// stay open where another island reaches into the box.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if (x, y, z) == CHEST {
    return Some(BlockKind::Chest);
  }
  if RODS.contains(&(x, y, z)) {
    return Some(BlockKind::EndRod);
  }
  rigging(x, y, z)
    .or_else(|| pier(x, y, z))
    .or_else(|| hull(x, y, z))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Every cell of the box with the block it takes.
  fn cells() -> Vec<((i32, i32, i32), BlockKind)> {
    let [w, h, d] = SIZE;
    let mut out = Vec::new();
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if let Some(kind) = cell(x, y, z) {
            out.push(((x, y, z), kind));
          }
        }
      }
    }
    out
  }

  /// Whether a walker can stand in the cell: air at the feet and at the
  /// head, on a block that is not air.
  fn can_stand(x: i32, y: i32, z: i32) -> bool {
    let air = Some(BlockKind::Air);
    let floor = cell(x, y - 1, z);
    cell(x, y, z) == air
      && cell(x, y + 1, z) == air
      && floor.is_some()
      && floor != air
  }

  #[test]
  fn r567_the_ship_is_13_wide_24_high_and_29_long() {
    assert_eq!(SIZE, [39, 24, 29], "the pier of 26 and the ship [L1410]");
    // The lowest and the highest cell of the ship on each axis, the pier
    // left out.
    let mut lo = [i32::MAX; 3];
    let mut hi = [i32::MIN; 3];
    for ((x, y, z), _) in cells() {
      if x < PIER {
        continue;
      }
      for (axis, v) in [x, y, z].into_iter().enumerate() {
        lo[axis] = lo[axis].min(v);
        hi[axis] = hi[axis].max(v);
      }
    }
    let span = [0, 1, 2].map(|axis| hi[axis] - lo[axis] + 1);
    assert_eq!(span, [13, 24, 29], "width, height and length [L1410]");
  }

  #[test]
  fn r567_no_cell_lies_outside_the_box() {
    let [w, h, d] = SIZE;
    for y in -2..h + 2 {
      for z in -2..d + 2 {
        for x in -2..w + 2 {
          let inside = (0..w).contains(&x)
            && (0..h).contains(&y)
            && (0..d).contains(&z);
          if !inside {
            assert_eq!(cell(x, y, z), None, "a cell at {x} {y} {z}");
          }
        }
      }
    }
  }

  #[test]
  fn r567_the_ship_is_built_from_the_blocks_of_the_end() {
    let allowed = [
      BlockKind::Air,
      PURPUR,
      PILLAR,
      BRICKS,
      BlockKind::Obsidian,
      BlockKind::EndRod,
      BlockKind::Chest,
    ];
    for (at, kind) in cells() {
      assert!(allowed.contains(&kind), "{kind:?} at {at:?}");
    }
  }

  #[test]
  fn r567_the_hold_has_one_chest_on_a_dais_of_obsidian() {
    let chests: Vec<(i32, i32, i32)> = cells()
      .into_iter()
      .filter(|&(_, kind)| kind == BlockKind::Chest)
      .map(|(at, _)| at)
      .collect();
    assert_eq!(chests, [CHEST], "one chest, in the hold");
    let (x, y, z) = CHEST;
    assert!(y < DECK, "the chest lies under the deck");
    assert_eq!(cell(x, y - 1, z), Some(BlockKind::Obsidian));
    assert_eq!(cell(x, y + 1, z), Some(BlockKind::Air), "the lid opens");
    assert!(can_stand(x, y, z - 1), "a walker reaches the chest");
    assert_eq!(cell(x, DECK, z), Some(BRICKS), "the deck covers it");
  }

  #[test]
  fn r567_the_hull_is_closed_round_the_hold() {
    // Every air cell of the hold has a block or air of the hold on each
    // side, so the hold opens only through the hatch.
    for y in HOLD + 1..DECK {
      for z in 0..LENGTH {
        for x in PIER..PIER + WIDTH {
          if cell(x, y, z) != Some(BlockKind::Air) {
            continue;
          }
          for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let side = cell(x + dx, y, z + dz);
            assert!(side.is_some(), "the hold leaks at {x} {y} {z}");
          }
          assert!(cell(x, HOLD, z).is_some(), "no floor at {x} {z}");
        }
      }
    }
  }

  #[test]
  fn r567_steps_lead_from_the_deck_down_into_the_hold() {
    let (first, last) = HATCH_Z;
    for x in HATCH_X {
      // On the deck before the hatch, then one layer down with each row.
      assert!(can_stand(x, DECK + 1, first - 1), "the deck at {x}");
      for (i, z) in (first..=last).enumerate() {
        let feet = DECK - i32::try_from(i).expect("four rows");
        assert_eq!(cell(x, DECK, z), Some(BlockKind::Air), "the hatch");
        assert!(can_stand(x, feet, z), "the step at {x} {feet} {z}");
      }
      assert_eq!(DECK - (last - first), HOLD + 1, "the last is the floor");
      assert!(can_stand(x, HOLD + 1, last + 1), "the hold at {x}");
    }
  }

  #[test]
  fn r567_the_pier_runs_level_from_the_island_onto_the_deck() {
    for x in 0..PIER {
      for z in PIER_Z - 1..=PIER_Z + 1 {
        assert!(can_stand(x, DECK + 1, z), "the pier at {x} {z}");
        assert_eq!(cell(x, DECK + CLEAR, z), Some(BlockKind::Air));
      }
      assert_eq!(cell(x, DECK, PIER_Z - 2), None, "three blocks wide");
      assert_eq!(cell(x, DECK - 1, PIER_Z), None, "one block thick");
    }
    // The rail has a gap where the pier comes aboard, and stands beside
    // it.
    for z in PIER_Z - 1..=PIER_Z + 1 {
      assert!(can_stand(PIER, DECK + 1, z), "the gap at {z}");
      assert!(can_stand(PIER + 1, DECK + 1, z), "the deck at {z}");
    }
    assert_eq!(cell(PIER, DECK + 1, PIER_Z - 2), Some(PURPUR));
    assert_eq!(cell(PIER, DECK + 1, PIER_Z + 2), Some(PURPUR));
  }

  #[test]
  fn r567_two_masts_rise_from_the_hold_to_their_lamps() {
    for z in MAST_ROWS {
      for y in HOLD + 1..=MAST_TOP {
        assert_eq!(cell(MID, y, z), Some(PILLAR), "the mast at {y} {z}");
      }
      assert_eq!(cell(MID, HEIGHT - 1, z), Some(BlockKind::EndRod));
      assert_eq!(cell(MID + 3, LOWER_YARD.0, z), Some(PURPUR));
      assert_eq!(cell(MID + 4, LOWER_YARD.0, z), None);
      assert_eq!(cell(MID - 2, UPPER_YARD.0, z), Some(PURPUR));
      assert_eq!(cell(MID - 3, UPPER_YARD.0, z), None);
    }
  }

  #[test]
  fn r567_every_lamp_stands_on_a_block() {
    let rods: Vec<(i32, i32, i32)> = cells()
      .into_iter()
      .filter(|&(_, kind)| kind == BlockKind::EndRod)
      .map(|(at, _)| at)
      .collect();
    assert_eq!(rods.len(), 15);
    for (x, y, z) in rods {
      let under = cell(x, y - 1, z);
      assert!(
        under.is_some() && under != Some(BlockKind::Air),
        "the lamp at {x} {y} {z} hangs in the air"
      );
    }
  }

  #[test]
  fn r567_the_keel_is_the_narrowest_layer_of_the_hull() {
    assert_eq!(cell(MID, 0, 14), Some(PURPUR), "the keel amidships");
    assert_eq!(cell(MID - 3, 0, 14), Some(PURPUR));
    assert_eq!(cell(MID - 4, 0, 14), None, "seven wide at the keel");
    assert_eq!(cell(MID - 6, HOLD, 14), Some(PURPUR), "the full width");
    assert_eq!(cell(MID - 7, HOLD, 14), None);
    assert_eq!(cell(MID, DECK, 0), Some(PURPUR), "the bow");
    assert_eq!(cell(MID + 2, DECK, 0), None, "three wide at the bow");
    assert_eq!(cell(MID + 3, DECK, LENGTH - 1), Some(PURPUR));
    assert_eq!(cell(MID + 4, DECK, LENGTH - 1), None, "seven at the stern");
  }
}
