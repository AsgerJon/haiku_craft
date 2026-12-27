//! The families of the villagers of the store: how two of them court, and
//! the birth of a child when there is a bed for it (villager document, 8.4
//! and 4.3; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  MobKind, PlaceKind, VillagerType, MEAL_POINTS, PLACE_RANGE,
};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_world::World;

use super::village_day::{activity_now, wanders};
use super::village_places::{reaches_bed, ring_loaded, SHUN_TICKS};
use super::village_rest::{bed_foot, sleeps_in};
use super::village_talk::{looks_round, MEET_RANGE};
use super::{EntityStore, BREED_RANGE};
use crate::entity_kind::EntityKind;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::purpose::Purpose;
use crate::spawn_reason::SpawnReason;
use crate::stand::feet_cell;
use crate::walk_scene::WalkScene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fewest and the most ticks for which two stay together and show
/// hearts (villager document, 8.4, step 1, marked (V) there).
const COURTSHIP: (i32, i32) = (275, 324);

/// How far apart two that court may come before it is over, in blocks
/// (APPROX).
const APART: f64 = 4.0;

/// How near the one that walks to its partner gets to the middle of the cell
/// where the other one stands, in blocks: a column beside it (APPROX).
const BESIDE: f64 = 1.5;

/// Ticks for which the other one waits for it (APPROX), longer than the
/// time until the next look.
const WAIT_TICKS: u64 = 80;

/// Ticks for which two that find no bed show that they are angry (APPROX).
const ANGRY_TICKS: u32 = 40;

/// The cells over a bed that have to be empty for a birth (villager
/// document, 5.3).
const CLEAR_CELLS: f64 = 2.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// One tick of the courtships of the living villagers `folk` (villager
  /// document, 8.4): those that run go on, end in a birth or are broken
  /// off, and new couples find each other. Each villager looks every 40
  /// ticks for the nearest one that it sees and that is ready too.
  ///
  /// APPROX: the document does not say how two find each other. They look 8
  /// blocks far, and one walks up while the other one waits.
  pub(super) fn villagers_court(
    &mut self,
    folk: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    for &id in folk {
      self.court(id, folk, ctx);
    }
    let now = ctx.world.game_time;
    if !folk.iter().any(|&id| looks_round(id, now)) {
      return;
    }
    let mut ready: Vec<EntityId> = folk
      .iter()
      .copied()
      .filter(|&id| self.is_ready(id, ctx))
      .collect();
    let first: Vec<EntityId> = ready
      .iter()
      .copied()
      .filter(|&id| looks_round(id, now))
      .collect();
    for id in first {
      // Another one may have won it a moment ago.
      if !ready.contains(&id) {
        continue;
      }
      let near: Vec<EntityId> = ready
        .iter()
        .copied()
        .filter(|&one| !self.is_out_of_reach(id, one, now))
        .collect();
      let mate = self.nearest_seen(id, &near, BREED_RANGE, ctx.world);
      let Some(mate) = mate else {
        continue;
      };
      if self.gap_between(id, mate) > MEET_RANGE {
        self.walk_up(id, mate, now);
        continue;
      }
      ready.retain(|&one| one != id && one != mate);
      let ticks = ctx.rng.range_i32(COURTSHIP.0, COURTSHIP.1);
      for (one, other) in [(id, mate), (mate, id)] {
        self.villager_mut(one).day.partner = Some(other);
        self.set_hearts(one, ticks);
      }
      self.face_to_face(id, mate, now + 2);
    }
  }

  /// Whether the villager `id` is what the document asks of a partner
  /// (8.4): grown and awake, with 12 food points, no parent in the last
  /// 6,000 ticks, and in its wander activity. One that runs from a blow,
  /// serves the player, or sits in a boat, from which it can walk to no
  /// bed, does not court either (APPROX), and none does that a thunderstorm
  /// keeps indoors (16.8; R577).
  fn may_court(&self, id: EntityId, ctx: &MobTickContext<'_>) -> bool {
    let mob = self.mob_ref(id);
    let villager = self.villager(id);
    !mob.is_baby()
      && mob.breed_cooldown == 0
      && villager.food_points(self.content) >= u32::from(MEAL_POINTS)
      && wanders(villager, activity_now(ctx.world, false))
      && !villager.day.storm
      && !self.riders.contains_key(&id)
      && self.is_at_ease(id, ctx.player)
  }

  /// Whether the villager `id` would begin to court now: it may, has nobody
  /// yet, and is not on the way to a place of its own.
  fn is_ready(&self, id: EntityId, ctx: &MobTickContext<'_>) -> bool {
    let day = &self.villager(id).day;
    day.partner.is_none()
      && !day.walk.is_bound()
      && self.may_court(id, ctx)
  }

  /// One tick of the courtship of the villager `id`, which ends without a
  /// loss of food when one of the two may not court any more, has come too
  /// far away, or did not tick. The lower id acts for both.
  fn court(
    &mut self,
    id: EntityId,
    folk: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(mate) = self.villager(id).day.partner else {
      // A villager from a save may have hearts left, and nobody with them.
      self.set_hearts(id, 0);
      return;
    };
    let together = folk.contains(&mate)
      && self.villager(mate).day.partner == Some(id)
      && self.gap_between(id, mate) <= APART
      && self.may_court(id, ctx)
      && self.may_court(mate, ctx);
    if !together {
      self.villager_mut(id).day.partner = None;
      self.set_hearts(id, 0);
      return;
    }
    if mate < id {
      return;
    }
    self.face_to_face(id, mate, ctx.world.game_time + 2);
    if !self.mob_ref(id).in_love() {
      self.end_courtship(id, mate, ctx);
    }
  }

  /// The end of the courtship of `one` and `two` (villager document, 8.4,
  /// steps 2 to 5). Both eat a meal. With a bed for it a child is born, and
  /// both wait 6,000 ticks before the next one. Without, both are angry, and
  /// may try again as soon as they have food.
  ///
  /// The bed is looked for first, since that can take more than a tick: the
  /// two stay together for so long, and what they eat is gone in the same
  /// tick in which it is known whether there is a bed.
  fn end_courtship(
    &mut self,
    one: EntityId,
    two: EntityId,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(bed) = self.find_cradle(one, ctx) else {
      return;
    };
    let c = self.content;
    for id in [one, two] {
      let fed = self.villager_mut(id).eat_meal(c);
      assert!(fed, "the food of both was counted in this tick");
    }
    let born = bed.is_some_and(|bed| self.bear([one, two], bed, ctx));
    for id in [one, two] {
      let day = &mut self.villager_mut(id).day;
      day.partner = None;
      if born {
        self.mob_mut(id).expect("a parent is a creature").mate();
      } else {
        day.angry_ticks = ANGRY_TICKS;
      }
      self.mark_home(id);
    }
  }

  /// Looks for the bed of a child of the villager `id`: the nearest one
  /// within 48 cells that nobody holds, with two empty cells above it, and
  /// to which the villager can walk (villager document, 5.3 and 8.4, step
  /// 3). `Some(None)` when there is none, and `None` while there is no
  /// answer: a villager looks for one way in 20 ticks, so each bed without a
  /// way takes as long.
  fn find_cradle(
    &mut self,
    id: EntityId,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<Option<BlockPos>> {
    let now = ctx.world.game_time;
    let parent = self
      .entities
      .get_mut(&id)
      .expect("the parent is in the store");
    let EntityKind::Mob(mob) = &mut parent.kind else {
      panic!("only a villager looks for a bed");
    };
    let villager = mob
      .villager
      .as_deref_mut()
      .expect("a villager has its state");
    if !villager.day.walk.may_search(now) {
      return None;
    }
    let claims = &self.claims;
    let cell = feet_cell(parent.body.pos);
    let near = ctx.world.places_near(cell, PLACE_RANGE);
    let bed = near.into_iter().find(|&(at, kind)| {
      kind == PlaceKind::Bed
        && claims.has_room(at, kind.room())
        && !sleeps_in(ctx.player, at)
        && !villager.day.shuns(at, now)
        && ring_loaded(ctx.world, at.chunk())
        && is_open_above(ctx.world, at)
    });
    let Some((head, _)) = bed else {
      return Some(None);
    };
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let way = reaches_bed(id, villager, head, &parent.body, &mut scene)?;
    if !way {
      // It tries the next bed, once it may search again. This one stays out
      // for the long time, also when its search only met the limit: the
      // first beds would come round again before the last ones had a turn.
      villager.day.shun(head, now, SHUN_TICKS);
      return None;
    }
    Some(Some(head))
  }

  /// The birth of a child of `parents` at the feet of the first, with the
  /// bed whose head half is at `bed` for its own (villager document, 8.4,
  /// step 5; 4.3). It has no profession. Returns false, and nobody is born,
  /// when there is no room for a grown villager at those feet: the first
  /// parent is stuck in a block or stands above the highest layer (APPROX).
  ///
  /// # Panics
  ///
  /// When somebody holds the bed, which `find_cradle` rules out.
  fn bear(
    &mut self,
    parents: [EntityId; 2],
    bed: BlockPos,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let feet = self.entities[&parents[0]].body.pos;
    let lands = parents.map(|id| {
      let land = self.villager(id).land();
      land.expect("the first tick settles the land")
    });
    let kind = MobKind::Villager;
    let why = SpawnReason::Breed;
    let born = self.summon(kind, feet, why, &*ctx.world, ctx.rng);
    let Ok(child) = born else {
      return false;
    };
    self.claim(child, bed, PlaceKind::Bed);
    let size = Mob::body_params(self.content.mob(kind), true);
    let entity = self.entities.get_mut(&child).expect("it is just born");
    entity.body.params = size;
    let EntityKind::Mob(mob) = &mut entity.kind else {
      panic!("a child is a creature");
    };
    mob.make_baby();
    let villager = mob
      .villager
      .as_deref_mut()
      .expect("a villager has its state");
    villager.places.bed = Some(bed);
    if let Some(land) = heritage(lands, ctx.rng) {
      villager.take_after(land);
    }
    true
  }

  /// Sends the villager `id` to `mate`, which stands and waits for it. When
  /// `mate` is on its way to `id` already, `id` waits instead.
  fn walk_up(&mut self, id: EntityId, mate: EntityId, now: u64) {
    let here = self.entities[&id].body.pos;
    let there = self.entities[&mate].body.pos;
    let beside = |feet: Vec3| Goal::Near {
      at: feet_cell(feet),
      reach: BESIDE,
    };
    let comes = self.villager(mate).day.walk.goal() == Some(beside(here));
    let (waits, looks_at) = if comes { (id, there) } else { (mate, here) };
    if !comes {
      let errand = Errand {
        goal: beside(there),
        purpose: Purpose::Stroll,
      };
      self.villager_mut(id).day.walk.head_for(Some(errand));
    }
    let day = &mut self.villager_mut(waits).day;
    day.stay(now + WAIT_TICKS);
    day.facing = Some(looks_at);
  }

  /// Whether the villager `id` has tried to get to where `other` stands,
  /// and could not, a moment ago.
  fn is_out_of_reach(
    &self,
    id: EntityId,
    other: EntityId,
    now: u64,
  ) -> bool {
    let cell = feet_cell(self.entities[&other].body.pos);
    self.villager(id).day.shuns(cell, now)
  }

  /// Has the villager `id` show hearts for `ticks` more ticks.
  fn set_hearts(&mut self, id: EntityId, ticks: i32) {
    let mob = self.mob_mut(id).expect("a villager is a creature");
    mob.love_ticks = ticks;
  }

  /// The distance between the feet of the villagers `one` and `two`.
  fn gap_between(&self, one: EntityId, two: EntityId) -> f64 {
    let feet = |id: EntityId| self.entities[&id].body.pos;
    (feet(one) - feet(two)).length()
  }
}

/// The biome type that a child has from one of its parents, whose types are
/// `lands`: a quarter of the children take after each. `None` for the other
/// half, which has that of the place of its birth (villager document, 4.3).
fn heritage(
  lands: [VillagerType; 2],
  rng: &mut Rng,
) -> Option<VillagerType> {
  match rng.below(4) {
    0 => Some(lands[0]),
    1 => Some(lands[1]),
    _ => None,
  }
}

/// Whether the two cells above the bed with its head half at `head` are
/// empty (villager document, 5.3).
///
/// APPROX: that is asked of the cells above both halves, and a cell counts
/// as empty when nothing in it stops a body, such as a torch.
fn is_open_above(w: &World, head: BlockPos) -> bool {
  let Some(foot) = bed_foot(w, head) else {
    return false;
  };
  [head, foot].into_iter().all(|half| {
    let floor = half.center() + Vec3::new(0.0, 0.5, 0.0);
    let space = Aabb::of_body(floor, 1.0, CLEAR_CELLS);
    w.collisions(space).is_empty()
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    live, mob, put, put_bed, scene, settler, state, wall_in,
  };
  use crate::entity_store::village_talk::tests::{give, own, stander};
  use crate::villager::tests::cleric_trades;
  use haiku_content::{
    BlockKind, Content, DamageSource, DamageType, FoodKind, ItemKind, Job,
    Profession, RockKind,
  };
  use haiku_player::Player;

  /// The food of the tests.
  const BREAD: ItemKind = ItemKind::Food(FoodKind::Bread);

  /// The head halves of the beds: two for the parents and one more.
  const BEDS: [BlockPos; 3] = [
    BlockPos::new(3, 64, 10),
    BlockPos::new(3, 64, 12),
    BlockPos::new(3, 64, 14),
  ];

  /// Two villagers that stand two blocks apart at the time `time`, with a
  /// bed each and 3 bread, as in tests 4 and 5 of the document.
  fn couple(time: u64) -> (World, Player, EntityStore, [EntityId; 2]) {
    let (mut world, player, mut store) = scene(time);
    let pair = [8.5, 10.5].map(|x| stander(&mut store, &world, x));
    for (id, bed) in pair.into_iter().zip(BEDS) {
      put_bed(&mut world, bed);
      store.claim(id, bed, PlaceKind::Bed);
      own(&mut store, id).places.bed = Some(bed);
      give(&mut store, id, 0, (BREAD, 3));
    }
    (world, player, store, pair)
  }

  /// The food points of `id`.
  fn points(store: &EntityStore, id: EntityId) -> u32 {
    state(store, id).food_points(Content::get())
  }

  #[test]
  fn r575_test_4_two_fed_adults_and_a_free_bed_make_a_child() {
    // Villager document 14.1, test 4: "One child. Both parents have 0 food
    // points."
    let (mut world, mut player, mut store, pair) = couple(100);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BEDS[2]);
    store.take_dirty_chunks();
    live(&mut store, &mut world, &mut player, &mut rng, 500);
    let ids = store.ids();
    assert_eq!(ids.len(), 3, "one child");
    assert_eq!(&ids[..2], &pair[..]);
    let child = ids[2];
    assert!(store.mob_ref(child).is_baby());
    let newborn = state(&store, child);
    assert_eq!(newborn.job(), Job::Unemployed);
    assert_eq!(newborn.places().bed, Some(BEDS[2]), "it is claimed");
    assert!(store.claims.holds(BEDS[2], child));
    assert_eq!(newborn.land(), state(&store, pair[0]).land());
    let params = &store.get(child).expect("in the store").body.params;
    assert_eq!((params.width, params.height), (0.49, 0.98));
    for id in pair {
      assert_eq!(points(&store, id), 0);
      let wait = store.mob_ref(id).breed_cooldown;
      assert!((5_600..6_000).contains(&wait), "{wait} ticks left");
      assert!(!state(&store, id).is_angry());
      assert_eq!(state(&store, id).day.partner, None);
    }
    assert!(!store.take_dirty_chunks().is_empty(), "it is saved");
  }

  #[test]
  fn r575_test_5_without_a_free_bed_there_is_anger_and_no_child() {
    // Villager document 14.1, test 5, and 8.4, step 1, for the hearts.
    let (mut world, mut player, mut store, pair) = couple(100);
    let mut rng = Rng::new(5);
    let mut angry = [0, 0];
    let mut hearts = [0, 0];
    for _ in 0..500 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      for (i, id) in pair.into_iter().enumerate() {
        angry[i] += u32::from(state(&store, id).is_angry());
        hearts[i] += u32::from(store.mob_ref(id).in_love());
      }
    }
    assert_eq!(store.len(), 2, "no child");
    assert_eq!(angry, [ANGRY_TICKS; 2], "both show it");
    assert_eq!(hearts[0], hearts[1]);
    assert!((275..=324).contains(&hearts[0]), "{} ticks", hearts[0]);
    for id in pair {
      assert_eq!(points(&store, id), 0, "the bread is still gone");
      assert_eq!(store.mob_ref(id).breed_cooldown, 0);
    }
  }

  #[test]
  fn r575_a_blow_ends_a_courtship_and_costs_no_food() {
    let (mut world, mut player, mut store, pair) = couple(100);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    assert!(pair.iter().all(|&id| store.mob_ref(id).in_love()));
    let blow = DamageSource::new(DamageType::MobAttack);
    let c = Content::get();
    let outcome = mob(&mut store, pair[1]).hurt(&blow, 1.0, c);
    assert!(outcome.is_some(), "the blow lands");
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    for id in pair {
      assert!(!store.mob_ref(id).in_love());
      assert_eq!(state(&store, id).day.partner, None);
      assert_eq!(points(&store, id), 12);
    }
  }

  #[test]
  fn r575_only_two_that_meet_every_condition_court() {
    // Villager document 8.4: adult, 12 food points, 6,000 ticks since the
    // last birth, and the wander activity.
    /// What a case changes in the first of the two.
    type Change = fn(&mut EntityStore, EntityId);
    let cases: [(&str, u64, bool, Change); 7] = [
      ("two that wander", 100, true, leave),
      ("unemployed at noon", 6_000, true, leave),
      ("one at work", 6_000, false, employ),
      ("one with a job, in the evening", 11_100, true, employ),
      ("a child", 100, false, |store: &mut EntityStore, id: EntityId| {
        mob(store, id).make_baby()
      }),
      ("a parent", 100, false, |store: &mut EntityStore, id: EntityId| {
        mob(store, id).breed_cooldown = 90
      }),
      ("a hungry one", 100, false, |store: &mut EntityStore, id: EntityId| {
        give(store, id, 0, (BREAD, 2))
      }),
    ];
    for (name, time, courts, alter) in cases {
      let (mut world, mut player, mut store, pair) = couple(time);
      alter(&mut store, pair[0]);
      let mut rng = Rng::new(5);
      live(&mut store, &mut world, &mut player, &mut rng, 60);
      let hearts = store.mob_ref(pair[0]).in_love();
      assert_eq!(hearts, courts, "{name}");
      assert_eq!(store.mob_ref(pair[1]).in_love(), courts, "{name}");
    }
  }

  /// Changes nothing.
  fn leave(_: &mut EntityStore, _: EntityId) {}

  /// Makes `id` a cleric.
  fn employ(store: &mut EntityStore, id: EntityId) {
    own(store, id).set_trades(cleric_trades());
  }

  #[test]
  fn r575_two_that_see_each_other_from_afar_walk_together() {
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let pair = [5.5, 12.5].map(|x| stander(&mut store, &world, x));
    for id in pair {
      give(&mut store, id, 0, (BREAD, 3));
    }
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    assert!(pair.iter().all(|&id| store.mob_ref(id).in_love()));
    assert!(store.gap_between(pair[0], pair[1]) <= MEET_RANGE);
  }

  #[test]
  fn r575_a_villager_lets_one_be_that_it_could_not_reach() {
    // It walks up to somebody behind walls, and gives in.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let id = stander(&mut store, &world, 5.5);
    let at = BlockPos::new(12, 64, 8);
    wall_in(&mut world, at);
    let errand = Errand {
      goal: Goal::Near { at, reach: BESIDE },
      purpose: Purpose::Stroll,
    };
    own(&mut store, id).day.walk.head_for(Some(errand));
    live(&mut store, &mut world, &mut player, &mut rng, 5);
    assert!(state(&store, id).day.shuns(at, world.game_time));
    // Two that did so with each other court when 200 ticks are over.
    let (mut world, mut player, mut store, [one, two]) = couple(100);
    for (id, other) in [(one, two), (two, one)] {
      let cell = feet_cell(store.entities[&other].body.pos);
      let day = &mut own(&mut store, id).day;
      day.shun(cell, 0, 200);
      // A talk would end their stand.
      day.talk_from = u64::MAX;
      assert!(store.is_out_of_reach(id, other, 199));
    }
    live(&mut store, &mut world, &mut player, &mut rng, 199);
    assert!(!store.mob_ref(one).in_love());
    live(&mut store, &mut world, &mut player, &mut rng, 41);
    assert!(store.mob_ref(one).in_love());
  }

  #[test]
  fn r575_a_bed_without_a_way_leaves_the_next_one_to_the_child() {
    // Villager document 8.4, step 3: "that can be reached".
    let (mut world, mut player, mut store, _) = couple(100);
    let mut rng = Rng::new(5);
    let closed = BlockPos::new(10, 64, 12);
    put_bed(&mut world, closed);
    wall_in(&mut world, closed);
    wall_in(&mut world, closed.add(1, 0, 0));
    let open = BlockPos::new(1, 64, 2);
    put_bed(&mut world, open);
    live(&mut store, &mut world, &mut player, &mut rng, 500);
    let ids = store.ids();
    assert_eq!(ids.len(), 3);
    assert_eq!(state(&store, ids[2]).places().bed, Some(open));
    assert!(store.has_room_at(closed, PlaceKind::Bed));
  }

  #[test]
  fn r575_many_beds_without_a_way_do_not_hold_up_a_birth() {
    // Villager document 8.4, steps 3 to 5. The field is larger than what a
    // search looks at, so each search for a closed bed meets its limit.
    let (mut world, mut player, mut store, _) = couple(100);
    let mut rng = Rng::new(5);
    let stone = BlockKind::Rock(RockKind::Stone);
    for x in 7..=14 {
      for z in 11..=16 {
        if x == 7 || x == 14 || z == 11 || z == 16 {
          put(&mut world, BlockPos::new(x, 64, z), stone);
          put(&mut world, BlockPos::new(x, 65, z), stone);
        }
      }
    }
    // 12 beds fill the walls. A villager tries one in 20 ticks, and all of
    // them are nearer than the open one.
    for x in [8, 10, 12] {
      for z in 12..=15 {
        put_bed(&mut world, BlockPos::new(x, 64, z));
      }
    }
    let open = BlockPos::new(0, 64, 0);
    put_bed(&mut world, open);
    live(&mut store, &mut world, &mut player, &mut rng, 700);
    let ids = store.ids();
    assert_eq!(ids.len(), 3, "one child");
    assert_eq!(state(&store, ids[2]).places().bed, Some(open));
  }

  #[test]
  fn r575_a_bed_counts_with_two_empty_cells_above_both_halves() {
    // Villager document 5.3.
    let (mut world, _, _) = scene(100);
    put_bed(&mut world, BEDS[0]);
    let foot = BEDS[0].add(1, 0, 0);
    assert!(is_open_above(&world, BEDS[0]));
    let stone = BlockKind::Rock(RockKind::Stone);
    for (at, open) in [
      (BEDS[0].add(0, 1, 0), false),
      (foot.add(0, 2, 0), false),
      (foot.add(0, 3, 0), true),
      (foot.add(1, 1, 0), true),
    ] {
      put(&mut world, at, stone);
      assert_eq!(is_open_above(&world, BEDS[0]), open, "{at:?}");
      put(&mut world, at, BlockKind::Air);
    }
    assert!(!is_open_above(&world, BEDS[1]), "no bed stands there");
  }

  #[test]
  fn r575_half_of_the_children_have_the_type_of_the_place() {
    // Villager document 4.3, Birth.
    let lands = [VillagerType::Desert, VillagerType::Swamp];
    let mut rng = Rng::new(3);
    let mut counts = [0, 0, 0];
    for _ in 0..4_000 {
      let slot = match heritage(lands, &mut rng) {
        None => 0,
        Some(VillagerType::Desert) => 1,
        Some(land) => {
          assert_eq!(land, VillagerType::Swamp);
          2
        }
      };
      counts[slot] += 1;
    }
    for (count, want) in counts.into_iter().zip([2_000, 1_000, 1_000]) {
      let off: i32 = count - want;
      assert!(off.abs() < 150, "{counts:?}");
    }
  }

  #[test]
  fn r575_hearts_without_a_partner_go_out() {
    // A save keeps the hearts and not the partner, whose id is new.
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world, 8.5);
    mob(&mut store, id).love_ticks = 300;
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!store.mob_ref(id).in_love());
    assert_eq!(store.len(), 1);
  }

  #[test]
  fn r575_a_child_that_grows_up_may_take_a_job() {
    // Villager document 8.5.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let lectern = BlockPos::new(12, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 8.5, 8.5);
    mob(&mut store, id).growth = -100;
    live(&mut store, &mut world, &mut player, &mut rng, 90);
    assert_eq!(state(&store, id).places().wanted, None, "a child");
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert!(!store.mob_ref(id).is_baby());
    let librarian = Job::Profession(Profession::Librarian);
    assert_eq!(state(&store, id).job(), librarian);
  }
}
