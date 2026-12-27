//! How two villagers swap beds (villager document, 16.7; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::time::Instant;

use haiku_content::{PlaceKind, PLACE_RANGE};
use haiku_core::{BlockPos, EntityId};
use haiku_world::World;

use super::village_ways::bed_goal;
use super::villagers::living_villager;
use super::EntityStore;
use crate::bed_swap::BedSwap;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::nav_view::NavView;
use crate::purpose::Purpose;
use crate::reach::Reach;
use crate::route_search::RouteSearch;
use crate::stand::{head_room, Stand};
use crate::trap_memory::TrapMemory;
use crate::villager::commute::Commute;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The time of the day at which villagers swap beds (16.7).
const SWAP_TIME: u64 = 11_000;

/// The time after which they do not any more, since they go to bed.
const BED_TIME: u64 = 12_000;

/// The least that a swap shortens the two walks together, in cells (16.7).
const LEAST_GAIN: usize = 8;

/// The most pairs that are looked at on one day, those with the most to gain
/// (APPROX).
const MOST_PAIRS: usize = 8;

/// How much shorter a way from a job site to a bed can be than the distance
/// between the two blocks along x and along z, in cells: it begins and ends
/// beside them, at a job site also across its corner.
const SLACK: usize = 3;

/// The height of an adult villager, in blocks (4.2).
const ADULT: f64 = 1.95;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// The part of a tick in which villagers swap beds: "At tick 11,000, two
  /// villagers of the same village swap beds if that shortens their two
  /// walks between bed and job site by at least 8 cells in total" (villager
  /// document, 16.7). The pairs are listed once a day, and one is looked at
  /// in a tick, on two turns to search.
  ///
  /// APPROX: only the 8 pairs with the most to gain are looked at, among the
  /// villagers that have found out how far they walk. Two are of one village
  /// when their beds are at most 48 cells apart.
  pub(super) fn swap_beds(&mut self, w: &World) {
    let time = w.clock.day_time();
    if !self.desk.is_careful() || !(SWAP_TIME..BED_TIME).contains(&time) {
      self.swaps.clear();
      return;
    }
    let day = Some(w.clock.day());
    if self.swap_day != day {
      self.swap_day = day;
      self.swaps = self.find_swaps();
    }
    let Some(&swap) = self.swaps.last() else {
      return;
    };
    let now = w.game_time;
    let turns = swap
      .pair
      .into_iter()
      .all(|id| self.desk.admit(id, false, now));
    if !turns {
      return;
    }
    self.swaps.pop();
    let [one, two] = swap.walks;
    let ways = [
      self.walk_between(one.site, two.bed, w),
      self.walk_between(two.site, one.bed, w),
    ];
    if let [Some(first), Some(second)] = ways {
      if first.cells + second.cells + LEAST_GAIN <= one.cells + two.cells {
        self.trade_beds(swap, [first, second], now);
      }
    }
  }

  /// The pairs that could gain enough, the one with the most to gain last.
  fn find_swaps(&self) -> Vec<BedSwap> {
    let walkers: Vec<(EntityId, Commute)> = self
      .entities
      .values()
      .filter_map(|entity| {
        let walk = living_villager(entity)?.day.commute?;
        self.walks_so(entity.id, walk).then_some((entity.id, walk))
      })
      .collect();
    let mut swaps = Vec::new();
    for (i, &(id, one)) in walkers.iter().enumerate() {
      for &(other, two) in &walkers[i + 1..] {
        let least =
          least_cells(one.site, two.bed) + least_cells(two.site, one.bed);
        let most = (one.cells + two.cells).saturating_sub(least);
        let reach = i64::from(PLACE_RANGE) * i64::from(PLACE_RANGE);
        let near = one.bed.distance_sq(two.bed) <= reach;
        if near && most >= LEAST_GAIN {
          swaps.push(BedSwap {
            pair: [id, other],
            walks: [one, two],
            most,
          });
        }
      }
    }
    // On a tie the lower ids come first.
    swaps.sort_by_key(|swap| Reverse(swap.most));
    swaps.truncate(MOST_PAIRS);
    swaps.reverse();
    swaps
  }

  /// Whether the villager `id` is awake and still holds the two places of
  /// `walk`, the bed by the claims too: it notices only from near that its
  /// bed is gone (5.4), and another one may hold a new one there by then.
  fn walks_so(&self, id: EntityId, walk: Commute) -> bool {
    let villager = self.entities.get(&id).and_then(living_villager);
    villager.is_some_and(|villager| {
      let held = villager.places;
      !villager.asleep
        && (held.bed, held.site) == (Some(walk.bed), Some(walk.site))
        && self.claims.holds(walk.bed, id)
    })
  }

  /// The walk from the job site `site` to the bed with its head half at
  /// `bed`, or `None` when no way is found that leads back as well.
  fn walk_between(
    &mut self,
    site: BlockPos,
    bed: BlockPos,
    w: &World,
  ) -> Option<Commute> {
    let view = NavView::new(w);
    let from = work_place(&view, site)?;
    let goal = bed_goal(w, bed);
    let rules = self.desk.rules(ADULT).bound_for(Purpose::Claimed);
    let search = RouteSearch {
      view: &view,
      rules: rules.two_way(),
      swims: false,
      limit: Errand::to(goal).limit(),
      closed: &[],
      taken: &[],
      traps: &TrapMemory::default(),
      doors: &[],
    };
    let began = Instant::now();
    let finding = search.find(from, goal);
    self.desk.spend(finding.looked, began.elapsed());
    match finding.reach {
      Reach::Route(route) => Some(Commute {
        bed,
        site,
        cells: route.length(),
      }),
      Reach::Closed | Reach::Unknown => None,
    }
  }

  /// Gives each of the two villagers of `swap` the bed of the other one, to
  /// which it walks from its job site as `walks` say. Nothing happens when
  /// one of them has other places by now, or sleeps.
  fn trade_beds(&mut self, swap: BedSwap, walks: [Commute; 2], now: u64) {
    let mut pairs = swap.pair.into_iter().zip(swap.walks);
    if !pairs.all(|(id, walk)| self.walks_so(id, walk)) {
      return;
    }
    for (id, old) in swap.pair.into_iter().zip(swap.walks) {
      self.claims.release(old.bed, id);
    }
    for (id, walk) in swap.pair.into_iter().zip(walks) {
      self.claim(id, walk.bed, PlaceKind::Bed);
      let villager = self.villager_mut(id);
      let old = villager.places.bed.replace(walk.bed);
      let day = &mut villager.day;
      if let Some(old) = old {
        day.forget_way(old);
        day.settle(old);
        if day.walk.goal().and_then(Goal::place) == Some(old) {
          day.rest(now);
        }
      }
      day.commute = Some(walk);
      self.mark_home(id);
    }
  }
}

/// The fewest cells that a way from the job site `site` to the bed `bed` can
/// have.
fn least_cells(site: BlockPos, bed: BlockPos) -> usize {
  let along = site.x.abs_diff(bed.x) + site.z.abs_diff(bed.z);
  (along as usize).saturating_sub(SLACK)
}

/// A place from which an adult can use the job site `site`: one of the eight
/// cells around it.
fn work_place(view: &NavView<'_>, site: BlockPos) -> Option<Stand> {
  let head = head_room(ADULT);
  let around = -1..=1;
  around.clone().find_map(|dx| {
    around.clone().find_map(|dz| {
      let stand = Stand::in_cell(view, site.add(dx, 0, dz), head)?;
      Goal::AtSite(site).met(view, stand).then_some(stand)
    })
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
