//! Stand: one place where a creature on foot can be (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction, Vec3};
use haiku_player::Body;

use crate::nav_block::{NavBlock, PX};
use crate::nav_traits::NavTraits;
use crate::nav_view::{cell_of, NavView};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the feet are lifted before their cell is read, in pixels. The
/// top of farmland and of a path lies a little below that of a full block,
/// and a body on it is seen as standing in the cell above.
const LIFT_PX: i32 = 2;

/// The height of the feet of a swimmer over the bottom of the topmost cell
/// of water, in pixels: a held swim-up keeps a body about there.
const AFLOAT_PX: i32 = 8;

/// How far the feet may be from a floor to stand on it, in pixels.
const SNAP_PX: i32 = 2;

/// How far they may be from the nearest floor when none fits so well, in
/// pixels: a body on the lower half of a stair is 8 from the floors on both
/// sides. The step height of 0.6 is 9.6.
const BETWEEN_PX: i32 = 9;

/// The highest top of a block that counts as a floor to stand still on, in
/// pixels. The top of a fence, at 24, is none.
pub(crate) const FLOOR_PX: u8 = 16;

/// How far below a floor that of the next column may lie, in pixels, before
/// the place is at the edge of a drop: a jump comes back up that much.
const EDGE_PX: i32 = 18;

/// The levels that `Stand::near` tries, from the one asked for outward.
const LEVELS: [i32; 7] = [0, -1, 1, -2, 2, -3, 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A place to be in the middle of a column: on a floor, or afloat in deep
/// water (R574). A route is a chain of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stand {
  /// The cell of the feet, as `feet_cell` reads it.
  pub(crate) cell: BlockPos,
  /// The height of the feet, in pixels.
  pub(crate) floor: i32,
  /// Whether it swims there.
  pub(crate) afloat: bool,
  /// Whether it hangs on a ladder there, with no floor under its feet
  /// (villager document, 16.4; R577).
  pub(crate) clings: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell of the feet `feet`, lifted by two pixels. Every rule about the
/// cells around a villager reads its feet so (R574).
pub(crate) fn feet_cell(feet: Vec3) -> BlockPos {
  let lift = f64::from(LIFT_PX) / f64::from(PX);
  BlockPos::containing(feet + Vec3::new(0.0, lift, 0.0))
}

/// The room a body of `height` blocks needs over its floor, in pixels.
pub(crate) fn head_room(height: f64) -> i32 {
  (height * f64::from(PX)).ceil() as i32
}

impl Stand {
  /// The place on the floor at the height `floor`, in pixels, in the
  /// column (`x`, `z`).
  pub(crate) fn ground(x: i32, floor: i32, z: i32) -> Stand {
    Stand {
      cell: BlockPos::new(x, cell_of(floor + LIFT_PX), z),
      floor,
      afloat: false,
      clings: false,
    }
  }

  /// The place at the surface of deep water, whose topmost cell is `cell`.
  pub(crate) fn afloat(cell: BlockPos) -> Stand {
    Stand {
      cell,
      floor: cell.y * PX + AFLOAT_PX,
      afloat: true,
      clings: false,
    }
  }

  /// The place on the ladder in the cell `cell`: on the floor under it at
  /// its foot, and else on the rung at the bottom of the cell. `None` when
  /// no ladder is there, when water is there, and over something that hurts
  /// (villager document, 16.4; R577).
  pub(crate) fn rung(view: &NavView<'_>, cell: BlockPos) -> Option<Stand> {
    let own = view.block(cell);
    let below = view.block(cell.add(0, -1, 0));
    let usable = own.has(NavTraits::LADDER) && !own.has(NavTraits::WATER);
    if !usable || below.has(NavTraits::SHUNNED) {
      return None;
    }
    let floor = (cell.y - 1) * PX + i32::from(below.top);
    let ground = Stand::ground(cell.x, floor, cell.z);
    if (1..=FLOOR_PX).contains(&below.top) && ground.cell == cell {
      return Some(ground);
    }
    Some(Stand {
      cell,
      floor: cell.y * PX,
      afloat: false,
      clings: true,
    })
  }

  /// The place on the ladder to which `body` holds on in the air. `None` for
  /// one that stands on a floor, swims, or has no ladder at its feet (R577).
  pub(crate) fn hanging(view: &NavView<'_>, body: &Body) -> Option<Stand> {
    if body.on_ground || body.in_water {
      return None;
    }
    Stand::rung(view, BlockPos::containing(body.pos))
  }

  /// Where the feet of a body are that stands here.
  pub(crate) fn feet(self) -> Vec3 {
    Vec3::new(
      f64::from(self.cell.x) + 0.5,
      f64::from(self.floor) / f64::from(PX),
      f64::from(self.cell.z) + 0.5,
    )
  }

  /// Where `body` stands now: the surface of the deep water it is in, or
  /// the floor under it. A body on an edge has its middle over a hole, so
  /// the columns that its box touches count, the nearest first. On the
  /// lower half of a stair it stands on no floor of a column, and the one
  /// below it or above it counts. `None` while it falls or jumps.
  pub(crate) fn of_body(view: &NavView<'_>, body: &Body) -> Option<Stand> {
    let own = BlockPos::containing(body.pos);
    if body.in_water && view.is_deep(own) {
      let mut top = own;
      while view.block(top.add(0, 1, 0)).has(NavTraits::WATER) {
        top = top.add(0, 1, 0);
      }
      return Some(Stand::afloat(top));
    }
    if !body.on_ground {
      return None;
    }
    let feet = (body.pos.y * f64::from(PX)).round() as i32;
    let half = body.params.width / 2.0;
    let mut columns = vec![(own.x, own.z)];
    for dx in [-half, half] {
      for dz in [-half, half] {
        let corner = body.pos + Vec3::new(dx, 0.0, dz);
        let cell = BlockPos::containing(corner);
        columns.push((cell.x, cell.z));
      }
    }
    let aside =
      |stand: &Stand| (stand.feet() - body.pos).horizontal_length();
    let nearest = |slack: i32| {
      columns
        .iter()
        .filter_map(|&(x, z)| {
          let floor = floor_near(view, x, z, feet, slack)?;
          Some(Stand::ground(x, floor, z))
        })
        .min_by(|a, b| aside(a).total_cmp(&aside(b)))
    };
    nearest(SNAP_PX).or_else(|| nearest(BETWEEN_PX))
  }

  /// The place to stand with the feet in the cell `cell` and `head` pixels
  /// of free room over the floor, if there is one.
  pub(crate) fn in_cell(
    view: &NavView<'_>,
    cell: BlockPos,
    head: i32,
  ) -> Option<Stand> {
    let own = view.block(cell);
    let below = view.block(cell.add(0, -1, 0));
    let sound = !below.has(NavTraits::SHUNNED);
    let floor = if own.top > 0 {
      cell.y * PX + i32::from(own.top)
    } else if (1..=FLOOR_PX).contains(&below.top) && sound {
      (cell.y - 1) * PX + i32::from(below.top)
    } else {
      return None;
    };
    let stand = Stand::ground(cell.x, floor, cell.z);
    let band = (floor, floor + head);
    let free = stand.cell == cell
      && !own.has(NavTraits::WATER)
      && view.is_clear(cell.x, cell.z, band)
      && view.is_safe(cell.x, cell.z, band);
    free.then_some(stand)
  }

  /// The place to stand in the column of `cell` whose cell is nearest to
  /// it, at most 3 cells up or down.
  pub(crate) fn near(
    view: &NavView<'_>,
    cell: BlockPos,
    head: i32,
  ) -> Option<Stand> {
    LEVELS
      .into_iter()
      .find_map(|dy| Stand::in_cell(view, cell.add(0, dy, 0), head))
  }

  /// The block whose top is the floor here. For a swimmer it is the water.
  pub(crate) fn ground_block(self, view: &NavView<'_>) -> NavBlock {
    let y = cell_of(self.floor - 1);
    view.block(BlockPos::new(self.cell.x, y, self.cell.z))
  }

  /// Whether open lava is beside this place: at the feet, or as the floor
  /// of a cell beside them (villager document, 16.3; R577).
  ///
  /// APPROX: "beside" is on the four sides.
  pub(crate) fn beside_lava(self, view: &NavView<'_>) -> bool {
    Direction::HORIZONTAL.into_iter().any(|side| {
      let at = self.cell.offset(side);
      let block = view.block(at);
      let below = at.add(0, -1, 0);
      block.has(NavTraits::LAVA)
        || (block.top == 0 && view.block(below).has(NavTraits::LAVA))
    })
  }

  /// Whether this is a no-stop cell: a villager without a goal passes
  /// through it and never stands still in it (villager document, 16.3;
  /// R577). In deep water it has no footing at all.
  ///
  /// APPROX: the four cells around a door count and not only the two before
  /// and behind it. "A cell beside a trap or beside a drop of 4 cells or
  /// more" is one with a floor beside it that no jump comes back up from, so
  /// a pit of 2 cells counts, whether it is a trap or not. A cell beside
  /// lava counts too.
  pub(crate) fn is_no_stop(self, view: &NavView<'_>) -> bool {
    self.afloat
      || view.block(self.cell).has(NavTraits::PASSAGE)
      || self.ground_block(view).has(NavTraits::PERCH)
      || self.beside_lava(view)
      || Direction::HORIZONTAL.into_iter().any(|side| {
        let next = self.cell.offset(side);
        view.block(next).has(NavTraits::DOOR) || self.is_edge(view, next)
      })
  }

  /// Whether a body that is pushed from here into the column of `next`
  /// falls more than a cell. The surface of water counts as a floor.
  fn is_edge(self, view: &NavView<'_>, next: BlockPos) -> bool {
    let lowest = self.floor - EDGE_PX;
    !(cell_of(lowest)..=cell_of(self.floor)).any(|y| {
      let block = view.block(BlockPos::new(next.x, y, next.z));
      let top = if block.top == 0 && block.has(NavTraits::WATER) {
        AFLOAT_PX
      } else {
        i32::from(block.top)
      };
      top > 0 && y * PX + top >= lowest
    })
  }
}

/// The height of the floor in the column (`x`, `z`) that feet at the height
/// `feet` rest on, at most `slack` above or below them, all in pixels.
fn floor_near(
  view: &NavView<'_>,
  x: i32,
  z: i32,
  feet: i32,
  slack: i32,
) -> Option<i32> {
  let cell = cell_of(feet);
  [cell, cell - 1].into_iter().find_map(|y| {
    let top = view.block(BlockPos::new(x, y, z)).top;
    let floor = y * PX + i32::from(top);
    (top > 0 && (floor - feet).abs() <= slack).then_some(floor)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::mob::Mob;
  use crate::natural_spawner::tests::sealed_world;
  use haiku_content::{
    BlockKind, BlockStateId, Content, DyeColor, Half, MobKind, PropertyKey,
    RockKind, WoodType,
  };
  use haiku_world::{SetBlockFlags, World};

  /// The room an adult villager needs over its floor, in pixels.
  pub(crate) const ADULT: i32 = 32;

  /// A stone room of one chunk: the floor's top at y 64, the roof at y 70.
  pub(crate) fn room() -> World {
    sealed_world(BlockKind::Rock(RockKind::Stone))
  }

  /// Writes the state `s` into the cell (`x`, `y`, `z`), with no other work.
  pub(crate) fn put_state(
    w: &mut World,
    at: (i32, i32, i32),
    s: BlockStateId,
  ) {
    let pos = BlockPos::new(at.0, at.1, at.2);
    w.set_block(pos, s, SetBlockFlags::RAW).expect("loaded");
  }

  /// Writes the default state of `kind` into the cell (`x`, `y`, `z`).
  pub(crate) fn put(w: &mut World, at: (i32, i32, i32), kind: BlockKind) {
    let s = w.content().blocks.default_state(kind);
    put_state(w, at, s);
  }

  /// The body of an adult villager with its feet at `feet`, on the ground.
  pub(crate) fn villager_body(feet: Vec3) -> Body {
    let def = Content::get().mob(MobKind::Villager);
    let mut body = Body::new(feet, Mob::body_params(def, false));
    body.on_ground = true;
    body
  }

  #[test]
  fn r574_a_place_to_stand_needs_a_floor_and_room_for_the_head() {
    let mut w = room();
    put(&mut w, (3, 64, 3), BlockKind::Farmland);
    put(&mut w, (4, 64, 3), BlockKind::Bed(DyeColor::Red));
    put(&mut w, (5, 64, 3), BlockKind::Fence(WoodType::Oak));
    put(&mut w, (6, 64, 3), BlockKind::Lava);
    put(&mut w, (7, 65, 3), BlockKind::Rock(RockKind::Stone));
    put(&mut w, (8, 64, 3), BlockKind::Composter);
    let view = NavView::new(&w);
    let floor = |x: i32, y: i32| {
      let cell = BlockPos::new(x, y, 3);
      Stand::in_cell(&view, cell, ADULT).map(|stand| stand.floor)
    };
    assert_eq!(floor(2, 64), Some(64 * PX), "the stone floor");
    assert_eq!(floor(2, 65), None, "nothing to stand on");
    assert_eq!(floor(3, 65), Some(64 * PX + 15), "on the farmland");
    assert_eq!(floor(3, 64), None, "inside the farmland");
    assert_eq!(floor(4, 64), Some(64 * PX + 9), "on the bed");
    assert_eq!(floor(5, 65), None, "no rest on a fence");
    assert_eq!(floor(6, 64), None, "in lava");
    assert_eq!(floor(7, 64), None, "a stone at the head");
    assert_eq!(floor(8, 65), None, "over the well of a composter");
    let low = Stand::in_cell(&view, BlockPos::new(7, 64, 3), 16);
    assert!(low.is_some(), "a child fits under the stone");
    let near = Stand::near(&view, BlockPos::new(3, 62, 3), ADULT);
    assert_eq!(near.map(|stand| stand.cell.y), Some(65));
  }

  #[test]
  fn r574_a_body_stands_on_the_floor_under_it_or_beside_it() {
    let mut w = room();
    put(&mut w, (3, 64, 3), BlockKind::Farmland);
    let view = NavView::new(&w);
    let at = |x: f64, y: f64| {
      let body = villager_body(Vec3::new(x, y, 3.5));
      Stand::of_body(&view, &body).map(|stand| (stand.cell, stand.floor))
    };
    let stone = (BlockPos::new(5, 64, 3), 64 * PX);
    assert_eq!(at(5.5, 64.0), Some(stone));
    let field = (BlockPos::new(3, 65, 3), 64 * PX + 15);
    assert_eq!(at(3.5, 64.9375), Some(field), "in the cell above");
    assert_eq!(at(4.1, 64.9375), Some(field), "its middle is past the edge");
    assert_eq!(at(5.5, 64.9375), None, "nothing is there");
    let mut falling = villager_body(Vec3::new(5.5, 64.0, 3.5));
    falling.on_ground = false;
    assert_eq!(Stand::of_body(&view, &falling), None);
  }

  #[test]
  fn r574_a_body_on_the_lower_half_of_a_stair_stands_beside_it_or_on_it() {
    // The stair rises to the east. Its lower half is 8 pixels over the
    // floor before it and 8 under its own top.
    let mut w = room();
    let blocks = &Content::get().blocks;
    let oak = BlockKind::WoodStairs(WoodType::Oak);
    let mut stair = blocks.default_state(oak);
    for (key, value) in [
      (PropertyKey::HorizontalFacing, 1),
      (PropertyKey::Half, Half::Bottom.index()),
    ] {
      stair = blocks.with_value(stair, key, value);
    }
    put_state(&mut w, (4, 64, 3), stair);
    let view = NavView::new(&w);
    let at = |x: f64| {
      let body = villager_body(Vec3::new(x, 64.5, 3.5));
      Stand::of_body(&view, &body).map(|stand| (stand.cell, stand.floor))
    };
    let foot = (BlockPos::new(3, 64, 3), 64 * PX);
    assert_eq!(at(3.9), Some(foot), "its middle is before the stair");
    let top = (BlockPos::new(4, 65, 3), 65 * PX);
    assert_eq!(at(4.1), Some(top), "its middle is over the stair");
  }

  #[test]
  fn r574_a_body_in_deep_water_is_at_its_surface() {
    let mut w = room();
    for y in [64, 65, 66] {
      put(&mut w, (3, y, 3), BlockKind::Water);
    }
    put(&mut w, (6, 64, 3), BlockKind::Water);
    let view = NavView::new(&w);
    let mut body = villager_body(Vec3::new(3.5, 64.2, 3.5));
    body.on_ground = false;
    body.in_water = true;
    let stand = Stand::of_body(&view, &body).expect("it swims");
    assert_eq!(stand, Stand::afloat(BlockPos::new(3, 66, 3)));
    let mut wading = villager_body(Vec3::new(6.5, 64.0, 3.5));
    wading.in_water = true;
    let stand = Stand::of_body(&view, &wading).expect("it walks");
    assert!(!stand.afloat, "one cell of water has a floor");
  }

  /// The places on the floor of the test room, by their columns, that are
  /// no-stop cells.
  fn no_stops(w: &World, columns: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let view = NavView::new(w);
    let is_one = |&(x, z): &(i32, i32)| {
      let cell = BlockPos::new(x, 64, z);
      let stand = Stand::near(&view, cell, ADULT).expect("a floor");
      stand.is_no_stop(&view)
    };
    columns.iter().copied().filter(is_one).collect()
  }

  #[test]
  fn r577_nobody_stands_still_in_a_passage_or_on_furniture() {
    // Villager document 16.3, "No-stop cells".
    let mut w = room();
    let oak = WoodType::Oak;
    for (x, kind) in [
      (2, BlockKind::WoodStairs(oak)),
      (4, BlockKind::Ladder),
      (6, BlockKind::Rail),
      (8, BlockKind::Bed(DyeColor::Red)),
      (10, BlockKind::CraftingTable),
      (12, BlockKind::FlowerPot),
    ] {
      put(&mut w, (x, 64, 3), kind);
    }
    let row: Vec<(i32, i32)> = (1..=13).map(|x| (x, 3)).collect();
    let even: Vec<(i32, i32)> =
      row.iter().copied().filter(|(x, _)| x % 2 == 0).collect();
    assert_eq!(no_stops(&w, &row), even, "and the cells between are none");
    // The doorway, and the cells around it.
    put(&mut w, (5, 64, 8), BlockKind::WoodDoor(oak));
    let around = [(5, 8), (4, 8), (6, 8), (5, 7), (5, 9)];
    assert_eq!(no_stops(&w, &around), around.to_vec());
    let apart = [(3, 8), (7, 8), (4, 7), (6, 9)];
    assert!(no_stops(&w, &apart).is_empty());
    // Farmland, a carpet and one cell of water are ordinary.
    put(&mut w, (9, 63, 9), BlockKind::Farmland);
    put(&mut w, (11, 64, 9), BlockKind::Carpet(DyeColor::Red));
    put(&mut w, (13, 63, 9), BlockKind::Water);
    let plain = [(9, 9), (11, 9), (12, 9), (13, 8)];
    assert!(no_stops(&w, &plain).is_empty());
  }

  #[test]
  fn r577_nobody_stands_still_at_an_edge_or_beside_lava() {
    // Villager document 16.3. The floor of the room is two blocks thick, so
    // a hole through it is bottomless here.
    let mut w = room();
    put(&mut w, (4, 63, 4), BlockKind::Air);
    let beside = no_stops(&w, &[(3, 4), (4, 3)]);
    assert!(beside.is_empty(), "one cell deep");
    put(&mut w, (4, 62, 4), BlockKind::Air);
    let around = [(3, 4), (5, 4), (4, 3), (4, 5)];
    assert_eq!(no_stops(&w, &around), around.to_vec());
    let apart = no_stops(&w, &[(3, 3), (2, 4)]);
    assert!(apart.is_empty(), "not beside it");
    // Water at the level of the floor holds a body, a well does not.
    put(&mut w, (4, 62, 4), BlockKind::Water);
    put(&mut w, (4, 61, 4), BlockKind::Water);
    assert_eq!(no_stops(&w, &around), around.to_vec(), "it lies too low");
    put(&mut w, (4, 63, 4), BlockKind::Water);
    assert!(no_stops(&w, &around).is_empty());
    put(&mut w, (10, 63, 10), BlockKind::Lava);
    let hot = [(9, 10), (11, 10), (10, 9), (10, 11)];
    assert_eq!(no_stops(&w, &hot), hot.to_vec());
    // A block over the lava keeps the villager away from it.
    put(&mut w, (10, 64, 10), BlockKind::Rock(RockKind::Stone));
    assert!(no_stops(&w, &hot).is_empty());
  }

  #[test]
  fn r577_a_ladder_is_held_on_to_where_no_floor_is_under_it() {
    // Villager document 16.4. The ladder hangs over the floor of the room at
    // x 3, and in a shaft at x 5.
    let mut w = room();
    put(&mut w, (3, 64, 3), BlockKind::Ladder);
    put(&mut w, (3, 65, 3), BlockKind::Ladder);
    put(&mut w, (5, 63, 3), BlockKind::Ladder);
    put(&mut w, (5, 62, 3), BlockKind::Air);
    let view = NavView::new(&w);
    let rung = |x: i32, y: i32| Stand::rung(&view, BlockPos::new(x, y, 3));
    assert_eq!(rung(3, 64), Some(Stand::ground(3, 64 * PX, 3)));
    let second = rung(3, 65).expect("a ladder");
    assert_eq!((second.floor, second.clings), (65 * PX, true));
    assert_eq!(rung(3, 66), None, "above it");
    assert!(rung(5, 63).is_some_and(|stand| stand.clings));
    // A body in the air holds on to it, one on the floor stands.
    let mut body = villager_body(Vec3::new(3.5, 65.1, 3.5));
    assert_eq!(Stand::hanging(&view, &body), None);
    body.on_ground = false;
    assert_eq!(Stand::hanging(&view, &body), Some(second));
    body.pos = Vec3::new(4.5, 65.1, 3.5);
    assert_eq!(Stand::hanging(&view, &body), None);
  }

  #[test]
  fn r574_the_feet_on_farmland_are_in_the_cell_above_it() {
    let cell = |y: f64| feet_cell(Vec3::new(0.5, y, 0.5)).y;
    assert_eq!(cell(64.0), 64);
    assert_eq!(cell(63.9375), 64, "farmland and paths");
    assert_eq!(cell(64.5625), 64, "a bed");
    assert_eq!(cell(64.8), 64);
  }
}
