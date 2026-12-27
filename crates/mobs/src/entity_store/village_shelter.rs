//! How the evening, the night and a thunderstorm send the villagers indoors
//! (villager document, 16.8; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Instant;

use haiku_content::Activity;
use haiku_core::BlockPos;
use haiku_player::Body;
use haiku_world::{WeatherKind, World};

use super::village_day::activity_now;
use super::village_rest::bed_foot;
use super::EntityStore;
use crate::nav_view::NavView;
use crate::room::Room;
use crate::shelters::Shelters;
use crate::stand::{feet_cell, Stand};
use crate::villager::Villager;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of the day before which no villager sets out for its bed (16.8).
const DUSK: u64 = 11_000;

/// The tick of the day at which it is to be in bed (16.8): the rest period
/// begins (7).
const NIGHTFALL: u64 = 12_000;

/// Ticks that a villager needs for a cell of its way (APPROX): it walks
/// 0.137 blocks a tick.
const CELL_TICKS: u64 = 8;

/// Ticks by which it sets out earlier than its way takes, for doors, stairs
/// and others in its way (APPROX).
const MARGIN: u64 = 100;

/// Ticks for which a villager that has come into a shelter still goes to a
/// free bed elsewhere (APPROX): "If there is none, it goes to the nearest
/// shelter" (16.7), so it has to have looked for one first.
const BED_TICKS: u64 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// What the villager with the body `body` is to do now: what the clock
  /// says for its age, and with the switch "Smarter villagers" on the rest
  /// period from the time on at which it has to set out for its bed: "early
  /// enough to be in bed at tick 12,000, but not before tick 11,000"
  /// (villager document, 16.8). It costs a few comparisons.
  ///
  /// APPROX: its way is as long as the last one that it found to its bed, or
  /// as the bed is away along the axes when that is more.
  pub(super) fn activity_of(
    &self,
    villager: &Villager,
    child: bool,
    body: &Body,
    w: &World,
  ) -> Activity {
    let activity = activity_now(w, child);
    let time = w.clock.day_time();
    let evening = (DUSK..NIGHTFALL).contains(&time);
    if !evening || !self.desk.is_careful() {
      return activity;
    }
    let (day, now) = (&villager.day, w.game_time);
    let bed = villager.places.bed.filter(|&at| !day.shuns(at, now));
    let Some(bed) = bed else {
      return activity;
    };
    if day.activity == Some(Activity::Rest) {
      // It has set out, and the way gets shorter.
      return Activity::Rest;
    }
    let known = match day.way_to(bed).map(|access| access.way) {
      Some(Way::Open(cells)) => cells as u64,
      Some(Way::Shut | Way::Unsure) | None => 0,
    };
    let cells = known.max(cells_between(feet_cell(body.pos), bed));
    if time + cells * CELL_TICKS + MARGIN < NIGHTFALL {
      activity
    } else {
      Activity::Rest
    }
  }

  /// Whether a villager that lies in its bed sleeps on, as far as the clock
  /// tells: during the rest period, and with the switch on in the evening
  /// before it, for those that went to bed early (villager document, 7 and
  /// 16.8).
  pub(super) fn is_bedtime(&self, child: bool, w: &World) -> bool {
    let early = self.desk.is_careful() && w.clock.day_time() >= DUSK;
    early || activity_now(w, child) == Activity::Rest
  }

  /// Whether a thunderstorm keeps the villagers indoors: "In a thunderstorm
  /// every villager goes to a shelter and stays there" (villager document,
  /// 16.8). Never with the switch "Smarter villagers" off, and none under a
  /// sky without weather, as in the Nether.
  pub(super) fn is_stormy(&self, w: &World) -> bool {
    self.desk.is_careful()
      && w.dimension.has_skylight
      && w.weather.kind() == WeatherKind::Thunder
  }

  /// Since when the villager with the body `body` is in a shelter that it is
  /// not to leave, when it has just come under a roof. `None` under a mere
  /// roof, and in the house in which its own bed stands, since it is free to
  /// go to bed there. The look belongs to the search that has brought it
  /// there and takes no turn of its own.
  pub(super) fn haven_here(
    &mut self,
    villager: &Villager,
    body: &Body,
    w: &World,
  ) -> Option<u64> {
    if !self.desk.is_careful() {
      return None;
    }
    let began = Instant::now();
    let view = NavView::new(w);
    let stand = Stand::of_body(&view, body)?;
    let rules = self.desk.rules(body.params.height);
    let mut shelters = Shelters::new(&view, rules, &self.doors, Vec::new());
    let room = shelters.room_at(stand);
    let bed = villager.places.bed;
    let halves = [bed, bed.and_then(|head| bed_foot(w, head))];
    let home = halves
      .into_iter()
      .flatten()
      .any(|half| shelters.borders(half));
    let looked = shelters.looked();
    self.desk.spend(looked, began.elapsed());
    let since = villager.day.haven.or(Some(w.game_time));
    since.filter(|_| room == Room::Safe && !home)
  }
}

/// Whether the bed of the villager stands under the open sky, which is no
/// place for a thunderstorm (villager document, 16.8; R577).
///
/// APPROX: for a while after it has found no roof anywhere, that bed is as
/// good as any other place.
pub(super) fn bed_is_exposed(villager: &Villager, w: &World) -> bool {
  let bed = villager.places.bed;
  w.game_time >= villager.day.roofless_until
    && bed.is_some_and(|bed| w.can_see_sky(bed.add(0, 1, 0)))
}

/// Whether the villager stays in where it is and takes no place elsewhere
/// at the time `now` (villager document, 16.8; R577): at `night` in its
/// shelter, once it has looked for a free bed, and by day while a
/// thunderstorm keeps it indoors.
pub(super) fn keeps_indoors(
  villager: &Villager,
  night: bool,
  now: u64,
) -> bool {
  let day = &villager.day;
  if night {
    day.haven.is_some_and(|since| now >= since + BED_TICKS)
  } else {
    day.storm && now >= day.roofless_until
  }
}

/// The least number of cells that a way from `a` to `b` has.
fn cells_between(a: BlockPos, b: BlockPos) -> u64 {
  let along = |from: i32, to: i32| u64::from(from.abs_diff(to));
  along(a.x, b.x) + along(a.z, b.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
