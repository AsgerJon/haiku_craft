//! RangeAllocator: which units of a page of the GPU are free.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The holes of a page of `size` units (R583).
///
/// A range takes the smallest hole that it fits in, the first of those of
/// the same size, so that large holes stay large. A range that comes back
/// joins the holes on both sides of it, so no two holes ever touch and a
/// page that lost all its ranges is one hole again.
#[derive(Debug)]
pub(crate) struct RangeAllocator {
  /// The units of the page.
  size: u32,
  /// The length of each hole, by its first unit.
  holes: BTreeMap<u32, u32>,
  /// The same holes as (length, first unit), the shortest first.
  by_length: BTreeSet<(u32, u32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RangeAllocator {
  /// A page of `size` units, all of them free.
  ///
  /// # Panics
  ///
  /// When `size` is 0.
  pub(crate) fn new(size: u32) -> RangeAllocator {
    assert!(size > 0, "a page has units");
    let mut out = RangeAllocator {
      size,
      holes: BTreeMap::new(),
      by_length: BTreeSet::new(),
    };
    out.open(0, size);
    out
  }

  /// Whether no unit of the page is taken.
  pub(crate) fn is_unused(&self) -> bool {
    self.holes.get(&0) == Some(&self.size)
  }

  /// Takes `length` units that follow each other and returns the first,
  /// or None when no hole is that long.
  ///
  /// # Panics
  ///
  /// When `length` is 0.
  pub(crate) fn take(&mut self, length: u32) -> Option<u32> {
    assert!(length > 0, "a range has units");
    let &(room, first) = self.by_length.range((length, 0)..).next()?;
    self.close(first, room);
    if room > length {
      self.open(first + length, room - length);
    }
    Some(first)
  }

  /// Gives back the `length` units from `first` on, which `take` gave.
  ///
  /// # Panics
  ///
  /// When a unit of them is outside the page or free already.
  pub(crate) fn give(&mut self, first: u32, length: u32) {
    let end = first + length;
    assert!(
      length > 0 && end <= self.size,
      "the units {first} to {end} are not in a page of {}",
      self.size
    );
    // The last hole that starts before the end of the range is the only
    // one that could reach into it, since the holes do not overlap.
    let before = self.holes.range(..end).next_back();
    let before = before.map(|(&at, &room)| (at, room));
    let mut start = first;
    if let Some((at, room)) = before {
      assert!(
        at + room <= first,
        "the units {first} to {end} are free already"
      );
      if at + room == first {
        self.close(at, room);
        start = at;
      }
    }
    let mut stop = end;
    if let Some(room) = self.holes.get(&end).copied() {
      self.close(end, room);
      stop = end + room;
    }
    self.open(start, stop - start);
  }

  /// Notes a hole of `length` units from `first` on.
  fn open(&mut self, first: u32, length: u32) {
    self.holes.insert(first, length);
    self.by_length.insert((length, first));
  }

  /// Forgets the hole of `length` units from `first` on.
  fn close(&mut self, first: u32, length: u32) {
    self.holes.remove(&first);
    self.by_length.remove(&(length, first));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rng;

  #[test]
  fn r583_a_range_takes_the_smallest_hole_it_fits_in() {
    let mut page = RangeAllocator::new(100);
    assert!(page.is_unused());
    let ranges = [10, 5, 20, 5, 60].map(|length| page.take(length));
    assert_eq!(ranges, [0, 10, 15, 35, 40].map(Some));
    assert_eq!(page.take(1), None, "the page is full");
    page.give(0, 10);
    page.give(15, 20);
    assert_eq!(page.take(12), Some(15), "the hole of 10 is too short");
    assert_eq!(page.take(7), Some(27), "the hole of 8 before that of 10");
    assert_eq!(page.take(10), Some(0));
    assert_eq!(page.take(2), None, "one unit is left, at 34");
    assert_eq!(page.take(1), Some(34));
    assert!(!page.is_unused());
  }

  #[test]
  fn r583_holes_that_touch_become_one() {
    let mut page = RangeAllocator::new(30);
    for first in [0, 10, 20] {
      assert_eq!(page.take(10), Some(first));
    }
    page.give(0, 10);
    page.give(20, 10);
    assert_eq!(page.take(11), None, "two holes of 10");
    page.give(10, 10);
    assert!(page.is_unused());
    assert_eq!(page.holes.len(), 1);
    assert_eq!(page.by_length.len(), 1);
    assert_eq!(page.take(30), Some(0));
  }

  #[test]
  fn r583_a_page_in_long_use_stays_whole() {
    // Meshes of 1 to 40 units come and go, 200 of them at a time, which
    // take 4,100 units on average: a page of 6,000 always has room.
    let mut page = RangeAllocator::new(6_000);
    let mut rng = Rng::new(583);
    let mut held: Vec<(u32, u32)> = Vec::new();
    for round in 0..20_000 {
      if held.len() == 200 {
        let gone = rng.below(200);
        let (first, length) = held.swap_remove(gone as usize);
        page.give(first, length);
      }
      let length = 1 + rng.below(40);
      let first = page.take(length);
      let first = first.unwrap_or_else(|| panic!("round {round}: no room"));
      held.push((first, length));
    }
    held.sort_unstable();
    for pair in held.windows(2) {
      assert!(pair[0].0 + pair[0].1 <= pair[1].0, "{pair:?} overlap");
    }
    for (first, length) in held {
      page.give(first, length);
    }
    assert!(page.is_unused());
  }

  #[test]
  #[should_panic(expected = "free already")]
  fn r583_a_range_comes_back_once() {
    let mut page = RangeAllocator::new(8);
    let first = page.take(4).expect("the page is empty");
    page.give(first, 4);
    page.give(first, 4);
  }

  #[test]
  #[should_panic(expected = "not in a page")]
  fn r583_a_range_of_another_page_is_refused() {
    RangeAllocator::new(8).give(6, 4);
  }
}
