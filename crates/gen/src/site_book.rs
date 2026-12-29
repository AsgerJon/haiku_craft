//! SiteBook: the stronghold sites of one world, computed once each and
//! shared between the threads that own generators (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

use haiku_core::ChunkPos;

use crate::cell_box::CellBox;
use crate::site_fit::fit_site;
use crate::site_lookup::SiteLookup;
use crate::site_ring::{ring_point, SITE_COUNT};
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_site::{StrongholdSite, NETHER_SCALE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The farthest a fitted site lies from its ring point, in cells: the
/// reach of the search of design 7.2.
const SHIFT_REACH: f64 = 96.0;

/// The cells a stronghold's plan reaches beyond its axis: the box of
/// half side 29 and a boat landing out to 36, plus one cell of margin.
const STRONGHOLD_REACH: f64 = 37.0;

/// The cells a sanctuary's plan reaches beyond its axis (R529).
const SANCTUARY_REACH: f64 = 44.0;

/// The plans kept at once: a plan is a large table, and a writer asks
/// for the plans of a few neighbouring sites at a time.
const PLANS_KEPT: usize = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cached plan with its key: the site index and whether it is the
/// sanctuary.
type KeptPlan = ((u32, bool), Arc<StrongholdPlan>);

/// The sites of one world and the plans built from them.
///
/// Cloning shares the cache, so every clone of a generator reads the same
/// sites. A site is computed once, behind a `OnceLock`, whichever thread
/// asks first; the others wait only for that site.
#[derive(Clone)]
pub(crate) struct SiteBook {
  /// The world seed.
  seed: i64,
  /// The ring points of all sites, cheap to compute and always known.
  rings: Arc<Vec<(i32, i32)>>,
  /// The fitted sites, filled on first use.
  slots: Arc<Vec<OnceLock<StrongholdSite>>>,
  /// The most recent plans, oldest first.
  plans: Arc<Mutex<Vec<KeptPlan>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Debug for SiteBook {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SiteBook")
      .field("seed", &self.seed)
      .finish_non_exhaustive()
  }
}

impl PartialEq for SiteBook {
  /// Two books are equal when they serve the same world: the sites are a
  /// pure function of the seed.
  fn eq(&self, other: &SiteBook) -> bool {
    self.seed == other.seed
  }
}

impl SiteBook {
  /// An empty book for the world with `seed`.
  pub(crate) fn new(seed: i64) -> SiteBook {
    let rings = (0..SITE_COUNT).map(|i| ring_point(seed, i)).collect();
    SiteBook {
      seed,
      rings: Arc::new(rings),
      slots: Arc::new((0..SITE_COUNT).map(|_| OnceLock::new()).collect()),
      plans: Arc::new(Mutex::new(Vec::new())),
    }
  }

  /// Site `index`, fitted to the land read through `surface` on first use.
  ///
  /// # Panics
  ///
  /// When `index` is not below 128.
  pub(crate) fn site(
    &self,
    index: usize,
    surface: &dyn Fn(i32, i32) -> i32,
  ) -> StrongholdSite {
    *self.slots[index].get_or_init(|| fit_site(self.seed, index, surface))
  }

  /// The position of a site's ring point in the plane of the dimension:
  /// the ring point itself, or divided by eight for the Nether.
  fn ring_in(&self, index: usize, nether: bool) -> (i32, i32) {
    let (x, z) = self.rings[index];
    if nether {
      (x.div_euclid(NETHER_SCALE), z.div_euclid(NETHER_SCALE))
    } else {
      (x, z)
    }
  }

  /// The axis of `site` in the plane of the dimension.
  fn axis_in(site: &StrongholdSite, nether: bool) -> (i32, i32) {
    if nether {
      site.sanctuary_axis()
    } else {
      site.axis
    }
  }

  /// How far a site may lie from its ring point in the plane of the
  /// dimension, in cells.
  fn shift(nether: bool) -> f64 {
    if nether {
      SHIFT_REACH / f64::from(NETHER_SCALE) + 2.0
    } else {
      SHIFT_REACH
    }
  }

  /// The site whose axis lies nearest to `(x, z)` in the plane of the
  /// dimension (the Overworld, or the Nether when `nether`).
  ///
  /// Only the sites whose ring point could still be nearest after the
  /// fit are fitted, normally one or two, so the call does not fit all
  /// 128. A tie goes to the lower index.
  pub(crate) fn nearest(
    &self,
    (x, z): (i32, i32),
    nether: bool,
    surface: &dyn Fn(i32, i32) -> i32,
  ) -> StrongholdSite {
    let mut best: Option<(f64, StrongholdSite)> = None;
    for i in self.contenders((x, z), nether) {
      let site = self.site(i, surface);
      let (ax, az) = SiteBook::axis_in(&site, nether);
      let d = f64::from(ax - x).hypot(f64::from(az - z));
      if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
        best = Some((d, site));
      }
    }
    best.expect("some site is within the limit").1
  }

  /// The sites that could be the nearest one to `(x, z)` after the fit to
  /// the land, by index: known from the ring points alone.
  fn contenders(&self, (x, z): (i32, i32), nether: bool) -> Vec<usize> {
    let dist = |i: usize| {
      let (rx, rz) = self.ring_in(i, nether);
      f64::from(rx - x).hypot(f64::from(rz - z))
    };
    let nearest_ring =
      (0..SITE_COUNT).map(dist).fold(f64::INFINITY, f64::min);
    let limit = nearest_ring + 2.0 * SiteBook::shift(nether);
    (0..SITE_COUNT).filter(|i| dist(*i) <= limit).collect()
  }

  /// Whether the plan of some site can hold a column within `reach` cells
  /// of `(x, z)`, on either axis of the plane, wherever the fit puts it.
  fn may_reach(
    &self,
    (x, z): (i32, i32),
    nether: bool,
    reach: i32,
  ) -> bool {
    let far = f64::from(reach)
      + SiteBook::shift(nether)
      + if nether { SANCTUARY_REACH } else { STRONGHOLD_REACH };
    (0..SITE_COUNT).any(|i| {
      let (rx, rz) = self.ring_in(i, nether);
      f64::from((rx - x).abs()) <= far && f64::from((rz - z).abs()) <= far
    })
  }

  /// The site nearest to `(x, z)` when its plan may lie within `reach`
  /// cells, without making the caller wait for a fit that is not needed
  /// yet (R611).
  ///
  /// Far from every ring point nothing is fitted. Within reach of one the
  /// sites that come into question must have been fitted, or the answer
  /// is `Unfitted`; only where a plan may hold `(x, z)` itself are they
  /// fitted here, since the land of that place needs them all the same.
  pub(crate) fn within(
    &self,
    at: (i32, i32),
    nether: bool,
    reach: i32,
    surface: &dyn Fn(i32, i32) -> i32,
  ) -> SiteLookup {
    if !self.may_reach(at, nether, reach) {
      return SiteLookup::Nothing;
    }
    let known = self
      .contenders(at, nether)
      .into_iter()
      .all(|i| self.slots[i].get().is_some());
    if !known && !self.may_reach(at, nether, 0) {
      return SiteLookup::Unfitted;
    }
    SiteLookup::Nearest(self.nearest(at, nether, surface))
  }

  /// The sites whose plan boxes meet the columns of `chunk`, in the
  /// plane of the dimension, by index.
  pub(crate) fn meeting(
    &self,
    chunk: ChunkPos,
    nether: bool,
    surface: &dyn Fn(i32, i32) -> i32,
  ) -> Vec<StrongholdSite> {
    let reach = SiteBook::shift(nether)
      + if nether { SANCTUARY_REACH } else { STRONGHOLD_REACH };
    let (x0, z0) = (chunk.x * 16, chunk.z * 16);
    let (x1, z1) = (x0 + 15, z0 + 15);
    let mut out = Vec::new();
    for i in 0..SITE_COUNT {
      let (rx, rz) = self.ring_in(i, nether);
      let spread = |lo: i32, hi: i32| {
        f64::from(lo) - reach..=f64::from(hi) + reach
      };
      let near = spread(x0, x1).contains(&f64::from(rx))
        && spread(z0, z1).contains(&f64::from(rz));
      if !near {
        continue;
      }
      let site = self.site(i, surface);
      let bounds = if nether {
        site.sanctuary_bounds()
      } else {
        site.bounds()
      };
      let columns = CellBox::new(
        [x0, bounds.lo[1], z0],
        [x1, bounds.hi[1], z1],
      );
      if bounds.intersects(&columns) {
        out.push(site);
      }
    }
    out
  }

  /// The plan of `site` when it is kept already, which this does not build
  /// (R611).
  pub(crate) fn kept_plan(
    &self,
    site: &StrongholdSite,
    nether: bool,
  ) -> Option<Arc<StrongholdPlan>> {
    let key = (site.index, nether);
    let kept = self.plans.lock().expect("the plan cache is not poisoned");
    kept
      .iter()
      .find(|(k, plan)| *k == key && plan.site() == site)
      .map(|(_, plan)| Arc::clone(plan))
  }

  /// The plan of `site`, built on first use and kept for a while.
  ///
  /// # Panics
  ///
  /// When `site` belongs to another world.
  pub(crate) fn plan(
    &self,
    site: &StrongholdSite,
    nether: bool,
  ) -> Arc<StrongholdPlan> {
    assert_eq!(site.seed, self.seed, "a site of another world");
    let key = (site.index, nether);
    let find = |kept: &[KeptPlan]| {
      kept
        .iter()
        .find(|(k, plan)| *k == key && plan.site() == site)
        .map(|(_, plan)| Arc::clone(plan))
    };
    {
      let kept = self.plans.lock().expect("the plan cache is not poisoned");
      if let Some(plan) = find(&kept) {
        return plan;
      }
    }
    let built = Arc::new(if nether {
      StrongholdPlan::sanctuary(site)
    } else {
      StrongholdPlan::stronghold(site)
    });
    let mut kept =
      self.plans.lock().expect("the plan cache is not poisoned");
    if let Some(plan) = find(&kept) {
      return plan;
    }
    if kept.len() >= PLANS_KEPT {
      kept.remove(0);
    }
    kept.push((key, Arc::clone(&built)));
    built
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::SiteBook;
  use crate::site_lookup::SiteLookup;
  use haiku_core::ChunkPos;

  /// Flat dry land.
  fn flat(_x: i32, _z: i32) -> i32 {
    80
  }

  #[test]
  fn r529_a_site_is_fitted_once_and_then_read() {
    let book = SiteBook::new(11);
    let calls = std::cell::Cell::new(0_u32);
    let counting = |x: i32, z: i32| {
      calls.set(calls.get() + 1);
      flat(x, z)
    };
    let a = book.site(7, &counting);
    let first = calls.get();
    assert!(first > 0);
    let b = book.site(7, &counting);
    assert_eq!(a, b);
    assert_eq!(calls.get(), first, "the second read must not fit again");
  }

  #[test]
  fn r529_clones_share_their_sites() {
    let book = SiteBook::new(12);
    let clone = book.clone();
    let a = book.site(3, &flat);
    let b = clone.site(3, &|_, _| panic!("the clone must reuse the site"));
    assert_eq!(a, b);
  }

  #[test]
  fn r529_threads_that_ask_together_fit_a_site_once() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let book = SiteBook::new(16);
    let calls = AtomicU32::new(0);
    let counting = |x: i32, z: i32| {
      calls.fetch_add(1, Ordering::SeqCst);
      flat(x, z)
    };
    let sites: Vec<_> = std::thread::scope(|scope| {
      let handles: Vec<_> = (0..6)
        .map(|_| scope.spawn(|| book.site(9, &counting)))
        .collect();
      handles
        .into_iter()
        .map(|h| h.join().expect("a worker thread"))
        .collect()
    });
    assert!(sites.windows(2).all(|w| w[0] == w[1]));
    let once = calls.load(Ordering::SeqCst);
    book.site(9, &counting);
    assert_eq!(calls.load(Ordering::SeqCst), once, "fitted once, not six");
  }

  #[test]
  fn r529_a_plan_is_built_once_and_shared() {
    let book = SiteBook::new(17);
    let site = book.site(12, &flat);
    let a = book.plan(&site, false);
    let b = book.plan(&site, false);
    assert!(std::sync::Arc::ptr_eq(&a, &b));
    let nether = book.plan(&site, true);
    assert!(nether.is_sanctuary());
    assert!(!a.is_sanctuary());
  }

  #[test]
  fn r611_a_plan_is_told_as_kept_only_when_it_was_built() {
    let book = SiteBook::new(24);
    let site = book.site(12, &flat);
    assert!(book.kept_plan(&site, false).is_none());
    let built = book.plan(&site, false);
    let kept = book.kept_plan(&site, false).expect("it is kept now");
    assert!(std::sync::Arc::ptr_eq(&built, &kept));
    assert!(book.kept_plan(&site, true).is_none(), "not the sanctuary");
  }

  #[test]
  #[should_panic(expected = "a site of another world")]
  fn r529_a_site_of_another_world_is_refused() {
    let book = SiteBook::new(18);
    let other = SiteBook::new(19).site(2, &flat);
    book.plan(&other, false);
  }

  #[test]
  fn r529_the_nearest_site_to_a_site_is_that_site() {
    let book = SiteBook::new(13);
    let site = book.site(40, &flat);
    let found = book.nearest(site.axis, false, &flat);
    assert_eq!(found.index, 40);
  }

  #[test]
  fn r611_far_from_every_ring_point_nothing_is_fitted() {
    let book = SiteBook::new(21);
    let none = |_: i32, _: i32| -> i32 { panic!("none is fitted here") };
    for nether in [false, true] {
      let found = book.within((0, 0), nether, 16, &none);
      assert_eq!(found, SiteLookup::Nothing, "nether {nether}");
    }
  }

  #[test]
  fn r611_a_site_in_reach_is_named_only_when_it_is_fitted() {
    let book = SiteBook::new(22);
    let (x, z) = book.ring_in(33, false);
    // Beyond the shift of 96 and the plan's 37 cells, within reach.
    let at = (x + 200, z);
    let none = |_: i32, _: i32| -> i32 { panic!("nobody may wait") };
    assert_eq!(book.within(at, false, 256, &none), SiteLookup::Unfitted);
    let site = book.nearest(at, false, &flat);
    assert_eq!(site.index, 33);
    assert_eq!(
      book.within(at, false, 256, &none),
      SiteLookup::Nearest(site)
    );
  }

  #[test]
  fn r611_a_site_that_may_hold_the_place_is_fitted_at_once() {
    let book = SiteBook::new(23);
    let at = book.ring_in(50, false);
    let found = book.within(at, false, 256, &flat);
    assert_eq!(found, SiteLookup::Nearest(book.site(50, &flat)));
  }

  #[test]
  fn r529_a_chunk_on_the_axis_meets_its_site_and_no_other() {
    let book = SiteBook::new(14);
    let site = book.site(60, &flat);
    let chunk = ChunkPos::new(
      site.axis.0.div_euclid(16),
      site.axis.1.div_euclid(16),
    );
    let met: Vec<u32> = book
      .meeting(chunk, false, &flat)
      .iter()
      .map(|s| s.index)
      .collect();
    assert_eq!(met, vec![60]);
  }

  #[test]
  fn r529_a_far_chunk_meets_no_site() {
    let book = SiteBook::new(15);
    let met = book.meeting(ChunkPos::new(0, 0), false, &flat);
    assert!(met.is_empty());
  }
}
