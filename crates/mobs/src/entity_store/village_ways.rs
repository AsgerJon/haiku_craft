//! Whether the villagers can still get to their places, and what they do
//! when a plan has failed (villager document, 16.5; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Activity, PlaceKind};
use haiku_core::{BlockPos, EntityId};
use haiku_player::Body;
use haiku_world::World;

use super::village_day::{PONDER, ROOF_PAUSE, SNUB_TICKS};
use super::village_footing::FOOTING_TICKS;
use super::village_places::SHUN_TICKS;
use super::village_rest::bed_foot;
use super::EntityStore;
use crate::errand::Errand;
use crate::goal::{at_work, Goal};
use crate::mob_tick_context::MobTickContext;
use crate::stand::feet_cell;
use crate::villager::commute::Commute;
use crate::villager::Villager;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a goal is set aside after three failed plans (16.5, rule
/// 3).
pub(super) const ASIDE_TICKS: u64 = 600;

/// Ticks between two looks of a villager for a way to one of its places,
/// beside the walks that it makes anyway (APPROX).
const ASK_PACE: u64 = 200;

/// The same for one that is stranded, or that has reason to doubt (APPROX).
const TROUBLED_PACE: u64 = 100;

/// Ticks after which it asks again when no turn to search was left (APPROX).
const ASK_AGAIN: u64 = 5;

/// How old an answer is before it asks for a new one, in ticks (APPROX). It
/// has to know of a way within the last 1,200 ticks (16.5).
const STALE: u64 = 1_000;

/// The same for one that is stranded, or that has reason to doubt (APPROX).
const DOUBTFUL: u64 = 100;

/// The walks in a row that have to fail before it doubts that it can still
/// reach its places (APPROX).
const FLOPS: u8 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// The end of the tick of the villager `id`: it takes note of what its
  /// searches have told about its places, looks for a way to one of them
  /// when it has not for a while, and shows or ends the sign of being
  /// stranded (16.5). With the switch "Smarter villagers" off it only takes
  /// a sign down that still shows.
  ///
  /// The document asks for no search of its own. APPROX: a villager makes
  /// one in 200 ticks at the most, for the place about which it knows least,
  /// and only when its last answer is 1,000 ticks old.
  pub(super) fn mind_ways(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    if !self.desk.is_careful() {
      // Nothing else ends a sign that shows when the switch goes off.
      if villager.sign_since.take().is_some() {
        villager.day.unsaved = true;
      }
      return;
    }
    let now = ctx.world.game_time;
    if self.riders.contains_key(&id) {
      villager.be_carried();
      return;
    }
    if villager.asleep {
      villager.be_at_home(now);
      return;
    }
    self.ask_a_way(id, villager, body, ctx);
    if let Some((goal, way)) = villager.day.walk.take_news() {
      note_commute(villager, body, goal, way);
      villager.hear_of_way(goal, way, now);
    }
    villager.day.hold_anchors();
    villager.mind_sign(now);
  }

  /// Looks for a way to the place about which the villager `id` has an open
  /// question, when it is time for that and it stands for a while anyway. It
  /// goes nowhere for that, and a tick without a question costs a few
  /// comparisons.
  fn ask_a_way(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    if villager.day.ask_at == 0 {
      // The first questions of a village that loads at once are spread out.
      villager.day.ask_at = now + 1 + u64::from(id.0) % ASK_PACE;
    }
    let day = &villager.day;
    let rests = now >= day.ask_at
      && day.walk.state() == WalkState::Standing
      && day.idle_until > now
      && day.walk.may_search(now);
    if !rests {
      return;
    }
    let troubled = villager.is_stranded() || day.flops >= FLOPS;
    let pace = if troubled { TROUBLED_PACE } else { ASK_PACE };
    let question = open_question(villager, body, ctx.world);
    let day = &mut villager.day;
    let Some(goal) = question else {
      day.ask_at = now + pace;
      return;
    };
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let answer = day.walk.reach(id, Errand::to(goal), body, &mut scene);
    day.ask_at = now + if answer.is_some() { pace } else { ASK_AGAIN };
  }

  /// What a villager does whose plan has failed, by the rules of the switch
  /// "Smarter villagers": it stands for a moment and tries again, and after
  /// the third failure in a row it sets the goal aside for 600 ticks and
  /// does something else (16.5, rule 3). A place of its own that it has
  /// failed to reach for 1,200 ticks it gives up (5.4).
  ///
  /// A job site that it only wants it gives up as soon as no way is found
  /// (16.7), and as one that it holds when it was stuck. APPROX: one that is
  /// stranded gives up nothing, since a block can free it for 24,000 ticks.
  /// Without a shelter or a roof it stays where it is for a while, but in a
  /// thunderstorm it goes on with its day meanwhile, and at night to its
  /// bed if it can (16.8).
  pub(super) fn set_aside(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    goal: Goal,
    now: u64,
  ) {
    let stuck = villager.day.walk.was_stuck();
    let strolls = villager.day.walk.is_stroll();
    let held = villager.places;
    let wanted = held.wanted.map(|wanted| wanted.at);
    let mine = [held.bed, held.site, held.bell, wanted];
    let day = &mut villager.day;
    day.flops = day.flops.saturating_add(1);
    if day.flops >= FLOPS {
      day.ask_at = day.ask_at.min(now);
    }
    match goal {
      Goal::Bank | Goal::Ordinary => {
        day.footing_from = now + FOOTING_TICKS;
      }
      Goal::Gather { cell, .. } => day.shun(cell, now, SNUB_TICKS),
      Goal::Near { at, .. } if !mine.contains(&Some(at)) => {
        // Whoever stands there cannot be reached (R575).
        day.shun(at, now, SNUB_TICKS);
      }
      _ => {}
    }
    let place = match goal {
      Goal::Cell(_) => None,
      // It only wanted to change its place there.
      Goal::Gather { .. } if strolls => None,
      _ => goal.place(),
    };
    if let Some(at) = place.filter(|at| mine.contains(&Some(*at))) {
      let asides = villager.day.miss(at);
      if asides {
        villager.day.shun(at, now, ASIDE_TICKS);
      }
      if wanted == Some(at) {
        if asides || !stuck {
          self.give_up_place(id, villager, at);
        }
      } else if villager.day.fail(at, now) && !villager.is_stranded() {
        self.give_up_place(id, villager, at);
        villager.day.shun(at, now, SHUN_TICKS);
      }
    }
    let day = &mut villager.day;
    let mut pause = PONDER;
    if goal == Goal::Shelter {
      day.roofless_until = now + ROOF_PAUSE;
      let by_day =
        day.activity.is_some_and(|activity| activity != Activity::Rest);
      let to_bed = day.haven.is_none()
        && held.bed.is_some_and(|at| !day.shuns(at, now));
      if !(day.storm && (by_day || to_bed)) {
        pause = ROOF_PAUSE;
      }
    }
    day.rest(now + pause);
  }
}

/// Where a villager has to stand to use the place of `kind` at `at` (5.3,
/// 7 and 16.6).
pub(super) fn place_goal(w: &World, at: BlockPos, kind: PlaceKind) -> Goal {
  match kind {
    PlaceKind::Bed => bed_goal(w, at),
    PlaceKind::JobSite(_) => Goal::AtSite(at),
    PlaceKind::Bell => Goal::at_bell(at),
  }
}

/// Where it has to stand to lie down in the bed with its head half at
/// `head`. When the bed is gone, which it sees when it comes near, or its
/// chunk is not loaded, that is the cell itself, and that no way leads there
/// counts as a failure.
pub(super) fn bed_goal(w: &World, head: BlockPos) -> Goal {
  match bed_foot(w, head) {
    Some(foot) => Goal::Beside { head, foot },
    None => Goal::Near {
      at: head,
      reach: 1.0,
    },
  }
}

/// The place to which the villager looks for a way next, `None` when it
/// knows enough: the one about which it has asked longest ago, or never. At
/// its job site that is its bed as long as it does not know how far apart
/// the two are, which the swap of beds needs (16.7).
fn open_question(
  villager: &Villager,
  body: &Body,
  w: &World,
) -> Option<Goal> {
  let now = w.game_time;
  let (held, day) = (villager.places, &villager.day);
  if let (Some(bed), Some(site)) = (held.bed, held.site) {
    let known = day.commute.is_some_and(|c| (c.bed, c.site) == (bed, site));
    let closed = day
      .way_to(bed)
      .is_some_and(|access| !matches!(access.way, Way::Open(_)));
    if !known && !closed && at_work(feet_cell(body.pos), site) {
      return Some(bed_goal(w, bed));
    }
  }
  let goals = [
    held.bed.map(|at| bed_goal(w, at)),
    held.site.map(Goal::AtSite),
    held.bell.map(Goal::at_bell),
  ];
  let asked = |goal: &Goal| {
    let access = goal.place().and_then(|at| day.way_to(at));
    access.map(|access| access.asked)
  };
  let goal = goals.into_iter().flatten().min_by_key(asked)?;
  let troubled = villager.is_stranded() || day.flops >= FLOPS;
  let age = if troubled { DOUBTFUL } else { STALE };
  let due =
    asked(&goal).is_none_or(|last| now.saturating_sub(last) >= age);
  due.then_some(goal)
}

/// Notes how far it is from the job site of the villager to its bed, when
/// it has looked for the way to `goal` from there (16.7).
fn note_commute(
  villager: &mut Villager,
  body: &Body,
  goal: Goal,
  way: Way,
) {
  let held = villager.places;
  let (Some(bed), Some(site)) = (held.bed, held.site) else {
    return;
  };
  let home = goal.place() == Some(bed);
  let works = at_work(feet_cell(body.pos), site);
  if let (true, true, Way::Open(cells)) = (home, works, way) {
    villager.day.commute = Some(Commute { bed, site, cells });
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
