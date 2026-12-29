//! The lamps of a plan: light for every walkable cell of the safe parts,
//! and the same pattern, unlit, in the arenas (design 8.3, 10.1, 14.1;
//! R531).
//!
//! The design calls staging halls "fully lit" and says that when an arena
//! is won "the lights come on". Block light falls by one for each cell
//! it enters, so a cell is lit to 8 or more when a lamp lies within 7
//! steps of it through open cells. A lamp is a cell of the floor (a full
//! cube a walker stands on), and the cell above it has light 14. The pass
//! walks the standable cells of the safe parts in a fixed order, and
//! where a cell is still dark it puts a lamp in the floor of the cell, or
//! of a neighbour that lights more dark cells; it then spreads the light
//! of that lamp and goes on. The arenas get the same pass with their own
//! light, and their lamps are `ArenaLamp`, unlit at generation.
//!
//! APPROX: the design asks for lit halls and for lights that come on, and
//! names no level. A level of 8 is the one the brief of this unit fixes
//! (a hostile creature appears at light 0 only in this game, R362, so 8
//! is a safe margin), and the rule that a lamp is a floor cell is ours: a
//! lamp in the free height would break the measured sizes of the rooms.
//! Where no floor cell near a dark cell can hold a lamp (a stair step has
//! no masonry under it), the lamp goes in the wall beside the cell.
//!
//! R544, the central zone. Each arena also has a central fighting zone,
//! the arena's inside less a margin of `CENTRAL_MARGIN` cells on every
//! side, that is very well lit from the moment the world is made, in a
//! fight too: every standing cell of the zone has block light
//! `CENTRAL_MIN_LIGHT` or more from lit lamps (`Lamp`, named by the
//! point `CentralLamp`), so that a player needs no night vision to
//! fight in it. The margin stays as dark as the pass above leaves it
//! until the arena is won, when its unlit `ArenaLamp`s come on. The
//! central pass runs after the pass of the arena lamps, which it leaves
//! as they were (a stronghold generated before R544 keeps its arena
//! lamps where they are), and its lamps may stand in the floor of the
//! zone or in the top block of a piece of cover (a ledge top has no
//! other floor to hold one).
//!
//! R698. When the lamps stand, `clear_gates` takes three columns of piers
//! away. One can stand in their places then, and to light them it adds two
//! lamps a level by itself, so that none of those put here moves
//! (`builder_gate.rs`).
//!
//! APPROX: the brief asks for "a very well illuminated" arena and names
//! no level, so 12 (a lamp at most two cells away along the floor) and a
//! margin of 4 cells (the clear ground of a gate is 4 cells deep, so the
//! zone starts where it ends) are ours.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, VecDeque};

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::plan_box::PlanBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::plan_point::PlanPoint;
use crate::point_kind::{PointKind, ARENA_LAMP_SLOTS, CENTRAL_LAMP_SLOTS};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The least block light on a walkable cell of the safe parts (R531).
pub(crate) const LAMP_MIN_LIGHT: u8 = 8;

/// The least block light on a standing cell of an arena's central zone
/// (R544, APPROX, see the module doc).
pub(crate) const CENTRAL_MIN_LIGHT: u8 = 12;

/// The cells of an arena's inside, on every side, that the central zone
/// leaves out (R544, APPROX, see the module doc).
pub(crate) const CENTRAL_MARGIN: i32 = 4;

/// The light a lamp gives, and the light of the cell it stands next to
/// minus one (R531).
const LAMP_LIGHT: u8 = 15;

/// How far from a dark cell, along each axis, a lamp may be put to
/// serve it, in cells (R531).
const REACH: i32 = 3;

/// How far, in steps, a masonry cell may lie from a dark cell and still
/// be tried as a lamp when no floor cell near it serves: the light falls
/// from 15 to 8 in 7 steps (R531: 6; R544: 7, the last flight, whose
/// stairs have no masonry near them, needs the whole reach).
const FAR: i32 = 7;

/// The reach, in steps along x plus z, within which `dark_around` counts
/// the dark cells that a lamp's floor would serve (R531). It scores the
/// candidates of the stages that look for a floor, and is not `FAR`.
const AROUND: i32 = 6;

/// The six steps to a neighbouring cell.
const DIRS: [(i32, i32, i32); 6] = [
  (1, 0, 0),
  (-1, 0, 0),
  (0, 1, 0),
  (0, -1, 0),
  (0, 0, 1),
  (0, 0, -1),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of the plan's box in a dense table, for the pass.
struct Lattice {
  /// The box of the plan.
  area: CellBox,
  /// The cells along x, y and z.
  size: [i32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lattice {
  /// The table index of `p`, or `None` outside the box.
  fn index(&self, p: BlockPos) -> Option<usize> {
    let rel = |c: i32, a: usize| {
      let r = c - self.area.lo[a];
      (0..self.size[a]).contains(&r).then_some(r)
    };
    let (x, y, z) = (rel(p.x, 0)?, rel(p.y, 1)?, rel(p.z, 2)?);
    let i = (y * self.size[2] + z) * self.size[0] + x;
    Some(usize::try_from(i).expect("a table index is not negative"))
  }

  /// The cell of table index `i`.
  fn pos(&self, i: usize) -> BlockPos {
    let i = i32::try_from(i).expect("a table fits i32");
    let x = i % self.size[0];
    let z = (i / self.size[0]) % self.size[2];
    let y = i / (self.size[0] * self.size[2]);
    BlockPos::new(
      self.area.lo[0] + x,
      self.area.lo[1] + y,
      self.area.lo[2] + z,
    )
  }

  /// The number of cells.
  fn len(&self) -> usize {
    self.area.volume() as usize
  }
}

/// Which pass is running: the safe parts with lit lamps, the arenas with
/// unlit ones, or the central zones of the arenas with lit ones.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
  /// The safe parts: `Lamp`.
  Safe,
  /// The three arenas of every level: `ArenaLamp`.
  Arena,
  /// The central zone of the three arenas of every level: `Lamp`, named
  /// by the point `CentralLamp` (R544).
  Central,
}

impl Pass {
  /// The least light the pass gives every cell it serves.
  fn min_light(self) -> u8 {
    match self {
      Pass::Central => CENTRAL_MIN_LIGHT,
      Pass::Safe | Pass::Arena => LAMP_MIN_LIGHT,
    }
  }
}

impl PlanBuilder {
  /// Puts the lamps of the plan (R531): the lit lamps of the safe parts,
  /// then the unlit lamps of the arenas, with their points, then the lit
  /// lamps of the arenas' central zones, with theirs (R544).
  ///
  /// # Panics
  ///
  /// When a walkable cell cannot be lit, which no plan of this crate
  /// causes.
  pub(crate) fn lamps(&mut self) {
    let area = self.grid.area();
    let lat = Lattice {
      area,
      size: area.size(),
    };
    let owner = self.owners(&lat);
    let role_of = |i: usize| {
      self.grid.get(lat.pos(i)).expect("inside the table")
    };
    // The light passes the open cells and the grates. The stairs of the
    // warded masonry are no cubes (opacity 0, R528), so the light passes
    // them too (R544); the pass of the arena lamps keeps its older
    // reading, which counts a stair as closed, so that the unlit lamps of
    // a stronghold generated before R544 stand where the plan says.
    let open: Vec<bool> = (0..lat.len())
      .map(|i| {
        let role = role_of(i);
        !role.is_solid() || role.is_see_through()
      })
      .collect();
    let lit_open: Vec<bool> = (0..lat.len())
      .map(|i| {
        open[i] || matches!(role_of(i), StrongholdRole::Stair { .. })
      })
      .collect();
    for pass in [Pass::Safe, Pass::Arena, Pass::Central] {
      let through = if pass == Pass::Arena { &open } else { &lit_open };
      self.lamp_pass(&lat, &owner, through, pass);
    }
  }

  /// For every cell of the plan, the index plus one of the named box
  /// that owns it for lighting, or 0 for none.
  ///
  /// The owners are the walkable parts: the rooms, the doors, the wards,
  /// the Well stair, the deep hall with its camp, the tunnel and the last
  /// flight, and the sanctuary. The inside of the Well and of the closed
  /// shrine are no walkable cells, so they own nothing.
  fn owners(&self, lat: &Lattice) -> Vec<u16> {
    let mut owner = vec![0_u16; lat.len()];
    let walkable = |p: PlanPart| {
      matches!(
        p,
        PlanPart::WellStair
          | PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
          | PlanPart::DeepHall
          | PlanPart::Camp
          | PlanPart::Dais
          | PlanPart::Tunnel
          | PlanPart::FinalFlight
          | PlanPart::Door
          | PlanPart::Ward
          | PlanPart::Sanctuary
          | PlanPart::SanctuaryStaging
      )
    };
    for (n, b) in self.boxes.iter().enumerate() {
      // The doorway of the Gatehouse (level 0, slot 0) is on the surface,
      // under the sky, and is no part of the underground.
      let gatehouse =
        b.part == PlanPart::Door && b.level == 0 && b.slot == 0;
      if walkable(b.part) && !gatehouse {
        let tag = u16::try_from(n + 1).expect("few boxes");
        for p in b.area.cells() {
          if let Some(i) = lat.index(p) {
            owner[i] = tag;
          }
        }
      }
    }
    for b in &self.boxes {
      if matches!(b.part, PlanPart::Well | PlanPart::Shrine) {
        for p in b.area.cells() {
          if let Some(i) = lat.index(p) {
            owner[i] = 0;
          }
        }
      }
    }
    owner
  }

  /// The arena, 0 to 2, that a box of `part` is, if it is an arena room.
  fn arena_index(part: PlanPart) -> Option<u8> {
    match part {
      PlanPart::FirstRank => Some(0),
      PlanPart::SecondRank => Some(1),
      PlanPart::Champion => Some(2),
      _ => None,
    }
  }

  /// Whether a walker may stand with feet at `p`: an open cell with room
  /// above it and a floor under it. With `wading` a cell of still water
  /// holds the feet too, with air over it (R544: the central zone of a
  /// flooded arena is waded). A sign on a wall leaves the room free (R668).
  fn standable(&self, p: BlockPos, wading: bool) -> bool {
    let free = |q: BlockPos| {
      matches!(
        self.grid.get(q),
        Some(
          StrongholdRole::Air
            | StrongholdRole::Ward { .. }
            | StrongholdRole::Gate { .. }
            | StrongholdRole::Lore { .. }
        )
      )
    };
    let feet = free(p)
      || (wading && self.grid.get(p) == Some(StrongholdRole::Water));
    // The roof of the closed shrine is no floor that anyone walks: it
    // stands four cells above the dais, out of reach of a jump.
    feet
      && free(p.add(0, 1, 0))
      && self.grid.get(p.add(0, -1, 0)).is_some_and(|r| {
        r.is_floor() && r != StrongholdRole::ShrineWall
      })
  }

  /// The central zone of the arena box `b`: its inside less
  /// `CENTRAL_MARGIN` cells on every side (R544).
  pub(crate) fn central_zone(b: &PlanBox) -> CellBox {
    CellBox::new(
      [
        b.area.lo[0] + CENTRAL_MARGIN,
        b.area.lo[1],
        b.area.lo[2] + CENTRAL_MARGIN,
      ],
      [
        b.area.hi[0] - CENTRAL_MARGIN,
        b.area.hi[1],
        b.area.hi[2] - CENTRAL_MARGIN,
      ],
    )
  }

  /// One pass over the cells of `pass` in their fixed order.
  fn lamp_pass(
    &mut self,
    lat: &Lattice,
    owner: &[u16],
    open: &[bool],
    pass: Pass,
  ) {
    let central = pass == Pass::Central;
    let mut serves = vec![false; lat.len()];
    let mut targets: Vec<usize> = Vec::new();
    for i in 0..lat.len() {
      let Some(b) = owner[i].checked_sub(1) else {
        continue;
      };
      let part = self.boxes[usize::from(b)].part;
      let arena = PlanBuilder::arena_index(part).is_some();
      if arena != (pass != Pass::Safe) {
        continue;
      }
      let at = lat.pos(i);
      if central {
        let zone = PlanBuilder::central_zone(&self.boxes[usize::from(b)]);
        if !zone.contains(at) {
          continue;
        }
      }
      if self.standable(at, central) {
        serves[i] = true;
        targets.push(i);
      }
    }
    let mut state = Passage {
      lat,
      open,
      serves,
      light: vec![0_u8; lat.len()],
      probe: Probe::new(lat.len()),
      min: pass.min_light(),
    };
    let mut counts: HashMap<(u8, u8), u8> = HashMap::new();
    for &t in &targets {
      if state.light[t] >= state.min {
        continue;
      }
      let lamp = self.lamp_cell(&mut state, lat.pos(t), central);
      let lamp_at = lat.index(lamp).expect("a lamp lies in the plan");
      let role = match pass {
        Pass::Safe | Pass::Central => StrongholdRole::Lamp,
        Pass::Arena => StrongholdRole::ArenaLamp,
      };
      let cell = [lamp.x, lamp.y, lamp.z];
      self.fill(CellBox::new(cell, cell), role);
      spread(lat, open, &mut state.light, lamp_at, state.min);
      assert!(
        state.light[t] >= state.min,
        "the lamp at {lamp:?} left {:?} dark",
        lat.pos(t)
      );
      if pass != Pass::Safe {
        let b = &self.boxes[usize::from(owner[t] - 1)];
        let arena = PlanBuilder::arena_index(b.part).expect("an arena");
        let n = counts.entry((b.level, arena)).or_insert(0);
        let slots = if central {
          CENTRAL_LAMP_SLOTS
        } else {
          ARENA_LAMP_SLOTS
        };
        assert!(*n < slots, "an arena holds too many lamps");
        let slot = arena * slots + *n;
        *n += 1;
        let level = b.level;
        let kind = if central {
          PointKind::CentralLamp
        } else {
          PointKind::ArenaLamp
        };
        self.points.push(PlanPoint {
          kind,
          level,
          slot,
          pos: lamp,
        });
      }
    }
  }

  /// The cell for a lamp that lights the dark cell `at` and the most
  /// other dark cells: the floor under a standable cell of the same
  /// floor within `REACH`, else the floor under one within `REACH` up or
  /// down, else any masonry cell beside open space within `FAR` steps.
  /// With `central` a lamp may also stand in a block of arena cover
  /// (`Dress`) that no line of sight crosses (R544).
  ///
  /// # Panics
  ///
  /// When no cell near `at` is masonry that can light it.
  fn lamp_cell(
    &self,
    pass: &mut Passage<'_>,
    at: BlockPos,
    central: bool,
  ) -> BlockPos {
    let lat = pass.lat;
    let holds = |p: BlockPos| match self.grid.get(p) {
      Some(StrongholdRole::Warded { .. }) => true,
      Some(StrongholdRole::Dress { .. }) => {
        central && !self.lines.contains(&p)
      }
      _ => false,
    };
    let target = lat.index(at).expect("the cell lies in the plan");
    for stage in 0..3 {
      // Each candidate with a cheap score: the dark cells around its
      // floor (stages 0 and 1), or its nearness to `at` (stage 2).
      let mut found: Vec<(i32, usize, BlockPos)> = Vec::new();
      if stage < 2 {
        for dy in -REACH..=REACH {
          for dz in -REACH..=REACH {
            for dx in -REACH..=REACH {
              if stage == 0 && dy != 0 {
                continue;
              }
              let c = at.add(dx, dy, dz);
              let floor = c.add(0, -1, 0);
              let serves = lat.index(c).is_some_and(|i| pass.serves[i]);
              if serves && holds(floor) {
                let i = lat.index(floor).expect("a floor lies in the plan");
                found.push((dark_around(pass, c), i, floor));
              }
            }
          }
        }
      } else {
        for dy in -FAR..=FAR {
          for dz in -FAR..=FAR {
            for dx in -FAR..=FAR {
              let near = dx.abs() + dy.abs() + dz.abs();
              let c = at.add(dx, dy, dz);
              let Some(i) = lat.index(c) else {
                continue;
              };
              let beside_open =
                pass.neighbours(i).into_iter().any(|n| pass.open[n]);
              if near <= FAR && holds(c) && beside_open {
                found.push((-near, i, c));
              }
            }
          }
        }
      }
      if central {
        // The central pass scores each candidate by the dark cells it
        // would light, which a lamp of reach 3 cannot be told from by
        // the nearness of its floor (R544).
        let min = pass.min;
        let mut gains: Vec<(i32, usize, BlockPos)> = Vec::new();
        for &(_, i, cell) in &found {
          let lit = pass.probe.lit(lat, pass.open, i, min);
          if !lit.contains(&target) {
            continue;
          }
          let gain = lit
            .iter()
            .filter(|&&n| pass.serves[n] && pass.light[n] < min)
            .count();
          let gain = i32::try_from(gain).expect("a few cells");
          gains.push((gain, i, cell));
        }
        gains.sort_by_key(|&(gain, i, _)| (-gain, i));
        if let Some(&(_, _, cell)) = gains.first() {
          return cell;
        }
        continue;
      }
      found.sort_by_key(|&(score, i, _)| (-score, i));
      for (_, i, cell) in found {
        let min = pass.min;
        if pass.probe.lit(lat, pass.open, i, min).contains(&target) {
          return cell;
        }
      }
    }
    panic!("no lamp can light the cell {at:?}")
  }
}

/// How many dark cells that a pass lights lie around `c`, on its floor,
/// within `AROUND` steps along x plus z: the more, the better the cell
/// serves as a lamp's place.
fn dark_around(pass: &Passage<'_>, c: BlockPos) -> i32 {
  let mut count = 0;
  for dz in -AROUND..=AROUND {
    let span = AROUND - dz.abs();
    for dx in -span..=span {
      if let Some(i) = pass.lat.index(c.add(dx, 0, dz)) {
        if pass.serves[i] && pass.light[i] < pass.min {
          count += 1;
        }
      }
    }
  }
  count
}

/// What a lamp pass reads and keeps while it runs.
struct Passage<'a> {
  /// The table of the plan's box.
  lat: &'a Lattice,
  /// Whether the light passes each cell.
  open: &'a [bool],
  /// The cells that the pass lights: the standable cells of its parts.
  serves: Vec<bool>,
  /// The light of the lamps put so far.
  light: Vec<u8>,
  /// The scratch of the searches.
  probe: Probe,
  /// The least light the pass gives every cell it serves.
  min: u8,
}

impl Passage<'_> {
  /// The table indices of the six neighbours of cell `i` that lie in the
  /// table.
  fn neighbours(&self, i: usize) -> Vec<usize> {
    let p = self.lat.pos(i);
    [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
      .into_iter()
      .filter_map(|(dx, dy, dz)| self.lat.index(p.add(dx, dy, dz)))
      .collect()
  }
}

/// The scratch of the searches for the cells a lamp would light.
struct Probe {
  /// The round of the search that last reached each cell.
  stamp: Vec<u32>,
  /// The steps from the lamp at which a search reached each cell.
  steps: Vec<u8>,
  /// The number of the current search.
  round: u32,
}

impl Probe {
  /// A scratch for a table of `n` cells.
  fn new(n: usize) -> Probe {
    Probe {
      stamp: vec![0; n],
      steps: vec![0; n],
      round: 0,
    }
  }

  /// The open cells that a lamp in the cell `from` would light to `min`
  /// or more, found by a search over the open cells.
  fn lit(
    &mut self,
    lat: &Lattice,
    open: &[bool],
    from: usize,
    min: u8,
  ) -> Vec<usize> {
    self.round += 1;
    let mut out = Vec::new();
    let mut queue = VecDeque::from([from]);
    self.stamp[from] = self.round;
    self.steps[from] = 0;
    while let Some(i) = queue.pop_front() {
      let d = self.steps[i];
      if d + min >= LAMP_LIGHT {
        continue;
      }
      let p = lat.pos(i);
      for (dx, dy, dz) in DIRS {
        let Some(n) = lat.index(p.add(dx, dy, dz)) else {
          continue;
        };
        if open[n] && self.stamp[n] != self.round {
          self.stamp[n] = self.round;
          self.steps[n] = d + 1;
          out.push(n);
          queue.push_back(n);
        }
      }
    }
    out
  }
}

/// Spreads the light of a lamp at table index `from` through the open
/// cells, down to `min`, keeping the greater light where two lamps reach
/// a cell.
fn spread(
  lat: &Lattice,
  open: &[bool],
  light: &mut [u8],
  from: usize,
  min: u8,
) {
  light[from] = LAMP_LIGHT;
  let mut queue = VecDeque::from([from]);
  while let Some(i) = queue.pop_front() {
    let l = light[i];
    if l <= min {
      continue;
    }
    let p = lat.pos(i);
    for (dx, dy, dz) in DIRS {
      let Some(n) = lat.index(p.add(dx, dy, dz)) else {
        continue;
      };
      if open[n] && light[n] < l - 1 {
        light[n] = l - 1;
        queue.push_back(n);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use crate::point_kind::PointKind;
  use crate::stronghold_plan::StrongholdPlan;
  use crate::stronghold_role::StrongholdRole;
  use crate::stronghold_site::StrongholdSite;

  #[test]
  fn r531_a_stronghold_plan_holds_lit_lamps_and_unlit_arena_lamps() {
    let site = StrongholdSite::new(3, 1, (40, -80), 70);
    let plan = StrongholdPlan::stronghold(&site);
    let area = plan.bounds();
    let (mut lit, mut unlit) = (0, 0);
    for p in area.cells() {
      match plan.role_at(p) {
        Some(StrongholdRole::Lamp) => lit += 1,
        Some(StrongholdRole::ArenaLamp) => unlit += 1,
        _ => {}
      }
    }
    assert!(lit > 0 && unlit > 0, "lit {lit}, unlit {unlit}");
    let points = plan.points_of(PointKind::ArenaLamp).count();
    assert_eq!(points, unlit, "every arena lamp is a point");
  }

  #[test]
  fn r531_the_lamp_pass_gives_the_same_lamps_to_the_same_site() {
    let site = StrongholdSite::new(3, 1, (40, -80), 70);
    let a = StrongholdPlan::stronghold(&site);
    let b = StrongholdPlan::stronghold(&site);
    for p in a.bounds().cells() {
      assert_eq!(a.role_at(p), b.role_at(p), "{p:?}");
    }
  }
}
