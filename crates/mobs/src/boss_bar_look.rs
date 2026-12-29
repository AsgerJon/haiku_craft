//! BossBarLook: how a bar at the top of the screen is drawn
//! (docs/dragon_design.md, 10.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The looks of a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossBarLook {
  /// Hers in phase one: steel, with four studs and a padlock.
  Locked {
    /// The studs that are lit, one bit for each tower that stands.
    studs: u8,
    /// How far the padlock is out of its place: 0 for shut, and more for
    /// each unit that it has jumped up or fallen down.
    lock: u8,
  },
  /// Hers in phase two: six pieces.
  Pieces {
    /// The pieces that are left, 0 to 6.
    left: u8,
    /// How many units the piece that was lost last has fallen; 0 for none
    /// that falls.
    falls: u8,
  },
  /// That of a crystal which floats or falls.
  Crystal,
  /// That of a crystal whose time runs down.
  Clock {
    /// Whether it trembles, in its last seconds.
    trembles: bool,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
