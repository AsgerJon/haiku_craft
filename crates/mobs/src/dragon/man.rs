//! Man: he who runs from the dragon in the tests of the fight (R645). `Man`
//! of the program in section 20 of docs/dragon_design.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Rng, Vec3};

use super::disc::stage;
use super::foe::Foe;
use super::land::Land;
use super::ways::{between, heading};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks after which one who turns does so again.
const TURNS: u32 = 140;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// He stands, walks, runs, or runs and turns sharply every 7 seconds. He
/// goes neither over the edge nor into a tower.
#[derive(Clone, Debug)]
pub(crate) struct Man {
  /// His own chance.
  rng: Rng,
  /// What he runs in a tick.
  speed: f64,
  /// Whether he turns.
  turns: bool,
  /// Where his feet are, and where they were a tick ago.
  feet: Vec3,
  /// The latter.
  before: Vec3,
  /// The way he goes.
  angle: f64,
  /// The tick of every 140 in which he turns.
  when: u32,
  /// The ticks that he has gone.
  age: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Man {
  /// One who goes at `speed` blocks a tick from anywhere on the island.
  pub(crate) fn new(
    seed: u64,
    speed: f64,
    turns: bool,
    land: &Land<'_>,
  ) -> Man {
    let mut rng = Rng::new(seed);
    let feet = loop {
      let far = 118.0 * rng.next_f64().sqrt();
      let angle = between(&mut rng, 0.0, TAU);
      let feet = stage().middle + heading(angle) * far;
      if is_room(feet, land) {
        break feet;
      }
    };
    let angle = between(&mut rng, 0.0, TAU);
    let when = rng.below(TURNS);
    Man {
      rng,
      speed,
      turns,
      feet,
      before: feet,
      angle,
      when,
      age: 0,
    }
  }

  /// One tick.
  pub(crate) fn step(&mut self, land: &Land<'_>) {
    self.age += 1;
    if self.turns && self.age % TURNS == self.when {
      self.angle += between(&mut self.rng, -2.5, 2.5);
    }
    for _ in 0..40 {
      let soon = self.feet + heading(self.angle) * (3.0 * self.speed);
      if self.speed == 0.0 || is_room(soon, land) {
        break;
      }
      self.angle += between(&mut self.rng, -0.8, 0.8);
    }
    self.before = self.feet;
    self.feet = self.feet + heading(self.angle) * self.speed;
  }

  /// He as she knows him: he looks north.
  pub(crate) fn foe(&self) -> Foe {
    foe_at(self.before, self.feet)
  }
}

/// One who has gone from `before` to `feet` in this tick, looks north and
/// does nothing.
pub(crate) fn foe_at(before: Vec3, feet: Vec3) -> Foe {
  Foe {
    before,
    feet,
    eye: feet + Vec3::new(0.0, 1.62, 0.0),
    look: Vec3::new(0.0, 0.0, -1.0),
    reach: 3.0,
    inside: None,
    swings: false,
    blocked_at: None,
    peaceful: false,
  }
}

/// Whether he may be there: on the island, not near its edge, and not in a
/// tower.
fn is_room(at: Vec3, land: &Land<'_>) -> bool {
  let field = stage();
  let clear = field.towers.iter().all(|tower| {
    let (dx, dz) = (at.x - tower.pit.x, at.z - tower.pit.z);
    dx.abs().max(dz.abs()) > tower.half + 2.0
  });
  let far = (at - field.middle).horizontal_length();
  clear && far < 124.0 && land.floor(at).is_some()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
