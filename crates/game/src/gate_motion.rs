//! GateMotion: how a wing gate moves from tick to tick (R632).
//!
//! It knows neither the world nor who comes: `Session::tick_gates` tells it,
//! and makes the blocks agree with it. So the leaves, the light and the way
//! through are worked out in one place, whatever stands round the gate.
//!
//! Nothing of it is saved. A gate that comes into range begins at rest, as
//! its blocks say.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  gate_gap, BlockPos, GateSight, GATE_LIGHT_TICKS, GATE_LINGER, GATE_TICKS,
};

use crate::gate_mind::GateMind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the leaves have to stand apart for the way to be free, in blocks
/// (APPROX, R632): the width of a player, 0.6 (L3932), and a little.
const BODY_ROOM: f64 = 0.7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The leaves and the light of one wing gate (R632).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GateMotion {
  /// How many ticks of `GATE_TICKS` the leaves have come of their way, at
  /// the last tick and at this one: 0 while they are shut.
  leaves: (u32, u32),
  /// How many ticks of `GATE_LIGHT_TICKS` the light has come of its way, at
  /// the last tick and at this one: 0 while the gate is dull.
  light: (u32, u32),
  /// Whether a body may pass. The way is freed when the leaves stand
  /// `BODY_ROOM` apart, and is shut only when they meet.
  free: bool,
  /// The ticks that the gate still stays open for.
  waits: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GateMotion {
  /// A gate at rest whose blocks say that it is `open` or shut, and `lit` or
  /// dull.
  pub(crate) fn resting(open: bool, lit: bool) -> GateMotion {
    let leaves = if open { GATE_TICKS } else { 0 };
    let light = if lit { GATE_LIGHT_TICKS } else { 0 };
    GateMotion {
      leaves: (leaves, leaves),
      light: (light, light),
      free: open,
      waits: if open { GATE_LINGER } else { 0 },
    }
  }

  /// Goes on by one tick, by what the place of the gate tells it. `called`
  /// is whether somebody comes near who may open it, and `held` whether a
  /// body is in it.
  ///
  /// A gate that has begun to open opens the whole way. It shuts
  /// `GATE_LINGER` ticks after the last call, turns round in the middle when
  /// one comes, and never shuts while a body is in it, whatever it is told.
  ///
  /// Returns whether the leaves leave their rest in this tick, which is what
  /// is heard: `Some(true)` as they part, and `Some(false)` as they begin to
  /// close. A gate that turns round on its way is not heard anew.
  pub(crate) fn step(
    &mut self,
    mind: GateMind,
    called: bool,
    held: bool,
  ) -> Option<bool> {
    let mind = match mind {
      GateMind::Unchanged if self.is_lit() => GateMind::Awake,
      GateMind::Unchanged => GateMind::Asleep,
      told => told,
    };
    let from = self.leaves.1;
    let (awake, opens) = match mind {
      GateMind::Parting => (true, true),
      GateMind::Awake => (true, called),
      _ => (false, false),
    };
    self.waits = if opens || (held && from > 0) {
      GATE_LINGER
    } else if awake {
      self.waits.saturating_sub(1)
    } else {
      0
    };
    let to = if self.waits > 0 {
      (from + 1).min(GATE_TICKS)
    } else {
      from.saturating_sub(1)
    };
    self.leaves = (from, to);
    let apart = gate_gap(share(to, GATE_TICKS));
    self.free = to > 0 && (self.free || apart >= BODY_ROOM);
    self.shine(mind);
    match (from, to) {
      (0, 1..) => Some(true),
      (GATE_TICKS, _) if to < from => Some(false),
      _ => None,
    }
  }

  /// Brings the light to where `mind` wants it. A gate that is told to sleep
  /// goes dull only when its leaves have met. A light that comes to its
  /// place by a jump, as after a load, does not run there.
  fn shine(&mut self, mind: GateMind) {
    let before = self.light.1;
    let wanted = match mind {
      GateMind::Waking(ticks) => ticks.min(GATE_LIGHT_TICKS),
      GateMind::Parting | GateMind::Awake => GATE_LIGHT_TICKS,
      GateMind::Asleep | GateMind::Unchanged => 0,
    };
    let now = if self.leaves.1 > 0 {
      wanted.max(before)
    } else {
      wanted
    };
    let runs = now == before + 1;
    self.light = (if runs { before } else { now }, now);
  }

  /// Whether a body may pass through the gate.
  pub(crate) fn is_free(&self) -> bool {
    self.free
  }

  /// Whether the whole gate shines.
  pub(crate) fn is_lit(&self) -> bool {
    self.light.1 == GATE_LIGHT_TICKS
  }

  /// What a frame has to know of this gate, whose middle cell is `at`, while
  /// its leaves or its light are on their way; `None` while it rests, as its
  /// blocks say.
  pub(crate) fn sight(&self, at: BlockPos) -> Option<GateSight> {
    let (last, now) = self.light;
    let runs = last != now || !matches!(now, 0 | GATE_LIGHT_TICKS);
    if self.leaves.0 == self.leaves.1 && !runs {
      return None;
    }
    let way = |ticks: u32| share(ticks, GATE_TICKS);
    let light = |ticks: u32| share(ticks, GATE_LIGHT_TICKS);
    Some(GateSight {
      at,
      way: (way(self.leaves.0), way(self.leaves.1)),
      light: runs.then(|| (light(last), light(now))),
    })
  }
}

/// `ticks` as a part of `whole` ticks, from 0 to 1.
fn share(ticks: u32, whole: u32) -> f32 {
  ticks as f32 / whole as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The middle cell of the gate of the tests.
  const AT: BlockPos = BlockPos::new(3, 70, -5);

  /// An awake gate that is shut.
  fn shut() -> GateMotion {
    GateMotion::resting(false, true)
  }

  /// Steps `gate`, which is awake, and returns what is heard.
  fn step(gate: &mut GateMotion, called: bool) -> Option<bool> {
    gate.step(GateMind::Awake, called, false)
  }

  /// How far the leaves of `gate` are, from 0 to `GATE_TICKS`.
  fn leaves(gate: &GateMotion) -> u32 {
    gate.leaves.1
  }

  #[test]
  fn r632_a_gate_opens_for_one_who_comes_and_shuts_when_he_has_gone() {
    let mut gate = shut();
    for _ in 0..5 {
      assert_eq!(step(&mut gate, false), None);
      assert_eq!((leaves(&gate), gate.is_free()), (0, false));
      assert_eq!(gate.sight(AT), None, "at rest its blocks say it all");
    }
    // It is heard once, and is free before it is open.
    assert_eq!(step(&mut gate, true), Some(true));
    let mut freed = None;
    for tick in 2..=GATE_TICKS {
      assert_eq!(step(&mut gate, true), None);
      assert_eq!(leaves(&gate), tick);
      if gate.is_free() && freed.is_none() {
        freed = Some(tick);
      }
    }
    assert_eq!(freed, Some(4), "0.78 blocks after 4 ticks");
    for _ in 0..100 {
      assert_eq!(step(&mut gate, true), None);
      assert_eq!((leaves(&gate), gate.is_free()), (GATE_TICKS, true));
    }
    assert_eq!(gate.sight(AT), None);
    // He goes. It waits, and then shuts in as many ticks as it opened.
    for _ in 1..GATE_LINGER {
      assert_eq!(step(&mut gate, false), None);
      assert_eq!(leaves(&gate), GATE_TICKS);
    }
    assert_eq!(step(&mut gate, false), Some(false));
    for tick in 2..=GATE_TICKS {
      assert!(gate.is_free(), "to the last a body may pass");
      assert_eq!(step(&mut gate, false), None);
      assert_eq!(leaves(&gate), GATE_TICKS - tick);
    }
    assert!(!gate.is_free(), "the leaves have met");
  }

  #[test]
  fn r632_one_who_comes_back_turns_the_leaves_round_in_the_middle() {
    let mut gate = GateMotion::resting(true, true);
    while leaves(&gate) != 2 {
      step(&mut gate, false);
    }
    assert!(gate.is_free(), "no block closes before the leaves meet");
    // Not a jump, not a sound, and the way stays free though the leaves are
    // nearer than the width of a body.
    assert_eq!(step(&mut gate, true), None);
    assert_eq!((gate.leaves, gate.is_free()), ((2, 3), true));
    // He turns away again: it opens to its end all the same and waits.
    let mut ticks = 0;
    while leaves(&gate) > 0 {
      step(&mut gate, false);
      ticks += 1;
    }
    assert_eq!(ticks, GATE_LINGER - 1 + GATE_TICKS);
  }

  #[test]
  fn r632_a_gate_never_shuts_on_a_body_whatever_it_is_told() {
    let minds = [
      GateMind::Asleep,
      GateMind::Unchanged,
      GateMind::Waking(3),
      GateMind::Awake,
    ];
    for mind in minds {
      let mut gate = GateMotion::resting(true, true);
      for tick in 0..200 {
        gate.step(mind, false, true);
        assert_eq!(leaves(&gate), GATE_TICKS, "{mind:?}, tick {tick}");
        assert!(gate.is_free());
      }
      // One who steps in as it closes has it open again.
      while leaves(&gate) != 5 {
        gate.step(mind, false, false);
      }
      for want in 6..=GATE_TICKS {
        gate.step(mind, false, true);
        assert_eq!(leaves(&gate), want, "{mind:?}");
      }
      // Nobody is in it any more.
      for _ in 0..GATE_LINGER + GATE_TICKS {
        gate.step(mind, false, false);
      }
      assert_eq!((leaves(&gate), gate.is_free()), (0, false), "{mind:?}");
    }
  }

  #[test]
  fn r632_asleep_nothing_opens_a_gate() {
    for mind in [GateMind::Asleep, GateMind::Unchanged] {
      let mut gate = GateMotion::resting(false, false);
      for _ in 0..100 {
        assert_eq!(gate.step(mind, true, true), None, "{mind:?}");
        assert!(!gate.is_free() && !gate.is_lit());
        assert_eq!(gate.sight(AT), None);
      }
    }
    // While its light runs it stays shut, too.
    let mut gate = GateMotion::resting(false, false);
    for ticks in 0..GATE_LIGHT_TICKS {
      assert_eq!(gate.step(GateMind::Waking(ticks), true, true), None);
      assert_eq!((leaves(&gate), gate.is_free()), (0, false));
    }
  }

  #[test]
  fn r632_the_light_runs_and_the_leaves_part_as_it_is_there() {
    let mut gate = GateMotion::resting(false, false);
    let part = |ticks: u32| ticks as f32 / GATE_LIGHT_TICKS as f32;
    for ticks in 0..GATE_LIGHT_TICKS {
      assert_eq!(gate.step(GateMind::Waking(ticks), false, false), None);
      let light = gate.sight(AT).and_then(|sight| sight.light);
      let want = ticks.checked_sub(1).map(|last| (part(last), part(ticks)));
      assert_eq!(light, want, "tick {ticks}");
      assert!(!gate.is_lit());
    }
    assert_eq!(gate.step(GateMind::Parting, false, false), Some(true));
    let sight = gate.sight(AT).expect("it is on its way");
    let last = part(GATE_LIGHT_TICKS - 1);
    assert_eq!(sight.light, Some((last, 1.0)));
    assert_eq!(sight.way, (0.0, 1.0 / GATE_TICKS as f32));
    assert_eq!(sight.at, AT);
    assert!(gate.is_lit());
    // From then on its blocks say that it shines.
    gate.step(GateMind::Parting, false, false);
    let sight = gate.sight(AT).expect("it is on its way");
    assert_eq!(sight.light, None);
  }

  #[test]
  fn r632_a_gate_that_is_told_to_sleep_shuts_and_then_goes_dull() {
    let mut gate = GateMotion::resting(true, true);
    assert_eq!(gate.step(GateMind::Asleep, true, false), Some(false));
    while leaves(&gate) > 1 {
      assert!(gate.is_lit() && gate.is_free());
      gate.step(GateMind::Asleep, true, false);
    }
    gate.step(GateMind::Asleep, true, false);
    assert!(!gate.is_lit() && !gate.is_free());
    // An awake one that is told nothing goes on as it was.
    let mut gate = shut();
    gate.step(GateMind::Unchanged, true, false);
    assert_eq!((leaves(&gate), gate.is_lit()), (1, true));
  }

  #[test]
  fn r632_a_light_that_comes_by_a_jump_is_there_at_once() {
    let mut gate = GateMotion::resting(false, false);
    gate.step(GateMind::Awake, false, false);
    assert!(gate.is_lit());
    assert_eq!(gate.sight(AT), None, "no light runs over it");
    let mut gate = GateMotion::resting(false, false);
    gate.step(GateMind::Waking(10), false, false);
    let light = gate.sight(AT).and_then(|sight| sight.light);
    let part = 10.0 / GATE_LIGHT_TICKS as f32;
    assert_eq!(light, Some((part, part)));
  }
}
