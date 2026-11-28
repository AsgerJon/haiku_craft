//! SetBlockFlags: the follow-up work a block write triggers.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The follow-up work of `World::set_block`, as a bit set.
///
/// `NEIGHBORS` runs shape updates, survival checks, and scheduled
/// ticks for the cell and its six neighbours; `LIGHT` queues the cell
/// for light propagation. Chunk dirtiness, heightmaps, section
/// revisions, and `BlockEntityLost` follow every write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SetBlockFlags(pub u8);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SetBlockFlags {
  /// Shape updates, survival checks, and scheduled ticks (architecture
  /// section 3.3).
  pub const NEIGHBORS: SetBlockFlags = SetBlockFlags(1);
  /// Light propagation (architecture section 3.3).
  pub const LIGHT: SetBlockFlags = SetBlockFlags(1 << 1);
  /// Both `NEIGHBORS` and `LIGHT` (architecture section 3.3).
  pub const DEFAULT: SetBlockFlags =
    SetBlockFlags(SetBlockFlags::NEIGHBORS.0 | SetBlockFlags::LIGHT.0);
  /// No follow-up work: a raw write (architecture section 3.3).
  pub const RAW: SetBlockFlags = SetBlockFlags(0);

  /// Whether every flag of `o` is set.
  pub(crate) fn contains(self, o: SetBlockFlags) -> bool {
    self.0 & o.0 == o.0
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn default_is_both_and_raw_is_none() {
    let d = SetBlockFlags::DEFAULT;
    assert!(d.contains(SetBlockFlags::NEIGHBORS));
    assert!(d.contains(SetBlockFlags::LIGHT));
    assert!(!SetBlockFlags::RAW.contains(SetBlockFlags::LIGHT));
    assert!(!SetBlockFlags::LIGHT.contains(SetBlockFlags::NEIGHBORS));
  }
}
