//! How two villagers of the store meet and talk: they share food and pass
//! on what they think of the player (villager document, 8.3 and 9.2; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Activity, MEAL_POINTS, PLENTY_POINTS};
use haiku_core::{EntityId, Vec3};
use haiku_items::ItemStack;
use haiku_world::World;

use super::village_day::{activity_now, wanders};
use super::village_farm::is_farmer;
use super::village_opinions::eyes_meet;
use super::EntityStore;
use crate::golem_call::GolemCall;
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two looks of one villager for somebody to turn to
/// (APPROX).
const MEET_PACE: u64 = 40;

/// How near two villagers stand to talk or to court, in blocks (APPROX).
/// One that walked up to another is never farther from it than 2.6.
pub(super) const MEET_RANGE: f64 = 3.0;

/// Ticks for which two that talk stand and look at each other (APPROX).
const TALK_TICKS: u64 = 40;

/// Ticks after a talk before a villager talks again (villager document,
/// 9.2, marked (V) there). The document counts the exchanges of opinions
/// with it; that food is shared in the same talks is APPROX.
const TALK_PAUSE: u64 = 1_200;

/// The share of the way to its goal that a thrown item flies in its first
/// tick (APPROX). It falls from the eyes of an adult to its feet in 9 ticks
/// and slides a little, so it comes to rest about where it was thrown to.
const TOSS_SHARE: f64 = 0.1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Lets the living villagers `folk` talk, two at a time (villager
  /// document, 9.2: "during the wander and gather activities"). Each looks
  /// every 40 ticks for the nearest one that it sees and that would talk
  /// too, and the lower id looks first.
  pub(super) fn villagers_talk(
    &mut self,
    folk: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    if !folk.iter().any(|&id| looks_round(id, now)) {
      return;
    }
    let mut free: Vec<EntityId> = folk
      .iter()
      .copied()
      .filter(|&id| self.would_talk(id, ctx))
      .collect();
    let first: Vec<EntityId> = free
      .iter()
      .copied()
      .filter(|&id| looks_round(id, now))
      .collect();
    for id in first {
      // Another one may have talked to it a moment ago.
      if !free.contains(&id) {
        continue;
      }
      let other = self.nearest_seen(id, &free, MEET_RANGE, ctx.world);
      if let Some(other) = other {
        free.retain(|&one| one != id && one != other);
        self.talk(id, other, ctx);
      }
    }
  }

  /// Whether the villager `id` would talk now: its last talk was long
  /// enough ago, it wanders or gathers, and nothing else keeps it, such as
  /// a courtship or the way to a place of its own.
  ///
  /// APPROX: children take part, and can hold the food until they are
  /// grown.
  fn would_talk(&self, id: EntityId, ctx: &MobTickContext<'_>) -> bool {
    let villager = self.villager(id);
    let child = self.mob_ref(id).is_baby();
    let activity = activity_now(ctx.world, child);
    ctx.world.game_time >= villager.day.talk_from
      && (activity == Activity::Gather || wanders(villager, activity))
      && villager.day.partner.is_none()
      && !villager.day.walk.is_bound()
      && self.is_at_ease(id, ctx.player)
  }

  /// One talk of the villagers `one` and `two`: both hear what the other
  /// thought of the player before, and one may give food to the other. Then
  /// they call for an iron golem (13.3; R576): `two` when the call of `one`
  /// did not work (APPROX: "a villager tries ... each time").
  ///
  /// The document passes on up to 10 entries drawn at random. There is one
  /// player, of whom there are 4 at most to tell, so all of them are told.
  fn talk(
    &mut self,
    one: EntityId,
    two: EntityId,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    self.face_to_face(one, two, now + TALK_TICKS);
    let (word, answer) =
      (self.villager(one).opinion(), self.villager(two).opinion());
    for (id, heard) in [(one, answer), (two, word)] {
      let villager = self.villager_mut(id);
      villager.day.talk_from = now + TALK_PAUSE;
      if villager.hear(heard, now) {
        self.mark_home(id);
      }
    }
    let ways = [(one, two), (two, one)];
    for (giver, taker) in ways {
      if let Some(food) = self.food_from(giver, taker) {
        self.hand_over(giver, taker, food);
        break;
      }
    }
    for (giver, taker) in ways {
      if let Some(wheat) = self.wheat_from(giver, taker) {
        self.hand_over(giver, taker, wheat);
        break;
      }
    }
    if !self.call_golem(one, GolemCall::Talking, ctx) {
      self.call_golem(two, GolemCall::Talking, ctx);
    }
  }

  /// Takes out of the inventory of `giver` the food that it gives to
  /// `taker`: it is a farmer or holds at least 24 food points, and the
  /// other holds fewer than 12 (villager document, 8.3).
  fn food_from(
    &mut self,
    giver: EntityId,
    taker: EntityId,
  ) -> Option<ItemStack> {
    let c = self.content;
    let hungry =
      self.villager(taker).food_points(c) < u32::from(MEAL_POINTS);
    let from = self.villager(giver);
    let rich = is_farmer(from) || from.food_points(c) >= PLENTY_POINTS;
    if !(hungry && rich) {
      return None;
    }
    self.villager_mut(giver).spare_food(c)
  }

  /// Takes out of the inventory of the farmer `giver` the wheat that it
  /// gives to the farmer `taker` (villager document, 8.3; that only farmers
  /// receive it is marked (V) there). `None` for any other two.
  fn wheat_from(
    &mut self,
    giver: EntityId,
    taker: EntityId,
  ) -> Option<ItemStack> {
    let c = self.content;
    if !is_farmer(self.villager(taker)) || !is_farmer(self.villager(giver)) {
      return None;
    }
    self.villager_mut(giver).spare_wheat(c)
  }

  /// Throws `stack`, which `giver` has taken out of its inventory, to the
  /// feet of `taker`, which picks it up like anything else (8.1).
  fn hand_over(
    &mut self,
    giver: EntityId,
    taker: EntityId,
    stack: ItemStack,
  ) {
    self.mark_home(giver);
    let to = self.entities[&taker].body.pos;
    self.toss(giver, stack, to);
  }

  /// Throws `stack` from the eyes of the villager `id` to the point `to` on
  /// the ground. The thrower does not take it back for 40 ticks, and nobody
  /// takes it for 10.
  pub(super) fn toss(&mut self, id: EntityId, stack: ItemStack, to: Vec3) {
    let body = &self.entities[&id].body;
    let eye = body.pos + Vec3::new(0.0, body.params.eye_height, 0.0);
    let way = to - eye;
    let velocity = Vec3::new(way.x, 0.0, way.z) * TOSS_SHARE;
    self.throw_item(stack, eye, velocity, Some(id));
  }

  /// Has the villagers `one` and `two` stand and look at each other until
  /// the time `until`.
  pub(super) fn face_to_face(
    &mut self,
    one: EntityId,
    two: EntityId,
    until: u64,
  ) {
    let feet = [one, two].map(|id| self.entities[&id].body.pos);
    for (id, other) in [(one, feet[1]), (two, feet[0])] {
      let day = &mut self.villager_mut(id).day;
      day.stay(until);
      day.facing = Some(other);
    }
  }

  /// The nearest of the villagers `others` that is at most `reach` blocks
  /// from the villager `id` and that it sees, the lower id on a tie. It is
  /// not `id` itself.
  pub(super) fn nearest_seen(
    &self,
    id: EntityId,
    others: &[EntityId],
    reach: f64,
    w: &World,
  ) -> Option<EntityId> {
    let body = &self.entities[&id].body;
    let away = |other: EntityId| {
      (self.entities[&other].body.pos - body.pos).length()
    };
    let mut near: Vec<EntityId> = others
      .iter()
      .copied()
      .filter(|&other| other != id && away(other) <= reach)
      .collect();
    near.sort_by(|&a, &b| away(a).total_cmp(&away(b)));
    near
      .into_iter()
      .find(|other| eyes_meet(w, body, &self.entities[other].body))
  }
}

/// Whether the villager `id` looks for somebody to turn to at the time
/// `now`: another one to talk to or to court, or the player to thank. The
/// villagers take turns, so that a village does not look all at once.
pub(super) fn looks_round(id: EntityId, now: u64) -> bool {
  (now + u64::from(id.0)).is_multiple_of(MEET_PACE)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    live, mob, put, scene, settler, state,
  };
  use crate::entity_store::village_farm::tests::farmer_trades;
  use crate::villager::opinion_kind::OpinionKind;
  use crate::villager::tests::cleric_trades;
  use crate::villager::Villager;
  use haiku_content::{
    BlockKind, Content, FoodKind, ItemKind, RockKind,
  };
  use haiku_core::{BlockPos, Direction, Rng};
  use haiku_items::TradeList;

  /// The food of the tests.
  const BREAD: ItemKind = ItemKind::Food(FoodKind::Bread);

  /// The villager's state of `id` for writing.
  pub(crate) fn own(store: &mut EntityStore, id: EntityId) -> &mut Villager {
    mob(store, id).villager.as_mut().expect("a villager")
  }

  /// Puts `count` items of `kind` into the slot `slot` of `id`.
  pub(crate) fn give(
    store: &mut EntityStore,
    id: EntityId,
    slot: usize,
    (kind, count): (ItemKind, u8),
  ) {
    let stack = ItemStack::of(kind, count, Content::get());
    *own(store, id).pack.slot_mut(slot) = Some(stack);
  }

  /// A villager with its feet at (`x`, 64, 8.5) that stands there for the
  /// time of a test, as long as nobody turns to it.
  pub(crate) fn stander(
    store: &mut EntityStore,
    world: &World,
    x: f64,
  ) -> EntityId {
    let id = settler(store, world, x, 8.5);
    let day = &mut own(store, id).day;
    day.activity = Some(activity_now(world, false));
    day.idle_until = u64::MAX;
    id
  }

  /// The items of `kind` that `id` holds.
  fn held(store: &EntityStore, id: EntityId, kind: ItemKind) -> u32 {
    state(store, id).count_of(kind, Content::get())
  }

  /// Whether two villagers with the trades `lists` that stand 2.8 blocks
  /// apart talk within 60 ticks from the time `time` on. A `wall` may stand
  /// between them.
  fn talks(time: u64, lists: [Option<TradeList>; 2], wall: bool) -> bool {
    let (mut world, mut player, mut store) = scene(time);
    if wall {
      for z in 7..=9 {
        for y in 64..=65 {
          let stone = BlockKind::Rock(RockKind::Stone);
          put(&mut world, BlockPos::new(9, y, z), stone);
        }
      }
    }
    let pair = [7.6, 10.4].map(|x| stander(&mut store, &world, x));
    for (id, list) in pair.into_iter().zip(lists) {
      if let Some(list) = list {
        own(&mut store, id).set_trades(list);
      }
    }
    live(&mut store, &mut world, &mut player, &mut Rng::new(5), 60);
    let spoke = pair.map(|id| state(&store, id).day.talk_from > 0);
    assert_eq!(spoke[0], spoke[1], "it takes two to talk");
    spoke[0]
  }

  #[test]
  fn r575_villagers_talk_while_they_wander_or_gather() {
    // Villager document 9.2 and 7: unemployed villagers wander during work.
    let worker = || Some(cleric_trades());
    assert!(talks(100, [None, None], false));
    assert!(talks(100, [worker(), worker()], false));
    assert!(!talks(100, [None, None], true), "through a wall");
    assert!(talks(2_500, [None, None], false));
    assert!(!talks(2_500, [worker(), None], false), "one is at work");
    assert!(talks(9_100, [worker(), worker()], false));
    assert!(!talks(12_100, [None, None], false), "it is night");
  }

  #[test]
  fn r575_an_opinion_passes_on_once_in_1200_ticks() {
    // Villager document 9.2: anger loses 20 on the way.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let one = stander(&mut store, &world, 8.5);
    let two = stander(&mut store, &world, 10.5);
    own(&mut store, one).judge(OpinionKind::Anger, 25, 0);
    store.take_dirty_chunks();
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    let anger = |store: &EntityStore, id: EntityId| {
      state(store, id).opinion().value(OpinionKind::Anger)
    };
    assert_eq!((anger(&store, one), anger(&store, two)), (25, 5));
    assert_eq!(store.take_dirty_chunks().len(), 1, "it is saved");
    // They turned to each other.
    let yaw = store.get(one).expect("in the store").body.yaw;
    assert_eq!(Direction::from_yaw(yaw), Direction::East);
    // They stay together, and have nothing to say for a while.
    own(&mut store, one).judge(OpinionKind::Anger, 100, 0);
    for id in [one, two] {
      own(&mut store, id).day.idle_until = u64::MAX;
    }
    live(&mut store, &mut world, &mut player, &mut rng, 1_150);
    assert_eq!(anger(&store, two), 5);
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    assert_eq!(anger(&store, two), 105);
  }

  #[test]
  fn r575_a_villager_with_plenty_feeds_a_hungry_one() {
    // Villager document 8.3: half of a stack that is more than half full.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let rich = stander(&mut store, &world, 8.5);
    let poor = stander(&mut store, &world, 10.5);
    give(&mut store, rich, 0, (BREAD, 40));
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    assert_eq!(held(&store, rich, BREAD), 20);
    assert_eq!(held(&store, poor, BREAD), 20);
  }

  #[test]
  fn r575_who_gives_and_who_takes_follows_the_points() {
    // Villager document 8.3.
    let (world, _, mut store) = scene(100);
    let carrot = ItemKind::Food(FoodKind::Carrot);
    let one = stander(&mut store, &world, 8.5);
    let two = stander(&mut store, &world, 10.5);
    let count = |stack: Option<ItemStack>| stack.map(|stack| stack.count);
    give(&mut store, one, 0, (carrot, 26));
    assert_eq!(count(store.food_from(one, two)), Some(2), "26 points");
    give(&mut store, one, 0, (carrot, 26));
    give(&mut store, two, 0, (BREAD, 3));
    assert_eq!(count(store.food_from(one, two)), None, "it has 12 points");
    // A farmer gives with fewer points too, but never its last 24 items.
    own(&mut store, two).pack.take_one(0).expect("a bread");
    give(&mut store, one, 0, (carrot, 20));
    assert_eq!(count(store.food_from(one, two)), None, "20 points");
    own(&mut store, one).set_trades(farmer_trades());
    assert_eq!(count(store.food_from(one, two)), None, "none to spare");
  }

  #[test]
  fn r575_a_farmer_gives_wheat_to_farmers_only() {
    // Villager document 8.3.
    for (other, given) in [(farmer_trades(), 20), (cleric_trades(), 0)] {
      let (mut world, mut player, mut store) = scene(100);
      let mut rng = Rng::new(5);
      let farmer = stander(&mut store, &world, 8.5);
      let taker = stander(&mut store, &world, 10.5);
      own(&mut store, farmer).set_trades(farmer_trades());
      own(&mut store, taker).set_trades(other);
      give(&mut store, farmer, 0, (ItemKind::Wheat, 40));
      live(&mut store, &mut world, &mut player, &mut rng, 60);
      assert_eq!(held(&store, taker, ItemKind::Wheat), given);
      assert_eq!(held(&store, farmer, ItemKind::Wheat), 40 - given);
    }
  }
}
