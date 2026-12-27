//! How a villager chooses its bed, job site and bell by the way that leads
//! there, and how the choice of the player counts (villager document, 16.7;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Activity, BedPart, BlockKind, Job, PlaceKind, Profession, PropertyKey,
  PLACE_RANGE,
};
use haiku_core::{BlockPos, Direction, EntityId};
use haiku_player::Body;
use haiku_world::World;

use super::village_places::{
  ring_loaded, LOOK_PACE, SHUN_TICKS, UNSURE_TICKS,
};
use super::village_rest::sleeps_in;
use super::village_shelter::{bed_is_exposed, keeps_indoors};
use super::village_ways::place_goal;
use super::villagers::living_villager;
use super::EntityStore;
use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::mob_tick_context::MobTickContext;
use crate::purpose::Purpose;
use crate::reach::Reach;
use crate::reservation::Reservation;
use crate::route::Route;
use crate::stand::feet_cell;
use crate::villager::wanted_site::WantedSite;
use crate::villager::Villager;
use crate::walk_scene::WalkScene;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most places among which one search looks for the nearest (APPROX).
/// They are those nearest in a straight line.
const CANDIDATES: usize = 32;

/// Ticks after which a villager looks again that could not search now
/// (APPROX).
const LOOK_AGAIN: u64 = 5;

/// How near a villager stands to a place that the player sets, to have the
/// first claim on it, in cells (16.7).
const BESIDE: i64 = 4;

/// Ticks for which it has the first claim (16.7).
const FIRST_CLAIM: u64 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Looks for the places that the villager `id` lacks and claims the one
  /// that is nearest to walk to, a job site for the time being (villager
  /// document, 16.7: "Nearest means nearest to walk ... A place is claimed
  /// only if a route leads there and back"). It looks every 40 ticks, for
  /// all kinds in one search, and claims one place in a look.
  ///
  /// During the rest period it looks for a bed only: when it has none, or
  /// has failed to reach its own (16.7, "No bed in reach at night"), which
  /// it gives up for the other one. While it stays indoors it looks for
  /// nothing (`keeps_indoors`; 16.8).
  ///
  /// APPROX: "and back" follows from the steps. All of them but drops lead
  /// back, and a drop is on the way only if its landing is no trap (16.2).
  pub(super) fn seek_places(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    child: bool,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    // The first looks of a village that loads at once are spread out.
    let first = now + u64::from(id.0) % LOOK_PACE;
    let due = *villager.day.look_at.get_or_insert(first);
    if now < due {
      return;
    }
    let in_the_air = !body.on_ground && !body.in_water;
    if in_the_air || !villager.day.walk.may_search(now) {
      // That costs a comparison in each tick, and no list is made.
      return;
    }
    villager.day.look_at = Some(now + LOOK_PACE);
    let activity = self.activity_of(villager, child, body, ctx.world);
    let night = activity == Activity::Rest;
    if keeps_indoors(villager, night, now) {
      return;
    }
    if !night {
      self.give_way(id, villager, ctx.world);
    }
    let spots = self.free_places(id, villager, (child, night), body, ctx);
    if spots.is_empty() {
      return;
    }
    let goals: Vec<Goal> = spots
      .iter()
      .map(|&(at, kind)| place_goal(ctx.world, at, kind))
      .collect();
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let walk = &mut villager.day.walk;
    let purpose = Purpose::Claimed;
    let answer = walk.reach_nearest(id, &goals, purpose, body, &mut scene);
    let pause = match answer {
      None => {
        villager.day.look_at = Some(now + LOOK_AGAIN);
        return;
      }
      Some((Some(which), Reach::Route(route))) => {
        let found = (spots[which], goals[which]);
        self.settle_on(id, villager, found, route, night, ctx);
        return;
      }
      Some((_, Reach::Closed)) => SHUN_TICKS,
      Some(_) => UNSURE_TICKS,
    };
    for (at, _) in spots {
      villager.day.shun(at, now, pause);
    }
  }

  /// The places that the villager `id` lacks and may claim, the nearest in
  /// a straight line first, at most 32. `marks` tells whether it is a child,
  /// and whether it is night.
  fn free_places(
    &self,
    id: EntityId,
    villager: &Villager,
    marks: (bool, bool),
    body: &Body,
    ctx: &MobTickContext<'_>,
  ) -> Vec<(BlockPos, PlaceKind)> {
    let now = ctx.world.game_time;
    let (child, night) = marks;
    let (held, job) = (villager.places, villager.job());
    let bed = match held.bed {
      Some(at) => night && villager.day.shuns(at, now),
      None => true,
    };
    let bell = held.bell.is_none() && !night;
    let site = !night && lacks_site(villager, child);
    if !(bed || bell || site) {
      return Vec::new();
    }
    let rivals = if site && job == Job::Unemployed {
      self.workers_without_site()
    } else {
      Vec::new()
    };
    let near = ctx.world.places_near(feet_cell(body.pos), PLACE_RANGE);
    let free = |&(at, kind): &(BlockPos, PlaceKind)| {
      let wished = match kind {
        PlaceKind::Bed => bed && !sleeps_in(ctx.player, at),
        PlaceKind::Bell => bell,
        PlaceKind::JobSite(profession) => {
          site
            && job.may_take(profession)
            && !is_wanted_by(&rivals, at, profession)
        }
      };
      wished
        && self.claims.has_room(at, kind.room())
        && !villager.day.shuns(at, now)
        && ring_loaded(ctx.world, at.chunk())
        && self.may_claim(id, at, now)
    };
    near.into_iter().filter(free).take(CANDIDATES).collect()
  }

  /// Claims the place `found.0`, whose goal is `found.1`, for the villager
  /// `id`, to which `route` leads. It sets out at once for a job site, and
  /// at `night` for a bed, but in a thunderstorm for none under the open sky
  /// (16.8).
  fn settle_on(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    found: ((BlockPos, PlaceKind), Goal),
    route: Route,
    night: bool,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    let ((at, kind), goal) = found;
    if let (PlaceKind::Bed, Some(old)) = (kind, villager.places.bed) {
      self.give_up_place(id, villager, old);
    }
    self.claim(id, at, kind);
    let held = &mut villager.places;
    let sets_out = match kind {
      PlaceKind::Bed => {
        held.bed = Some(at);
        let exposed =
          villager.day.storm && bed_is_exposed(villager, ctx.world);
        night && now >= villager.day.awake_until && !exposed
      }
      PlaceKind::Bell => {
        held.bell = Some(at);
        false
      }
      PlaceKind::JobSite(_) => {
        held.wanted = Some(WantedSite { at, since: now });
        true
      }
    };
    villager.hear_of_way(goal, Way::Open(route.length()), now);
    if sets_out {
      villager.day.rest(now);
      let mut scene = WalkScene {
        world: &mut *ctx.world,
        desk: &mut self.desk,
        crowd: &mut self.crowd,
        doors: &self.doors,
        census: &self.census,
      };
      let errand = Errand::to(goal);
      villager.day.walk.set_out(id, errand, route, &mut scene);
    }
  }

  /// The player has placed the block at `pos`. When it is a bed or a job
  /// site, the villagers within 4 cells that could use it have the first
  /// claim on it for 100 ticks, and look for it at once (villager document,
  /// 16.7, "The player's choice counts"; R577). Does nothing with the switch
  /// "Smarter villagers" off, or before the first tick of the store.
  pub fn note_block_placed(&mut self, pos: BlockPos, w: &World) {
    if !self.desk.is_careful() {
      return;
    }
    let Some((at, kind)) = placed_place(w, pos) else {
      return;
    };
    let now = w.game_time;
    let mut near: Vec<(i64, EntityId)> = Vec::new();
    for entity in self.entities.values_mut() {
      let gap = feet_cell(entity.body.pos).distance_sq(at);
      if gap > BESIDE * BESIDE || !could_use(entity, kind) {
        continue;
      }
      near.push((gap, entity.id));
      let EntityKind::Mob(mob) = &mut entity.kind else {
        continue;
      };
      let villager = mob.villager.as_deref_mut().expect("it is a villager");
      villager.day.look_at = Some(now);
    }
    near.sort_unstable();
    self
      .reservations
      .retain(|old| old.until > now && old.at != at);
    if !near.is_empty() {
      self.reservations.push(Reservation {
        at,
        kind,
        order: near.into_iter().map(|(_, id)| id).collect(),
        until: now + FIRST_CLAIM,
      });
    }
  }

  /// Whether the villager `id` may claim the place at `at` at the time
  /// `now`: nobody has a claim before it. Those that have it come one after
  /// the other, as long as they can use the place and have not found that no
  /// way leads there.
  pub(super) fn may_claim(
    &self,
    id: EntityId,
    at: BlockPos,
    now: u64,
  ) -> bool {
    let kept = self
      .reservations
      .iter()
      .find(|one| one.at == at && now < one.until);
    let Some(kept) = kept else {
      return true;
    };
    let before = kept.order.iter().take_while(|&&one| one != id);
    !before
      .filter_map(|one| self.entities.get(one))
      .any(|entity| {
        let villager = living_villager(entity);
        could_use(entity, kept.kind)
          && villager.is_some_and(|one| !one.day.shuns(at, now))
      })
  }

  /// The profession and the cell of each adult villager that has a
  /// profession, no job site, and is on its way to none. An unemployed one
  /// leaves the sites within 48 cells of them to them (5.2, marked (V)
  /// there), as `site_is_wanted` has it.
  fn workers_without_site(&self) -> Vec<(Profession, BlockPos)> {
    self
      .entities
      .values()
      .filter_map(|entity| {
        let villager = living_villager(entity)?;
        let profession = villager.job().profession()?;
        let short = lacks_site(villager, is_child(entity));
        let cell = BlockPos::containing(entity.body.pos);
        short.then_some((profession, cell))
      })
      .collect()
  }
}

/// Whether the villager, which is a `child` or not, could take a job site:
/// it is grown and no nitwit, holds none, and is on its way to none (5.1).
fn lacks_site(villager: &Villager, child: bool) -> bool {
  let held = villager.places;
  !child
    && villager.job() != Job::Nitwit
    && held.site.is_none()
    && held.wanted.is_none()
}

/// Whether `entity` is a baby.
fn is_child(entity: &Entity) -> bool {
  matches!(&entity.kind, EntityKind::Mob(mob) if mob.is_baby())
}

/// Whether `entity` is a living villager that has no place of `kind` and
/// could claim one.
fn could_use(entity: &Entity, kind: PlaceKind) -> bool {
  living_villager(entity).is_some_and(|villager| match kind {
    PlaceKind::Bed => villager.places.bed.is_none(),
    PlaceKind::Bell => villager.places.bell.is_none(),
    PlaceKind::JobSite(profession) => {
      lacks_site(villager, is_child(entity))
        && villager.job().may_take(profession)
    }
  })
}

/// Whether one of the workers `rivals` has the `profession` of the job site
/// at `at` and is within 48 cells of it.
fn is_wanted_by(
  rivals: &[(Profession, BlockPos)],
  at: BlockPos,
  profession: Profession,
) -> bool {
  let reach = i64::from(PLACE_RANGE) * i64::from(PLACE_RANGE);
  rivals
    .iter()
    .any(|&(job, feet)| job == profession && feet.distance_sq(at) <= reach)
}

/// The bed or job site to which the block at `pos` belongs, a bed by its
/// head half. `None` for every other block, a bell included.
fn placed_place(w: &World, pos: BlockPos) -> Option<(BlockPos, PlaceKind)> {
  let blocks = &w.content().blocks;
  let s = w.block(pos)?;
  let foot = matches!(blocks.kind_of(s), BlockKind::Bed(_))
    && blocks.value(s, PropertyKey::BedPart) == Some(BedPart::Foot.index());
  let at = if foot {
    let facing = blocks
      .value(s, PropertyKey::HorizontalFacing)
      .expect("a bed faces a side");
    // A bed faces from its foot to its head.
    pos.offset(Direction::HORIZONTAL[usize::from(facing)])
  } else {
    pos
  };
  let kind = w.place_at(at)?;
  (kind != PlaceKind::Bell).then_some((at, kind))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
