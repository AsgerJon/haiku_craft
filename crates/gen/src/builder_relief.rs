//! The relief of the walls and the stepped ceilings (design 14.2, T10;
//! R541).
//!
//! The rule of the design is that no wall longer than 8 cells is flat
//! and that pilasters, niches or arches break it at least every 4 cells.
//! The pass here runs after the rooms are carved and the lines of sight
//! are open, and works on the finished table of roles, one wall at a
//! time:
//!
//! * A wall of a room (staging hall, arena, corner stair room, reward
//!   room, deep hall) walks along its face from one end. After three
//!   cells of plain face it puts a pilaster in the next column where one
//!   can stand, and starts to count again. A pilaster is a column of
//!   `Relief` masonry from the floor of the column to the top of the
//!   room, one cell wide and one deep, standing against the wall.
//! * A column can hold a pilaster when it is free air from the floor up
//!   (at least 5 cells), when the floor under it is a floor and no piece
//!   of furniture, and when the wall behind it, and behind the two
//!   columns on each side of it, is plain masonry from floor to head
//!   height, so that no door, gate, window or line of sight is touched.
//! * The rule between niche and pilaster: a niche is cut into a wall
//!   only where the wall is thick enough to keep a cell of unbreakable
//!   masonry behind it and nothing else lies behind that cell. In this
//!   plan only the outer wall of the Well stair is so: it is one cell of
//!   masonry with a second wall, a perimeter layer or solid fill behind.
//!   There the pass cuts grooves one cell wide and one deep, from the
//!   first stair floor up to three cells under the plaza. Every other
//!   wall of the plan is one shared cell between two rooms, or the last
//!   layer of the perimeter, and takes pilasters.
//! * The tower of the Gatehouse is a single wall of 21 by 21 on the
//!   outside (design 7.1). Its relief is a jog: at every fourth cell the
//!   wall steps one cell inward, so that the outside shows a recess and
//!   the inside a pilaster, with the wall one cell thick throughout. The
//!   crown has merlons.
//! * The ceilings of the arenas (see `builder_arena.rs`), the deep hall
//!   and the sanctuary step: the outer ring of the ceiling is lowered by
//!   two cells and the ring inside it by one.
//!
//! APPROX: the design gives the rule of 8 cells and a break every 4, and
//! no figures for pilasters, niches or the shape of the ceilings.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction};

use crate::cell_box::CellBox;
use crate::plan_box::PlanBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plain cells of a face before the next pilaster: a break every 4
/// cells (design 14.2).
const PLAIN_RUN: i32 = 3;

/// The least free height of a column that takes a pilaster.
const MIN_COLUMN: i32 = 5;

/// The height over the floor of the row where a face is looked at: over
/// the doors and the windows, under the cornice.
const PROBE: i32 = 4;

/// The columns at the far end of a wall where no pilaster stands. A
/// pilaster in the column next to a corner, on each of the two walls,
/// would wall in the corner's column as a pocket of air that no door
/// opens to (T11). The first pilaster of a wall stands at the fourth
/// column at the earliest, so the near end is free by itself.
const LAST_FREE: i32 = 2;

/// The columns on each side of a pilaster that must show plain wall.
const CLEAR_RADIUS: i32 = 2;

/// The cells beside the middle of a side of the Well's wall that carry
/// the window rims and take no groove: the window is 3 wide and its rim
/// 5 (design 14.1; R541).
const WINDOW_SPAN: i32 = 2;

/// The fewest cells of a piece of a groove.
const MIN_GROOVE: i32 = 2;

/// The cells of the Well's outer wall, from the axis, along each side
/// where a groove may be cut (the corners are left whole).
const GROOVE_SPAN: i32 = 8;

/// The tangent positions of the jogs in the tower's wall.
const JOGS: [i32; 5] = [-8, -4, 0, 4, 8];

/// The jog of the door side that lies over the first flight of the Well
/// stair (R544).
const FIRST_FLIGHT_JOG: i32 = -4;

/// The rows that the jog over the first flight starts higher: the head of
/// a body on the stair next to it reaches the first row (R544).
const JOG_LIFT: i32 = 2;

/// The rows of the tower walls above the plaza: 24 (design 7.1).
const TOWER_ROWS: i32 = 24;

/// The tone of the stepped ceiling of an arena, in every theme.
const VAULT_TONE: u8 = 2;

/// How far from the edge of a ceiling the outer step reaches, in cells.
const CORNICE_OUTER: i32 = 1;

/// How far from the edge the inner step reaches, in cells.
const CORNICE_INNER: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One wall of a room: the face along which the pass walks.
#[derive(Clone, Copy)]
struct Wall {
  /// The axis the wall is perpendicular to, 0 for x or 2 for z.
  axis: usize,
  /// The coordinate of the room's edge cells along that axis.
  edge: i32,
  /// Which way is out of the room along the axis, -1 or 1.
  out: i32,
  /// The first and last cell along the wall.
  span: (i32, i32),
  /// The lowest and highest row of the room.
  rows: (i32, i32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell on the wall's line: `n` along its axis, `t` along the wall,
/// at row `y`.
pub(crate) fn cell_at(axis: usize, n: i32, t: i32, y: i32) -> BlockPos {
  let mut c = [0; 3];
  c[axis] = n;
  c[2 - axis] = t;
  c[1] = y;
  BlockPos::new(c[0], c[1], c[2])
}

/// Whether the role is plain masonry that a pilaster may stand against.
fn plain(role: Option<StrongholdRole>) -> bool {
  matches!(
    role,
    Some(
      StrongholdRole::Warded { .. }
        | StrongholdRole::Fill
        | StrongholdRole::Bedrock
        | StrongholdRole::Brick
    )
  )
}

impl PlanBuilder {
  /// Runs the relief pass over the stronghold: the rooms, the grooves of
  /// the Well, the jogs of the tower and the ceiling of the deep hall.
  pub(crate) fn relief(&mut self) {
    for b in self.boxes.clone() {
      let room = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
          | PlanPart::DeepHall
      );
      if room {
        for (axis, out) in [(0, -1), (0, 1), (2, -1), (2, 1)] {
          self.wall_relief(&b, axis, out);
        }
      }
    }
    self.well_grooves();
    self.ring_bosses();
    self.tower_jogs();
    for b in self.boxes.clone() {
      if b.part == PlanPart::DeepHall {
        self.step_ceiling(b.area, None);
      }
    }
  }

  /// The free column against `wall` at `t`: its highest and lowest free
  /// row, or `None` when the column holds no free air.
  fn free_column(&self, wall: &Wall, t: i32) -> Option<(i32, i32)> {
    let air = |y: i32| {
      self.grid.get(cell_at(wall.axis, wall.edge, t, y))
        == Some(StrongholdRole::Air)
    };
    let mut y = wall.rows.1;
    while y >= wall.rows.0 && !air(y) {
      y -= 1;
    }
    if y < wall.rows.0 {
      return None;
    }
    let top = y;
    while y >= wall.rows.0 && air(y) {
      y -= 1;
    }
    Some((top, y + 1))
  }

  /// Whether the wall behind column `t` is plain masonry in the rows
  /// `from` to `to`.
  fn plain_behind(&self, wall: &Wall, t: i32, from: i32, to: i32) -> bool {
    (from..=to).all(|y| {
      let p = cell_at(wall.axis, wall.edge + wall.out, t, y);
      plain(self.grid.get(p))
    })
  }

  /// The row where the floor of the column `t` is, for the probe: the
  /// lowest free row, or the row of the furniture that stands on the
  /// floor (a bed, a brazier, a chest) one cell below it.
  fn base_row(&self, wall: &Wall, t: i32, low: i32) -> i32 {
    let floor = self.grid.get(cell_at(wall.axis, wall.edge, t, low - 1));
    if floor.is_some_and(|r| r.is_floor()) {
      low
    } else {
      low - 1
    }
  }

  /// Whether column `t` shows a plain face at the probe row.
  fn shows_face(&self, wall: &Wall, t: i32) -> bool {
    match self.free_column(wall, t) {
      Some((top, low)) => {
        let probe = self.base_row(wall, t, low) + PROBE;
        probe <= top && self.plain_behind(wall, t, probe, probe)
      }
      None => false,
    }
  }

  /// The rows `(from, top)` of the pilaster that column `t` can take,
  /// and whether it stands on the floor (else it is a corbel), or
  /// `None`, see the module's rule. A column with a plain wall behind
  /// it from the floor up takes a pilaster from the floor; a column with
  /// a door, a gate or a window behind it, or a piece of furniture
  /// before it, takes a corbel, an arch over the opening, from the probe
  /// row up (design 14.2: "pilasters, niches or arches").
  fn pilaster_rows(
    &self,
    wall: &Wall,
    t: i32,
  ) -> Option<(i32, i32, bool)> {
    let (top, low) = self.free_column(wall, t)?;
    let floor = self.grid.get(cell_at(wall.axis, wall.edge, t, low - 1));
    let probe = self.base_row(wall, t, low) + PROBE;
    if probe + 1 > top {
      return None;
    }
    let standing = floor.is_some_and(|r| r.is_floor())
      && top - low + 1 >= MIN_COLUMN
      && self.plain_behind(wall, t, low, top);
    let from = if standing {
      low
    } else if self.plain_behind(wall, t, probe, top) {
      probe
    } else {
      return None;
    };
    for sign in [-1, 1] {
      for d in 1..=CLEAR_RADIUS {
        let at = t + sign * d;
        if at < wall.span.0 || at > wall.span.1 {
          continue;
        }
        let Some((t2, _)) = self.free_column(wall, at) else {
          continue;
        };
        let rows = (from, t2.min(from + PROBE));
        let next_to = d == 1;
        let ok = if next_to {
          self.plain_behind(wall, at, rows.0, rows.1)
        } else {
          (rows.0..=rows.1).all(|y| {
            let p = cell_at(wall.axis, wall.edge + wall.out, at, y);
            !matches!(self.grid.get(p), Some(StrongholdRole::Gate { .. }))
          })
        };
        if !ok {
          return None;
        }
      }
    }
    Some((from, top, standing))
  }

  /// Walks along one wall of the room `b` and puts the pilasters in.
  fn wall_relief(&mut self, b: &PlanBox, axis: usize, out: i32) {
    let edge = if out < 0 { b.area.lo[axis] } else { b.area.hi[axis] };
    let wall = Wall {
      axis,
      edge,
      out,
      span: (b.area.lo[2 - axis], b.area.hi[2 - axis]),
      rows: (b.area.lo[1], b.area.hi[1]),
    };
    // Two counts of plain face: below the probe row, where a corbel does
    // not break the wall, and from it up.
    let (mut low_run, mut high_run) = (0, 0);
    for t in wall.span.0..=wall.span.1 {
      if !self.shows_face(&wall, t) {
        (low_run, high_run) = (0, 0);
        continue;
      }
      let wants = low_run >= PLAIN_RUN || high_run >= PLAIN_RUN;
      let rows = if wants && t <= wall.span.1 - LAST_FREE {
        self.pilaster_rows(&wall, t)
      } else {
        None
      };
      let put = |ctx: &mut PlanBuilder, from: i32, top: i32| {
        let a = cell_at(axis, edge, t, from);
        let z = cell_at(axis, edge, t, top);
        ctx.relief_cells(CellBox::new([a.x, a.y, a.z], [z.x, z.y, z.z]));
      };
      match rows {
        Some((from, top, true)) => {
          put(self, from, top);
          (low_run, high_run) = (0, 0);
        }
        Some((from, top, false)) if high_run >= PLAIN_RUN => {
          put(self, from, top);
          high_run = 0;
          low_run += 1;
        }
        _ => {
          low_run += 1;
          high_run += 1;
        }
      }
    }
  }

  /// Paints `area` with relief masonry of the share of its height.
  ///
  /// # Panics
  ///
  /// When a cell lies on a line of sight to the fire (T5).
  pub(crate) fn relief_cells(&mut self, area: CellBox) {
    assert!(
      !area.cells().any(|p| self.lines.contains(&p)),
      "relief on a line of sight in {area:?}"
    );
    for (band, dark) in self.banded(area) {
      self.fill(band, StrongholdRole::Relief { dark });
    }
  }

  /// Cuts the grooves in the outer wall of the Well stair, on each side,
  /// in the first columns of the walk that can hold one.
  ///
  /// A groove must not join what the stair keeps apart: the floors of
  /// the turns and the wards cut the channel into one part for every
  /// level, and a groove that ran past a floor would be a way round it
  /// (T11, T12). So a groove is cut in pieces: one piece for each run of
  /// cells whose neighbour in the channel is free air, which is the
  /// stretch of one level of that column, and no piece reaches a floor.
  /// The cells at the floors stay masonry. A piece is at least
  /// `MIN_GROOVE` cells high, and ends three cells under the plaza.
  fn well_grooves(&mut self) {
    let (g, d) = (self.g, self.deep);
    let rows = (d + 14, g - 3);
    let mut slot = 0_u8;
    for (axis, out) in [(2, 1), (2, -1), (0, 1), (0, -1)] {
      let (ca, ct) = (self.axis_of(axis), self.axis_of(2 - axis));
      let at = |ctx: &PlanBuilder, n: i32, t: i32, y: i32| {
        ctx.grid.get(cell_at(axis, ca + n, ct + t, y))
      };
      let mut run = 0;
      for t in -(GROOVE_SPAN + 1)..=(GROOVE_SPAN + 1) {
        let pieces = if t.abs() > GROOVE_SPAN || t.abs() <= WINDOW_SPAN {
          Vec::new()
        } else {
          let cut = |y: i32| {
            matches!(
              at(self, 10 * out, t, y),
              Some(StrongholdRole::Warded { .. })
            ) && plain(at(self, 11 * out, t, y))
              && at(self, 9 * out, t, y) == Some(StrongholdRole::Air)
          };
          let mut pieces: Vec<(i32, i32)> = Vec::new();
          let mut y = rows.0;
          while y <= rows.1 {
            if !cut(y) {
              y += 1;
              continue;
            }
            let from = y;
            while y <= rows.1 && cut(y) {
              y += 1;
            }
            // A piece keeps a cell of masonry beside a door or a gate.
            let solid = |ctx: &PlanBuilder, yy: i32| {
              at(ctx, 10 * out, t, yy).is_some_and(|r| r.is_solid())
            };
            let lo = if solid(self, from - 1) { from } else { from + 1 };
            let hi = if solid(self, y) { y - 1 } else { y - 2 };
            if hi - lo + 1 >= MIN_GROOVE {
              pieces.push((lo, hi));
            }
          }
          pieces
        };
        if run >= PLAIN_RUN && !pieces.is_empty() {
          self.ring_corbel(axis, out, t);
          for (from, to) in pieces {
            let a = cell_at(axis, ca + 10 * out, ct + t, from);
            let b = cell_at(axis, ca + 10 * out, ct + t, to);
            let column = CellBox::new([a.x, a.y, a.z], [b.x, b.y, b.z]);
            self.fill(column, StrongholdRole::Air);
            self.name_box(PlanPart::Niche, 0, slot, column, (0, 0));
            slot = slot.checked_add(1).expect("a few hundred grooves");
          }
          run = 0;
        } else {
          run += 1;
        }
      }
    }
  }

  /// Whether a stair lies beside the cell `p`, one or two cells under
  /// it: a body that steps off that stair into the cell has its head in
  /// `p`, so no relief may stand there (R544: the stairs lie one block
  /// higher than before, and a boss or a corbel that had no walker under
  /// it now has one beside it).
  fn stair_beside(&self, p: BlockPos) -> bool {
    Direction::HORIZONTAL.iter().any(|&d| {
      let q = p.offset(d);
      [1, 2].iter().any(|&under| {
        matches!(
          self.grid.get(q.add(0, -under, 0)),
          Some(StrongholdRole::Stair { .. })
        )
      })
    })
  }

  /// Breaks the rows of the Well's outer wall that the grooves leave
  /// flat, with single cells of relief in the stair's channel: a boss
  /// stands where five cells of face have gone by in a row, in a cell
  /// that is no floor, no foot cell and no head cell of a walker (the two
  /// cells under it are not a floor), and on no line of sight. A ward is
  /// a gate across the channel and breaks the face as a doorway does.
  fn ring_bosses(&mut self) {
    let (g, d) = (self.g, self.deep);
    for (axis, out) in [(2, 1), (2, -1), (0, 1), (0, -1)] {
      let (ca, ct) = (self.axis_of(axis), self.axis_of(2 - axis));
      for y in d + 14..g {
        let mut run = 0;
        for t in -9..=9 {
          let p = cell_at(axis, ca + 9 * out, ct + t, y);
          let behind = cell_at(axis, ca + 10 * out, ct + t, y);
          let open = self
            .grid
            .get(p)
            .is_some_and(|r| !r.is_solid() && !r.is_closeable());
          if !open || !plain(self.grid.get(behind)) {
            run = 0;
            continue;
          }
          run += 1;
          let floor = |ctx: &PlanBuilder, dy: i32| {
            ctx.grid.get(p.add(0, dy, 0)).is_some_and(|r| r.is_floor())
          };
          let safe = self.grid.get(p) == Some(StrongholdRole::Air)
            && !floor(self, -1)
            && !floor(self, -2)
            && !self.stair_beside(p)
            && !self.lines.contains(&p);
          if run > PLAIN_RUN + 1 && safe {
            let one = CellBox::new([p.x, p.y, p.z], [p.x, p.y, p.z]);
            self.relief_cells(one);
            run = 0;
          }
        }
      }
    }
  }

  /// Puts a corbel of relief in the top rows of the Well's outer wall at
  /// `t`, where a groove cannot reach: the two cells under the plaza,
  /// inside the stair's channel, where nobody stands or passes (the
  /// cells under them are no floor, so no walker's feet or head is
  /// there). Where a walker could be, nothing is put.
  fn ring_corbel(&mut self, axis: usize, out: i32, t: i32) {
    let g = self.g;
    let (ca, ct) = (self.axis_of(axis), self.axis_of(2 - axis));
    let cell = |y: i32| cell_at(axis, ca + 9 * out, ct + t, y);
    let floor = |ctx: &PlanBuilder, y: i32| {
      ctx.grid.get(cell(y)).is_some_and(|r| r.is_floor())
    };
    let rows = [g - 2, g - 1];
    let free = rows.iter().all(|&y| {
      self.grid.get(cell(y)) == Some(StrongholdRole::Air)
        && !floor(self, y - 1)
        && !floor(self, y - 2)
        && !self.stair_beside(cell(y))
    });
    if free {
      let (a, b) = (cell(rows[0]), cell(rows[1]));
      self.relief_cells(CellBox::new([a.x, a.y, a.z], [b.x, b.y, b.z]));
    }
  }

  /// The world coordinate of the axis of the plan along `axis` (0 for
  /// x, 2 for z).
  pub(crate) fn axis_of(&self, axis: usize) -> i32 {
    if axis == 0 {
      self.ax
    } else {
      self.az
    }
  }

  /// Steps the wall of the tower at the jogs, and crowns it with
  /// merlons (design 7.1, 14.2).
  fn tower_jogs(&mut self) {
    let g = self.g;
    for (axis, out) in [(2, 1), (2, -1), (0, 1), (0, -1)] {
      let (ca, ct) = (self.axis_of(axis), self.axis_of(2 - axis));
      let door_side = axis == 2 && out == 1;
      for t in JOGS {
        if door_side && t.abs() <= 2 {
          continue;
        }
        let wall = |n: i32, y: i32| cell_at(axis, ca + n, ct + t, y);
        // R544: the stairs of the Well's first flight lie one block
        // higher, and a body on the stair before the jog at `u` -4 of the
        // door side has its head in the first row of the tower; the jog
        // there starts two rows higher.
        let low = if door_side && t == FIRST_FLIGHT_JOG {
          g + JOG_LIFT
        } else {
          g
        };
        let rows = (low, g + TOWER_ROWS - 1);
        let whole = (rows.0..=rows.1).all(|y| {
          self.grid.get(wall(10 * out, y)) == Some(StrongholdRole::Brick)
            && self.grid.get(wall(9 * out, y)) == Some(StrongholdRole::Air)
        });
        assert!(whole, "the tower wall is not whole at jog {t}");
        let (a, b) = (wall(10 * out, rows.0), wall(10 * out, rows.1));
        self.fill(
          CellBox::new([a.x, a.y, a.z], [b.x, b.y, b.z]),
          StrongholdRole::Air,
        );
        let (a, b) = (wall(9 * out, rows.0), wall(9 * out, rows.1));
        self.fill(
          CellBox::new([a.x, a.y, a.z], [b.x, b.y, b.z]),
          StrongholdRole::Brick,
        );
      }
      // Merlons on every other cell of the crown, where no fire burns.
      for t in (-9..=9).step_by(2) {
        let p = cell_at(axis, ca + 10 * out, ct + t, g + TOWER_ROWS);
        if self.grid.get(p) == Some(StrongholdRole::Air) {
          let one = CellBox::new([p.x, p.y, p.z], [p.x, p.y, p.z]);
          self.fill(one, StrongholdRole::Brick);
        }
      }
    }
  }

  /// Steps the ceiling of the room `room`: the outer ring of free cells
  /// under it is lowered by two cells, and the ring inside it by one.
  /// Only free air takes the step, so a pilaster or a pillar stays. The
  /// steps are relief masonry, or, when `theme` is given, the vault tone
  /// of that theme.
  pub(crate) fn step_ceiling(&mut self, room: CellBox, theme: Option<u8>) {
    let top = room.hi[1];
    for x in room.lo[0]..=room.hi[0] {
      for z in room.lo[2]..=room.hi[2] {
        let edge = (x - room.lo[0])
          .min(room.hi[0] - x)
          .min(z - room.lo[2])
          .min(room.hi[2] - z);
        if edge > CORNICE_INNER {
          continue;
        }
        let rows = if edge <= CORNICE_OUTER { top - 1 } else { top };
        for y in rows..=top {
          let p = BlockPos::new(x, y, z);
          if self.grid.get(p) != Some(StrongholdRole::Air) {
            continue;
          }
          let one = CellBox::new([x, y, z], [x, y, z]);
          match theme {
            Some(theme) => {
              let tone = VAULT_TONE;
              self.fill(one, StrongholdRole::Dress { theme, tone });
            }
            None => self.relief_cells(one),
          }
        }
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cell_at, plain};
  use crate::stronghold_role::StrongholdRole;
  use haiku_core::BlockPos;

  #[test]
  fn r541_a_cell_on_a_wall_line_follows_the_axis() {
    assert_eq!(cell_at(0, 5, 7, 3), BlockPos::new(5, 3, 7));
    assert_eq!(cell_at(2, 5, 7, 3), BlockPos::new(7, 3, 5));
  }

  #[test]
  fn r541_only_masonry_is_plain_wall() {
    assert!(plain(Some(StrongholdRole::Warded { dark: 0 })));
    assert!(plain(Some(StrongholdRole::Fill)));
    assert!(!plain(Some(StrongholdRole::Grate)));
    assert!(!plain(Some(StrongholdRole::Air)));
    assert!(!plain(None));
  }
}
