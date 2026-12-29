//! The models of the grown pig, cow and chicken in each coat (L3594;
//! R571): the boxes of the temperate animal (R557), changed where the
//! sheet of the cold or the warm coat is laid out differently. The brown
//! mooshroom has the boxes of the red one (R596).
//!
//! The sheets of the pack show which nets a coat moves or adds: the warm
//! cow has other horns, the cold cow has other horns, its snout in
//! another place and a fleece over its body, and the cold pig a fleece
//! over its body. The warm pig and the warm chicken are laid out as the
//! temperate ones. Where the new boxes stand is our own fit (APPROX).
//! Not built: the plumes of the cold chicken and a flat piece of the cold
//! pig's sheet, whose nets fit no box that we could read off the sheet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Coat, MobKind};

use crate::creature_model::{creature_boxes, ModelBox};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The boxes of the grown cow that every coat keeps: its four legs, its
/// body, its udder and its head, which come first in `creature_boxes`.
const COW_KEPT: usize = 7;

/// The boxes of the grown cow up to its snout, which the warm coat keeps
/// too: the horns follow them.
const COW_KEPT_WITH_SNOUT: usize = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The boxes of a grown creature of `kind` in `coat`, with the nets of
/// that coat's sheet, or None for a creature that has a model elsewhere
/// and for a coat that its kind does not wear.
pub(crate) fn coat_boxes(
  kind: MobKind,
  coat: Coat,
) -> Option<Vec<ModelBox>> {
  if !coat.fits(kind) {
    return None;
  }
  let mut model = creature_boxes(kind)?;
  match (kind, coat) {
    (MobKind::Cow, Coat::Warm) => {
      // Each horn runs out from the head and ends in a tip that points
      // up. Both sides take the one net of each piece.
      model.truncate(COW_KEPT_WITH_SNOUT);
      for side in [-1.0, 1.0] {
        let x = 6.0 * side;
        model.push(ModelBox::on((27, 0), [4, 2, 2], x, 20.0, 10.5));
        let x = 7.0 * side;
        model.push(ModelBox::on((39, 0), [2, 2, 2], x, 22.0, 10.5));
      }
    }
    (MobKind::Cow, Coat::Cold) => {
      model.truncate(COW_KEPT);
      // The snout, as the temperate cow's is cut from its net (R557).
      model.push(ModelBox::on((9, 33), [6, 3, 1], 0.0, 16.0, 14.5));
      // The long horns lean forward from the sides of the head.
      let left = ModelBox::on((0, 32), [2, 6, 2], -5.0, 19.0, 10.5);
      let right = ModelBox::on((0, 40), [2, 6, 2], 5.0, 19.0, 10.5);
      model.push(left.turned(0.5, 19.0, 10.5));
      model.push(right.turned(0.5, 19.0, 10.5));
      // The fleece lies over the body, whose size it has.
      let fleece = ModelBox::lying((20, 32), [12, 18, 10], 12.0, 0.0);
      model.push(fleece.grown(0.5));
    }
    (MobKind::Pig, Coat::Cold) => {
      let fleece = ModelBox::lying((28, 32), [10, 16, 8], 6.0, 0.0);
      model.push(fleece.grown(0.5));
    }
    _ => {}
  }
  Some(model)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::creature_model::sheet_units;

  #[test]
  fn r571_the_grown_cow_lists_its_snout_and_horns_last() {
    // `coat_boxes` cuts the list of the temperate cow by these places.
    let cow = creature_boxes(MobKind::Cow).expect("a cow has a model");
    assert_eq!(cow.len(), 10);
    assert_eq!(cow[COW_KEPT].net, (1, 33), "the snout");
    assert_eq!(cow[COW_KEPT_WITH_SNOUT].net, (22, 0), "a horn");
    assert_eq!(cow[9].net, (22, 0), "the other horn");
  }

  #[test]
  fn r571_the_temperate_coat_is_the_model_of_the_kind() {
    for kind in MobKind::ALL {
      assert_eq!(coat_boxes(kind, Coat::Temperate), creature_boxes(kind));
    }
  }

  #[test]
  fn r571_only_the_kinds_with_coats_have_a_cold_and_a_warm_model() {
    for kind in MobKind::ALL {
      for coat in [Coat::Cold, Coat::Warm] {
        let has = coat_boxes(kind, coat).is_some();
        assert_eq!(has, Coat::worn_by(kind), "{kind:?} {coat:?}");
      }
    }
  }

  #[test]
  fn r596_both_mooshrooms_have_the_boxes_of_the_temperate_cow() {
    let cow = creature_boxes(MobKind::Cow);
    for coat in [Coat::Temperate, Coat::Brown] {
      assert_eq!(coat_boxes(MobKind::Mooshroom, coat), cow, "{coat:?}");
    }
    assert_eq!(coat_boxes(MobKind::Cow, Coat::Brown), None);
  }

  #[test]
  fn r571_no_cold_or_warm_cow_reads_the_horn_of_the_temperate_sheet() {
    // That net is clear in the sheets of the other coats.
    for coat in [Coat::Cold, Coat::Warm] {
      let cow = coat_boxes(MobKind::Cow, coat).expect("a cow has coats");
      assert!(cow.iter().all(|b| b.net != (22, 0)), "{coat:?}");
      assert!(cow.len() > COW_KEPT_WITH_SNOUT, "{coat:?} has horns");
    }
  }

  #[test]
  fn r571_every_net_of_a_coat_lies_inside_its_sheet() {
    for kind in MobKind::ALL {
      for coat in Coat::ALL {
        for b in coat_boxes(kind, coat).into_iter().flatten() {
          let [w, h, d] = b.size;
          let wide = sheet_units(kind);
          assert!(b.net.0 + 2 * (w + d) <= wide, "{kind:?} {coat:?} {b:?}");
          // The sheets of the kinds with coats are as high as wide, but
          // the chicken's, which is half as high.
          if Coat::worn_by(kind) {
            let high = if kind == MobKind::Chicken { 32 } else { 64 };
            assert!(b.net.1 + h + d <= high, "{kind:?} {coat:?} {b:?}");
          }
        }
      }
    }
  }
}
