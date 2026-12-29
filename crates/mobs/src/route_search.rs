//! RouteSearch: finding the way of a creature on foot (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::door_watch::DoorWatch;
use crate::finding::Finding;
use crate::frontier::Frontier;
use crate::goal::Goal;
use crate::nav_view::NavView;
use crate::reach::Reach;
use crate::room::Room;
use crate::route_step::RouteStep;
use crate::shelters::Shelters;
use crate::stand::Stand;
use crate::step_rules::StepRules;
use crate::trap_memory::TrapMemory;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many more cells a search looks at for another end of the way, once it
/// has found one that somebody else has taken (APPROX; R577).
const SPARE_CELLS: usize = 64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A search for the cheapest way by the steps that `rules` allow (R574).
///
/// It looks at cells in the order of the cost so far plus the least cost
/// that is left (A star), which its `Frontier` keeps. Costs are whole
/// numbers, and a search gives the same way in every run.
#[derive(Clone, Copy)]
pub(crate) struct RouteSearch<'a, 'w> {
  /// The world, as a way finder reads it.
  pub(crate) view: &'a NavView<'w>,
  /// The steps that are allowed.
  pub(crate) rules: StepRules,
  /// Whether it goes into deep water (villager document, 16.3; R577).
  pub(crate) swims: bool,
  /// The most cells to look at.
  pub(crate) limit: usize,
  /// Cells that it does not go into (villager document, 16.5; R577).
  pub(crate) closed: &'a [BlockPos],
  /// Cells in which the way does not end, since others stand there or are on
  /// their way there (villager document, 16.6; R577).
  pub(crate) taken: &'a [BlockPos],
  /// The drops that lead into a trap (villager document, 16.2; R577). It
  /// takes one about which nobody knows.
  pub(crate) traps: &'a TrapMemory,
  /// The doors that villagers have opened and that close again, for a look
  /// at a shelter (villager document, 16.1 and 16.4; R577).
  pub(crate) doors: &'a [DoorWatch],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RouteSearch<'_, '_> {
  /// Looks for a way from `from` to `goal`.
  pub(crate) fn find(&self, from: Stand, goal: Goal) -> Finding {
    let (_, finding) = self.nearest(from, &[goal]);
    finding
  }

  /// Looks for the way from `from` to the one of `goals` that is nearest to
  /// walk to, and tells which one that is by its index (villager document,
  /// 16.7: "Nearest means nearest to walk"; R577). `None` when no way was
  /// found.
  ///
  /// When every end that it finds is taken, the way leads to the first of
  /// them: it is another question whether the place can be reached than
  /// whether somebody stands there (R577). For `Goal::Aside` a taken end is
  /// none.
  ///
  /// For `Goal::Shelter` the careful rules look for a real shelter (villager
  /// document, 16.1), and look at a space once however many of its cells
  /// they meet. APPROX: when there is none, the way leads under the nearest
  /// roof, as by the plain rules (R577).
  ///
  /// # Panics
  ///
  /// When there is no goal at all.
  pub(crate) fn nearest(
    &self,
    from: Stand,
    goals: &[Goal],
  ) -> (Option<usize>, Finding) {
    let (end, finding, _) = self.explore(from, goals);
    (end, finding)
  }

  /// Whether somebody who drops from `edge` to `landing` can go on from
  /// there to `edge` again, from which every place of its own can be
  /// reached, or else to each of `anchors` (villager document, 16.1 and
  /// 16.2; R577). When that is not clear within the limit the answer is no
  /// (16.11). Also tells how many cells it looked at, and the cells for
  /// which the answer holds.
  ///
  /// APPROX: after a no it holds for every cell it looked at. They all lead
  /// to one another, since these rules take no step that nothing leads back
  /// from, and each needs a look of its own otherwise.
  pub(crate) fn leads_back(
    &self,
    edge: Stand,
    landing: Stand,
    anchors: &[Goal],
  ) -> (bool, usize, Vec<BlockPos>) {
    let mut goals = vec![Goal::Cell(edge.cell)];
    goals.extend_from_slice(anchors);
    let mut looked = 0;
    loop {
      let limit = self.limit.saturating_sub(looked);
      let search = RouteSearch { limit, ..*self };
      let (end, finding, frontier) = search.explore(landing, &goals);
      looked += finding.looked;
      match end {
        None => return (false, looked, frontier.into_cells()),
        Some(0) => return (true, looked, vec![landing.cell]),
        Some(met) => {
          goals.remove(met);
        }
      }
      if goals.len() == 1 {
        return (true, looked, vec![landing.cell]);
      }
    }
  }

  /// The search of `nearest`, which also gives the places that it found.
  fn explore(
    &self,
    from: Stand,
    goals: &[Goal],
  ) -> (Option<usize>, Finding, Frontier) {
    let least = |at: BlockPos| {
      let costs = goals.iter().map(|goal| goal.estimate(at));
      costs.min().expect("a search has a goal")
    };
    let mut shelters =
      Shelters::new(self.view, self.rules, self.doors, Vec::new());
    let mut frontier = Frontier::begin(from, least(from.cell));
    let mut cells = 0;
    let mut skirted = false;
    let mut limit = self.limit;
    // The first end that is taken, and the first place under a mere roof:
    // which goal, and its index in the frontier.
    let (mut spare, mut roof) = (None, None);
    let mut reach = Reach::Closed;
    while let Some((index, stand)) = frontier.take_next() {
      let end = goals
        .iter()
        .position(|&goal| self.ends(goal, stand, &mut shelters));
      let looked = cells + shelters.looked();
      if let Some(which) = end {
        let goes_there = !self.taken.contains(&stand.cell);
        if goes_there {
          let finding = Finding {
            reach: Reach::Route(frontier.route(index)),
            looked,
            skirted,
          };
          return (end, finding, frontier);
        }
        if spare.is_none() && goals[which] != Goal::Aside {
          spare = Some((which, index));
          limit = limit.min(looked + SPARE_CELLS);
        }
      } else if roof.is_none() {
        let which = goals.iter().position(|&goal| goal == Goal::Shelter);
        roof = which
          .filter(|_| self.is_under_a_roof(stand))
          .map(|which| (which, index));
      }
      if looked >= limit {
        reach = Reach::Unknown;
        break;
      }
      cells += 1;
      let steps = self.rules.steps_from(self.view, stand);
      for step in steps.into_iter().flatten() {
        if step.to.afloat && !self.swims {
          skirted = true;
          continue;
        }
        if !self.is_barred(&step) {
          frontier.grow(index, &step, least);
        }
      }
    }
    let end = spare.or(roof);
    if let Some((_, index)) = end {
      reach = Reach::Route(frontier.route(index));
    }
    let finding = Finding {
      reach,
      looked: cells + shelters.looked(),
      skirted,
    };
    (end.map(|(which, _)| which), finding, frontier)
  }

  /// Whether a step that the rules allow is not taken: its cell is closed,
  /// or it is a drop into what is known to be a trap (villager document,
  /// 16.2 and 16.5; R577).
  pub(crate) fn is_barred(&self, step: &RouteStep) -> bool {
    let cell = step.to.cell;
    let world = self.view.world();
    self.closed.contains(&cell)
      || (step.one_way && self.traps.verdict(world, cell) == Some(false))
  }

  /// Whether a way to `goal` may end at `stand`. Nobody stays on a ladder.
  /// Under the careful rules a shelter has to be closed, which `shelters`
  /// knows (villager document, 16.1; R577), and a villager waits in no cell
  /// of it where it must not stand still, such as the doorway (16.3).
  fn ends(
    &self,
    goal: Goal,
    stand: Stand,
    shelters: &mut Shelters<'_, '_>,
  ) -> bool {
    if stand.clings || !goal.met(self.view, stand) {
      return false;
    }
    if goal != Goal::Shelter || !self.rules.is_careful() {
      return true;
    }
    shelters.room_at(stand) == Room::Safe && !stand.is_no_stop(self.view)
  }

  /// Whether a villager without a shelter may wait at `stand` by the careful
  /// rules, since it has a roof (APPROX; R577). By the plain ones that is a
  /// shelter already.
  fn is_under_a_roof(&self, stand: Stand) -> bool {
    self.rules.is_careful()
      && !stand.clings
      && Goal::Shelter.met(self.view, stand)
      && !stand.is_no_stop(self.view)
      && !self.taken.contains(&stand.cell)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nav_block::PX;
  use crate::stand::tests::{put, put_state, room};
  use haiku_content::{BlockKind, RockKind, WoodType};
  use haiku_world::World;

  /// The block the tests build walls with.
  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

  /// What an adult finds on the way from the floor cell `from` to `goal`,
  /// looking at no more than `limit` cells.
  fn search(
    w: &World,
    from: (i32, i32),
    goal: Goal,
    limit: usize,
  ) -> (Reach, usize) {
    let view = NavView::new(w);
    let look = RouteSearch {
      view: &view,
      rules: StepRules::plain(1.95),
      swims: true,
      limit,
      closed: &[],
      taken: &[],
      traps: &TrapMemory::default(),
      doors: &[],
    };
    let from = Stand::ground(from.0, 64 * PX, from.1);
    let finding = look.find(from, goal);
    (finding.reach, finding.looked)
  }

  /// What a careful adult that swims or not finds on the way from the floor
  /// cell (2, 3) to the nearest of `goals`.
  fn careful(
    w: &World,
    goals: &[Goal],
    swims: bool,
  ) -> (Option<usize>, Finding) {
    let view = NavView::new(w);
    let look = RouteSearch {
      view: &view,
      rules: StepRules::careful(1.95),
      swims,
      limit: 4_096,
      closed: &[],
      taken: &[],
      traps: &TrapMemory::default(),
      doors: &[],
    };
    look.nearest(Stand::ground(2, 64 * PX, 3), goals)
  }

  /// The number of steps of the way in `finding`, `None` when there is none.
  fn steps(finding: &Finding) -> Option<usize> {
    match &finding.reach {
      Reach::Route(route) => Some(route.length()),
      Reach::Closed | Reach::Unknown => None,
    }
  }

  /// The columns of the way from `from` to the floor cell `to`, or `None`
  /// when there is none.
  fn columns(
    w: &World,
    from: (i32, i32),
    to: (i32, i32),
  ) -> Option<Vec<(i32, i32)>> {
    let goal = Goal::Cell(BlockPos::new(to.0, 64, to.1));
    let (reach, _) = search(w, from, goal, 4_096);
    let Reach::Route(mut route) = reach else {
      return None;
    };
    let mut out = vec![from];
    route.advance();
    while let Some((_, stand)) = route.step() {
      out.push((stand.cell.x, stand.cell.z));
      route.advance();
    }
    Some(out)
  }

  #[test]
  fn r574_a_way_over_open_floor_is_straight() {
    let w = room();
    let way = columns(&w, (2, 3), (6, 3)).expect("open floor");
    assert_eq!(way, vec![(2, 3), (3, 3), (4, 3), (5, 3), (6, 3)]);
    let bent = columns(&w, (2, 3), (5, 6)).expect("open floor");
    assert_eq!(bent.len(), 7, "three east and three south");
    assert_eq!(columns(&w, (2, 3), (2, 3)), Some(vec![(2, 3)]));
  }

  #[test]
  fn r574_a_way_goes_around_a_wall_and_never_through_it() {
    // A wall two high from z 0 to z 6 at x 4, so the way leads by z 7.
    let mut w = room();
    for z in 0..=6 {
      for y in [64, 65] {
        put(&mut w, (4, y, z), STONE);
      }
    }
    let way = columns(&w, (2, 3), (6, 3)).expect("around the wall");
    assert_eq!(way.len(), 13);
    assert!(way.contains(&(4, 7)));
    // Closed off on all sides, there is none.
    for z in 7..=15 {
      for y in [64, 65] {
        put(&mut w, (4, y, z), BlockKind::Fence(WoodType::Oak));
      }
    }
    assert_eq!(columns(&w, (2, 3), (6, 3)), None);
    let goal = Goal::Cell(BlockPos::new(6, 64, 3));
    let (reach, looked) = search(&w, (2, 3), goal, 4_096);
    assert_eq!((reach, looked), (Reach::Closed, 64), "4 by 16 cells");
  }

  #[test]
  fn r574_a_search_that_meets_its_limit_does_not_know() {
    let w = room();
    let goal = Goal::Cell(BlockPos::new(12, 64, 12));
    let (reach, looked) = search(&w, (2, 2), goal, 5);
    assert_eq!((reach, looked), (Reach::Unknown, 5));
  }

  #[test]
  fn r574_open_floor_costs_a_search_little() {
    // Equal costs are settled toward the goal, so the search looks at the
    // cells of the way and not at the whole field.
    let w = room();
    let goal = Goal::Cell(BlockPos::new(14, 64, 14));
    let (reach, looked) = search(&w, (1, 1), goal, 4_096);
    assert!(matches!(reach, Reach::Route(_)));
    assert_eq!(looked, 26);
  }

  #[test]
  fn r577_the_nearest_goal_is_the_nearest_to_walk_to() {
    // Villager document 16.7. The first cell is 3 away in a straight line
    // and behind a wall that ends at z 7, the second is 4 away.
    let mut w = room();
    for z in 0..=6 {
      for y in [64, 65] {
        put(&mut w, (4, y, z), STONE);
      }
    }
    let cell = |x: i32, z: i32| Goal::Cell(BlockPos::new(x, 64, z));
    let goals = [cell(5, 3), cell(2, 7), cell(3, 9)];
    let (which, finding) = careful(&w, &goals, false);
    assert_eq!((which, steps(&finding)), (Some(1), Some(4)));
    assert!(!finding.skirted, "there is no water");
    let (which, finding) = careful(&w, &goals[..1], false);
    assert_eq!((which, steps(&finding)), (Some(0), Some(11)));
    let (which, finding) = careful(&w, &[cell(4, 3)], false);
    assert_eq!((which, finding.reach), (None, Reach::Closed));
  }

  #[test]
  fn r577_a_search_that_does_not_swim_tells_of_the_water() {
    // A channel three cells deep from wall to wall at x 5 and 6.
    let mut w = room();
    for z in 0..16 {
      for x in [5, 6] {
        for y in [61, 62, 63] {
          put(&mut w, (x, y, z), BlockKind::Water);
        }
      }
    }
    let over = [Goal::Cell(BlockPos::new(8, 64, 3))];
    let (_, dry) = careful(&w, &over, false);
    assert_eq!((dry.reach, dry.skirted), (Reach::Closed, true));
    let (which, wet) = careful(&w, &over, true);
    assert_eq!((which, steps(&wet)), (Some(0), Some(6)));
    assert!(!wet.skirted);
  }

  #[test]
  fn r577_an_open_trapdoor_is_the_hole_and_a_closed_one_is_floor() {
    // Villager document 16.2, rule 5, and test S4: a shaft below the floor
    // on the straight way.
    use haiku_content::{Content, Half, PropertyKey};
    let blocks = &Content::get().blocks;
    let lid = BlockKind::WoodTrapdoor(WoodType::Oak);
    let lid = blocks.with_value(
      blocks.default_state(lid),
      PropertyKey::Half,
      Half::Top.index(),
    );
    for (open, length) in [(0, 4), (1, 6)] {
      let mut w = room();
      put(&mut w, (4, 62, 3), BlockKind::Air);
      put(&mut w, (4, 61, 3), STONE);
      let state = blocks.with_value(lid, PropertyKey::Open, open);
      put_state(&mut w, (4, 63, 3), state);
      let end = [Goal::Cell(BlockPos::new(6, 64, 3))];
      let (_, finding) = careful(&w, &end, false);
      assert_eq!(steps(&finding), Some(length), "open {open}");
    }
  }

  #[test]
  fn r625_an_open_gate_is_a_way_and_a_shut_one_is_a_fence() {
    // A fence from wall to wall at x 4 with a gate in it. No villager opens
    // the gate (villager document, 4.2), so a shut one leaves no way.
    use haiku_content::PropertyKey;
    let mut w = room();
    for z in 0..16 {
      put(&mut w, (4, 64, z), BlockKind::Fence(WoodType::Oak));
    }
    let blocks = &w.content().blocks;
    let gate = blocks.default_state(BlockKind::FenceGate(WoodType::Oak));
    let shut = blocks.with_value(gate, PropertyKey::HorizontalFacing, 1);
    let open = blocks.with_value(shut, PropertyKey::Open, 1);
    put_state(&mut w, (4, 64, 3), shut);
    assert_eq!(columns(&w, (2, 3), (6, 3)), None);
    put_state(&mut w, (4, 64, 3), open);
    let way = columns(&w, (2, 3), (6, 3)).expect("through the gate");
    assert_eq!(way, vec![(2, 3), (3, 3), (4, 3), (5, 3), (6, 3)]);
  }

  #[test]
  fn r577_a_way_leads_around_closed_cells_and_ends_in_a_free_one() {
    // Villager document 16.5, rule 2, and 16.6.
    let w = room();
    let view = NavView::new(&w);
    let from = Stand::ground(2, 64 * PX, 3);
    let cell = |x: i32, z: i32| BlockPos::new(x, 64, z);
    let find = |goal: Goal, closed: &[BlockPos], taken: &[BlockPos]| {
      let look = RouteSearch {
        view: &view,
        rules: StepRules::careful(1.95),
        swims: false,
        limit: 4_096,
        closed,
        taken,
        traps: &TrapMemory::default(),
        doors: &[],
      };
      let (which, finding) = look.nearest(from, &[goal]);
      assert_eq!(which.is_some(), steps(&finding).is_some());
      match finding.reach {
        Reach::Route(route) => {
          let end = route.end().expect("a route has an end");
          Some((end.cell, route.length()))
        }
        _ => None,
      }
    };
    let far = Goal::Cell(cell(6, 3));
    assert_eq!(find(far, &[], &[]), Some((cell(6, 3), 4)));
    assert_eq!(find(far, &[cell(4, 3)], &[]), Some((cell(6, 3), 6)));
    assert_eq!(find(far, &[cell(6, 3)], &[]), None);
    // The way to a cell that is taken is known all the same.
    assert_eq!(find(far, &[], &[cell(6, 3)]), Some((cell(6, 3), 4)));
    let near = Goal::Near {
      at: cell(6, 3),
      reach: 1.2,
    };
    assert_eq!(find(near, &[], &[]), Some((cell(5, 3), 3)));
    let next = find(near, &[], &[cell(5, 3)]);
    assert_eq!(next, Some((cell(6, 3), 4)), "the next one that will do");
    // Who steps aside goes no farther than it must, and to no taken cell.
    let own = cell(2, 3);
    assert_eq!(find(Goal::Aside, &[], &[]), Some((own, 0)));
    let row = [own, cell(3, 3), cell(1, 3), cell(2, 4)];
    assert_eq!(find(Goal::Aside, &[], &row), Some((cell(2, 2), 1)));
  }

  #[test]
  fn r577_a_drop_is_a_trap_unless_something_leads_back() {
    // Villager document 16.1 and 16.2. A pit of 2 by 1 cells and three deep,
    // and one with a stair of blocks out of it on the other side.
    let mut w = room();
    for x in [4, 5] {
      for y in [61, 62, 63] {
        put(&mut w, (x, y, 3), BlockKind::Air);
      }
      put(&mut w, (x, 60, 3), STONE);
    }
    let edge = Stand::ground(3, 64 * PX, 3);
    let landing = Stand::ground(4, 61 * PX, 3);
    let probe = |w: &World, anchors: &[Goal]| {
      let view = NavView::new(w);
      let look = RouteSearch {
        view: &view,
        rules: StepRules::careful(1.95),
        swims: true,
        limit: 512,
        closed: &[],
        taken: &[],
        traps: &TrapMemory::default(),
        doors: &[],
      };
      look.leads_back(edge, landing, anchors)
    };
    let bed = Goal::Cell(BlockPos::new(3, 64, 9));
    let (safe, looked, mut cells) = probe(&w, &[bed]);
    cells.sort_by_key(|cell| cell.x);
    let floor = [BlockPos::new(4, 61, 3), BlockPos::new(5, 61, 3)];
    assert_eq!((safe, looked, cells), (false, 2, floor.to_vec()));
    // Whoever has all of its places in the pit loses nothing.
    let den = Goal::Cell(floor[1]);
    assert!(probe(&w, &[den]).0);
    assert!(!probe(&w, &[den, bed]).0);
    // Steps out of it.
    put(&mut w, (6, 61, 3), STONE);
    for (x, high) in [(6, 62), (7, 63)] {
      for y in high..64 {
        put(&mut w, (x, y, 3), BlockKind::Air);
      }
    }
    let (safe, _, cells) = probe(&w, &[bed]);
    assert_eq!((safe, cells), (true, vec![floor[0]]));
  }

  #[test]
  fn r577_a_careful_villager_waits_under_no_roof_over_a_passage() {
    // Villager document 16.3. Only one column still has a roof, and a rail
    // lies there.
    let mut w = room();
    for x in 0..16 {
      for z in 0..16 {
        if (x, z) != (5, 3) {
          put(&mut w, (x, 70, z), BlockKind::Air);
        }
      }
    }
    put(&mut w, (5, 64, 3), BlockKind::Rail);
    let view = NavView::new(&w);
    let from = Stand::ground(2, 64 * PX, 3);
    for (rules, want) in [
      (StepRules::plain(1.95), Some(3)),
      (StepRules::careful(1.95), None),
    ] {
      let look = RouteSearch {
        view: &view,
        rules,
        swims: false,
        limit: 4_096,
        closed: &[],
        taken: &[],
        traps: &TrapMemory::default(),
        doors: &[],
      };
      let finding = look.find(from, Goal::Shelter);
      assert_eq!(steps(&finding), want);
    }
  }
}
