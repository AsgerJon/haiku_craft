//! What the villagers of the store think of the player: how a blow and a
//! killing change it, and who hates the player (villager document, 9.1 and
//! 9.3; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};
use haiku_player::Body;
use haiku_world::World;

use super::village_pickup::PILLOW;
use super::villagers::living_villager;
use super::EntityStore;
use crate::seen::{eye_of, in_sight};
use crate::villager::opinion_kind::OpinionKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the box around a victim extends in which the villagers mind its
/// death, in cells (villager document, 9.1).
const WITNESS_RANGE: f64 = 16.0;

/// The reputation from which on an iron golem attacks a player (villager
/// document, 9.3).
const HATED: i32 = -100;

/// How near to the golem a villager with that opinion is, in cells sideways
/// (villager document, 9.3).
const HATRED_SIDE: f64 = 10.0;

/// How near it is up or down, in cells (villager document, 9.3).
const HATRED_UP: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Whether a living villager within 10 cells of `at` sideways and 8 up or
  /// down has a reputation of -100 or lower for the player (villager
  /// document, 9.3; R575): an iron golem at `at` that no player built then
  /// attacks him. It walks over all entities, so do not ask in every tick.
  pub fn hated_near(&self, at: Vec3) -> bool {
    self.entities.values().any(|entity| {
      let away = entity.body.pos - at;
      let side = away.x.abs().max(away.z.abs());
      side <= HATRED_SIDE
        && away.y.abs() <= HATRED_UP
        && living_villager(entity)
          .is_some_and(|villager| villager.reputation() <= HATED)
    })
  }

  /// Notes that a blow of the player has hurt the villager `id`, which is
  /// still in the store. A blow that it outlives brings anger. One that
  /// `killed` it brings horror to all who see it (villager document, 9.1).
  ///
  /// APPROX: every blow that does damage and names the player as attacker
  /// counts as "hitting", an arrow too. The document wants a player whom the
  /// villagers can identify. There is one player, and invisibility does not
  /// hide him.
  pub(super) fn player_struck(
    &mut self,
    id: EntityId,
    killed: bool,
    w: &World,
  ) {
    let now = w.game_time;
    if !killed {
      self.judge_player(id, OpinionKind::Anger, now);
      return;
    }
    for witness in self.witnesses(id, w) {
      self.judge_player(witness, OpinionKind::Horror, now);
    }
  }

  /// Adds one cause of `kind` to what the villager `id` thinks of the
  /// player.
  ///
  /// # Panics
  ///
  /// When `id` is no villager of the store.
  fn judge_player(&mut self, id: EntityId, kind: OpinionKind, now: u64) {
    let points = u32::from(kind.gain());
    self.villager_mut(id).judge(kind, points, now);
    self.mark_home(id);
  }

  /// The living villagers that see the dead one `victim`: awake, inside the
  /// box that extends 16 cells from it, and with a free line between the
  /// eyes (villager document, 9.1; 13.1 says what seeing is).
  fn witnesses(&self, victim: EntityId, w: &World) -> Vec<EntityId> {
    let mut dead = self.entities[&victim].body.clone();
    // The body of one that lay in bed stands upright there. Under a low
    // ceiling its eyes are in the blocks, so its head on the pillow counts.
    if !w.collisions(dead.aabb()).is_empty() {
      dead.params.eye_height = PILLOW;
    }
    let area = dead.aabb().inflate(
      WITNESS_RANGE,
      WITNESS_RANGE,
      WITNESS_RANGE,
    );
    self
      .entities
      .values()
      .filter(|e| living_villager(e).is_some_and(|v| !v.is_asleep()))
      .filter(|e| e.body.aabb().intersects(&area))
      .filter(|e| eyes_meet(w, &e.body, &dead))
      .map(|e| e.id)
      .collect()
  }
}

/// Whether nothing stands between the eyes of `a` and `b` (villager
/// document, 13.1; `in_sight`).
pub(super) fn eyes_meet(w: &World, a: &Body, b: &Body) -> bool {
  in_sight(w, eye_of(a), eye_of(b))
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
  use crate::mob_tick_context::MobTickContext;
  use crate::villager::Villager;
  use haiku_content::{
    BlockKind, DamageSource, DamageType, PriceMultiplier, RockKind,
  };
  use haiku_core::{BlockPos, ChunkPos, Rng, TICKS_PER_DAY};
  use haiku_items::shown_price;
  use haiku_player::{MeleeHit, Player};

  /// Lets the player hit the villager `id` for `damage`.
  fn hit(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
    damage: f32,
  ) {
    let mut rng = Rng::new(9);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let swing = MeleeHit {
      source: DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true),
      damage,
      knockback: 0.0,
      critical: false,
      sprint_hit: false,
      disables_shield: false,
      strength: 1.0,
      smite: 0,
      bane: 0,
      looting: 0,
      sweep: None,
    };
    let outcome = store.melee(id, &swing, &mut ctx);
    assert!(outcome.is_some(), "the blow lands");
  }

  /// The villager's state of `id` for writing.
  fn own(store: &mut EntityStore, id: EntityId) -> &mut Villager {
    mob(store, id).villager.as_mut().expect("a villager")
  }

  /// The price that `id` shows for an offer of 30 emeralds with the high
  /// multiplier, as in tests 12 to 15 of the document.
  fn price(store: &EntityStore, id: EntityId) -> u8 {
    let reputation = state(store, id).reputation();
    shown_price(30, PriceMultiplier::Equipment, 0, reputation, 0, 64)
  }

  #[test]
  fn r575_tests_11_to_13_a_cure_lowers_the_prices_and_a_part_lasts() {
    // Villager document 14.2: R is 125 at once, and 100 long after.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    let id = settler(&mut store, &world, 8.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    own(&mut store, id).thank(world.game_time);
    let reputation = state(&store, id).reputation();
    assert_eq!(reputation, 125);
    let ordinary = PriceMultiplier::Ordinary;
    let low = shown_price(32, ordinary, 0, reputation, 0, 64);
    assert_eq!(low, 26, "test 11");
    assert_eq!(price(&store, id), 5, "test 12");
    store.take_dirty_chunks();
    world.game_time += 25 * TICKS_PER_DAY;
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(state(&store, id).reputation(), 100);
    assert_eq!(price(&store, id), 10, "test 13");
    assert_eq!(store.take_dirty_chunks(), vec![ChunkPos::new(0, 0)]);
  }

  #[test]
  fn r575_test_14_a_blow_of_the_player_makes_a_villager_angry() {
    // Villager document 9.1 and 14.2.
    let (mut world, mut player, mut store) = scene(100);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let other = settler(&mut store, &world, 10.5, 8.5);
    store.take_dirty_chunks();
    hit(&mut store, &mut world, &mut player, id, 1.0);
    assert_eq!(state(&store, id).reputation(), -25);
    assert_eq!(price(&store, id), 35);
    assert_eq!(store.take_dirty_chunks(), vec![ChunkPos::new(0, 0)]);
    let calm = state(&store, other).reputation();
    assert_eq!(calm, 0, "only the one that was hit minds a blow");
    // A blow that the damage window lets through adds to it.
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 40);
    hit(&mut store, &mut world, &mut player, id, 1.0);
    assert_eq!(state(&store, id).reputation(), -50);
  }

  #[test]
  fn r575_a_blow_of_a_creature_is_not_laid_to_the_player() {
    let (mut world, mut player, mut store) = scene(100);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let near = settler(&mut store, &world, 10.5, 8.5);
    let mut rng = Rng::new(9);
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let bite =
      DamageSource::new(DamageType::MobAttack).by(EntityId(99), false);
    let outcome = store.hurt(id, &bite, 1.0, &mut ctx);
    assert!(outcome.is_some_and(|out| !out.killed));
    assert_eq!(state(&store, id).reputation(), 0);
    let fall = DamageSource::new(DamageType::Fall);
    let outcome = store.hurt(near, &fall, 100.0, &mut ctx);
    assert!(outcome.is_some_and(|out| out.killed));
    assert_eq!(state(&store, id).reputation(), 0);
  }

  #[test]
  fn r575_test_15_a_killing_horrifies_the_villagers_that_see_it() {
    // Villager document 9.1 and 14.2: a box of 16 cells around the victim,
    // and a free line between the eyes.
    let (mut world, mut player, mut store) = scene(100);
    let victim = settler(&mut store, &world, 8.5, 8.5);
    let witness = settler(&mut store, &world, 13.5, 8.5);
    let edge = settler(&mut store, &world, 24.5, 8.5);
    let far = settler(&mut store, &world, 26.5, 8.5);
    let hidden = settler(&mut store, &world, 8.5, 12.5);
    let sleeper = settler(&mut store, &world, 8.5, 5.5);
    own(&mut store, sleeper).asleep = true;
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut world, BlockPos::new(8, 65, 10), stone);
    store.take_dirty_chunks();
    hit(&mut store, &mut world, &mut player, victim, 100.0);
    assert_eq!(state(&store, witness).reputation(), -125);
    assert_eq!(price(&store, witness), 55);
    assert_eq!(state(&store, edge).reputation(), -125, "16 cells away");
    assert_eq!(state(&store, far).reputation(), 0, "18 cells away");
    assert_eq!(state(&store, hidden).reputation(), 0, "behind the wall");
    assert_eq!(state(&store, sleeper).reputation(), 0, "asleep");
    assert_eq!(state(&store, victim).reputation(), 0, "it is dead");
    let marked = store.take_dirty_chunks();
    assert_eq!(marked, [0, 1].map(|x| ChunkPos::new(x, 0)).to_vec());
  }

  #[test]
  fn r575_a_killing_in_a_bed_under_a_low_ceiling_is_seen() {
    // Villager document 9.1. The room is two cells high, so the eyes of the
    // upright body are in the ceiling.
    let (mut world, mut player, mut store) = scene(13_000);
    put_bed(&mut world, BED);
    let victim = settler(&mut store, &world, 5.5, 9.5);
    let witness = settler(&mut store, &world, 6.5, 12.5);
    let lies = Vec3::new(3.5, 64.0 + 9.0 / 16.0, 12.5);
    let sleeper = store.entities.get_mut(&victim).expect("in the store");
    sleeper.body.pos = lies;
    let villager = own(&mut store, victim);
    villager.asleep = true;
    villager.places.bed = Some(BED);
    let stone = BlockKind::Rock(RockKind::Stone);
    for x in 1..=8 {
      for z in 10..=14 {
        put(&mut world, BlockPos::new(x, 66, z), stone);
      }
    }
    hit(&mut store, &mut world, &mut player, victim, 100.0);
    assert_eq!(state(&store, witness).reputation(), -125);
  }

  #[test]
  fn r575_a_golem_minds_a_reputation_of_100_below_zero_near_it() {
    // Villager document 9.3.
    let (mut world, mut player, mut store) = scene(100);
    let id = settler(&mut store, &world, 8.5, 8.5);
    let near = |store: &EntityStore, x: f64, y: f64| {
      store.hated_near(Vec3::new(x, y, 8.5))
    };
    own(&mut store, id).judge(OpinionKind::Anger, 99, 0);
    assert!(!near(&store, 8.5, 64.0), "-99 is not enough");
    own(&mut store, id).judge(OpinionKind::Anger, 1, 0);
    assert!(near(&store, 8.5, 64.0));
    assert!(near(&store, 18.5, 72.0), "10 sideways and 8 up");
    assert!(!near(&store, 18.6, 64.0));
    assert!(!near(&store, 8.5, 72.1));
    assert!(!near(&store, 8.5, 55.9));
    hit(&mut store, &mut world, &mut player, id, 100.0);
    assert!(!near(&store, 8.5, 64.0), "the dead hate nobody");
  }
}
