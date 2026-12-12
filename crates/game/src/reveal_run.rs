//! RevealRun: the sinking of a shrine that is under way (stronghold
//! design 13.2, R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks the shrine takes to sink: "about 10 seconds" (design 13.2),
/// 200 ticks of game time.
pub const SINK_TICKS: u64 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sinking of the shrine of one stronghold (design 13.2; R538).
///
/// Runtime only. The record says `revealed` only when the sinking has
/// run its 200 ticks, so a save in the middle of the sinking holds an
/// unrevealed stronghold, which the blocks follow on the next load: the
/// walls stand whole and, as the record still holds the credit of the
/// last champion, the sinking begins again.
///
/// APPROX: the design gives the time and says the walls "sink into the
/// dais". The walls go layer by layer from the roof down, each layer in
/// one step, the steps spaced evenly over the time; no block is drawn in
/// motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevealRun {
  /// The site index of the stronghold.
  site: u32,
  /// The game time the sinking began at.
  start: u64,
  /// Whether the `stronghold reveal` command began it, so that no lack
  /// of the credit stops it.
  forced: bool,
  /// How many layers were gone at the last pass of the blocks, so that
  /// a step asks for a pass.
  shown: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RevealRun {
  /// A sinking of the shrine of `site` that begins at game time `start`.
  pub fn new(site: u32, start: u64, forced: bool) -> RevealRun {
    RevealRun {
      site,
      start,
      forced,
      shown: 0,
    }
  }

  /// The site index of the stronghold.
  pub fn site(&self) -> u32 {
    self.site
  }

  /// Whether the command began the sinking.
  pub fn forced(&self) -> bool {
    self.forced
  }

  /// The game time the sinking began at.
  pub fn start(&self) -> u64 {
    self.start
  }

  /// The ticks since the sinking began, at game time `now`.
  pub fn elapsed(&self, now: u64) -> u64 {
    now.saturating_sub(self.start)
  }

  /// How many of `layers` layers of walls are gone at game time `now`:
  /// none at the start, one more every `SINK_TICKS / layers` ticks, all
  /// at `SINK_TICKS`.
  pub fn layers_gone(&self, now: u64, layers: u32) -> u32 {
    let t = self.elapsed(now).min(SINK_TICKS);
    u32::try_from(t * u64::from(layers) / SINK_TICKS)
      .expect("at most all the layers")
  }

  /// Whether the sinking has run its time at game time `now`.
  pub fn is_done(&self, now: u64) -> bool {
    self.elapsed(now) >= SINK_TICKS
  }

  /// Notes that the blocks were last written with `gone` layers gone.
  /// Returns whether that is a step since the last note.
  pub fn show(&mut self, gone: u32) -> bool {
    let step = gone != self.shown;
    self.shown = gone;
    step
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r538_five_layers_go_one_every_forty_ticks_from_the_roof() {
    let run = RevealRun::new(3, 1000, false);
    let at = |dt: u64| run.layers_gone(1000 + dt, 5);
    assert_eq!(at(0), 0, "nothing at the start");
    assert_eq!(at(39), 0);
    assert_eq!(at(40), 1);
    assert_eq!(at(119), 2);
    assert_eq!(at(160), 4);
    assert_eq!(at(199), 4);
    assert_eq!(at(200), 5, "all gone at ten seconds");
    assert_eq!(at(5000), 5, "and no more");
    assert!(!run.is_done(1199) && run.is_done(1200));
  }

  #[test]
  fn r538_a_clock_before_the_start_gives_nothing() {
    let run = RevealRun::new(3, 1000, true);
    assert_eq!(run.layers_gone(900, 5), 0);
    assert_eq!(run.elapsed(900), 0);
    assert!(run.forced() && run.site() == 3 && run.start() == 1000);
  }

  #[test]
  fn r538_a_step_is_told_once() {
    let mut run = RevealRun::new(3, 0, false);
    assert!(!run.show(0));
    assert!(run.show(1));
    assert!(!run.show(1));
    assert!(run.show(2));
  }
}
