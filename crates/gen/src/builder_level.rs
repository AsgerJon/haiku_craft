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
//! reward room steps down in rows from wall to wall (one cell of fall a
//! cell, each flight by the rule of `builder_shaft.rs`: its top stair in
//! the layer of the floor above and its bottom stair on the floor
//! below), a staging hall has 4 beds and 2 chests along its south wall
//! and 5 braziers beside its Well door, as many lit as its level number
//! (R541: the others stand there unlit).
//!
//! THE REWARD ROOM. He who has beaten the last wave comes in by the gate in
//! the north wall and looks south. On the wall before him, in the middle of
//! the bay between the pier of the steps and the next pilaster, hang the two
//! signs with the lore of the level, one over the other, the lower one at
//! the height of his eyes (the owner; R668: before, one sign stood free at
//! the side of his way and showed him its edge). The room of the last level
//! has the vault on the east side; those above it are empty, since the owner
//! wants one reward, at the very end (R669).
//!
//! THE ENDS OF A FLIGHT (R629, the owner's words: "you gotta have space
//! at the end of the stairs. Not just have the last stair and then a
//! wall"). Before the first and behind the last step of a flight at least
//! 5 cells are free in every lane, and nothing stands in them. So the four
//! corners are laid out alike: a wide floor with a door or a gate in its
//! side, then the steps from wall to wall, then a landing before the wall
//! with the other door or gate, which leads straight on. The steps take 3
//! of the 15 cells of a room and leave 12 for the two floors. The room
//! front left has a floor of 7 and a landing of 5. In the other three the
//! gate in the side of the wide floor stands so near the landing that only
//! 3 cells are left for that, and the floor has 9. A pier stands against
//! the wall at each end of the steps and breaks its face there, so that no
//! pilaster has to stand on them (`builder_relief.rs`). Of three of these
//! piers one column hid the marks of a gate from him who comes down the
//! steps, and is cut down to its foot at the end (R698, `builder_gate.rs`).
//! Before R629 the steps back left and back right ended one cell before a
//! wall and those of the reward room at the wall itself.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::cell_box::CellBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::point_kind::{PointKind, FORMER_SIGN, FORMER_VAULT};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The free height of a staging hall, a corner room or a reward room.
pub(crate) const LOW_CLEAR: i32 = 7;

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

/// The level whose reward room has the vault: the last, which every
/// stronghold has (design 8.5; R669).
const VAULT_LEVEL: u8 = 5;

/// The cell of the vault in a reward room, as its `u` and `v`.
const VAULT_AT: (i32, i32) = (24, 22);

/// The cells of the two lore signs of a reward room, as their `u`, their
/// height over the floor and their `v`, in the order of the text (R668). The
/// gate is 3 wide with its middle at `u` 19, and the wall is behind `v` 26.
const LORE_AT: [(i32, i32, i32); 2] = [(19, 2, 26), (19, 1, 26)];

/// The cell in which the sign of a reward room stood before R668, as its `u`
/// and `v`.
const OLD_SIGN_AT: (i32, i32) = (24, 14);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One strip of a stepped room: its `u` range, its `v` range, the feet
/// level on it and, for a row of steps, the direction of going down.
type Strip = ((i32, i32), (i32, i32), i32, Option<Direction>);

/// A `u` and a `v` range of cells.
type Span = ((i32, i32), (i32, i32));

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
  /// a facing is a row of stair steps between two piers. The box is the
  /// bounding box of the strips and `feet` the figure of table 8.2.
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
        self.stepped_row((u, v), f, facing);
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

  /// One row of the steps of a room: stairs at `y` in the lanes of `row`,
  /// and at its two ends, against the walls, a pier from the layer of the
  /// stairs up to the ceiling (R629). `clear_gates` cuts three of these
  /// columns down to the foot again (R698).
  ///
  /// # Panics
  ///
  /// When `facing` is up or down.
  fn stepped_row(&mut self, row: Span, y: i32, facing: Direction) {
    let ((u0, u1), (v0, v1)) = row;
    let (lanes, ends): (Span, [Span; 2]) = match facing {
      Direction::East | Direction::West => (
        ((u0, u1), (v0 + 1, v1 - 1)),
        [((u0, u1), (v0, v0)), ((u0, u1), (v1, v1))],
      ),
      Direction::North | Direction::South => (
        ((u0 + 1, u1 - 1), (v0, v1)),
        [((u0, u0), (v0, v1)), ((u1, u1), (v0, v1))],
      ),
      other => panic!("no steps lead {other:?}"),
    };
    let steps = self.bx(lanes.0, (y, y), lanes.1);
    self.detail(steps, StrongholdRole::Stair { facing });
    for (u, v) in ends {
      let foot = self.bx(u, (y, y), v);
      self.detail_warded(foot);
      let pier = self.bx(u, (y + 1, y + LOW_CLEAR), v);
      for (band, dark) in self.banded(pier) {
        self.detail(band, StrongholdRole::Relief { dark });
      }
    }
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
    // Corner stair rooms: front left, back left, back right. In each the
    // steps lead away from the gate of the short landing, and the other
    // door or gate stands beside the wide floor (R629).
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((-26, -12), (20, 26), f, None),
        ((-26, -12), (19, 19), f - 1, Some(Direction::North)),
        ((-26, -12), (18, 18), f - 2, Some(Direction::North)),
        ((-26, -12), (17, 17), f - 3, Some(Direction::North)),
        ((-26, -12), (12, 16), f - 3, None),
      ],
      f,
    );
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((-26, -12), (-14, -12), f - 3, None),
        ((-26, -12), (-15, -15), f - 4, Some(Direction::North)),
        ((-26, -12), (-16, -16), f - 5, Some(Direction::North)),
        ((-26, -12), (-17, -17), f - 6, Some(Direction::North)),
        ((-26, -12), (-26, -18), f - 6, None),
      ],
      f - 3,
    );
    self.stepped_room(
      PlanPart::CornerStair,
      n,
      &[
        ((12, 14), (-26, -12), f - 6, None),
        ((15, 15), (-26, -12), f - 7, Some(Direction::East)),
        ((16, 16), (-26, -12), f - 8, Some(Direction::East)),
        ((17, 17), (-26, -12), f - 9, Some(Direction::East)),
        ((18, 26), (-26, -12), f - 9, None),
      ],
      f - 6,
    );
    // The reward room (front right corner), its stair of 3 steps down to
    // the landing at the door of the next staging hall.
    self.stepped_room(
      PlanPart::Reward,
      n,
      &[
        ((18, 26), (12, 26), f - 9, None),
        ((17, 17), (12, 26), f - 10, Some(Direction::West)),
        ((16, 16), (12, 26), f - 11, Some(Direction::West)),
        ((15, 15), (12, 26), f - 12, Some(Direction::West)),
        ((12, 14), (12, 26), f - 12, None),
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
    // The reward room's landing is at `f - 12`; on the last level a
    // second flight begins behind it, down to the camp, whose top step
    // lies in the door plane at `deep + 13`, in the layer of the
    // landing's floor blocks, so the free height starts above it.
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

  /// Beds, provision chests and braziers of the hall, the lore of the
  /// reward room and the vault of the last one (design 10.1, 8.3, 12).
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
    let vault = (VAULT_AT.0, reward, VAULT_AT.1);
    if n == VAULT_LEVEL {
      self.detail_cell(vault, StrongholdRole::Vault { level: n });
      self.name_point(PointKind::Vault, (n, 0), vault);
    } else {
      self.name_point(PointKind::Former, (n, FORMER_VAULT), vault);
    }
    for (slot, (u, up, v)) in (0..).zip(LORE_AT) {
      let at = (u, reward + up, v);
      self.detail_cell(at, StrongholdRole::Lore { level: n });
      self.name_point(PointKind::Lore, (n, slot), at);
    }
    let old_sign = (OLD_SIGN_AT.0, reward, OLD_SIGN_AT.1);
    self.name_point(PointKind::Former, (n, FORMER_SIGN), old_sign);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
