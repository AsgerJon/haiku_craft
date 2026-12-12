//! One level of the stronghold: staging hall, three arenas, three corner
//! stair rooms and the reward room, with their doors, gates, windows and
//! furniture (design 8.1, 8.2, 9, 10, 12; R529).
//!
//! Local coordinates: the front is south (+v). A player who has entered
//! and walks the route faces north, so "left" is west and "right" is
//! east. The route runs front (south), left (west), back (north), right
//! (east) and ends in the reward room at the front right corner.
//!
//! APPROX: table 8.2 gives sizes and floors, not where doors, windows and
//! furniture stand. Here a door or gate is 3 wide and 4 high in the wall
//! between two spaces, a window is 3 by 3 cells through a two-cell wall
//! in the middle of the wall toward the Well, a corner stair room or
//! reward room steps down in rows of full width (one cell of fall a
//! cell, each flight by the rule of `builder_shaft.rs`: its top stair in
//! the layer of the floor above and its bottom stair on the floor
//! below), a staging hall has 4 beds and 2 chests along its south wall
//! and 5 braziers beside its Well door, as many lit as its level number
//! (R541: the others stand there unlit), and a reward room has its vault
//! and its lore on the east side.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::cell_box::CellBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::point_kind::PointKind;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The free height of a staging hall, a corner room or a reward room.
const LOW_CLEAR: i32 = 7;

/// The free height of an arena (design 8.2).
const ARENA_CLEAR: i32 = 9;

/// The height of a door, a gate or a ward (R529).
const DOOR_HEIGHT: i32 = 4;

/// The beds of one staging place, as the `u` of the bed (design 10.1: at
/// least 4).
const BED_COLUMNS: [i32; 4] = [-9, -7, -5, -3];

/// The provision chests of a staging hall, as their `u` (design 10.1: at
/// least 2).
const CHEST_COLUMNS: [i32; 2] = [3, 5];

/// The first brazier's `u` beside the hall door (design 8.3).
const BRAZIER_FIRST: i32 = 5;

/// The braziers of a hall, lit or not: the level number is lit, out of
/// five (design 8.3; R541).
const BRAZIERS: u8 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One strip of a stepped room: its `u` range, its `v` range, the feet
/// level on it and, for a row of steps, the direction of going down.
type Strip = ((i32, i32), (i32, i32), i32, Option<Direction>);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// Carves a room of one flat floor: shell, air and its named box.
  fn flat_room(
    &mut self,
    part: PlanPart,
    (level, slot): (u8, u8),
    area: CellBox,
    clear: i32,
  ) {
    self.shell(area);
    self.air(area);
    self.name_box(part, level, slot, area, (area.lo[1], clear));
  }

  /// Carves a room whose floor steps down in strips and names it.
  ///
  /// Each strip is `(u range, v range, feet, stair facing)`; a strip with
  /// a facing is a row of stair steps. The box is the bounding box of the
  /// strips and `feet` the figure of table 8.2.
  fn stepped_room(
    &mut self,
    part: PlanPart,
    level: u8,
    strips: &[Strip],
    feet: i32,
  ) {
    let mut whole: Option<CellBox> = None;
    for &(u, v, f, facing) in strips {
      // A row of steps has its stair block at `f` and its free height
      // above it; a flat strip has its feet at `f` (R544, the rule of a
      // flight in `builder_shaft.rs`).
      let bottom = if facing.is_some() { f + 1 } else { f };
      let area = self.bx(u, (bottom, bottom + LOW_CLEAR - 1), v);
      self.shell(area);
      self.air(area);
      if let Some(facing) = facing {
        let step = self.bx(u, (f, f), v);
        self.detail(step, StrongholdRole::Stair { facing });
      }
      whole = Some(match whole {
        Some(w) => CellBox::new(
          [0, 1, 2].map(|a| w.lo[a].min(area.lo[a])),
          [0, 1, 2].map(|a| w.hi[a].max(area.hi[a])),
        ),
        None => area,
      });
    }
    let whole = whole.expect("a stepped room has strips");
    self.name_box(part, level, 0, whole, (feet, LOW_CLEAR));
  }

  /// An open doorway of four cells height from `feet` up.
  fn door(
    &mut self,
    level: u8,
    slot: u8,
    (u, v): ((i32, i32), (i32, i32)),
    feet: i32,
  ) {
    let area = self.bx(u, (feet, feet + DOOR_HEIGHT - 1), v);
    self.air(area);
    self.name_box(PlanPart::Door, level, slot, area, (feet, 0));
  }

  /// A gate of an arena: air that later code closes.
  fn gate(
    &mut self,
    (level, arena): (u8, u8),
    (u, v): ((i32, i32), (i32, i32)),
    feet: i32,
  ) {
    let area = self.bx(u, (feet, feet + DOOR_HEIGHT - 1), v);
    self.air(area);
    self.detail(area, StrongholdRole::Gate { level, arena });
    self.name_box(PlanPart::Gate, level, arena, area, (feet, 0));
  }

  /// A window of three by three cells through the two-cell wall, its
  /// eye cell on the room side, and the fire it must see.
  fn window(
    &mut self,
    (level, slot): (u8, u8),
    area: ((i32, i32), (i32, i32), (i32, i32)),
    eye: (i32, i32, i32),
  ) {
    let boxed = self.bx(area.0, area.1, area.2);
    self.detail(boxed, StrongholdRole::Grate);
    self.name_box(PlanPart::Window, level, slot, boxed, (0, 0));
    self.name_point(PointKind::WindowEye, (level, slot), eye);
  }

  /// One level of the stronghold, by its index from the top.
  pub(crate) fn level(&mut self, idx: usize) {
    let (f, n) = (self.floors[idx], self.numbers[idx]);
    let last = idx + 1 == self.floors.len();
    // Staging hall (front), arenas (left, back, right).
    let hall = self.bx((-10, 10), (f, f + 6), (12, 26));
    self.flat_room(PlanPart::Staging, (n, 0), hall, LOW_CLEAR);
    let west = self.bx((-26, -12), (f - 3, f + 5), (-10, 10));
    self.flat_room(PlanPart::FirstRank, (n, 0), west, ARENA_CLEAR);
    let north = self.bx((-10, 10), (f - 6, f + 2), (-26, -12));
    self.flat_room(PlanPart::SecondRank, (n, 0), north, ARENA_CLEAR);
    let east = self.bx((12, 26), (f - 9, f - 1), (-10, 10));
    self.flat_room(PlanPart::Champion, (n, 0), east, ARENA_CLEAR);
    // Corner stair rooms: front left, back left, back right.
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((-26, -12), (18, 26), f, None),
        ((-26, -12), (17, 17), f - 1, Some(Direction::North)),
        ((-26, -12), (16, 16), f - 2, Some(Direction::North)),
        ((-26, -12), (15, 15), f - 3, Some(Direction::North)),
        ((-26, -12), (12, 14), f - 3, None),
      ],
      f,
    );
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((-26, -16), (-26, -12), f - 3, None),
        ((-15, -15), (-26, -12), f - 4, Some(Direction::East)),
        ((-14, -14), (-26, -12), f - 5, Some(Direction::East)),
        ((-13, -13), (-26, -12), f - 6, Some(Direction::East)),
        ((-12, -12), (-26, -12), f - 6, None),
      ],
      f - 3,
    );
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((12, 26), (-26, -16), f - 6, None),
        ((12, 26), (-15, -15), f - 7, Some(Direction::South)),
        ((12, 26), (-14, -14), f - 8, Some(Direction::South)),
        ((12, 26), (-13, -13), f - 9, Some(Direction::South)),
        ((12, 26), (-12, -12), f - 9, None),
      ],
      f - 6,
    );
    // The reward room (front right corner), its stair of 3 steps down.
    self.stepped_room(
      PlanPart::Reward,
      n,
      &[
        ((15, 26), (12, 26), f - 9, None),
        ((14, 14), (12, 26), f - 10, Some(Direction::West)),
        ((13, 13), (12, 26), f - 11, Some(Direction::West)),
        ((12, 12), (12, 26), f - 12, Some(Direction::West)),
      ],
      f - 9,
    );
    // Doors and gates along the route.
    self.door(n, 0, ((2, 4), (10, 11)), f);
    self.door(n, 1, ((-11, -11), (22, 24)), f);
    self.gate((n, 0), ((-19, -17), (11, 11)), f - 3);
    self.gate((n, 0), ((-19, -17), (-11, -11)), f - 3);
    self.gate((n, 1), ((-11, -11), (-20, -18)), f - 6);
    self.gate((n, 1), ((11, 11), (-20, -18)), f - 6);
    self.gate((n, 2), ((18, 20), (-11, -11)), f - 9);
    self.gate((n, 2), ((18, 20), (11, 11)), f - 9);
    // The reward stair's last step is at `f - 12`; on the last level
    // the stair goes on through the door to the camp, whose step in the
    // door plane is at `deep + 13`, so the free height starts above it.
    let down = if last { self.deep + 14 } else { f - 12 };
    self.door(n, 2, ((11, 11), (18, 20)), down);
    self.windows(f, n);
    self.furniture(f, n);
  }

  /// The grated window of the staging hall and of each arena, onto the
  /// Well (design 8.3). The windows face the Well from the middle of
  /// their wall.
  fn windows(&mut self, f: i32, n: u8) {
    // The cell where a player stands before each window (R541).
    for (slot, at) in [
      (0, (0, f, 12)),
      (1, (-12, f - 3, 0)),
      (2, (0, f - 6, -12)),
      (3, (12, f - 9, 0)),
    ] {
      self.name_point(PointKind::ViewPlace, (n, slot), at);
    }
    self.window(
      (n, 0),
      ((-1, 1), (f + 1, f + 3), (10, 11)),
      (0, f + 2, 11),
    );
    self.window(
      (n, 1),
      ((-11, -10), (f - 2, f), (-1, 1)),
      (-11, f - 1, 0),
    );
    self.window(
      (n, 2),
      ((-1, 1), (f - 5, f - 3), (-11, -10)),
      (0, f - 4, -11),
    );
    self.window(
      (n, 3),
      ((10, 11), (f - 8, f - 6), (-1, 1)),
      (11, f - 7, 0),
    );
  }

  /// Beds, provision chests and braziers of the hall, the vault and the
  /// lore of the reward room (design 10.1, 8.3, 12).
  fn furniture(&mut self, f: i32, n: u8) {
    let place = n - 1;
    for (i, &u) in BED_COLUMNS.iter().enumerate() {
      let slot = u8::try_from(i).expect("a few beds fit u8");
      let facing = Direction::South;
      self.detail_cell((u, f, 26), StrongholdRole::BedHead { facing });
      self.detail_cell((u, f, 25), StrongholdRole::BedFoot { facing });
      self.name_point(PointKind::BedHead, (place, slot), (u, f, 26));
      self.name_point(PointKind::BedFoot, (place, slot), (u, f, 25));
    }
    for (i, &u) in CHEST_COLUMNS.iter().enumerate() {
      let slot = u8::try_from(i).expect("a few chests fit u8");
      self.detail_cell((u, f, 26), StrongholdRole::ProvisionChest { place });
      self.name_point(PointKind::ProvisionChest, (place, slot), (u, f, 26));
    }
    for number in 1..=BRAZIERS {
      let u = BRAZIER_FIRST + i32::from(number) - 1;
      if number <= n {
        self.detail_cell((u, f, 12), StrongholdRole::Brazier { number });
        self.name_point(PointKind::Brazier, (n, number), (u, f, 12));
      } else {
        let role = StrongholdRole::BrazierUnlit { number };
        self.detail_cell((u, f, 12), role);
        self.name_point(PointKind::BrazierUnlit, (n, number), (u, f, 12));
      }
    }
    let reward = f - 9;
    self.detail_cell((24, reward, 22), StrongholdRole::Vault { level: n });
    self.name_point(PointKind::Vault, (n, 0), (24, reward, 22));
    self.detail_cell((24, reward, 14), StrongholdRole::Lore { level: n });
    self.name_point(PointKind::Lore, (n, 0), (24, reward, 14));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
