//! Where a villager runs to from what it sees (villager document, 16.8,
//! Fleeing; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::frontier::Frontier;
use crate::goal::Goal;
use crate::room::Room;
use crate::route::Route;
use crate::route_search::RouteSearch;
use crate::seen::Seen;
use crate::shelters::Shelters;
use crate::stand::{feet_cell, Stand};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from every visible threat the whole way to a shelter or to an
/// iron golem stays, in cells (option 1).
const BERTH: f64 = 4.0;

/// How far away the cell can be to which a villager runs when it has neither
/// of the two, in cells (option 3).
const FAR: f64 = 16.0;

/// The fewest ways out of that cell (option 3).
const LEAST_WAYS: usize = 2;

/// How near a villager comes to an iron golem that is to protect it, in
/// blocks from feet to feet (APPROX): the golem is 1.4 blocks wide.
const BESIDE_GOLEM: f64 = 2.5;

/// How near a door a visible creature keeps a villager from opening it, in
/// cells (villager document, 16.4).
pub(crate) const DREAD: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RouteSearch<'_, '_> {
  /// The best place for a villager at `from` that sees what it fears at
  /// `threats`, with the way there, and the number of cells that the look
  /// took. It is the first of these that exists (villager document, 16.8):
  ///
  /// 1. the nearest shelter whose whole way stays 4 cells away from every
  ///    threat;
  /// 2. the nearest one of `golems`, under the same condition;
  /// 3. the cell within 16 cells that lies farthest from all threats and
  ///    has two ways out.
  ///
  /// `Goal::Shelter` tells that the end is in a shelter. `None` leaves the
  /// step that increases the distance, which needs no search (option 4).
  ///
  /// One search finds all three, since it goes outward from the villager.
  /// Each of its steps keeps 4 cells away from every threat, or leads away
  /// from the nearest one. A villager that has a threat nearer than that
  /// cannot keep the condition of the first two, so it takes the third.
  ///
  /// A door that is within 8 cells of a threat it opens only from outside,
  /// to get into a shelter (16.4).
  ///
  /// APPROX: in a shelter in which nothing is that it fears it stays, and
  /// goes to the part that is farthest from what it sees outside when that
  /// is nearer than 4 cells. The distances go from feet to feet. "Two ways
  /// out" are two steps that the rules allow. A cell that somebody else has
  /// taken is no refuge (16.6).
  pub(crate) fn find_refuge(
    &self,
    from: Stand,
    threats: &[Vec3],
    golems: &[Seen],
  ) -> (Option<(Goal, Route)>, usize) {
    let gap = |at: Stand| {
      let feet = at.feet();
      let gaps = threats.iter().map(|&threat| (threat - feet).length());
      gaps.fold(f64::INFINITY, f64::min)
    };
    let rests = |at: Stand| {
      !at.clings
        && !at.is_no_stop(self.view)
        && !self.taken.contains(&at.cell)
    };
    let cells = threats.iter().map(|&at| feet_cell(at)).collect();
    let mut shelters =
      Shelters::new(self.view, self.rules, self.doors, cells);
    let room = shelters.room_at(from);
    let clear = gap(from) >= BERTH;
    let mut frontier = Frontier::begin(from, 0);
    let mut looked = 0;
    let (mut shelter, mut guard) = (None, None);
    // The distance of the farthest cell from the threats, and its index.
    let mut far: Option<(f64, usize)> = None;
    while let Some((index, stand)) = frontier.take_next() {
      if clear && shelters.room_at(stand) == Room::Safe && rests(stand) {
        shelter = Some(index);
        break;
      }
      if looked + shelters.looked() >= self.limit {
        break;
      }
      looked += 1;
      let here = gap(stand);
      let steps = self.rules.steps_from(self.view, stand);
      let steps = steps.map(|step| {
        step.filter(|step| {
          !self.is_barred(step) && (self.swims || !step.to.afloat)
        })
      });
      let feet = stand.feet();
      let guarded = golems
        .iter()
        .any(|golem| (golem.feet - feet).length() <= BESIDE_GOLEM);
      if clear && guarded && guard.is_none() && rests(stand) {
        guard = Some(index);
      }
      let farther = far.is_none_or(|(best, _)| here > best)
        && (feet - from.feet()).length() <= FAR
        && steps.iter().flatten().count() >= LEAST_WAYS;
      if farther && rests(stand) {
        far = Some((here, index));
      }
      for step in steps.into_iter().flatten() {
        let next = gap(step.to);
        let nears = next < BERTH && next <= here;
        let shut = step.door.is_some_and(|door| {
          let middle = door.center();
          let dread = threats
            .iter()
            .any(|&threat| (threat - middle).length() <= DREAD);
          match room {
            Room::Safe => true,
            Room::Invaded => dread,
            Room::Open => dread && shelters.room_at(step.to) != Room::Safe,
          }
        });
        let leaves = room == Room::Safe && shelters.closes(stand, step.to);
        if !(nears || shut || leaves) {
          frontier.grow(index, &step, |_| 0);
        }
      }
    }
    let looked = looked + shelters.looked();
    let safe = room == Room::Safe || shelter.is_some();
    let stays = (room == Room::Safe).then_some(0);
    let far = far.map(|(_, index)| index);
    let best = shelter.or(guard).or(far).or(stays);
    let refuge = best.map(|index| {
      let route = frontier.route(index);
      let end = route.end().expect("a route has an end");
      let goal = if safe {
        Goal::Shelter
      } else {
        Goal::Cell(end.cell)
      };
      (goal, route)
    });
    (refuge, looked)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nav_block::PX;
  use crate::nav_view::NavView;
  use crate::purpose::Purpose;
  use crate::shelters::tests::hut;
  use crate::step_rules::StepRules;
  use crate::trap_memory::TrapMemory;
  use haiku_content::MobKind;
  use haiku_core::{BlockPos, EntityId};
  use haiku_world::World;

  /// The middle of the floor cell (`x`, 64, `z`).
  fn at(x: i32, z: i32) -> Vec3 {
    Stand::ground(x, 64 * PX, z).feet()
  }

  /// Where a villager in the floor cell `from` of the field around the hut
  /// runs to from what is in the cell `threat`, with an iron golem in the
  /// cell `golem` or none. Its way never comes nearer to the threat than it
  /// is, or than 4 blocks.
  fn refuge(
    w: &World,
    from: (i32, i32),
    threat: (i32, i32),
    golem: Option<(i32, i32)>,
  ) -> (Goal, Route) {
    let view = NavView::new(w);
    let search = RouteSearch {
      view: &view,
      rules: StepRules::careful(1.95).bound_for(Purpose::Flight),
      swims: false,
      limit: 1_024,
      closed: &[],
      taken: &[],
      traps: &TrapMemory::default(),
      doors: &[],
    };
    let guards: Vec<Seen> = golem
      .into_iter()
      .map(|(x, z)| Seen {
        id: EntityId(9),
        kind: MobKind::IronGolem,
        feet: at(x, z),
        eye: at(x, z),
      })
      .collect();
    let from = Stand::ground(from.0, 64 * PX, from.1);
    let threat = at(threat.0, threat.1);
    let (found, looked) = search.find_refuge(from, &[threat], &guards);
    assert!(looked <= 1_024 + 512, "it looked at {looked} cells");
    let (goal, route) = found.expect("there is a refuge");
    let gap = |stand: Stand| (stand.feet() - threat).length();
    let least = gap(from).min(BERTH);
    assert!(route.steps().all(|(_, to)| gap(to) >= least));
    (goal, route)
  }

  /// The floor cell (`x`, 64, `z`) as a goal.
  fn cell(x: i32, z: i32) -> Goal {
    Goal::Cell(BlockPos::new(x, 64, z))
  }

  #[test]
  fn r577_a_villager_runs_to_the_nearest_shelter_past_no_threat() {
    // Villager document 16.8, option 1, and 16.4: a threat near the door
    // does not keep it from getting in. The way leads around the hut.
    let w = hut();
    for threat in [(12, 9), (1, 8)] {
      let (goal, route) = refuge(&w, (12, 3), threat, None);
      assert_eq!((goal, route.length()), (Goal::Shelter, 18));
    }
  }

  #[test]
  fn r577_without_a_shelter_it_runs_to_a_golem_or_far_away() {
    // Villager document 16.8, options 2 and 3. The threat is so near the
    // door that the way in would lead past it.
    let w = hut();
    let (goal, route) = refuge(&w, (12, 3), (1, 5), Some((12, 12)));
    assert_eq!((goal, route.length()), (cell(12, 10), 7));
    let (goal, _) = refuge(&w, (12, 3), (1, 5), None);
    assert_eq!(goal, cell(15, 15), "the farthest corner");
    // From a threat at two blocks it runs away first of all.
    let (goal, _) = refuge(&w, (12, 3), (12, 5), Some((12, 12)));
    assert_eq!(goal, cell(0, 13));
  }

  #[test]
  fn r577_a_villager_in_a_shelter_stays_there_unless_it_is_invaded() {
    // Villager document 16.8: "stays inside". One that sees the threat near
    // by, as through a hole, goes to the other side of the house.
    let w = hut();
    let (goal, route) = refuge(&w, (5, 5), (12, 5), None);
    assert_eq!((goal, route.length()), (Goal::Shelter, 0));
    let (goal, route) = refuge(&w, (7, 5), (9, 5), None);
    let end = route.end().expect("a route has an end").cell;
    assert_eq!((goal, end), (Goal::Shelter, BlockPos::new(3, 64, 7)));
    // With the threat inside it is no shelter, and the door stays closed
    // (16.4).
    let (goal, route) = refuge(&w, (7, 7), (4, 4), None);
    assert_eq!((goal, route.length()), (cell(7, 7), 0));
  }
}
