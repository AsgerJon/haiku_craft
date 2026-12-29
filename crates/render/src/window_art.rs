//! WindowArt: the picture of a container window in a resource pack, the
//! rows of it that make the window, and where its gauges lie (Spec 12.4,
//! R569).
//!
//! A container picture is a sheet of 256 units across with the window in
//! its top left corner. The places below were measured on the pictures
//! of Faithful, which hold 2 texels to a unit, against the slot places
//! of the game's layout (`screen_layout.rs` of haiku_game). A screen is
//! listed here only where every slot of the game lies in a slot of the
//! picture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::CookingStation;
use haiku_items::MenuKind;

use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the sheet of a container picture in canvas units, 256.
/// The texels to a unit of a pack are the width of its picture over
/// this (R569).
pub(crate) const SHEET_UNITS: i32 = 256;

/// The width of a container window in canvas units, 176 (R113).
pub(crate) const WINDOW_UNITS: i32 = 176;

/// The height of the window in the picture of a container with the
/// player's rows at 84, in canvas units, 166 (measured, R569).
const WINDOW_ROWS: i32 = 166;

/// The rows of a chest picture above its first row of slots, 17
/// (measured, R569).
const CHEST_HEAD: i32 = 17;

/// The pitch of the rows of slots, 18 (R113).
const SLOT_PITCH: i32 = 18;

/// The most rows of slots that the chest picture holds, 6 (L5521).
const CHEST_ROWS_MAX: u8 = 6;

/// The rows of a chest or a barrel, 3 (L5521).
const CHEST_ROWS: u8 = 3;

/// The first row of the chest picture that is drawn under the rows of
/// slots, 127. APPROX: the slots of the picture end at row 125 and the
/// player's rows start 15 under that, at 140; the game's layout starts
/// them 13 under its last row of slots (R113). So the first two rows of
/// the plain strip between them are left out, and the player's rows of
/// the picture meet those of the game (R569).
const CHEST_FOOT: i32 = 127;

/// The rows of the chest picture from `CHEST_FOOT` to its bottom edge at
/// 222, 95 (measured, R569).
const CHEST_FOOT_ROWS: i32 = 95;

/// Where the progress arrow of a furnace lies in its window, and its
/// size in canvas units (measured, R569).
pub(crate) const BURN_BOX: (i32, i32, i32, i32) = (79, 34, 24, 16);

/// Where the flame of a furnace lies in its window, and its size in
/// canvas units (measured, R569).
pub(crate) const LIT_BOX: (i32, i32, i32, i32) = (56, 36, 14, 14);

/// Where the progress arrow of a Brewing Stand lies in its window, and
/// its size in canvas units (measured, R569).
pub(crate) const BREW_BOX: (i32, i32, i32, i32) = (97, 16, 9, 28);

/// Where the bubbles of a Brewing Stand lie in its window, and their
/// size in canvas units (measured, R569).
pub(crate) const BUBBLE_BOX: (i32, i32, i32, i32) = (63, 14, 12, 29);

/// Where the fuel gauge of a Brewing Stand lies in its window, and its
/// size in canvas units (measured, R569).
pub(crate) const FUEL_BOX: (i32, i32, i32, i32) = (60, 44, 18, 4);

/// Where the cell of the off-hand slot lies in the window of the inventory,
/// one unit out from the place of its icon at 77, 62, and its size in canvas
/// units (measured, R694).
pub(crate) const OFFHAND_BOX: (i32, i32, i32, i32) = (76, 61, 18, 18);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The picture of the window of one container screen, and the rows of
/// it that make the window (R569).
///
/// Each part is a first row and a count of rows, in canvas units. The
/// upper part is drawn at the top of the window and the lower part
/// right under it. A window that is one piece of its picture has a
/// lower part of no rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WindowArt {
  /// The picture of the window.
  pub(crate) sprite: UiSprite,
  /// The rows of the picture at the top of the window.
  pub(crate) upper: (i32, i32),
  /// The rows of the picture that follow under them.
  pub(crate) lower: (i32, i32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WindowArt {
  /// The picture of the window of a container of `kind`, or None for a
  /// screen that keeps the built-in panel: one whose slots do not lie
  /// where its picture has them, or that has no picture.
  ///
  /// With a picture are the inventory, the three furnaces, the Brewing
  /// Stand, the chests, the Barrel, the Provisions chest, the Shulker
  /// Box, the Grindstone, the Smithing Table and the Loom, whose window is
  /// laid out by its picture (R652). Without one, as
  /// measured: the Crafting Table and the Dispenser and Dropper (their
  /// grids start at row 18 in the game and at 17 in the pictures), the
  /// Hopper (rows 18, 48 and 106 against 20, 51 and 109), the Anvil
  /// (slots in row 33 against 47), the Cartography Table (result in row
  /// 33 against 39), and the Stonecutter, the Enchanting Table, the
  /// Crafter and the Trading screen, which are laid out in the game's
  /// own way. The Wing Loom is our own, so no pack has a picture of it
  /// (R601).
  pub(crate) fn of(kind: MenuKind) -> Option<WindowArt> {
    let sprite = match kind {
      MenuKind::Inventory => UiSprite::WindowInventory,
      MenuKind::Furnace(CookingStation::Furnace) => UiSprite::WindowFurnace,
      MenuKind::Furnace(CookingStation::BlastFurnace) => {
        UiSprite::WindowBlastFurnace
      }
      MenuKind::Furnace(CookingStation::Smoker) => UiSprite::WindowSmoker,
      MenuKind::BrewingStand => UiSprite::WindowBrewingStand,
      MenuKind::ShulkerBox => UiSprite::WindowShulkerBox,
      MenuKind::Grindstone => UiSprite::WindowGrindstone,
      MenuKind::SmithingTable => UiSprite::WindowSmithing,
      MenuKind::Loom => UiSprite::WindowLoom,
      MenuKind::Chest { rows } => return chest(rows),
      MenuKind::Barrel | MenuKind::Provisions => return chest(CHEST_ROWS),
      _ => return None,
    };
    Some(WindowArt {
      sprite,
      upper: (0, WINDOW_ROWS),
      lower: (0, 0),
    })
  }

  /// The picture of the filled progress arrow of a furnace window of
  /// `kind`, or None when `kind` is no furnace.
  pub(crate) fn burn(kind: MenuKind) -> Option<UiSprite> {
    match kind {
      MenuKind::Furnace(CookingStation::Furnace) => {
        Some(UiSprite::FurnaceBurn)
      }
      MenuKind::Furnace(CookingStation::BlastFurnace) => {
        Some(UiSprite::BlastFurnaceBurn)
      }
      MenuKind::Furnace(CookingStation::Smoker) => {
        Some(UiSprite::SmokerBurn)
      }
      _ => None,
    }
  }

  /// The picture of the lit flame of a furnace window of `kind`, or None
  /// when `kind` is no furnace.
  pub(crate) fn lit(kind: MenuKind) -> Option<UiSprite> {
    match kind {
      MenuKind::Furnace(CookingStation::Furnace) => {
        Some(UiSprite::FurnaceLit)
      }
      MenuKind::Furnace(CookingStation::BlastFurnace) => {
        Some(UiSprite::BlastFurnaceLit)
      }
      MenuKind::Furnace(CookingStation::Smoker) => Some(UiSprite::SmokerLit),
      _ => None,
    }
  }

  /// The picture of the filled progress arrow of a Brewing Stand window,
  /// or None when `kind` is another window.
  pub(crate) fn brew(kind: MenuKind) -> Option<UiSprite> {
    (kind == MenuKind::BrewingStand).then_some(UiSprite::BrewProgress)
  }

  /// The picture of the bubbles of a Brewing Stand window, or None when
  /// `kind` is another window.
  pub(crate) fn bubbles(kind: MenuKind) -> Option<UiSprite> {
    (kind == MenuKind::BrewingStand).then_some(UiSprite::BrewBubbles)
  }

  /// The picture of the filled fuel gauge of a Brewing Stand window, or
  /// None when `kind` is another window.
  pub(crate) fn fuel(kind: MenuKind) -> Option<UiSprite> {
    (kind == MenuKind::BrewingStand).then_some(UiSprite::BrewFuel)
  }
}

/// The window of a chest of `rows` rows of slots, cut from the chest
/// picture: its top down to the last of the rows, then its foot. None
/// for a count of rows that the picture does not hold.
fn chest(rows: u8) -> Option<WindowArt> {
  if !(1..=CHEST_ROWS_MAX).contains(&rows) {
    return None;
  }
  Some(WindowArt {
    sprite: UiSprite::WindowGeneric54,
    upper: (0, CHEST_HEAD + SLOT_PITCH * i32::from(rows)),
    lower: (CHEST_FOOT, CHEST_FOOT_ROWS),
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The row of the window that row `row` of the picture is drawn at,
  /// or None when the window does not show it.
  fn drawn_at(art: WindowArt, row: i32) -> Option<i32> {
    let (top, count) = art.upper;
    if (top..top + count).contains(&row) {
      return Some(row - top);
    }
    let (foot, rows) = art.lower;
    (foot..foot + rows).contains(&row).then_some(count + row - foot)
  }

  #[test]
  fn r569_a_window_of_one_piece_is_the_top_166_rows_of_its_picture() {
    let art = WindowArt::of(MenuKind::Inventory).expect("a picture");
    assert_eq!(art.sprite, UiSprite::WindowInventory);
    assert_eq!(art.upper, (0, 166));
    assert_eq!(art.lower.1, 0);
    // The player's rows of the picture, at 84 and 142, stay there, where
    // the game's layout has them (R113).
    assert_eq!(drawn_at(art, 84), Some(84));
    assert_eq!(drawn_at(art, 142), Some(142));
    assert_eq!(drawn_at(art, 166), None);
  }

  #[test]
  fn r569_each_furnace_has_its_own_window_and_gauges() {
    let stations = [
      (
        CookingStation::Furnace,
        UiSprite::WindowFurnace,
        UiSprite::FurnaceBurn,
        UiSprite::FurnaceLit,
      ),
      (
        CookingStation::BlastFurnace,
        UiSprite::WindowBlastFurnace,
        UiSprite::BlastFurnaceBurn,
        UiSprite::BlastFurnaceLit,
      ),
      (
        CookingStation::Smoker,
        UiSprite::WindowSmoker,
        UiSprite::SmokerBurn,
        UiSprite::SmokerLit,
      ),
    ];
    for (station, window, burn, lit) in stations {
      let kind = MenuKind::Furnace(station);
      let art = WindowArt::of(kind).expect("a picture");
      assert_eq!(art.sprite, window);
      assert_eq!(WindowArt::burn(kind), Some(burn));
      assert_eq!(WindowArt::lit(kind), Some(lit));
      assert_eq!(WindowArt::brew(kind), None);
    }
  }

  #[test]
  fn r569_the_brewing_stand_has_an_arrow_bubbles_and_a_fuel_gauge() {
    let kind = MenuKind::BrewingStand;
    assert_eq!(WindowArt::brew(kind), Some(UiSprite::BrewProgress));
    assert_eq!(WindowArt::bubbles(kind), Some(UiSprite::BrewBubbles));
    assert_eq!(WindowArt::fuel(kind), Some(UiSprite::BrewFuel));
    assert_eq!(WindowArt::burn(kind), None);
    assert_eq!(WindowArt::lit(kind), None);
    assert_eq!(WindowArt::fuel(MenuKind::Inventory), None);
    assert_eq!(WindowArt::bubbles(MenuKind::Inventory), None);
  }

  #[test]
  fn r569_a_chest_of_three_rows_is_cut_from_the_picture_of_six() {
    let art = WindowArt::of(MenuKind::Chest { rows: 3 }).expect("a picture");
    assert_eq!(art.sprite, UiSprite::WindowGeneric54);
    // The three rows of slots, at 18, 36 and 54, stay where they are.
    assert_eq!(drawn_at(art, 18), Some(18));
    assert_eq!(drawn_at(art, 70), Some(70), "the edge of the third row");
    // The fourth row of slots is not drawn.
    assert_eq!(drawn_at(art, 72), None);
    // The player's rows of the picture, at 140 and 198, are drawn at 84
    // and 142, where the game's layout has them (R113).
    assert_eq!(drawn_at(art, 140), Some(84));
    assert_eq!(drawn_at(art, 198), Some(142));
    assert_eq!(drawn_at(art, 221), Some(165), "the bottom edge");
    assert_eq!(art.upper.1 + art.lower.1, 166);
    assert_eq!(WindowArt::of(MenuKind::Barrel), Some(art));
    assert_eq!(WindowArt::of(MenuKind::Provisions), Some(art));
  }

  #[test]
  fn r569_a_large_chest_keeps_its_six_rows_and_loses_two_plain_rows() {
    let art = WindowArt::of(MenuKind::Chest { rows: 6 }).expect("a picture");
    assert_eq!(drawn_at(art, 108), Some(108), "the sixth row of slots");
    assert_eq!(drawn_at(art, 124), Some(124), "its lower edge");
    assert_eq!(drawn_at(art, 125), None, "a plain row that is left out");
    assert_eq!(drawn_at(art, 126), None, "a plain row that is left out");
    // The game's layout has the player's rows of a large chest at 138
    // and 196 (R113); the picture has them at 140 and 198.
    assert_eq!(drawn_at(art, 140), Some(138));
    assert_eq!(drawn_at(art, 198), Some(196));
    assert_eq!(art.upper.1 + art.lower.1, 220);
  }

  #[test]
  fn r569_a_chest_of_no_rows_or_of_seven_has_no_picture() {
    assert_eq!(WindowArt::of(MenuKind::Chest { rows: 0 }), None);
    assert_eq!(WindowArt::of(MenuKind::Chest { rows: 7 }), None);
  }

  #[test]
  fn r569_a_screen_whose_slots_lie_elsewhere_keeps_its_panel() {
    let kept = [
      MenuKind::Crafting,
      MenuKind::Stonecutter,
      MenuKind::EnchantingTable,
      MenuKind::Dispenser,
      MenuKind::Dropper,
      MenuKind::Crafter,
      MenuKind::CartographyTable,
      MenuKind::Hopper,
      MenuKind::Anvil,
      MenuKind::Trading,
      MenuKind::WingLoom,
    ];
    for kind in kept {
      assert_eq!(WindowArt::of(kind), None, "{kind:?}");
    }
  }

  #[test]
  fn r569_the_other_windows_with_a_picture_are_one_piece() {
    let whole = [
      (MenuKind::BrewingStand, UiSprite::WindowBrewingStand),
      (MenuKind::ShulkerBox, UiSprite::WindowShulkerBox),
      (MenuKind::Grindstone, UiSprite::WindowGrindstone),
      (MenuKind::SmithingTable, UiSprite::WindowSmithing),
      (MenuKind::Loom, UiSprite::WindowLoom),
    ];
    for (kind, sprite) in whole {
      let art = WindowArt::of(kind).expect("a picture");
      assert_eq!(art.sprite, sprite);
      assert_eq!((art.upper, art.lower), ((0, 166), (0, 0)));
    }
  }
}
