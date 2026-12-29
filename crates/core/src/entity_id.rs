//! EntityId: the identity of an entity in a session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The identity of one entity for the length of a session.
///
/// Architecture section 4.5: ids are handed out from 1, never reused
/// in a session, and never saved; 0 names the player. Derives
/// `PartialOrd, Ord` for the id-ordered entity map (section 3.0, R55).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u32);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityId {
  /// The player, so damage credit and arrow owners can name it.
  ///
  /// Architecture section 4.5: `EntityId::PLAYER` is 0, and other ids
  /// are handed out from 1.
  pub const PLAYER: EntityId = EntityId(0);

  /// The dragon, who is a part of the fight and no entity of the store
  /// (docs/dragon_design.md, 1 and 14.1; R640). Damage credit names her
  /// by it. The store never gives this id out: it ends one below.
  pub const DRAGON: EntityId = EntityId(u32::MAX);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn player_is_id_0_and_sorts_first() {
    assert_eq!(EntityId::PLAYER, EntityId(0));
    assert!(EntityId::PLAYER < EntityId(1));
    let mut ids = vec![EntityId(7), EntityId(2), EntityId::PLAYER];
    ids.sort();
    assert_eq!(ids, vec![EntityId(0), EntityId(2), EntityId(7)]);
  }

  #[test]
  fn r640_the_dragon_has_the_last_id_of_all() {
    assert_eq!(EntityId::DRAGON.0.checked_add(1), None);
    assert_ne!(EntityId::DRAGON, EntityId::PLAYER);
  }
}
