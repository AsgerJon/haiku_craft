//! TallySight: what the renderer must know of a gate before the challenge
//! rooms, and the measures of these gates (docs/challenge_gates_design.md,
//! 9 and 11; R695).
//!
//! A tally gate is twelve cells of `BlockKind::TallyGate`, three wide and
//! four high, in one of the openings of an arena. Its level, from 1 to 5, is
//! the number of its marks. The art counts in texels, 32 to a block, from
//! the left top corner of the opening as one sees it who is about to go into
//! the arena: so x grows towards `arena.rotate_cw()`, and the wall is as
//! thick as a block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  tally_track, Axis, BlockPos, Direction, Rgb, TallyLight, TallyMove,
  TallyTrack,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// What the owner may want to change first stands side by side here, one
// value for each gate from 1 to 5 where there are five (`tally_of` picks
// one). All of them are our own (APPROX, R695). The way of the leaves is in
// tally_track.rs, and the colours of the gates lie with their art.

/// How many levels there are, and so how many kinds of gates.
pub const TALLY_LEVELS: usize = 5;

/// How near somebody comes to a gate before it opens, in blocks: straight
/// over the floor, from his body to the box of the opening (APPROX, R695).
/// The leaves of gates 1 and 2 swing towards him, so they go first.
pub const TALLY_NEAR: [f64; TALLY_LEVELS] = [6.0, 6.0, 4.5, 4.5, 4.5];

/// How far over and under the gate he may be and still call it, in blocks
/// (APPROX, R695).
pub const TALLY_LEVEL: f64 = 1.0;

/// The ticks for which a gate stays open after the last call, and after a
/// fight that was lost (APPROX, R695): 2 seconds.
pub const TALLY_LINGER: u32 = 40;

/// The ticks from the beginning of one stroke to that of the next, as a gate
/// counts itself (APPROX, R695). A stroke fills from the floor up in one
/// tick less.
pub const TALLY_COUNT_STEP: [u32; TALLY_LEVELS] = [5, 5, 4, 3, 3];

/// The ticks in which the rest of the gate wakes when its strokes are lit
/// (APPROX, R695).
pub const TALLY_AFTER: u32 = 8;

/// The tick of the opening at which a body may pass, and the cells of the
/// gate become open (APPROX, R695). As it shuts softly they turn solid when
/// the opening, read backwards, comes below it.
pub const TALLY_FREE: [u32; TALLY_LEVELS] = [8, 7, 10, 10, 12];

/// The tick of the slam at which the leaves have met, and the marks turn red
/// (APPROX, R695).
pub const TALLY_MEET: [u32; TALLY_LEVELS] = [5, 6, 5, 7, 6];

/// The ticks from the end of a fight to the opening of the gate: the bar
/// lifts first (APPROX, R695).
pub const TALLY_LEAD: [u32; TALLY_LEVELS] = [3, 4, 2, 2, 2];

/// The first and the last tick after a win in which the marks are white
/// (APPROX, R695).
pub const TALLY_FLASH: (u32, u32) = (1, 3);

/// The ticks for which one picture of the fire and of the water stays
/// (APPROX, R695).
pub const TALLY_PICTURE_TICKS: u32 = 4;

/// The light of the skirts round the strokes of a gate that is awake, from 0
/// to 1 (APPROX, R695).
pub const TALLY_HALO: [f32; TALLY_LEVELS] = [0.03, 0.16, 0.16, 0.18, 0.15];

/// The same while a fight runs (APPROX, R695).
pub const TALLY_HALO_WAVE: [f32; TALLY_LEVELS] =
  [0.14, 0.16, 0.16, 0.18, 0.15];

/// The same while the gate sleeps (APPROX, R695): chalk does not shine.
pub const TALLY_HALO_REST: [f32; TALLY_LEVELS] =
  [0.0, 0.05, 0.05, 0.05, 0.05];

/// The colour of the skirts, asleep and awake (APPROX, R695).
pub const TALLY_HALO_INK: [Rgb; TALLY_LEVELS] = [
  Rgb::from_hex(0x96_8C_78),
  Rgb::from_hex(0xFF_BE_5A),
  Rgb::from_hex(0x78_FF_A0),
  Rgb::from_hex(0x5A_D7_FF),
  Rgb::from_hex(0xFF_96_30),
];

/// The colour of the skirts while a fight runs, the same for all five
/// (APPROX, R695).
pub const TALLY_HALO_RED: Rgb = Rgb::from_hex(0xFF_3C_1C);

/// How far the skirt of a stroke reaches, in texels (APPROX, R695).
pub const TALLY_SKIRT: f64 = 13.0;

/// How far the light of a gate lies on the floor before it, in blocks
/// (APPROX, R695).
pub const TALLY_FLOOR: f64 = 2.25;

/// The blocks within which a gate is drawn with its edges (APPROX, R695).
pub const TALLY_WHOLE: f64 = 24.0;

/// The blocks within which a gate is drawn at all (APPROX, R695).
pub const TALLY_FAR: f64 = 48.0;

/// The blocks of height between the player and the floor of a gate beyond
/// which it is not drawn (APPROX, R695): it lies on another level then.
pub const TALLY_HEIGHT: f64 = 9.0;

/// The ticks between two answers of a barred gate to a hand (APPROX, R695).
pub const TALLY_SAYS: u32 = 40;

/// How wide a gate is, in cells (R695).
pub const TALLY_WIDE: i32 = 3;

/// How high a gate is, in cells (R695).
pub const TALLY_HIGH: i32 = 4;

/// The number of the cell in the middle of a gate, as
/// `PropertyKey::TallyCell` counts them (R695): that of the third row, where
/// the marks are.
pub const TALLY_HEART: u8 = 7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One gate before a challenge room, as a frame draws it (R695).
///
/// The blocks of the gate are solid and are seen by nobody: what is drawn is
/// this. The session lists every gate that a frame shows, also one that
/// rests, and no others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TallySight {
  /// The middle cell of its lowest row.
  pub foot: BlockPos,
  /// The side of the arena.
  pub arena: Direction,
  /// Its level, 1 to 5: the number of its marks.
  pub level: u8,
  /// What its leaves do.
  pub moves: TallyMove,
  /// The ticks into `moves` at the last tick and at this one. In the tick in
  /// which a movement begins both are 0, or both the tick from which it goes
  /// on when the gate turned round half way (`TallyMove::Closing`).
  pub ticks: (f32, f32),
  /// How far it is awake.
  pub light: TallyLight,
  /// Whether it is drawn with its edges.
  pub whole: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallySight {
  /// Where `track` of the gate is, `partial` of the way from the last tick
  /// to this one (`tally_track`).
  ///
  /// # Panics
  ///
  /// When the gate has no such part.
  pub fn track(&self, track: TallyTrack, partial: f32) -> f32 {
    let (last, now) = self.ticks;
    let tick = last + (now - last) * partial;
    tally_track(self.level, self.moves, track, tick)
  }
}

/// The value in `values` for the gate of `level`.
///
/// # Panics
///
/// When there is no gate of that level.
pub fn tally_of<T: Copy>(values: [T; TALLY_LEVELS], level: u8) -> T {
  let place = usize::from(level);
  assert!(
    (1..=TALLY_LEVELS).contains(&place),
    "a gate has 1 to {TALLY_LEVELS} marks, not {level}"
  );
  values[place - 1]
}

/// The twelve cells of the gate whose lowest row has `foot` in its middle,
/// with its arena on the side `arena`. They are in the order of
/// `PropertyKey::TallyCell`: from the lowest row up, and in each row towards
/// the larger coordinate (R695).
///
/// # Panics
///
/// When `arena` is up or down.
pub fn tally_cells(foot: BlockPos, arena: Direction) -> [BlockPos; 12] {
  let step = match arena.axis() {
    Axis::Z => (1, 0),
    Axis::X => (0, 1),
    Axis::Y => panic!("a gate stands beside its arena, not {arena:?} of it"),
  };
  std::array::from_fn(|number| {
    let cell = i32::try_from(number).expect("a gate has twelve cells");
    let across = cell % TALLY_WIDE - 1;
    foot.add(step.0 * across, cell / TALLY_WIDE, step.1 * across)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r695_the_cells_of_a_gate_go_up_row_by_row() {
    let foot = BlockPos::new(10, 64, -4);
    for (arena, low, next) in [
      (Direction::North, (-1, 0, 0), (1, 0, 0)),
      (Direction::South, (-1, 0, 0), (1, 0, 0)),
      (Direction::East, (0, 0, -1), (0, 0, 1)),
      (Direction::West, (0, 0, -1), (0, 0, 1)),
    ] {
      let at = |(x, y, z): (i32, i32, i32)| foot.add(x, y, z);
      let cells = tally_cells(foot, arena);
      assert_eq!(cells.len(), (TALLY_WIDE * TALLY_HIGH) as usize);
      assert_eq!(cells[..3], [at(low), foot, at(next)], "{arena:?}");
      let heart = cells[usize::from(TALLY_HEART)];
      assert_eq!(heart, foot.add(0, 2, 0), "{arena:?}: the third row");
      assert_eq!(cells[9], at(low).add(0, 3, 0), "{arena:?}: the highest");
      assert_eq!(cells[11], at(next).add(0, 3, 0), "{arena:?}");
    }
  }

  #[test]
  #[should_panic(expected = "beside its arena")]
  fn r695_no_gate_lies_in_a_floor() {
    tally_cells(BlockPos::new(0, 0, 0), Direction::Down);
  }

  #[test]
  fn r695_after_a_win_the_way_is_free_by_tick_14() {
    let free = [1, 2, 3, 4, 5].map(|level| {
      tally_of(TALLY_LEAD, level) + tally_of(TALLY_FREE, level)
    });
    assert_eq!(free, [11, 11, 12, 12, 14]);
  }

  #[test]
  #[should_panic(expected = "1 to 5 marks, not 0")]
  fn r695_there_is_no_gate_without_a_mark() {
    tally_of(TALLY_FREE, 0);
  }

  #[test]
  fn r695_the_tune_of_a_gate_is_no_longer_than_the_way_to_it() {
    // He sprints 0.281 blocks a tick (design, 5) and has 12 blocks from the
    // hall door to the first gate of a level, of which the gate leaves him
    // the last ones. The four strokes and the cut of gate 5 are its count.
    for level in 1..=5 {
      let count = u32::from(level) * tally_of(TALLY_COUNT_STEP, level);
      let way = 12.0 - tally_of(TALLY_NEAR, level);
      assert!(f64::from(count) <= way / 0.281, "gate {level}: {count}");
    }
  }

  #[test]
  fn r695_a_sight_is_read_between_two_ticks() {
    let mut sight = TallySight {
      foot: BlockPos::new(1, 2, 3),
      arena: Direction::North,
      level: 2,
      moves: TallyMove::Opening,
      ticks: (3.0, 4.0),
      light: TallyLight::Awake,
      whole: true,
    };
    let leaf = |sight: &TallySight, partial| {
      sight.track(TallyTrack::Leaf, partial)
    };
    assert_eq!(leaf(&sight, 0.0), 10.0);
    assert_eq!(leaf(&sight, 0.5), 14.5);
    assert_eq!(leaf(&sight, 1.0), 19.0);
    // The tick in which it begins shows it as it stood.
    sight.ticks = (0.0, 0.0);
    assert_eq!(leaf(&sight, 0.7), 0.0);
  }
}
