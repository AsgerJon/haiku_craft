//! How a villager runs from what frightens it (villager document, 13.1;
//! R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Direction, EntityId, Vec3};
use haiku_player::Body;
use haiku_world::World;

use super::EntityStore;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::mob_tick_context::MobTickContext;
use crate::nav_view::NavView;
use crate::purpose::Purpose;
use crate::stand::{feet_cell, head_room, Stand};
use crate::step_rules::StepRules;
use crate::stride::Stride;
use crate::villager::Villager;
use crate::walk::stride_to;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a villager runs in one go, in blocks (APPROX).
const LEG: f64 = 8.0;

/// The turns from the line that leads straight away from the danger, in
/// degrees, in the order in which they are tried (APPROX).
const TURNS: [f64; 5] = [0.0, 45.0, -45.0, 90.0, -90.0];

/// Ticks for which it leaves alone a cell to which no way led (APPROX).
const CLOSED_TICKS: u64 = 200;

/// How near a threat is when a villager with no other way out drops into a
/// trap, in cells (villager document, 16.2, rule 6; R577).
pub(super) const LAST_STAND: f64 = 3.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// One tick of a villager that panics. It replaces every other activity,
  /// and the timetable is read anew when it is over (villager document,
  /// 13.1). Returns what the body does: it runs.
  ///
  /// The document says only "runs away from the threat". APPROX: the
  /// villager runs to a cell about 8 blocks farther from the danger, along a
  /// way that the search finds, and chooses the next one when it is there,
  /// or when the danger has moved. While it has no way it takes the step
  /// that leads farthest from the danger (`dash`). After a harm without a
  /// place, such as a fall, it runs in a random direction.
  ///
  /// With the switch "Smarter villagers" on it runs to a refuge instead when
  /// it knows from what (`escape`; 16.8; R577).
  pub(super) fn flee(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Stride {
    let now = ctx.world.game_time;
    let day = &mut villager.day;
    day.activity = None;
    if self.riders.contains_key(&id) {
      // It sits in a boat (R568) and goes nowhere by itself.
      day.rest(now);
      return Stride::default();
    }
    let alarm = day.alarm;
    let known = alarm.flees_from().is_some() || !alarm.is_panicking();
    if known && self.desk.is_careful() {
      return self.escape(id, villager, body, ctx);
    }
    if !day.walk.is_flight() {
      day.rest(now);
    }
    if day.walk.state() == WalkState::Unreachable {
      if let Some(Goal::Cell(cell)) = day.walk.goal() {
        day.shun(cell, now, CLOSED_TICKS);
      }
    }
    let nowhere = !matches!(
      day.walk.state(),
      WalkState::Waiting | WalkState::Walking
    );
    if day.alarm.chooses(now, nowhere) {
      let errand = way_out(villager, body, ctx);
      villager.day.walk.head_for(errand);
    }
    let walk = &mut villager.day.walk;
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let stride = walk.step(id, body, &mut scene);
    let stride = if walk.state() == WalkState::Walking {
      stride
    } else {
      let rules = self.desk.rules(body.params.height);
      dash(villager.day.alarm.flees_from(), body, ctx.world, rules)
    };
    Stride {
      hurried: true,
      ..stride
    }
  }
}

/// Where a villager with the body `body` runs: to the first cell with a
/// floor that lies `LEG` blocks away on the line from the danger through the
/// villager, or on that line turned to a side. `None` when it is cornered.
fn way_out(
  villager: &Villager,
  body: &Body,
  ctx: &mut MobTickContext<'_>,
) -> Option<Errand> {
  let line = villager
    .day
    .alarm
    .flees_from()
    .map(|from| body.pos - from)
    .filter(|away| away.horizontal_length() > 0.0)
    .map_or_else(|| ctx.rng.next_f64() * TAU, |away| away.z.atan2(away.x));
  let now = ctx.world.game_time;
  let view = NavView::new(ctx.world);
  let head = head_room(body.params.height);
  TURNS.into_iter().find_map(|turn| {
    let (sin, cos) = (line + turn.to_radians()).sin_cos();
    let end = body.pos + Vec3::new(cos * LEG, 0.0, sin * LEG);
    let cell = Stand::near(&view, feet_cell(end), head)?.cell;
    let open = !villager.day.shuns(cell, now);
    open.then_some(Errand {
      goal: Goal::Cell(cell),
      purpose: Purpose::Flight,
    })
  })
}

/// The step that takes a villager with the body `body` farthest from the
/// point `from`, without a search. It goes by the `rules` of every step, so
/// it leads into no fire and down no more than three cells, and with the
/// switch "Smarter villagers" on into no pit, unless the danger is within 3
/// cells and there is no other way out (villager document, 16.2, rule 6;
/// R577). A door that has to be opened stops it. It stands when each step
/// brings it nearer, while it is in the air, and when nobody knows where the
/// danger is.
pub(super) fn dash(
  from: Option<Vec3>,
  body: &Body,
  w: &World,
  rules: StepRules,
) -> Stride {
  let view = NavView::new(w);
  let (Some(from), Some(stand)) = (from, Stand::of_body(&view, body)) else {
    return Stride::default();
  };
  let away = |at: Stand| (at.feet() - from).horizontal_length();
  let farthest = |rules: StepRules| {
    (0..Direction::HORIZONTAL.len())
      .filter_map(|side| rules.step_into(&view, stand, side))
      .filter(|step| step.door.is_none() && away(step.to) > away(stand))
      .max_by(|a, b| away(a.to).total_cmp(&away(b.to)))
  };
  let mut step = farthest(rules);
  let close = (from - body.pos).length() <= LAST_STAND;
  if step.is_none() && close && rules.is_careful() {
    step = farthest(rules.desperate());
  }
  step.map_or_else(Stride::default, |step| stride_to(body, step.to.feet()))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::{beast, within, NIGHT};
  use crate::entity_store::village_day::tests::{
    feet, live, mob, put, scene, settler, state,
  };
  use crate::stand::tests::villager_body;
  use haiku_content::{
    Activity, BlockKind, Content, DamageSource, DamageType, MobKind,
    RockKind,
  };
  use haiku_core::{BlockPos, Rng};

  /// A zombie at (`x`, 64, `z`) that stays there for 250 ticks.
  fn post(
    store: &mut EntityStore,
    world: &World,
    x: f64,
    z: f64,
  ) -> EntityId {
    let id = beast(store, world, MobKind::Zombie, x, z);
    mob(store, id).reeling = 250;
    id
  }

  /// How far the creature `id` is from the point (`x`, 64, `z`).
  fn gap(store: &EntityStore, id: EntityId, x: f64, z: f64) -> f64 {
    (feet(store, id) - Vec3::new(x, 64.0, z)).horizontal_length()
  }

  #[test]
  fn r576_a_villager_runs_out_of_the_reach_of_a_zombie() {
    // Villager document 13.1.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    post(&mut store, &world, 13.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert!(state(&store, id).is_panicking(), "it looks every 10 ticks");
    let mut last = 0.0;
    for _ in 0..10 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let now = gap(&store, id, 13.5, 8.5);
      assert!(now > last, "it comes nearer: {now} after {last}");
      last = now;
    }
    live(&mut store, &mut world, &mut player, &mut rng, 40);
    assert!(gap(&store, id, 13.5, 8.5) > 8.0);
    let villager = state(&store, id);
    assert!(!villager.is_panicking(), "it is far enough away");
    let night = Some(Activity::Rest);
    assert_eq!(villager.day.activity, night, "the timetable goes on");
  }

  #[test]
  fn r576_a_villager_in_a_corner_runs_along_the_wall() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let stone = BlockKind::Rock(RockKind::Stone);
    for along in 0..16 {
      for y in 64..67 {
        put(&mut world, BlockPos::new(0, y, along), stone);
        put(&mut world, BlockPos::new(along, y, 0), stone);
      }
    }
    let id = settler(&mut store, &world, 1.5, 1.5);
    post(&mut store, &world, 6.5, 1.5);
    live(&mut store, &mut world, &mut player, &mut rng, 70);
    assert!(gap(&store, id, 6.5, 1.5) > 8.0);
    let at = feet(&store, id);
    assert!(at.x < 3.0 && at.z > 6.0, "it left the corner, for {at:?}");
  }

  #[test]
  fn r576_a_villager_is_calm_soon_after_the_danger_is_gone() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let zombie = post(&mut store, &world, 11.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert!(state(&store, id).is_panicking());
    store.remove(zombie);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert!(!state(&store, id).is_panicking());
  }

  #[test]
  fn r576_a_struck_villager_runs_for_100_ticks() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 5);
    let from = Vec3::new(10.5, 64.0, 8.5);
    let blow = DamageSource::new(DamageType::MobAttack).at(from);
    let outcome = mob(&mut store, id).hurt(&blow, 1.0, Content::get());
    assert!(outcome.is_some(), "the blow lands");
    for tick in 0..100 {
      let runs = state(&store, id).is_panicking();
      assert!(runs, "calm after {tick} ticks");
      live(&mut store, &mut world, &mut player, &mut rng, 1);
    }
    assert!(!state(&store, id).is_panicking());
    let gone = gap(&store, id, 8.5, 8.5);
    assert!(gone > 12.0, "it got only {gone} blocks away");
    assert!(feet(&store, id).x < 0.0, "away from where it was struck");
  }

  #[test]
  fn r576_a_villager_runs_from_the_one_that_struck_it() {
    // Villager document 13.1. Neither blow names a place. The player is far
    // to the south-east when the cow strikes.
    for by_player in [true, false] {
      let (mut world, mut player, mut store) = scene(NIGHT);
      let mut rng = Rng::new(5);
      let id = settler(&mut store, &world, 8.5, 8.5);
      let blow = if by_player {
        player.body.pos = Vec3::new(10.5, 64.0, 8.5);
        DamageSource::new(DamageType::PlayerAttack)
          .by(EntityId::PLAYER, true)
      } else {
        let cow = beast(&mut store, &world, MobKind::Cow, 10.5, 8.5);
        DamageSource::new(DamageType::MobAttack).by(cow, false)
      };
      let outcome = within(&mut world, &mut player, &mut rng, |ctx| {
        store.hurt(id, &blow, 1.0, ctx)
      });
      assert!(outcome.is_some(), "the blow lands");
      live(&mut store, &mut world, &mut player, &mut rng, 60);
      let at = feet(&store, id);
      assert!(at.x < 4.0, "by the player {by_player}: it is at {at:?}");
      assert!((at.z - 8.5).abs() < 2.0, "not straight away: {at:?}");
    }
  }

  #[test]
  fn r576_a_fall_makes_a_villager_run_somewhere() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let fall = DamageSource::new(DamageType::Fall);
    let outcome = mob(&mut store, id).hurt(&fall, 1.0, Content::get());
    assert!(outcome.is_some(), "the fall hurts");
    live(&mut store, &mut world, &mut player, &mut rng, 30);
    let gone = gap(&store, id, 8.5, 8.5);
    assert!(gone > 2.0, "it got only {gone} blocks away");
  }

  #[test]
  fn r576_a_dash_leads_away_and_never_into_harm() {
    let (mut world, _, _) = scene(NIGHT);
    let mut body = villager_body(Vec3::new(8.5, 64.0, 8.5));
    let danger = Some(Vec3::new(12.5, 64.0, 8.5));
    let rules = StepRules::plain(1.95);
    let west = dash(danger, &body, &world, rules).toward;
    assert_eq!(west, Some(Vec3::new(7.5, 64.0, 8.5)));
    // Lava on the straight way: a step to the side brings it farther too.
    put(&mut world, BlockPos::new(7, 63, 8), BlockKind::Lava);
    let aside = dash(danger, &body, &world, rules);
    let aside = aside.toward.expect("a way");
    assert_eq!((aside.x, (aside.z - 8.5).abs()), (8.5, 1.0));
    // Walled in on both sides it stands where it is.
    let stone = BlockKind::Rock(RockKind::Stone);
    for z in [7, 9] {
      for y in [64, 65] {
        put(&mut world, BlockPos::new(8, y, z), stone);
      }
    }
    let still = Stride::default();
    assert_eq!(dash(danger, &body, &world, rules), still);
    assert_eq!(dash(None, &body, &world, rules), still);
    body.on_ground = false;
    put(&mut world, BlockPos::new(7, 63, 8), stone);
    assert_eq!(dash(danger, &body, &world, rules), still, "a leap");
  }

  #[test]
  fn r577_a_careful_dash_leads_into_no_pit() {
    // Villager document 16.2, rule 6. The pit is two cells deep, and walls
    // stand on both sides of the villager. The danger is 4 cells away, and
    // then within 3.
    let (mut world, _, _) = scene(NIGHT);
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut world, BlockPos::new(7, 61, 8), stone);
    for y in [62, 63] {
      put(&mut world, BlockPos::new(7, y, 8), BlockKind::Air);
    }
    for z in [7, 9] {
      for y in [64, 65] {
        put(&mut world, BlockPos::new(8, y, z), stone);
      }
    }
    let body = villager_body(Vec3::new(8.5, 64.0, 8.5));
    let danger = Some(Vec3::new(12.5, 64.0, 8.5));
    let careful = dash(danger, &body, &world, StepRules::careful(1.95));
    assert_eq!(careful, Stride::default(), "it stands");
    let pit = Some(Vec3::new(7.5, 62.0, 8.5));
    let plain = dash(danger, &body, &world, StepRules::plain(1.95));
    assert_eq!(plain.toward, pit);
    let near = Some(Vec3::new(11.5, 64.0, 8.5));
    let forced = dash(near, &body, &world, StepRules::careful(1.95));
    assert_eq!(forced.toward, pit, "no other way out");
  }
}
