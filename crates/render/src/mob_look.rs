//! MobLook: which of the pictures and models of its kind a creature is
//! drawn with (R571).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Coat, MobKind};
use haiku_mobs::Mob;

use crate::baby_model::{baby_boxes, baby_sheet};
use crate::coat_model::coat_boxes;
use crate::creature_model::{sheet_units, ModelBox};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One look of a kind of creature: its age and its coat (R571).
///
/// The grown creature in the temperate coat is the plain look, whose
/// picture is the one of its kind (R437) and whose boxes are those of
/// `creature_model.rs` (R557). Every other look has a sheet of its own in
/// a resource pack: the baby sheets, the cold and the warm coats of the
/// pig, the cow and the chicken, and the brown mooshroom (R596), whose
/// plain look is the red one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MobLook {
  /// The kind of the creature.
  pub kind: MobKind,
  /// Whether the creature is a baby.
  pub baby: bool,
  /// The coat the creature wears.
  pub coat: Coat,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobLook {
  /// The look of the creature `mob` as it is.
  pub(crate) fn of(mob: &Mob) -> MobLook {
    MobLook {
      kind: mob.kind,
      baby: mob.is_baby(),
      coat: mob.coat(),
    }
  }

  /// Whether this is the grown creature in the temperate coat.
  pub fn is_plain(self) -> bool {
    !self.baby && self.coat == Coat::Temperate
  }

  /// Every look but the plain ones that has a model: the baby of each
  /// friendly kind, the grown and the baby pig, cow and chicken in the
  /// cold and in the warm coat, and the grown and the baby mooshroom in the
  /// brown one (R596). They are in the order of `MobKind::ALL`,
  /// the grown looks of a kind before its babies, and in the order of
  /// `Coat::ALL` within an age.
  pub fn all() -> Vec<MobLook> {
    let mut looks = Vec::new();
    for kind in MobKind::ALL {
      for baby in [false, true] {
        for coat in Coat::ALL {
          let look = MobLook { kind, baby, coat };
          if !look.is_plain() && look.model().is_some() {
            looks.push(look);
          }
        }
      }
    }
    looks
  }

  /// The width in units of the sheet of the look and its boxes, or None
  /// for a look that has no model: a coat that its kind does not wear, a
  /// baby of a kind without a baby sheet, and every look of a kind whose
  /// model is elsewhere.
  pub(crate) fn model(self) -> Option<(u32, Vec<ModelBox>)> {
    if !self.coat.fits(self.kind) {
      return None;
    }
    if self.baby {
      let (width, _) = baby_sheet(self.kind)?;
      // The baby sheets of the coats are laid out alike.
      return Some((width, baby_boxes(self.kind)?));
    }
    let boxes = coat_boxes(self.kind, self.coat)?;
    Some((sheet_units(self.kind), boxes))
  }

  /// The looks to draw a creature of this look with, the nearest first:
  /// the look itself, then the baby in the temperate coat, then the grown
  /// creature in its coat. A look without a picture gives way to the next,
  /// and the plain look ends the list for every creature.
  pub(crate) fn nearest(self) -> [MobLook; 3] {
    let temperate = MobLook {
      coat: Coat::Temperate,
      ..self
    };
    let grown = MobLook {
      baby: false,
      ..self
    };
    [self, temperate, grown]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r571_there_are_twenty_eight_looks_with_a_sheet_of_their_own() {
    let looks = MobLook::all();
    // Fourteen babies, the cold and the warm coat of three kinds at two
    // ages, and the brown mooshroom at two ages (R596).
    assert_eq!(looks.len(), 14 + 3 * 2 * 2 + 2);
    assert!(looks.iter().all(|look| !look.is_plain()));
    let first = MobLook {
      kind: MobKind::Pig,
      baby: false,
      coat: Coat::Cold,
    };
    assert_eq!(looks[0], first);
    let lamb = MobLook {
      kind: MobKind::Sheep,
      baby: true,
      coat: Coat::Temperate,
    };
    assert!(looks.contains(&lamb));
    let cold_lamb = MobLook {
      coat: Coat::Cold,
      ..lamb
    };
    assert!(!looks.contains(&cold_lamb), "a sheep has no coats");
  }

  #[test]
  fn r571_a_baby_has_the_sheet_and_the_boxes_of_its_baby_sheet() {
    let calf = MobLook {
      kind: MobKind::Cow,
      baby: true,
      coat: Coat::Warm,
    };
    let (width, boxes) = calf.model().expect("a calf has a model");
    assert_eq!(width, 64);
    assert_eq!(Some(boxes), baby_boxes(MobKind::Cow));
    let piglet = MobLook {
      kind: MobKind::Pig,
      ..calf
    };
    assert_eq!(piglet.model().map(|(width, _)| width), Some(32));
    let zombie = MobLook {
      kind: MobKind::Zombie,
      baby: true,
      coat: Coat::Temperate,
    };
    assert_eq!(zombie.model(), None);
  }

  #[test]
  fn r596_a_brown_mooshroom_falls_back_on_the_red_one_of_its_age() {
    let calf = MobLook {
      kind: MobKind::Mooshroom,
      baby: true,
      coat: Coat::Brown,
    };
    let looks = MobLook::all();
    for look in calf.nearest() {
      assert!(looks.contains(&look), "{look:?}");
    }
    assert_eq!(calf.nearest()[1].coat, Coat::Temperate, "the red calf");
    // No picture of a brown cow is looked for.
    let cow = MobLook {
      kind: MobKind::Cow,
      ..calf
    };
    assert_eq!(cow.model(), None);
  }

  #[test]
  fn r571_the_nearest_looks_end_with_the_grown_creature() {
    let calf = MobLook {
      kind: MobKind::Cow,
      baby: true,
      coat: Coat::Cold,
    };
    let [first, second, third] = calf.nearest();
    assert_eq!(first, calf);
    assert_eq!((second.baby, second.coat), (true, Coat::Temperate));
    assert_eq!((third.baby, third.coat), (false, Coat::Cold));
  }
}
