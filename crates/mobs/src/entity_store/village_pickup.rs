//! How the villagers of the store pick up food, seeds and bone meal from the
//! ground (villager document, 8.1; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{villager_food_points, villager_takes, Profession};
use haiku_core::{EntityId, Vec3};
use haiku_world::World;

use super::village_rest::wake;
use super::villagers::living_villager;
use super::EntityStore;
use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near an item lies to the feet of the villager that takes it, in cells
/// (villager document, 8.1).
const PICKUP_RANGE: f64 = 4.0;

/// Ticks between two looks of one villager at the ground (APPROX).
const PICKUP_PACE: u64 = 10;

/// The height of the head of a sleeper over the top of its bed, in blocks
/// (APPROX): its body stands upright in the bed, with its eyes perhaps in
/// the ceiling. From there it sees an item, and there others see it.
pub(super) const PILLOW: f64 = 0.3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Lets the living villagers `folk` pick up what lies within 4 cells of
  /// them and has room in their inventories (villager document, 8.1): each
  /// looks every 10 ticks, and the lower id takes first. Nothing happens
  /// while the rule `mob_griefing` is off.
  pub(super) fn villagers_pick_up(
    &mut self,
    folk: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    if !ctx.world.rules.mob_griefing {
      return;
    }
    let now = ctx.world.game_time;
    let due: Vec<EntityId> = folk
      .iter()
      .copied()
      .filter(|id| (now + u64::from(id.0)).is_multiple_of(PICKUP_PACE))
      .collect();
    if due.is_empty() {
      return;
    }
    let wares: Vec<EntityId> = self
      .entities
      .values()
      .filter(|entity| self.is_wanted(entity, true))
      .map(|entity| entity.id)
      .collect();
    for id in due {
      for &ware in &wares {
        if self.can_take(id, ware, ctx.world) {
          self.take_ware(id, ware, ctx.world);
        }
      }
    }
  }

  /// Whether `entity` is an item that can be picked up now and that a
  /// villager takes, a `farmer` or another one.
  fn is_wanted(&self, entity: &Entity, farmer: bool) -> bool {
    let EntityKind::Item(item) = &entity.kind else {
      return false;
    };
    let kind = item.stack.def(self.content).kind;
    item.pickup_delay == 0 && villager_takes(kind, farmer)
  }

  /// Whether the villager `id` takes the item entity `ware`: it lies near
  /// enough with a free line to it, and the villager has not just thrown it
  /// away itself. False when another one took it a moment ago.
  ///
  /// APPROX: the document says "within 4 cells". That is read as it stands,
  /// so the item goes into the inventory from there, but never through a
  /// wall. The line stops at what a body cannot pass, so an item between
  /// crops can be taken.
  fn can_take(&self, id: EntityId, ware: EntityId, w: &World) -> bool {
    let Some(found) = self.entities.get(&ware) else {
      return false;
    };
    let EntityKind::Item(item) = &found.kind else {
      return false;
    };
    let body = &self.entities[&id].body;
    let villager =
      living_villager(&self.entities[&id]).expect("a living villager");
    let farmer = villager.job().profession() == Some(Profession::Farmer);
    if item.thrower == Some(id)
      || !self.is_wanted(found, farmer)
      || (found.body.pos - body.pos).length() > PICKUP_RANGE
    {
      return false;
    }
    let height = if villager.is_asleep() {
      PILLOW
    } else {
      body.params.eye_height
    };
    let eye = body.pos + Vec3::new(0.0, height, 0.0);
    w.explosion_exposure(eye, found.body.aabb()) > 0.0
  }

  /// Puts as much of the item entity `ware` into the inventory of the
  /// villager `id` as fits. What does not fit stays on the ground. A sleeper
  /// that food comes to wakes (villager document, 7).
  ///
  /// # Panics
  ///
  /// When either of them is not in the store, which `can_take` has checked.
  fn take_ware(&mut self, id: EntityId, ware: EntityId, w: &mut World) {
    let c = self.content;
    let found = &self.entities[&ware];
    let there = found.chunk();
    let EntityKind::Item(item) = &found.kind else {
      panic!("a villager takes an item, not {:?}", found.kind);
    };
    let stack = item.stack.clone();
    let count = stack.count;
    let food = villager_food_points(stack.def(c).kind).is_some();
    let taker = self
      .entities
      .get_mut(&id)
      .expect("the villager is in the store");
    let here = taker.chunk();
    let EntityKind::Mob(mob) = &mut taker.kind else {
      panic!("only a villager picks up food");
    };
    let villager = mob.villager.as_mut().expect("a villager has its state");
    let rest = villager.stow(stack, c);
    if rest.as_ref().is_some_and(|rest| rest.count == count) {
      return;
    }
    if food && villager.asleep {
      wake(villager, true, &mut taker.body, w);
    }
    // Waking may put it beside its bed, in the next chunk.
    self.dirty.insert(here);
    self.dirty.insert(taker.chunk());
    let Some(rest) = rest else {
      self.remove(ware);
      return;
    };
    self.dirty.insert(there);
    match self.entities.get_mut(&ware).map(|entity| &mut entity.kind) {
      Some(EntityKind::Item(item)) => item.stack = rest,
      _ => panic!("the item still lies there"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    live, mob, put, put_bed, scene, settler, state, BED,
  };
  use crate::entity_store::village_farm::tests::farmer_trades;
  use crate::villager::Villager;
  use haiku_content::{
    BlockKind, Content, DamageSource, DamageType, FoodKind, ItemKind,
    PlaceKind, RockKind,
  };
  use haiku_core::{BlockPos, ChunkPos, Rng};
  use haiku_items::ItemStack;
  use haiku_player::Player;

  /// The food of the tests.
  const BREAD: ItemKind = ItemKind::Food(FoodKind::Bread);

  /// Lays `count` items of `kind` at the point `at`, where they stay. They
  /// can be picked up 10 ticks later.
  fn lay(
    store: &mut EntityStore,
    kind: ItemKind,
    count: u8,
    at: Vec3,
  ) -> EntityId {
    let stack = ItemStack::of(kind, count, Content::get());
    store.throw_item(stack, at, Vec3::ZERO, None)
  }

  /// A villager that stands at (8.5, 64, 8.5) for the time of a test.
  fn stander(store: &mut EntityStore, world: &World) -> EntityId {
    let id = settler(store, world, 8.5, 8.5);
    own(store, id).day.idle_until = u64::MAX;
    own(store, id).day.activity = Some(haiku_content::Activity::Wander);
    id
  }

  /// The villager's state of `id` for writing.
  fn own(store: &mut EntityStore, id: EntityId) -> &mut Villager {
    mob(store, id).villager.as_mut().expect("a villager")
  }

  /// The items of `kind` that `id` holds.
  fn held(store: &EntityStore, id: EntityId, kind: ItemKind) -> u32 {
    state(store, id).count_of(kind, Content::get())
  }

  /// Runs 25 ticks: the 10 after which an item can be taken, and one look
  /// of each villager at the ground.
  fn wait(store: &mut EntityStore, world: &mut World, player: &mut Player) {
    live(store, world, player, &mut Rng::new(5), 25);
  }

  #[test]
  fn r575_a_villager_picks_up_food_within_4_cells() {
    // Villager document 8.1.
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world);
    let near = lay(&mut store, BREAD, 3, Vec3::new(12.4, 64.0, 8.5));
    let far = lay(&mut store, BREAD, 5, Vec3::new(4.4, 64.0, 8.5));
    let other =
      lay(&mut store, ItemKind::Stick, 1, Vec3::new(9.5, 64.0, 8.5));
    live(&mut store, &mut world, &mut player, &mut Rng::new(5), 9);
    assert_eq!(held(&store, id, BREAD), 0, "a new item waits");
    store.take_dirty_chunks();
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, BREAD), 3);
    assert!(store.get(near).is_none(), "it is gone from the ground");
    assert!(store.get(far).is_some(), "4.1 cells away");
    assert!(store.get(other).is_some(), "a stick is nothing to it");
    let home = ChunkPos::new(0, 0);
    assert_eq!(store.take_dirty_chunks(), vec![home], "it is saved");
  }

  #[test]
  fn r575_nothing_is_taken_through_a_wall_or_against_the_rule() {
    // Villager document 8.1: "If the world setting that lets creatures
    // change the world is off, villagers neither pick up items nor harvest."
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world);
    let stone = BlockKind::Rock(RockKind::Stone);
    for (y, z) in [(64, 7), (64, 8), (64, 9), (65, 7), (65, 8), (65, 9)] {
      put(&mut world, BlockPos::new(10, y, z), stone);
    }
    lay(&mut store, BREAD, 1, Vec3::new(11.5, 64.0, 8.5));
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, BREAD), 0, "behind the wall");
    lay(&mut store, BREAD, 1, Vec3::new(6.5, 64.0, 8.5));
    world.rules.mob_griefing = false;
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, BREAD), 0, "the rule is off");
    world.rules.mob_griefing = true;
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, BREAD), 1);
  }

  #[test]
  fn r575_what_has_no_room_stays_on_the_ground() {
    let c = Content::get();
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world);
    for i in 0..8 {
      let count = if i == 7 { 60 } else { 64 };
      let full = ItemStack::of(ItemKind::Wheat, count, c);
      *own(&mut store, id).pack.slot_mut(i) = Some(full);
    }
    let at = Vec3::new(9.5, 64.0, 8.5);
    let wheat = lay(&mut store, ItemKind::Wheat, 10, at);
    let bread = lay(&mut store, BREAD, 2, at);
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, ItemKind::Wheat), 8 * 64);
    let left = |store: &EntityStore, id: EntityId| {
      match store.get(id).map(|entity| &entity.kind) {
        Some(EntityKind::Item(item)) => item.stack.count,
        _ => 0,
      }
    };
    assert_eq!(left(&store, wheat), 6, "4 of 10 had room");
    assert_eq!(left(&store, bread), 2, "no slot is free");
  }

  #[test]
  fn r575_bone_meal_is_for_farmers_and_no_one_takes_his_own_gift_back() {
    let c = Content::get();
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world);
    let at = Vec3::new(9.5, 64.0, 8.5);
    lay(&mut store, ItemKind::BoneMeal, 1, at);
    let gift = ItemStack::of(BREAD, 1, c);
    store.throw_item(gift, at, Vec3::ZERO, Some(id));
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, ItemKind::BoneMeal), 0, "no farmer");
    assert_eq!(held(&store, id, BREAD), 0, "it has just thrown it");
    own(&mut store, id).set_trades(farmer_trades());
    // The mark of the thrower lasts 40 ticks.
    wait(&mut store, &mut world, &mut player);
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, ItemKind::BoneMeal), 1);
    assert_eq!(held(&store, id, BREAD), 1);
  }

  #[test]
  fn r575_food_wakes_a_sleeper_and_seeds_do_not() {
    // Villager document 7: "food is thrown to it".
    let (mut world, mut player, mut store) = scene(13_000);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 6.5, 9.5);
    assert!(store.claims.take(BED, PlaceKind::Bed.room(), id));
    own(&mut store, id).places.bed = Some(BED);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    assert!(state(&store, id).is_asleep(), "it went to bed");
    let seeds = ItemKind::Seeds(haiku_content::SeedKind::Wheat);
    let beside = Vec3::new(3.5, 64.0, 14.5);
    lay(&mut store, seeds, 1, beside);
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, seeds), 1);
    assert!(state(&store, id).is_asleep());
    lay(&mut store, BREAD, 1, beside);
    wait(&mut store, &mut world, &mut player);
    assert_eq!(held(&store, id, BREAD), 1);
    assert!(!state(&store, id).is_asleep(), "it stays up for a while");
    live(&mut store, &mut world, &mut player, &mut rng, 900);
    assert!(state(&store, id).is_asleep(), "it goes back to bed");
  }

  #[test]
  fn r575_a_dead_villager_drops_nothing_of_what_it_held() {
    // Villager document 4.2: "its inventory is lost".
    let (mut world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world);
    let bread = ItemStack::of(BREAD, 5, Content::get());
    *own(&mut store, id).pack.slot_mut(0) = Some(bread);
    let mut rng = Rng::new(9);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let harm = DamageSource::new(DamageType::Generic);
    let outcome = store.hurt(id, &harm, 100.0, &mut ctx);
    assert!(outcome.is_some_and(|out| out.killed));
    assert_eq!(store.len(), 1, "only the body is left");
  }
}
