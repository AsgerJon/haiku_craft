//! Stance: what the fight wants of the body of the dragon in one tick
//! (docs/dragon_design.md, 6.1; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use super::course::Course;
use super::manner::Manner;
use super::room::Room;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Everything that `Dragon::hold` goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stance {
  /// What she does with herself.
  pub(crate) manner: Manner,
  /// How she flies at the end of the tick.
  pub(crate) course: Course,
  /// Which way she will fly in a moment, 1 long: her head goes ahead of her.
  pub(crate) soon: Vec3,
  /// The way that she turns her body to instead of the one that she flies.
  pub(crate) toward: Option<Vec3>,
  /// His eye, when her head follows him.
  pub(crate) him: Option<Vec3>,
  /// Whether the plates before her heart are to stand open.
  pub(crate) open: bool,
  /// Whether she is angry.
  pub(crate) angry: bool,
  /// How far her jaw opens for a fireball, 0 to 1.
  pub(crate) jaw: f64,
  /// Whether a beat of her heart begins.
  pub(crate) beats: bool,
  /// How much room she has here and in the next moment.
  pub(crate) room: Room,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
