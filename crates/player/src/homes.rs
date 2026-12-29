//! Homes: every bed and anchor to which a dream can lead the player back
//! (docs/aether_design.md, 7 and 9.1; R618).
//!
//! They stand in the player's file beside the one respawn point that is
//! there today, and take nothing from it: a death goes by
//! `Player::respawn` alone, as before.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};

use crate::home::Home;
use crate::respawn_point::RespawnPoint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The homes of a player, each bed and each anchor once (R618).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Homes {
  /// The one used last at the end.
  list: Vec<Home>,
  /// Whether the file came from a version that knew one point only. The
  /// screen of the bath tells him then why his other beds are missing.
  pub older: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `home` stands at the cell `pos` of `dimension`.
fn is_at(home: &Home, dimension: DimensionId, pos: BlockPos) -> bool {
  home.point.dimension == dimension && home.point.pos == pos
}

impl Homes {
  /// The most homes that are kept (APPROX, R618).
  pub const MOST: usize = 64;

  /// What a file without homes says of them: its respawn point `point` is
  /// the only one, and nobody knows its day (9.1).
  pub(crate) fn of_older_file(point: Option<RespawnPoint>) -> Homes {
    Homes {
      list: point
        .into_iter()
        .map(|point| Home { point, day: None })
        .collect(),
      older: point.is_some(),
    }
  }

  /// Keeps `home` as the one used last, in the place of one with the same
  /// dimension and cell. When there are `MOST` others, the one goes that
  /// was not used for the longest time.
  pub fn note(&mut self, home: Home) {
    self.forget(home.point.dimension, home.point.pos);
    if self.list.len() == Homes::MOST {
      self.list.remove(0);
    }
    self.list.push(home);
  }

  /// Takes the home at the cell `pos` of `dimension` out of the list.
  /// Returns whether there was one.
  pub fn forget(&mut self, dimension: DimensionId, pos: BlockPos) -> bool {
    let before = self.list.len();
    self.list.retain(|home| !is_at(home, dimension, pos));
    self.list.len() < before
  }

  /// The home at the cell `pos` of `dimension`, if he has one there.
  pub fn at(&self, dimension: DimensionId, pos: BlockPos) -> Option<&Home> {
    self.list.iter().find(|home| is_at(home, dimension, pos))
  }

  /// The homes, the one used last first.
  pub fn latest_first(&self) -> impl Iterator<Item = &Home> {
    self.list.iter().rev()
  }

  /// The homes in the order of the file, the one used last at the end.
  pub(crate) fn oldest_first(&self) -> &[Home] {
    &self.list
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The home in the bed at x `x`, used on `day`.
  fn bed(x: i32, day: u64) -> Home {
    Home {
      point: RespawnPoint::bed(BlockPos::new(x, 64, 0), 0.0),
      day: Some(day),
    }
  }

  /// The x of each home, the one used last first.
  fn order(homes: &Homes) -> Vec<i32> {
    homes.latest_first().map(|home| home.point.pos.x).collect()
  }

  #[test]
  fn r618_a_home_that_is_used_again_comes_to_the_front() {
    let mut homes = Homes::default();
    for (x, day) in [(1, 0), (2, 1), (3, 2), (1, 5)] {
      homes.note(bed(x, day));
    }
    assert_eq!(order(&homes), [1, 3, 2]);
    let at = BlockPos::new(1, 64, 0);
    let found = homes.at(DimensionId::Overworld, at);
    assert_eq!(found, Some(&bed(1, 5)), "with the day of its last use");
    // An anchor in the same cell of the Nether is another home.
    assert_eq!(homes.at(DimensionId::Nether, at), None);
    let anchor = Home {
      point: RespawnPoint::anchor(at, 0.0),
      day: Some(6),
    };
    homes.note(anchor);
    assert_eq!(order(&homes), [1, 1, 3, 2]);
    assert!(homes.forget(DimensionId::Overworld, at));
    assert!(!homes.forget(DimensionId::Overworld, at), "it is gone");
    assert_eq!(homes.at(DimensionId::Nether, at), Some(&anchor));
    assert_eq!(order(&homes), [1, 3, 2]);
  }

  #[test]
  fn r618_a_65th_home_takes_the_place_of_the_oldest() {
    let mut homes = Homes::default();
    let most = i32::try_from(Homes::MOST).expect("a short list");
    for x in 0..most {
      homes.note(bed(x, 1));
    }
    // The first one was used again since, so the second is the oldest.
    homes.note(bed(0, 2));
    assert_eq!(homes.latest_first().count(), Homes::MOST);
    homes.note(bed(most, 3));
    let kept = order(&homes);
    assert_eq!(kept.len(), Homes::MOST);
    assert_eq!(kept[..2], [most, 0]);
    assert!(!kept.contains(&1), "{kept:?}");
    assert_eq!(kept.last(), Some(&2));
    // One that he has already takes no place from anybody.
    homes.note(bed(5, 4));
    assert_eq!(homes.latest_first().count(), Homes::MOST);
    assert_eq!(order(&homes).last(), Some(&2));
  }
}
