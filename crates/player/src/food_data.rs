//! FoodData: hunger, saturation, exhaustion, and the food timer (9.2,
//! 9.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::Difficulty;

use crate::food_pulse::FoodPulse;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hunger of a new player, and the most it holds (L3978).
const MAX_HUNGER: i32 = 20;

/// Saturation of a new player (L3979).
const START_SATURATION: f32 = 5.0;

/// Exhaustion cap (L3980).
const MAX_EXHAUSTION: f32 = 40.0;

/// Exhaustion above which one drain step runs (L3984).
const DRAIN_THRESHOLD: f32 = 4.0;

/// Saturation or hunger removed by one drain step (L3984).
const DRAIN_AMOUNT: f32 = 1.0;

/// Hunger above which sprinting is allowed (L4012).
const SPRINT_HUNGER: i32 = 6;

/// Saturation gained per nutrition point, times the modifier (L4013).
const EAT_SATURATION_FACTOR: f32 = 2.0;

/// Saturation gained with each hunger point of the Saturation effect
/// (suspicious stew document, 5; R596).
const FEED_SATURATION: f32 = 2.0;

/// Saturated regeneration: the cap on the saturation used (L3952).
const SATURATED_CAP: f32 = 6.0;

/// Saturated regeneration: the divisor of the capped saturation (L3952).
const SATURATED_DIVISOR: f32 = 6.0;

/// Saturated regeneration: ticks between heals (L3952).
const SATURATED_TICKS: u32 = 10;

/// Slow regeneration: the hunger needed (L3953).
const SLOW_HUNGER: i32 = 18;

/// Slow regeneration: ticks between heals (L3953).
const SLOW_TICKS: u32 = 80;

/// Slow regeneration: health restored per heal (L3953).
const SLOW_HEAL: f32 = 1.0;

/// Slow regeneration: exhaustion added per heal (L3953).
const SLOW_EXHAUSTION: f32 = 6.0;

/// Starvation: ticks between damage steps (L4008).
const STARVE_TICKS: u32 = 80;

/// Starvation: damage per step (L4008).
const STARVE_DAMAGE: f32 = 1.0;

/// Easy: starvation stops at this health (L4008).
const EASY_STARVE_FLOOR: f32 = 10.0;

/// Normal: starvation stops at this health (L4008).
const NORMAL_STARVE_FLOOR: f32 = 1.0;

/// Peaceful: ticks between heals and saturation gains (L3959).
const PEACEFUL_HEAL_TICKS: u32 = 20;

/// Peaceful: health restored per heal (L3959).
const PEACEFUL_HEAL: f32 = 1.0;

/// Peaceful: saturation gained per period (L3959).
const PEACEFUL_SATURATION: f32 = 1.0;

/// Peaceful: ticks between hunger gains (L3959).
const PEACEFUL_FEED_TICKS: u32 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The player's hunger, saturation, exhaustion, and food timer.
///
/// `timer` counts the ticks of the regeneration and starvation rules
/// (Spec 9.2.1). The three food values follow Spec 9.3.1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodData {
  /// Hunger (food level), 0 to 20 (Spec 9.3.1).
  pub level: i32,
  /// Saturation, 0 up to the hunger (Spec 9.3.1).
  pub saturation: f32,
  /// Exhaustion, 0 to 40 (Spec 9.3.1).
  pub exhaustion: f32,
  /// Ticks counted by the healing and starvation rules.
  pub timer: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FoodData {
  /// The food state of a new player: hunger 20, saturation 5.
  pub fn new() -> FoodData {
    FoodData {
      level: MAX_HUNGER,
      saturation: START_SATURATION,
      exhaustion: 0.0,
      timer: 0,
    }
  }

  /// Adds exhaustion, capped at 40 (Spec 9.3.1).
  ///
  /// # Panics
  ///
  /// When `amount` is negative or not finite.
  pub fn add_exhaustion(&mut self, amount: f32) {
    assert!(
      amount.is_finite() && amount >= 0.0,
      "FoodData::add_exhaustion needs a finite amount >= 0, got {amount}"
    );
    self.exhaustion = (self.exhaustion + amount).min(MAX_EXHAUSTION);
  }

  /// Eats food with `nutrition` and saturation `modifier` (Spec 9.3.5).
  ///
  /// Hunger rises by the nutrition, capped at 20. Saturation rises by
  /// nutrition times modifier times 2, capped at the new hunger.
  ///
  /// # Panics
  ///
  /// When `modifier` is negative or not finite.
  pub fn eat(&mut self, nutrition: u8, modifier: f32) {
    assert!(
      modifier.is_finite() && modifier >= 0.0,
      "FoodData::eat needs a finite modifier >= 0, got {modifier}"
    );
    self.level = (self.level + i32::from(nutrition)).min(MAX_HUNGER);
    let gain = f32::from(nutrition) * modifier * EAT_SATURATION_FACTOR;
    self.saturation = (self.saturation + gain).min(self.level as f32);
  }

  /// Takes `points` hunger points of the Saturation effect, and 2
  /// saturation points with each (suspicious stew document, 5; R596).
  ///
  /// The hunger rises first and the saturation is held to the new hunger,
  /// as at a meal, so 7 ticks after a stew leave as much of both.
  pub(crate) fn feed(&mut self, points: i32) {
    self.level = (self.level + points).min(MAX_HUNGER);
    let gain = points as f32 * FEED_SATURATION;
    self.saturation = (self.saturation + gain).min(self.level as f32);
  }

  /// Whether a sprint may start or continue: hunger above 6 (L4012).
  pub fn can_sprint(&self) -> bool {
    self.level > SPRINT_HUNGER
  }

  /// Advances the food rules by one tick (Spec 9.2, 9.3).
  ///
  /// `health` and `max` are the player's health in points. `regen` is
  /// the "Regenerate health" rule. The exhaustion drain runs first, as
  /// in the tick order (section 5). The caller applies the pulse.
  ///
  /// # Panics
  ///
  /// When `max` is not positive or `health` is not finite.
  pub fn tick(
    &mut self,
    health: f32,
    max: f32,
    difficulty: Difficulty,
    regen: bool,
  ) -> FoodPulse {
    assert!(max > 0.0, "FoodData::tick needs max > 0, got {max}");
    assert!(
      health.is_finite(),
      "FoodData::tick needs a finite health, got {health}"
    );
    self.drain(difficulty);
    let hurt = health < max;
    if difficulty == Difficulty::Peaceful {
      return self.tick_peaceful(hurt, regen);
    }
    let mut pulse = FoodPulse {
      heal: 0.0,
      starve: 0.0,
    };
    let saturated = self.level == MAX_HUNGER && self.saturation > 0.0;
    if regen && hurt && saturated {
      self.timer += 1;
      if self.timer >= SATURATED_TICKS {
        let capped = self.saturation.min(SATURATED_CAP);
        pulse.heal = capped / SATURATED_DIVISOR;
        self.add_exhaustion(capped);
        self.timer = 0;
      }
    } else if regen && hurt && self.level >= SLOW_HUNGER {
      self.timer += 1;
      if self.timer >= SLOW_TICKS {
        pulse.heal = SLOW_HEAL;
        self.add_exhaustion(SLOW_EXHAUSTION);
        self.timer = 0;
      }
    } else if self.level == 0 {
      self.timer += 1;
      if self.timer >= STARVE_TICKS {
        if starves(difficulty, health) {
          pulse.starve = STARVE_DAMAGE;
        }
        self.timer = 0;
      }
    } else {
      self.timer = 0;
    }
    pulse
  }

  /// One tick of the Peaceful healing rule (Spec 9.2.2).
  ///
  /// APPROX: saturation is capped at the hunger (Spec 9.3.1), where
  /// 9.2.2 says 20, so the 9.3.1 invariant holds. The hunger gain is
  /// inferred from the spec text (Spec 9.2.2).
  fn tick_peaceful(&mut self, hurt: bool, regen: bool) -> FoodPulse {
    let mut pulse = FoodPulse {
      heal: 0.0,
      starve: 0.0,
    };
    if !regen {
      self.timer = 0;
      return pulse;
    }
    self.timer = (self.timer + 1) % PEACEFUL_HEAL_TICKS;
    if self.timer == 0 {
      if hurt {
        pulse.heal = PEACEFUL_HEAL;
      }
      self.saturation =
        (self.saturation + PEACEFUL_SATURATION).min(self.level as f32);
    }
    let feed = self.timer.is_multiple_of(PEACEFUL_FEED_TICKS);
    if feed && self.level < MAX_HUNGER {
      self.level += 1;
    }
    pulse
  }

  /// The exhaustion drain of Spec 9.3.2, one step at most per tick.
  ///
  /// Hunger drops only when saturation is zero, and never on Peaceful.
  fn drain(&mut self, difficulty: Difficulty) {
    if self.exhaustion > DRAIN_THRESHOLD {
      self.exhaustion -= DRAIN_THRESHOLD;
      if self.saturation > 0.0 {
        self.saturation = (self.saturation - DRAIN_AMOUNT).max(0.0);
      } else if difficulty != Difficulty::Peaceful {
        self.level = (self.level - 1).max(0);
      }
    }
  }
}

impl Default for FoodData {
  /// The food state of a new player, as `FoodData::new`.
  fn default() -> FoodData {
    FoodData::new()
  }
}

/// Whether starvation damage applies at this difficulty and health
/// (Spec 9.3.4).
///
/// Peaceful never starves. Hard always does. Easy stops at 10 health
/// and Normal at 1 health.
fn starves(difficulty: Difficulty, health: f32) -> bool {
  match difficulty {
    Difficulty::Peaceful => false,
    Difficulty::Easy => health > EASY_STARVE_FLOOR,
    Difficulty::Normal => health > NORMAL_STARVE_FLOOR,
    Difficulty::Hard => true,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Tolerance for float comparisons in these tests. Our own value,
  /// R91.
  const EPS: f32 = 1e-4;

  /// Runs `n` ticks at 20 maximum health with regeneration on, and
  /// sums the pulses.
  fn run(
    f: &mut FoodData,
    n: u32,
    health: f32,
    difficulty: Difficulty,
  ) -> FoodPulse {
    let mut sum = FoodPulse {
      heal: 0.0,
      starve: 0.0,
    };
    for _ in 0..n {
      let p = f.tick(health, 20.0, difficulty, true);
      sum.heal += p.heal;
      sum.starve += p.starve;
    }
    sum
  }

  /// Starvation damage dealt in 80 ticks at hunger 0.
  fn starve_once(difficulty: Difficulty, health: f32) -> f32 {
    let mut f = FoodData::new();
    f.level = 0;
    f.saturation = 0.0;
    run(&mut f, 80, health, difficulty).starve
  }

  #[test]
  fn spec_9_3_1_new_player_has_20_food_and_5_saturation() {
    let f = FoodData::new();
    assert_eq!(f.level, 20);
    assert!((f.saturation - 5.0).abs() < EPS);
    assert_eq!(f.exhaustion, 0.0);
    assert_eq!(f.timer, 0);
  }

  #[test]
  fn spec_9_3_1_exhaustion_is_capped_at_40() {
    let mut f = FoodData::new();
    f.add_exhaustion(30.0);
    f.add_exhaustion(30.0);
    assert_eq!(f.exhaustion, 40.0);
  }

  #[test]
  fn spec_9_3_2_drain_takes_saturation_before_hunger() {
    let mut f = FoodData::new();
    f.saturation = 1.0;
    f.exhaustion = 4.5;
    f.tick(20.0, 20.0, Difficulty::Normal, true);
    assert_eq!(f.saturation, 0.0);
    assert_eq!(f.level, 20);
    assert!((f.exhaustion - 0.5).abs() < EPS);
    f.exhaustion = 4.5;
    f.tick(20.0, 20.0, Difficulty::Normal, true);
    assert_eq!(f.level, 19);
  }

  #[test]
  fn spec_9_3_2_peaceful_hunger_does_not_drain() {
    let mut f = FoodData::new();
    f.saturation = 0.0;
    f.exhaustion = 4.5;
    f.tick(20.0, 20.0, Difficulty::Peaceful, true);
    assert_eq!(f.level, 20);
  }

  #[test]
  fn spec_9_3_3_sprint_needs_hunger_above_6() {
    let mut f = FoodData::new();
    f.level = 7;
    assert!(f.can_sprint());
    f.level = 6;
    assert!(!f.can_sprint());
  }

  #[test]
  fn spec_9_3_5_eating_restores_nutrition_and_saturation() {
    let mut f = FoodData::new();
    f.level = 10;
    f.saturation = 0.0;
    f.eat(4, 0.3);
    assert_eq!(f.level, 14);
    assert!((f.saturation - 2.4).abs() < EPS);
    f.eat(20, 1.0);
    assert_eq!(f.level, 20);
    assert_eq!(f.saturation, 20.0);
  }

  #[test]
  fn r596_the_saturation_effect_feeds_one_point_with_two() {
    let mut f = FoodData::new();
    f.level = 10;
    f.saturation = 0.0;
    f.feed(1);
    assert_eq!((f.level, f.saturation), (11, 2.0));
    f.saturation = 11.0;
    f.feed(1);
    assert_eq!((f.level, f.saturation), (12, 12.0), "up to the hunger");
    f.level = 20;
    f.feed(1);
    assert_eq!((f.level, f.saturation), (20, 14.0), "a full bar");
  }

  #[test]
  fn spec_9_2_1_saturated_regen_heals_every_10_ticks() {
    let mut f = FoodData::new();
    f.saturation = 6.0;
    let early = run(&mut f, 9, 18.0, Difficulty::Normal);
    assert_eq!(early.heal, 0.0);
    let tenth = run(&mut f, 1, 18.0, Difficulty::Normal);
    assert!((tenth.heal - 1.0).abs() < EPS);
    assert!((f.exhaustion - 6.0).abs() < EPS);
    assert_eq!(f.timer, 0);
  }

  #[test]
  fn spec_9_2_1_slow_regen_heals_every_80_ticks_at_hunger_18() {
    let mut f = FoodData::new();
    f.level = 18;
    f.saturation = 0.0;
    let early = run(&mut f, 79, 18.0, Difficulty::Normal);
    assert_eq!(early.heal, 0.0);
    let last = run(&mut f, 1, 18.0, Difficulty::Normal);
    assert_eq!(last.heal, 1.0);
    assert!((f.exhaustion - 6.0).abs() < EPS);
  }

  #[test]
  fn spec_9_2_1_no_healing_when_not_hurt() {
    let mut f = FoodData::new();
    f.level = 18;
    f.saturation = 0.0;
    let pulse = run(&mut f, 80, 20.0, Difficulty::Normal);
    assert_eq!(pulse.heal, 0.0);
  }

  #[test]
  fn spec_9_2_2_peaceful_heals_every_20_ticks() {
    let mut f = FoodData::new();
    f.level = 18;
    f.saturation = 0.0;
    let early = run(&mut f, 19, 18.0, Difficulty::Peaceful);
    assert_eq!(early.heal, 0.0);
    let twentieth = run(&mut f, 1, 18.0, Difficulty::Peaceful);
    assert_eq!(twentieth.heal, 1.0);
    assert_eq!(f.level, 20);
  }

  #[test]
  fn spec_9_3_4_starvation_stops_by_difficulty() {
    assert_eq!(starve_once(Difficulty::Hard, 1.0), 1.0);
    assert_eq!(starve_once(Difficulty::Normal, 5.0), 1.0);
    assert_eq!(starve_once(Difficulty::Normal, 1.0), 0.0);
    assert_eq!(starve_once(Difficulty::Easy, 11.0), 1.0);
    assert_eq!(starve_once(Difficulty::Easy, 10.0), 0.0);
    assert_eq!(starve_once(Difficulty::Peaceful, 20.0), 0.0);
  }
}
