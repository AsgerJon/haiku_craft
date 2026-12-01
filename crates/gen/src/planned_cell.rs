//! PlannedCell: one cell of a planned footprint, its block, the block
//! states the cell sets, the loot a container fills with, and the fixed
//! arrows of a dispenser (R355, R359).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_world::{ArrowFill, ChestLoot};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most block states one cell sets (R359). A tripwire hook sets its
/// attach face and its facing, which is the most any cell needs.
pub(crate) const MAX_PROPS: usize = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One filled cell of a planned footprint (R355).
///
/// A chest names its own loot, since one structure can hold chests of
/// several tables (Spec 3.12, L1348). A barrel and a dispenser take the
/// same pending container pipeline (R358, R359). A cell names the block
/// states it sets over the default state of its block (R359), and the
/// fixed arrows of a dispenser (R359). Every other cell names none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlannedCell {
  /// The block the cell holds.
  pub(crate) kind: BlockKind,
  /// The loot of a container cell, and `None` for every other cell.
  pub(crate) loot: Option<ChestLoot>,
  /// The block states the cell sets, in the order they were named, and
  /// `None` in every unused slot (R359).
  pub(crate) props: [Option<(PropertyKey, u8)>; MAX_PROPS],
  /// The fixed arrows of a dispenser, and `None` for every other cell
  /// (R359). A fixed content is not loot.
  pub(crate) arrows: Option<ArrowFill>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlannedCell {
  /// A cell that holds `kind` and no loot.
  pub(crate) const fn block(kind: BlockKind) -> PlannedCell {
    PlannedCell {
      kind,
      loot: None,
      props: [None, None],
      arrows: None,
    }
  }

  /// A chest cell that the session fills from the table of `loot`.
  pub(crate) const fn chest(loot: ChestLoot) -> PlannedCell {
    PlannedCell {
      kind: BlockKind::Chest,
      loot: Some(loot),
      props: [None, None],
      arrows: None,
    }
  }

  /// A container cell of `kind` that the session fills from the table of
  /// `loot` (R358). The kind must hold loot, see `holds_loot`.
  pub(crate) const fn container(kind: BlockKind, loot: ChestLoot) -> Self {
    PlannedCell {
      kind,
      loot: Some(loot),
      props: [None, None],
      arrows: None,
    }
  }

  /// The cell with `key` set to `value` in its block state (R359). The
  /// block must have the key, which the registry checks when the cell is
  /// written.
  ///
  /// # Panics
  ///
  /// When the cell already sets `MAX_PROPS` keys.
  pub(crate) fn with_prop(mut self, key: PropertyKey, value: u8) -> Self {
    let slot = self
      .props
      .iter_mut()
      .find(|p| p.is_none())
      .expect("a planned cell sets at most MAX_PROPS keys");
    *slot = Some((key, value));
    self
  }

  /// The cell with the fixed arrows `fill` in its slots (R359). The kind
  /// must hold them, see `holds_arrows`.
  pub(crate) fn with_arrows(mut self, fill: ArrowFill) -> Self {
    self.arrows = Some(fill);
    self
  }

  /// Whether a block of `kind` holds loot that the session fills: a
  /// chest, a copper chest, a barrel or a dispenser (R358, R359).
  pub(crate) fn holds_loot(kind: BlockKind) -> bool {
    matches!(
      kind,
      BlockKind::Chest
        | BlockKind::CopperChest(_)
        | BlockKind::Barrel
        | BlockKind::Dispenser
    )
  }

  /// Whether a block of `kind` holds fixed arrows that generation writes
  /// (R359): a dispenser only.
  pub(crate) fn holds_arrows(kind: BlockKind) -> bool {
    kind == BlockKind::Dispenser
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{PlannedCell, MAX_PROPS};
  use haiku_content::{BlockKind, PropertyKey};
  use haiku_world::{ArrowFill, ChestLoot};

  #[test]
  fn r355_a_block_cell_names_no_loot() {
    let cell = PlannedCell::block(BlockKind::Air);
    assert_eq!(cell.kind, BlockKind::Air);
    assert_eq!(cell.loot, None);
  }

  #[test]
  fn r355_a_chest_cell_names_its_loot() {
    let cell = PlannedCell::chest(ChestLoot::Mineshaft);
    assert_eq!(cell.kind, BlockKind::Chest);
    assert_eq!(cell.loot, Some(ChestLoot::Mineshaft));
  }

  #[test]
  fn r358_a_barrel_cell_names_its_loot() {
    let cell = PlannedCell::container(
      BlockKind::Barrel,
      ChestLoot::AbandonedCampBarrel,
    );
    assert_eq!(cell.kind, BlockKind::Barrel);
    assert_eq!(cell.loot, Some(ChestLoot::AbandonedCampBarrel));
  }

  #[test]
  fn r358_only_chests_barrels_and_copper_chests_hold_loot() {
    assert!(PlannedCell::holds_loot(BlockKind::Chest));
    assert!(PlannedCell::holds_loot(BlockKind::Barrel));
    assert!(PlannedCell::holds_loot(BlockKind::CopperChest(
      haiku_content::CopperStage::Oxidized
    )));
    assert!(!PlannedCell::holds_loot(BlockKind::Air));
    assert!(!PlannedCell::holds_loot(BlockKind::Campfire));
  }

  #[test]
  fn r359_a_dispenser_cell_holds_loot_and_only_a_dispenser_holds_arrows() {
    assert!(PlannedCell::holds_loot(BlockKind::Dispenser));
    assert!(PlannedCell::holds_arrows(BlockKind::Dispenser));
    assert!(!PlannedCell::holds_arrows(BlockKind::Chest));
    assert!(!PlannedCell::holds_arrows(BlockKind::Barrel));
  }

  #[test]
  fn r359_a_cell_sets_its_keys_in_the_order_named() {
    let cell = PlannedCell::block(BlockKind::Lever)
      .with_prop(PropertyKey::AttachFace, 1)
      .with_prop(PropertyKey::HorizontalFacing, 3);
    assert_eq!(cell.props[0], Some((PropertyKey::AttachFace, 1)));
    assert_eq!(cell.props[1], Some((PropertyKey::HorizontalFacing, 3)));
    assert_eq!(cell.props.len(), MAX_PROPS);
    assert_eq!(cell.arrows, None, "no arrows on a lever");
  }

  #[test]
  fn r359_a_cell_with_no_keys_sets_none() {
    let cell = PlannedCell::block(BlockKind::Air);
    assert!(cell.props.iter().all(|p| p.is_none()));
  }

  #[test]
  #[should_panic(expected = "at most MAX_PROPS")]
  fn r359_a_third_key_is_refused() {
    PlannedCell::block(BlockKind::Lever)
      .with_prop(PropertyKey::AttachFace, 1)
      .with_prop(PropertyKey::HorizontalFacing, 1)
      .with_prop(PropertyKey::Powered, 0);
  }

  #[test]
  fn r359_a_dispenser_cell_names_its_arrows_and_no_loot() {
    let fill = ArrowFill::new(2, 4);
    let cell = PlannedCell::block(BlockKind::Dispenser).with_arrows(fill);
    assert_eq!(cell.arrows, Some(fill));
    assert_eq!(cell.loot, None, "fixed arrows are not loot");
  }
}
