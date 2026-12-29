//! Land: what the fight asks of the blocks (docs/dragon_design.md, 14.4;
//! R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{BlockPos, Vec3};

use super::flight_leg::FlightLeg;
use super::ways::{heading, left_of, level};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// In how many directions `holds` looks for the edge (APPROX, R645).
const AROUND: u32 = 8;

/// Along how many ticks of a leg one ray runs (APPROX, R645). At the
/// sharpest turn of a pass she leaves such a ray by a third of a block.
const PIECE: f64 = 3.0;

/// The rays that ask for her breast and not for her heart alone: how far
/// beside it they run, and how far under it, in blocks. So near to each
/// other no pillar of one block fits between two of them, and they go as
/// high over his feet as the one ray did before she had grown (APPROX,
/// R701).
const BREAST: ([f64; 5], f64) = ([0.0, 0.95, -0.95, 1.9, -1.9], 1.8);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The land in two questions, so that the fight needs no world. Whoever
/// answers them borrows the world, and nothing is changed as long as the
/// fight asks.
#[derive(Clone, Copy)]
pub struct Land<'a> {
  /// Whether no block lies between two places. It is asked from him
  /// outward, never the other way: beyond the loaded land all is free.
  pub free: &'a dyn Fn(Vec3, Vec3) -> bool,
  /// The layer of the feet of one who stands in a column of the island, by
  /// its x and z, or `None` beside the island. The towers do not count.
  pub ground: &'a dyn Fn(i32, i32) -> Option<i32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Land<'_> {
  /// The layer of the feet of one who stands on the island in the column of
  /// `at`, or `None` beside the island.
  pub(crate) fn floor(&self, at: Vec3) -> Option<f64> {
    let cell = BlockPos::containing(at);
    (self.ground)(cell.x, cell.z).map(f64::from)
  }

  /// Whether the island reaches `margin` blocks from `at` to all sides.
  pub(crate) fn holds(&self, at: Vec3, margin: f64) -> bool {
    self.floor(at).is_some()
      && (0..AROUND).all(|k| {
        let angle = TAU * f64::from(k) / f64::from(AROUND);
        self.floor(at + heading(angle) * margin).is_some()
      })
  }

  /// Whether no block lies in the way of her breast, which is 6 blocks wide,
  /// between the ticks `from` and `to` of `leg`. It is asked along the
  /// curve, in short pieces, each of them away from the place at `from`.
  /// When he is at one end of the leg, that is the one to begin with, so
  /// `to` may be the earlier tick.
  pub(crate) fn bears(&self, leg: &FlightLeg, from: u32, to: u32) -> bool {
    let (from, to) = (f64::from(from), f64::from(to));
    let pieces = ((to - from).abs() / PIECE).ceil() as u32;
    let tick =
      |k: u32| from + (to - from) * f64::from(k) / f64::from(pieces);
    (0..pieces).all(|k| {
      self.is_wide(leg.at(tick(k)), leg.at(tick(k + 1)))
    })
  }

  /// Whether no block lies between the places `from` and `to` of her heart
  /// in the way of her breast.
  pub(crate) fn is_wide(&self, from: Vec3, to: Vec3) -> bool {
    let (lanes, under) = BREAST;
    let aside = level(to - from).map_or(Vec3::ZERO, left_of);
    lanes.into_iter().all(|far| {
      let off = aside * far - Vec3::new(0.0, under, 0.0);
      (self.free)(from + off, to + off)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
