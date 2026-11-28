//! StateFlags: yes-or-no facts about a block state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A bit set of state facts read on the hot paths.
///
/// A catalog row sets only the row flags (`ROW_FLAGS`); the registry
/// adds the derived ones (`DERIVED`) from the state itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateFlags(pub u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StateFlags {
  /// No flags.
  pub const NONE: StateFlags = StateFlags(0);
  /// Derived: the block is air.
  pub const AIR: StateFlags = StateFlags(1);
  /// Derived: the collision shape fills the cell.
  pub const FULL_CUBE: StateFlags = StateFlags(1 << 1);
  /// Derived: the collision shape is not empty.
  pub const MOTION_BLOCKING: StateFlags = StateFlags(1 << 2);
  /// Row: placement overwrites it without breaking it (L1771).
  pub const REPLACEABLE: StateFlags = StateFlags(1 << 3);
  /// Row: receives random ticks (L1508).
  pub const RANDOM_TICKS: StateFlags = StateFlags(1 << 4);
  /// Row: falls when unsupported (L1504).
  pub const FALLS: StateFlags = StateFlags(1 << 5);
  /// Derived: holds a water source (`Waterlogged` is true) (L1512).
  pub const WATERLOGGED: StateFlags = StateFlags(1 << 6);
  /// Row: a solid block for spawn and support checks (Spec 8.2.2).
  pub const REDSTONE_CONDUCTOR: StateFlags = StateFlags(1 << 7);
  /// Row: mobs may spawn on top of it (L1675)(L1696)(L1763).
  pub const SPAWNABLE_ON: StateFlags = StateFlags(1 << 8);
  /// Row: entities climb it (L1788).
  pub const CLIMBABLE: StateFlags = StateFlags(1 << 9);
  /// Row: has a block entity (chest, furnace family).
  pub const HAS_BLOCK_ENTITY: StateFlags = StateFlags(1 << 10);
  /// Row: flowing fluid destroys it (L1862).
  pub const WASHABLE: StateFlags = StateFlags(1 << 11);
  /// Derived: has a `Flammability` and is not waterlogged (L2034).
  pub const FLAMMABLE: StateFlags = StateFlags(1 << 12);

  /// The flags a catalog row may set.
  pub const ROW_FLAGS: StateFlags = StateFlags(
    StateFlags::REPLACEABLE.0
      | StateFlags::RANDOM_TICKS.0
      | StateFlags::FALLS.0
      | StateFlags::REDSTONE_CONDUCTOR.0
      | StateFlags::SPAWNABLE_ON.0
      | StateFlags::CLIMBABLE.0
      | StateFlags::HAS_BLOCK_ENTITY.0
      | StateFlags::WASHABLE.0,
  );

  /// The flags the registry derives from each state.
  pub const DERIVED: StateFlags = StateFlags(
    StateFlags::AIR.0
      | StateFlags::FULL_CUBE.0
      | StateFlags::MOTION_BLOCKING.0
      | StateFlags::WATERLOGGED.0
      | StateFlags::FLAMMABLE.0,
  );

  /// The flags of an ordinary solid cube: spawnable and solid.
  pub const SOLID: StateFlags = StateFlags(
    StateFlags::SPAWNABLE_ON.0 | StateFlags::REDSTONE_CONDUCTOR.0,
  );

  /// Whether every flag of `o` is set.
  pub const fn contains(self, o: StateFlags) -> bool {
    self.0 & o.0 == o.0
  }

  /// Whether any flag of `o` is set.
  pub const fn intersects(self, o: StateFlags) -> bool {
    self.0 & o.0 != 0
  }

  /// The flags of both sets.
  pub const fn union(self, o: StateFlags) -> StateFlags {
    StateFlags(self.0 | o.0)
  }

  /// The flags of `self` without those of `o`.
  pub const fn without(self, o: StateFlags) -> StateFlags {
    StateFlags(self.0 & !o.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn row_and_derived_flags_are_disjoint() {
    assert!(!StateFlags::ROW_FLAGS.intersects(StateFlags::DERIVED));
  }

  #[test]
  fn union_and_contains_agree() {
    let f = StateFlags::FALLS.union(StateFlags::WASHABLE);
    assert!(f.contains(StateFlags::FALLS));
    assert!(!f.contains(StateFlags::SOLID));
    assert_eq!(f.without(StateFlags::FALLS), StateFlags::WASHABLE);
  }
}
