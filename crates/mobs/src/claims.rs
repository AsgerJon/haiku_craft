//! Claims: who holds which bed, job site and bell (villager document,
//! section 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::{BlockPos, ChunkPos, EntityId, SectionPos};

use crate::claim_holder::ClaimHolder;
use crate::villager::held_places::HeldPlaces;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The holders of every claimed place, provisional job sites included
/// (villager document, 5.1 and 5.2; R574).
///
/// It is not saved. Each villager keeps its own places (`HeldPlaces`), and
/// claims them again when its chunk loads. The document wants no stored
/// village (5.5): a village is what `is_village` answers from the claims.
#[derive(Clone, Debug, Default)]
pub(crate) struct Claims {
  /// The holders of each claimed cell, never an empty list.
  holders: HashMap<BlockPos, Vec<ClaimHolder>>,
  /// The number of claimed cells in each section that has one.
  centres: HashMap<SectionPos, u32>,
  /// The cells that the villagers of an unloaded chunk hold.
  shelved: HashMap<ChunkPos, Vec<BlockPos>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Claims {
  /// Whether `at`, a place that `room` villagers can hold, can be claimed.
  pub(crate) fn has_room(&self, at: BlockPos, room: usize) -> bool {
    self.holders.get(&at).map_or(0, Vec::len) < room
  }

  /// Whether the villager `id` holds `at`.
  pub(crate) fn holds(&self, at: BlockPos, id: EntityId) -> bool {
    let me = ClaimHolder::Live(id);
    self.holders.get(&at).is_some_and(|list| list.contains(&me))
  }

  /// Claims `at`, a place that `room` villagers can hold, for `id`. It
  /// counts at once, so a villager that looks later in the same tick finds
  /// it taken. Returns false, and changes nothing, when it is full. A
  /// villager that holds it already keeps it.
  pub(crate) fn take(
    &mut self,
    at: BlockPos,
    room: usize,
    id: EntityId,
  ) -> bool {
    if self.holds(at, id) {
      return true;
    }
    if !self.has_room(at, room) {
      return false;
    }
    let list = self.holders.entry(at).or_default();
    if list.is_empty() {
      *self.centres.entry(at.section()).or_default() += 1;
    }
    list.push(ClaimHolder::Live(id));
    true
  }

  /// Ends the claim of `id` on `at`, if it has one.
  pub(crate) fn release(&mut self, at: BlockPos, id: EntityId) {
    self.strike(at, ClaimHolder::Live(id));
  }

  /// Ends every claim on `at`, since the block that stood there is gone.
  pub(crate) fn drop_place(&mut self, at: BlockPos) {
    if self.holders.remove(&at).is_none() {
      return;
    }
    let section = at.section();
    let count = self
      .centres
      .get_mut(&section)
      .expect("a claimed place counts in its section");
    *count -= 1;
    if *count == 0 {
      self.centres.remove(&section);
    }
  }

  /// Keeps the claims of `id` on the places `held` while the villager is
  /// saved with `chunk` and out of the store. A place it believes in and
  /// does not hold any more is left alone.
  pub(crate) fn shelve(
    &mut self,
    held: HeldPlaces,
    id: EntityId,
    chunk: ChunkPos,
  ) {
    let me = ClaimHolder::Live(id);
    for (at, _) in held.claims() {
      let Some(list) = self.holders.get_mut(&at) else {
        continue;
      };
      if let Some(mine) = list.iter_mut().find(|holder| **holder == me) {
        *mine = ClaimHolder::Stored(chunk);
        self.shelved.entry(chunk).or_default().push(at);
      }
    }
  }

  /// Ends the claims that `shelve` kept for `chunk`, whose villagers are
  /// back and claim their places again one by one.
  pub(crate) fn unshelve(&mut self, chunk: ChunkPos) {
    let Some(places) = self.shelved.remove(&chunk) else {
      return;
    };
    for at in places {
      self.strike(at, ClaimHolder::Stored(chunk));
    }
  }

  /// Whether `section` is part of a village (5.5): it or one of the 26
  /// sections around it holds a claimed place.
  ///
  /// APPROX: a provisional job site counts as a claimed place.
  pub(crate) fn is_village(&self, section: SectionPos) -> bool {
    let around = -1..=1;
    around.clone().any(|dx| {
      around.clone().any(|dy| {
        around.clone().any(|dz| {
          self.centres.contains_key(&SectionPos {
            x: section.x + dx,
            y: section.y + dy,
            z: section.z + dz,
          })
        })
      })
    })
  }

  /// The claimed place nearest to `from`, ties by x, y, z, whoever holds
  /// it, for a villager outside a village (5.5).
  pub(crate) fn nearest(&self, from: BlockPos) -> Option<BlockPos> {
    self
      .holders
      .keys()
      .copied()
      .min_by_key(|p| (p.distance_sq(from), p.x, p.y, p.z))
  }

  /// Takes `holder` off the list of `at`, wherever it stands in it.
  fn strike(&mut self, at: BlockPos, holder: ClaimHolder) {
    let Some(list) = self.holders.get_mut(&at) else {
      return;
    };
    list.retain(|&other| other != holder);
    if list.is_empty() {
      self.drop_place(at);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::PlaceKind;

  /// The villager with the id `n`.
  fn id(n: u32) -> EntityId {
    EntityId(n)
  }

  #[test]
  fn r574_a_bed_has_one_holder_and_a_bell_32() {
    // Villager document 5.1.
    let bed = BlockPos::new(3, 64, 3);
    let bell = BlockPos::new(9, 64, 9);
    let mut claims = Claims::default();
    assert!(claims.take(bed, PlaceKind::Bed.room(), id(1)));
    assert!(claims.take(bed, 1, id(1)), "its own bed stays its own");
    assert!(!claims.take(bed, 1, id(2)));
    assert!(claims.holds(bed, id(1)) && !claims.holds(bed, id(2)));
    let room = PlaceKind::Bell.room();
    for n in 1..=32 {
      assert!(claims.take(bell, room, id(n)), "villager {n}");
    }
    assert!(!claims.has_room(bell, room));
    assert!(!claims.take(bell, room, id(33)), "the 33rd finds no room");
    claims.release(bell, id(7));
    assert!(claims.take(bell, room, id(33)));
  }

  #[test]
  fn r574_a_dropped_place_is_free_and_leaves_no_village() {
    let bed = BlockPos::new(3, 64, 3);
    let bell = BlockPos::new(4, 64, 3);
    let mut claims = Claims::default();
    assert!(claims.take(bed, 1, id(1)));
    assert!(claims.take(bell, 32, id(1)));
    assert!(claims.take(bell, 32, id(2)));
    claims.drop_place(bell);
    assert!(!claims.holds(bell, id(1)) && !claims.holds(bell, id(2)));
    assert!(claims.is_village(bed.section()), "the bed is left");
    claims.release(bed, id(2));
    assert!(claims.holds(bed, id(1)), "another's release does nothing");
    claims.release(bed, id(1));
    assert!(!claims.is_village(bed.section()));
    assert_eq!(claims.nearest(bed), None);
  }

  #[test]
  fn r574_a_village_is_the_section_of_a_claim_and_the_26_around_it() {
    // Villager document 5.5.
    let mut claims = Claims::default();
    let at = BlockPos::new(5, 70, -20);
    assert!(claims.take(at, 1, id(1)));
    let centre = at.section();
    let mut inside = 0;
    for dx in -2..=2 {
      for dy in -2..=2 {
        for dz in -2..=2 {
          let section = SectionPos {
            x: centre.x + dx,
            y: centre.y + dy,
            z: centre.z + dz,
          };
          inside += u32::from(claims.is_village(section));
        }
      }
    }
    assert_eq!(inside, 27);
  }

  #[test]
  fn r574_claims_wait_for_a_villager_that_is_away_with_its_chunk() {
    let bed = BlockPos::new(3, 64, 3);
    let bell = BlockPos::new(40, 64, 3);
    let chunk = ChunkPos::new(0, 0);
    let held = HeldPlaces {
      bed: Some(bed),
      bell: Some(bell),
      ..HeldPlaces::default()
    };
    let mut claims = Claims::default();
    for n in [1, 2] {
      assert!(claims.take(bell, 2, id(n)));
    }
    assert!(claims.take(bed, 1, id(1)));
    claims.shelve(held, id(1), chunk);
    // The second one believes in the bed of the first, and gains nothing.
    claims.shelve(held, id(2), chunk);
    assert!(!claims.has_room(bed, 1), "nobody takes the bed meanwhile");
    assert!(!claims.has_room(bell, 2));
    claims.unshelve(ChunkPos::new(1, 0));
    assert!(!claims.has_room(bed, 1), "another chunk came back");
    claims.unshelve(chunk);
    assert!(claims.has_room(bed, 1) && claims.has_room(bell, 1));
    assert!(claims.take(bed, 1, id(8)), "it is back under a new id");
  }

  #[test]
  fn r574_the_nearest_claimed_place_is_found_in_a_fixed_order() {
    let mut claims = Claims::default();
    for x in [30, -10, 10] {
      assert!(claims.take(BlockPos::new(x, 64, 0), 1, id(1)));
    }
    let from = BlockPos::new(0, 64, 0);
    assert_eq!(claims.nearest(from), Some(BlockPos::new(-10, 64, 0)));
  }
}
