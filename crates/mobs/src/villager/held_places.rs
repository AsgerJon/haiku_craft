//! HeldPlaces: the bed, the job site and the bell one villager holds
//! (villager document, 4.1 and section 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::PlaceKind;
use haiku_core::{BinReader, BinWriter, BlockPos, Codec, CodecError};

use super::optional::{read_optional, write_optional};
use super::wanted_site::WantedSite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The claimed places of one villager, as it remembers them (villager
/// document, 4.1: "At most one bed, one job site and one gathering site,
/// plus one provisional job site"; R574).
///
/// This is what a villager believes. Who really holds a place is kept by
/// the `Claims` of the store: a place that was destroyed is free for others
/// at once, and its owner learns of it later (5.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldPlaces {
  /// The head half of its bed.
  pub bed: Option<BlockPos>,
  /// Its job site.
  pub site: Option<BlockPos>,
  /// Its bell, the gathering site.
  pub bell: Option<BlockPos>,
  /// The job site it is on its way to claim (5.2).
  pub wanted: Option<WantedSite>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HeldPlaces {
  /// Every cell it holds, the provisional job site included, each with the
  /// number of villagers that can hold such a place (5.1).
  pub fn claims(&self) -> Vec<(BlockPos, usize)> {
    let alone = PlaceKind::Bed.room();
    let shared = PlaceKind::Bell.room();
    [
      self.bed.map(|at| (at, alone)),
      self.site.map(|at| (at, alone)),
      self.wanted.map(|wanted| (wanted.at, alone)),
      self.bell.map(|at| (at, shared)),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Forgets the place at `at`, whichever it is.
  pub(crate) fn lose(&mut self, at: BlockPos) {
    for place in [&mut self.bed, &mut self.site, &mut self.bell] {
      if *place == Some(at) {
        *place = None;
      }
    }
    if self.wanted.is_some_and(|wanted| wanted.at == at) {
      self.wanted = None;
    }
  }

  /// Writes the four places, each with a flag in front: bed, job site,
  /// bell, and the wanted site with its time (R574).
  pub(super) fn encode(&self, w: &mut BinWriter) {
    for place in [self.bed, self.site, self.bell] {
      write_optional(w, place, |w, at| at.encode(w));
    }
    write_optional(w, self.wanted, |w, wanted| {
      wanted.at.encode(w);
      w.u64(wanted.since);
    });
  }

  /// Reads what `encode` wrote.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data or a flag that is neither 0 nor 1.
  pub(super) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<HeldPlaces, CodecError> {
    let bed = read_optional(r, BlockPos::decode)?;
    let site = read_optional(r, BlockPos::decode)?;
    let bell = read_optional(r, BlockPos::decode)?;
    let wanted = read_optional(r, |r| {
      let at = BlockPos::decode(r)?;
      let since = r.u64()?;
      Ok(WantedSite { at, since })
    })?;
    Ok(HeldPlaces {
      bed,
      site,
      bell,
      wanted,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r574_a_bell_is_shared_and_the_other_places_are_not() {
    let at = |x: i32| BlockPos::new(x, 64, 0);
    let held = HeldPlaces {
      bed: Some(at(1)),
      site: None,
      bell: Some(at(3)),
      wanted: Some(WantedSite { at: at(4), since: 9 }),
    };
    assert_eq!(held.claims(), vec![(at(1), 1), (at(4), 1), (at(3), 32)]);
    assert!(HeldPlaces::default().claims().is_empty());
  }

  #[test]
  fn r574_a_lost_place_is_forgotten_and_the_others_stay() {
    let at = |x: i32| BlockPos::new(x, 64, 0);
    let mut held = HeldPlaces {
      bed: Some(at(1)),
      site: Some(at(2)),
      bell: Some(at(3)),
      wanted: Some(WantedSite { at: at(4), since: 9 }),
    };
    held.lose(at(5));
    assert_eq!(held.claims().len(), 4, "nothing stands there");
    held.lose(at(4));
    assert_eq!(held.wanted, None);
    held.lose(at(1));
    held.lose(at(3));
    let want = HeldPlaces {
      site: Some(at(2)),
      ..HeldPlaces::default()
    };
    assert_eq!(held, want);
  }
}
