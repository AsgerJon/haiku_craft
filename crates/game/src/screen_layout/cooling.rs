//! The veil over the items of a window that cannot be used yet (Spec 6.1,
//! L2386, L5563; R650).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Lays the veil of its cooldown over every item in a slot of `frame`, as
/// the hotbar shows it (L5563; R650). `share` gives the part of its cooldown
/// that an item still has to wait out (`Player::cooldown_share`).
///
/// The veils follow the last slot, so that they lie over the items and
/// under the carried stack and the tooltip. APPROX: L5563 speaks of the
/// hotbar alone.
pub(crate) fn veil_cooling(
  frame: &mut UiFrame,
  share: impl Fn(&ItemStack) -> f32,
) {
  let mut veils = Vec::new();
  let mut end = 0;
  for (at, prim) in frame.prims.iter().enumerate() {
    let UiPrim::Slot { x, y, stack, .. } = prim else {
      continue;
    };
    end = at + 1;
    let left = stack.as_ref().map_or(0.0, &share);
    if left > 0.0 {
      veils.push(UiPrim::SlotVeil {
        x: *x,
        y: *y,
        share: left,
      });
    }
  }
  let above = frame.prims.split_off(end);
  frame.prims.extend(veils);
  frame.prims.extend(above);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::ItemKind;

  use super::*;

  /// A slot at (`x`, 20) that holds one of `kind`.
  fn slot(x: i32, kind: ItemKind) -> UiPrim {
    UiPrim::Slot {
      x,
      y: 20,
      stack: Some(ItemStack::of(kind, 1, Content::get())),
      hovered: false,
    }
  }

  #[test]
  fn r650_the_veil_lies_over_every_shield_and_under_the_tooltip() {
    let c = Content::get();
    let mut frame = UiFrame::new();
    frame.push(UiPrim::Dim);
    frame.push(slot(10, ItemKind::Shield));
    frame.push(slot(30, ItemKind::Bow));
    frame.push(slot(50, ItemKind::Shield));
    let tooltip = UiPrim::Tooltip {
      x: 1,
      y: 2,
      lines: Vec::new(),
    };
    frame.push(tooltip.clone());
    let before = frame.clone();
    veil_cooling(&mut frame, |_| 0.0);
    assert_eq!(frame.prims, before.prims, "nothing cools down");
    veil_cooling(&mut frame, |stack| {
      let shield = stack.def(c).kind == ItemKind::Shield;
      if shield { 0.25 } else { 0.0 }
    });
    let veil = |x: i32| UiPrim::SlotVeil {
      x,
      y: 20,
      share: 0.25,
    };
    assert_eq!(frame.prims[..4], before.prims[..4]);
    assert_eq!(frame.prims[4..], [veil(10), veil(50), tooltip]);
  }

  #[test]
  fn r650_a_frame_without_slots_stays_as_it_is() {
    let mut frame = UiFrame::new();
    frame.push(UiPrim::Dim);
    veil_cooling(&mut frame, |_| 1.0);
    assert_eq!(frame.prims, [UiPrim::Dim]);
  }
}
