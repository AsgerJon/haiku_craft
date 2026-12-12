//! StrongholdWatch: which stronghold or sanctuary the player is in, at
//! the cost of one lookup per chunk crossed (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_gen::{Generator, PlanPart, StrongholdPlan, StrongholdSite};
use haiku_mobs::NoSpawnZones;

use crate::stronghold_place::StrongholdPlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from a plan's bounds, in cells on the ground plane, the watch
/// keeps the plan and its no-spawn zones ready.
///
/// APPROX: the design gives no figure. A hostile appears at most 128
/// cells from the player (Spec 3.1) and a reinforcement at most 40 from
/// a zombie that is itself within the live chunks, 192 cells at the
/// default simulation distance; 256 covers both with a margin.
pub(crate) const ZONE_REACH: i32 = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The session's knowledge of the stronghold near the player (R532).
///
/// The sites of a world lie more than 1,000 cells apart, so only the
/// site nearest to the player can matter. The watch asks the generator
/// for it only when the player's chunk, dimension or trip count changes,
/// and keeps the plan and the no-spawn zones of a site that lies within
/// `ZONE_REACH` of the player. Each tick it only compares the player's
/// cell with the cell of the last tick and, when it moved, looks for the
/// named box that holds the new cell.
#[derive(Debug, Default)]
pub struct StrongholdWatch {
  /// The chunk, dimension and trip count of the last site lookup.
  key: Option<(u64, DimensionId, ChunkPos)>,
  /// The site that lies near the player, with its plan.
  near: Option<(StrongholdSite, Arc<StrongholdPlan>)>,
  /// The no-spawn zones of the near plan.
  zones: NoSpawnZones,
  /// The cell of the last place lookup.
  cell: Option<BlockPos>,
  /// The place of that cell, `None` outside the plan.
  place: Option<StrongholdPlace>,
  /// Site lookups made so far, for the cost figures.
  lookups: u64,
  /// Place lookups made so far, for the cost figures.
  place_lookups: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdWatch {
  /// A watch that has seen nothing yet.
  pub fn new() -> StrongholdWatch {
    StrongholdWatch::default()
  }

  /// Brings the watch up to the player's cell `feet` in `dimension`,
  /// the `travels`th trip of the session. Returns whether the no-spawn
  /// zones changed, so that the caller hands them to the entity store.
  ///
  /// Only a new chunk, dimension or trip count asks the generator; the
  /// End has no stronghold and no sanctuary.
  pub fn refresh(
    &mut self,
    generator: &Generator,
    dimension: DimensionId,
    travels: u64,
    feet: BlockPos,
  ) -> bool {
    let key = (travels, dimension, feet.chunk());
    let mut zones_changed = false;
    if self.key != Some(key) {
      let new_trip = self.key.is_none_or(|(t, _, _)| t != travels);
      self.key = Some(key);
      self.cell = None;
      self.lookups += 1;
      self.near = StrongholdWatch::find_near(generator, dimension, feet);
      let zones = match &self.near {
        Some((_, plan)) => StrongholdWatch::zones_of(plan),
        None => NoSpawnZones::none(),
      };
      // A trip replaces the entity store, so its zones are handed over
      // again even when they are the same.
      zones_changed = new_trip || zones != self.zones;
      self.zones = zones;
    }
    if self.cell != Some(feet) {
      self.cell = Some(feet);
      self.place_lookups += 1;
      self.place = self
        .near
        .as_ref()
        .and_then(|(_, plan)| StrongholdWatch::place_of(plan, feet));
    }
    zones_changed
  }

  /// The nearest site and its plan when the site lies within
  /// `ZONE_REACH` of `feet` on the ground plane.
  fn find_near(
    generator: &Generator,
    dimension: DimensionId,
    feet: BlockPos,
  ) -> Option<(StrongholdSite, Arc<StrongholdPlan>)> {
    let nether = match dimension {
      DimensionId::Overworld => false,
      DimensionId::Nether => true,
      DimensionId::End => return None,
    };
    let site = if nether {
      generator.sanctuary_site_nearest(feet.x, feet.z)
    } else {
      generator.stronghold_site_nearest(feet.x, feet.z)
    };
    let bounds = if nether {
      site.sanctuary_bounds()
    } else {
      site.bounds()
    };
    let reach = bounds.expand(ZONE_REACH);
    let in_plane = reach.lo[0] <= feet.x
      && feet.x <= reach.hi[0]
      && reach.lo[2] <= feet.z
      && feet.z <= reach.hi[2];
    if !in_plane {
      return None;
    }
    let plan = if nether {
      generator.sanctuary_plan(&site)
    } else {
      generator.stronghold_plan(&site)
    };
    Some((site, plan))
  }

  /// The no-spawn zones of a plan (stronghold design 10.1, 11.4).
  ///
  /// For a stronghold: the whole underground box with its perimeter, so
  /// every room, arena and stair, and the Gatehouse and the plaza with
  /// the cells above it. For a sanctuary: its inside, its staging area
  /// and the dais of the End portal. A hostile that a spawner of the
  /// ring outside the sanctuary makes is not natural spawning and is not
  /// touched.
  pub fn zones_of(plan: &StrongholdPlan) -> NoSpawnZones {
    let parts: &[PlanPart] = if plan.is_sanctuary() {
      &[
        PlanPart::Sanctuary,
        PlanPart::SanctuaryStaging,
        PlanPart::EndDais,
      ]
    } else {
      &[PlanPart::Gatehouse, PlanPart::Plaza, PlanPart::PlazaClear]
    };
    let mut boxes = Vec::new();
    if !plan.is_sanctuary() {
      let under = plan.site().underground_box();
      boxes.push((under.lo, under.hi));
    }
    for part in parts {
      for b in plan.boxes_of(*part) {
        boxes.push((b.area.lo, b.area.hi));
      }
    }
    NoSpawnZones::from_boxes(boxes)
  }

  /// The smallest named box of `plan` that holds `cell`, or `None` when
  /// the plan has no box there. The whole underground box counts only
  /// when no other box holds the cell.
  pub fn place_of(
    plan: &StrongholdPlan,
    cell: BlockPos,
  ) -> Option<StrongholdPlace> {
    let mut best: Option<(i64, &haiku_gen::PlanBox)> = None;
    for b in plan.boxes() {
      if !b.area.contains(cell) {
        continue;
      }
      // The whole structure ranks after every room.
      let size = if b.part == PlanPart::Underground {
        i64::MAX
      } else {
        b.area.volume()
      };
      if best.is_none_or(|(s, _)| size < s) {
        best = Some((size, b));
      }
    }
    best.map(|(_, b)| StrongholdPlace {
      part: b.part,
      level: b.level,
      slot: b.slot,
      area: b.area,
    })
  }

  /// The site the player is inside, with its plan: the underground
  /// structure, the Gatehouse and the plaza in the Overworld, the
  /// sanctuary in the Nether. `None` anywhere else.
  pub fn inside(&self) -> Option<(&StrongholdSite, &Arc<StrongholdPlan>)> {
    let cell = self.cell?;
    let (site, plan) = self.near.as_ref()?;
    plan.bounds().contains(cell).then_some((site, plan))
  }

  /// The site that lies within reach of the player, inside it or not.
  pub fn near(&self) -> Option<&StrongholdSite> {
    self.near.as_ref().map(|(site, _)| site)
  }

  /// The site and plan that lie within reach of the player, inside them
  /// or not (R534). The block pass follows this, so that the wards, the
  /// gates and the lamps are right before the player gets there.
  pub fn near_plan(
    &self,
  ) -> Option<(&StrongholdSite, &Arc<StrongholdPlan>)> {
    self.near.as_ref().map(|(site, plan)| (site, plan))
  }

  /// The named box the player stands in, or `None` outside every plan.
  pub fn place(&self) -> Option<StrongholdPlace> {
    self.place
  }

  /// The no-spawn zones of the plan near the player.
  pub fn zones(&self) -> NoSpawnZones {
    self.zones.clone()
  }

  /// The site lookups made so far: one per chunk, dimension or trip
  /// change.
  pub fn lookups(&self) -> u64 {
    self.lookups
  }

  /// The place lookups made so far: one per cell the player entered.
  pub fn place_lookups(&self) -> u64 {
    self.place_lookups
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
