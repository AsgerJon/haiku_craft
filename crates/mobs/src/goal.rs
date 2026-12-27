//! Goal: where a walk ends (villager document, sections 5, 7 and 16.3;
//! R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::nav_block::PX;
use crate::nav_traits::NavTraits;
use crate::nav_view::NavView;
use crate::stand::Stand;
use crate::step_rules::{side_between, WALK_COST};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far below the bottom of a bed's cell a villager may stand to lie
/// down in it, in pixels: a jump clears that much (APPROX).
const BED_BELOW_PX: i32 = 18;

/// How far above the bottom of a bed's cell it may stand, in pixels.
const BED_ABOVE_PX: i32 = 16;

/// The top of a block that fills its cell, in pixels.
const FULL: u8 = 16;

/// How near a bell a villager stands that gathers there, in blocks (villager
/// document, 16.6; R577).
const BELL_REACH: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The end of a walk. It is a place from which the goal can be used, never
/// the nearest point on the wrong side of a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Goal {
  /// Stand in this cell.
  Cell(BlockPos),
  /// Stand within `reach` blocks of the middle of the cell `at`.
  Near {
    /// The cell.
    at: BlockPos,
    /// The distance from the feet to its middle.
    reach: f64,
  },
  /// Stand where the job site at this cell can be used (`at_work`).
  AtSite(BlockPos),
  /// Stand beside one half of the bed.
  Beside {
    /// The head half, which names the bed.
    head: BlockPos,
    /// The foot half.
    foot: BlockPos,
  },
  /// Stand under a roof. By the careful rules a search asks for a closed
  /// house too (`RouteSearch::nearest`; villager document, 16.1; R577).
  Shelter,
  /// Stand where a farmer can work on the crop in this cell
  /// (`beside_crop`; R575).
  AtCrop(BlockPos),
  /// Stand on ground out of the water: a bank (villager document, 16.3;
  /// R577).
  Bank,
  /// Stand where a villager without a goal may stand still
  /// (`Stand::is_no_stop`; villager document, 16.3; R577).
  Ordinary,
  /// Stand on any floor that is not in the way of another one, which the
  /// search is told (villager document, 16.6; R577).
  Aside,
  /// Stand in this cell of its own at the bell (villager document, 16.6;
  /// R577).
  Gather {
    /// The bell.
    bell: BlockPos,
    /// The cell.
    cell: BlockPos,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether a villager with its feet in the cell `feet` works at the job
/// site `site`: it is one of the eight cells around the feet, or one of the
/// nine in the layer under them (villager document, 7, Work).
pub(crate) fn at_work(feet: BlockPos, site: BlockPos) -> bool {
  let away = (site.x - feet.x).abs().max((site.z - feet.z).abs());
  let beside = site.y == feet.y && away == 1;
  let under = site.y == feet.y - 1 && away <= 1;
  beside || under
}

/// Whether a farmer with its feet in the cell `feet` can work on the crop in
/// the cell `crop`: it stands in it or in one of the 26 around it (villager
/// document, 8.2: "acts on cells it stands next to"; R575).
pub(crate) fn beside_crop(feet: BlockPos, crop: BlockPos) -> bool {
  let (dx, dy, dz) = (crop.x - feet.x, crop.y - feet.y, crop.z - feet.z);
  dx.abs().max(dy.abs()).max(dz.abs()) <= 1
}

impl Goal {
  /// To be at the bell in the cell `bell`, wherever there is room (villager
  /// document, 16.6; R577).
  pub(crate) fn at_bell(bell: BlockPos) -> Goal {
    Goal::Near {
      at: bell,
      reach: BELL_REACH,
    }
  }

  /// The bed, job site or other cell the walk is about, `None` when any
  /// cell of a kind will do.
  pub(crate) fn place(self) -> Option<BlockPos> {
    match self {
      Goal::Cell(at)
      | Goal::Near { at, .. }
      | Goal::AtSite(at)
      | Goal::AtCrop(at) => Some(at),
      Goal::Beside { head, .. } => Some(head),
      Goal::Gather { bell, .. } => Some(bell),
      Goal::Shelter | Goal::Bank | Goal::Ordinary | Goal::Aside => None,
    }
  }

  /// Whether a walk may end at `stand`.
  pub(crate) fn met(self, view: &NavView<'_>, stand: Stand) -> bool {
    match self {
      Goal::Cell(at) => stand.cell == at,
      Goal::Near { at, reach } => {
        (at.center() - stand.feet()).length() <= reach
      }
      Goal::AtSite(site) => {
        at_work(stand.cell, site) && reaches(view, stand.cell, site)
      }
      Goal::Beside { head, foot } => {
        let halves = [head, foot];
        !halves.contains(&stand.cell)
          && !stand.afloat
          && halves.into_iter().any(|half| borders(view, stand, half))
      }
      Goal::Shelter => {
        !stand.afloat && view.has_roof(stand.cell.add(0, 1, 0))
      }
      Goal::AtCrop(at) => !stand.afloat && beside_crop(stand.cell, at),
      Goal::Bank => {
        !stand.afloat && !view.block(stand.cell).has(NavTraits::WATER)
      }
      Goal::Ordinary => !stand.is_no_stop(view),
      Goal::Aside => !stand.afloat,
      Goal::Gather { cell, .. } => stand.cell == cell,
    }
  }

  /// A cost that no way from the cell `from` to the goal is below, for the
  /// order in which a search looks at cells.
  pub(crate) fn estimate(self, from: BlockPos) -> u32 {
    let level = |to: BlockPos, slack: i32| {
      let steps = (to.x - from.x).abs() + (to.z - from.z).abs() - slack;
      u32::try_from(steps.max(0)).expect("a length") * WALK_COST
    };
    match self {
      Goal::Cell(at) | Goal::Gather { cell: at, .. } => level(at, 0),
      // A circle of the radius r reaches 1.42 r along the two axes.
      Goal::Near { at, reach } => level(at, (reach * 1.5).ceil() as i32),
      Goal::AtSite(site) => level(site, 2),
      Goal::Beside { head, foot } => level(head, 1).min(level(foot, 1)),
      Goal::Shelter | Goal::Bank | Goal::Ordinary | Goal::Aside => 0,
      Goal::AtCrop(at) => level(at, 2),
    }
  }
}

/// Whether a villager in the cell `feet` can use the site `site` at which
/// `at_work` holds: no door or other panel stands between, and no corner of
/// two walls. APPROX: the document speaks only of the cells.
fn reaches(view: &NavView<'_>, feet: BlockPos, site: BlockPos) -> bool {
  if site.y < feet.y {
    return true;
  }
  if let Some(side) = side_between(feet, site) {
    return !view.block(feet).blocks_side(side);
  }
  [
    feet.add(site.x - feet.x, 0, 0),
    feet.add(0, 0, site.z - feet.z),
  ]
  .into_iter()
  .any(|corner| view.block(corner).top < FULL)
}

/// Whether `stand` is next to the bed half `half`, about at its height and
/// with nothing between.
fn borders(view: &NavView<'_>, stand: Stand, half: BlockPos) -> bool {
  let Some(side) = side_between(stand.cell, half) else {
    return false;
  };
  let bottom = half.y * PX;
  let levels = bottom - BED_BELOW_PX..=bottom + BED_ABOVE_PX;
  levels.contains(&stand.floor)
    && !view.block(stand.cell).blocks_side(side)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stand::tests::{put, room};
  use haiku_content::{BlockKind, RockKind};

  /// The stand on the stone floor of the test room in the column (`x`, `z`).
  fn on_floor(x: i32, z: i32) -> Stand {
    Stand::ground(x, 64 * PX, z)
  }

  #[test]
  fn r574_a_villager_works_from_17_cells_around_its_site() {
    // Villager document 7: the eight cells around the feet, and the nine
    // in the layer directly under them.
    let feet = BlockPos::new(5, 64, 5);
    let mut cells = Vec::new();
    for dx in -2..=2 {
      for dy in -2..=2 {
        for dz in -2..=2 {
          let site = feet.add(dx, dy, dz);
          if at_work(feet, site) {
            cells.push((dx, dy, dz));
          }
        }
      }
    }
    assert_eq!(cells.len(), 17);
    assert!(cells.contains(&(1, 0, 1)) && cells.contains(&(0, -1, 0)));
    assert!(!cells.contains(&(0, 0, 0)) && !cells.contains(&(1, 1, 0)));
  }

  #[test]
  fn r574_a_site_is_not_used_around_a_corner_of_walls() {
    let mut w = room();
    let site = BlockPos::new(5, 64, 5);
    put(&mut w, (5, 64, 5), BlockKind::Lectern);
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut w, (4, 64, 5), stone);
    let goal = Goal::AtSite(site);
    let met = |w: &haiku_world::World, x: i32, z: i32| {
      goal.met(&NavView::new(w), on_floor(x, z))
    };
    assert!(met(&w, 6, 5) && met(&w, 4, 4), "beside it, and one open side");
    assert!(!met(&w, 3, 5), "two cells away, behind the stone");
    put(&mut w, (5, 64, 4), stone);
    assert!(!met(&w, 4, 4), "both sides of the corner are walls");
  }

  #[test]
  fn r574_a_bed_is_reached_from_its_long_sides_and_ends() {
    let w = room();
    let view = NavView::new(&w);
    let head = BlockPos::new(5, 64, 5);
    let foot = BlockPos::new(6, 64, 5);
    let goal = Goal::Beside { head, foot };
    let mut around = 0;
    for x in 2..=9 {
      for z in 2..=8 {
        let met = goal.met(&view, on_floor(x, z));
        around += u32::from(met);
        // Never across a wall, which has a cell of its own.
        let gap = (x - 5).abs().min((x - 6).abs()) + (z - 5).abs();
        assert_eq!(met, gap == 1, "({x}, {z})");
      }
    }
    assert_eq!(around, 6);
    assert_eq!(goal.place(), Some(head));
  }

  #[test]
  fn r574_the_estimate_is_never_above_the_length_of_a_way() {
    let from = BlockPos::new(0, 64, 0);
    let at = BlockPos::new(6, 64, 3);
    assert_eq!(Goal::Cell(at).estimate(from), 90);
    assert_eq!(Goal::AtSite(at).estimate(from), 70);
    let near = Goal::Near { at, reach: 4.0 };
    assert_eq!(near.estimate(from), 30);
    assert_eq!(near.estimate(at), 0);
    let foot = BlockPos::new(5, 64, 3);
    let bed = Goal::Beside { head: at, foot };
    assert_eq!(bed.estimate(from), 70);
    assert_eq!(Goal::Shelter.estimate(from), 0);
  }

  #[test]
  fn r575_a_farmer_works_from_the_cell_of_a_crop_and_those_around_it() {
    // Villager document 8.2.
    let crop = BlockPos::new(5, 64, 5);
    let goal = Goal::AtCrop(crop);
    let w = room();
    let view = NavView::new(&w);
    let mut around = 0;
    for x in 2..=8 {
      for z in 2..=8 {
        let met = goal.met(&view, on_floor(x, z));
        around += u32::from(met);
        let from = BlockPos::new(x, 64, z);
        let steps = goal.estimate(from) / WALK_COST;
        let left = ((x - 5).abs() - 1).max(0) + ((z - 5).abs() - 1).max(0);
        assert!(steps <= left.unsigned_abs(), "{steps} from ({x}, {z})");
      }
    }
    assert_eq!(around, 9);
    assert!(beside_crop(crop.add(1, -1, 0), crop), "a step below it");
    assert!(!beside_crop(crop.add(0, 2, 0), crop));
    assert_eq!(goal.place(), Some(crop));
  }

  #[test]
  fn r577_a_bank_is_dry_and_an_ordinary_cell_is_no_passage() {
    // Villager document 16.3.
    let mut w = room();
    put(&mut w, (5, 64, 5), BlockKind::Water);
    put(&mut w, (8, 64, 5), BlockKind::Rail);
    let view = NavView::new(&w);
    assert!(!Goal::Bank.met(&view, on_floor(5, 5)), "it stands in water");
    assert!(Goal::Bank.met(&view, on_floor(6, 5)));
    let afloat = Stand::afloat(BlockPos::new(6, 64, 5));
    assert!(!Goal::Bank.met(&view, afloat));
    assert!(!Goal::Ordinary.met(&view, on_floor(8, 5)), "on a rail");
    assert!(Goal::Ordinary.met(&view, on_floor(6, 5)));
    for goal in [Goal::Bank, Goal::Ordinary] {
      assert_eq!(goal.place(), None);
      assert_eq!(goal.estimate(BlockPos::new(0, 64, 0)), 0);
    }
  }

  #[test]
  fn r577_a_walk_to_a_cell_at_the_bell_is_about_the_bell() {
    // Villager document 16.6.
    let w = room();
    let view = NavView::new(&w);
    let bell = BlockPos::new(8, 64, 8);
    let cell = BlockPos::new(5, 64, 8);
    let goal = Goal::Gather { bell, cell };
    assert_eq!(goal.place(), Some(bell));
    assert!(goal.met(&view, on_floor(5, 8)));
    assert!(!goal.met(&view, on_floor(7, 8)), "nearer to the bell");
    assert_eq!(goal.estimate(BlockPos::new(1, 64, 8)), 40);
    assert!(Goal::Aside.met(&view, on_floor(3, 3)));
    assert!(!Goal::Aside.met(&view, Stand::afloat(cell)));
    assert_eq!(Goal::Aside.place(), None);
  }

  #[test]
  fn r574_a_shelter_has_a_roof() {
    let mut w = room();
    let view = NavView::new(&w);
    assert!(Goal::Shelter.met(&view, on_floor(5, 5)));
    put(&mut w, (5, 70, 5), BlockKind::Air);
    let view = NavView::new(&w);
    assert!(!Goal::Shelter.met(&view, on_floor(5, 5)));
  }
}
