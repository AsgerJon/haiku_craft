//! TallyShine: how far the light of a gate before the challenge rooms has
//! come in one frame (docs/challenge_gates_design.md, 4 and 5; R696).
//!
//! Every texel that shines awake is red while a fight runs, and what shines
//! asleep shines awake too. So the light on its way needs only one look
//! under it and `TallyLook::Calm` over the places that it has reached.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  tally_of, Rgb, TallyLight, TALLY_AFTER, TALLY_COUNT_STEP, TALLY_FLASH,
  TALLY_HALO, TALLY_HALO_INK, TALLY_HALO_RED, TALLY_HALO_REST,
  TALLY_HALO_WAVE,
};

use crate::tally_look::TallyLook;
use crate::tally_marks::{tally_strokes, TallyMarks};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The upper and the lower end of the way of the light over a stroke, in
/// texels from the top of the opening, for gates 2 to 5 (APPROX, R696, as
/// all numbers here).
const STROKE_WAY: (f64, f64) = (34.0, 93.0);

/// The same for the chalk of gate 1, which has crumbs under it.
const CHALK_WAY: (f64, f64) = (34.0, 101.0);

/// How far a stroke may reach to each side of its middle, in texels: half
/// the way to the next one.
const STROKE_HALF: f64 = 9.0;

/// Where the cut of gate 5 begins and ends, in texels from the left side of
/// the opening. The light runs from its foot at the left to its head.
const CUT_WAY: (f64, f64) = (5.0, 91.0);

/// The place of the cut among the strokes of gate 5.
const CUT: usize = 4;

/// Where the marks stand, as left, top, right and bottom in texels. The rest
/// wakes from here outward.
const BAND: [f64; 4] = [8.0, 34.0, 88.0, 94.0];

/// The texels by which the light goes on in a tick, on all sides.
const WAKES: f64 = 12.0;

/// A distance beyond all pictures, in texels.
const BEYOND: f64 = 1000.0;

/// The ticks for which each picture of the lids of gate 5 stays while they
/// open.
const LIDS_TICKS: f64 = 2.0;

/// The picture of the lids that are half shut, which is the glare of a
/// fight, and the one after it, which stays for the ticks behind it as they
/// open from there.
const GLARE: usize = 2;
const GLARE_OPENS: (usize, f64) = (3, 3.0);

/// The white light over the marks after a win, from 0 to 1.
const FLASH: f64 = 0.75;

/// How much brighter the skirts are while the marks are white.
const FLASH_SKIRT: f32 = 1.6;

/// How bright the light on the floor is beside the skirts.
const FLOOR_SHARE: f32 = 0.8;

/// The light of a skirt over which its gate lights the floor at all: the
/// chalk does not.
const FLOOR_FROM: f32 = 0.05;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What shines in a gate, and how brightly.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TallyShine {
  /// The level of the gate.
  level: u8,
  /// The look of all that the light has not reached, and of everything when
  /// none is on its way.
  pub(crate) under: TallyLook,
  /// Whether a light is on its way, with `TallyLook::Calm` behind it.
  spreads: bool,
  /// How many strokes are lit, with the part of the next one that is. The
  /// cut of gate 5 is the last of them.
  strokes: f64,
  /// The ticks since the rest began to wake.
  wakes: f64,
  /// Which picture of the lids of gate 5 is seen, or None for the open eye.
  pub(crate) lids: Option<usize>,
  /// The white light over the marks, from 0 to 1.
  pub(crate) white: f32,
  /// Whether what lives in the gate moves: fire, water and the helm.
  pub(crate) lives: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyShine {
  /// What shines in gate `level` whose light is `light`, `partial` of the
  /// way from the last tick to this one.
  ///
  /// # Panics
  ///
  /// When there is no such gate.
  pub(crate) fn of(
    level: u8,
    light: TallyLight,
    partial: f32,
  ) -> TallyShine {
    let now = |ticks: f32| f64::from((ticks - 1.0 + partial).max(0.0));
    let mut out = TallyShine {
      level,
      under: TallyLook::Rest,
      spreads: false,
      strokes: 0.0,
      wakes: 0.0,
      lids: Some(0),
      white: 0.0,
      lives: false,
    };
    match light {
      TallyLight::Rest => {}
      TallyLight::Count { lit, ticks } => {
        let whole = f64::from(tally_of(TALLY_COUNT_STEP, level) - 1);
        let next = (now(ticks) / whole).min(1.0);
        out.strokes = (f64::from(lit) + next).min(f64::from(level));
        out.spreads = true;
      }
      TallyLight::Waking(ticks) => out.wake(now(ticks)),
      TallyLight::Awake => out.wake(f64::from(TALLY_AFTER)),
      TallyLight::Wave => out.redden(),
      TallyLight::Won(ticks) => {
        let (first, last) = TALLY_FLASH;
        let (now, end) = (now(ticks), f64::from(last + 1));
        out.redden();
        if now >= f64::from(first) {
          out.wake(now);
          out.unglare(now);
          // The white goes out over the last of its ticks.
          out.white = (FLASH * (end - now).clamp(0.0, 1.0)) as f32;
        }
      }
      TallyLight::Lost(ticks) => {
        out.wake(now(ticks));
        out.unglare(now(ticks));
      }
    }
    out
  }

  /// Makes it red all over, as while a fight runs.
  fn redden(&mut self) {
    self.under = TallyLook::Wave;
    self.strokes = f64::from(self.level);
    self.lids = Some(GLARE);
    self.lives = true;
  }

  /// Lights all strokes, and the rest as far as it has woken in `ticks`
  /// ticks. What it has not reached keeps its look.
  fn wake(&mut self, ticks: f64) {
    self.strokes = f64::from(self.level);
    self.lives = true;
    self.wakes = ticks;
    self.spreads = ticks < f64::from(TALLY_AFTER);
    self.lids = None;
    if self.spreads {
      self.lids = Some((ticks / LIDS_TICKS) as usize);
    } else {
      self.under = TallyLook::Calm;
    }
  }

  /// Opens the lids from the glare of a fight that ended `ticks` ticks ago.
  fn unglare(&mut self, ticks: f64) {
    let (next, until) = GLARE_OPENS;
    self.lids = match ticks {
      ticks if ticks < 1.0 => Some(GLARE),
      ticks if ticks < until => Some(next),
      _ => None,
    };
  }

  /// Whether all of it is red.
  pub(crate) fn is_red(&self) -> bool {
    self.under == TallyLook::Wave && !self.spreads
  }

  /// The places that the light has reached on a part with the marks `marks`,
  /// each as left, top, right and bottom in the art. There are none while no
  /// light is on its way.
  pub(crate) fn reached(&self, marks: TallyMarks) -> Vec<[f64; 4]> {
    let mut out = Vec::new();
    if !self.spreads {
      return out;
    }
    match marks {
      TallyMarks::Nothing => {}
      TallyMarks::Strokes => {
        let (top, bottom) = if self.level == 1 {
          CHALK_WAY
        } else {
          STROKE_WAY
        };
        for (place, x) in tally_strokes(self.level).iter().enumerate() {
          let up = self.lit(place) * (bottom - top);
          if up > 0.0 {
            let (left, right) = (x - STROKE_HALF, x + STROKE_HALF);
            out.push([left, bottom - up, right, bottom]);
          }
        }
      }
      TallyMarks::Cut => {
        let (foot, head) = CUT_WAY;
        let part = self.lit(CUT);
        if part > 0.0 {
          let right = foot + part * (head - foot);
          out.push([-BEYOND, -BEYOND, right, BEYOND]);
        }
      }
    }
    if self.wakes > 0.0 {
      let by = self.wakes * WAKES;
      let [left, top, right, bottom] = BAND;
      out.push([left - by, top - by, right + by, bottom + by]);
    }
    out
  }

  /// How much of the stroke number `place`, from 0, is lit.
  fn lit(&self, place: usize) -> f64 {
    (self.strokes - place as f64).clamp(0.0, 1.0)
  }

  /// The light of the skirt round the stroke number `place`, from 0. The cut
  /// of gate 5 is 4.
  pub(crate) fn skirt(&self, place: usize) -> f32 {
    if self.is_red() {
      return tally_of(TALLY_HALO_WAVE, self.level);
    }
    let rest = tally_of(TALLY_HALO_REST, self.level);
    let awake = tally_of(TALLY_HALO, self.level);
    let light = rest + (awake - rest) * self.lit(place) as f32;
    if self.white > 0.0 {
      light * FLASH_SKIRT
    } else {
      light
    }
  }

  /// The light on the floor before the gate, where it is brightest.
  pub(crate) fn floor(&self) -> f32 {
    let most = if self.is_red() {
      tally_of(TALLY_HALO_WAVE, self.level)
    } else {
      tally_of(TALLY_HALO, self.level)
    };
    if most <= FLOOR_FROM {
      return 0.0;
    }
    let part = (self.strokes / f64::from(self.level)) as f32;
    FLOOR_SHARE * most * part
  }

  /// The colour of the skirts and of the light on the floor.
  pub(crate) fn ink(&self) -> Rgb {
    if self.is_red() {
      TALLY_HALO_RED
    } else {
      tally_of(TALLY_HALO_INK, self.level)
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// What shines in gate `level` at the end of the tick.
  fn shine(level: u8, light: TallyLight) -> TallyShine {
    TallyShine::of(level, light, 1.0)
  }

  #[test]
  fn r696_a_frame_shows_the_light_a_tick_late_and_never_before_it_began() {
    let count = |ticks: f32, partial: f32| {
      let light = TallyLight::Count { lit: 1, ticks };
      TallyShine::of(2, light, partial).strokes
    };
    assert_eq!((count(0.0, 0.0), count(0.0, 1.0)), (1.0, 1.0));
    // A stroke of gate 2 fills in 4 ticks.
    assert_eq!((count(1.0, 0.0), count(1.0, 1.0)), (1.0, 1.25));
    assert_eq!((count(2.0, 0.0), count(3.0, 0.5)), (1.25, 1.625));
    assert_eq!((count(5.0, 1.0), count(9.0, 1.0)), (2.0, 2.0));
  }

  #[test]
  fn r696_the_strokes_fill_one_after_the_other_from_the_floor_up() {
    for level in 1..=5_u8 {
      let step = tally_of(TALLY_COUNT_STEP, level);
      let mut before = 0.0;
      for lit in 0..level {
        for ticks in 1..=step {
          let ticks = ticks as f32;
          let shine = shine(level, TallyLight::Count { lit, ticks });
          assert_eq!((shine.under, shine.lids), (TallyLook::Rest, Some(0)));
          assert!(!shine.lives && !shine.is_red());
          assert!(shine.reached(TallyMarks::Nothing).is_empty());
          let areas = shine.reached(TallyMarks::Strokes);
          let sum: f64 = areas.iter().map(|a| a[3] - a[1]).sum();
          assert!(sum >= before, "{level}: {lit}, {ticks}");
          before = sum;
          assert_eq!(areas.len(), usize::from((lit + 1).min(4)));
          let foot = areas[0][3];
          assert!(areas.iter().all(|a| a[3] == foot), "from the floor up");
          let cut = shine.reached(TallyMarks::Cut);
          assert_eq!(cut.is_empty(), lit < 4, "{level}: the fifth is last");
        }
      }
    }
    // The cut has the light from its foot at the left to its head.
    let part = shine(5, TallyLight::Count { lit: 4, ticks: 1.0 });
    assert_eq!(part.reached(TallyMarks::Cut)[0][2], 48.0);
    assert_eq!(part.reached(TallyMarks::Strokes).len(), 4);
  }

  #[test]
  fn r696_the_rest_wakes_from_the_marks_outward_in_eight_ticks() {
    let mut before = BAND;
    for ticks in 1..8 {
      let shine = shine(5, TallyLight::Waking(ticks as f32));
      let area = shine.reached(TallyMarks::Nothing)[0];
      assert_eq!(area[0], before[0] - 12.0);
      assert_eq!(area[3], before[3] + 12.0);
      before = area;
      assert_eq!(shine.lids, Some((ticks / 2) as usize), "tick {ticks}");
      assert_eq!(shine.under, TallyLook::Rest);
    }
    let end = shine(5, TallyLight::Waking(8.0));
    assert_eq!(end, shine(5, TallyLight::Awake), "and then it is awake");
    assert_eq!((end.under, end.lids), (TallyLook::Calm, None));
    assert!(end.reached(TallyMarks::Strokes).is_empty() && end.lives);
    // Nothing of a gate lies beyond what the light reaches: the crown of
    // gate 5 is the highest.
    assert!(before[1] - 12.0 <= -59.0 && before[0] - 12.0 <= -26.0);
  }

  #[test]
  fn r696_a_fight_is_red_and_the_calm_comes_back_from_the_marks() {
    let wave = shine(2, TallyLight::Wave);
    assert!(wave.is_red() && wave.white == 0.0);
    assert_eq!((wave.ink(), wave.lids), (TALLY_HALO_RED, Some(2)));
    // A win: red for one tick more, then white marks for three ticks, and
    // the red gives way from them outward.
    assert!(TallyShine::of(2, TallyLight::Won(1.0), 0.9).is_red());
    for ticks in [1.0, 2.0, 3.0, 4.0, 5.0, 8.0] {
      let won = shine(2, TallyLight::Won(ticks));
      assert!(!won.is_red(), "{ticks}");
      let want = if ticks < 4.0 { 0.75 } else { 0.0 };
      assert_eq!(won.white, want, "{ticks}");
      let under = if ticks < 8.0 {
        TallyLook::Wave
      } else {
        TallyLook::Calm
      };
      assert_eq!(won.under, under, "{ticks}");
      let runs = !won.reached(TallyMarks::Nothing).is_empty();
      assert_eq!(runs, ticks < 8.0, "{ticks}");
    }
    // A loss: the red goes out at once, and nothing flashes.
    for ticks in 0..9 {
      let lost = shine(2, TallyLight::Lost(ticks as f32));
      assert!(lost.under != TallyLook::Wave && lost.white == 0.0);
    }
    let lids = [0.0, 1.0, 2.0, 3.0]
      .map(|ticks| shine(5, TallyLight::Won(ticks)).lids);
    assert_eq!(lids, [Some(2), Some(3), Some(3), None]);
  }

  #[test]
  fn r696_the_skirts_grow_with_their_strokes() {
    let count = shine(3, TallyLight::Count { lit: 1, ticks: 0.0 });
    assert!((count.skirt(0) - 0.16).abs() < 1e-6);
    assert_eq!((count.skirt(1), count.skirt(2)), (0.05, 0.05));
    assert!((count.floor() - 0.8 * 0.16 / 3.0).abs() < 1e-6);
    let rest = shine(1, TallyLight::Rest);
    assert_eq!((rest.skirt(0), rest.floor()), (0.0, 0.0));
    // Chalk hardly shines, but red it does.
    let awake = shine(1, TallyLight::Awake);
    assert_eq!((awake.skirt(0), awake.floor()), (0.03, 0.0));
    let wave = shine(1, TallyLight::Wave);
    assert_eq!(wave.skirt(0), 0.14);
    assert!(wave.floor() > 0.1);
    let won = shine(4, TallyLight::Won(2.0));
    assert!(won.skirt(0) > shine(4, TallyLight::Awake).skirt(0));
  }
}
