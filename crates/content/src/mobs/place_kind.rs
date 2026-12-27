//! PlaceKind: the kinds of place a villager can claim (villager document,
//! section 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BedPart, BlockKind, BlockRegistry, BlockStateId, Profession, PropertyKey,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a villager looks for a bed, a job site and a gathering site, in
/// cells (villager document, section 5).
pub const PLACE_RANGE: i32 = 48;

/// How many villagers can hold one bell (5.1, marked (V) there).
const BELL_ROOM: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a villager can claim (villager document, 5.1; R574).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlaceKind {
  /// A bed of any colour, by its head half.
  Bed,
  /// The job site of a profession (6.1).
  JobSite(Profession),
  /// A bell, the gathering site.
  Bell,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlaceKind {
  /// What a villager can claim in a cell that holds `s`, or `None`.
  ///
  /// Only the head half of a bed is a place, so that a bed counts once. It
  /// is also the half that names the bed a player sleeps in.
  ///
  /// This runs for the cells of every chunk that is loaded, so it is one
  /// match and no search through the professions. A test ties its rows to
  /// `Profession::job_site`.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn of_state(
    blocks: &BlockRegistry,
    s: BlockStateId,
  ) -> Option<PlaceKind> {
    let profession = match blocks.kind_of(s) {
      BlockKind::Bed(_) => {
        let part = blocks.value(s, PropertyKey::BedPart);
        let head = part == Some(BedPart::Head.index());
        return head.then_some(PlaceKind::Bed);
      }
      BlockKind::Bell => return Some(PlaceKind::Bell),
      BlockKind::BlastFurnace => Profession::Armorer,
      BlockKind::Smoker => Profession::Butcher,
      BlockKind::CartographyTable => Profession::Cartographer,
      BlockKind::BrewingStand => Profession::Cleric,
      BlockKind::Composter => Profession::Farmer,
      BlockKind::Barrel => Profession::Fisherman,
      BlockKind::FletchingTable => Profession::Fletcher,
      BlockKind::Cauldron => Profession::Leatherworker,
      BlockKind::Lectern => Profession::Librarian,
      BlockKind::Stonecutter => Profession::Mason,
      BlockKind::Loom => Profession::Shepherd,
      BlockKind::SmithingTable => Profession::Toolsmith,
      BlockKind::Grindstone => Profession::Weaponsmith,
      _ => return None,
    };
    Some(PlaceKind::JobSite(profession))
  }

  /// How many villagers can hold one such place (5.1): one, and 32 a bell.
  pub fn room(self) -> usize {
    match self {
      PlaceKind::Bed | PlaceKind::JobSite(_) => 1,
      PlaceKind::Bell => BELL_ROOM,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Content, DyeColor};

  /// What a villager can claim in the default state of `kind`.
  fn place_of(kind: BlockKind) -> Option<PlaceKind> {
    let blocks = &Content::get().blocks;
    PlaceKind::of_state(blocks, blocks.default_state(kind))
  }

  #[test]
  fn r574_each_job_site_is_the_place_of_its_profession() {
    // Villager document 6.1.
    for p in Profession::ALL {
      let place = place_of(p.job_site());
      assert_eq!(place, Some(PlaceKind::JobSite(p)), "{p:?}");
    }
  }

  #[test]
  fn r574_only_job_sites_beds_and_bells_are_places() {
    // Every state of every block: a job site in any state, a bed by its
    // head half, a bell, and nothing else.
    let blocks = &Content::get().blocks;
    for index in 0..blocks.state_count() {
      let index = u16::try_from(index).expect("the states fit a u16");
      let s = BlockStateId(index);
      let kind = blocks.kind_of(s);
      let head = Some(BedPart::Head.index());
      let want = match Profession::for_job_site(kind) {
        Some(p) => Some(PlaceKind::JobSite(p)),
        None if kind == BlockKind::Bell => Some(PlaceKind::Bell),
        None if matches!(kind, BlockKind::Bed(_)) => {
          (blocks.value(s, PropertyKey::BedPart) == head)
            .then_some(PlaceKind::Bed)
        }
        None => None,
      };
      assert_eq!(PlaceKind::of_state(blocks, s), want, "{kind:?}");
    }
  }

  #[test]
  fn r574_a_bed_counts_once_by_its_head_half() {
    let blocks = &Content::get().blocks;
    let bed = blocks.default_state(BlockKind::Bed(DyeColor::Blue));
    let half = |part: BedPart| {
      let s = blocks.with_value(bed, PropertyKey::BedPart, part.index());
      PlaceKind::of_state(blocks, s)
    };
    assert_eq!(half(BedPart::Head), Some(PlaceKind::Bed));
    assert_eq!(half(BedPart::Foot), None);
  }

  #[test]
  fn r574_a_bell_has_room_for_32_and_the_others_for_one() {
    // Villager document 5.1.
    assert_eq!(PlaceKind::Bell.room(), 32);
    assert_eq!(PlaceKind::Bed.room(), 1);
    assert_eq!(PlaceKind::JobSite(Profession::Mason).room(), 1);
  }
}
