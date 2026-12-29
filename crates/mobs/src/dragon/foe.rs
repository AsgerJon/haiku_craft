//! Foe: the player as the dragon knows him (docs/dragon_design.md, 14.4;
//! R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A step longer than this many blocks is none that he has made on his own
/// feet or wings (APPROX, R645).
const SET_DOWN: f64 = 4.0;

/// The lower end of his body over his feet (APPROX, docs/dragon_design.md,
/// 6.5).
pub(crate) const SHINS: Vec3 = Vec3::new(0.0, 0.3, 0.0);

/// The upper end of it (APPROX, the same).
pub(crate) const BREAST: Vec3 = Vec3::new(0.0, 1.5, 0.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the fight knows of the player in one tick. There is none when he is
/// dead, away, a spectator or under the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
  /// His feet at the beginning of the tick.
  pub before: Vec3,
  /// His feet at the end of it.
  pub feet: Vec3,
  /// His eye at the end of it.
  pub eye: Vec3,
  /// The way he looks, 1 long.
  pub look: Vec3,
  /// How far his hand reaches, in blocks.
  pub reach: f64,
  /// The tower whose box he is in, 0 to 3, as long as its crystal has not
  /// blown up.
  pub inside: Option<usize>,
  /// Whether he strikes in this tick.
  pub swings: bool,
  /// How far the first block lies on the way that he looks, if there is one
  /// within his reach.
  pub blocked_at: Option<f64>,
  /// Whether the game is a peaceful one, in which she does not shoot.
  pub peaceful: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Foe {
  /// What he runs in a tick, level. One who was set down elsewhere has not
  /// run at all.
  pub(crate) fn run(&self) -> Vec3 {
    let step = self.feet - self.before;
    let level = Vec3::new(step.x, 0.0, step.z);
    if level.length() > SET_DOWN {
      Vec3::ZERO
    } else {
      level
    }
  }

  /// His eye at the beginning of the tick.
  pub(crate) fn eye_before(&self) -> Vec3 {
    self.eye - (self.feet - self.before)
  }

  /// His body from the shins to the breast at the end of the tick, which is
  /// what she and her fire meet (6.5).
  pub(crate) fn body(&self) -> (Vec3, Vec3) {
    (self.feet + SHINS, self.feet + BREAST)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
