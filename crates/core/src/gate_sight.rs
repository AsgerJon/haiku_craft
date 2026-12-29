//! GateSight: what the renderer must know of a wing gate that moves, the
//! measures of such a gate, and how its leaves go (R632).
//!
//! A wing gate is nine cells of `BlockKind::WingGate`, three wide and three
//! high, and the two leaves in them are one picture. Its place is that of
//! its middle cell, where the heart of the picture lies.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Axis, BlockPos};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// What the owner may want to change first stands side by side here. The
// colours of the gate are in one table too: `INKS` of
// crates/render/src/gate_art.rs.

/// How near somebody comes to an awake gate before it opens, in blocks, from
/// either side (APPROX, R632).
pub const GATE_NEAR: f64 = 4.0;

/// The ticks for which an awake gate stays open after the last one has gone
/// (APPROX, R632): 2 seconds.
pub const GATE_LINGER: u32 = 40;

/// The ticks that the leaves take from shut to open, and back (APPROX,
/// R632).
pub const GATE_TICKS: u32 = 12;

/// How many ticks ahead a gate looks for one who flies (APPROX, R632). If he
/// would reach it within them, he opens it from farther away than
/// `GATE_NEAR`, so that its leaves are gone before he is there: a glider at
/// 1.7 blocks a tick opens it 24 blocks ahead. On foot `GATE_NEAR` alone
/// counts.
pub const GATE_LEAD: u32 = GATE_TICKS + 2;

/// The ticks that the light takes from the heart of a gate that wakes to the
/// stone over it (APPROX, R632).
pub const GATE_LIGHT_TICKS: u32 = 24;

/// How wide and how high a gate is, in cells (R632).
pub const GATE_SIDE: i32 = 3;

/// The number of the middle cell of a gate, as `PropertyKey::GateCell`
/// counts them (R632).
pub const GATE_HEART: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One wing gate whose leaves or whose light are on their way (R632).
///
/// The blocks of the gate say where it stands and along which axis it runs,
/// and for a gate without a sight also whether it is open and awake. So a
/// gate that rests needs none, and nothing of the way is saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateSight {
  /// The middle cell of the gate, where its blocks lie: a gate aboard an End
  /// ship has it in the docks.
  pub at: BlockPos,
  /// How far the leaves are on their way at the last tick and at this one,
  /// from 0 for shut to 1 for open. It goes in even steps, `GATE_TICKS` for
  /// the whole way; `parted` makes them soft.
  pub way: (f32, f32),
  /// How far the light is on its way at the last tick and at this one, from
  /// 0 for asleep to 1 for awake, or `None` for a gate that shines as the
  /// `Lit` of its blocks says.
  pub light: Option<(f32, f32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GateSight {
  /// How far the leaves stand apart `partial` of the way from the last tick
  /// to this one, from 0 for shut to 1 for open (`gate_parted`).
  pub fn parted(&self, partial: f32) -> f64 {
    gate_parted(between(self.way, partial))
  }

  /// How far the light has come `partial` of the way from the last tick to
  /// this one, or `None` where the blocks of the gate say it.
  pub fn lit(&self, partial: f32) -> Option<f32> {
    self.light.map(|light| between(light, partial))
  }
}

/// How far the leaves of a gate stand apart when they are the part `way` of
/// their way, both from 0 to 1. They start softly and stop softly (APPROX,
/// R632).
pub fn gate_parted(way: f32) -> f64 {
  let way = f64::from(way).clamp(0.0, 1.0);
  way * way * (3.0 - 2.0 * way)
}

/// The room between the leaves of a gate that are the part `way` of their
/// way, in blocks: what a body has to fit into (R632).
pub fn gate_gap(way: f32) -> f64 {
  f64::from(GATE_SIDE) * gate_parted(way)
}

/// The nine cells of the gate whose middle cell is `heart` and that runs
/// `along` an axis, in the order of `PropertyKey::GateCell`: from the lowest
/// row up, and in each row towards the larger coordinate (R632).
///
/// # Panics
///
/// When the gate would run upwards.
pub fn gate_cells(heart: BlockPos, along: Axis) -> [BlockPos; 9] {
  let step = match along {
    Axis::X => (1, 0),
    Axis::Z => (0, 1),
    Axis::Y => panic!("a gate runs along the ground, not up"),
  };
  std::array::from_fn(|number| {
    let cell = i32::try_from(number).expect("a gate has nine cells");
    let across = cell % GATE_SIDE - 1;
    let up = cell / GATE_SIDE - 1;
    heart.add(step.0 * across, up, step.1 * across)
  })
}

/// The value `partial` of the way from the first of `pair` to the second.
fn between(pair: (f32, f32), partial: f32) -> f32 {
  pair.0 + (pair.1 - pair.0) * partial
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r632_the_leaves_start_and_stop_softly_and_never_turn_back() {
    let ticks = GATE_TICKS as i32;
    let places: Vec<f64> = (0..=ticks)
      .map(|tick| gate_parted(tick as f32 / ticks as f32))
      .collect();
    assert_eq!((places[0], places[ticks as usize]), (0.0, 1.0));
    let steps: Vec<f64> = places.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(steps.iter().all(|step| *step > 0.0), "{steps:?}");
    let middle = steps[ticks as usize / 2];
    assert!(steps[0] < middle / 3.0, "a soft start: {steps:?}");
    assert!(steps[ticks as usize - 1] < middle / 3.0, "a soft end");
    assert!((gate_parted(0.5) - 0.5).abs() < 1e-12);
    assert_eq!((gate_parted(-1.0), gate_parted(2.0)), (0.0, 1.0));
  }

  #[test]
  fn r632_a_gate_opens_to_its_whole_width() {
    assert_eq!((gate_gap(0.0), gate_gap(1.0)), (0.0, 3.0));
    // A body of 0.6 fits after 4 of the 12 ticks, and not after 2.
    let after = |tick: u32| gate_gap(tick as f32 / GATE_TICKS as f32);
    assert!(after(2) < 0.6, "{}", after(2));
    assert!(after(4) > 0.6, "{}", after(4));
  }

  #[test]
  fn r632_a_sight_is_read_between_two_ticks() {
    let mut sight = GateSight {
      at: BlockPos::new(1, 2, 3),
      way: (0.25, 0.75),
      light: None,
    };
    assert_eq!(sight.parted(0.0), gate_parted(0.25));
    assert_eq!(sight.parted(0.5), 0.5);
    assert_eq!(sight.parted(1.0), gate_parted(0.75));
    assert_eq!(sight.lit(0.5), None, "the blocks say it");
    sight.light = Some((0.0, 0.5));
    assert_eq!(sight.lit(0.5), Some(0.25));
  }

  #[test]
  fn r632_the_cells_of_a_gate_go_up_row_by_row() {
    let heart = BlockPos::new(10, 65, -4);
    for (along, low, next) in [
      (Axis::X, BlockPos::new(9, 64, -4), BlockPos::new(10, 64, -4)),
      (Axis::Z, BlockPos::new(10, 64, -5), BlockPos::new(10, 64, -4)),
    ] {
      let cells = gate_cells(heart, along);
      assert_eq!((cells[0], cells[1]), (low, next), "{along:?}");
      assert_eq!(cells[usize::from(GATE_HEART)], heart);
      assert_eq!(cells[3], low.add(0, 1, 0), "the row over it");
      let far = heart.add(heart.x - low.x, 1, heart.z - low.z);
      assert_eq!(cells[8], far, "{along:?}");
    }
  }
}
