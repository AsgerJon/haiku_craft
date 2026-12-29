//! WingGate: a wing gate as the session has it in a tick, and who calls it
//! (R632).
//!
//! It is a place, a direction and a rule, and knows nothing of a ship, so
//! another place can have one too: `Session::gates_in_range` lists them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  gate_cells, Aabb, Axis, BlockPos, Vec3, GATE_LEAD, GATE_NEAR,
};

use crate::gate_mind::GateMind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far over and under a gate somebody calls it, in blocks (APPROX,
/// R632): enough for one who jumps before it, and too little for one who
/// walks on the deck above or below, who would hear stone move at his feet.
const LEVEL: f64 = 1.0;

/// How near to a gate the way of one who flies has to lead for it to open
/// ahead of him, in blocks (APPROX, R632).
const AIM: f64 = 2.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One wing gate in range of the player (R632).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WingGate {
  /// The cell in its middle, where its blocks lie.
  pub(crate) heart: BlockPos,
  /// The horizontal axis along which it runs.
  pub(crate) along: Axis,
  /// What its place tells it in this tick.
  pub(crate) mind: GateMind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WingGate {
  /// Its nine cells, in the order of `PropertyKey::GateCell`.
  pub(crate) fn cells(&self) -> [BlockPos; 9] {
    gate_cells(self.heart, self.along)
  }

  /// The box of its nine cells. The leaves move in the middle of it.
  pub(crate) fn room(&self) -> Aabb {
    let cells = self.cells();
    let corner = |at: BlockPos| {
      Vec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z))
    };
    // They go up and towards the larger coordinate.
    Aabb::new(corner(cells[0]), corner(cells[8].add(1, 1, 1)))
  }

  /// Whether the body `body`, which has flown `way` in the last tick, calls
  /// the gate: it is within `GATE_NEAR` blocks, on whichever side, or it
  /// would be there within `GATE_LEAD` ticks. Both are in the coordinates of
  /// the space in which the gate lies.
  ///
  /// The second rule is for a glider. At 1.7 blocks a tick he passes the 4
  /// blocks in fewer ticks than the leaves need, and would crash into them.
  /// It does not ask what lies between, so for one on foot `way` is zero: a
  /// jump on the deck under the gate would lead into it, through the floor.
  pub(crate) fn is_called_by(&self, body: &Aabb, way: Vec3) -> bool {
    let room = self.room();
    if room.inflate(GATE_NEAR, LEVEL, GATE_NEAR).intersects(body) {
      return true;
    }
    let from = body.center();
    let to = from + way * f64::from(GATE_LEAD);
    room.inflate(AIM, AIM, AIM).ray(from, to).is_some()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gate_motion::GateMotion;

  /// A gate that runs along `along`, with its middle cell at (0, 65, 0).
  fn gate(along: Axis) -> WingGate {
    WingGate {
      heart: BlockPos::new(0, 65, 0),
      along,
      mind: GateMind::Awake,
    }
  }

  /// The point `across` blocks before the gate, `beside` its middle and with
  /// the feet at `up`.
  fn at(along: Axis, across: f64, beside: f64, up: f64) -> Vec3 {
    if along == Axis::X {
      Vec3::new(0.5 + beside, up, 0.5 + across)
    } else {
      Vec3::new(0.5 + across, up, 0.5 + beside)
    }
  }

  /// The box of a player with his feet at `feet`.
  fn body(feet: Vec3) -> Aabb {
    Aabb::of_body(feet, 0.6, 1.8)
  }

  #[test]
  fn r632_the_room_of_a_gate_is_three_by_three_by_one() {
    let low = Vec3::new(-1.0, 64.0, 0.0);
    let high = Vec3::new(2.0, 67.0, 1.0);
    assert_eq!(gate(Axis::X).room(), Aabb::new(low, high));
    let low = Vec3::new(0.0, 64.0, -1.0);
    let high = Vec3::new(1.0, 67.0, 2.0);
    assert_eq!(gate(Axis::Z).room(), Aabb::new(low, high));
  }

  #[test]
  fn r632_one_who_stands_within_four_blocks_calls_from_either_side() {
    for along in [Axis::X, Axis::Z] {
      let calls = |across: f64, beside: f64, up: f64| {
        let feet = at(along, across, beside, up);
        gate(along).is_called_by(&body(feet), Vec3::ZERO)
      };
      for side in [-1.0, 1.0] {
        // From the face of the gate to the nearest edge of his body.
        assert!(calls(side * (0.5 + 3.9 + 0.3), 0.0, 64.0), "{along:?}");
        assert!(!calls(side * (0.5 + 4.1 + 0.3), 0.0, 64.0), "{along:?}");
        assert!(calls(side * 2.0, side * 3.0, 64.0), "from aside");
      }
      assert!(calls(0.0, 0.0, 64.0), "in the middle of it");
      // The decks above and below are six blocks away, with a floor.
      assert!(calls(2.0, 0.0, 65.2), "in a jump");
      assert!(!calls(0.0, 0.0, 58.0), "under it");
      assert!(!calls(0.0, 0.0, 59.25), "in a jump under it");
      assert!(!calls(1.0, 0.0, 70.0), "over it");
    }
  }

  #[test]
  fn r632_a_glider_at_any_speed_finds_the_gate_open() {
    // From 0.1 to 4 blocks a tick, which is faster than any glide, head on
    // and at a slant, and from every place that a tick may begin at.
    for along in [Axis::X, Axis::Z] {
      for tenths in 1..=40 {
        let speed = f64::from(tenths) / 10.0;
        for slant in [0.0, 0.3] {
          for start in 0..5 {
            let far = 80.0 + f64::from(start) * speed / 5.0;
            let mut feet = at(along, far, -slant * far, 64.8);
            let way = at(along, -speed, slant * speed, 0.0)
              - at(along, 0.0, 0.0, 0.0);
            let mut motion = GateMotion::resting(false, true);
            // The gate moves first in a tick, and then he does.
            loop {
              let him = Aabb::of_body(feet, 0.6, 0.6);
              let called = gate(along).is_called_by(&him, way);
              motion.step(GateMind::Awake, called, false);
              let swept = him.expand_towards(way);
              if swept.intersects(&gate(along).room()) {
                break;
              }
              feet = feet + way;
            }
            // The leaves are in the wall before he is there.
            let sight = motion.sight(gate(along).heart);
            let way = sight.map_or(1.0, |sight| sight.way.1);
            assert!(motion.is_free(), "{speed} a tick, {slant}, {start}");
            assert_eq!(way, 1.0, "{speed} a tick, {slant}, {start}");
          }
        }
      }
    }
  }

  #[test]
  fn r632_one_who_flies_past_does_not_open_the_gate() {
    for along in [Axis::X, Axis::Z] {
      let gate = gate(along);
      let still = at(along, 0.0, 0.0, 0.0);
      // Along the wall, 9 blocks before it, and away from it.
      let past = at(along, 0.0, 1.7, 0.0) - still;
      let him = body(at(along, 9.0, -12.0, 64.0));
      assert!(!gate.is_called_by(&him, past));
      let away = at(along, 1.7, 0.0, 0.0) - still;
      let him = body(at(along, 9.0, 0.0, 64.0));
      assert!(!gate.is_called_by(&him, away));
      assert!(gate.is_called_by(&him, Vec3::ZERO - away), "and back");
      // On the deck above it, however fast.
      let on = at(along, -1.7, 0.0, 0.0) - still;
      let him = body(at(along, 9.0, 0.0, 70.0));
      assert!(!gate.is_called_by(&him, on));
    }
  }
}
