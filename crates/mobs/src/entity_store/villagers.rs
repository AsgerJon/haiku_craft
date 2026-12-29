//! The villagers in the entity store: their tick, the biome type they get,
//! the size of their children, and how their claims outlast a save (villager
//! document, sections 4 and 5; R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  MobKind, PlaceKind, Profession, VillagerType, PLACE_RANGE,
};
use haiku_core::{Aabb, BlockPos, ChunkPos, EntityId};
use haiku_items::{Menu, TradeList, RISE_DELAY_TICKS};
use haiku_player::{Body, BodyParams, Player};
use haiku_world::World;

use super::village_rest::sleep_on;
use super::village_shelter::bed_is_exposed;
use super::EntityStore;
use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::item_entity::is_tangible;
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::nav_view::NavView;
use crate::stand::Stand;
use crate::stride::Stride;
use crate::villager::held_places::HeldPlaces;
use crate::villager::opinion_kind::OpinionKind;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Whether the cell `pos` lies in a village: a bed, job site or bell is
  /// claimed in its section or in one of the 26 around it (villager
  /// document, 5.5; R574).
  pub fn is_village(&self, pos: BlockPos) -> bool {
    self.claims.is_village(pos.section())
  }

  /// The claimed place nearest to `from`, ties by x, y, z, whoever holds
  /// it: where a villager outside a village walks back to (5.5; R574).
  pub fn nearest_claimed_place(&self, from: BlockPos) -> Option<BlockPos> {
    self.claims.nearest(from)
  }

  /// Whether one more villager can claim the place of `kind` at `at` (5.1;
  /// R574). It says nothing about the block, which `World::place_at` knows.
  pub fn has_room_at(&self, at: BlockPos, kind: PlaceKind) -> bool {
    self.claims.has_room(at, kind.room())
  }

  /// Whether an adult of `profession` within `PLACE_RANGE` cells of the job
  /// site `at` has no job site and is on its way to none. An unemployed
  /// villager leaves such a site to it and gives up a provisional claim on
  /// it (5.2, marked (V) there; R574).
  ///
  /// It walks over all entities, so ask it when a villager looks for a
  /// site and not in every tick.
  pub fn site_is_wanted(
    &self,
    at: BlockPos,
    profession: Profession,
  ) -> bool {
    let reach = i64::from(PLACE_RANGE) * i64::from(PLACE_RANGE);
    self.entities.values().any(|entity| {
      let EntityKind::Mob(mob) = &entity.kind else {
        return false;
      };
      let Some(villager) = living_villager(entity) else {
        return false;
      };
      let held = villager.places();
      let feet = BlockPos::containing(entity.body.pos);
      !mob.is_baby()
        && villager.job().profession() == Some(profession)
        && held.site.is_none()
        && held.wanted.is_none()
        && feet.distance_sq(at) <= reach
    })
  }

  /// The start of a tick for all villagers: the claims end on every place
  /// whose block went away since the last tick (5.4), so that others can
  /// claim what stands there now, the searches for a way have a new
  /// allowance, and the creatures that look for one another are counted
  /// (R576). The switch "Smarter villagers" is read here for the whole tick
  /// (section 2; R577). With it on the store also notes who stands where,
  /// and has two villagers swap beds (16.6 and 16.7), and sees at which of
  /// them the player looks (16.9). The doors that they moved are put back
  /// (16.4).
  pub(super) fn begin_villagers(&mut self, ctx: &mut MobTickContext<'_>) {
    for at in ctx.world.take_lost_places() {
      self.claims.drop_place(at);
    }
    let careful = ctx.world.rules.smarter_villagers;
    self.desk.open(ctx.world.game_time, careful);
    self.census.take(self.entities.values(), self.content);
    self.regarded = if careful {
      self.villager_in_view(ctx.player, ctx.world)
    } else {
      None
    };
    if careful && !self.census.villagers.is_empty() {
      let user = is_tangible(ctx.player).then_some(ctx.player.body.pos);
      self.crowd.take(self.entities.values(), user);
    } else {
      self.crowd.clear();
    }
    self.mind_doors(ctx);
    self.swap_beds(ctx.world);
  }

  /// The part of a tick that only a living villager has, before
  /// `Mob::tick` moves its body by the stride that is left here.
  ///
  /// A villager of a save from before R574 gets the biome type of the place
  /// where it stands (4.3; APPROX: where it was made is not known). The
  /// body takes the size of its age (4.2) and feels the water it is in,
  /// which other creatures do not. Its opinions lose their share of each day
  /// (9.1), and it looks for an iron golem (13.3; R576). Then it sees which
  /// places it lost, and it sleeps, flees (13.1; R576) or waits for the end
  /// of the danger (16.8; R577), hides (13.2; R576), serves its customer,
  /// stands for one that looks at it (16.9; R577), or follows the timetable
  /// (7), in this order. At the end it sees whether it can still get to its
  /// places (16.5; R577).
  ///
  /// # Panics
  ///
  /// When the villager stands in an unloaded chunk, which the ticking set
  /// rules out (R57).
  pub(super) fn live_villager(
    &mut self,
    id: EntityId,
    mob: &mut Mob,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let here = BlockPos::containing(body.pos);
    let mut unsaved = settle_land(mob, here, ctx.world);
    let def = self.content.mob(mob.kind);
    let child = mob.is_baby();
    fit_body(body, Mob::body_params(def, child), ctx.world);
    body.prev_yaw = body.yaw;
    body.update_fluids(ctx.world);
    let mut state = mob.villager.take().expect("a villager has its state");
    let villager = &mut *state;
    let struck = std::mem::take(&mut villager.day.struck);
    let before = (villager.places, villager.asleep, villager.last_slept);
    let now = ctx.world.game_time;
    if villager.fade(now) {
      villager.day.unsaved = true;
    }
    villager.day.angry_ticks = villager.day.angry_ticks.saturating_sub(1);
    self.look_for_golem(villager, body.pos, now);
    let customer = serves(id, ctx.player);
    if customer {
      villager.day.rise_at = None;
    } else if raise_level(villager, ctx) {
      mob.cheer();
    }
    self.check_places(id, villager, body, ctx);
    // A thunderstorm drives it from a bed under the open sky (16.8; R577).
    let exposed =
      self.is_stormy(ctx.world) && bed_is_exposed(villager, ctx.world);
    let bedtime = self.is_bedtime(child, ctx.world) && !exposed;
    villager.day.attends = false;
    let stride = if sleep_on(villager, (bedtime, struck), body, ctx) {
      Stride::default()
    } else if self.takes_fright((id, struck), villager, body, ctx.world)
      || villager.waits_out()
    {
      self.flee(id, villager, body, ctx)
    } else if villager.is_hiding() {
      self.hide(id, villager, body, ctx)
    } else if customer {
      villager.day.rest(now);
      let look = Some(ctx.player.body.pos);
      Stride {
        look,
        ..Stride::default()
      }
    } else if self.minds_player(id, villager, ctx.player, now) {
      // It stops where it is and keeps its errand for later.
      villager.day.attends = true;
      Stride {
        look: Some(ctx.player.body.pos),
        ..Stride::default()
      }
    } else {
      self.look_for_places(id, villager, child, body, ctx);
      self.take_site(id, villager, body, ctx);
      self.follow_day(id, villager, child, body, ctx)
    };
    if villager.day.walk.owes_a_door() {
      if self.desk.is_careful() {
        self.watch_doors(id, villager);
      } else {
        self.shut_doors(villager, body, ctx);
      }
    }
    self.mind_ways(id, villager, body, ctx);
    let cell = BlockPos::containing(body.pos);
    let view = NavView::new(ctx.world);
    let swim = body.in_water && view.is_deep(cell);
    // One that hangs on a ladder and does not climb holds on to it (R577).
    let hangs = self.desk.is_careful()
      && stride.lift.is_none()
      && Stand::hanging(&view, body).is_some();
    let lift = if hangs { Some(0.0) } else { stride.lift };
    villager.day.stride = Some(Stride {
      swim,
      lift,
      ..stride
    });
    unsaved |= std::mem::take(&mut villager.day.unsaved);
    let after = (villager.places, villager.asleep, villager.last_slept);
    if unsaved || before != after {
      self.dirty.insert(cell.chunk());
    }
    mob.villager = Some(state);
  }

  /// Ends a visit to the villager `id` at the game time `now`: takes its
  /// trades back as `set_trades` does, and raises what it thinks of the
  /// player's business by `business` (villager document, 9.1 and 10.4, step
  /// 3), which lowers the prices of the next visit (R575). The level that
  /// the visit earned rises 40 ticks later in the villager's own tick (6.3).
  /// Returns false, and changes nothing, when `set_trades` does.
  pub fn end_trade(
    &mut self,
    id: EntityId,
    list: TradeList,
    business: u32,
    now: u64,
  ) -> bool {
    if !self.set_trades(id, list) {
      return false;
    }
    let kind = OpinionKind::Business;
    self.villager_mut(id).judge(kind, business, now);
    true
  }

  /// What the villagers of `ids` do when all of them have had their own
  /// tick, so that each finds the others in the store (R575): they pick up
  /// what lies around them, talk, court, and give to the Hero of the
  /// Village. Then those that are in each other's way part (16.6; R577).
  /// `ids` are the entities that ticked. Without a villager among them
  /// nothing happens, and no random number is drawn.
  pub(super) fn settle_villagers(
    &mut self,
    ids: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    let folk: Vec<EntityId> = ids
      .iter()
      .copied()
      .filter(|id| {
        self.entities.get(id).and_then(living_villager).is_some()
      })
      .collect();
    if folk.is_empty() {
      return;
    }
    self.villagers_pick_up(&folk, ctx);
    self.villagers_talk(&folk, ctx);
    self.villagers_court(&folk, ctx);
    self.villagers_thank_hero(&folk, ctx);
    self.part_villagers(&folk, ctx);
  }

  /// The creature `id`.
  ///
  /// # Panics
  ///
  /// When `id` is no creature of the store.
  pub(super) fn mob_ref(&self, id: EntityId) -> &Mob {
    match &self.entities[&id].kind {
      EntityKind::Mob(mob) => mob,
      other => panic!("{other:?} is no creature"),
    }
  }

  /// The state of the living villager `id`.
  ///
  /// # Panics
  ///
  /// When `id` is no living villager of the store.
  pub(super) fn villager(&self, id: EntityId) -> &Villager {
    living_villager(&self.entities[&id]).expect("a living villager")
  }

  /// The state of the villager `id` for writing.
  ///
  /// # Panics
  ///
  /// When `id` is no villager of the store.
  pub(super) fn villager_mut(&mut self, id: EntityId) -> &mut Villager {
    self
      .mob_mut(id)
      .and_then(|mob| mob.villager.as_deref_mut())
      .expect("a villager has its state")
  }

  /// Marks the chunk of the entity `id`, whose saved state has changed.
  ///
  /// # Panics
  ///
  /// When `id` is not in the store.
  pub(super) fn mark_home(&mut self, id: EntityId) {
    let chunk = self.entities[&id].chunk();
    self.dirty.insert(chunk);
  }

  /// Whether the living villager `id` is free to turn to somebody: it is
  /// awake, neither runs from anything nor hides (R576), neither serves the
  /// player nor stands still for him (16.9; R577), and makes way for nobody
  /// (16.6; R577).
  ///
  /// # Panics
  ///
  /// When `id` is no living villager of the store.
  pub(super) fn is_at_ease(&self, id: EntityId, player: &Player) -> bool {
    let villager = self.villager(id);
    let alarmed = villager.is_panicking() || villager.is_hiding();
    let minds = villager.day.attends || serves(id, player);
    // One that makes way for another one has no time until that one is past:
    // a talk or a courtship would stop it in the way (16.6; R577).
    let yields = villager.day.yields.is_some();
    !alarmed && !villager.asleep && !minds && !yields
  }

  /// Releases every claim of the villager `id`, which has just died (5.4),
  /// and lets it forget its places. Does nothing for another entity.
  pub(super) fn bury_claims(&mut self, id: EntityId) {
    let held = match self.mob_mut(id).map(|mob| &mut mob.villager) {
      Some(Some(villager)) => std::mem::take(&mut villager.places),
      _ => return,
    };
    self.release_all(held, id);
  }

  /// Ends the claims of `entity`, which has left the store for good.
  pub(super) fn release_claims(&mut self, entity: &Entity) {
    self.release_all(places_of(entity), entity.id);
  }

  /// Keeps the claims of `entity`, which leaves the store with the chunk
  /// `chunk`, until that chunk comes back (R574).
  pub(super) fn shelve_claims(&mut self, entity: &Entity, chunk: ChunkPos) {
    self.claims.shelve(places_of(entity), entity.id, chunk);
  }

  /// Gives `entity`, which has just been read from its chunk, its claims
  /// again (R574). The claims that waited for the villagers of that chunk
  /// end first. A place that is full by now is lost, and with it the job of
  /// a villager that has never traded (6.2).
  ///
  /// APPROX: the villager that is there first keeps the place. That happens
  /// only after a restart, which forgets the claims of the chunks that are
  /// not loaded, or when the block was replaced meanwhile.
  pub(super) fn reclaim_places(&mut self, entity: &mut Entity) {
    let (id, chunk) = (entity.id, entity.chunk());
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return;
    };
    let Some(villager) = &mut mob.villager else {
      return;
    };
    self.claims.unshelve(chunk);
    for (at, room) in villager.places().claims() {
      if !self.claims.take(at, room, id) {
        villager.lose_place(at);
        self.dirty.insert(chunk);
      }
    }
  }

  /// Ends the claims of the villager `id` on the places `held`.
  fn release_all(&mut self, held: HeldPlaces, id: EntityId) {
    for (at, _) in held.claims() {
      self.claims.release(at, id);
    }
  }
}

/// Raises the career level of the villager by one when a level is due and
/// it has waited its 40 ticks since the trading screen closed (villager
/// document, 6.3). A second level that is due waits as long again. Returns
/// whether the level rose.
///
/// The wait is not saved: a villager that is loaded with a level due waits
/// from its first tick.
fn raise_level(
  villager: &mut Villager,
  ctx: &mut MobTickContext<'_>,
) -> bool {
  if !villager.trades().is_some_and(TradeList::rise_due) {
    villager.day.rise_at = None;
    return false;
  }
  let next = ctx.world.game_time + u64::from(RISE_DELAY_TICKS);
  if ctx.world.game_time < *villager.day.rise_at.get_or_insert(next) {
    return false;
  }
  villager.day.rise_at = Some(next);
  villager.day.unsaved = true;
  let switches = ctx.world.rules.trade_switches();
  villager.rise(switches, ctx.world.content(), ctx.rng)
}

/// Whether the player has the trading screen of the villager `id` open.
pub(super) fn serves(id: EntityId, player: &Player) -> bool {
  player
    .menu
    .as_ref()
    .and_then(Menu::trade_visit)
    .is_some_and(|visit| visit.trader == id)
}

/// The state of the creature `entity` when it is a living villager. A
/// zombie villager has such a state and is none (R576).
pub(super) fn living_villager(entity: &Entity) -> Option<&Villager> {
  match &entity.kind {
    EntityKind::Mob(mob)
      if mob.kind == MobKind::Villager && mob.health > 0.0 =>
    {
      mob.villager()
    }
    _ => None,
  }
}

/// The places that the creature of `entity` believes to hold, none when it
/// is no villager.
fn places_of(entity: &Entity) -> HeldPlaces {
  if let EntityKind::Mob(mob) = &entity.kind {
    if let Some(villager) = mob.villager() {
      return villager.places();
    }
  }
  HeldPlaces::default()
}

/// Gives the villager or zombie villager `mob` the biome type of the biome
/// at `at`, unless it has one already (villager document, 4.3; R574).
/// Returns whether it got one, which is false for every other creature.
///
/// # Panics
///
/// When the chunk of `at` is not loaded.
pub(super) fn settle_land(mob: &mut Mob, at: BlockPos, w: &World) -> bool {
  let Some(villager) = &mut mob.villager else {
    return false;
  };
  if villager.land().is_some() {
    return false;
  }
  let biome = w
    .biome(at)
    .expect("a villager stands in a loaded chunk");
  villager.settle(VillagerType::of_biome(biome));
  true
}

/// Gives `body` the size of `want`, for a villager that is born or grows up
/// (villager document, 4.2; R574).
///
/// APPROX: the document does not say what happens in a space too low or too
/// narrow for an adult. It stays small there and tries again in each tick,
/// so that no wall takes it in.
fn fit_body(body: &mut Body, want: BodyParams, w: &World) {
  if body.params == want {
    return;
  }
  let shrinks =
    want.width <= body.params.width && want.height <= body.params.height;
  let space = Aabb::of_body(body.pos, want.width, want.height);
  if shrinks || w.collisions(space).is_empty() {
    body.params = want;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::natural_spawner::tests::{sealed_world, sealed_world_in};
  use crate::spawn_reason::SpawnReason;
  use crate::villager::tests::{cleric_trades, traded_cleric};
  use crate::villager::wanted_site::WantedSite;
  use crate::villager::Villager;
  use haiku_content::{
    Biome, BlockKind, Content, DamageSource, DamageType, DecodeContext, Job,
    MobKind, RockKind,
  };
  use haiku_core::{Rng, Vec3};
  use haiku_player::GameMode;
  use haiku_world::SetBlockFlags;

  /// The chunk of the test worlds: a stone floor with its top at y 64 and
  /// a roof at y 70.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// A stone room in the plains, a player in it, and an empty store.
  fn scene() -> (World, Player, EntityStore) {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let feet = Vec3::new(14.5, 64.0, 14.5);
    let player = Player::new(feet, GameMode::Survival, content);
    (world, player, EntityStore::new(content))
  }

  /// Runs `f` with the context of one tick of the home chunk.
  fn within<T>(
    world: &mut World,
    player: &mut Player,
    f: impl FnOnce(&mut MobTickContext<'_>) -> T,
  ) -> T {
    let mut rng = Rng::new(9);
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    f(&mut ctx)
  }

  /// Runs `n` ticks of the home chunk.
  fn run(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    n: u32,
  ) {
    for _ in 0..n {
      within(world, player, |ctx| store.tick(ctx));
    }
  }

  /// Summons a villager with its feet at (`x`, 64, `z`).
  fn villager_at(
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
  fn mob(store: &mut EntityStore, id: EntityId) -> &mut Mob {
    store.mob_mut(id).expect("the villager is in the store")
  }

  /// The villager's state of `id` for writing.
  fn state(store: &mut EntityStore, id: EntityId) -> &mut Villager {
    mob(store, id).villager.as_mut().expect("a villager")
  }

  /// Lets `id` claim the bed `at`, as a villager that found it does.
  fn give_bed(store: &mut EntityStore, id: EntityId, at: BlockPos) {
    assert!(store.claims.take(at, PlaceKind::Bed.room(), id));
    state(store, id).places.bed = Some(at);
  }

  /// Takes the home chunk of `store` out and loads it again.
  fn reload(store: &mut EntityStore) {
    let blob = store.take_chunk(HOME);
    load(store, &blob);
  }

  /// Adds the entities of `blob` to `store`.
  fn load(store: &mut EntityStore, blob: &[u8]) {
    let mut ctx = DecodeContext::new(Content::get());
    store.load_chunk(blob, &mut ctx).expect("the blob decodes");
  }

  /// The size of the body of `id`, width and height.
  fn size(store: &EntityStore, id: EntityId) -> (f64, f64) {
    let params = &store.get(id).expect("in the store").body.params;
    (params.width, params.height)
  }

  #[test]
  fn r574_a_villager_takes_the_biome_type_of_the_place_it_is_made_in() {
    // Villager document 4.3, Spawning.
    for (biome, land) in [
      (Biome::Plains, VillagerType::Plains),
      (Biome::Desert, VillagerType::Desert),
      (Biome::MangroveSwamp, VillagerType::Swamp),
    ] {
      let floor = BlockKind::Rock(RockKind::Stone);
      let world = sealed_world_in(biome, floor);
      let mut store = EntityStore::new(Content::get());
      let id = villager_at(&mut store, &world, 4.5, 4.5);
      let villager = state(&mut store, id);
      assert_eq!(villager.land(), Some(land), "{biome:?}");
      assert_eq!(villager.job(), Job::Unemployed);
      assert_eq!(villager.places(), HeldPlaces::default());
    }
  }

  #[test]
  fn r574_a_villager_of_an_older_save_is_settled_by_its_first_tick() {
    let (_, mut player, mut store) = scene();
    let floor = BlockKind::Rock(RockKind::Stone);
    let mut world = sealed_world_in(Biome::Savanna, floor);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    *state(&mut store, id) = Villager::unsettled();
    store.take_dirty_chunks();
    run(&mut store, &mut world, &mut player, 1);
    let land = Some(VillagerType::Savanna);
    assert_eq!(state(&mut store, id).land(), land);
    assert_eq!(store.take_dirty_chunks(), vec![HOME], "it is saved");
    // Moved elsewhere it stays what it is.
    let mut desert = sealed_world_in(Biome::Desert, floor);
    run(&mut store, &mut desert, &mut player, 1);
    assert_eq!(state(&mut store, id).land(), land);
  }

  #[test]
  fn r574_a_child_has_its_own_size_and_grows_up() {
    // Villager document 4.2 and 8.5.
    let (mut world, mut player, mut store) = scene();
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    assert_eq!(size(&store, id), (0.6, 1.95));
    mob(&mut store, id).make_baby();
    run(&mut store, &mut world, &mut player, 1);
    assert_eq!(size(&store, id), (0.49, 0.98));
    mob(&mut store, id).growth = -1;
    // The tick that ends its childhood, and the next, which sees it.
    run(&mut store, &mut world, &mut player, 2);
    assert!(!mob(&mut store, id).is_baby());
    assert_eq!(size(&store, id), (0.6, 1.95));
  }

  #[test]
  fn r574_a_villager_that_grows_up_under_a_low_roof_stays_small() {
    let (mut world, mut player, mut store) = scene();
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    mob(&mut store, id).make_baby();
    run(&mut store, &mut world, &mut player, 1);
    let feet = store.get(id).expect("in the store").body.pos;
    let above = BlockPos::containing(feet).add(0, 1, 0);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let air = haiku_content::BlockStateId::AIR;
    // A roof over the cell and its neighbours, wherever it walks in the
    // few ticks of this test.
    let put = |world: &mut World, s| {
      for dx in -1..=1 {
        for dz in -1..=1 {
          let at = above.add(dx, 0, dz);
          world.set_block(at, s, SetBlockFlags::RAW).expect("loaded");
        }
      }
    };
    put(&mut world, stone);
    mob(&mut store, id).growth = 0;
    run(&mut store, &mut world, &mut player, 2);
    assert_eq!(size(&store, id), (0.49, 0.98), "no room to grow");
    put(&mut world, air);
    run(&mut store, &mut world, &mut player, 1);
    assert_eq!(size(&store, id), (0.6, 1.95));
  }

  #[test]
  fn r574_a_claim_waits_for_its_villager_and_comes_back_with_it() {
    let (world, _, mut store) = scene();
    let bed = BlockPos::new(3, 64, 3);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    give_bed(&mut store, id, bed);
    let blob = store.take_chunk(HOME);
    assert!(store.is_empty());
    assert!(!store.has_room_at(bed, PlaceKind::Bed), "still its bed");
    assert!(store.is_village(bed));
    load(&mut store, &blob);
    let back = store.ids()[0];
    assert_ne!(back, id, "a loaded villager has a new id");
    assert!(store.claims.holds(bed, back));
    assert_eq!(state(&mut store, back).places().bed, Some(bed));
    assert!(store.take_dirty_chunks().contains(&HOME), "the summon");
    reload(&mut store);
    assert!(store.take_dirty_chunks().is_empty(), "nothing was lost");
  }

  #[test]
  fn r574_two_villagers_never_hold_one_bed_after_a_reload() {
    // Two records that name the same bed, as a restart can bring them.
    let (world, _, mut store) = scene();
    let bed = BlockPos::new(3, 64, 3);
    for x in [4.5, 6.5] {
      let id = villager_at(&mut store, &world, x, 4.5);
      state(&mut store, id).places.bed = Some(bed);
    }
    let blob = store.take_chunk(HOME);
    let mut other = EntityStore::new(Content::get());
    load(&mut other, &blob);
    let ids = other.ids();
    assert_eq!(state(&mut other, ids[0]).places().bed, Some(bed));
    assert_eq!(state(&mut other, ids[1]).places().bed, None);
    assert_eq!(other.take_dirty_chunks(), vec![HOME], "the loss is saved");
  }

  #[test]
  fn r574_a_job_site_that_is_taken_on_loading_costs_an_untraded_job() {
    // Villager document 6.2: only a villager that has never traded loses
    // its profession with its job site.
    let (world, _, mut store) = scene();
    let site = BlockPos::new(3, 64, 3);
    for (x, list) in [
      (2.5, cleric_trades()),
      (4.5, cleric_trades()),
      (6.5, traded_cleric()),
    ] {
      let id = villager_at(&mut store, &world, x, 4.5);
      let villager = state(&mut store, id);
      villager.set_trades(list);
      villager.places.site = Some(site);
    }
    let blob = store.take_chunk(HOME);
    let mut other = EntityStore::new(Content::get());
    load(&mut other, &blob);
    let ids = other.ids();
    let cleric = Job::Profession(Profession::Cleric);
    let mut jobs = Vec::new();
    for id in ids {
      let villager = state(&mut other, id);
      jobs.push((villager.job(), villager.places().site));
    }
    let want = vec![
      (cleric, Some(site)),
      (Job::Unemployed, None),
      (cleric, None),
    ];
    assert_eq!(jobs, want);
  }

  #[test]
  fn r574_the_dead_and_the_removed_hold_nothing() {
    // Villager document 5.4: "When a villager dies ... all its claims are
    // released."
    let (mut world, mut player, mut store) = scene();
    let bed = BlockPos::new(3, 64, 3);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    give_bed(&mut store, id, bed);
    let blow = DamageSource::new(DamageType::Generic);
    let outcome = within(&mut world, &mut player, |ctx| {
      store.hurt(id, &blow, 100.0, ctx)
    });
    assert!(outcome.expect("the blow lands").killed);
    assert!(store.has_room_at(bed, PlaceKind::Bed));
    assert_eq!(state(&mut store, id).places(), HeldPlaces::default());
    let second = villager_at(&mut store, &world, 8.5, 4.5);
    give_bed(&mut store, second, bed);
    assert!(store.remove(second).is_some());
    assert!(store.has_room_at(bed, PlaceKind::Bed));
    assert!(!store.is_village(bed));
  }

  #[test]
  fn r574_a_place_that_is_broken_and_set_again_is_free() {
    // For test 2 of the document: the owner has to claim it anew.
    let (mut world, mut player, mut store) = scene();
    let site = BlockPos::new(3, 64, 3);
    let lectern =
      Content::get().blocks.default_state(BlockKind::Lectern);
    let air = haiku_content::BlockStateId::AIR;
    let flags = SetBlockFlags::DEFAULT;
    world.set_block(site, lectern, flags).expect("loaded");
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    assert!(store.claims.take(site, 1, id));
    run(&mut store, &mut world, &mut player, 1);
    assert!(store.claims.holds(site, id), "nothing happened to it");
    world.set_block(site, air, flags).expect("loaded");
    world.set_block(site, lectern, flags).expect("loaded");
    run(&mut store, &mut world, &mut player, 1);
    assert!(!store.claims.holds(site, id));
    let place = PlaceKind::JobSite(Profession::Librarian);
    assert_eq!(world.place_at(site), Some(place));
    assert!(store.has_room_at(site, place));
  }

  #[test]
  fn r574_a_worker_without_a_site_wants_one_of_its_profession() {
    // Villager document 5.2.
    let (world, _, mut store) = scene();
    let stand = BlockPos::new(9, 64, 9);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    let cleric = Profession::Cleric;
    assert!(!store.site_is_wanted(stand, cleric), "it is unemployed");
    state(&mut store, id).set_trades(traded_cleric());
    assert!(store.site_is_wanted(stand, cleric));
    assert!(!store.site_is_wanted(stand, Profession::Mason));
    let far = BlockPos::new(4 + PLACE_RANGE + 1, 64, 4);
    assert!(!store.site_is_wanted(far, cleric), "49 cells away");
    state(&mut store, id).places.wanted = Some(WantedSite {
      at: stand,
      since: 0,
    });
    assert!(!store.site_is_wanted(stand, cleric), "it is on its way");
  }

  #[test]
  fn r574_a_village_draws_a_villager_back_to_its_nearest_place() {
    let (world, _, mut store) = scene();
    let bed = BlockPos::new(3, 64, 3);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    assert_eq!(store.nearest_claimed_place(bed), None);
    assert!(!store.is_village(bed));
    give_bed(&mut store, id, bed);
    let away = BlockPos::new(100, 64, 3);
    assert_eq!(store.nearest_claimed_place(away), Some(bed));
    assert!(store.is_village(BlockPos::new(31, 95, 31)), "a section off");
    assert!(!store.is_village(away));
  }

  #[test]
  fn r574_trades_written_back_mark_the_chunk_and_fit_the_job() {
    let (world, _, mut store) = scene();
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    store.take_dirty_chunks();
    // Only a job site gives a job, so an unemployed one takes no trades.
    assert!(!store.set_trades(id, cleric_trades()));
    assert_eq!(state(&mut store, id).job(), Job::Unemployed);
    assert!(store.take_dirty_chunks().is_empty(), "nothing changed");
    state(&mut store, id).set_trades(cleric_trades());
    assert!(store.set_trades(id, cleric_trades()));
    assert_eq!(store.take_dirty_chunks(), vec![HOME]);
    // The list of a job that the villager lost must not come back over
    // the one it has now.
    let list = haiku_items::TradeList::new(
      Profession::Librarian,
      VillagerType::Plains,
      world.rules.trade_switches(),
      Content::get(),
      &mut Rng::new(4),
    );
    assert!(!store.set_trades(id, list));
    let kept = state(&mut store, id).trades().cloned();
    assert_eq!(kept, Some(cleric_trades()));
    assert!(store.take_dirty_chunks().is_empty(), "nothing changed");
  }

  #[test]
  fn r574_villagers_do_not_count_toward_the_cap_of_the_animals() {
    let (world, _, mut store) = scene();
    villager_at(&mut store, &world, 4.5, 4.5);
    villager_at(&mut store, &world, 6.5, 4.5);
    let creature = haiku_content::SpawnCategory::Creature;
    assert_eq!(store.count(creature), 0);
    let feet = Vec3::new(10.5, 64.0, 4.5);
    let why = SpawnReason::Command;
    store
      .summon(MobKind::Cow, feet, why, &world, &mut Rng::new(11))
      .expect("the spot is free");
    assert_eq!(store.count(creature), 1);
  }

  #[test]
  fn r574_a_villager_far_from_every_player_stays() {
    // Villager document 4.1: "Villagers never vanish because players are
    // far away."
    let (mut world, mut player, mut store) = scene();
    player.body.pos = Vec3::new(300.5, 64.0, 4.5);
    let id = villager_at(&mut store, &world, 4.5, 4.5);
    run(&mut store, &mut world, &mut player, 700);
    assert!(store.get(id).is_some());
  }

  #[test]
  fn r576_a_zombie_villager_has_the_state_of_a_villager_and_is_none() {
    let (world, _, mut store) = scene();
    let feet = Vec3::new(4.5, 64.0, 4.5);
    let (kind, why) = (MobKind::ZombieVillager, SpawnReason::SpawnEgg);
    let id = store
      .summon(kind, feet, why, &world, &mut Rng::new(11))
      .expect("the spot is free");
    // Villager document 4.3: the type of the biome where it appears.
    let land = state(&mut store, id).land();
    assert_eq!(land, Some(VillagerType::Plains));
    state(&mut store, id).set_trades(traded_cleric());
    let site = BlockPos::new(5, 64, 5);
    assert!(!store.site_is_wanted(site, Profession::Cleric));
    let entity = store.get(id).expect("in the store");
    assert!(living_villager(entity).is_none());
  }
}
