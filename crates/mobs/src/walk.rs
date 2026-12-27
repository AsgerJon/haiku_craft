//! Walk: the errand a villager is on, and its way there (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Instant;

use haiku_content::PropertyKey;
use haiku_core::{BlockPos, EntityId, Vec3};
use haiku_player::Body;
use haiku_world::World;

use crate::crowd::Crowd;
use crate::draft::Draft;
use crate::errand::Errand;
use crate::finding::Finding;
use crate::goal::Goal;
use crate::halt::Halt;
use crate::nav_traits::NavTraits;
use crate::nav_view::NavView;
use crate::progress::Progress;
use crate::purpose::Purpose;
use crate::quest::Quest;
use crate::reach::Reach;
use crate::refuge::DREAD;
use crate::route::Route;
use crate::route_search::RouteSearch;
use crate::search_desk::SearchDesk;
use crate::seen::{eye_of, in_sight, Seen};
use crate::stand::{feet_cell, Stand};
use crate::step_kind::StepKind;
use crate::step_rules::{is_one_way, StepRules, WALK_COST};
use crate::stride::Stride;
use crate::trap_memory::TrapMemory;
use crate::villager::threat_table::reach_of;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two searches of one villager (villager document, 16.11,
/// taken over for the plain rules).
const SEARCH_PACE: u64 = 20;

/// Ticks after which a step that is not done counts as stopped (APPROX). A
/// level step takes about 8 ticks, and a climb out of the water 46. The
/// careful rules watch the whole way instead (`Progress`; R577).
const STUCK_TICKS: u64 = 100;

/// How far a body may be from the end of its step before the route is given
/// up and planned again, in blocks (APPROX): something has moved it.
const ASTRAY: f64 = 2.0;

/// How far it may be above or below the end of its step, in blocks: a drop
/// of three cells is a step.
const ASTRAY_HEIGHT: f64 = 4.0;

/// The rise that needs a jump, in blocks: the step height of a creature.
const JUMP_FROM: f64 = 0.6;

/// The most cells that a look at the landing of a drop takes (villager
/// document, 16.11; R577).
const TRAP_CELLS: usize = 512;

/// The most cells that a look for a refuge takes (APPROX; R577). In the open
/// they reach some 22 cells far.
const REFUGE_CELLS: usize = 1_024;

/// Ticks between two looks of a villager at a closed door whether it still
/// has something to fear behind it (APPROX, for the cost; R577).
const DOOR_PACE: u64 = 10;

/// Ticks for which a cell that a villager could not get into is closed for
/// its plans (villager document, 16.5, rule 2; R577).
const CLOSED_TICKS: u64 = 200;

/// Ticks for which a walker waits before another creature until it looks for
/// a way around it (APPROX; villager document, 16.6; R577).
const WAIT_TICKS: u64 = 20;

/// Ticks for which it waits for one that makes way for it (APPROX; R577).
pub(crate) const YIELD_TICKS: u64 = 200;

/// The speeds at which a body climbs down and up a ladder, in blocks a tick
/// (APPROX; R577). `Body` holds a climb up to the same 0.2.
const CLIMB: (f64, f64) = (-0.15, 0.2);

/// How far over a floor beside a ladder a body climbs to get onto it, in
/// blocks (own value; R577).
const CLIMB_OVER: f64 = 0.1;

/// The fewest steps out of a cell that is wider than a passage of one cell
/// (APPROX; villager document, 16.6; R577).
const WIDE: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The walking of one villager: an activity gives it an `Errand`
/// (`head_for`), it looks for a route and follows it (`step`), and tells
/// how that goes (`state`). Not saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Walk {
  /// Where it is to go.
  errand: Option<Errand>,
  /// How that goes.
  state: WalkState,
  /// The way, while it walks.
  route: Route,
  /// When it began the present step.
  since: u64,
  /// The tick from which it may search again.
  search_from: u64,
  /// Whether its last search was for a flight (R577).
  fled: bool,
  /// The goals to which its last search found no dry way, when no turn was
  /// left to look for one through the water (R577).
  wades: Option<Vec<Goal>>,
  /// The doors it opened or closed and has not put back: a half of each,
  /// and the value of `PropertyKey::Open` that it left.
  doors: Vec<(BlockPos, u8)>,
  /// The way it found last, while it has not looked at all drops on it
  /// (villager document, 16.2; R577).
  draft: Option<Draft>,
  /// The places of its own that it can reach, from which no drop may cut it
  /// off (villager document, 16.1; R577).
  anchors: Vec<Goal>,
  /// What it knows about the landings of drops (R577).
  traps: TrapMemory,
  /// How it gets on (villager document, 16.5; R577).
  progress: Progress,
  /// The cells that its plans leave out, each until a time (villager
  /// document, 16.5, rule 2; R577).
  closed: Vec<(BlockPos, u64)>,
  /// Whether it gave its errand up because it was stuck (R577).
  stuck: bool,
  /// What it has stopped at (villager document, 16.6; R577).
  halt: Option<Halt>,
  /// The halt that the next plan is to lead around (R577).
  detour: Option<Halt>,
  /// Whom it wants to step aside, until the store has read it (R577).
  begs: Option<EntityId>,
  /// Whom it has asked that on its present errand (R577).
  begged: Option<EntityId>,
  /// Whom it walks through, when neither of the two can make way (R577).
  passes: Option<EntityId>,
  /// When it was last in a wide place: it came into the passage in which it
  /// is after that (villager document, 16.6; R577).
  entered: u64,
  /// What its last search for a place told, until the villager has taken
  /// note of it (villager document, 16.5; R577).
  news: Option<(Goal, Way)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Walk {
  /// How the walk stands.
  pub(crate) fn state(&self) -> WalkState {
    self.state
  }

  /// The goal of its errand, if it has one.
  pub(crate) fn goal(&self) -> Option<Goal> {
    self.errand.map(|errand| errand.goal)
  }

  /// Whether its errand is a stroll, on which it does not have to arrive
  /// (R577).
  pub(crate) fn is_stroll(&self) -> bool {
    self
      .errand
      .is_some_and(|errand| errand.purpose == Purpose::Stroll)
  }

  /// Sends the villager on `errand`, or lets it stand. An errand that it is
  /// on already goes on as it is.
  pub(crate) fn head_for(&mut self, errand: Option<Errand>) {
    if self.is_under_way() && self.errand == errand {
      return;
    }
    self.errand = errand;
    self.route = Route::default();
    self.stuck = false;
    self.halt = None;
    self.detour = None;
    self.begs = None;
    self.begged = None;
    self.state = if errand.is_some() {
      WalkState::Waiting
    } else {
      WalkState::Standing
    };
  }

  /// Sends the villager on `errand` along `route`, which was found from
  /// where it stands (R577).
  pub(crate) fn set_out(
    &mut self,
    id: EntityId,
    errand: Errand,
    route: Route,
    scene: &mut WalkScene<'_>,
  ) {
    self.head_for(Some(errand));
    if scene.desk.is_careful() {
      let end = route.end().expect("a route has an end");
      scene.crowd.book(id, end.cell);
    }
    self.begin(route, scene.world.game_time);
  }

  /// Sends the villager along `route` out of the way of another one, from
  /// the game time `now` on (villager document, 16.6; R577).
  pub(crate) fn clear_off(&mut self, route: Route, now: u64) {
    self.head_for(Some(Errand {
      goal: Goal::Aside,
      purpose: Purpose::Stroll,
    }));
    self.begin(route, now);
  }

  /// Begins to walk along `route` at the game time `now`.
  fn begin(&mut self, route: Route, now: u64) {
    self.progress = Progress::begin(route.length() as f64, now);
    self.route = route;
    self.since = now;
    self.state = WalkState::Walking;
    self.halt = None;
    self.detour = None;
    self.passes = None;
  }

  /// Whether it has an errand that is neither done nor given up.
  pub(crate) fn is_under_way(&self) -> bool {
    matches!(self.state, WalkState::Waiting | WalkState::Walking)
  }

  /// Whether it is under way to a place that it holds or wants, and not on
  /// a stroll (R575).
  pub(crate) fn is_bound(&self) -> bool {
    self.is_under_way()
      && self
        .errand
        .is_some_and(|errand| errand.purpose == Purpose::Claimed)
  }

  /// Whether its errand is to run from something (R576).
  pub(crate) fn is_flight(&self) -> bool {
    self
      .errand
      .is_some_and(|errand| errand.purpose == Purpose::Flight)
  }

  /// Whether it runs into a shelter, or has run into one (villager document,
  /// 16.8; R577).
  pub(crate) fn flees_in(&self) -> bool {
    self.is_flight() && self.goal() == Some(Goal::Shelter)
  }

  /// Whether the step under way leads through deep water, into it or out of
  /// it, so that the villager swims because it wants to (R577).
  pub(crate) fn swims(&self) -> bool {
    self.state == WalkState::Walking
      && self
        .route
        .step()
        .is_some_and(|(from, to)| from.afloat || to.afloat)
  }

  /// Whether it gave its errand up because it was stuck, and not because no
  /// way was found (villager document, 16.5; R577).
  pub(crate) fn was_stuck(&self) -> bool {
    self.stuck
  }

  /// The next `most` places on its way, none when it has no way (R577).
  pub(crate) fn ahead(&self, most: usize) -> &[Stand] {
    self.route.ahead(most)
  }

  /// The cell into which the step under way leads, while it walks (R577).
  pub(crate) fn next_cell(&self) -> Option<BlockPos> {
    if self.state != WalkState::Walking {
      return None;
    }
    self.route.step().map(|(_, to)| to.cell)
  }

  /// The cell in which its way ends while it walks, and else the one in
  /// which it is, `here` (R577).
  pub(crate) fn destination(&self, here: BlockPos) -> BlockPos {
    match self.route.end() {
      Some(end) if self.state == WalkState::Walking => end.cell,
      _ => here,
    }
  }

  /// Whether one of its next two steps leads through the door with a half
  /// at `door` (R577).
  pub(crate) fn leads_through(&self, door: BlockPos) -> bool {
    self.state == WalkState::Walking
      && self
        .route
        .ahead(2)
        .iter()
        .any(|stand| same_door(stand.cell, door))
  }

  /// The one at which it has stopped, if it has (R577).
  pub(crate) fn halted_by(&self) -> Option<EntityId> {
    self.halt.map(|halt| halt.by)
  }

  /// When it was last in a wide place (R577).
  pub(crate) fn entered(&self) -> u64 {
    self.entered
  }

  /// Has the villager go on through `other`, since neither of the two has a
  /// place to make way in. APPROX: the document does not have that case, and
  /// creatures pass through each other in this game (R577).
  pub(crate) fn pass(&mut self, other: EntityId) {
    self.passes = Some(other);
  }

  /// Whom it asks to step aside, if it does (R577).
  pub(crate) fn plea(&self) -> Option<EntityId> {
    self.begs
  }

  /// Notes that its plea was heard (R577).
  pub(crate) fn drop_plea(&mut self) {
    self.begs = None;
  }

  /// What its last search for a place told, once (R577).
  pub(crate) fn take_news(&mut self) -> Option<(Goal, Way)> {
    self.news.take()
  }

  /// Sets the places from which no drop may cut the villager off (villager
  /// document, 16.1; R577). It costs nothing when they are the same.
  pub(crate) fn hold_anchors(
    &mut self,
    anchors: impl Iterator<Item = Goal> + Clone,
  ) {
    if !self.anchors.iter().copied().eq(anchors.clone()) {
      self.anchors = anchors.collect();
    }
  }

  /// Whether it may look for a way at the time `now`: its last search was
  /// long enough ago.
  pub(crate) fn may_search(&self, now: u64) -> bool {
    now >= self.search_from
  }

  /// Whether a villager that flees may look for a refuge at the time `now`:
  /// every 20 ticks, and at once when its last search was for something else
  /// (villager document, 16.8 and 16.11; R577).
  pub(crate) fn may_flee(&self, now: u64) -> bool {
    self.may_search(now) || !self.fled
  }

  /// Sends the villager `id` with the body `body` to the best refuge from
  /// `threats` (`RouteSearch::find_refuge`; villager document, 16.8; R577).
  /// The caller has a turn at the desk for that search.
  ///
  /// The way that it is on stays while the look at a drop on the new one
  /// waits for a turn, and when that drop leads into a trap (16.11). When
  /// there is no refuge at all it has no errand afterwards.
  pub(crate) fn run_to_refuge(
    &mut self,
    id: EntityId,
    body: &Body,
    threats: &[Vec3],
    scene: &mut WalkScene<'_>,
  ) {
    let now = scene.world.game_time;
    let view = NavView::new(scene.world);
    let stand = Stand::of_body(&view, body)
      .or_else(|| Stand::hanging(&view, body));
    let Some(from) = stand else {
      return;
    };
    self.search_from = now + SEARCH_PACE;
    self.fled = true;
    self.closed.retain(|&(_, until)| now < until);
    let closed: Vec<BlockPos> =
      self.closed.iter().map(|&(cell, _)| cell).collect();
    let taken = scene.crowd.taken_from(id);
    let purpose = Purpose::Flight;
    let height = body.params.height;
    let search = RouteSearch {
      view: &view,
      rules: scene.desk.rules(height).bound_for(purpose),
      // Nobody runs into deep water (APPROX).
      swims: from.afloat,
      limit: REFUGE_CELLS,
      closed: &closed,
      taken: &taken,
      traps: &self.traps,
      doors: scene.doors,
    };
    let began = Instant::now();
    let golems = &scene.census.golems;
    let (refuge, looked) = search.find_refuge(from, threats, golems);
    scene.desk.spend(looked, began.elapsed());
    let Some((goal, route)) = refuge else {
      self.head_for(None);
      return;
    };
    let goals = [goal];
    let quest = Quest {
      id,
      goals: &goals,
      purpose,
      from,
      height,
      doors: scene.doors,
    };
    let draft = Draft {
      goals: goals.to_vec(),
      which: 0,
      route,
    };
    let judged = self.judge(&quest, draft, &view, scene.desk);
    self.draft = None;
    let Some((_, Reach::Route(route))) = judged else {
      return;
    };
    let errand = Errand { goal, purpose };
    let goes_on =
      self.state == WalkState::Walking && self.errand == Some(errand);
    let progress = self.progress;
    self.set_out(id, errand, route, scene);
    if goes_on {
      // Or one that is held up would never see that it is stuck (16.5).
      self.progress = progress;
    }
  }

  /// Whether `body` can walk to the goal of `errand` from where it is, or
  /// `None` when there is no answer now (`reach_nearest`). The walk keeps
  /// note of what it finds about a place (R577).
  pub(crate) fn reach(
    &mut self,
    id: EntityId,
    errand: Errand,
    body: &Body,
    scene: &mut WalkScene<'_>,
  ) -> Option<Reach> {
    let goals = [errand.goal];
    let (_, reach) =
      self.reach_nearest(id, &goals, errand.purpose, body, scene)?;
    if errand.purpose == Purpose::Claimed {
      let way = match &reach {
        Reach::Route(route) => Way::Open(route.length()),
        Reach::Closed if self.closed.is_empty() => Way::Shut,
        Reach::Closed | Reach::Unknown => Way::Unsure,
      };
      self.news = Some((errand.goal, way));
    }
    Some(reach)
  }

  /// The way of `body` to the one of `goals` that is nearest to walk to, and
  /// the index of that one, which is `None` without a way. It goes by the
  /// rules of the tick and of `purpose`. `None` when there is no answer now:
  /// the villager searched a moment ago, it is in the air, or all turns of
  /// this tick are taken.
  ///
  /// With the switch "Smarter villagers" on, one that begins to flee does
  /// not wait for its next search: "sooner only when a new threat appears"
  /// (villager document, 16.11; R577). A search that kept out of deep water
  /// is followed by one that swims, on a turn of its own, when that may
  /// bring a much shorter way (16.3). Each drop on the way at which nobody
  /// has looked takes one more turn. While one of them leads into a trap
  /// there is no answer, and the next search leaves it out (16.2).
  ///
  /// # Panics
  ///
  /// When there is no goal at all.
  pub(crate) fn reach_nearest(
    &mut self,
    id: EntityId,
    goals: &[Goal],
    purpose: Purpose,
    body: &Body,
    scene: &mut WalkScene<'_>,
  ) -> Option<(Option<usize>, Reach)> {
    let now = scene.world.game_time;
    let careful = scene.desk.is_careful();
    let urgent = purpose == Purpose::Flight && careful;
    let early = !self.may_search(now) && (self.fled || !urgent);
    if early && self.draft.is_none() {
      return None;
    }
    let view = NavView::new(scene.world);
    let stand = Stand::of_body(&view, body);
    let from = if careful {
      stand.or_else(|| Stand::hanging(&view, body))?
    } else {
      stand?
    };
    let quest = Quest {
      id,
      goals,
      purpose,
      from,
      height: body.params.height,
      doors: scene.doors,
    };
    let kept = self.draft.take().filter(|draft| {
      draft.goals == goals && draft.route.begins_at(from)
    });
    let draft = match kept {
      Some(draft) => draft,
      None if early => return None,
      None => {
        let (which, reach) =
          self.look(&quest, &view, scene.desk, scene.crowd)?;
        match (which, reach) {
          (Some(which), Reach::Route(route)) => Draft {
            goals: goals.to_vec(),
            which,
            route,
          },
          other => return Some(other),
        }
      }
    };
    self.judge(&quest, draft, &view, scene.desk)
  }

  /// The search for the way that `quest` asks for: one that keeps out of
  /// deep water, and one that swims if that may help. `None` when no turn is
  /// left.
  fn look(
    &mut self,
    quest: &Quest<'_>,
    view: &NavView<'_>,
    desk: &mut SearchDesk,
    crowd: &Crowd,
  ) -> Option<(Option<usize>, Reach)> {
    let now = view.world().game_time;
    let (goals, purpose) = (quest.goals, quest.purpose);
    let careful = desk.is_careful();
    let flees = purpose == Purpose::Flight;
    // Whoever flees does not mind the others (APPROX; R577).
    let taken = if flees {
      Vec::new()
    } else {
      crowd.taken_from(quest.id)
    };
    // The cell of another one is no place to go to, which needs no search.
    let full = |goal: &Goal| match *goal {
      Goal::Cell(cell) | Goal::Gather { cell, .. } => taken.contains(&cell),
      _ => false,
    };
    if goals.iter().all(full) {
      return Some((None, Reach::Closed));
    }
    if !desk.admit(quest.id, flees && careful, now) {
      return None;
    }
    self.search_from = now + SEARCH_PACE;
    self.fled = flees;
    let wades = self.wades.take().is_some_and(|old| old == goals);
    self.closed.retain(|&(_, until)| now < until);
    let mut closed: Vec<BlockPos> =
      self.closed.iter().map(|&(cell, _)| cell).collect();
    if purpose == Purpose::Stroll {
      // A stroll leads around those that stand (villager document, 16.6).
      // On the way to a place it is asked first who is there.
      let still = crowd.villagers_near(quest.id, quest.from.cell, true);
      closed.extend(still);
    }
    let errand = Errand {
      goal: goals[0],
      purpose,
    };
    let search = RouteSearch {
      view,
      rules: rules_to(desk, quest.height, goals[0], purpose),
      swims: wades || quest.from.afloat || !careful,
      limit: errand.limit(),
      closed: &closed,
      taken: &taken,
      traps: &self.traps,
      doors: quest.doors,
    };
    let (which, first) = nearest(&search, quest, desk);
    // Nobody swims for a stroll (APPROX): there are other cells to go to.
    let short = which
      .is_some_and(|i| is_short(&first.reach, goals[i], quest.from));
    if !first.skirted || purpose == Purpose::Stroll || short {
      return Some((which, first.reach));
    }
    if !desk.admit(quest.id, flees && careful, now) {
      if which.is_some() {
        return Some((which, first.reach));
      }
      self.search_from = now;
      self.wades = Some(goals.to_vec());
      return None;
    }
    let search = RouteSearch {
      swims: true,
      ..search
    };
    let (other, second) = nearest(&search, quest, desk);
    Some(drier((which, first.reach), (other, second.reach)))
  }

  /// Looks at the drops on the way `draft`: each has to lead to where the
  /// villager can still get to its anchors, or back (villager document,
  /// 16.2, rule 2; R577). Without an anchor that is the cell in which it
  /// stands (16.1). `None` when one does not, and when no turn is left to
  /// look.
  fn judge(
    &mut self,
    quest: &Quest<'_>,
    draft: Draft,
    view: &NavView<'_>,
    desk: &mut SearchDesk,
  ) -> Option<(Option<usize>, Reach)> {
    let world = view.world();
    let careful = desk.is_careful();
    let drops: Vec<(Stand, Stand)> = draft
      .route
      .steps()
      .filter(|&(from, to)| careful && is_one_way(view, from, to))
      .collect();
    if !drops.is_empty() {
      let own = [Goal::Cell(quest.from.cell)];
      let anchors = if self.anchors.is_empty() {
        &own[..]
      } else {
        &self.anchors[..]
      };
      self.traps.hold(anchors);
      let rules = desk.rules(quest.height).bound_for(quest.purpose);
      let urgent = quest.purpose == Purpose::Flight;
      for (edge, landing) in drops {
        if let Some(safe) = self.traps.verdict(world, landing.cell) {
          if safe {
            continue;
          }
          return None;
        }
        if !desk.admit(quest.id, urgent, world.game_time) {
          self.draft = Some(draft);
          return None;
        }
        let search = RouteSearch {
          view,
          rules: rules.two_way(),
          swims: true,
          limit: TRAP_CELLS,
          closed: &[],
          taken: &[],
          traps: &self.traps,
          doors: &[],
        };
        let began = Instant::now();
        let (safe, looked, cells) =
          search.leads_back(edge, landing, anchors);
        desk.spend(looked, began.elapsed());
        self.traps.learn(world, cells, safe);
        if !safe {
          return None;
        }
      }
    }
    Some((Some(draft.which), Reach::Route(draft.route)))
  }

  /// One tick of the walk: looks for a route while it waits for one, and
  /// follows it. Returns what the body does.
  pub(crate) fn step(
    &mut self,
    id: EntityId,
    body: &Body,
    scene: &mut WalkScene<'_>,
  ) -> Stride {
    if self.state == WalkState::Waiting {
      let errand = self.errand.expect("a walk waits with an errand");
      match self.reach(id, errand, body, scene) {
        None => {}
        Some(Reach::Route(route)) => {
          self.set_out(id, errand, route, scene);
        }
        Some(Reach::Closed | Reach::Unknown) => self.find_none(),
      }
    }
    if self.state != WalkState::Walking {
      return Stride::default();
    }
    self.follow(id, body, scene)
  }

  /// What it does when no way was found. A plan that was to lead around
  /// somebody has shown that there is no way around him, so it goes on as
  /// before and asks him to step aside, once (villager document, 16.6;
  /// R577). Otherwise it gives in.
  fn find_none(&mut self) {
    if let Some(halt) = self.detour.take() {
      if self.begged != Some(halt.by) {
        self.closed.retain(|&(cell, _)| cell != halt.at);
        self.begs = Some(halt.by);
        self.begged = Some(halt.by);
        return;
      }
    }
    self.state = WalkState::Unreachable;
  }

  /// One tick on the route, by the steps that the rules of the tick allow.
  ///
  /// Each step is looked at again before it is taken, since a block may
  /// have changed since the search: a step that is gone has the route
  /// planned again, and a door that stands in the way, open or closed, is
  /// moved.
  ///
  /// By the careful rules it also stops before another creature (villager
  /// document, 16.6), climbs ladders (16.4), looks once more at a drop when
  /// it stands at its edge (16.2), and sees when it does not get on (16.5;
  /// R577).
  fn follow(
    &mut self,
    id: EntityId,
    body: &Body,
    scene: &mut WalkScene<'_>,
  ) -> Stride {
    let errand = self.errand.expect("a walk has an errand");
    let now = scene.world.game_time;
    let careful = scene.desk.is_careful();
    let height = body.params.height;
    let rules = rules_to(scene.desk, height, errand.goal, errand.purpose);
    let view = NavView::new(scene.world);
    let toward = loop {
      let Some(aim) = self.route.aim(&view) else {
        self.state = WalkState::Arrived;
        return Stride::default();
      };
      if !aim.met_by(body) {
        break aim.at;
      }
      self.route.advance();
      self.since = now;
      if careful && self.is_in_the_open(&view, rules) {
        self.entered = now;
      }
    };
    let away = toward - body.pos;
    let astray = away.horizontal_length() > ASTRAY
      || away.y.abs() > ASTRAY_HEIGHT;
    let (mut door, mut lift) = (None, None);
    let mut open = !astray;
    let ends = self.route.step();
    if let Some((from, to)) = ends {
      let step = rules.step_between(&view, from, to);
      let drops = step.is_some_and(|step| step.one_way) && body.on_ground;
      let sure = !drops
        || self.traps.verdict(view.world(), to.cell) == Some(true);
      open = open && step.is_some() && sure;
      door = step.and_then(|step| step.door);
      if careful {
        lift = climb_speed(&view, body, (from, to), toward);
      }
    }
    if !open {
      self.state = WalkState::Waiting;
      return Stride::default();
    }
    if let (true, Some((from, to))) = (careful, ends) {
      if let Some(by) = self.stopped_by(id, body, (from, to), scene.crowd) {
        let patient = scene.crowd.makes_way(by);
        return self.wait_for(by, (from, to), patient, now);
      }
      let left = self.route.left() as f64 + away.length();
      if self.progress.stalls(left, now) {
        self.close(to.cell, now);
        self.stuck = true;
        self.state = WalkState::Unreachable;
        return Stride::default();
      }
    } else if now.saturating_sub(self.since) > STUCK_TICKS {
      self.state = WalkState::Unreachable;
      return Stride::default();
    }
    if let Some(at) = door {
      if !(careful && self.dreads_door(at, id, body, scene)) {
        self.move_door(at, scene.world);
      }
      return Stride::default();
    }
    let stride = stride_to(body, toward);
    Stride {
      jump: stride.jump && lift.is_none(),
      lift,
      ..stride
    }
  }

  /// Whether the villager `id` with the body `body` leaves the door with a
  /// half at `door` as it is: "A villager does not open a door while a
  /// creature from 13.1 is visible within 8 cells of it, unless the villager
  /// is outside and fleeing in" (villager document, 16.4; R577). It stands
  /// before the door then, until it counts as stuck and plans another way.
  ///
  /// It looks only when such a creature is that near to the door, and then
  /// every 10 ticks.
  fn dreads_door(
    &self,
    door: BlockPos,
    id: EntityId,
    body: &Body,
    scene: &WalkScene<'_>,
  ) -> bool {
    if self.flees_in() {
      // `find_refuge` leads only from outside into a shelter.
      return false;
    }
    let middle = door.center();
    let near: Vec<&Seen> = scene
      .census
      .monsters
      .iter()
      .filter(|seen| reach_of(seen.kind).is_some())
      .filter(|seen| (seen.feet - middle).length() <= DREAD)
      .collect();
    if near.is_empty() {
      return false;
    }
    let turn = scene.world.game_time + u64::from(id.0);
    let eye = eye_of(body);
    !turn.is_multiple_of(DOOR_PACE)
      || near
        .into_iter()
        .any(|seen| in_sight(scene.world, eye, seen.eye))
  }

  /// Whether the place from which the step under way leads is wider than a
  /// passage of one cell: three or more steps lead out of it (R577).
  fn is_in_the_open(&self, view: &NavView<'_>, rules: StepRules) -> bool {
    self.route.step().is_some_and(|(here, _)| {
      let ways = rules.two_way().steps_from(view, here);
      ways.iter().flatten().count() >= WIDE
    })
  }

  /// The creature before which the villager `id` stops instead of taking
  /// the step `ends.0` to `ends.1` (villager document, 16.6: "A walking
  /// villager stops at another creature"; R577). One that is on the step
  /// already goes on.
  ///
  /// APPROX: one that flees stops for nobody.
  fn stopped_by(
    &mut self,
    id: EntityId,
    body: &Body,
    ends: (Stand, Stand),
    crowd: &Crowd,
  ) -> Option<EntityId> {
    let (from, to) = ends;
    let begun = feet_cell(body.pos) == to.cell
      || (body.pos.y - from.feet().y).abs() > JUMP_FROM;
    let by = if begun || self.is_flight() {
      None
    } else {
      crowd.in_the_way(id, to.cell)
    };
    let by = by.filter(|&by| self.passes != Some(by));
    if by.is_none() {
      self.halt = None;
    }
    by
  }

  /// One tick of a walker that stands in the middle of its cell `ends.0`
  /// because `by` is in the way. After a while it plans a way around that
  /// one, and a stroll it gives up (APPROX). When that one is making way for
  /// it, it is `patient` (villager document, 16.6; R577).
  fn wait_for(
    &mut self,
    by: EntityId,
    ends: (Stand, Stand),
    patient: bool,
    now: u64,
  ) -> Stride {
    let (from, to) = ends;
    let halt = match self.halt {
      Some(halt) if (halt.by, halt.at) == (by, to.cell) => halt,
      _ => Halt {
        by,
        at: to.cell,
        since: now,
      },
    };
    self.halt = Some(halt);
    // It has not lost its way while it waits.
    self.progress = Progress::begin(self.route.left() as f64 + 1.0, now);
    let patience = if patient { YIELD_TICKS } else { WAIT_TICKS };
    if now.saturating_sub(halt.since) >= patience {
      self.halt = None;
      if self.is_stroll() {
        self.state = WalkState::Unreachable;
      } else {
        self.close(to.cell, now);
        self.detour = Some(halt);
        self.state = WalkState::Waiting;
      }
    }
    Stride {
      toward: (!from.clings).then(|| from.feet()),
      lift: from.clings.then_some(0.0),
      ..Stride::default()
    }
  }

  /// Leaves the cell `cell` out of its plans for 200 ticks (villager
  /// document, 16.5, rule 2; R577).
  fn close(&mut self, cell: BlockPos, now: u64) {
    self.closed.retain(|&(old, _)| old != cell);
    self.closed.push((cell, now + CLOSED_TICKS));
  }

  /// Opens or closes the door with a half at `at`, and notes it for the
  /// time when the villager is through. A door that it moved twice stands
  /// again as it found it.
  ///
  /// # Panics
  ///
  /// When no door that a villager opens stands there.
  fn move_door(&mut self, at: BlockPos, world: &mut World) {
    assert!(world.use_switch(at), "a wooden or copper door takes a use");
    let left = open_value(world, at).expect("the door still stands there");
    let count = self.doors.len();
    self.doors.retain(|(door, _)| !same_door(*door, at));
    if self.doors.len() == count {
      self.doors.push((at, left));
    }
  }

  /// Puts back the doors that `clear` allows: those the villager has left,
  /// with nobody in the doorway. A door that somebody else moved meanwhile,
  /// or that is gone, is forgotten (villager document, 4.2).
  ///
  /// The door that it walks to now stays as it is: one with its panel on
  /// the near side is moved from up to 1.5 blocks away.
  pub(crate) fn shut_doors(
    &mut self,
    world: &mut World,
    clear: impl Fn(BlockPos) -> bool,
  ) {
    let ahead = match self.state {
      WalkState::Walking => self.route.step().map(|(_, to)| to.cell),
      _ => None,
    };
    self.doors.retain(|&(door, left)| {
      if open_value(world, door) != Some(left) {
        return false;
      }
      let next = ahead.is_some_and(|cell| same_door(door, cell));
      if next || !clear(door) {
        return true;
      }
      assert!(world.use_switch(door), "the door still stands there");
      false
    });
  }

  /// Whether it has moved a door and not put it back.
  pub(crate) fn owes_a_door(&self) -> bool {
    !self.doors.is_empty()
  }

  /// The doors that it has moved, a half of each and the value of
  /// `PropertyKey::Open` that it left, for somebody else to put them back
  /// (villager document, 16.4; R577).
  pub(crate) fn take_doors(&mut self) -> Vec<(BlockPos, u8)> {
    std::mem::take(&mut self.doors)
  }
}

/// The rules of the tick for the steps of a body `height` blocks high on a
/// walk to `goal` for `purpose`. No ladder leads to a shelter unless the
/// villager flees: it climbs "only to reach a claimed place, to flee, or to
/// leave a trap" (villager document, 16.4; R577). APPROX: to hide from a
/// bell is no flight.
fn rules_to(
  desk: &SearchDesk,
  height: f64,
  goal: Goal,
  purpose: Purpose,
) -> StepRules {
  let rules = desk.rules(height).bound_for(purpose);
  if goal == Goal::Shelter && purpose != Purpose::Flight {
    rules.on_foot()
  } else {
    rules
  }
}

/// One search for the nearest goal of `quest`, which goes on the account of
/// `desk`.
fn nearest(
  search: &RouteSearch<'_, '_>,
  quest: &Quest<'_>,
  desk: &mut SearchDesk,
) -> (Option<usize>, Finding) {
  let began = Instant::now();
  let (which, finding) = search.nearest(quest.from, quest.goals);
  desk.spend(finding.looked, began.elapsed());
  (which, finding)
}

/// Whether `reach` is a way from `from` to `goal` that is at most twice as
/// long as any way there could be. Then none through deep water is worth
/// looking for (villager document, 16.3; R577).
fn is_short(reach: &Reach, goal: Goal, from: Stand) -> bool {
  let least = (goal.estimate(from.cell) / WALK_COST) as usize;
  matches!(reach, Reach::Route(route) if route.length() <= 2 * least)
}

/// The way that a villager takes when it can go the way `dry` or, through
/// deep water, the way `wet`: "Avoided while a dry route of up to twice the
/// length exists" (villager document, 16.3; R577). Each comes with the index
/// of its goal.
fn drier(
  dry: (Option<usize>, Reach),
  wet: (Option<usize>, Reach),
) -> (Option<usize>, Reach) {
  let detour = match (&dry.1, &wet.1) {
    (Reach::Route(dry), Reach::Route(wet)) => {
      dry.length() > 2 * wet.length()
    }
    (Reach::Route(_), _) => false,
    _ => true,
  };
  if detour {
    wet
  } else {
    dry
  }
}

/// The speed at which `body` climbs on the step `ends.0` to `ends.1`, whose
/// end it is to come to at `toward` (villager document, 16.4; R577). `None`
/// when it is at no ladder, or needs none for the step.
///
/// A body holds on to a rung by a climb of its own: `Body` lets it fall. To
/// a floor beside the ladder it climbs a little over it and slides across,
/// and to the floor at its foot it goes down without a stop, since only a
/// body that moves down finds that it stands.
fn climb_speed(
  view: &NavView<'_>,
  body: &Body,
  ends: (Stand, Stand),
  toward: Vec3,
) -> Option<f64> {
  let (from, to) = ends;
  let cell = BlockPos::containing(body.pos);
  if !view.block(cell).has(NavTraits::LADDER) {
    return None;
  }
  let over = |stand: Stand| (stand.cell.x, stand.cell.z) == (cell.x, cell.z);
  let gap = toward.y - body.pos.y;
  let up = StepKind::between(from, to) == StepKind::Up;
  let speed = if over(to) && to.clings {
    gap
  } else if over(to) && (over(from) || !body.on_ground) {
    CLIMB.0
  } else if over(from) && !to.clings && (from.clings || up) {
    gap + CLIMB_OVER
  } else {
    return None;
  };
  Some(speed.clamp(CLIMB.0, CLIMB.1))
}

/// The stride of `body` to the point `to`, the end of a step into the next
/// column: with a jump when it is a step up, once the body touches it.
pub(crate) fn stride_to(body: &Body, to: Vec3) -> Stride {
  let climbs = to.y - body.pos.y > JUMP_FROM;
  Stride {
    toward: Some(to),
    jump: climbs && body.on_ground && body.horizontal_collision,
    ..Stride::default()
  }
}

/// The value of `PropertyKey::Open` of the wooden or copper door at `at`,
/// or `None` when none stands there or its chunk is not loaded.
pub(crate) fn open_value(world: &World, at: BlockPos) -> Option<u8> {
  let s = world.block(at)?;
  let blocks = &world.content().blocks;
  if !blocks.kind_of(s).is_hand_door() {
    return None;
  }
  blocks.value(s, PropertyKey::Open)
}

/// Whether `a` and `b` can be halves of one door, or one half. The cell of
/// the feet of a villager in a doorway is one of them.
pub(crate) fn same_door(a: BlockPos, b: BlockPos) -> bool {
  (a.x, a.z) == (b.x, b.z) && (a.y - b.y).abs() <= 1
}

/// Whether `feet` are more than a block from the middle of the doorway with
/// a half of its door at `door`, so that the door can swing.
pub(crate) fn past_door(feet: Vec3, door: BlockPos) -> bool {
  (door.center() - feet).horizontal_length() > 1.0
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::census::Census;
  use crate::stand::tests::{put, room, villager_body};
  use crate::step_rules::tests::put_door;
  use haiku_content::{BlockKind, MobKind, RockKind, WoodType};

  /// One tick of `walk` for a body that stays where it is.
  fn tick(walk: &mut Walk, body: &Body, w: &mut World) -> Stride {
    let mut desk = SearchDesk::default();
    w.game_time += 1;
    let mut scene = WalkScene {
      world: w,
      desk: &mut desk,
      crowd: &mut Crowd::default(),
      doors: &[],
      census: &Census::default(),
    };
    walk.step(EntityId(1), body, &mut scene)
  }

  /// A walk to the floor cell (`x`, 64, 3) of the test room.
  fn bound_for(x: i32) -> Walk {
    let mut walk = Walk::default();
    let goal = Goal::Cell(BlockPos::new(x, 64, 3));
    walk.head_for(Some(Errand::to(goal)));
    walk
  }

  #[test]
  fn r574_a_walk_that_makes_no_way_is_given_up() {
    let mut w = room();
    let body = villager_body(Vec3::new(2.5, 64.0, 3.5));
    let mut walk = bound_for(8);
    assert_eq!(walk.state(), WalkState::Waiting);
    for _ in 0..=STUCK_TICKS {
      let stride = tick(&mut walk, &body, &mut w);
      assert_eq!(walk.state(), WalkState::Walking);
      assert_eq!(stride.toward, Some(Vec3::new(3.5, 64.0, 3.5)));
    }
    let stride = tick(&mut walk, &body, &mut w);
    assert_eq!(walk.state(), WalkState::Unreachable);
    assert_eq!(stride, Stride::default());
  }

  #[test]
  fn r575_only_a_walk_to_a_place_binds_and_a_search_waits_its_time() {
    let mut w = room();
    let body = villager_body(Vec3::new(2.5, 64.0, 3.5));
    let mut walk = bound_for(8);
    assert!(walk.is_bound() && walk.may_search(w.game_time));
    tick(&mut walk, &body, &mut w);
    assert!(walk.is_bound(), "it is on its way");
    let next = w.game_time + SEARCH_PACE;
    assert!(!walk.may_search(next - 1) && walk.may_search(next));
    walk.head_for(Some(Errand::stroll(BlockPos::new(8, 64, 3))));
    assert_eq!(walk.state(), WalkState::Waiting);
    assert!(!walk.is_bound(), "a stroll");
    walk.head_for(None);
    assert!(!walk.is_bound());
  }

  #[test]
  fn r574_a_wall_across_the_way_has_it_planned_again() {
    let mut w = room();
    let body = villager_body(Vec3::new(2.5, 64.0, 3.5));
    let mut walk = bound_for(8);
    tick(&mut walk, &body, &mut w);
    assert_eq!(walk.state(), WalkState::Walking);
    for y in [64, 65] {
      let stone = BlockKind::Rock(RockKind::Stone);
      put(&mut w, (3, y, 3), stone);
    }
    tick(&mut walk, &body, &mut w);
    assert_eq!(walk.state(), WalkState::Waiting);
    // The next search comes 20 ticks after the first.
    for _ in 0..SEARCH_PACE {
      tick(&mut walk, &body, &mut w);
    }
    assert_eq!(walk.state(), WalkState::Walking, "around the wall");
  }

  #[test]
  fn r574_a_door_is_opened_and_put_back() {
    // The closed door faces west, so its panel is at the east side.
    let mut w = room();
    put_door(&mut w, 4, BlockKind::WoodDoor(WoodType::Oak), 3);
    let door = BlockPos::new(4, 64, 3);
    let body = villager_body(Vec3::new(4.5, 64.0, 3.5));
    let mut walk = bound_for(8);
    let stride = tick(&mut walk, &body, &mut w);
    assert_eq!(stride.toward, None, "it opens the door first");
    assert_eq!(open_value(&w, door), Some(1));
    assert!(walk.owes_a_door());
    assert!(tick(&mut walk, &body, &mut w).toward.is_some());
    walk.shut_doors(&mut w, |_| false);
    assert_eq!(open_value(&w, door), Some(1), "it is still in the way");
    walk.shut_doors(&mut w, |_| true);
    assert_eq!(open_value(&w, door), Some(0));
    assert!(!walk.owes_a_door());
  }

  #[test]
  fn r574_a_door_ahead_stays_open_until_the_walk_is_over() {
    // The closed door faces east, so its panel is at the west side, where
    // the villager comes from. It is moved from more than a block away.
    let mut w = room();
    put_door(&mut w, 4, BlockKind::WoodDoor(WoodType::Oak), 1);
    let door = BlockPos::new(4, 64, 3);
    let body = villager_body(Vec3::new(3.1, 64.0, 3.5));
    assert!(past_door(body.pos, door));
    let mut walk = bound_for(8);
    let stride = tick(&mut walk, &body, &mut w);
    assert_eq!(stride.toward, None, "it opens the door first");
    walk.shut_doors(&mut w, |_| true);
    assert_eq!(open_value(&w, door), Some(1), "it is on its way in");
    assert!(walk.owes_a_door());
    assert!(tick(&mut walk, &body, &mut w).toward.is_some());
    // It goes nowhere any more, so it leaves no open door behind.
    walk.head_for(None);
    walk.shut_doors(&mut w, |_| true);
    assert_eq!(open_value(&w, door), Some(0));
    assert!(!walk.owes_a_door());
  }

  #[test]
  fn r574_a_door_can_swing_once_the_feet_are_a_block_away() {
    let door = BlockPos::new(4, 64, 3);
    let at = |x: f64| Vec3::new(x, 64.0, 3.5);
    assert!(!past_door(at(4.5), door) && !past_door(at(5.4), door));
    assert!(past_door(at(5.6), door));
  }

  /// The room with a channel three cells deep at x 5 and 6, from the wall in
  /// the north to the row before `end`.
  fn channel(end: i32) -> World {
    let mut w = room();
    for z in 0..end {
      for x in [5, 6] {
        for y in [61, 62, 63] {
          put(&mut w, (x, y, z), BlockKind::Water);
        }
      }
    }
    w
  }

  /// What `walk` finds for a villager that stands at (2, 3) and is sent on
  /// `errand`.
  fn ask(
    walk: &mut Walk,
    errand: Errand,
    w: &mut World,
    desk: &mut SearchDesk,
  ) -> Option<Reach> {
    let body = villager_body(Vec3::new(2.5, 64.0, 3.5));
    let mut scene = WalkScene {
      world: w,
      desk,
      crowd: &mut Crowd::default(),
      doors: &[],
      census: &Census::default(),
    };
    walk.reach(EntityId(1), errand, &body, &mut scene)
  }

  /// The number of steps of the way in `reach`, `None` when there is none.
  fn steps(reach: Option<Reach>) -> Option<usize> {
    match reach {
      Some(Reach::Route(route)) => Some(route.length()),
      _ => None,
    }
  }

  /// The errand to the cell on the other side of the channel, six cells
  /// away.
  fn across() -> Errand {
    Errand::to(Goal::Cell(BlockPos::new(8, 64, 3)))
  }

  #[test]
  fn r577_a_villager_walks_around_water_up_to_twice_as_far() {
    // Villager document 16.3. Around the channel it is 12 and 14 cells.
    for (end, careful, length) in [
      (6, true, 12),
      (7, true, 6),
      (16, true, 6),
      (6, false, 6),
    ] {
      let mut w = channel(end);
      let mut desk = SearchDesk::default();
      desk.open(w.game_time, careful);
      let found = ask(&mut Walk::default(), across(), &mut w, &mut desk);
      assert_eq!(steps(found), Some(length), "to {end}, {careful}");
    }
    // On a stroll it does not swim at all.
    let mut w = channel(16);
    let mut desk = SearchDesk::default();
    desk.open(w.game_time, true);
    let stroll = Errand::stroll(BlockPos::new(8, 64, 3));
    let found = ask(&mut Walk::default(), stroll, &mut w, &mut desk);
    assert_eq!(found, Some(Reach::Closed));
  }

  #[test]
  fn r577_a_search_through_the_water_waits_for_a_turn_of_its_own() {
    // Villager document 16.11: at most 16 searches in a tick. The search
    // that swims is the 17th.
    for (end, first) in [(7, Some(14)), (16, None)] {
      let mut w = channel(end);
      let mut walk = Walk::default();
      let mut desk = SearchDesk::default();
      desk.open(w.game_time, true);
      for other in 100..115 {
        assert!(desk.admit(EntityId(other), false, w.game_time));
      }
      let found = ask(&mut walk, across(), &mut w, &mut desk);
      assert_eq!(steps(found), first, "the dry way, if there is one");
      if first.is_none() {
        w.game_time += 1;
        desk.open(w.game_time, true);
        let found = ask(&mut walk, across(), &mut w, &mut desk);
        assert_eq!(steps(found), Some(6), "in the next tick");
        w.game_time += 1;
        desk.open(w.game_time, true);
        let found = ask(&mut walk, across(), &mut w, &mut desk);
        assert_eq!(found, None, "and then it waits 20 ticks");
      }
    }
  }

  /// One tick of `walk` by the careful rules for a body that stays where it
  /// is, with nobody around.
  fn careful_tick(walk: &mut Walk, body: &Body, w: &mut World) -> Stride {
    let mut desk = SearchDesk::default();
    w.game_time += 1;
    desk.open(w.game_time, true);
    let mut scene = WalkScene {
      world: w,
      desk: &mut desk,
      crowd: &mut Crowd::default(),
      doors: &[],
      census: &Census::default(),
    };
    walk.step(EntityId(1), body, &mut scene)
  }

  #[test]
  fn r577_a_stuck_villager_plans_around_the_cell_that_stops_it() {
    // Villager document 16.5, rules 1 and 2. Nothing is to be seen in the
    // cell to the east, and still the body does not get into it.
    let mut w = room();
    let body = villager_body(Vec3::new(2.5, 64.0, 3.5));
    let errand = Some(across());
    let mut walk = Walk::default();
    walk.head_for(errand);
    let east = Some(Vec3::new(3.5, 64.0, 3.5));
    for tick in 1..=80 {
      let stride = careful_tick(&mut walk, &body, &mut w);
      assert_eq!(walk.state(), WalkState::Walking, "tick {tick}");
      assert_eq!(stride.toward, east, "tick {tick}");
    }
    let stride = careful_tick(&mut walk, &body, &mut w);
    assert_eq!(walk.state(), WalkState::Unreachable, "two checks");
    assert!(walk.was_stuck() && stride == Stride::default());
    walk.head_for(None);
    walk.head_for(errand);
    assert!(!walk.was_stuck());
    let around = careful_tick(&mut walk, &body, &mut w);
    assert_eq!(walk.state(), WalkState::Walking);
    assert!(around.toward.is_some() && around.toward != east);
    // After 200 ticks the cell is as good as any other.
    w.game_time += CLOSED_TICKS;
    walk.head_for(None);
    walk.head_for(errand);
    let stride = careful_tick(&mut walk, &body, &mut w);
    assert_eq!(stride.toward, east);
  }

  /// The room with a trench two cells deep across it at x 5 and 6, a step
  /// out of it to the east at the far end, and one to the west at the near
  /// end when it is `open`.
  fn trench(open: bool) -> World {
    let mut w = room();
    let stone = BlockKind::Rock(RockKind::Stone);
    for z in 0..16 {
      for x in [5, 6] {
        for y in [62, 63] {
          put(&mut w, (x, y, z), BlockKind::Air);
        }
        put(&mut w, (x, 61, z), stone);
      }
    }
    put(&mut w, (6, 62, 15), stone);
    if open {
      put(&mut w, (5, 62, 0), stone);
    }
    w
  }

  #[test]
  fn r577_a_drop_is_looked_at_on_a_turn_of_its_own() {
    // Villager document 16.2, rule 2, and 16.11. The search is the 16th of
    // its tick, so the look at the landing comes in the next one.
    let mut w = trench(true);
    let mut walk = Walk::default();
    let mut desk = SearchDesk::default();
    desk.open(w.game_time, true);
    for other in 100..115 {
      assert!(desk.admit(EntityId(other), false, w.game_time));
    }
    let found = ask(&mut walk, across(), &mut w, &mut desk);
    assert_eq!(found, None, "nobody has looked at the landing");
    w.game_time += 1;
    desk.open(w.game_time, true);
    let found = ask(&mut walk, across(), &mut w, &mut desk);
    let Some(Reach::Route(route)) = found else {
      panic!("the landing is no trap");
    };
    let falls = |(a, b): (Stand, Stand)| a.floor - b.floor == 32;
    assert!(route.steps().any(falls), "it drops into the trench");
    // On a stroll it goes down by the step.
    let stroll = Errand::stroll(BlockPos::new(8, 64, 3));
    let mut walk = Walk::default();
    let found = ask(&mut walk, stroll, &mut w, &mut desk);
    let Some(Reach::Route(route)) = found else {
      panic!("there is a way without a drop");
    };
    assert!(!route.steps().any(falls));
  }

  #[test]
  fn r577_a_drop_into_a_trap_is_no_way() {
    // Villager document 16.2. Out of the trench a step leads to the goal,
    // but nothing leads back to where the villager is.
    let mut w = trench(false);
    let mut walk = Walk::default();
    let mut desk = SearchDesk::default();
    desk.open(w.game_time, true);
    let found = ask(&mut walk, across(), &mut w, &mut desk);
    assert_eq!(found, None, "it looks for another way");
    w.game_time += SEARCH_PACE;
    desk.open(w.game_time, true);
    let found = ask(&mut walk, across(), &mut w, &mut desk);
    assert_eq!(found, Some(Reach::Closed), "all of it is a trap");
    assert_eq!(walk.take_news(), Some((across().goal, Way::Shut)));
    // By the plain rules it goes there.
    desk.open(w.game_time, false);
    let mut walk = Walk::default();
    let found = ask(&mut walk, across(), &mut w, &mut desk);
    assert!(steps(found).is_some());
  }

  #[test]
  fn r577_who_begins_to_flee_does_not_wait_for_its_next_search() {
    // Villager document 16.11: "sooner only when a new threat appears".
    let mut w = room();
    let flight = Errand {
      goal: Goal::Cell(BlockPos::new(8, 64, 3)),
      purpose: Purpose::Flight,
    };
    for careful in [true, false] {
      let mut walk = Walk::default();
      let mut desk = SearchDesk::default();
      desk.open(w.game_time, careful);
      assert!(ask(&mut walk, across(), &mut w, &mut desk).is_some());
      w.game_time += 1;
      desk.open(w.game_time, careful);
      let found = ask(&mut walk, flight, &mut w, &mut desk);
      assert_eq!(found.is_some(), careful);
      w.game_time += 1;
      desk.open(w.game_time, careful);
      let again = ask(&mut walk, flight, &mut w, &mut desk);
      assert_eq!(again, None, "the same threat");
    }
  }

  #[test]
  fn r577_a_door_stays_closed_while_a_zombie_is_seen_near_it() {
    // Villager document 16.4: "visible within 8 cells of it". The villager
    // looks in the ticks 9, 19 and so on.
    let mut w = room();
    let door = BlockPos::new(11, 64, 3);
    let body = villager_body(Vec3::new(10.1, 64.0, 3.5));
    let dreads = |walk: &Walk, w: &mut World, kind, z: f64, now: u64| {
      w.game_time = now;
      let feet = Vec3::new(8.5, 64.0, z);
      let census = Census {
        monsters: vec![Seen {
          id: EntityId(9),
          kind,
          feet,
          eye: feet + Vec3::new(0.0, 1.7, 0.0),
        }],
        ..Census::default()
      };
      let scene = WalkScene {
        world: w,
        desk: &mut SearchDesk::default(),
        crowd: &mut Crowd::default(),
        doors: &[],
        census: &census,
      };
      walk.dreads_door(door, EntityId(1), &body, &scene)
    };
    let mut walk = bound_for(12);
    let zombie = MobKind::Zombie;
    assert!(dreads(&walk, &mut w, zombie, 9.5, 9));
    assert!(!dreads(&walk, &mut w, zombie, 12.5, 9), "too far away");
    assert!(!dreads(&walk, &mut w, MobKind::Skeleton, 9.5, 9));
    walk.head_for(Some(Errand {
      goal: Goal::Shelter,
      purpose: Purpose::Flight,
    }));
    assert!(!dreads(&walk, &mut w, zombie, 9.5, 9), "it flees in");
    // Behind a wall nobody sees it, which the villager finds out in its next
    // look.
    let walk = bound_for(12);
    for x in 7..=11 {
      for y in 64..=66 {
        put(&mut w, (x, y, 6), BlockKind::Rock(RockKind::Stone));
      }
    }
    assert!(dreads(&walk, &mut w, zombie, 9.5, 10));
    assert!(!dreads(&walk, &mut w, zombie, 9.5, 19));
  }
}
