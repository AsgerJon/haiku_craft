//! How a creature of the store turns into another kind: a villager that a
//! zombie kills, a zombie villager that is cured, and a villager that
//! lightning strikes (villager document, 13.4 to 13.6; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Enchantment, MobCue, MobKind, PlaceKind, StatusEffect,
  PLACE_RANGE,
};
use haiku_core::{BlockPos, EntityId, Rng};
use haiku_items::ItemStack;
use haiku_player::EffectInstance;
use haiku_world::{Difficulty, World};

use super::village_places::ring_loaded;
use super::village_rest::wake;
use super::EntityStore;
use crate::entity_kind::EntityKind;
use crate::item_entity::kind_at;
use crate::mob::Mob;
use crate::mob_tick_context::MobTickContext;
use crate::stand::feet_cell;
use crate::villager::cure::Cure;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chance that a villager killed by a zombie turns, on Normal (13.4).
const NORMAL_TURN: f64 = 0.5;

/// The chance in each tick of a cure to speed up (13.5, step 4).
const SPEED_UP: f64 = 0.01;

/// How far from its cell the iron bars and beds are that speed a cure up, in
/// cells: 9 by 9 by 9 of them (13.5, step 4).
const HELP_REACH: i32 = 4;

/// The most of them that count (13.5, step 4).
const MOST_HELPERS: u32 = 14;

/// The chance of each of them to take off one more tick (13.5, step 4).
const HELP: f64 = 0.3;

/// Ticks of Nausea after a cure (13.5, step 5).
const NAUSEA_TICKS: u32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Whether the creature `id` makes zombie villagers of the villagers it
  /// kills: a zombie or a zombie villager (villager document, 13.4). The
  /// document names four more, which this game does not have: the husk, the
  /// drowned, the frostbite and the zombified piglin.
  pub(super) fn infects(&self, id: EntityId) -> bool {
    match self.entities.get(&id).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => {
        matches!(mob.kind, MobKind::Zombie | MobKind::ZombieVillager)
      }
      _ => false,
    }
  }

  /// Turns the villager or zombie villager `id` into a creature of the kind
  /// `into` where it stands (`Mob::turned`). It keeps its id and its seat in
  /// a boat. All its claims are released, and the bed it slept in is empty
  /// (villager document, 5.4 and 13.4). APPROX: a body that burns goes on
  /// burning.
  ///
  /// # Panics
  ///
  /// When `id` is neither of the two.
  pub(super) fn turn(
    &mut self,
    id: EntityId,
    into: MobKind,
    w: &mut World,
    rng: &mut Rng,
  ) {
    let entity = self.entities.get_mut(&id).expect("what turns is here");
    self.dirty.insert(entity.chunk());
    if let EntityKind::Mob(mob) = &mut entity.kind {
      let state = mob.villager.as_deref_mut();
      if let Some(sleeper) = state.filter(|villager| villager.asleep) {
        // It gets up first, since a bed can lie under a low ceiling.
        wake(sleeper, false, &mut entity.body, w);
      }
    }
    self.bury_claims(id);
    let content = self.content;
    let next = self
      .mob_mut(id)
      .expect("only a creature turns")
      .turned(into, content, rng);
    let params = Mob::body_params(content.mob(into), next.is_baby());
    let entity = self.entities.get_mut(&id).expect("it is still here");
    entity.body.params = params;
    entity.kind = EntityKind::Mob(next);
    self.mark_home(id);
  }

  /// One tick of the cure of the zombie villager `id`. Does nothing for
  /// every other entity, for a dead one, and when no cure runs.
  ///
  /// The countdown falls by 1. With a chance of 1 percent each of the iron
  /// bars and bed halves near it has a chance of 30 percent to take off one
  /// more (villager document, 13.5, steps 3 and 4). It stands still while
  /// the chunk does not tick, like the growth of a child.
  pub(super) fn tick_cure(
    &mut self,
    id: EntityId,
    ctx: &mut MobTickContext<'_>,
  ) {
    let Some(entity) = self.entities.get(&id) else {
      return;
    };
    let feet = entity.body.pos;
    let running = match &entity.kind {
      EntityKind::Mob(mob)
        if mob.kind == MobKind::ZombieVillager && mob.health > 0.0 =>
      {
        mob.villager().and_then(|villager| villager.cure)
      }
      _ => None,
    };
    let Some(cure) = running else {
      return;
    };
    let mut ticks = cure.ticks - 1;
    if ctx.rng.chance(SPEED_UP) {
      for _ in 0..helpers(ctx.world, feet_cell(feet)) {
        ticks = ticks.saturating_sub(u32::from(ctx.rng.chance(HELP)));
      }
    }
    if ticks == 0 {
      self.finish_cure(id, cure.by_player, ctx);
    } else {
      self.villager_mut(id).cure = Some(Cure { ticks, ..cure });
      // The countdown is saved, so it does not begin anew after a restart.
      self.mark_home(id);
    }
  }

  /// Makes the zombie villager `id` a villager again (villager document,
  /// 13.5, steps 5 to 7): with everything it kept, with Nausea for 200
  /// ticks, and grateful when the player cured it. What it wore and held
  /// falls to the ground.
  ///
  /// APPROX: a piece with the Curse of Binding does not fall and is gone,
  /// since a villager wears nothing here.
  fn finish_cure(
    &mut self,
    id: EntityId,
    by_player: bool,
    ctx: &mut MobTickContext<'_>,
  ) {
    let pos = self.entities[&id].body.pos;
    let loose: Vec<ItemStack> = self
      .mob_ref(id)
      .equipment()
      .pieces()
      .filter(|piece| piece.level_of(Enchantment::CurseOfBinding) == 0)
      .cloned()
      .collect();
    self.turn(id, MobKind::Villager, ctx.world, ctx.rng);
    self.drop_stacks(pos, loose, ctx.rng);
    let sick = EffectInstance::timed(StatusEffect::Nausea, 0, NAUSEA_TICKS);
    let mob = self.mob_mut(id).expect("it is a villager now");
    mob.effects.add(sick);
    if by_player {
      let now = ctx.world.game_time;
      let villager = self.villager_mut(id);
      // The days as a zombie villager take their loss first, so that they
      // take nothing off the new gratitude (villager document, 9.1).
      villager.fade(now);
      villager.thank(now);
    }
    self.find_old_job(id, ctx.world);
    let was = MobKind::ZombieVillager;
    self.cry_as(id, was, MobCue::Converted, ctx.player);
  }

  /// Lets the cured villager `id` find work: "One that never traded loses
  /// its profession unless it finds a matching job site" (villager document,
  /// 13.5). One that has traded, or has no profession, is left alone.
  ///
  /// APPROX: it looks once, when the cure is over, for the nearest free job
  /// site of its profession within 48 cells, and holds that one at once
  /// without having stood beside it. A site that it then fails to reach for
  /// 1,200 ticks is lost, and the profession with it (5.4, 6.2).
  fn find_old_job(&mut self, id: EntityId, w: &World) {
    let villager = self.villager(id);
    let job = villager.job().profession();
    let Some(profession) = job.filter(|_| !villager.has_traded()) else {
      return;
    };
    let kind = PlaceKind::JobSite(profession);
    let from = feet_cell(self.entities[&id].body.pos);
    let site = w
      .places_near(from, PLACE_RANGE)
      .into_iter()
      .find(|&(at, found)| {
        found == kind
          && self.claims.has_room(at, kind.room())
          && ring_loaded(w, at.chunk())
      })
      .map(|(at, _)| at);
    if let Some(at) = site {
      self.claim(id, at, kind);
    }
    self.villager_mut(id).resume_job(site);
  }
}

/// The chance that a villager which a zombie kills becomes a zombie villager
/// (villager document, 13.4). APPROX: none on Peaceful, which the document
/// does not name.
pub(super) fn turn_chance(difficulty: Difficulty) -> f64 {
  match difficulty {
    Difficulty::Peaceful | Difficulty::Easy => 0.0,
    Difficulty::Normal => NORMAL_TURN,
    Difficulty::Hard => 1.0,
  }
}

/// How many iron bars and bed halves stand in the 9 by 9 by 9 cells around
/// `cell`, 14 at most (villager document, 13.5, step 4). APPROX: bars of
/// copper do not count.
fn helpers(w: &World, cell: BlockPos) -> u32 {
  let mut count = 0;
  for dx in -HELP_REACH..=HELP_REACH {
    for dy in -HELP_REACH..=HELP_REACH {
      for dz in -HELP_REACH..=HELP_REACH {
        let kind = kind_at(w, cell.add(dx, dy, dz));
        if matches!(kind, Some(BlockKind::IronBars | BlockKind::Bed(_))) {
          count += 1;
        }
        if count == MOST_HELPERS {
          return count;
        }
      }
    }
  }
  count
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::{beast, within, NIGHT};
  use crate::entity_store::village_day::tests::{
    live, mob, put, put_bed, scene, settler, state, wall_in, BED,
  };
  use crate::entity_store::village_talk::tests::{give, own};
  use crate::lightning_bolt::FIRE_TICKS;
  use crate::villager::held_places::HeldPlaces;
  use crate::villager::opinion_kind::OpinionKind;
  use crate::villager::tests::{cleric_trades, traded_cleric};
  use haiku_content::{
    ArmorMaterial, ArmorPiece, Content, DamageSource, DamageType,
    DecodeContext, FoodKind, ItemKind, Job, Profession, RockKind,
  };
  use haiku_core::{ChunkPos, TICKS_PER_DAY};
  use haiku_items::{EquipmentSlot, Hand, TradeList};
  use haiku_player::Player;

  /// The chunk in which everything happens.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// The middle of the pen of the tests.
  const PEN: BlockPos = BlockPos::new(8, 64, 8);

  /// The cell of the job site of the tests.
  const SITE: BlockPos = BlockPos::new(12, 64, 8);

  /// The job of a cleric.
  const CLERIC: Job = Job::Profession(Profession::Cleric);

  /// How many of `n` villagers turn that a zombie kills on `difficulty`.
  /// Neither the turned ones nor the dead leave anything behind.
  fn turned_of(n: u32, difficulty: Difficulty) -> u32 {
    let (mut world, mut player, mut store) = scene(NIGHT);
    world.difficulty = difficulty;
    let mut rng = Rng::new(5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 10.5, 8.5);
    let bite = DamageSource::new(DamageType::MobAttack).by(zombie, false);
    let mut turned = 0;
    for _ in 0..n {
      let id = settler(&mut store, &world, 8.5, 8.5);
      let outcome = within(&mut world, &mut player, &mut rng, |ctx| {
        store.hurt(id, &bite, 100.0, ctx)
      });
      assert!(outcome.is_some_and(|outcome| outcome.killed));
      let victim = store.mob_ref(id);
      if victim.kind == MobKind::ZombieVillager {
        assert_eq!(victim.health, 20.0);
        turned += 1;
      } else {
        assert_eq!((victim.kind, victim.health), (MobKind::Villager, 0.0));
      }
      store.remove(id);
    }
    assert_eq!(store.len(), 1, "no loot and no orbs");
    turned
  }

  #[test]
  fn r576_test_9_a_zombie_kill_turns_none_on_easy_and_all_on_hard() {
    // Villager document 13.4, and test 9 of section 14.1.
    assert_eq!(turned_of(20, Difficulty::Easy), 0);
    assert_eq!(turned_of(20, Difficulty::Hard), 20);
    let half = turned_of(400, Difficulty::Normal);
    assert!((160..=240).contains(&half), "{half} of 400 on Normal");
  }

  #[test]
  fn r576_only_a_zombie_makes_a_zombie_villager() {
    // Villager document 13.4.
    let (mut world, mut player, mut store) = scene(NIGHT);
    world.difficulty = Difficulty::Hard;
    let mut rng = Rng::new(5);
    let causes = [
      (Some(MobKind::ZombieVillager), true),
      (Some(MobKind::Skeleton), false),
      (Some(MobKind::IronGolem), false),
      (None, false),
    ];
    for (kind, turns) in causes {
      let id = settler(&mut store, &world, 8.5, 8.5);
      let mut harm = DamageSource::new(DamageType::MobAttack);
      if let Some(kind) = kind {
        let by = beast(&mut store, &world, kind, 12.5, 8.5);
        harm = harm.by(by, false);
      }
      within(&mut world, &mut player, &mut rng, |ctx| {
        store.hurt(id, &harm, 100.0, ctx)
      });
      let now = store.mob_ref(id).kind;
      assert_eq!(now == MobKind::ZombieVillager, turns, "by {kind:?}");
    }
  }

  #[test]
  fn r576_a_turned_villager_keeps_its_trades_and_loses_its_things() {
    // Villager document 13.4 and 5.4.
    let c = Content::get();
    let (mut world, mut player, mut store) = scene(NIGHT);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let stand = PlaceKind::JobSite(Profession::Cleric);
    for (at, kind) in [(BED, PlaceKind::Bed), (SITE, stand)] {
      assert!(store.claims.take(at, kind.room(), id));
    }
    let bread = ItemKind::Food(FoodKind::Bread);
    give(&mut store, id, 0, (bread, 3));
    let villager = own(&mut store, id);
    villager.set_trades(traded_cleric());
    villager.places.bed = Some(BED);
    villager.places.site = Some(SITE);
    villager.judge(OpinionKind::Anger, 30, 0);
    villager.last_slept = Some(5);
    let before = villager.clone();
    within(&mut world, &mut player, &mut Rng::new(5), |ctx| {
      store.turn(id, MobKind::ZombieVillager, ctx.world, ctx.rng);
    });
    let after = state(&store, id).clone();
    assert_eq!(after.trades(), before.trades());
    assert_eq!(after.land(), before.land());
    assert_eq!(after.opinion(), before.opinion());
    assert_eq!(after.places(), HeldPlaces::default());
    assert_eq!(after.food_points(c), 0, "the bread is lost");
    assert_eq!(after.last_slept, None);
    assert!(store.has_room_at(BED, PlaceKind::Bed));
    assert!(store.has_room_at(SITE, stand));
    let turned = store.mob_ref(id);
    assert_eq!(turned.kind, MobKind::ZombieVillager);
    assert_eq!(turned.health, 20.0);
    assert!(turned.persistent, "it waits for its cure");
    // It is the same after a save.
    let blob = store.take_chunk(HOME);
    let mut read = DecodeContext::new(c);
    store.load_chunk(&blob, &mut read).expect("the blob decodes");
    let back = store.ids()[0];
    assert_eq!(state(&store, back), &after);
    assert!(store.mob_ref(back).persistent);
  }

  #[test]
  fn r576_a_child_stays_a_child_and_its_witch_is_grown() {
    // Villager document 13.4 and 13.6.
    let (mut world, mut player, mut store) = scene(NIGHT);
    let id = settler(&mut store, &world, 8.5, 8.5);
    mob(&mut store, id).growth = -7_000;
    let size = |store: &EntityStore| {
      let params = &store.get(id).expect("in the store").body.params;
      (params.width, params.height)
    };
    let mut rng = Rng::new(5);
    for kind in [MobKind::ZombieVillager, MobKind::Villager] {
      within(&mut world, &mut player, &mut rng, |ctx| {
        store.turn(id, kind, ctx.world, ctx.rng);
      });
      assert_eq!(store.mob_ref(id).growth, -7_000, "{kind:?}");
      assert_eq!(size(&store), (0.49, 0.98), "{kind:?}");
    }
    assert!(!store.mob_ref(id).persistent, "a villager needs no mark");
    let cow = beast(&mut store, &world, MobKind::Cow, 9.5, 8.5);
    let strike = haiku_core::Vec3::new(8.5, 64.0, 8.5);
    within(&mut world, &mut player, &mut rng, |ctx| {
      for one in [id, cow] {
        store.strike_mob(one, strike, ctx);
      }
    });
    let witch = store.mob_ref(id);
    assert_eq!((witch.kind, witch.health), (MobKind::Witch, 26.0));
    assert!(witch.persistent && !witch.is_baby());
    assert!(witch.villager().is_none(), "nothing is left of its trades");
    assert_eq!(size(&store), (0.6, 1.95));
    let fire = |id: EntityId| {
      store.get(id).expect("in the store").body.fire_ticks
    };
    assert_eq!((fire(id), fire(cow)), (0, FIRE_TICKS));
    assert!(store.mob_ref(cow).health < 10.0, "a cow is hurt as before");
  }

  #[test]
  fn r576_a_zombie_kills_a_penned_villager_and_it_turns() {
    // Villager document 14.1, test 9, by the zombie's own blows.
    let (mut world, mut player, mut store) = scene(NIGHT);
    world.difficulty = Difficulty::Hard;
    world.rules.advance_time = false;
    let mut rng = Rng::new(5);
    wall_in(&mut world, PEN);
    let id = settler(&mut store, &world, 9.5, 8.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 7.5, 8.5);
    let mut ticks = 0;
    while store.mob_ref(id).kind == MobKind::Villager {
      ticks += 1;
      assert!(ticks < 2_000, "it lives after {ticks} ticks");
      live(&mut store, &mut world, &mut player, &mut rng, 1);
    }
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    let turned = store.mob_ref(id);
    assert_eq!(turned.kind, MobKind::ZombieVillager);
    assert_eq!(turned.health, 20.0, "they leave each other alone");
    assert_eq!(store.mob_ref(zombie).health, 20.0);
  }

  /// A zombie villager in the pen that has Weakness and the trades `list`,
  /// in a night that does not end.
  fn patient(
    list: Option<TradeList>,
  ) -> (World, Player, EntityStore, EntityId) {
    let (mut world, player, mut store) = scene(NIGHT);
    world.rules.advance_time = false;
    wall_in(&mut world, PEN);
    let id = beast(&mut store, &world, MobKind::ZombieVillager, 8.5, 8.5);
    if let Some(list) = list {
      own(&mut store, id).set_trades(list);
    }
    let state = mob(&mut store, id);
    state.persistent = false;
    state.effects.add(weakness());
    (world, player, store, id)
  }

  /// The Weakness of a splash potion (R548).
  fn weakness() -> EffectInstance {
    EffectInstance::timed(StatusEffect::Weakness, 0, 1_800)
  }

  /// Lets the player use one of two `food` on `id`. Returns whether it was
  /// taken, which uses up exactly one.
  fn feed(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
    food: FoodKind,
  ) -> bool {
    let stack = ItemStack::of(ItemKind::Food(food), 2, Content::get());
    *player.inventory.hand_mut(Hand::Main) = Some(stack);
    let took = within(world, player, &mut Rng::new(5), |ctx| {
      store.use_on(id, Hand::Main, ctx)
    });
    let left = player.inventory.hand(Hand::Main).map_or(0, |s| s.count);
    assert_eq!(left, if took { 1 } else { 2 });
    took
  }

  /// Runs ticks until the zombie villager `id` is a villager again, and
  /// returns how many it took.
  fn wait_for_cure(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    rng: &mut Rng,
    id: EntityId,
  ) -> u32 {
    let mut ticks = 0;
    while store.mob_ref(id).kind == MobKind::ZombieVillager {
      ticks += 1;
      assert!(ticks <= 6_000, "not cured after {ticks} ticks");
      live(store, world, player, rng, 1);
    }
    ticks
  }

  #[test]
  fn r576_test_10_a_cure_takes_3600_to_6000_ticks() {
    // Villager document 13.5, and test 10 of section 14.1.
    let golden = FoodKind::GoldenApple;
    for seed in 0..4 {
      let (mut world, mut player, mut store, id) =
        patient(Some(traded_cleric()));
      let mut rng = Rng::new(seed);
      live(&mut store, &mut world, &mut player, &mut rng, 3);
      assert!(feed(&mut store, &mut world, &mut player, id, golden));
      let sick = store.mob_ref(id);
      assert!(sick.effects.get(StatusEffect::Weakness).is_none());
      let strength = sick.effects.get(StatusEffect::Strength);
      assert_eq!(strength.map(|fx| fx.duration), Some(None), "no end");
      assert!(sick.persistent);
      let ticks =
        wait_for_cure(&mut store, &mut world, &mut player, &mut rng, id);
      assert!(ticks >= 3_600, "cured after {ticks} ticks");
      let cured = store.mob_ref(id);
      assert_eq!((cured.kind, cured.health), (MobKind::Villager, 20.0));
      let nausea = cured.effects.get(StatusEffect::Nausea);
      assert_eq!(nausea.map(|fx| fx.duration), Some(Some(200)));
      assert!(cured.effects.get(StatusEffect::Strength).is_none());
      let villager = state(&store, id);
      assert_eq!(villager.reputation(), 125, "20 times 5, and 25");
      assert_eq!(villager.trades(), Some(&traded_cleric()));
      assert_eq!(villager.cure, None);
    }
  }

  #[test]
  fn r576_the_days_before_a_cure_take_nothing_off_the_thanks() {
    // Villager document 9.1: a cure gives 125 at once. The business of 10
    // loses 2 on each of the three days that it was a zombie villager.
    let (mut world, mut player, mut store, id) =
      patient(Some(traded_cleric()));
    let villager = own(&mut store, id);
    villager.judge(OpinionKind::Business, 10, world.game_time);
    villager.cure = Some(Cure {
      ticks: 1,
      by_player: true,
    });
    world.game_time += 3 * TICKS_PER_DAY;
    let mut rng = Rng::new(5);
    for tick in 1..=2 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert_eq!(store.mob_ref(id).kind, MobKind::Villager);
      let reputation = state(&store, id).reputation();
      assert_eq!(reputation, 125 + 4, "in tick {tick}");
    }
  }

  #[test]
  fn r576_infinite_materials_keep_the_apple_and_the_ingot() {
    // L4172.
    let (mut world, mut player, mut store, id) = patient(None);
    player.abilities.infinite_materials = true;
    let golem = beast(&mut store, &world, MobKind::IronGolem, 14.5, 8.5);
    mob(&mut store, golem).health = 50.0;
    let golden = ItemKind::Food(FoodKind::GoldenApple);
    for (target, kind) in [(id, golden), (golem, ItemKind::IronIngot)] {
      let stack = ItemStack::of(kind, 1, Content::get());
      *player.inventory.hand_mut(Hand::Main) = Some(stack.clone());
      let took = within(&mut world, &mut player, &mut Rng::new(5), |ctx| {
        store.use_on(target, Hand::Main, ctx)
      });
      assert!(took, "{kind:?} does nothing");
      assert_eq!(player.inventory.hand(Hand::Main), Some(&stack));
    }
    assert!(state(&store, id).cure.is_some());
    assert_eq!(store.mob_ref(golem).health, 75.0);
  }

  #[test]
  fn r576_only_a_weak_zombie_villager_takes_a_golden_apple() {
    // Villager document 13.5, step 1.
    let (mut world, mut player, mut store, id) = patient(None);
    let mut use_on = |store: &mut EntityStore, id: EntityId, food| {
      feed(store, &mut world, &mut player, id, food)
    };
    let golden = FoodKind::GoldenApple;
    assert!(!use_on(&mut store, id, FoodKind::EnchantedGoldenApple));
    mob(&mut store, id).effects.clear();
    assert!(!use_on(&mut store, id, golden), "it is not weak");
    assert!(!store.mob_ref(id).persistent);
    mob(&mut store, id).effects.add(weakness());
    assert!(use_on(&mut store, id, golden));
    let cure = state(&store, id).cure;
    mob(&mut store, id).effects.add(weakness());
    assert!(!use_on(&mut store, id, golden), "a cure runs already");
    assert_eq!(state(&store, id).cure, cure);
    let (world, ..) = scene(NIGHT);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 8.5, 12.5);
    mob(&mut store, zombie).effects.add(weakness());
    assert!(!use_on(&mut store, zombie, golden), "no zombie is cured");
  }

  #[test]
  fn r576_a_cure_goes_on_after_a_save() {
    let (mut world, mut player, mut store, id) = patient(None);
    let mut rng = Rng::new(5);
    let golden = FoodKind::GoldenApple;
    assert!(feed(&mut store, &mut world, &mut player, id, golden));
    live(&mut store, &mut world, &mut player, &mut rng, 50);
    store.take_dirty_chunks();
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(store.take_dirty_chunks(), vec![HOME], "each tick counts");
    let left = state(&store, id).cure.expect("it runs").ticks;
    let blob = store.take_chunk(HOME);
    let mut read = DecodeContext::new(Content::get());
    store.load_chunk(&blob, &mut read).expect("the blob decodes");
    let back = store.ids()[0];
    let cure = state(&store, back).cure.expect("it runs on");
    assert_eq!((cure.ticks, cure.by_player), (left, true));
    let strength = store.mob_ref(back).effects.get(StatusEffect::Strength);
    assert_eq!(strength.map(|fx| fx.duration), Some(None));
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let later = state(&store, back).cure.expect("it runs on").ticks;
    assert_eq!(later, left - 1);
  }

  #[test]
  fn r576_a_cure_drops_the_gear_that_is_not_cursed() {
    // Villager document 13.5, step 7.
    let c = Content::get();
    let (mut world, mut player, mut store, id) = patient(None);
    let iron = |piece: ArmorPiece| {
      ItemStack::of(ItemKind::Armor(piece, ArmorMaterial::Iron), 1, c)
    };
    let helmet = iron(ArmorPiece::Helmet);
    let curse = vec![(Enchantment::CurseOfBinding, 1)];
    let cursed = iron(ArmorPiece::Chestplate).with_enchants(curse, c);
    let zombie = mob(&mut store, id);
    zombie.equip(EquipmentSlot::Head, Some(helmet.clone()), c);
    zombie.equip(EquipmentSlot::Chest, Some(cursed), c);
    own(&mut store, id).cure = Some(Cure {
      ticks: 1,
      by_player: false,
    });
    live(&mut store, &mut world, &mut player, &mut Rng::new(5), 1);
    assert_eq!(store.mob_ref(id).kind, MobKind::Villager);
    assert_eq!(state(&store, id).reputation(), 0, "he did not cure it");
    let fallen: Vec<&ItemStack> = store
      .entities
      .values()
      .filter_map(|entity| match &entity.kind {
        EntityKind::Item(item) => Some(&item.stack),
        _ => None,
      })
      .collect();
    assert_eq!(fallen, vec![&helmet]);
  }

  #[test]
  fn r576_a_cured_villager_that_never_traded_needs_a_job_site() {
    // Villager document 13.5, the last paragraph.
    let cases = [
      (cleric_trades(), false, Job::Unemployed, None),
      (cleric_trades(), true, CLERIC, Some(SITE)),
      (traded_cleric(), false, CLERIC, None),
      // It looks for one like every villager that lost its own (5.2).
      (traded_cleric(), true, CLERIC, None),
    ];
    for (list, stand, job, site) in cases {
      let traded = list.has_traded();
      let (mut world, mut player, mut store, id) = patient(Some(list));
      if stand {
        put(&mut world, SITE, BlockKind::BrewingStand);
      }
      own(&mut store, id).cure = Some(Cure {
        ticks: 1,
        by_player: true,
      });
      live(&mut store, &mut world, &mut player, &mut Rng::new(5), 1);
      let villager = state(&store, id);
      assert_eq!(villager.job(), job, "traded {traded}, a stand {stand}");
      assert_eq!(villager.places().site, site);
      let kind = PlaceKind::JobSite(Profession::Cleric);
      assert_eq!(store.has_room_at(SITE, kind), site.is_none());
    }
  }

  #[test]
  fn r576_bars_and_beds_around_it_count_up_to_14() {
    // Villager document 13.5, step 4: 9 by 9 by 9 cells.
    let (mut world, _, _) = scene(NIGHT);
    assert_eq!(helpers(&world, PEN), 0);
    put_bed(&mut world, BlockPos::new(8, 64, 12));
    assert_eq!(helpers(&world, PEN), 2, "both halves");
    put(&mut world, BlockPos::new(13, 64, 8), BlockKind::IronBars);
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut world, BlockPos::new(8, 65, 8), stone);
    assert_eq!(helpers(&world, PEN), 2, "five cells away, and a stone");
    for x in 4..=12 {
      put(&mut world, BlockPos::new(x, 68, 4), BlockKind::IronBars);
    }
    assert_eq!(helpers(&world, PEN), 11);
    for x in 4..=12 {
      put(&mut world, BlockPos::new(x, 60, 12), BlockKind::IronBars);
    }
    assert_eq!(helpers(&world, PEN), 14, "20 stand there");
  }

  #[test]
  fn r576_14_bars_shorten_a_cure() {
    // Villager document 13.5, step 4: 14 bars take 0.042 more off a tick
    // on average, so 6,000 ticks become about 5,758. The 18 over the pen are
    // near it wherever it stands.
    let (mut world, mut player, mut store, id) = patient(None);
    for x in 7..=9 {
      for z in 7..=9 {
        for y in 67..=68 {
          put(&mut world, BlockPos::new(x, y, z), BlockKind::IronBars);
        }
      }
    }
    own(&mut store, id).cure = Some(Cure {
      ticks: 6_000,
      by_player: true,
    });
    // An apple would have marked it. Without the mark it can vanish, since
    // the player is more than 32 blocks away.
    mob(&mut store, id).persistent = true;
    let mut rng = Rng::new(5);
    let ticks =
      wait_for_cure(&mut store, &mut world, &mut player, &mut rng, id);
    assert!((5_600..5_900).contains(&ticks), "{ticks} ticks");
  }
}
