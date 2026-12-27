//! How the villagers of the store find, keep and lose their beds, job sites
//! and bells (villager document, sections 5 and 6.2; R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Activity, Job, PlaceKind, PLACE_RANGE};
use haiku_core::{BlockPos, ChunkPos, EntityId};
use haiku_items::TradeList;
use haiku_player::Body;
use haiku_world::World;

use super::village_day::activity_now;
use super::village_rest::{bed_foot, sleeps_in};
use super::EntityStore;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::mob_tick_context::MobTickContext;
use crate::reach::Reach;
use crate::stand::feet_cell;
use crate::villager::wanted_site::WantedSite;
use crate::villager::Villager;
use crate::walk_scene::WalkScene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near a villager is when it notices that a place of its own is gone,
/// in cells (villager document, 5.4, marked (V) there).
const NOTICE_RANGE: f64 = 16.0;

/// How near it is when it finds a stranger in its bed, in blocks from the
/// middle of the head half (APPROX: 5.4 gives no distance). Every place from
/// which it lies down is nearer: at the foot end and a step below the bed
/// the feet are up to 2.9 away.
const STRANGER_RANGE: f64 = 3.0;

/// Ticks between two looks at the blocks of its places. A block that is
/// broken ends the claim at once, which it sees in every tick; this finds a
/// place that went away while its chunk was loaded and the villager's was
/// not.
const CHECK_PACE: u64 = 20;

/// Ticks between two looks for a place that it lacks (APPROX).
pub(super) const LOOK_PACE: u64 = 40;

/// How near the middle of a job site a villager stands to take it, in cells
/// (5.2, step 4).
const SITE_REACH: f64 = 2.0;

/// Ticks after which a villager on its way to a job site gives it up (5.2,
/// step 3).
const CLAIM_TICKS: u64 = 1_200;

/// Ticks for which a place that no way leads to, or a bed that the player
/// slept in, is left alone (APPROX).
pub(super) const SHUN_TICKS: u64 = 1_200;

/// Ticks for which a bed is left alone when the search for a way met its
/// limit (APPROX).
pub(super) const UNSURE_TICKS: u64 = 200;

/// How many chunks around that of a place have to be loaded before a
/// villager claims it, so that nobody who holds it is still on the way in
/// (R574). The chunks load 2 beyond those that tick, so this is always so
/// within the simulation distance.
const RING: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Lets the villager `id` see which of its places it holds no longer
  /// (5.4): one that is gone, once it is within 16 cells, and its bed when
  /// it finds the player asleep in it.
  ///
  /// No villager sleeps in the bed of another, since one bed has one
  /// holder, so the player is the only stranger.
  pub(super) fn check_places(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let now = ctx.world.game_time;
    let look = (now + u64::from(id.0)).is_multiple_of(CHECK_PACE);
    let held = villager.places;
    let wanted = held.wanted.map(|wanted| wanted.at);
    let all = [held.bed, held.site, held.bell, wanted];
    for at in all.into_iter().flatten() {
      let gap = (at.center() - body.pos).length();
      let stranger = gap <= STRANGER_RANGE && sleeps_in(ctx.player, at);
      let gone = !self.claims.holds(at, id)
        || (look
          && ctx.world.block(at).is_some()
          && !fits(villager, at, ctx.world.place_at(at)));
      if stranger || (gone && gap <= NOTICE_RANGE) {
        self.give_up_place(id, villager, at);
        villager.day.look_at = Some(now);
      }
      if stranger {
        // It does not come back for it as soon as the player rises.
        villager.day.shun(at, now, SHUN_TICKS);
      }
    }
  }

  /// Ends the claim of the villager `id` on the place at `at`, and the walk
  /// to it. With its job site an untraded villager loses its job (6.2).
  pub(super) fn give_up_place(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    at: BlockPos,
  ) {
    self.claims.release(at, id);
    villager.lose_place(at);
    villager.day.settle(at);
    if villager.day.walk.goal().and_then(Goal::place) == Some(at) {
      villager.day.walk.head_for(None);
    }
  }

  /// Looks for the places the villager `id` lacks, the nearest free ones
  /// within 48 cells, and claims them (section 5): a job site for the time
  /// being, until it gets there, a bell, and a bed if it can walk to it.
  ///
  /// APPROX: it looks every 40 ticks, and not during the rest period. One
  /// bed is tried in each look, since that needs a search for a way.
  ///
  /// With the switch "Smarter villagers" on the nearest place is the nearest
  /// to walk to (`seek_places`; R577).
  pub(super) fn look_for_places(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    child: bool,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    if self.desk.is_careful() {
      self.seek_places(id, villager, child, body, ctx);
      return;
    }
    let now = ctx.world.game_time;
    // The first looks of a village that loads at once are spread out.
    let first = now + u64::from(id.0) % LOOK_PACE;
    let due = *villager.day.look_at.get_or_insert(first);
    if now < due || activity_now(ctx.world, child) == Activity::Rest {
      return;
    }
    villager.day.look_at = Some(now + LOOK_PACE);
    self.give_way(id, villager, ctx.world);
    let held = villager.places;
    let job = villager.job();
    let works = !child && job != Job::Nitwit;
    let mut site =
      works && held.site.is_none() && held.wanted.is_none();
    let (mut bed, mut bell) = (held.bed.is_none(), held.bell.is_none());
    if !(site || bed || bell) {
      return;
    }
    let cell = feet_cell(body.pos);
    for (at, kind) in ctx.world.places_near(cell, PLACE_RANGE) {
      let wished = match kind {
        PlaceKind::Bed => bed && !sleeps_in(ctx.player, at),
        PlaceKind::Bell => bell,
        PlaceKind::JobSite(profession) => site && job.may_take(profession),
      };
      let free = wished
        && self.claims.has_room(at, kind.room())
        && !villager.day.shuns(at, now)
        && ring_loaded(ctx.world, at.chunk());
      if !free {
        continue;
      }
      match kind {
        PlaceKind::Bed => {
          bed = false;
          self.try_bed(id, villager, at, body, ctx);
        }
        PlaceKind::Bell => {
          bell = false;
          self.claim(id, at, kind);
          villager.places.bell = Some(at);
        }
        PlaceKind::JobSite(profession) => {
          let taken = job == Job::Unemployed
            && self.site_is_wanted(at, profession);
          if !taken {
            site = false;
            self.claim(id, at, kind);
            villager.places.wanted = Some(WantedSite { at, since: now });
            // It sets out at once, whatever it is about.
            villager.day.rest(now);
          }
        }
      }
    }
  }

  /// Claims the free place of `kind` at `at` for the villager `id`.
  ///
  /// # Panics
  ///
  /// When it has no room, which the caller has checked.
  pub(super) fn claim(
    &mut self,
    id: EntityId,
    at: BlockPos,
    kind: PlaceKind,
  ) {
    let taken = self.claims.take(at, kind.room(), id);
    assert!(taken, "the {kind:?} at {at:?} was free a moment ago");
  }

  /// Claims the bed with its head half at `head` for the villager `id`, if
  /// it can walk there (5.3). A bed without a way is left alone for a
  /// while.
  fn try_bed(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    head: BlockPos,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let way = reaches_bed(id, villager, head, body, &mut scene);
    // Without a turn to search now, the next look asks again.
    if way == Some(true) {
      self.claim(id, head, PlaceKind::Bed);
      villager.places.bed = Some(head);
    }
  }

  /// Lets an unemployed villager give up the job site it is on its way to,
  /// when a villager of that profession has none (5.2, marked (V) there).
  pub(super) fn give_way(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    w: &World,
  ) {
    let Some(wanted) = villager.places.wanted else {
      return;
    };
    if villager.job() != Job::Unemployed {
      return;
    }
    if let Some(PlaceKind::JobSite(profession)) = w.place_at(wanted.at) {
      if self.site_is_wanted(wanted.at, profession) {
        self.give_up_place(id, villager, wanted.at);
      }
    }
  }

  /// Lets the villager `id` take the job site it is on its way to, once it
  /// stands within 2 cells of its middle: an unemployed one gets the
  /// profession and its first offers (5.2, step 4; 10.1). One that has not
  /// arrived after 1,200 ticks gives the site up and may try again at once
  /// (step 3). With the switch "Smarter villagers" on that limit holds only
  /// in a boat: otherwise it gives the site up when no way leads there any
  /// more (16.7; R577).
  ///
  /// # Panics
  ///
  /// When the villager has no biome type, which its first tick settles.
  pub(super) fn take_site(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(WantedSite { at, since }) = villager.places.wanted else {
      return;
    };
    let now = ctx.world.game_time;
    if (at.center() - body.pos).length() > SITE_REACH {
      let late = now.saturating_sub(since) >= CLAIM_TICKS;
      let careful = self.desk.is_careful();
      // In a boat it walks nowhere, so no failed walk ends its claim (R568).
      let rides = self.riders.contains_key(&id);
      if late && (rides || !careful) {
        self.give_up_place(id, villager, at);
        villager.day.look_at = Some(now);
        if careful {
          // Or it would take the site back before anybody else looks.
          villager.day.shun(at, now, SHUN_TICKS);
        }
      }
      return;
    }
    let job = villager.job();
    let profession = match ctx.world.place_at(at) {
      Some(PlaceKind::JobSite(own)) if job.may_take(own) => own,
      // Another block stands there by now.
      _ => {
        self.give_up_place(id, villager, at);
        return;
      }
    };
    villager.places.wanted = None;
    villager.places.site = Some(at);
    villager.day.settle(at);
    if job == Job::Unemployed {
      let home = villager.land().expect("the first tick settles the land");
      let switches = ctx.world.rules.trade_switches();
      let c = ctx.world.content();
      let list = TradeList::new(profession, home, switches, c, ctx.rng);
      villager.set_trades(list);
    }
  }
}

/// Whether the villager `id` can walk to the bed with its head half at
/// `head` (5.3). A bed without a way is left alone for a while. `None` when
/// there is no answer now: it searched a moment ago, it is in the air, or
/// all turns of this tick are taken.
///
/// # Panics
///
/// When no bed stands there.
pub(super) fn reaches_bed(
  id: EntityId,
  villager: &mut Villager,
  head: BlockPos,
  body: &Body,
  scene: &mut WalkScene<'_>,
) -> Option<bool> {
  let foot = bed_foot(scene.world, head).expect("a bed stands there");
  let now = scene.world.game_time;
  let errand = Errand::to(Goal::Beside { head, foot });
  let pause = match villager.day.walk.reach(id, errand, body, scene)? {
    Reach::Route(_) => return Some(true),
    Reach::Closed => SHUN_TICKS,
    Reach::Unknown => UNSURE_TICKS,
  };
  villager.day.shun(head, now, pause);
  Some(false)
}

/// Whether the block at `at`, which is a place of `kind`, is still what the
/// villager holds or wants there.
fn fits(villager: &Villager, at: BlockPos, kind: Option<PlaceKind>) -> bool {
  let held = villager.places;
  let job = villager.job();
  match kind {
    Some(PlaceKind::Bed) => held.bed == Some(at),
    Some(PlaceKind::Bell) => held.bell == Some(at),
    Some(PlaceKind::JobSite(profession)) => {
      let works =
        held.site == Some(at) && job.profession() == Some(profession);
      let wants = held.wanted.is_some_and(|wanted| wanted.at == at)
        && job.may_take(profession);
      works || wants
    }
    None => false,
  }
}

/// Whether every chunk within `RING` of `centre` is loaded, itself included.
pub(super) fn ring_loaded(w: &World, centre: ChunkPos) -> bool {
  (-RING..=RING).all(|dx| {
    (-RING..=RING).all(|dz| {
      w.chunk(ChunkPos::new(centre.x + dx, centre.z + dz)).is_some()
    })
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    live, mob, put, put_bed, scene, settler, state, wall_in, BED,
  };
  use crate::natural_spawner::tests::sealed_world;
  use crate::villager::tests::{cleric_trades, nitwit, traded_cleric};
  use haiku_content::{BlockKind, Content, Profession, RockKind};
  use haiku_core::{Rng, Vec3};
  use haiku_player::SleepState;

  /// The cell of the job site of the tests.
  const SITE: BlockPos = BlockPos::new(12, 64, 8);

  #[test]
  fn r574_one_lectern_makes_one_librarian() {
    // Villager document 5.1: one villager per job site.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    put(&mut world, SITE, BlockKind::Lectern);
    let ids = [2.5, 5.5, 8.5].map(|x| settler(&mut store, &world, x, 8.5));
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    let held: Vec<BlockPos> = ids
      .iter()
      .filter_map(|&id| state(&store, id).places().site)
      .collect();
    assert_eq!(held, vec![SITE]);
    let jobs = ids.map(|id| state(&store, id).job());
    let idle = jobs.iter().filter(|&&job| job == Job::Unemployed).count();
    assert_eq!(idle, 2);
    for id in ids {
      assert_eq!(state(&store, id).places().wanted, None);
    }
  }

  #[test]
  fn r574_a_site_that_cannot_be_reached_is_given_up_after_1200_ticks() {
    // Villager document 5.2, step 3: "may try again at once". With the
    // switch "Smarter villagers" on it does not claim such a site (16.7;
    // R577).
    let (mut world, mut player, mut store) = scene(2_500);
    world.rules.smarter_villagers = false;
    let mut rng = Rng::new(5);
    put(&mut world, SITE, BlockKind::Lectern);
    wall_in(&mut world, SITE);
    let id = settler(&mut store, &world, 2.5, 8.5);
    let mut since = Vec::new();
    for _ in 0..1_400 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert_eq!(state(&store, id).job(), Job::Unemployed);
      if let Some(wanted) = state(&store, id).places().wanted {
        assert_eq!(wanted.at, SITE);
        if since.last() != Some(&wanted.since) {
          since.push(wanted.since);
        }
      }
    }
    assert_eq!(since.len(), 2, "claimed at {since:?}");
    assert!((1_200..1_250).contains(&(since[1] - since[0])));
  }

  #[test]
  fn r574_a_child_takes_a_bed_and_a_nitwit_no_job() {
    // Villager document 5.1 and 6.2.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put(&mut world, SITE, BlockKind::Lectern);
    put_bed(&mut world, BED);
    let child = settler(&mut store, &world, 5.5, 8.5);
    mob(&mut store, child).make_baby();
    let fool = settler(&mut store, &world, 9.5, 8.5);
    let land = state(&store, fool).land().expect("it is settled");
    mob(&mut store, fool).villager = Some(Box::new(nitwit(land)));
    live(&mut store, &mut world, &mut player, &mut rng, 600);
    for id in [child, fool] {
      let held = state(&store, id).places();
      assert_eq!((held.site, held.wanted), (None, None));
      assert_eq!(state(&store, id).trades(), None);
    }
    let beds = [child, fool].map(|id| state(&store, id).places().bed);
    assert_eq!(beds.iter().flatten().count(), 1, "one bed, one holder");
    let lectern = PlaceKind::JobSite(Profession::Librarian);
    assert!(store.has_room_at(SITE, lectern), "nobody wants the lectern");
  }

  #[test]
  fn r574_a_bed_without_a_way_is_not_claimed() {
    // Villager document 5.3.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    // The walls stand around both halves.
    wall_in(&mut world, BED);
    wall_in(&mut world, BED.add(1, 0, 0));
    let id = settler(&mut store, &world, 8.5, 5.5);
    live(&mut store, &mut world, &mut player, &mut rng, 300);
    assert_eq!(state(&store, id).places().bed, None);
    assert!(store.has_room_at(BED, PlaceKind::Bed));
    // With a gap in both walls it is.
    for x in 5..=6 {
      for y in 64..=65 {
        put(&mut world, BlockPos::new(x, y, 12), BlockKind::Air);
      }
    }
    live(&mut store, &mut world, &mut player, &mut rng, 1_300);
    assert_eq!(state(&store, id).places().bed, Some(BED));
  }

  #[test]
  fn r574_an_unemployed_villager_leaves_the_site_to_a_worker_without_one() {
    // Villager document 5.2. The unemployed one stands nearer.
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    let near = settler(&mut store, &world, 9.5, 8.5);
    let worker = settler(&mut store, &world, 2.5, 8.5);
    mob(&mut store, worker).set_trades(traded_cleric());
    put(&mut world, SITE, BlockKind::BrewingStand);
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert_eq!(state(&store, worker).places().site, Some(SITE));
    assert_eq!(state(&store, near).job(), Job::Unemployed);
    let cleric = Job::Profession(Profession::Cleric);
    assert_eq!(state(&store, worker).job(), cleric);
  }

  #[test]
  fn r574_a_provisional_claim_goes_to_a_worker_that_lost_its_site() {
    // Villager document 5.2, marked (V) there. With the switch "Smarter
    // villagers" on nobody claims a site behind walls (16.7; R577).
    let (mut world, mut player, mut store) = scene(2_500);
    world.rules.smarter_villagers = false;
    let mut rng = Rng::new(5);
    put(&mut world, SITE, BlockKind::BrewingStand);
    wall_in(&mut world, SITE);
    let first = settler(&mut store, &world, 5.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    let wanted = |store: &EntityStore, id: EntityId| {
      state(store, id).places().wanted.map(|wanted| wanted.at)
    };
    assert_eq!(wanted(&store, first), Some(SITE));
    let worker = settler(&mut store, &world, 2.5, 8.5);
    mob(&mut store, worker).set_trades(traded_cleric());
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    assert_eq!(wanted(&store, first), None);
    assert_eq!(wanted(&store, worker), Some(SITE));
  }

  #[test]
  fn r574_a_player_in_the_bed_of_a_villager_makes_it_give_the_bed_up() {
    // Villager document 5.4, marked (V) there.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 3.5, 10.8);
    live(&mut store, &mut world, &mut player, &mut rng, 300);
    assert_eq!(state(&store, id).places().bed, Some(BED));
    let entity = store.get_mut(id).expect("in the store");
    entity.body.pos = Vec3::new(3.5, 64.0, 10.8);
    player.sleep = SleepState::Asleep {
      bed: BED,
      ticks: 0,
    };
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(state(&store, id).places().bed, None);
    assert!(store.has_room_at(BED, PlaceKind::Bed));
  }

  #[test]
  fn r574_a_broken_place_is_noticed_within_16_cells() {
    // Villager document 5.4, marked (V) there.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put(&mut world, SITE, BlockKind::Bell);
    let id = settler(&mut store, &world, 10.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    assert_eq!(state(&store, id).places().bell, Some(SITE));
    let set_at = |store: &mut EntityStore, x: f64| {
      let entity = store.get_mut(id).expect("in the store");
      entity.body.pos = Vec3::new(x, 64.0, 8.5);
    };
    set_at(&mut store, -10.5);
    put(&mut world, SITE, BlockKind::Air);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(state(&store, id).places().bell, Some(SITE), "23 cells off");
    assert!(store.has_room_at(SITE, PlaceKind::Bell), "free for others");
    set_at(&mut store, 2.5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(state(&store, id).places().bell, None);
  }

  #[test]
  fn r574_a_level_rises_40_ticks_after_the_screen_closes() {
    // Villager document 6.3, and 9.1 for the business of the visit.
    use crate::villager::opinion_kind::OpinionKind;
    use haiku_content::StatusEffect;
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    mob(&mut store, id).set_trades(cleric_trades());
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let mut opinion = state(&store, id).opinion;
    opinion.raise(OpinionKind::Business, 20);
    let list = seasoned_cleric();
    assert!(list.rise_due() && list.level() == 1);
    assert!(store.end_trade(id, list, 20, world.game_time));
    assert_eq!(state(&store, id).opinion, opinion);
    live(&mut store, &mut world, &mut player, &mut rng, 40);
    let level = |store: &EntityStore| {
      state(store, id).trades().map(|list| list.level())
    };
    assert_eq!(level(&store), Some(1), "it waits");
    store.take_dirty_chunks();
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(level(&store), Some(2));
    let offers = state(&store, id).trades().map(|list| list.offers().len());
    assert_eq!(offers, Some(4), "two more, below the old ones");
    assert_eq!(store.take_dirty_chunks().len(), 1, "it is saved");
    let effects = &mob(&mut store, id).effects;
    assert!(effects.get(StatusEffect::Regeneration).is_some());
    // A list of a job that it does not have is not taken.
    let other = settler(&mut store, &world, 4.5, 4.5);
    let now = world.game_time;
    assert!(!store.end_trade(other, cleric_trades(), 2, now));
  }

  /// A cleric's trades with the 10 experience of an Apprentice (R574).
  fn seasoned_cleric() -> TradeList {
    let mut list = traded_cleric();
    while !list.rise_due() {
      list = one_more_trade(list);
    }
    list
  }

  /// `list`, the trades of a cleric, after one more sale of redstone.
  fn one_more_trade(mut list: TradeList) -> TradeList {
    use haiku_content::{ItemKind, TradeSwitches, VillagerType};
    use haiku_items::{ItemStack, PlayerInventory, TradeTerms};
    let c = Content::get();
    let redstone = list
      .offers()
      .iter()
      .position(|o| o.gives().def(c).kind == ItemKind::Redstone)
      .expect("a cleric sells redstone");
    let mut inv = PlayerInventory::new();
    let emerald = ItemStack::of(ItemKind::Emerald, 1, c);
    assert!(inv.insert(emerald, c).is_none());
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    list
      .trade(redstone, &terms, &mut inv, c, &mut Rng::new(1))
      .expect("the emerald pays for the redstone");
    list
  }

  #[test]
  fn r574_a_place_needs_two_chunks_around_it() {
    let lone = sealed_world(BlockKind::Rock(RockKind::Stone));
    assert!(!ring_loaded(&lone, ChunkPos::new(0, 0)));
    let (field, _, _) = scene(0);
    assert!(ring_loaded(&field, ChunkPos::new(0, 0)));
    assert!(!ring_loaded(&field, ChunkPos::new(1, 0)));
  }
}
