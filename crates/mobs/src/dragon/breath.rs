//! Breath: when the dragon spits (docs/dragon_design.md, 6.4; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks from salvo to salvo by the number of glasses that are broken,
/// the least and the most. Half of what they were before R722 (APPROX,
/// docs/dragon_design.md, 6.4).
const PAUSES: [(i32, i32); 4] = [(45, 75), (40, 65), (35, 55), (30, 45)];

/// The fireballs of a salvo before a glass is broken, one more for each that
/// is, and the most (APPROX, the same; R722).
const AT_ONCE: (u32, u32) = (2, 5);

/// For how long her jaw opens before the first ball of a salvo (APPROX, the
/// same).
pub(crate) const JAW: u32 = 12;

/// The ticks from ball to ball within a salvo (APPROX, R722).
const NEXT: u32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// When the next fireball comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Breath {
  /// The ticks until she may open her jaw again.
  wait: u32,
  /// The ticks until the next ball leaves her jaw, 0 while it is shut.
  jaw: u32,
  /// The balls that are still to come of those at once.
  left: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Breath {
  /// She holds her breath for a whole pause.
  pub(crate) fn new(glasses: u32, rng: &mut Rng) -> Breath {
    Breath {
      wait: pause(glasses, rng),
      jaw: 0,
      left: 0,
    }
  }

  /// Her jaw opens now for as many balls as she spits at once.
  pub(crate) fn draw(&mut self, glasses: u32) {
    self.jaw = JAW;
    let (first, most) = AT_ONCE;
    self.left = (first + glasses).min(most);
  }

  /// One tick. `may` says whether she may spit at him now, and `sees`
  /// whether she sees him, which is asked only when it matters. True when a
  /// ball leaves her jaw.
  pub(crate) fn tick(
    &mut self,
    glasses: u32,
    may: bool,
    sees: impl FnOnce() -> bool,
    rng: &mut Rng,
  ) -> bool {
    self.wait = self.wait.saturating_sub(1);
    if !may {
      self.jaw = 0;
      self.left = 0;
      return false;
    }
    if self.jaw == 0 {
      if self.wait == 0 && sees() {
        self.draw(glasses);
      }
      return false;
    }
    self.jaw -= 1;
    if self.jaw > 0 {
      return false;
    }
    self.left -= 1;
    if self.left > 0 {
      self.jaw = NEXT;
    } else {
      // From the last ball to the next salvo is a pause, and the jaw opens
      // before that.
      self.wait = pause(glasses, rng) - JAW;
    }
    true
  }

  /// How far her jaw is open for a ball, 0 to 1.
  pub(crate) fn open(&self) -> f64 {
    if self.jaw == 0 {
      0.0
    } else {
      f64::from(JAW - self.jaw + 1) / f64::from(JAW)
    }
  }
}

/// A pause between two salvoes.
fn pause(glasses: u32, rng: &mut Rng) -> u32 {
  let (least, most) = PAUSES[glasses.min(3) as usize];
  rng.range_i32(least, most).unsigned_abs()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The ticks at which balls leave her jaw in 2,000 ticks.
  fn shots(glasses: u32, seed: u64) -> Vec<u32> {
    let mut rng = Rng::new(seed);
    let mut breath = Breath::new(glasses, &mut rng);
    (0..2_000)
      .filter(|_| breath.tick(glasses, true, || true, &mut rng))
      .collect()
  }

  #[test]
  fn r722_with_each_glass_she_spits_more_and_sooner() {
    let wants = [
      (0, 2, 45..=75),
      (1, 3, 40..=65),
      (2, 4, 35..=55),
      (3, 5, 30..=45),
      (4, 5, 30..=45),
    ];
    for (glasses, at_once, pause) in wants {
      let shots = shots(glasses, 645);
      assert!(shots.len() > 10);
      for (n, pair) in shots.windows(2).enumerate() {
        let gap = pair[1] - pair[0];
        if (n + 1) % at_once == 0 {
          assert!(pause.contains(&gap), "{glasses} glasses: {gap}");
        } else {
          assert_eq!(gap, 8, "{glasses} glasses");
        }
      }
    }
  }

  #[test]
  fn r645_she_waits_until_she_sees_him_and_swallows_it_when_he_goes_in() {
    let mut rng = Rng::new(1);
    let mut breath = Breath::new(3, &mut rng);
    for _ in 0..300 {
      assert!(!breath.tick(3, true, || false, &mut rng));
    }
    assert_eq!(breath.open(), 0.0);
    assert!(!breath.tick(3, true, || true, &mut rng));
    assert!(breath.open() > 0.0, "her jaw opens");
    let ticks = (1..100)
      .find(|_| breath.tick(3, true, || true, &mut rng))
      .expect("she spits");
    assert_eq!(ticks, 12);
    // One of five has gone, and he steps into a tower.
    assert!(!breath.tick(3, false, || true, &mut rng));
    assert_eq!(breath.open(), 0.0);
  }
}
