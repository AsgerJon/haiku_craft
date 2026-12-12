//! RecordChange: one change of the stronghold record (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One change that was made to a `StrongholdRecord`, in the order made.
///
/// The record keeps these in a list that the session drains once each
/// tick, so that the code that opens a ward or lights a room reacts to a
/// change exactly once (R532). A call that changes nothing, such as
/// granting a credit that is already held, adds no entry. Sites are the
/// site index, 0 to 127; levels are 1 to 5; arenas are 0 first rank, 1
/// second rank, 2 champion; places are 0 to 4 the staging halls, 5 the
/// camp, 6 the sanctuary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordChange {
  /// A credit was granted.
  Granted {
    /// The site index.
    site: u32,
    /// The level, 1 to 5.
    level: u8,
    /// The arena, 0 to 2.
    arena: u8,
  },
  /// A credit was taken away.
  Revoked {
    /// The site index.
    site: u32,
    /// The level, 1 to 5.
    level: u8,
    /// The arena, 0 to 2.
    arena: u8,
  },
  /// The reward of a level was paid.
  Paid {
    /// The site index.
    site: u32,
    /// The level, 1 to 5.
    level: u8,
  },
  /// The portal of the deep hall was revealed.
  Revealed {
    /// The site index.
    site: u32,
  },
  /// The kit of a provision place was drawn.
  KitTaken {
    /// The site index.
    site: u32,
    /// The place, 0 to 6.
    place: u8,
  },
  /// Every provision place of the stronghold holds a fresh kit again.
  KitsRenewed {
    /// The site index.
    site: u32,
  },
  /// The whole record of the stronghold was cleared.
  Reset {
    /// The site index.
    site: u32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RecordChange {
  /// The site index the change belongs to.
  pub fn site(&self) -> u32 {
    match *self {
      RecordChange::Granted { site, .. }
      | RecordChange::Revoked { site, .. }
      | RecordChange::Paid { site, .. }
      | RecordChange::Revealed { site }
      | RecordChange::KitTaken { site, .. }
      | RecordChange::KitsRenewed { site }
      | RecordChange::Reset { site } => site,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::RecordChange;

  #[test]
  fn r532_every_change_names_its_site() {
    let all = [
      RecordChange::Granted {
        site: 9,
        level: 1,
        arena: 0,
      },
      RecordChange::Revoked {
        site: 9,
        level: 1,
        arena: 0,
      },
      RecordChange::Paid { site: 9, level: 2 },
      RecordChange::Revealed { site: 9 },
      RecordChange::KitTaken { site: 9, place: 3 },
      RecordChange::KitsRenewed { site: 9 },
      RecordChange::Reset { site: 9 },
    ];
    assert!(all.iter().all(|c| c.site() == 9));
  }
}
