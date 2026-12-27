//! How villagers make room for one another, at the bell and on the way
//! (villager document, 16.6; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::time::Instant;

use haiku_core::{BlockPos, EntityId, Rng};
use haiku_player::Body;
use haiku_world::World;

use super::villagers::living_villager;
use super::EntityStore;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::mob_tick_context::MobTickContext;
use crate::nav_view::NavView;
use crate::purpose::Purpose;
use crate::reach::Reach;
use crate::route::Route;
use crate::route_search::RouteSearch;
use crate::stand::{feet_cell, head_room, Stand};
use crate::trap_memory::TrapMemory;
use crate::villager::Villager;
use crate::walk::YIELD_TICKS;
use crate::yielding::Yielding;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rings around a bell in which a villager looks for a cell of its own,
/// one after the other: how far from the bell, in cells, and the least
/// square of the distance to the next villager. The document asks for at
/// most 8 cells and at least 2 (16.6).
///
/// APPROX: it takes a place near the bell first. When there is no room for
/// two cells between them any more, they stand side by side.
const RINGS: [(i32, i64); 3] = [(4, 4), (8, 4), (8, 1)];

/// How near the bell a villager is when it only changes its place there, in
/// blocks, and how much of that may be up or down (APPROX).
const AT_BELL: (f64, f64) = (10.0, 3.0);

/// The most cells that a search for a place to make way in looks at
/// (APPROX).
const ASIDE_CELLS: usize = 256;

/// How many cells of the way of a walker another one keeps out of that makes
/// way for it (APPROX).
const KEPT_FREE: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// The walk of the villager `id` to a cell of its own at the bell `bell`,
  /// or `None` when there is no free one (villager document, 16.6: "each
  /// picks its own free cell within 8 cells of the bell, at least 2 cells
  /// from the next villager"). At the bell it is a stroll, until one fails:
  /// a wall or a floor may stand between.
  pub(super) fn gather_errand(
    &self,
    id: EntityId,
    villager: &Villager,
    bell: BlockPos,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<Errand> {
    let cell = self.gather_cell(id, villager, bell, body, ctx)?;
    let away = bell.center() - body.pos;
    let near = away.length() <= AT_BELL.0
      && away.y.abs() <= AT_BELL.1
      && villager.day.flops == 0;
    let purpose = if near { Purpose::Stroll } else { Purpose::Claimed };
    Some(Errand {
      goal: Goal::Gather { bell, cell },
      purpose,
    })
  }

  /// A random free cell for the villager `id` in the first of `RINGS` that
  /// has one.
  fn gather_cell(
    &self,
    id: EntityId,
    villager: &Villager,
    bell: BlockPos,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<BlockPos> {
    let now = ctx.world.game_time;
    let view = NavView::new(ctx.world);
    let head = head_room(body.params.height);
    let taken = self.crowd.taken_from(id);
    let own = feet_cell(body.pos);
    let fits = |stand: Stand, gap: i64| {
      let cell = stand.cell;
      cell != own
        && cell != bell
        && taken.iter().all(|&other| cell.distance_sq(other) >= gap)
        && !villager.day.shuns(cell, now)
        && !stand.is_no_stop(&view)
    };
    RINGS.into_iter().find_map(|(reach, gap)| {
      let mut cells = Vec::new();
      for dx in -reach..=reach {
        for dz in -reach..=reach {
          if dx * dx + dz * dz > reach * reach {
            continue;
          }
          let stand = Stand::near(&view, bell.add(dx, 0, dz), head);
          let stand = stand.filter(|&stand| fits(stand, gap));
          cells.extend(stand.map(|stand| stand.cell));
        }
      }
      pick(&cells, ctx.rng)
    })
  }

  /// The end of a tick for the living villagers `folk`: those that are in
  /// each other's way part, and one that stands in the only way of another
  /// steps aside (villager document, 16.6). It costs a look at the walk of
  /// each, and searches only when two meet.
  pub(super) fn part_villagers(
    &mut self,
    folk: &[EntityId],
    ctx: &MobTickContext<'_>,
  ) {
    if !self.desk.is_careful() {
      return;
    }
    for &id in folk {
      let walk = &self.villager(id).day.walk;
      let (plea, halted_by) = (walk.plea(), walk.halted_by());
      if let Some(other) = plea {
        self.ask_aside(id, other, ctx);
      }
      if let Some(other) = halted_by {
        if id < other && self.is_halted_by(other, id) {
          self.part(id, other, ctx);
        }
      }
    }
  }

  /// Whether the villager `id` still has to stand for one that it has made
  /// way for: it comes along the cells beside this one, and the time is not
  /// over (villager document, 16.6).
  pub(super) fn lets_pass(
    &self,
    villager: &mut Villager,
    body: &Body,
    now: u64,
  ) -> bool {
    let Some(yielding) = villager.day.yields else {
      return false;
    };
    let here = feet_cell(body.pos);
    let other = self.entities.get(&yielding.to);
    let comes = now < yielding.until
      && other.is_some_and(|entity| {
        let at = feet_cell(entity.body.pos);
        living_villager(entity).is_some_and(|one| {
          let walk = &one.day.walk;
          let ahead = walk.ahead(KEPT_FREE);
          walk.is_under_way()
            && (touch(here, at)
              || ahead.iter().any(|stand| touch(here, stand.cell)))
        })
      });
    if !comes {
      villager.day.yields = None;
    }
    comes
  }

  /// Whether the creature `id` is a living villager that has stopped before
  /// `other`.
  fn is_halted_by(&self, id: EntityId, other: EntityId) -> bool {
    self
      .entities
      .get(&id)
      .and_then(living_villager)
      .is_some_and(|one| one.day.walk.halted_by() == Some(other))
  }

  /// Has `other` step out of the way of the villager `id`, around whom no
  /// way leads, if it is a villager that stands there awake and with nobody
  /// to serve (villager document, 16.6: "If there is no way around, a
  /// standing villager steps aside"). Without a turn to search it is asked
  /// again in the next tick.
  fn ask_aside(
    &mut self,
    id: EntityId,
    other: EntityId,
    ctx: &MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    let blocker = self.entities.get(&other).and_then(living_villager);
    let stands = blocker.is_some_and(|one| {
      !one.day.walk.is_under_way() && one.day.yields.is_none()
    });
    let free = stands
      && !self.riders.contains_key(&other)
      && self.is_at_ease(other, ctx.player);
    if free {
      if !self.desk.admit(other, false, now) {
        return;
      }
      if let Some(route) = self.way_aside(other, id, ctx.world) {
        self.make_way(other, id, route, now);
      }
    }
    self.villager_mut(id).day.walk.drop_plea();
  }

  /// Parts the villagers `one` and `two`, which have met head-on: "the one
  /// with the shorter way back to a wider spot backs up. On a tie, the one
  /// that entered later backs up" (villager document, 16.6).
  ///
  /// The way back is that to the nearest cell which is not on the way of the
  /// other one: out of a passage one cell wide, and a step to the side in
  /// the open. One that is making way for a third one already has none, or
  /// it would go to and fro between the two. When neither has such a cell
  /// they pass through each other (APPROX).
  fn part(
    &mut self,
    one: EntityId,
    two: EntityId,
    ctx: &MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    let turns = [one, two]
      .into_iter()
      .all(|id| self.desk.admit(id, false, now));
    if !turns {
      return;
    }
    let entered = [one, two].map(|id| self.villager(id).day.walk.entered());
    let first = self.way_aside(one, two, ctx.world);
    let second = self.way_aside(two, one, ctx.world);
    match (first, second) {
      (Some(first), Some(second)) => {
        let ways = [first.length(), second.length()];
        if first_backs_up(ways, entered) {
          self.make_way(one, two, first, now);
        } else {
          self.make_way(two, one, second, now);
        }
      }
      (Some(first), None) => self.make_way(one, two, first, now),
      (None, Some(second)) => self.make_way(two, one, second, now),
      (None, None) => {
        self.villager_mut(one).day.walk.pass(two);
        self.villager_mut(two).day.walk.pass(one);
      }
    }
  }

  /// The way of the villager `id` to the nearest cell that is not on the way
  /// of `other` and that nobody else has taken, without passing anybody.
  /// `None` for one that makes way for somebody already.
  fn way_aside(
    &mut self,
    id: EntityId,
    other: EntityId,
    w: &World,
  ) -> Option<Route> {
    if self.villager(id).day.yields.is_some() {
      return None;
    }
    let view = NavView::new(w);
    let body = &self.entities[&id].body;
    let from = Stand::of_body(&view, body)
      .or_else(|| Stand::hanging(&view, body))?;
    let mut closed = self.crowd.villagers_near(id, from.cell, false);
    closed.push(feet_cell(self.entities[&other].body.pos));
    let ahead = self.villager(other).day.walk.ahead(KEPT_FREE);
    let mut taken = self.crowd.taken_from(id);
    taken.extend(ahead.iter().map(|stand| stand.cell));
    let search = RouteSearch {
      view: &view,
      rules: self.desk.rules(body.params.height),
      swims: false,
      limit: ASIDE_CELLS,
      closed: &closed,
      taken: &taken,
      traps: &TrapMemory::default(),
      doors: &[],
    };
    let began = Instant::now();
    let finding = search.find(from, Goal::Aside);
    self.desk.spend(finding.looked, began.elapsed());
    match finding.reach {
      Reach::Route(route) => Some(route),
      Reach::Closed | Reach::Unknown => None,
    }
  }

  /// Sends the villager `id` along `route` out of the way of `other`, where
  /// it waits until that one has passed.
  fn make_way(
    &mut self,
    id: EntityId,
    other: EntityId,
    route: Route,
    now: u64,
  ) {
    let day = &mut self.villager_mut(id).day;
    day.rest(now);
    day.hops = 0;
    day.walk.clear_off(route, now);
    day.yields = Some(Yielding {
      to: other,
      until: now + YIELD_TICKS,
    });
  }
}

/// One of `cells` at random, `None` when there is none.
fn pick(cells: &[BlockPos], rng: &mut Rng) -> Option<BlockPos> {
  if cells.is_empty() {
    return None;
  }
  let n = u32::try_from(cells.len()).expect("a ring has few cells");
  Some(cells[rng.below(n) as usize])
}

/// Whether the cells `a` and `b` are one or lie side by side, at about the
/// same height.
fn touch(a: BlockPos, b: BlockPos) -> bool {
  (a.x - b.x).abs() + (a.z - b.z).abs() <= 1 && (a.y - b.y).abs() <= 1
}

/// Whether the first of two villagers that meet backs up, whose ways back
/// have the lengths `ways` and which `entered` the passage at those times
/// (villager document, 16.6). When they are alike in all that, it does
/// (APPROX).
fn first_backs_up(ways: [usize; 2], entered: [u64; 2]) -> bool {
  let [first, second] = [0, 1].map(|i| (ways[i], Reverse(entered[i])));
  first <= second
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::within;
  use crate::entity_store::village_day::tests::{put, scene, settler};
  use haiku_content::BlockKind;

  #[test]
  fn r577_the_one_with_the_shorter_way_back_backs_up() {
    // Villager document 16.6: "On a tie, the one that entered later".
    assert!(first_backs_up([2, 5], [90, 10]));
    assert!(!first_backs_up([5, 2], [10, 90]));
    assert!(first_backs_up([3, 3], [20, 10]));
    assert!(!first_backs_up([3, 3], [10, 20]));
    assert!(first_backs_up([3, 3], [10, 10]), "one of them has to");
  }

  #[test]
  fn r577_each_villager_has_a_cell_of_its_own_at_the_bell() {
    // Villager document 16.6: within 8 cells of the bell, and at least 2
    // cells from the next villager.
    let (mut world, mut player, mut store) = scene(9_100);
    let mut rng = Rng::new(5);
    let bell = BlockPos::new(8, 64, 8);
    put(&mut world, bell, BlockKind::Bell);
    let id = settler(&mut store, &world, 1.5, 8.5);
    let villager = store.villager(id).clone();
    let body = store.entities[&id].body.clone();
    let mut cells: Vec<BlockPos> = Vec::new();
    within(&mut world, &mut player, &mut rng, |ctx| {
      for other in 100..120 {
        let cell = store
          .gather_cell(id, &villager, bell, &body, ctx)
          .expect("there is room for 20");
        assert!(cell != bell && cell.distance_sq(bell) <= 64);
        let apart = |one: &BlockPos| one.distance_sq(cell) >= 4;
        assert!(cells.iter().all(apart), "{cell:?} of {cells:?}");
        store.crowd.book(EntityId(other), cell);
        cells.push(cell);
      }
    });
    assert!(cells[0].distance_sq(bell) <= 16, "near the bell first");
  }
}
