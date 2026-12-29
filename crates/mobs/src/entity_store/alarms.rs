//! Who goes for whom, and who frightens whom: the prey of the zombies and
//! the iron golems, their strikes, and what makes a villager run
//! (four-creatures spec 5.3; villager document, 13.1; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{DamageSource, DamageType, MobKind};
use haiku_core::{EntityId, Vec3};
use haiku_player::Body;
use haiku_world::{Difficulty, World};

use super::villagers::living_villager;
use super::{is_living_mob, EntityStore};
use crate::blow::Blow;
use crate::entity_kind::EntityKind;
use crate::golem_call::GolemCall;
use crate::mark::Mark;
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::prey::Prey;
use crate::seen::{eye_of, in_sight, Seen};
use crate::villager::threat_table::reach_of;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two looks of one creature for its prey (APPROX: for the
/// cost, since each look can take `SIGHT_TRIES` rays).
const HUNT_PACE: u32 = 10;

/// How many of the nearest creatures a hunter looks at for one that it sees
/// (APPROX, for the cost).
const SIGHT_TRIES: usize = 3;

/// Ticks between two looks of one villager for what it fears (APPROX, for
/// the cost). A panic begins and ends that much late at most.
const LOOK_PACE: u64 = 10;

/// How many of the nearest creatures that it fears a villager looks at when
/// it chooses a refuge (APPROX, for the cost; R577).
const MOST_THREATS: usize = 8;

/// How far a villager warns the others, in cells (villager document, 16.8,
/// Warning others; R577).
const WARN_RANGE: f64 = 16.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Whom the creature `mob` with the body `body` goes for in this tick
  /// besides the player. `who` is its id and its age.
  ///
  /// A zombie hunts villagers and iron golems (four-creatures spec 5.3), and
  /// so does a zombie villager (APPROX, as a variant of the zombie). An iron
  /// golem fights every hostile creature but the creeper, whose blast it
  /// would set off among the villagers (APPROX: no document says whom it
  /// guards them against). It attacks the player when he is nearer and a
  /// villager near it hates him (`hated_near`; villager document, 9.3).
  /// Every golem here is one that no player built. Nothing hunts on Peaceful
  /// but the golem, and a defender of a stronghold fight hunts the player
  /// only.
  ///
  /// It looks every 10 ticks for the nearest one within its follow range
  /// that it sees. In between it follows that one, until that one is gone.
  pub(super) fn prey_of(
    &self,
    who: (EntityId, u32),
    mob: &Mob,
    body: &Body,
    ctx: &MobTickContext<'_>,
  ) -> Option<Prey> {
    let peaceful = ctx.world.difficulty == Difficulty::Peaceful;
    let lists: [&[Seen]; 2] = match mob.kind {
      MobKind::Zombie | MobKind::ZombieVillager if !peaceful => {
        [&self.census.villagers, &self.census.golems]
      }
      // Of the others only a golem is a target of it (four-creatures spec
      // 8.4).
      MobKind::WitherSkeleton if !peaceful => [&self.census.golems, &[]],
      MobKind::IronGolem => [&self.census.monsters, &[]],
      _ => return None,
    };
    if mob.health <= 0.0 || mob.is_defender() {
      return None;
    }
    let mut all = lists.into_iter().flatten();
    let (id, age) = who;
    let user = Prey {
      id: EntityId::PLAYER,
      feet: ctx.player.body.pos,
    };
    if !age.wrapping_add(id.0).is_multiple_of(HUNT_PACE) {
      let old = mob.prey()?;
      if old.id == user.id {
        return mob.notices_player(body, ctx).then_some(user);
      }
      return all.find(|seen| seen.id == old.id).map(prey);
    }
    let range = self.content.mob(mob.kind).follow_range;
    let away = |seen: &Seen| (seen.feet - body.pos).length();
    let mut near: Vec<&Seen> = all
      .filter(|seen| seen.kind != MobKind::Creeper && away(seen) <= range)
      .collect();
    near.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let eye = eye_of(body);
    let found = near
      .into_iter()
      .take(SIGHT_TRIES)
      .find(|seen| in_sight(ctx.world, eye, seen.eye))
      .map(prey);
    let hated = mob.kind == MobKind::IronGolem
      && mob.notices_player(body, ctx)
      && self.hated_near(body.pos);
    if !hated {
      return found;
    }
    let gap = |prey: &Prey| (prey.feet - body.pos).length();
    found.filter(|other| gap(other) <= gap(&user)).or(Some(user))
  }

  /// Where the creature is that `mob` with the body `body` has turned on,
  /// since it struck it (`Mob::resent`; bow document, 8.1; R690). `None`
  /// when there is none, or it is dead, gone, or out of the range in which
  /// `mob` notices anybody, and on Peaceful.
  pub(super) fn foe_of(
    &self,
    mob: &Mob,
    body: &Body,
    difficulty: Difficulty,
  ) -> Option<Mark> {
    let id = mob.resents()?;
    let entity = self.entities.get(&id)?;
    let range = self.content.mob(mob.kind).follow_range;
    let fights = difficulty != Difficulty::Peaceful
      && mob.health > 0.0
      && is_living_mob(entity)
      && (entity.body.pos - body.pos).length() <= range;
    fights.then(|| Mark::of(id, &entity.body))
  }

  /// Whether the creature `id` has turned on the creature `other` (R690).
  fn has_turned_on(&self, id: EntityId, other: EntityId) -> bool {
    match self.entities.get(&id).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => mob.resents() == Some(other),
      _ => false,
    }
  }

  /// Deals out the strike `blow` that the creature `id` made from `from`. It
  /// pushes the victim away as every blow does. The difficulty changes its
  /// points only for the player (Spec 10.2.1).
  ///
  /// A creature may have turned since the start of the tick, when it was
  /// chosen (villager document, 13.4 to 13.6). A strike goes from a hostile
  /// creature to a friendly one or the other way round, so one that finds
  /// its victim on its own side now does nothing, unless the victim is the
  /// one that has struck it. That one then turns on it in its place (R690).
  pub(super) fn deal_blow(
    &mut self,
    id: EntityId,
    blow: Blow,
    from: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) {
    let src = DamageSource::new(DamageType::MobAttack)
      .by(id, false)
      .at(from);
    if blow.victim == EntityId::PLAYER {
      ctx.player.hurt(&src, blow.points, ctx.world, ctx.rng);
      return;
    }
    let side = |one: EntityId| {
      self.entities.get(&one).map(|entity| self.is_hostile(entity))
    };
    let feud = self.has_turned_on(id, blow.victim);
    if !feud && side(id) == side(blow.victim) {
      return;
    }
    let outcome = self.hurt(blow.victim, &src, blow.points, ctx);
    if feud && outcome.is_some_and(|hurt| hurt.dealt > 0.0) {
      if let Some(victim) = self.mob_mut(blow.victim) {
        victim.resent(id);
      }
    }
  }

  /// What the danger does with the creature `id` once it is back in the
  /// store after its own tick: a villager that panics calls for an iron
  /// golem every 100 ticks (villager document, 13.3), and warns the others
  /// of what it sees with the switch "Smarter villagers" on (16.8; R577).
  /// The cure of a zombie villager goes on (13.5).
  pub(super) fn tick_danger(
    &mut self,
    id: EntityId,
    ctx: &mut MobTickContext<'_>,
  ) {
    let villager = self.entities.get(&id).and_then(living_villager);
    if let Some(alarm) = villager.map(|villager| villager.day.alarm) {
      if alarm.calls_golem() {
        self.call_golem(id, GolemCall::Panicking, ctx);
      }
      let careful = self.desk.is_careful();
      if let Some(threat) = alarm.warns_of().filter(|_| careful) {
        self.warn_others(id, threat, ctx.world);
      }
    }
    self.tick_cure(id, ctx);
  }

  /// Lets the villager `id` warn the others of the threat at `threat`: "A
  /// villager that sees a threat warns every villager within 16 cells that
  /// can see it. The warned ones flee too" (villager document, 16.8; R577).
  ///
  /// APPROX: they have to see the one that warns them. A sleeper sees
  /// nothing. One that sees a threat itself, or was warned a moment ago,
  /// needs no word, and no ray is cast for it.
  fn warn_others(&mut self, id: EntityId, threat: Vec3, w: &World) {
    let body = &self.entities[&id].body;
    let (feet, eye) = (body.pos, eye_of(body));
    let heard: Vec<EntityId> = self
      .census
      .villagers
      .iter()
      .filter(|seen| seen.id != id)
      .filter(|seen| (seen.feet - feet).length() <= WARN_RANGE)
      .filter(|seen| {
        let other = self.entities.get(&seen.id).and_then(living_villager);
        other.is_some_and(|other| {
          !other.asleep && other.day.alarm.needs_warning()
        })
      })
      .filter(|seen| in_sight(w, eye, seen.eye))
      .map(|seen| seen.id)
      .collect();
    for other in heard {
      self.villager_mut(other).day.alarm.warn(threat);
    }
  }

  /// Whether the villager panics in this tick, which it counts: it sees a
  /// creature that it fears, or something has hurt it (villager document,
  /// 13.1). It looks around every 10 ticks, and at once when it was
  /// `struck` since its last tick. A sleeper does not look (APPROX: the
  /// document does not name a sight among what wakes it).
  pub(super) fn takes_fright(
    &self,
    (id, struck): (EntityId, bool),
    villager: &mut Villager,
    body: &Body,
    w: &World,
  ) -> bool {
    let turn = w.game_time + u64::from(id.0);
    if struck || turn.is_multiple_of(LOOK_PACE) {
      villager.day.alarm.see(self.threat_to(body, w));
    }
    villager.day.alarm.tick()
  }

  /// The feet of the nearest creature that a villager with the body `body`
  /// fears and sees: one of the table in 13.1 of the villager document,
  /// within its distance, with a free line between the eyes. APPROX: the
  /// distance goes from feet to feet.
  pub(super) fn threat_to(&self, body: &Body, w: &World) -> Option<Vec3> {
    let eye = eye_of(body);
    self
      .feared_near(body)
      .into_iter()
      .find(|seen| in_sight(w, eye, seen.eye))
      .map(|seen| seen.feet)
  }

  /// The feet of every creature that a villager with the body `body` fears
  /// and sees, as `threat_to` has it, the nearest first (villager document,
  /// 16.8: "every visible threat"; R577). APPROX: it looks at the nearest 8.
  pub(super) fn threats_to(&self, body: &Body, w: &World) -> Vec<Vec3> {
    let eye = eye_of(body);
    self
      .feared_near(body)
      .into_iter()
      .take(MOST_THREATS)
      .filter(|seen| in_sight(w, eye, seen.eye))
      .map(|seen| seen.feet)
      .collect()
  }

  /// The creatures that a villager with the body `body` fears within their
  /// distances, seen or not, the nearest first (villager document, 13.1).
  fn feared_near(&self, body: &Body) -> Vec<&Seen> {
    let away = |seen: &Seen| (seen.feet - body.pos).length();
    let mut near: Vec<&Seen> = self
      .census
      .monsters
      .iter()
      .filter(|seen| {
        reach_of(seen.kind).is_some_and(|reach| away(seen) <= reach)
      })
      .collect();
    near.sort_by(|a, b| away(a).total_cmp(&away(b)));
    near
  }
}

/// The creature `seen` as the prey of another one.
fn prey(seen: &Seen) -> Prey {
  Prey {
    id: seen.id,
    feet: seen.feet,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::defender::Defender;
  use crate::entity_store::village_day::tests::{
    live, mob, put, scene, settler, wall_in,
  };
  use crate::equipment::Equipment;
  use crate::mob_brain::MobBrain;
  use crate::spawn_reason::SpawnReason;
  use crate::villager::opinion_kind::OpinionKind;
  use haiku_content::{BlockKind, Content};
  use haiku_core::{BlockPos, Rng};
  use haiku_player::Player;

  /// A time at which no monster burns in the open field, and at which a
  /// villager without a bed stands where it is.
  pub(crate) const NIGHT: u64 = 18_000;

  /// Summons a creature of `kind` with its feet at (`x`, 64, `z`): grown,
  /// with empty hands when it can carry something, and to stay.
  pub(crate) fn beast(
    store: &mut EntityStore,
    world: &World,
    kind: MobKind,
    x: f64,
    z: f64,
  ) -> EntityId {
    let feet = Vec3::new(x, 64.0, z);
    let why = SpawnReason::Command;
    let id = store
      .summon(kind, feet, why, world, &mut Rng::new(11))
      .expect("the spot is free");
    let state = mob(store, id);
    state.growth = 0;
    state.persistent = true;
    if Equipment::can_carry(kind) {
      state.clear_equipment();
    }
    let params = Mob::body_params(Content::get().mob(kind), false);
    store.get_mut(id).expect("in the store").body.params = params;
    id
  }

  /// Runs `f` with the context of one tick of all chunks of `world`.
  pub(crate) fn within<T>(
    world: &mut World,
    player: &mut Player,
    rng: &mut Rng,
    f: impl FnOnce(&mut MobTickContext<'_>) -> T,
  ) -> T {
    let chunks = world.chunk_positions();
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &chunks,
      live: &chunks,
      rng,
    };
    f(&mut ctx)
  }

  /// The health of the creature `id`, 0 when it is gone.
  fn health(store: &EntityStore, id: EntityId) -> f32 {
    if store.get(id).is_some() {
      store.mob_ref(id).health
    } else {
      0.0
    }
  }

  /// The goal of a creature that hunts `target`.
  fn hunt(target: EntityId) -> MobBrain {
    MobBrain::Hunt { target }
  }

  #[test]
  fn r576_a_zombie_hunts_the_villager_it_sees_and_none_behind_a_wall() {
    // Four-creatures spec 5.3 and 3.2. Ten cells are too far for the
    // villager to panic, so it stands in its pen.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    wall_in(&mut world, BlockPos::new(14, 64, 8));
    let id = settler(&mut store, &world, 14.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 4.5, 8.5);
    for _ in 0..20 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert_eq!(mob(&mut store, zombie).prey(), None, "the wall hides it");
    }
    // The hole is where the line between the eyes meets the wall.
    put(&mut world, BlockPos::new(12, 65, 8), BlockKind::Air);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    let found = mob(&mut store, zombie).prey().map(|prey| prey.id);
    assert_eq!(found, Some(id));
    assert_eq!(mob(&mut store, zombie).brain, hunt(id));
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    let x = store.get(zombie).expect("in the store").body.pos.x;
    assert!(x > 5.5, "it walks there, and is at {x}");
    // With the villager gone it goes about its own business.
    store.remove(id);
    live(&mut store, &mut world, &mut player, &mut rng, 2);
    assert_eq!(mob(&mut store, zombie).prey(), None);
    let brain = mob(&mut store, zombie).brain;
    assert!(!matches!(brain, MobBrain::Hunt { .. }), "{brain:?}");
  }

  #[test]
  fn r576_a_zombie_strikes_a_villager_for_3_on_every_difficulty() {
    // Spec 10.2.1 (L4656): the difficulty scales only what a player takes.
    for difficulty in [Difficulty::Easy, Difficulty::Hard] {
      let (mut world, mut player, mut store) = scene(NIGHT);
      world.difficulty = difficulty;
      let mut rng = Rng::new(5);
      wall_in(&mut world, BlockPos::new(8, 64, 8));
      let id = settler(&mut store, &world, 9.5, 8.5);
      beast(&mut store, &world, MobKind::Zombie, 7.5, 8.5);
      let mut ticks = 0;
      while health(&store, id) == 20.0 {
        ticks += 1;
        assert!(ticks < 200, "no blow within {ticks} ticks");
        live(&mut store, &mut world, &mut player, &mut rng, 1);
      }
      assert_eq!(health(&store, id), 17.0, "{difficulty:?}");
    }
  }

  #[test]
  fn r576_a_zombie_goes_for_the_nearer_of_player_and_villager() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 18.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    player.body.pos = Vec3::new(-6.5, 64.0, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert_eq!(mob(&mut store, zombie).brain, hunt(id), "10 against 15");
    player.body.pos = Vec3::new(3.5, 64.0, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let brain = mob(&mut store, zombie).brain;
    assert_eq!(brain, hunt(EntityId::PLAYER), "5 against 10");
  }

  #[test]
  fn r577_a_zombie_turns_to_the_player_who_hits_it() {
    // Four-creatures spec 3.2: the villager is nearer, but the blow counts.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 18.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    player.body.pos = Vec3::new(-2.5, 64.0, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert_eq!(mob(&mut store, zombie).brain, hunt(id), "10 against 11");
    let hit =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let outcome = mob(&mut store, zombie).hurt(&hit, 1.0, Content::get());
    assert!(outcome.is_some());
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let brain = mob(&mut store, zombie).brain;
    assert_eq!(brain, hunt(EntityId::PLAYER), "the one who hit it");
  }

  #[test]
  fn r577_a_wither_skeleton_fights_back_against_a_golem() {
    // Four-creatures spec 8.4. A villager is no target of it.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    settler(&mut store, &world, 8.5, 12.5);
    let wither =
      beast(&mut store, &world, MobKind::WitherSkeleton, 8.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert_eq!(mob(&mut store, wither).prey(), None, "a villager only");
    let golem = beast(&mut store, &world, MobKind::IronGolem, 13.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    let found = mob(&mut store, wither).prey().map(|prey| prey.id);
    assert_eq!(found, Some(golem));
  }

  #[test]
  fn r576_a_golem_kills_a_zombie_and_leaves_a_creeper_alone() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 8.5, 8.5);
    let creeper = beast(&mut store, &world, MobKind::Creeper, 8.5, 11.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 14.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert_eq!(health(&store, zombie), 0.0, "it takes two blows of 15");
    assert_eq!(health(&store, creeper), 20.0);
    let left = health(&store, golem);
    assert!((60.0..100.0).contains(&left), "it was struck, and has {left}");
    let brain = mob(&mut store, golem).brain;
    assert!(!matches!(brain, MobBrain::Hunt { .. }), "{brain:?}");
  }

  /// A golem at (8.5, 64, 8.5), a villager 4 blocks away that has an anger
  /// of `anger` at the player, and the player 5 blocks to the other side.
  fn grudge(anger: u32) -> (World, Player, EntityStore, [EntityId; 2]) {
    let (world, mut player, mut store) = scene(NIGHT);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 8.5, 8.5);
    let villager = settler(&mut store, &world, 4.5, 8.5);
    let state = mob(&mut store, villager).villager.as_mut();
    let state = state.expect("a villager");
    state.judge(OpinionKind::Anger, anger, 0);
    player.body.pos = Vec3::new(13.5, 64.0, 8.5);
    (world, player, store, [golem, villager])
  }

  #[test]
  fn r576_a_golem_attacks_a_player_whom_a_villager_near_it_hates() {
    // Villager document 9.3.
    let (mut world, mut player, mut store, ids) = grudge(100);
    let [golem, villager] = ids;
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    let brain = mob(&mut store, golem).brain;
    assert_eq!(brain, hunt(EntityId::PLAYER));
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    // The player does not tick here, so the window of the first blow stays.
    assert_eq!(player.health, 5.0, "one blow of 15 on Normal");
    // Nobody hates him any more.
    store.remove(villager);
    live(&mut store, &mut world, &mut player, &mut rng, 11);
    assert_eq!(mob(&mut store, golem).prey(), None);
    let brain = mob(&mut store, golem).brain;
    assert!(!matches!(brain, MobBrain::Hunt { .. }), "{brain:?}");
  }

  #[test]
  fn r576_a_golem_leaves_every_other_player_alone() {
    // Villager document 9.3: -100 is the limit. The rest is what keeps every
    // creature off him.
    for case in ["liked", "creative", "Peaceful"] {
      let anger = if case == "liked" { 99 } else { 100 };
      let (mut world, mut player, mut store, ids) = grudge(anger);
      player.abilities.invulnerable = case == "creative";
      if case == "Peaceful" {
        world.difficulty = Difficulty::Peaceful;
      }
      let mut rng = Rng::new(5);
      for _ in 0..30 {
        live(&mut store, &mut world, &mut player, &mut rng, 1);
        assert_eq!(mob(&mut store, ids[0]).prey(), None, "{case}");
      }
    }
  }

  #[test]
  fn r576_a_golem_fights_the_nearer_of_a_monster_and_a_hated_player() {
    for (x, player_first) in [(11.5, false), (15.5, true)] {
      let (mut world, mut player, mut store, ids) = grudge(100);
      let zombie = beast(&mut store, &world, MobKind::Zombie, x, 6.5);
      mob(&mut store, zombie).reeling = 100;
      let mut rng = Rng::new(5);
      live(&mut store, &mut world, &mut player, &mut rng, 10);
      let want = if player_first { EntityId::PLAYER } else { zombie };
      let found = mob(&mut store, ids[0]).prey().map(|prey| prey.id);
      assert_eq!(found, Some(want), "a zombie at {x}");
    }
  }

  #[test]
  fn r576_a_blow_misses_a_victim_that_has_changed_sides() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    let turned =
      beast(&mut store, &world, MobKind::ZombieVillager, 9.5, 8.5);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 8.5, 10.5);
    let villager = settler(&mut store, &world, 9.5, 10.5);
    let from = Vec3::new(8.5, 64.0, 8.5);
    for (by, victim, left) in [
      (zombie, turned, 20.0),
      (golem, villager, 20.0),
      (zombie, villager, 17.0),
      (golem, turned, 5.0),
    ] {
      let points = if by == golem { 15.0 } else { 3.0 };
      within(&mut world, &mut player, &mut rng, |ctx| {
        store.deal_blow(by, Blow { victim, points }, from, ctx);
      });
      let now = health(&store, victim);
      assert!((now - left).abs() < 0.5, "{now} instead of {left}");
    }
  }

  #[test]
  fn r576_a_defender_and_a_monster_on_peaceful_hunt_no_villager() {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    settler(&mut store, &world, 18.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    world.difficulty = Difficulty::Peaceful;
    for _ in 0..20 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert_eq!(mob(&mut store, zombie).prey(), None, "Peaceful");
    }
    world.difficulty = Difficulty::Normal;
    let home = ([0, 64, 0], [15, 68, 15]);
    let tag = Defender::new((9, 2, 0), home.0, home.1);
    mob(&mut store, zombie).make_defender(tag);
    for _ in 0..20 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert_eq!(mob(&mut store, zombie).prey(), None, "a defender");
    }
  }

  #[test]
  fn r576_a_struck_witch_and_golem_go_on_living() {
    // Neither has an answer to the player's blow. A witch that hunts would
    // strike with an attack it does not have.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    // Too far from one another for the golem to go for the witch.
    let witch = beast(&mut store, &world, MobKind::Witch, -20.5, 8.5);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 40.5, 8.5);
    player.body.pos = Vec3::new(-18.5, 64.0, 8.5);
    let hit =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    for id in [witch, golem] {
      let outcome = mob(&mut store, id).hurt(&hit, 5.0, Content::get());
      assert!(outcome.is_some());
    }
    live(&mut store, &mut world, &mut player, &mut rng, 300);
    assert_eq!(health(&store, witch), 21.0);
    assert_eq!(health(&store, golem), 95.0);
    assert_eq!(player.health, 20.0, "nobody struck him");
  }

  #[test]
  fn r576_only_the_living_and_free_are_in_the_census() {
    let (world, _, mut store) = scene(NIGHT);
    let c = Content::get();
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 8.5);
    let turned =
      beast(&mut store, &world, MobKind::ZombieVillager, 8.5, 12.5);
    store.census.take(store.entities.values(), c);
    assert!(store.census.monsters.is_empty(), "nobody looks for them");
    let id = settler(&mut store, &world, 4.5, 8.5);
    let golem = beast(&mut store, &world, MobKind::IronGolem, 4.5, 12.5);
    store.census.take(store.entities.values(), c);
    let ids = |list: &[Seen]| -> Vec<EntityId> {
      list.iter().map(|seen| seen.id).collect()
    };
    assert_eq!(ids(&store.census.villagers), [id]);
    assert_eq!(ids(&store.census.golems), [golem]);
    assert_eq!(ids(&store.census.monsters), [zombie, turned]);
    mob(&mut store, zombie).health = 0.0;
    store.census.take(store.entities.values(), c);
    assert_eq!(ids(&store.census.monsters), [turned]);
  }

  #[test]
  fn r576_a_villager_fears_what_it_sees_within_8_cells() {
    // Villager document 13.1.
    let cases = [
      (MobKind::Zombie, 7.9, true),
      (MobKind::Zombie, 8.1, false),
      (MobKind::ZombieVillager, 7.9, true),
      (MobKind::Vex, 7.9, true),
      (MobKind::Skeleton, 4.0, false),
      (MobKind::Creeper, 4.0, false),
      (MobKind::Witch, 4.0, false),
    ];
    for (kind, away, minded) in cases {
      let (mut world, _, mut store) = scene(NIGHT);
      let id = settler(&mut store, &world, 8.5, 8.5);
      let other = beast(&mut store, &world, kind, 8.5 + away, 8.5);
      let c = Content::get();
      store.census.take(store.entities.values(), c);
      let feet = store.get(other).expect("in the store").body.pos;
      let body = store.get(id).expect("in the store").body.clone();
      let want = minded.then_some(feet);
      assert_eq!(store.threat_to(&body, &world), want, "{kind:?} at {away}");
      wall_in(&mut world, BlockPos::new(8, 64, 8));
      assert_eq!(store.threat_to(&body, &world), None, "behind a wall");
    }
  }
}
