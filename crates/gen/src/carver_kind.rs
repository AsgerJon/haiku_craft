//! CarverKind: the three classic carvers of Spec 2.9.2 (R368).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chance per chunk that the cave carver starts [L779].
const CAVE_CHANCE: f64 = 0.15;

/// Chance per chunk that the extra underground cave starts [L780].
const EXTRA_CAVE_CHANCE: f64 = 0.07;

/// Chance per chunk that the ravine starts [L781].
const RAVINE_CHANCE: f64 = 0.01;

/// Lowest start height of the cave carver [L779].
const CAVE_START_MIN: i32 = -56;

/// Highest start height of the cave carver [L779].
const CAVE_START_MAX: i32 = 180;

/// Lowest start height of the extra underground cave [L780].
const EXTRA_CAVE_START_MIN: i32 = -56;

/// Highest start height of the extra underground cave [L780].
const EXTRA_CAVE_START_MAX: i32 = 47;

/// Lowest start height of the ravine [L781].
const RAVINE_START_MIN: i32 = 10;

/// Highest start height of the ravine [L781].
const RAVINE_START_MAX: i32 = 67;

/// Upper bound of the cave start count draw [L779].
///
/// The count is `below(below(below(15) + 1) + 1)`, the nested draw of the
/// spec's "up to 14 starts, strongly biased toward fewer" (APPROX for the
/// nesting, which the spec does not write out). It gives 0 to 14.
const CAVE_BOUND: u32 = 15;

/// Salt of the cave carver's per-chunk stream (architecture 4.9, R368).
const CAVE_SALT: u64 = 80_100;

/// Salt of the extra underground cave's per-chunk stream (R368).
const EXTRA_CAVE_SALT: u64 = 80_101;

/// Salt of the ravine's per-chunk stream (R368).
const RAVINE_SALT: u64 = 80_102;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the classic carvers that run in every overworld biome [L777].
///
/// The variants are listed in spec order. The carvers run after the
/// surface rules and before every feature step (Spec 2.12, L895).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CarverKind {
  /// The cave carver: winding tunnels and rooms from the whole height
  /// range, up to 14 starts a chunk [L779].
  Cave,
  /// The extra underground cave: the same shape, rarer, and starting
  /// only low down [L780].
  ExtraUndergroundCave,
  /// The canyon, called ravine here: a tall, nearly horizontal cut [L781].
  Ravine,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CarverKind {
  /// Every carver in the order of Spec 2.9.2.
  pub(crate) const ALL: [CarverKind; 3] = [
    CarverKind::Cave,
    CarverKind::ExtraUndergroundCave,
    CarverKind::Ravine,
  ];

  /// The chance per chunk that this carver makes starts [L779 to L781].
  pub(crate) fn chance(self) -> f64 {
    match self {
      CarverKind::Cave => CAVE_CHANCE,
      CarverKind::ExtraUndergroundCave => EXTRA_CAVE_CHANCE,
      CarverKind::Ravine => RAVINE_CHANCE,
    }
  }

  /// The lowest and highest start heights, both included [L779 to L781].
  ///
  /// The spec draws each start height uniformly over this range.
  pub(crate) fn start_range(self) -> (i32, i32) {
    match self {
      CarverKind::Cave => (CAVE_START_MIN, CAVE_START_MAX),
      CarverKind::ExtraUndergroundCave => {
        (EXTRA_CAVE_START_MIN, EXTRA_CAVE_START_MAX)
      }
      CarverKind::Ravine => (RAVINE_START_MIN, RAVINE_START_MAX),
    }
  }

  /// The salt of this carver's per-chunk stream (R368).
  pub(crate) fn salt(self) -> u64 {
    match self {
      CarverKind::Cave => CAVE_SALT,
      CarverKind::ExtraUndergroundCave => EXTRA_CAVE_SALT,
      CarverKind::Ravine => RAVINE_SALT,
    }
  }

  /// The number of starts of one chunk that passed the chance [L779].
  ///
  /// A cave draws 0 to 14 starts, most often few. A ravine makes one
  /// start [L781].
  pub(crate) fn starts(self, rng: &mut Rng) -> u32 {
    match self {
      CarverKind::Cave | CarverKind::ExtraUndergroundCave => {
        let a = rng.below(CAVE_BOUND);
        let b = rng.below(a + 1);
        rng.below(b + 1)
      }
      CarverKind::Ravine => 1,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::CarverKind;
  use haiku_core::Rng;

  #[test]
  fn r368_the_carver_table_is_the_spec_table() {
    assert_eq!(CarverKind::Cave.chance(), 0.15);
    assert_eq!(CarverKind::ExtraUndergroundCave.chance(), 0.07);
    assert_eq!(CarverKind::Ravine.chance(), 0.01);
    assert_eq!(CarverKind::Cave.start_range(), (-56, 180));
    assert_eq!(CarverKind::ExtraUndergroundCave.start_range(), (-56, 47));
    assert_eq!(CarverKind::Ravine.start_range(), (10, 67));
  }

  #[test]
  fn r368_each_carver_has_its_own_salt() {
    let salts: Vec<u64> = CarverKind::ALL.iter().map(|k| k.salt()).collect();
    for (i, a) in salts.iter().enumerate() {
      for b in &salts[i + 1..] {
        assert_ne!(a, b, "two carvers share a stream");
      }
    }
  }

  #[test]
  fn r368_a_cave_makes_at_most_14_starts_mostly_few() {
    let mut rng = Rng::new(5);
    let draws: Vec<u32> = (0..10_000)
      .map(|_| CarverKind::Cave.starts(&mut rng))
      .collect();
    assert!(draws.iter().all(|&n| n <= 14), "a cave made over 14 starts");
    let mean = draws.iter().map(|&n| f64::from(n)).sum::<f64>()
      / draws.len() as f64;
    assert!(mean < 3.0, "starts are not biased toward fewer: {mean}");
  }

  #[test]
  fn r368_a_ravine_makes_one_start() {
    let mut rng = Rng::new(5);
    assert_eq!(CarverKind::Ravine.starts(&mut rng), 1);
  }
}
