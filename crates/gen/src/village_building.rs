//! The buildings of a village lot: houses, workplaces, farms, animal pens
//! and the meeting point, with the chest table each one holds (Spec 3.4.3
//! and 3.4.5, R357).
//!
//! The lot weights of each style are the spec's pool weights (L1151 to
//! L1155). The spec gives no footprint for any building, so every
//! footprint is APPROX. Each workplace holds the chest table that 3.4.5
//! (L1190) names for its style, and no chest otherwise (APPROX: the spec
//! lists the templates that carry a table, and the rest are read as
//! holding none). Doors are absent, so every doorway is an open gap in the
//! wall (R357 gap).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;
use crate::village_layout::Lot;
use crate::village_style::{Palette, VillageStyle};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top height of a doorway, so a doorway is two blocks high (APPROX).
const DOORWAY_TOP: i32 = 2;

/// The height of a house's window from the floor layer (APPROX).
const WINDOW_Y: i32 = 2;

/// The lot weights of a plains village (L1151).
const PLAINS_LOTS: [(VillageBuilding, u32); 21] = [
  (VillageBuilding::SmallHouse, 16),
  (VillageBuilding::MediumHouse, 4),
  (VillageBuilding::BigHouse, 2),
  (VillageBuilding::Butcher, 4),
  (VillageBuilding::ToolSmith, 2),
  (VillageBuilding::Fletcher, 2),
  (VillageBuilding::Shepherd, 2),
  (VillageBuilding::Armorer, 2),
  (VillageBuilding::Fisher, 2),
  (VillageBuilding::Tannery, 2),
  (VillageBuilding::Cartographer, 1),
  (VillageBuilding::Library, 6),
  (VillageBuilding::Mason, 2),
  (VillageBuilding::Weaponsmith, 2),
  (VillageBuilding::Temple, 4),
  (VillageBuilding::Stable, 4),
  (VillageBuilding::LargeFarm, 4),
  (VillageBuilding::SmallFarm, 4),
  (VillageBuilding::AnimalPen, 7),
  (VillageBuilding::MeetingPoint, 4),
  (VillageBuilding::Empty, 11),
];

/// The lot weights of a desert village (L1152).
const DESERT_LOTS: [(VillageBuilding, u32); 18] = [
  (VillageBuilding::SmallHouse, 15),
  (VillageBuilding::MediumHouse, 4),
  (VillageBuilding::Butcher, 2),
  (VillageBuilding::ToolSmith, 2),
  (VillageBuilding::Fletcher, 2),
  (VillageBuilding::Shepherd, 2),
  (VillageBuilding::Armorer, 1),
  (VillageBuilding::Fisher, 2),
  (VillageBuilding::Tannery, 2),
  (VillageBuilding::Cartographer, 2),
  (VillageBuilding::Library, 2),
  (VillageBuilding::Mason, 2),
  (VillageBuilding::Weaponsmith, 2),
  (VillageBuilding::Temple, 4),
  (VillageBuilding::LargeFarm, 11),
  (VillageBuilding::SmallFarm, 8),
  (VillageBuilding::AnimalPen, 4),
  (VillageBuilding::Empty, 5),
];

/// The lot weights of a savanna village (L1153).
const SAVANNA_LOTS: [(VillageBuilding, u32); 18] = [
  (VillageBuilding::SmallHouse, 16),
  (VillageBuilding::MediumHouse, 4),
  (VillageBuilding::Butcher, 4),
  (VillageBuilding::ToolSmith, 2),
  (VillageBuilding::Fletcher, 2),
  (VillageBuilding::Shepherd, 7),
  (VillageBuilding::Armorer, 1),
  (VillageBuilding::Fisher, 3),
  (VillageBuilding::Tannery, 2),
  (VillageBuilding::Cartographer, 2),
  (VillageBuilding::Library, 2),
  (VillageBuilding::Mason, 2),
  (VillageBuilding::Weaponsmith, 4),
  (VillageBuilding::Temple, 5),
  (VillageBuilding::LargeFarm, 10),
  (VillageBuilding::SmallFarm, 4),
  (VillageBuilding::AnimalPen, 6),
  (VillageBuilding::Empty, 5),
];

/// The lot weights of a snowy village (L1154).
const SNOWY_LOTS: [(VillageBuilding, u32); 17] = [
  (VillageBuilding::SmallHouse, 17),
  (VillageBuilding::MediumHouse, 6),
  (VillageBuilding::Butcher, 4),
  (VillageBuilding::ToolSmith, 2),
  (VillageBuilding::Fletcher, 2),
  (VillageBuilding::Shepherd, 3),
  (VillageBuilding::Armorer, 2),
  (VillageBuilding::Fisher, 2),
  (VillageBuilding::Tannery, 2),
  (VillageBuilding::Cartographer, 2),
  (VillageBuilding::Library, 2),
  (VillageBuilding::Mason, 4),
  (VillageBuilding::Weaponsmith, 2),
  (VillageBuilding::Temple, 2),
  (VillageBuilding::SmallFarm, 6),
  (VillageBuilding::AnimalPen, 4),
  (VillageBuilding::Empty, 6),
];

/// The lot weights of a taiga village (L1155).
const TAIGA_LOTS: [(VillageBuilding, u32); 18] = [
  (VillageBuilding::SmallHouse, 20),
  (VillageBuilding::MediumHouse, 8),
  (VillageBuilding::Butcher, 2),
  (VillageBuilding::ToolSmith, 2),
  (VillageBuilding::Fletcher, 2),
  (VillageBuilding::Shepherd, 2),
  (VillageBuilding::Armorer, 2),
  (VillageBuilding::Fisher, 3),
  (VillageBuilding::Tannery, 2),
  (VillageBuilding::Cartographer, 2),
  (VillageBuilding::Library, 2),
  (VillageBuilding::Mason, 2),
  (VillageBuilding::Weaponsmith, 4),
  (VillageBuilding::Temple, 2),
  (VillageBuilding::LargeFarm, 12),
  (VillageBuilding::SmallFarm, 1),
  (VillageBuilding::AnimalPen, 2),
  (VillageBuilding::Empty, 6),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A building of a village lot (Spec 3.4.3, L1151 to L1155).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VillageBuilding {
  /// A small house (L1151 to L1155).
  SmallHouse,
  /// A medium house (L1151 to L1155).
  MediumHouse,
  /// A big house, in plains only (L1151).
  BigHouse,
  /// A butcher's shop (L1151 to L1155).
  Butcher,
  /// A tool smith (L1151 to L1155).
  ToolSmith,
  /// A fletcher (L1151 to L1155).
  Fletcher,
  /// A shepherd's house (L1151 to L1155).
  Shepherd,
  /// An armorer (L1151 to L1155).
  Armorer,
  /// A fisher's cottage (L1151 to L1155).
  Fisher,
  /// A tannery (L1151 to L1155).
  Tannery,
  /// A cartographer (L1151 to L1155).
  Cartographer,
  /// A library, which holds bookshelves for its walls (L1151).
  Library,
  /// A mason (L1151 to L1155).
  Mason,
  /// A weaponsmith (L1151 to L1155).
  Weaponsmith,
  /// A temple (L1151 to L1155).
  Temple,
  /// A stable, which holds a hay bale in place of animals (L1151).
  Stable,
  /// A large farm of crops (L1151 to L1155).
  LargeFarm,
  /// A small farm of crops (L1151 to L1155).
  SmallFarm,
  /// An animal pen, fenced and with no animal (L1151 to L1155).
  AnimalPen,
  /// A meeting point, a small plaza with a bell (L1151).
  MeetingPoint,
  /// An empty lot. The accessory of plains (L1151) has no template here,
  /// so its weight is kept as an empty lot (R357 gap).
  Empty,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VillageBuilding {
  /// The footprint of the building as length along the street, depth away
  /// from it and height, in blocks, or `None` for an empty lot (APPROX:
  /// the spec gives no sizes).
  pub(crate) const fn footprint(self) -> Option<[i32; 3]> {
    match self {
      VillageBuilding::SmallHouse => Some([5, 5, 5]),
      VillageBuilding::MediumHouse
      | VillageBuilding::Butcher
      | VillageBuilding::ToolSmith
      | VillageBuilding::Fletcher
      | VillageBuilding::Shepherd
      | VillageBuilding::Armorer
      | VillageBuilding::Fisher
      | VillageBuilding::Tannery
      | VillageBuilding::Cartographer
      | VillageBuilding::Mason
      | VillageBuilding::Weaponsmith => Some([7, 7, 6]),
      VillageBuilding::BigHouse => Some([9, 9, 7]),
      VillageBuilding::Library | VillageBuilding::Temple => Some([9, 7, 7]),
      VillageBuilding::Stable => Some([7, 7, 5]),
      VillageBuilding::LargeFarm => Some([9, 9, 2]),
      VillageBuilding::SmallFarm
      | VillageBuilding::AnimalPen
      | VillageBuilding::MeetingPoint => Some([5, 5, 2]),
      VillageBuilding::Empty => None,
    }
  }
}

/// The lot weights of `style` (L1151 to L1155).
const fn lots(style: VillageStyle) -> &'static [(VillageBuilding, u32)] {
  match style {
    VillageStyle::Plains => &PLAINS_LOTS,
    VillageStyle::Desert => &DESERT_LOTS,
    VillageStyle::Savanna => &SAVANNA_LOTS,
    VillageStyle::Snowy => &SNOWY_LOTS,
    VillageStyle::Taiga => &TAIGA_LOTS,
  }
}

/// Picks the building of one lot of `style`, by weight (L1151 to L1155).
///
/// # Panics
///
/// Never, since the weights of each table are positive, and the roll is
/// below their total.
pub(crate) fn pick(style: VillageStyle, rng: &mut Rng) -> VillageBuilding {
  let table = lots(style);
  let total: u32 = table.iter().map(|&(_, weight)| weight).sum();
  let mut roll = rng.below(total);
  for &(building, weight) in table {
    if roll < weight {
      return building;
    }
    roll -= weight;
  }
  panic!("the lot weights of {style:?} cover every roll");
}

/// The chest table of a house of `style` (L1151 to L1155, L1190).
const fn house_table(style: VillageStyle) -> ChestLoot {
  match style {
    VillageStyle::Plains => ChestLoot::VillagePlainsHouse,
    VillageStyle::Desert => ChestLoot::VillageDesertHouse,
    VillageStyle::Savanna => ChestLoot::VillageSavannaHouse,
    VillageStyle::Snowy => ChestLoot::VillageSnowyHouse,
    VillageStyle::Taiga => ChestLoot::VillageTaigaHouse,
  }
}

/// The chest table of a building of `style`, or `None` for a building that
/// holds no chest (L1190).
///
/// The spec names the templates that carry each table. The shepherd and
/// armorer tables are of the snowy templates only, and every other
/// workplace holds its table only where the note names it.
pub(crate) fn table(
  style: VillageStyle,
  building: VillageBuilding,
) -> Option<ChestLoot> {
  use VillageBuilding as B;
  use VillageStyle as S;
  match (style, building) {
    (_, B::SmallHouse | B::MediumHouse | B::BigHouse) => {
      Some(house_table(style))
    }
    (S::Plains, B::Cartographer) => Some(ChestLoot::VillageCartographer),
    (S::Plains, B::Fisher) => Some(ChestLoot::VillageFisher),
    (S::Plains, B::Tannery) => Some(ChestLoot::VillageTannery),
    (S::Plains, B::Weaponsmith) => Some(ChestLoot::VillageWeaponsmith),
    (S::Desert, B::ToolSmith) => Some(ChestLoot::VillageToolsmith),
    (S::Desert, B::Weaponsmith) => Some(ChestLoot::VillageWeaponsmith),
    (S::Desert, B::Temple) => Some(ChestLoot::VillageTemple),
    (S::Savanna, B::Butcher) => Some(ChestLoot::VillageButcher),
    (S::Savanna, B::Mason) => Some(ChestLoot::VillageMason),
    (S::Savanna, B::Cartographer) => Some(ChestLoot::VillageCartographer),
    (S::Savanna, B::Tannery) => Some(ChestLoot::VillageTannery),
    (S::Savanna, B::Weaponsmith) => Some(ChestLoot::VillageWeaponsmith),
    (S::Snowy, B::Armorer) => Some(ChestLoot::VillageArmorer),
    (S::Snowy, B::Shepherd) => Some(ChestLoot::VillageShepherd),
    (S::Taiga, B::Fletcher) => Some(ChestLoot::VillageFletcher),
    (S::Taiga, B::ToolSmith) => Some(ChestLoot::VillageToolsmith),
    (S::Taiga, B::Cartographer) => Some(ChestLoot::VillageCartographer),
    (S::Taiga, B::Tannery) => Some(ChestLoot::VillageTannery),
    (S::Taiga, B::Weaponsmith) => Some(ChestLoot::VillageWeaponsmith),
    _ => None,
  }
}

/// Paints `building` into `lot` of `grid`, if its box is still empty.
///
/// An empty lot paints nothing. A building whose box meets another
/// building or the streets is left out (R357).
pub(crate) fn paint(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  style: VillageStyle,
  building: VillageBuilding,
  lot: &Lot,
) {
  let Some(size) = building.footprint() else {
    return;
  };
  if !lot.is_clear(grid, size) {
    return;
  }
  let palette = style.palette();
  match building {
    VillageBuilding::LargeFarm | VillageBuilding::SmallFarm => {
      paint_farm(grid, rng, style, lot, size);
    }
    VillageBuilding::AnimalPen => paint_pen(grid, palette, lot, size),
    VillageBuilding::MeetingPoint => {
      paint_meeting_point(grid, palette, lot, size);
    }
    VillageBuilding::Empty => {}
    _ => paint_house(grid, style, building, lot, size),
  }
}

/// The furnishing of a house: the cell it holds at local `(ul, vl, y)`,
/// with its contents, or `None` for a house with nothing inside (R357).
///
/// A chest sits one block in from the far wall, on the floor's first
/// layer, and a stable holds a hay bale in the same kind of place.
fn furnishing(
  style: VillageStyle,
  building: VillageBuilding,
  size: [i32; 3],
) -> Option<((i32, i32, i32), PlannedCell)> {
  if building == VillageBuilding::Stable {
    return Some(((1, 1, 1), PlannedCell::block(BlockKind::HayBale)));
  }
  let loot = table(style, building)?;
  let at = (size[0] / 2, size[1] - 2, 1);
  Some((at, PlannedCell::chest(loot)))
}

/// Paints a house, workplace, stable or library in its box (R357).
fn paint_house(
  grid: &mut PlanGrid,
  style: VillageStyle,
  building: VillageBuilding,
  lot: &Lot,
  size: [i32; 3],
) {
  let palette = style.palette();
  let walls = if building == VillageBuilding::Library {
    BlockKind::Bookshelf
  } else {
    palette.wall
  };
  let furnish = furnishing(style, building, size);
  let [len, depth, height] = size;
  for y in 0..height {
    for vl in 0..depth {
      for ul in 0..len {
        let here = (ul, vl, y);
        let cell = match furnish {
          Some((at, cell)) if at == here => cell,
          _ => house_cell(palette, walls, size, here),
        };
        lot.put(grid, ul, vl, y, cell);
      }
    }
  }
}

/// The cell of a house at local `(ul, vl, y)` (R357).
///
/// The floor is the floor layer, the roof is the top layer, and the walls
/// are the edge cells between. The inside is air. The near wall, `vl` 0,
/// has a doorway in its middle, which is open since doors are absent. A
/// window of glass pane sits in the middle of each end wall.
fn house_cell(
  palette: Palette,
  walls: BlockKind,
  size: [i32; 3],
  (ul, vl, y): (i32, i32, i32),
) -> PlannedCell {
  let [len, depth, height] = size;
  if y == 0 {
    return PlannedCell::block(palette.floor);
  }
  if y == height - 1 {
    return PlannedCell::block(palette.roof);
  }
  let edge = ul == 0 || ul == len - 1 || vl == 0 || vl == depth - 1;
  if !edge {
    return PlannedCell::block(BlockKind::Air);
  }
  let doorway = vl == 0 && ul == len / 2 && y <= DOORWAY_TOP;
  if doorway {
    return PlannedCell::block(BlockKind::Air);
  }
  let end = ul == 0 || ul == len - 1;
  if end && vl == depth / 2 && y == WINDOW_Y {
    return PlannedCell::block(BlockKind::GlassPane);
  }
  PlannedCell::block(walls)
}

/// Paints a farm: farmland on the floor layer and a crop above each block,
/// chosen by the style's shares (L1118).
fn paint_farm(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  style: VillageStyle,
  lot: &Lot,
  size: [i32; 3],
) {
  let [len, depth, _] = size;
  for vl in 0..depth {
    for ul in 0..len {
      lot.put(grid, ul, vl, 0, PlannedCell::block(BlockKind::Farmland));
      let crop = style.crop(rng.next_f64());
      lot.put(grid, ul, vl, 1, PlannedCell::block(crop));
    }
  }
}

/// Paints an animal pen: grass on the floor layer, a fence around it with
/// an opening on the street side, and a hay bale inside (APPROX: no
/// animals are placed, since mobs are gaps).
fn paint_pen(
  grid: &mut PlanGrid,
  palette: Palette,
  lot: &Lot,
  size: [i32; 3],
) {
  let [len, depth, _] = size;
  for vl in 0..depth {
    for ul in 0..len {
      lot.put(grid, ul, vl, 0, PlannedCell::block(BlockKind::GrassBlock));
      let edge = ul == 0 || ul == len - 1 || vl == 0 || vl == depth - 1;
      let opening = vl == 0 && ul == len / 2;
      if edge && !opening {
        lot.put(grid, ul, vl, 1, PlannedCell::block(palette.fence));
      }
    }
  }
  lot.put(grid, 1, 1, 1, PlannedCell::block(BlockKind::HayBale));
}

/// Paints a meeting point: a plaza of the palette's paving, with a bell at
/// its centre (L1151, L1141).
fn paint_meeting_point(
  grid: &mut PlanGrid,
  palette: Palette,
  lot: &Lot,
  size: [i32; 3],
) {
  let [len, depth, _] = size;
  for vl in 0..depth {
    for ul in 0..len {
      lot.put(grid, ul, vl, 0, PlannedCell::block(palette.plaza));
    }
  }
  lot.put(
    grid,
    len / 2,
    depth / 2,
    1,
    PlannedCell::block(BlockKind::Bell),
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{lots, pick, table, VillageBuilding};
  use crate::village_style::VillageStyle;
  use haiku_core::Rng;
  use haiku_world::ChestLoot;

  /// The sum of the lot weights of a style.
  fn total(style: VillageStyle) -> u32 {
    lots(style).iter().map(|&(_, w)| w).sum()
  }

  #[test]
  fn r357_a_small_house_is_five_by_five_by_five() {
    let size = VillageBuilding::SmallHouse.footprint();
    assert_eq!(size, Some([5, 5, 5]), "APPROX: no size is given");
  }

  #[test]
  fn r357_an_empty_lot_has_no_footprint() {
    assert_eq!(VillageBuilding::Empty.footprint(), None);
  }

  #[test]
  fn r357_the_plains_weights_total_the_spec_sum() {
    assert_eq!(total(VillageStyle::Plains), 87, "L1151 weights");
  }

  #[test]
  fn r357_the_other_styles_total_the_spec_sums() {
    assert_eq!(total(VillageStyle::Desert), 72, "L1152 weights");
    assert_eq!(total(VillageStyle::Savanna), 81, "L1153 weights");
    assert_eq!(total(VillageStyle::Snowy), 68, "L1154 weights");
    assert_eq!(total(VillageStyle::Taiga), 76, "L1155 weights");
  }

  #[test]
  fn r357_a_pick_always_names_a_listed_building() {
    let mut rng = Rng::new(5);
    for _ in 0..200 {
      let building = pick(VillageStyle::Snowy, &mut rng);
      let listed = lots(VillageStyle::Snowy)
        .iter()
        .any(|&(b, _)| b == building);
      assert!(listed, "{building:?} is not a snowy lot");
    }
  }

  #[test]
  fn r357_every_house_holds_its_style_table() {
    for (style, want) in [
      (VillageStyle::Plains, ChestLoot::VillagePlainsHouse),
      (VillageStyle::Desert, ChestLoot::VillageDesertHouse),
      (VillageStyle::Savanna, ChestLoot::VillageSavannaHouse),
      (VillageStyle::Snowy, ChestLoot::VillageSnowyHouse),
      (VillageStyle::Taiga, ChestLoot::VillageTaigaHouse),
    ] {
      let got = table(style, VillageBuilding::SmallHouse);
      assert_eq!(got, Some(want), "{style:?} small house");
    }
  }

  #[test]
  fn r357_the_workplaces_hold_the_tables_the_notes_name() {
    let cart = VillageBuilding::Cartographer;
    assert_eq!(
      table(VillageStyle::Plains, cart),
      Some(ChestLoot::VillageCartographer)
    );
    let armorer = VillageBuilding::Armorer;
    assert_eq!(table(VillageStyle::Plains, armorer), None, "snowy only");
    assert_eq!(
      table(VillageStyle::Snowy, armorer),
      Some(ChestLoot::VillageArmorer)
    );
    let butcher = VillageBuilding::Butcher;
    assert_eq!(table(VillageStyle::Plains, butcher), None);
    assert_eq!(
      table(VillageStyle::Savanna, butcher),
      Some(ChestLoot::VillageButcher)
    );
  }

  #[test]
  fn r357_farms_and_pens_hold_no_chest() {
    for style in [
      VillageStyle::Plains,
      VillageStyle::Desert,
      VillageStyle::Savanna,
      VillageStyle::Snowy,
      VillageStyle::Taiga,
    ] {
      assert_eq!(table(style, VillageBuilding::LargeFarm), None);
      assert_eq!(table(style, VillageBuilding::AnimalPen), None);
    }
  }
}
