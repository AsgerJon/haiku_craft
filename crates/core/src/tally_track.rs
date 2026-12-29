//! TallyTrack: the parts of a gate before the challenge rooms that move, and
//! where they are at each tick (docs/challenge_gates_design.md, 5; R695).
//!
//! The tables are those of the design, one value a tick, already eased, with
//! straight lines between them. All of them are our own (APPROX): they were
//! set by eye in films of the design.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{tally_of, TallyMove, TALLY_LEAD};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The door of gate 1 as it opens, in degrees: it sticks, gives way, flies
/// open into its chain and shakes there (APPROX, R695).
const DOOR_OPENS: [f32; 16] = [
  0.0, 7.0, 4.0, 8.0, 5.0, 7.0, 10.0, 26.0, 50.0, 75.0, 93.0, 100.0, 95.0,
  91.0, 93.0, 92.0,
];

/// How far the door of gate 1 leans as it opens, in degrees (APPROX, R695).
const SAG_OPENS: [f32; 16] = [
  0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 0.9, 1.6, 1.1, 1.5, 1.4,
  1.4,
];

/// The two leaves of gate 2 as it opens, in degrees (APPROX, R695).
const LEAVES_OPEN: [f32; 14] = [
  0.0, 1.0, 4.0, 10.0, 19.0, 30.0, 42.0, 54.0, 65.0, 74.0, 81.0, 86.0, 89.0,
  90.0,
];

/// The sword of gate 3 as it opens, in texels up (APPROX, R695).
const SWORD_OPENS: [f32; 16] = [
  0.0, 2.0, 10.0, 28.0, 54.0, 78.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0,
  96.0, 96.0, 96.0,
];

/// Each leaf of gate 3 as it opens, in texels to its side (APPROX, R695).
const BRONZE_OPENS: [f32; 16] = [
  0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 4.0, 9.0, 16.0, 23.0, 30.0, 36.0, 41.0, 45.0,
  47.0, 48.0,
];

/// The two panels in the middle of gate 4 as it opens, in texels down
/// (APPROX, R695).
const MIDDLE_OPENS: [f32; 17] = [
  0.0, 2.0, 8.0, 20.0, 36.0, 54.0, 72.0, 90.0, 106.0, 118.0, 126.0, 128.0,
  128.0, 128.0, 128.0, 128.0, 128.0,
];

/// The two panels at the sides of gate 4 as it opens, in texels down
/// (APPROX, R695).
const SIDES_OPEN: [f32; 17] = [
  0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 8.0, 20.0, 36.0, 54.0, 72.0, 90.0, 106.0,
  118.0, 126.0, 128.0, 128.0,
];

/// Each half of gate 5 as it opens, in texels away from the cut (APPROX,
/// R695).
const CUT_OPENS: [f32; 17] = [
  0.0, 1.5, 2.5, 3.0, 3.0, 4.0, 8.0, 15.0, 24.0, 34.0, 45.0, 56.0, 66.0,
  74.0, 80.0, 83.0, 84.0,
];

/// The sheet of light in the cut of gate 5 as it opens, as a part of the
/// gap: it fills it at first, and is gone when the gate is half open
/// (APPROX, R695).
const SHEET_OPENS: [f32; 10] =
  [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.72, 0.3, 0.08, 0.0];

/// The door of gate 1 as it slams: it springs back twice (APPROX, R695).
const DOOR_SLAMS: [f32; 10] =
  [92.0, 84.0, 64.0, 36.0, 6.0, 0.0, 5.0, 0.0, 2.0, 0.0];

/// How far the door of gate 1 leans as it slams (APPROX, R695).
const SAG_SLAMS: [f32; 10] =
  [1.4, 1.2, 0.9, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

/// The two leaves of gate 2 as it slams (APPROX, R695).
const LEAVES_SLAM: [f32; 7] = [90.0, 80.0, 62.0, 40.0, 18.0, 4.0, 0.0];

/// The sword of gate 3 as it slams: it falls when the leaves have met, and
/// that is the bar of this gate (APPROX, R695).
const SWORD_SLAMS: [f32; 10] =
  [96.0, 96.0, 96.0, 96.0, 96.0, 80.0, 40.0, 0.0, 3.0, 0.0];

/// Each leaf of gate 3 as it slams (APPROX, R695).
const BRONZE_SLAMS: [f32; 10] =
  [48.0, 44.0, 35.0, 22.0, 9.0, 1.0, 0.0, 0.0, 0.0, 0.0];

/// The two panels in the middle of gate 4 as it slams (APPROX, R695).
const MIDDLE_SLAMS: [f32; 9] =
  [128.0, 128.0, 118.0, 92.0, 58.0, 26.0, 6.0, 0.0, 0.0];

/// The two panels at the sides of gate 4 as it slams (APPROX, R695).
const SIDES_SLAM: [f32; 9] =
  [128.0, 116.0, 88.0, 54.0, 22.0, 4.0, 0.0, 0.0, 0.0];

/// Each half of gate 5 as it slams (APPROX, R695).
const CUT_SLAMS: [f32; 8] = [84.0, 74.0, 56.0, 34.0, 15.0, 4.0, 0.0, 0.0];

/// The sheet of light in the cut of gate 5 as it slams (APPROX, R695). The
/// design has no table for it: these are the values that the sheet has in
/// `SHEET_OPENS` at the ticks at which the gap is as wide, as in the films.
const SHEET_SLAMS: [f32; 8] = [0.0, 0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0];

/// The plank of gate 1 as it falls across, in degrees from level, from the
/// last tick of the slam on (APPROX, R695).
const PLANK_FALLS: [f32; 8] = [90.0, 87.0, 76.0, 54.0, 22.0, 0.0, 7.0, 0.0];

/// The plank of gate 1 as it rises after a fight (APPROX, R695).
const PLANK_LIFTS: [f32; 7] = [0.0, 9.0, 28.0, 52.0, 74.0, 87.0, 90.0];

/// The drawbar of gate 2 as it comes out of the wall, in texels that it
/// still lies out of its irons, from the last tick of the slam on (APPROX,
/// R695).
const DRAWBAR_COMES: [f32; 6] = [104.0, 82.0, 50.0, 18.0, 0.0, 0.0];

/// The drawbar of gate 2 as it goes back after a fight (APPROX, R695).
const DRAWBAR_GOES: [f32; 5] = [0.0, 10.0, 38.0, 76.0, 104.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A part of a tally gate that moves (R695). A texel is a 32nd of a block,
/// and 0 is where the part stands while the gate is shut, but for `Bar` and
/// `Sheet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TallyTrack {
  /// The leaves, which every gate has. Gate 1: the degrees by which its door
  /// has swung out of the arena. Gate 2: those of both leaves. Gate 3: the
  /// texels that each leaf has gone to its side. Gate 4: the texels that the
  /// two panels in the middle have sunk. Gate 5: the texels that each half
  /// has gone from the cut.
  Leaf,
  /// The texels that the two panels at the sides of gate 4 have sunk.
  Side,
  /// The degrees by which the open door of gate 1 leans in its plane.
  Sag,
  /// The texels that the sword of gate 3 is drawn up, which is its bolt.
  Bolt,
  /// The bar, which gates 1 and 2 have for themselves. Gate 1: the degrees
  /// of the plank from level, 0 across and 90 at rest. Gate 2: the texels
  /// that the drawbar is out of its irons, 0 across and 104 at rest.
  Bar,
  /// How much of the gap in gate 5 the sheet of light fills, from 0 to 1.
  Sheet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Where `track` of gate `level` is `tick` ticks into `moves`, in the
/// measure that `TallyTrack` gives for it. Between two ticks it goes in a
/// straight line; before its first tick and after its last one it rests
/// (R695).
///
/// # Panics
///
/// When there is no gate `level`, when that gate has no such part (`Side`
/// belongs to 4, `Sag` to 1, `Bolt` to 3, `Bar` to 1 and 2, `Sheet` to 5),
/// or when `tick` is not finite.
pub fn tally_track(
  level: u8,
  moves: TallyMove,
  track: TallyTrack,
  tick: f32,
) -> f32 {
  if track == TallyTrack::Bar {
    return bar_at(level, moves, tick);
  }
  let open = opening(level, track);
  match moves {
    TallyMove::Shut | TallyMove::Barred => open[0],
    TallyMove::Open => rest_of(open),
    TallyMove::Opening => value_at(open, tick),
    TallyMove::Closing => {
      let whole = tally_ticks(level, TallyMove::Opening) as f32;
      value_at(open, whole - tick / 2.0)
    }
    TallyMove::Slam => value_at(slam(level, track), tick),
    TallyMove::Won => {
      value_at(open, tick - tally_of(TALLY_LEAD, level) as f32)
    }
  }
}

/// How many ticks `moves` of gate `level` takes until all of it rests: 0 for
/// a gate that rests already (R695). The slam has the coming of the bar with
/// it, and `Won` the ticks before the gate begins to open.
///
/// # Panics
///
/// When there is no gate `level`.
pub fn tally_ticks(level: u8, moves: TallyMove) -> u32 {
  let opens = last_tick(opening(level, TallyTrack::Leaf));
  match moves {
    TallyMove::Shut | TallyMove::Open | TallyMove::Barred => 0,
    TallyMove::Opening => opens,
    TallyMove::Closing => 2 * opens,
    TallyMove::Slam => {
      let met = last_tick(slam(level, TallyTrack::Leaf));
      met + bar_of(level).map_or(0, |(comes, _)| last_tick(comes))
    }
    TallyMove::Won => tally_of(TALLY_LEAD, level) + opens,
  }
}

/// Where the bar of gate `level` is `tick` ticks into `moves`: across while
/// a fight runs, and out of the way at any other time (R695).
///
/// # Panics
///
/// When gate `level` has no bar of its own, or `tick` is not finite.
fn bar_at(level: u8, moves: TallyMove, tick: f32) -> f32 {
  let Some((comes, goes)) = bar_of(level) else {
    panic!("gate {level} has no bar of its own");
  };
  match moves {
    TallyMove::Slam => {
      let met = last_tick(slam(level, TallyTrack::Leaf)) as f32;
      value_at(comes, tick - met)
    }
    TallyMove::Barred => rest_of(comes),
    TallyMove::Won => value_at(goes, tick),
    TallyMove::Shut
    | TallyMove::Open
    | TallyMove::Opening
    | TallyMove::Closing => rest_of(goes),
  }
}

/// The table of the bar of gate `level` as it comes across, and that as it
/// goes, or `None` for a gate that is barred by its leaves or its sword.
fn bar_of(level: u8) -> Option<(&'static [f32], &'static [f32])> {
  match level {
    1 => Some((&PLANK_FALLS, &PLANK_LIFTS)),
    2 => Some((&DRAWBAR_COMES, &DRAWBAR_GOES)),
    _ => None,
  }
}

/// The table of `track` as gate `level` opens.
///
/// # Panics
///
/// When there is no such gate, or it has no such part.
fn opening(level: u8, track: TallyTrack) -> &'static [f32] {
  match (level, track) {
    (1, TallyTrack::Leaf) => &DOOR_OPENS,
    (1, TallyTrack::Sag) => &SAG_OPENS,
    (2, TallyTrack::Leaf) => &LEAVES_OPEN,
    (3, TallyTrack::Leaf) => &BRONZE_OPENS,
    (3, TallyTrack::Bolt) => &SWORD_OPENS,
    (4, TallyTrack::Leaf) => &MIDDLE_OPENS,
    (4, TallyTrack::Side) => &SIDES_OPEN,
    (5, TallyTrack::Leaf) => &CUT_OPENS,
    (5, TallyTrack::Sheet) => &SHEET_OPENS,
    _ => panic!("no gate {level} with a {track:?}"),
  }
}

/// The table of `track` as gate `level` slams.
///
/// # Panics
///
/// When there is no such gate, or it has no such part.
fn slam(level: u8, track: TallyTrack) -> &'static [f32] {
  match (level, track) {
    (1, TallyTrack::Leaf) => &DOOR_SLAMS,
    (1, TallyTrack::Sag) => &SAG_SLAMS,
    (2, TallyTrack::Leaf) => &LEAVES_SLAM,
    (3, TallyTrack::Leaf) => &BRONZE_SLAMS,
    (3, TallyTrack::Bolt) => &SWORD_SLAMS,
    (4, TallyTrack::Leaf) => &MIDDLE_SLAMS,
    (4, TallyTrack::Side) => &SIDES_SLAM,
    (5, TallyTrack::Leaf) => &CUT_SLAMS,
    (5, TallyTrack::Sheet) => &SHEET_SLAMS,
    _ => panic!("no gate {level} with a {track:?}"),
  }
}

/// The value of `table` at `tick`, in a straight line between two ticks. It
/// has its first value before tick 0, and its last one after the end.
///
/// # Panics
///
/// When `tick` is not finite.
fn value_at(table: &[f32], tick: f32) -> f32 {
  assert!(tick.is_finite(), "a gate at the tick {tick}");
  let last = table.len() - 1;
  let tick = tick.clamp(0.0, last as f32);
  let low = tick.floor() as usize;
  let next = (low + 1).min(last);
  table[low] + (table[next] - table[low]) * (tick - low as f32)
}

/// The last value of `table`, where the part rests.
fn rest_of(table: &[f32]) -> f32 {
  table[table.len() - 1]
}

/// The tick of the last value of `table`.
fn last_tick(table: &[f32]) -> u32 {
  table.len() as u32 - 1
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{TALLY_FREE, TALLY_MEET};

  /// Every part that moves, with its gate.
  const PARTS: [(u8, TallyTrack); 11] = [
    (1, TallyTrack::Leaf),
    (1, TallyTrack::Sag),
    (1, TallyTrack::Bar),
    (2, TallyTrack::Leaf),
    (2, TallyTrack::Bar),
    (3, TallyTrack::Leaf),
    (3, TallyTrack::Bolt),
    (4, TallyTrack::Leaf),
    (4, TallyTrack::Side),
    (5, TallyTrack::Leaf),
    (5, TallyTrack::Sheet),
  ];

  #[test]
  fn r695_every_movement_begins_and_ends_where_the_gate_rests() {
    for (level, track) in PARTS {
      let at = |moves, tick| tally_track(level, moves, track, tick);
      let ends = |moves| at(moves, tally_ticks(level, moves) as f32);
      let shut = at(TallyMove::Shut, 0.0);
      let open = at(TallyMove::Open, 0.0);
      let barred = at(TallyMove::Barred, 0.0);
      for (moves, from, to) in [
        (TallyMove::Opening, shut, open),
        (TallyMove::Closing, open, shut),
        (TallyMove::Slam, open, barred),
        (TallyMove::Won, barred, open),
      ] {
        let name = format!("gate {level}, {track:?}, {moves:?}");
        assert_eq!(at(moves, 0.0), from, "{name}");
        assert_eq!(at(moves, -3.0), from, "{name}: before it");
        assert_eq!(ends(moves), to, "{name}");
        assert_eq!(at(moves, 1.0e6), to, "{name}: long after it");
      }
      // Only what bars a gate tells one that is barred from one that is
      // shut.
      let bar = track == TallyTrack::Bar;
      assert_eq!(shut != barred, bar, "gate {level}, {track:?}");
      assert_eq!(shut != open, !bar, "gate {level}, {track:?}");
    }
  }

  #[test]
  fn r695_the_plank_is_across_at_tick_14_and_the_drawbar_at_10() {
    for (level, met, across) in [(1, 9, 14), (2, 6, 10)] {
      let bar = |tick: u32| {
        let slam = TallyMove::Slam;
        tally_track(level, slam, TallyTrack::Bar, tick as f32)
      };
      for tick in 0..=met {
        assert_eq!(bar(tick), bar(0), "gate {level}: it waits");
      }
      for tick in met + 1..across {
        let way = 0.0..bar(tick - 1);
        assert!(bar(tick) > 0.0 && way.contains(&bar(tick)), "{tick}");
      }
      assert_eq!(bar(across), 0.0, "gate {level}");
    }
    for level in 3..=5 {
      let slam = tally_ticks(level, TallyMove::Slam);
      let table = super::slam(level, TallyTrack::Leaf);
      assert_eq!(slam, last_tick(table), "gate {level} has no other bar");
    }
  }

  #[test]
  fn r695_the_leaves_have_met_at_the_tick_of_the_red() {
    for level in 1..=5 {
      let leaf = |tick: u32| {
        let slam = TallyMove::Slam;
        tally_track(level, slam, TallyTrack::Leaf, tick as f32)
      };
      let met = tally_of(TALLY_MEET, level);
      // The leaves of gate 3 lack a texel there.
      assert!(leaf(met) <= 1.0, "gate {level}: {}", leaf(met));
      assert!(leaf(met - 1) > 1.0, "gate {level}: {}", leaf(met - 1));
      assert!(met < tally_ticks(level, TallyMove::Slam), "gate {level}");
    }
    let sword = |tick| {
      tally_track(3, TallyMove::Slam, TallyTrack::Bolt, tick)
    };
    assert_eq!((sword(4.0), sword(7.0)), (96.0, 0.0), "the bar of gate 3");
  }

  #[test]
  fn r695_a_gate_shuts_softly_on_its_way_back_at_half_the_pace() {
    for (level, track) in PARTS {
      let ticks = tally_ticks(level, TallyMove::Opening);
      let closes = tally_ticks(level, TallyMove::Closing);
      assert_eq!(closes, 2 * ticks);
      for tick in 0..=closes {
        let back = ticks as f32 - tick as f32 / 2.0;
        let now = tally_track(level, TallyMove::Closing, track, tick as f32);
        let then = tally_track(level, TallyMove::Opening, track, back);
        assert_eq!(now, then, "gate {level}, {track:?}, tick {tick}");
      }
    }
  }

  #[test]
  fn r695_after_a_fight_the_gate_opens_when_the_bar_is_on_its_way() {
    for (level, track) in PARTS {
      if track == TallyTrack::Bar {
        continue;
      }
      let lead = tally_of(TALLY_LEAD, level);
      let free = tally_of(TALLY_FREE, level);
      for tick in 0..=free {
        let own = tally_track(level, TallyMove::Opening, track, tick as f32);
        let after = (lead + tick) as f32;
        let won = tally_track(level, TallyMove::Won, track, after);
        assert_eq!(won, own, "gate {level}, {track:?}, tick {tick}");
      }
    }
    // As the leaves begin to move, the plank is more than half up and the
    // drawbar is back in the wall.
    let plank = tally_track(1, TallyMove::Won, TallyTrack::Bar, 3.0);
    let drawbar = tally_track(2, TallyMove::Won, TallyTrack::Bar, 4.0);
    assert_eq!((plank, drawbar), (52.0, 104.0));
  }

  #[test]
  fn r695_between_two_ticks_a_part_goes_in_a_straight_line() {
    let door = |tick| {
      tally_track(1, TallyMove::Opening, TallyTrack::Leaf, tick)
    };
    assert_eq!((door(7.0), door(7.5), door(8.0)), (26.0, 38.0, 50.0));
    let cut = |tick| tally_track(5, TallyMove::Slam, TallyTrack::Leaf, tick);
    assert_eq!((cut(1.0), cut(1.5), cut(2.0)), (74.0, 65.0, 56.0));
  }

  #[test]
  fn r695_the_sheet_of_light_goes_by_the_gap_that_it_stands_in() {
    // What the films of the design did: the value that the sheet has in the
    // opening at the tick at which the gap is as wide.
    for (tick, gap) in CUT_SLAMS.into_iter().enumerate() {
      let at = CUT_OPENS.iter().position(|way| *way >= gap);
      let tick_of_gap = at.expect("the opening is as wide") as f32;
      let want = value_at(&SHEET_OPENS, tick_of_gap);
      assert_eq!(SHEET_SLAMS[tick], want, "tick {tick}, gap {gap}");
    }
  }

  #[test]
  #[should_panic(expected = "no gate 2 with a Bolt")]
  fn r695_a_part_that_a_gate_has_not_got_is_a_mistake() {
    tally_track(2, TallyMove::Open, TallyTrack::Bolt, 0.0);
  }

  #[test]
  #[should_panic(expected = "gate 4 has no bar of its own")]
  fn r695_the_flood_has_no_bar() {
    tally_track(4, TallyMove::Slam, TallyTrack::Bar, 0.0);
  }
}
