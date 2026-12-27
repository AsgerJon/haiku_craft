//! The day of a villager: what the clock has it do, and where it walks for
//! that (villager document, section 7; R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Activity, PlaceKind};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_player::{Body, Player};
use haiku_world::World;

use super::village_farm::{field_errand, FARM_PACE};
use super::village_footing::FOOTING_TICKS;
use super::village_places::SHUN_TICKS;
use super::village_rest::{is_empty_bed, lie_down};
use super::village_shelter::bed_is_exposed;
use super::village_ways::bed_goal;
use super::villagers::living_villager;
use super::EntityStore;
use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::errand::Errand;
use crate::goal::{at_work, Goal};
use crate::item_entity::is_tangible;
use crate::mob_tick_context::MobTickContext;
use crate::nav_block::PX;
use crate::nav_view::NavView;
use crate::purpose::Purpose;
use crate::stand::{feet_cell, head_room, Stand};
use crate::stride::Stride;
use crate::villager::Villager;
use crate::walk::past_door;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a villager strolls in one go, in cells (APPROX).
const STROLL: i32 = 10;

/// How far from its job site it strolls during work, in cells (APPROX: "Stay
/// near the job site").
const WORK_STROLL: i32 = 8;

/// How near the bell it stands to gather, in blocks (APPROX).
const BELL_RANGE: f64 = 4.0;

/// The reach of a stroll around the bell, in cells along x and z.
const BELL_STROLL: i32 = 4;

/// How far it may miss the line on its way back to a village, in cells
/// (APPROX).
const HOMEWARD: i32 = 4;

/// Columns that are tried for the end of one stroll (APPROX).
const TRIES: u32 = 4;

/// The highest a floor may lie in its cell for a stroll to end there, in
/// pixels: a slab, and not the top of a bed or a bell (APPROX).
const FLAT_PX: i32 = 8;

/// Ticks it stands after a stroll, as the animals do (R100; APPROX).
const PAUSE: (i32, i32) = (60, 120);

/// Ticks it stands at its job site in one visit (APPROX).
const WORK_PAUSE: (i32, i32) = (100, 200);

/// Ticks it waits under a roof before it thinks again of its bed (APPROX).
pub(super) const ROOF_PAUSE: u64 = 600;

/// Ticks it stands when it could not walk anywhere (APPROX).
pub(super) const PONDER: u64 = 20;

/// Ticks for which it leaves alone the cell of somebody that it walked up to
/// and could not reach (APPROX; R575).
pub(super) const SNUB_TICKS: u64 = 200;

/// Ticks between two looks of a villager that has made way for another one
/// whether that one is past (APPROX; R577).
const YIELD_PACE: u64 = 5;

/// Ticks between two looks of a worker at its job site for a restock: the
/// rules of 10.5 say when one is due.
const RESTOCK_PACE: u64 = 20;

/// How far a villager sees another one or the player to look at, in blocks
/// (APPROX).
const COMPANY: f64 = 8.0;

/// How far a child looks for another one to chase, or a bed to jump on, in
/// blocks (APPROX).
const PLAY_RANGE: i32 = 16;

/// One time in so many a child jumps on a bed instead (APPROX).
const BED_ODDS: u32 = 4;

/// The jumps of a child on a bed (APPROX).
const HOPS: u8 = 3;

/// How near a child gets to the one it chases, in blocks (APPROX).
const CATCH: f64 = 1.5;

/// Ticks for which it lets the caught one go (APPROX).
const CATCH_PAUSE: u64 = 40;

/// Ticks after which it looks where the other has run (APPROX).
const CHASE: (i32, i32) = (20, 40);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// What a villager is to do now: what the clock says for its age. A panic
/// and a bell come before it (`EntityStore::live_villager`).
pub(super) fn activity_now(w: &World, child: bool) -> Activity {
  Activity::at(w.clock.day_time(), child)
}

/// Whether the villager wanders while the clock says `activity`: in the
/// wander period, during work when it has no profession, and during the
/// gathering when it has no bell (villager document, 7; R575).
pub(super) fn wanders(villager: &Villager, activity: Activity) -> bool {
  match activity {
    Activity::Wander => true,
    Activity::Work => villager.job().profession().is_none(),
    Activity::Gather => villager.places.bell.is_none(),
    Activity::Play | Activity::Rest => false,
  }
}

impl EntityStore {
  /// One tick of the timetable for a villager that is awake, unhurt and
  /// does not trade. Returns what its body does.
  ///
  /// A villager that stands costs arithmetic only, and one on its way reads
  /// the few cells of its next step. It chooses a new errand when it has
  /// stood long enough, and the searches for a way are shared out by the
  /// `SearchDesk`.
  ///
  /// With the switch "Smarter villagers" on it goes home in time for the
  /// night (`activity_of`), and a thunderstorm keeps it indoors (villager
  /// document, 16.8; R577).
  pub(super) fn follow_day(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    child: bool,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Stride {
    let now = ctx.world.game_time;
    let activity = self.activity_of(villager, child, body, ctx.world);
    let storm = self.is_stormy(ctx.world);
    let indoors = storm || activity == Activity::Rest;
    let old = (villager.day.activity, villager.day.storm);
    if old != (Some(activity), storm) {
      let walk = &villager.day.walk;
      let fled = walk.flees_in() && walk.state() == WalkState::Arrived;
      if indoors && fled {
        // It has run into a shelter, and that is where it stays now.
        villager.day.haven = self.haven_here(villager, body, ctx.world);
      }
      let day = &mut villager.day;
      day.activity = Some(activity);
      day.storm = storm;
      day.hops = 0;
      day.facing = None;
      day.rest(now);
    }
    if !indoors {
      villager.day.haven = None;
    }
    if activity == Activity::Work {
      work(id, villager, body, ctx.world);
    }
    // In a storm without a roof to be found it goes on with its day, and so
    // with its field (`next_errand`).
    let outdoors = !storm || now < villager.day.roofless_until;
    if activity == Activity::Work && outdoors {
      self.farm(id, villager, body, ctx);
      self.hurry_to_work(id, villager, body, ctx.world);
    }
    if self.riders.contains_key(&id) {
      // It sits in a boat (R568) and goes nowhere by itself.
      villager.day.rest(now);
      return Stride::default();
    }
    if villager.day.hops > 0 {
      return hop(villager, body);
    }
    match villager.day.walk.state() {
      WalkState::Arrived => self.arrive(villager, body, ctx),
      WalkState::Unreachable => self.give_in(id, villager, now),
      WalkState::Waiting | WalkState::Walking => {
        let chase =
          matches!(villager.day.walk.goal(), Some(Goal::Near { .. }));
        if activity == Activity::Play
          && chase
          && now >= villager.day.chase_until
        {
          villager.day.rest(now);
        }
      }
      WalkState::Standing => {}
    }
    if villager.asleep {
      return Stride::default();
    }
    self.swim_ashore(villager, body, ctx.world);
    let idle = villager.day.walk.state() == WalkState::Standing
      && villager.day.hops == 0
      && now >= villager.day.idle_until;
    if idle && self.lets_pass(villager, body, now) {
      villager.day.stay(now + YIELD_PACE);
    } else if idle {
      let errand = self.next_errand(id, activity, villager, body, ctx);
      if errand.is_none() {
        villager.day.idle_until = now + PONDER;
      }
      let chase = ticks(ctx.rng, CHASE);
      villager.day.chase_until = now + chase;
      villager.day.walk.head_for(errand);
    }
    self.step_aside(id, villager, body, ctx.world);
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let mut stride = villager.day.walk.step(id, body, &mut scene);
    if stride.toward.is_none() {
      stride.look = villager.day.facing;
    }
    stride
  }

  /// Whether an offer of the villager is locked and it has a restock left,
  /// so that it "goes to its job site before anything else" (villager
  /// document, 16.7; R577). Never with the switch "Smarter villagers" off.
  fn needs_site(&self, villager: &Villager, w: &World) -> bool {
    self.desk.is_careful()
      && villager.needs_restock(w.game_time, w.clock.day())
  }

  /// Ends the stroll or the pause of the villager `id` during its work
  /// period when it has to restock, so that it goes to its job site now
  /// (villager document, 16.7; R577). It looks every 20 ticks.
  fn hurry_to_work(
    &self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    w: &World,
  ) {
    let now = w.game_time;
    if !(now + u64::from(id.0)).is_multiple_of(RESTOCK_PACE)
      || !self.needs_site(villager, w)
    {
      return;
    }
    let day = &villager.day;
    let away = villager.places.site.is_some_and(|at| {
      !at_work(feet_cell(body.pos), at) && !day.avoids(at, now, true)
    });
    if away && !day.walk.is_bound() && day.yields.is_none() {
      villager.day.rest(now);
    }
  }

  /// The next walk of a villager that stands: where `activity` leads it. A
  /// job site that it is to claim comes before everything but the night and
  /// a thunderstorm, and what it could not reach a moment ago waits
  /// (APPROX). In a storm without a roof to be found it goes on with its day
  /// (APPROX; R577). A farmer looks for work in its field before it goes to
  /// its job site (R575), and not when it has to restock (villager document,
  /// 16.7; R577). `None` when it stays where it is.
  fn next_errand(
    &self,
    id: EntityId,
    activity: Activity,
    villager: &Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<Errand> {
    let careful = self.desk.is_careful();
    if activity == Activity::Rest {
      return night_errand(villager, ctx.world, careful);
    }
    let now = ctx.world.game_time;
    if villager.day.storm && now >= villager.day.roofless_until {
      return Some(Errand::to(Goal::Shelter));
    }
    let held = villager.places;
    let open = |at: &BlockPos| !villager.day.avoids(*at, now, careful);
    let wanted = held.wanted.map(|wanted| wanted.at).filter(open);
    if let Some(at) = wanted {
      return Some(Errand::to(Goal::AtSite(at)));
    }
    let site = held.site.filter(open);
    // The cells of the others, for a stroll by the careful rules (R577).
    let taken = careful.then(|| self.crowd.taken_from(id));
    let taken = taken.as_deref();
    let restocks = activity == Activity::Work
      && self.needs_site(villager, ctx.world);
    if activity == Activity::Work && !restocks {
      if let Some(errand) = field_errand(villager, site, body, ctx) {
        return Some(errand);
      }
    }
    if let (Activity::Work, Some(at)) = (activity, site) {
      if !at_work(feet_cell(body.pos), at) {
        return Some(Errand::to(Goal::AtSite(at)));
      }
      if restocks {
        return None;
      }
      let near = |cell: BlockPos| {
        cell.distance_sq(at) <= i64::from(WORK_STROLL * WORK_STROLL)
      };
      return stroll(body, ctx, (at, WORK_STROLL), taken, near);
    }
    let bell = held.bell.filter(open);
    if let (Activity::Gather, Some(at), true) = (activity, bell, careful) {
      let own = self.gather_errand(id, villager, at, body, ctx);
      return own.or_else(|| self.wander(villager, body, taken, ctx));
    }
    if let (Activity::Gather, Some(at)) = (activity, bell) {
      if (at.center() - body.pos).length() > BELL_RANGE + 1.0 {
        let reach = BELL_RANGE;
        return Some(Errand::to(Goal::Near { at, reach }));
      }
      let near = |cell: BlockPos| {
        cell != at
          && cell.distance_sq(at) <= i64::from(BELL_STROLL * BELL_STROLL)
      };
      return stroll(body, ctx, (at, BELL_STROLL), taken, near);
    }
    if activity == Activity::Play {
      if let Some(errand) = self.game(body, ctx) {
        return Some(errand);
      }
    }
    self.wander(villager, body, taken, ctx)
  }

  /// A walk around the village: a stroll that ends in it, and in none of the
  /// cells `taken` (`stroll`). Outside every village it leads toward the
  /// nearest place of its own, or else toward the nearest place that anybody
  /// holds (villager document, 5.5).
  fn wander(
    &self,
    villager: &Villager,
    body: &Body,
    taken: Option<&[BlockPos]>,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<Errand> {
    let cell = feet_cell(body.pos);
    if self.is_village(cell) {
      let inside = |at: BlockPos| self.is_village(at);
      return stroll(body, ctx, (cell, STROLL), taken, inside);
    }
    let held = villager.places;
    let own = [held.bed, held.site, held.bell]
      .into_iter()
      .flatten()
      .min_by_key(|at| at.distance_sq(cell));
    match own.or_else(|| self.nearest_claimed_place(cell)) {
      Some(home) => {
        let ahead = (toward(cell, home), HOMEWARD);
        stroll(body, ctx, ahead, taken, |_| true)
      }
      // There is no village, so it walks where it likes.
      None => stroll(body, ctx, (cell, STROLL), taken, |_| true),
    }
  }

  /// The game of a child: it jumps on the nearest empty bed, whoever holds
  /// it, or runs after the nearest other child. `None` when it has neither.
  fn game(
    &self,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<Errand> {
    if ctx.rng.below(BED_ODDS) == 0 {
      let cell = feet_cell(body.pos);
      let near = ctx.world.places_near(cell, PLAY_RANGE);
      let bed = near.into_iter().find(|&(at, kind)| {
        kind == PlaceKind::Bed && is_empty_bed(ctx.world, at)
      });
      if let Some((at, _)) = bed {
        return Some(Errand::stroll(at));
      }
    }
    let other = self
      .entities
      .values()
      .filter(|entity| is_villager(entity, true))
      .map(|entity| entity.body.pos)
      .filter(|at| (*at - body.pos).length() <= f64::from(PLAY_RANGE))
      .min_by(|a, b| nearer(body.pos, *a, *b))?;
    let goal = Goal::Near {
      at: feet_cell(other),
      reach: CATCH,
    };
    Some(Errand {
      goal,
      purpose: Purpose::Stroll,
    })
  }

  /// What a villager does where it has arrived: it lies down, begins to
  /// jump on the bed, or stands for a while and looks at who is near.
  fn arrive(
    &mut self,
    villager: &mut Villager,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    let goal = villager
      .day
      .walk
      .goal()
      .expect("a walk that arrived had a goal");
    if let Some(at) = goal.place() {
      villager.day.settle(at);
    }
    villager.day.flops = 0;
    let playing = villager.day.activity == Some(Activity::Play);
    let pause = match goal {
      Goal::Beside { head, .. } => {
        lie_down(villager, head, body, ctx);
        PONDER
      }
      Goal::Shelter => {
        villager.day.haven = self.haven_here(villager, body, ctx.world);
        ROOF_PAUSE
      }
      Goal::AtSite(_) => ticks(ctx.rng, WORK_PAUSE),
      Goal::Near { .. } if playing => CATCH_PAUSE,
      Goal::Cell(at) => {
        let bed = ctx.world.place_at(at) == Some(PlaceKind::Bed);
        villager.day.hops = if playing && bed { HOPS } else { 0 };
        ticks(ctx.rng, PAUSE)
      }
      Goal::Near { .. } => ticks(ctx.rng, PAUSE),
      // Time for one work at the crop, then it looks for the next (R575).
      Goal::AtCrop(_) => FARM_PACE,
      Goal::Ordinary => ticks(ctx.rng, PAUSE),
      // Out of the water it goes on at once, and out of the way of another
      // one it looks at once whether that one is past (R577).
      Goal::Bank | Goal::Aside => 0,
      Goal::Gather { .. } => ticks(ctx.rng, PAUSE),
    };
    if matches!(goal, Goal::AtSite(_) | Goal::AtCrop(_)) {
      villager.day.stay(now + pause);
    } else {
      villager.day.rest(now + pause);
    }
    villager.day.facing = match goal {
      Goal::AtCrop(at) => Some(at.center()),
      _ => self.company(body.pos, ctx.player),
    };
  }

  /// What a villager does that could not get where it wanted: it stands for
  /// a moment and does something else. A place that it holds and has failed
  /// to reach for 1,200 ticks it gives up (villager document, 5.4), and
  /// leaves alone for as long again (APPROX). A job site that it only wants
  /// has a time of its own (5.2). With the switch "Smarter villagers" on,
  /// `set_aside` has the rules (R577).
  pub(super) fn give_in(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    now: u64,
  ) {
    let goal = villager
      .day
      .walk
      .goal()
      .expect("a walk that failed had a goal");
    if self.desk.is_careful() {
      self.set_aside(id, villager, goal, now);
      return;
    }
    let place = match goal {
      Goal::Cell(_) => None,
      _ => goal.place(),
    };
    let held = villager.places;
    let wanted = held.wanted.map(|wanted| wanted.at);
    let mine = [held.bed, held.site, held.bell, wanted];
    if let Some(at) = place.filter(|at| mine.contains(&Some(*at))) {
      if villager.day.fail(at, now) && wanted != Some(at) {
        self.give_up_place(id, villager, at);
        villager.day.shun(at, now, SHUN_TICKS);
      }
    }
    if let Goal::Near { at, .. } = goal {
      if !mine.contains(&Some(at)) {
        // Whoever stands there cannot be reached (R575).
        villager.day.shun(at, now, SNUB_TICKS);
      }
    }
    if matches!(goal, Goal::Bank | Goal::Ordinary) {
      villager.day.footing_from = now + FOOTING_TICKS;
    }
    let pause = if goal == Goal::Shelter {
      ROOF_PAUSE
    } else {
      PONDER
    };
    villager.day.rest(now + pause);
  }

  /// The feet of the nearest other villager, or of the player, within
  /// `COMPANY` blocks of `from`: whom a standing villager looks at (7,
  /// Wander).
  fn company(&self, from: Vec3, player: &Player) -> Option<Vec3> {
    let user = is_tangible(player).then_some(player.body.pos);
    self
      .entities
      .values()
      .filter(|e| is_villager(e, false) || is_villager(e, true))
      .map(|entity| entity.body.pos)
      .chain(user)
      .filter(|at| (*at - from).length() <= COMPANY)
      .min_by(|a, b| nearer(from, *a, *b))
  }

  /// Closes the doors that the villager opened and has walked through, once
  /// nobody stands in the doorway (villager document, 4.2).
  pub(super) fn shut_doors(
    &self,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let feet = body.pos;
    let player = ctx.player.body.aabb();
    villager.day.walk.shut_doors(ctx.world, |door| {
      // The doorway is two cells high, and `door` may be either of them.
      let doorway = Aabb::of_body(door.center(), 1.0, 1.0)
        .offset(Vec3::new(0.0, -0.5, 0.0))
        .inflate(0.0, 1.0, 0.0);
      past_door(feet, door)
        && !player.intersects(&doorway)
        && self.boxes_in(doorway).is_empty()
    });
  }
}

/// The walk of the rest period (villager document, 7, Rest): `home_errand`.
/// `None` while it is still awake after waking early.
fn night_errand(
  villager: &Villager,
  w: &World,
  careful: bool,
) -> Option<Errand> {
  let rested = w.game_time >= villager.day.awake_until;
  rested.then(|| home_errand(villager, w, careful))
}

/// The walk of a villager into a house: to its bed, or under a roof when it
/// has none or could not reach it a moment ago (villager document, 7, Rest,
/// and 13.2: "preferably their own").
///
/// By the `careful` rules it tries its bed three times before it looks for a
/// shelter (16.5, rule 3), and it leaves the shelter that it is in for no
/// bed (16.8: "it does not leave its shelter"; R577). In a thunderstorm it
/// goes to no bed under the open sky.
///
/// APPROX: "waits inside a house" is the nearest cell with a roof by the
/// plain rules, and by the careful ones where there is no shelter.
pub(super) fn home_errand(
  villager: &Villager,
  w: &World,
  careful: bool,
) -> Errand {
  let now = w.game_time;
  let day = &villager.day;
  let exposed = day.storm && bed_is_exposed(villager, w);
  let stays = careful && (day.haven.is_some() || exposed);
  let bed = villager.places.bed.filter(|_| !stays);
  let goal = match bed.filter(|at| !day.avoids(*at, now, careful)) {
    Some(head) => bed_goal(w, head),
    None => Goal::Shelter,
  };
  Errand::to(goal)
}

/// Restocks the offers of a villager that works: its job site is one of the
/// cells around its feet or under them (villager document, 7 and 10.5).
fn work(id: EntityId, villager: &mut Villager, body: &Body, w: &World) {
  let Some(site) = villager.places.site else {
    return;
  };
  let now = w.game_time;
  if !(now + u64::from(id.0)).is_multiple_of(RESTOCK_PACE)
    || !at_work(feet_cell(body.pos), site)
  {
    return;
  }
  if villager.restock(now, w.clock.day()) {
    villager.day.unsaved = true;
  }
}

/// One tick of a child that jumps on a bed.
fn hop(villager: &mut Villager, body: &Body) -> Stride {
  if !body.on_ground {
    return Stride::default();
  }
  villager.day.hops -= 1;
  Stride {
    toward: Some(body.pos),
    jump: true,
    ..Stride::default()
  }
}

/// A stroll to a random cell at most `around.1` cells along x and along z
/// from the cell `around.0` that `allowed` takes, or `None` when no such
/// cell is found. By the careful rules it ends in none of the cells `taken`,
/// which are those of the others, and in no no-stop cell (villager document,
/// 16.3 and 16.6; R577). By the plain ones `taken` is `None`.
fn stroll(
  body: &Body,
  ctx: &mut MobTickContext<'_>,
  around: (BlockPos, i32),
  taken: Option<&[BlockPos]>,
  allowed: impl Fn(BlockPos) -> bool,
) -> Option<Errand> {
  let own = feet_cell(body.pos);
  let head = head_room(body.params.height);
  let (centre, spread) = around;
  let view = NavView::new(ctx.world);
  for _ in 0..TRIES {
    let dx = ctx.rng.range_i32(-spread, spread);
    let dz = ctx.rng.range_i32(-spread, spread);
    let Some(stand) = Stand::near(&view, centre.add(dx, 0, dz), head) else {
      continue;
    };
    let flat = stand.floor - stand.cell.y * PX <= FLAT_PX;
    let fit = flat && stand.cell != own && allowed(stand.cell);
    let free = taken.is_none_or(|taken| {
      !taken.contains(&stand.cell) && !stand.is_no_stop(&view)
    });
    if fit && free {
      return Some(Errand::stroll(stand.cell));
    }
  }
  None
}

/// The cell `STROLL` cells from `from` on the straight way to `to`, at the
/// height of `from`, or the column of `to` when that is nearer.
fn toward(from: BlockPos, to: BlockPos) -> BlockPos {
  let dx = f64::from(to.x - from.x);
  let dz = f64::from(to.z - from.z);
  let share = (f64::from(STROLL) / dx.hypot(dz).max(1.0)).min(1.0);
  let part = |d: f64| (d * share).round() as i32;
  from.add(part(dx), 0, part(dz))
}

/// Whether `entity` is a living villager, a child or an adult as `child`
/// says.
fn is_villager(entity: &Entity, child: bool) -> bool {
  let EntityKind::Mob(mob) = &entity.kind else {
    return false;
  };
  living_villager(entity).is_some() && mob.is_baby() == child
}

/// The order of `a` and `b` by their distance from `from`.
fn nearer(from: Vec3, a: Vec3, b: Vec3) -> std::cmp::Ordering {
  (a - from).length().total_cmp(&(b - from).length())
}

/// A random number of ticks from `range.0` to `range.1`.
fn ticks(rng: &mut Rng, range: (i32, i32)) -> u64 {
  u64::from(rng.range_i32(range.0, range.1).unsigned_abs())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::entity_store::village_rest::bed_foot;
  use crate::mob::Mob;
  use crate::spawn_reason::SpawnReason;
  use haiku_content::{
    BedPart, BlockKind, BlockStateId, Content, DyeColor, Job, MobKind,
    Profession, PropertyKey, RockKind, WoodType,
  };
  use haiku_core::{ChunkPos, DimensionHeights, Direction};
  use haiku_items::OfferState;
  use haiku_player::GameMode;
  use haiku_world::{Chunk, SetBlockFlags};

  /// The bed of the tests: its head half, with the foot half to the east.
  pub(crate) const BED: BlockPos = BlockPos::new(3, 64, 12);

  /// A plain of 5 by 5 chunks around the origin under an open sky, with
  /// its stone floor's top at y 64. A villager claims a place only with two
  /// chunks around that of the place loaded.
  pub(crate) fn field() -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = c.blocks.default_state(rock);
    for cx in -2..=2 {
      for cz in -2..=2 {
        let at = ChunkPos::new(cx, cz);
        let mut chunk = Chunk::new(at, DimensionHeights::OVERWORLD);
        for lx in 0..16 {
          for lz in 0..16 {
            chunk.set_raw(lx, 62, lz, stone, c);
            chunk.set_raw(lx, 63, lz, stone, c);
          }
        }
        w.insert_chunk(chunk);
      }
    }
    w
  }

  /// The field with its clock at `time`, a player in its far corner, and an
  /// empty store.
  pub(crate) fn scene(time: u64) -> (World, Player, EntityStore) {
    let c = Content::get();
    let mut world = field();
    world.clock.set(time);
    let corner = Vec3::new(46.5, 64.0, 46.5);
    let player = Player::new(corner, GameMode::Survival, c);
    (world, player, EntityStore::new(c))
  }

  /// Runs `n` ticks of the clock and of every chunk of the field.
  pub(crate) fn live(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    rng: &mut Rng,
    n: u32,
  ) {
    let chunks = world.chunk_positions();
    for _ in 0..n {
      world.tick_clock();
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut *player,
        ticking: &chunks,
        live: &chunks,
        rng: &mut *rng,
      };
      store.tick(&mut ctx);
    }
  }

  /// Writes the state `s` into the cell `at`, with no other work.
  pub(crate) fn set(w: &mut World, at: BlockPos, s: BlockStateId) {
    w.set_block(at, s, SetBlockFlags::RAW).expect("loaded");
  }

  /// Writes the default state of `kind` into the cell `at`.
  pub(crate) fn put(w: &mut World, at: BlockPos, kind: BlockKind) {
    let s = w.content().blocks.default_state(kind);
    set(w, at, s);
  }

  /// Sets a red bed with its head half at `head` and its foot to the east.
  pub(crate) fn put_bed(w: &mut World, head: BlockPos) {
    let blocks = &Content::get().blocks;
    let west = Direction::HORIZONTAL
      .iter()
      .position(|&side| side == Direction::West)
      .expect("west is a side") as u8;
    let bed = blocks.default_state(BlockKind::Bed(DyeColor::Red));
    let bed =
      blocks.with_value(bed, PropertyKey::HorizontalFacing, west);
    for (at, part) in
      [(head, BedPart::Head), (head.add(1, 0, 0), BedPart::Foot)]
    {
      let half = blocks.with_value(bed, PropertyKey::BedPart, part.index());
      set(w, at, half);
    }
    assert_eq!(bed_foot(w, head), Some(head.add(1, 0, 0)));
  }

  /// A wall two stones high around `middle`, two cells away from it.
  pub(crate) fn wall_in(w: &mut World, middle: BlockPos) {
    for dx in -2_i32..=2 {
      for dz in -2_i32..=2 {
        if dx.abs().max(dz.abs()) == 2 {
          for dy in 0..2 {
            let at = middle.add(dx, dy, dz);
            put(w, at, BlockKind::Rock(RockKind::Stone));
          }
        }
      }
    }
  }

  /// Summons a villager with its feet at (`x`, 64, `z`).
  pub(crate) fn settler(
    store: &mut EntityStore,
    world: &World,
    x: f64,
    z: f64,
  ) -> EntityId {
    let feet = Vec3::new(x, 64.0, z);
    let why = SpawnReason::Command;
    store
      .summon(MobKind::Villager, feet, why, world, &mut Rng::new(11))
      .expect("the spot is free")
  }

  /// The creature `id` for writing.
  pub(crate) fn mob(store: &mut EntityStore, id: EntityId) -> &mut Mob {
    store.mob_mut(id).expect("the villager is in the store")
  }

  /// The villager's state of `id`.
  pub(crate) fn state(store: &EntityStore, id: EntityId) -> &Villager {
    match store.get(id).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => mob.villager().expect("a villager"),
      _ => panic!("the villager is in the store"),
    }
  }

  /// Where the feet of `id` are.
  pub(crate) fn feet(store: &EntityStore, id: EntityId) -> Vec3 {
    store.get(id).expect("in the store").body.pos
  }

  /// What the offers of `id` want and give, without their counters.
  fn wares(store: &EntityStore, id: EntityId) -> Vec<String> {
    let list = state(store, id).trades().expect("it has a job");
    let ware = |offer: &OfferState| {
      format!("{:?} {:?} {:?}", offer.wants(), offer.also(), offer.gives())
    };
    list.offers().iter().map(ware).collect()
  }

  /// The profession of a librarian.
  const LIBRARIAN: Job = Job::Profession(Profession::Librarian);

  #[test]
  fn r574_test_1_an_unemployed_villager_becomes_a_librarian() {
    // Villager document 14.1, test 1: a free lectern 10 cells away.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let lectern = BlockPos::new(12, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 2.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    let wanted = state(&store, id).places().wanted.map(|site| site.at);
    assert_eq!(wanted, Some(lectern), "claimed for the time being");
    assert_eq!(state(&store, id).job(), Job::Unemployed, "on its way");
    let place = PlaceKind::JobSite(Profession::Librarian);
    assert!(!store.has_room_at(lectern, place), "nobody else can claim it");
    store.take_dirty_chunks();
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    let villager = state(&store, id);
    assert_eq!(villager.job(), LIBRARIAN);
    assert_eq!(villager.places().site, Some(lectern));
    assert_eq!(villager.places().wanted, None);
    assert_eq!(villager.trades().map(|list| list.offers().len()), Some(2));
    let home = ChunkPos::new(0, 0);
    assert!(store.take_dirty_chunks().contains(&home), "it is saved");
  }

  #[test]
  fn r574_test_2_a_new_lectern_brings_new_offers_before_the_first_trade() {
    // Villager document 14.1, test 2, ten times over. Every other time the
    // new lectern stands there before the villager could look, which must
    // not give the old offers back.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let lectern = BlockPos::new(12, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 9.5, 8.5);
    let mut seen = [Vec::new(), Vec::new()];
    for round in 0..20 {
      live(&mut store, &mut world, &mut player, &mut rng, 200);
      assert_eq!(state(&store, id).job(), LIBRARIAN, "round {round}");
      let list = state(&store, id).trades().expect("a librarian trades");
      assert_eq!((list.level(), list.offers().len()), (1, 2));
      assert!(!list.has_traded());
      seen[round % 2].push(wares(&store, id));
      put(&mut world, lectern, BlockKind::Air);
      if round % 2 == 0 {
        live(&mut store, &mut world, &mut player, &mut rng, 5);
        assert_eq!(state(&store, id).job(), Job::Unemployed);
        assert_eq!(state(&store, id).trades(), None);
      }
      put(&mut world, lectern, BlockKind::Lectern);
    }
    for (rounds, name) in seen.iter().zip(["after a while", "at once"]) {
      let first = &rounds[0];
      let differ = rounds.iter().any(|offers| offers != first);
      assert!(differ, "ten draws are not all alike: replaced {name}");
    }
  }

  #[test]
  fn r574_test_3_a_villager_that_traded_keeps_its_job_and_its_offers() {
    // Villager document 14.1, test 3.
    use haiku_items::{PlayerInventory, TradeTerms};
    let c = Content::get();
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let lectern = BlockPos::new(12, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 9.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    let mut list = state(&store, id).trades().cloned().expect("a job");
    let home = state(&store, id).land().expect("it is settled");
    let terms = TradeTerms::new(home, world.rules.trade_switches());
    let mut inv = PlayerInventory::new();
    for stack in list.offers()[0].payment(&terms, c) {
      assert!(inv.insert(stack, c).is_none(), "the payment fits");
    }
    list
      .trade(0, &terms, &mut inv, c, &mut rng)
      .expect("the price is held");
    assert!(store.end_trade(id, list, 2, world.game_time));
    let before = wares(&store, id);
    put(&mut world, lectern, BlockKind::Air);
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert_eq!(state(&store, id).job(), LIBRARIAN);
    assert_eq!(state(&store, id).places().site, None);
    assert_eq!(wares(&store, id), before);
    let other = BlockPos::new(4, 64, 12);
    put(&mut world, other, BlockKind::Lectern);
    // It may have strolled far off meanwhile.
    live(&mut store, &mut world, &mut player, &mut rng, 900);
    assert_eq!(state(&store, id).places().site, Some(other));
    assert_eq!(state(&store, id).job(), LIBRARIAN);
    assert_eq!(wares(&store, id), before);
    // It works there, so the used offer is restocked (10.5).
    let list = state(&store, id).trades().expect("a librarian trades");
    assert!(list.offers().iter().all(|offer| offer.uses() == 0));
  }

  #[test]
  fn r574_test_6_an_employed_villager_follows_the_clock_for_a_day() {
    // Villager document 14.1, test 6: "Job site from tick 2,000, bell from
    // 9,000, bed from 12,000." With the switch "Smarter villagers" on it
    // goes to bed earlier (16.12), which has a test of its own
    // (`village_night_tests.rs`; R577).
    let (mut world, mut player, mut store) = scene(0);
    world.rules.smarter_villagers = false;
    let mut rng = Rng::new(5);
    let lectern = BlockPos::new(3, 64, 3);
    let bell = BlockPos::new(12, 64, 12);
    put(&mut world, lectern, BlockKind::Lectern);
    put(&mut world, bell, BlockKind::Bell);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let mut visits = 0;
    let mut worked = false;
    for tick in 1..=24_020_u64 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let villager = state(&store, id);
      let at = feet(&store, id);
      let asleep = villager.is_asleep();
      let gap = |place: BlockPos| (place.center() - at).length();
      if tick == 2_000 {
        assert_eq!(villager.job(), LIBRARIAN);
        assert_eq!(villager.places().bed, Some(BED));
        assert_eq!(villager.places().bell, Some(bell));
      }
      if (2_000..9_000).contains(&tick) {
        let works = at_work(feet_cell(at), lectern);
        visits += u32::from(works && !worked);
        worked = works;
        assert!(tick < 2_500 || gap(lectern) < 12.0, "at {at:?}, {tick}");
      }
      if (9_500..11_000).contains(&tick) {
        assert!(gap(bell) < 7.0, "at {at:?}, tick {tick}");
      }
      if (10..12_000).contains(&tick) || tick > 24_010 {
        assert!(!asleep, "asleep at tick {tick}");
      }
      if (12_500..24_010).contains(&tick) {
        assert!(asleep, "awake at {at:?}, tick {tick}");
        assert!(!is_empty_bed(&world, BED));
      }
    }
    assert!(visits >= 3, "{visits} visits to the job site");
    assert!(is_empty_bed(&world, BED));
    let slept = state(&store, id).last_slept;
    assert_eq!(slept, Some(24_010), "it woke in this tick");
  }

  /// Lets a villager walk to a lectern in a room of stone, whose one door
  /// stands in the west wall and faces `facing`. It has to get in, and to
  /// open the door and close it again (villager document, 4.2).
  fn enter_by_a_door(facing: u8) {
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let stone = BlockKind::Rock(RockKind::Stone);
    let blocks = &Content::get().blocks;
    for x in 6..=12 {
      for z in 5..=11 {
        if x == 6 || x == 12 || z == 5 || z == 11 {
          for y in 64..=65 {
            put(&mut world, BlockPos::new(x, y, z), stone);
          }
        }
        put(&mut world, BlockPos::new(x, 66, z), stone);
      }
    }
    let door = BlockPos::new(6, 64, 8);
    let oak = blocks.default_state(BlockKind::WoodDoor(WoodType::Oak));
    let shut =
      blocks.with_value(oak, PropertyKey::HorizontalFacing, facing);
    for (at, half) in [(door, 0), (door.add(0, 1, 0), 1)] {
      let s = blocks.with_value(shut, PropertyKey::DoubleBlockHalf, half);
      set(&mut world, at, s);
    }
    let lectern = BlockPos::new(10, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 2.5, 8.5);
    let (mut opened, mut closed) = (false, false);
    for _ in 0..600 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let s = world.block(door).expect("loaded");
      let open = blocks.value(s, PropertyKey::Open) == Some(1);
      closed = closed || (opened && !open);
      opened = opened || open;
    }
    let job = state(&store, id).job();
    assert_eq!(job, LIBRARIAN, "it got in, facing {facing}");
    assert!(opened && closed, "opened and closed, facing {facing}");
  }

  #[test]
  fn r574_a_villager_opens_a_door_on_its_way_and_closes_it() {
    // A door that faces west has its closed panel at the east side, away
    // from the villager.
    enter_by_a_door(3);
  }

  #[test]
  fn r574_a_villager_enters_by_a_door_with_its_panel_on_the_near_side() {
    // A door set from outside faces inward, east here, and has its closed
    // panel at the outer side (R372).
    enter_by_a_door(1);
  }

  #[test]
  fn r574_a_customer_makes_the_villager_stand_and_look_at_him() {
    // Villager document 6.3 and 16.9: no walk and no new level while the
    // trading screen is open.
    use haiku_items::{Menu, TradeTerms};
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let list = crate::villager::tests::cleric_trades();
    mob(&mut store, id).set_trades(list.clone());
    let land = state(&store, id).land().expect("it is settled");
    let terms = TradeTerms::new(land, world.rules.trade_switches());
    player.body.pos = Vec3::new(8.5, 64.0, 5.5);
    player.menu = Some(Menu::trading(id, list, terms));
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    let at = feet(&store, id);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    assert!((feet(&store, id) - at).length() < 0.01, "it stands");
    let yaw = store.get(id).expect("in the store").body.yaw;
    assert!((yaw.abs() - 180.0).abs() < 5.0, "it looks north: {yaw}");
    player.menu = None;
    live(&mut store, &mut world, &mut player, &mut rng, 600);
    assert!((feet(&store, id) - at).length() > 0.5, "it goes on");
  }

  #[test]
  fn r574_a_villager_outside_a_village_walks_back_to_one() {
    // Villager document 5.5. The village is the chunk of the bell and the
    // eight around it. The other one stands 54 cells from the bell, which
    // is too far to claim it.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let bell = BlockPos::new(8, 64, 8);
    put(&mut world, bell, BlockKind::Bell);
    let owner = settler(&mut store, &world, 8.5, 10.5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    assert_eq!(state(&store, owner).places().bell, Some(bell));
    let id = settler(&mut store, &world, -30.5, -30.5);
    assert!(!store.is_village(feet_cell(feet(&store, id))));
    live(&mut store, &mut world, &mut player, &mut rng, 1_700);
    let cell = feet_cell(feet(&store, id));
    assert!(store.is_village(cell), "it is at {cell:?}");
  }

  #[test]
  fn r574_children_chase_each_other_and_jump_on_a_bed() {
    // Villager document 7, Play.
    let (mut world, mut player, mut store) = scene(3_000);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let mut pair = Vec::new();
    for x in [5.5, 11.5] {
      let id = settler(&mut store, &world, x, 6.5);
      mob(&mut store, id).make_baby();
      pair.push(id);
    }
    let (mut caught, mut jumped) = (false, false);
    for _ in 0..2_900 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let (a, b) = (feet(&store, pair[0]), feet(&store, pair[1]));
      caught = caught || (a - b).length() < 1.7;
      for at in [a, b] {
        let over = (at - BED.center()).horizontal_length() < 0.7;
        jumped = jumped || (over && at.y > 65.2);
      }
    }
    assert!(caught, "they ran after each other");
    assert!(jumped, "one of them jumped on the bed");
  }

  #[test]
  fn r574_a_villager_without_a_bed_waits_under_a_roof() {
    // Villager document 7, Rest.
    let (mut world, mut player, mut store) = scene(12_100);
    let mut rng = Rng::new(5);
    for x in 10..=13 {
      for z in 8..=11 {
        let at = BlockPos::new(x, 67, z);
        put(&mut world, at, BlockKind::Rock(RockKind::Stone));
      }
    }
    let id = settler(&mut store, &world, 4.5, 4.5);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    let cell = feet_cell(feet(&store, id));
    let roof = (10..=13).contains(&cell.x) && (8..=11).contains(&cell.z);
    assert!(roof, "it is at {cell:?}");
    live(&mut store, &mut world, &mut player, &mut rng, 2_000);
    assert_eq!(feet_cell(feet(&store, id)), cell, "it stays there");
    assert!(!state(&store, id).is_asleep());
  }
}
