//! The night of a villager: lying down, waking, and its bed (villager
//! document, section 7, Rest; R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction, EntityId, Vec3};
use haiku_player::{Body, Player, SleepState};
use haiku_world::{SetBlockFlags, World};

use super::villagers::living_villager;
use super::EntityStore;
use crate::entity_kind::EntityKind;
use crate::mob::face;
use crate::mob_tick_context::MobTickContext;
use crate::nav_view::NavView;
use crate::stand::{feet_cell, head_room, Stand};
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of the top of a bed over the bottom of its cell, in blocks
/// (L1564).
const BED_TOP: f64 = 9.0 / 16.0;

/// Ticks for which a villager that woke early does not lie down again
/// (villager document, 7, marked (V) there).
const WAKEFUL_TICKS: u64 = 100;

/// How far a bell is heard, in cells (APPROX; see `EntityStore::ring`).
const EARSHOT: f64 = 48.0;

/// The levels beside a bed where a villager that rises is put, from that of
/// the bed.
const BESIDE: [i32; 3] = [0, -1, 1];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Frees the bed with its head half at `bed` for the player who uses it:
  /// a villager that sleeps there wakes (villager document, 7: "its bed is
  /// ... used by someone else"; R574). The bed counts as empty afterwards,
  /// also when nobody lay in it: a sleeper that a command removed leaves
  /// its mark behind.
  pub fn free_bed(&mut self, bed: BlockPos, w: &mut World) {
    for entity in self.entities.values_mut() {
      let chunk = entity.chunk();
      let EntityKind::Mob(mob) = &mut entity.kind else {
        continue;
      };
      let Some(villager) = &mut mob.villager else {
        continue;
      };
      if villager.asleep && villager.places.bed == Some(bed) {
        wake(villager, true, &mut entity.body, w);
        self.dirty.insert(chunk);
        // It may stand beside the bed now, in the next chunk.
        self.dirty.insert(entity.chunk());
      }
    }
    set_occupied(w, bed, false);
  }

  /// The bell at `at` rang: every villager that hears it hides for 15
  /// seconds, and one that sleeps wakes (villager document, 13.2 and 7;
  /// R576).
  ///
  /// APPROX: a bell is heard within 48 cells, from the feet to the middle of
  /// the bell, whatever stands between. The document gives no distance for
  /// it, and 48 cells for the bell that a villager looks for (5).
  pub fn ring(&mut self, at: BlockPos, w: &mut World) {
    let middle = at.center();
    for entity in self.entities.values_mut() {
      let chunk = entity.chunk();
      let far = (entity.body.pos - middle).length() > EARSHOT;
      if far || living_villager(entity).is_none() {
        continue;
      }
      let EntityKind::Mob(mob) = &mut entity.kind else {
        continue;
      };
      let villager = mob.villager.as_deref_mut().expect("it is a villager");
      villager.day.alarm.ring();
      if villager.asleep {
        wake(villager, true, &mut entity.body, w);
        self.dirty.insert(chunk);
        // It may stand beside the bed now, in the next chunk.
        self.dirty.insert(entity.chunk());
      }
    }
  }

  /// Empties the bed of the villager `id`, which was killed in its sleep.
  /// Does nothing for another entity.
  pub(super) fn clear_deathbed(&mut self, id: EntityId, w: &mut World) {
    let Some(mob) = self.mob_mut(id) else {
      return;
    };
    let Some(villager) = &mut mob.villager else {
      return;
    };
    if std::mem::take(&mut villager.asleep) {
      if let Some(bed) = villager.places.bed {
        set_occupied(w, bed, false);
      }
    }
  }
}

/// The cell of the foot half of the bed whose head half is at `head`, or
/// `None` when no bed stands there or its chunk is not loaded.
pub(super) fn bed_foot(w: &World, head: BlockPos) -> Option<BlockPos> {
  let s = bed_state(w, head)?;
  let facing = w
    .content()
    .blocks
    .value(s, PropertyKey::HorizontalFacing)
    .expect("a bed faces a side");
  // A bed faces from its foot to its head (`bed_head` of the player crate).
  let toward = Direction::HORIZONTAL[usize::from(facing)];
  Some(head.offset(toward.opposite()))
}

/// Whether nobody sleeps in the bed with its head half at `head`, as far as
/// the block tells.
pub(super) fn is_empty_bed(w: &World, head: BlockPos) -> bool {
  bed_state(w, head).is_some_and(|s| {
    w.content().blocks.value(s, PropertyKey::Occupied) == Some(0)
  })
}

/// Whether the player sleeps in the bed with its head half at `head`.
pub(super) fn sleeps_in(player: &Player, head: BlockPos) -> bool {
  matches!(player.sleep, SleepState::Asleep { bed, .. } if bed == head)
}

/// Lays the villager down in the bed with its head half at `head`, beside
/// which it stands. Nothing happens when the bed is gone or the player lies
/// in it: the villager sees that in its next tick.
///
/// Whether the bed is free is judged by who holds it, and never by its
/// block: a villager from a save finds its own bed occupied.
pub(super) fn lie_down(
  villager: &mut Villager,
  head: BlockPos,
  body: &mut Body,
  ctx: &mut MobTickContext<'_>,
) {
  let Some(foot) = bed_foot(ctx.world, head) else {
    return;
  };
  if sleeps_in(ctx.player, head) {
    return;
  }
  set_occupied(ctx.world, head, true);
  let middle = head.center();
  let top = f64::from(head.y) + BED_TOP;
  body.pos = Vec3::new(middle.x, top, middle.z);
  body.prev_pos = body.pos;
  body.velocity = Vec3::ZERO;
  body.fall_distance = 0.0;
  let feet = foot.center() - middle;
  face(body, feet.x, feet.z);
  body.prev_yaw = body.yaw;
  villager.asleep = true;
  villager.last_slept = Some(ctx.world.game_time);
}

/// One tick of a villager that may be asleep. It wakes when the rest period
/// ends, and early when it is hurt, pushed off its bed, or its bed is gone
/// or used by the player (7). Returns whether it sleeps on.
///
/// `marks` tells whether it is time to sleep (`is_bedtime`), which it never
/// is under the open sky in a thunderstorm (16.8; R577), and whether it was
/// hurt. Food that is thrown to it wakes it when it takes it
/// (`village_pickup.rs`, R575), and a bell when it rings
/// (`EntityStore::ring`, R576).
pub(super) fn sleep_on(
  villager: &mut Villager,
  marks: (bool, bool),
  body: &mut Body,
  ctx: &mut MobTickContext<'_>,
) -> bool {
  if !villager.asleep {
    return false;
  }
  let (bedtime, hurt) = marks;
  let feet = feet_cell(body.pos);
  // `check_places` has run in this tick, so a bed that is gone is `None`.
  let in_bed = villager.places.bed.is_some_and(|head| {
    let lies = feet == head || bed_foot(ctx.world, head) == Some(feet);
    lies && !sleeps_in(ctx.player, head)
  });
  let early = hurt || !in_bed;
  if bedtime && !early {
    return true;
  }
  wake(villager, early, body, ctx.world);
  false
}

/// Wakes the villager. One that wakes `early` does not lie down again for
/// 100 ticks (7).
///
/// Its body stood upright in the bed, where it may have no room under a
/// ceiling of two cells. It is then put beside the bed (APPROX).
pub(super) fn wake(
  villager: &mut Villager,
  early: bool,
  body: &mut Body,
  w: &mut World,
) {
  let now = w.game_time;
  villager.asleep = false;
  villager.last_slept = Some(now);
  if early {
    villager.day.awake_until = now + WAKEFUL_TICKS;
  }
  let Some(head) = villager.places.bed else {
    return;
  };
  set_occupied(w, head, false);
  if w.collisions(body.aabb()).is_empty() {
    return;
  }
  if let Some(feet) = bedside(w, head, head_room(body.params.height)) {
    body.pos = feet;
    body.prev_pos = feet;
    body.velocity = Vec3::ZERO;
  }
}

/// Where a villager stands that gets out of the bed with its head half at
/// `head`: on the first side of either half with a floor and `room` pixels
/// of room over it.
fn bedside(w: &World, head: BlockPos, room: i32) -> Option<Vec3> {
  let foot = bed_foot(w, head)?;
  let view = NavView::new(w);
  let halves = [head, foot];
  for half in halves {
    for side in Direction::HORIZONTAL {
      let beside = half.offset(side);
      if halves.contains(&beside) {
        continue;
      }
      let stand = BESIDE
        .into_iter()
        .find_map(|dy| Stand::in_cell(&view, beside.add(0, dy, 0), room));
      if let Some(stand) = stand {
        return Some(stand.feet());
      }
    }
  }
  None
}

/// The state of the bed half at `at`, or `None` when no bed stands there or
/// its chunk is not loaded.
fn bed_state(w: &World, at: BlockPos) -> Option<BlockStateId> {
  let s = w.block(at)?;
  let kind = w.content().blocks.kind_of(s);
  matches!(kind, BlockKind::Bed(_)).then_some(s)
}

/// Marks the bed with its head half at `head` as occupied or not. Does
/// nothing when it is gone.
fn set_occupied(w: &mut World, head: BlockPos, taken: bool) {
  let Some(s) = bed_state(w, head) else {
    return;
  };
  let blocks = &w.content().blocks;
  let next = blocks.with_value(s, PropertyKey::Occupied, u8::from(taken));
  w.set_block(head, next, SetBlockFlags::DEFAULT)
    .expect("the block was read a moment ago");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::{beast, within};
  use crate::entity_store::village_day::tests::{
    feet, live, mob, put, put_bed, scene, settler, state, BED,
  };
  use haiku_content::{
    Content, DamageSource, DamageType, DecodeContext, MobKind, PlaceKind,
    RockKind,
  };
  use haiku_core::{ChunkPos, Rng};

  /// The chunk of the bed.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// A night in the field, and a villager that sleeps in `BED`.
  fn sleeper() -> (World, Player, EntityStore, Rng, EntityId) {
    let (mut world, mut player, mut store) = scene(13_000);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 6.5, 9.5);
    assert!(store.claims.take(BED, PlaceKind::Bed.room(), id));
    let own = mob(&mut store, id).villager.as_mut().expect("its state");
    own.places.bed = Some(BED);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    assert!(state(&store, id).is_asleep(), "it went to bed");
    assert!(!is_empty_bed(&world, BED));
    (world, player, store, rng, id)
  }

  /// Deals `points` of damage by a creature to `id`.
  fn strike(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
    points: f32,
  ) {
    let mut rng = Rng::new(9);
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let blow = DamageSource::new(DamageType::MobAttack);
    let outcome = store.hurt(id, &blow, points, &mut ctx);
    assert!(outcome.is_some(), "the blow lands");
  }

  #[test]
  fn r574_a_sleeper_lies_on_its_bed_with_its_head_at_the_head_half() {
    let (_, _, store, _, id) = sleeper();
    let at = feet(&store, id);
    assert_eq!((at.x, at.z), (3.5, 12.5));
    assert!((at.y - (64.0 + BED_TOP)).abs() < 1e-9);
    // Its feet point to the foot half, which is to the east.
    let yaw = store.get(id).expect("in the store").body.yaw;
    let feet_side = Direction::from_yaw(yaw);
    assert_eq!(feet_side, Direction::East);
    assert!(state(&store, id).last_slept.is_some());
  }

  #[test]
  fn r574_a_sleeper_that_is_hurt_wakes_and_stays_up_for_100_ticks() {
    // Villager document 7.
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    strike(&mut store, &mut world, &mut player, id, 1.0);
    assert!(state(&store, id).is_panicking(), "it runs (R576)");
    for tick in 0..100 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert!(!state(&store, id).is_asleep(), "asleep after {tick} ticks");
      assert!(is_empty_bed(&world, BED));
    }
    live(&mut store, &mut world, &mut player, &mut rng, 900);
    assert!(state(&store, id).is_asleep(), "it goes back to bed");
  }

  #[test]
  fn r574_a_sleeper_wakes_from_any_harm_and_runs() {
    // Villager document 7: "it is hurt", whatever hurts it. Until R576 it
    // did not run from magic, as an animal does not (L4643). The document
    // has it panic "when it is hurt" (13.1), with no list of harms.
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    let harm = DamageSource::new(DamageType::Magic);
    let hurt = mob(&mut store, id).hurt(&harm, 1.0, Content::get());
    assert!(hurt.is_some(), "the harm lands");
    assert!(state(&store, id).is_panicking(), "13.1");
    for tick in 0..100 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert!(!state(&store, id).is_asleep(), "asleep after {tick} ticks");
    }
    assert!(is_empty_bed(&world, BED));
  }

  #[test]
  fn r574_a_sleeper_wakes_when_its_bed_breaks() {
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    put(&mut world, BED, BlockKind::Air);
    put(&mut world, BED.add(1, 0, 0), BlockKind::Air);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!state(&store, id).is_asleep());
    assert_eq!(state(&store, id).places().bed, None);
  }

  #[test]
  fn r574_a_sleeper_wakes_when_it_is_pushed_off_its_bed() {
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    let entity = store.get_mut(id).expect("in the store");
    entity.body.pos = Vec3::new(3.5, 64.0, 14.5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!state(&store, id).is_asleep());
    assert!(is_empty_bed(&world, BED));
    assert_eq!(state(&store, id).places().bed, Some(BED), "still its own");
  }

  #[test]
  fn r574_the_player_gets_the_sleeper_out_of_the_bed() {
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    store.take_dirty_chunks();
    store.free_bed(BED, &mut world);
    assert!(!state(&store, id).is_asleep());
    assert!(is_empty_bed(&world, BED));
    assert_eq!(store.take_dirty_chunks(), vec![HOME]);
    player.sleep = SleepState::Asleep {
      bed: BED,
      ticks: 0,
    };
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert_eq!(state(&store, id).places().bed, None, "it is the player's");
    assert!(!state(&store, id).is_asleep());
  }

  #[test]
  fn r574_a_sleeper_that_is_killed_leaves_an_empty_bed() {
    let (mut world, mut player, mut store, _, id) = sleeper();
    strike(&mut store, &mut world, &mut player, id, 100.0);
    assert!(!state(&store, id).is_asleep());
    assert!(is_empty_bed(&world, BED));
    assert!(store.has_room_at(BED, PlaceKind::Bed));
  }

  #[test]
  fn r574_a_sleeper_sleeps_on_after_a_save() {
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    let blob = store.take_chunk(HOME);
    let mut ctx = DecodeContext::new(Content::get());
    store.load_chunk(&blob, &mut ctx).expect("the blob decodes");
    let back = store.ids()[0];
    assert_ne!(back, id);
    for _ in 0..10 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert!(state(&store, back).is_asleep());
    }
    assert_eq!(state(&store, back).places().bed, Some(BED));
    assert!(store.claims.holds(BED, back));
  }

  #[test]
  fn r576_a_sleeper_that_turns_leaves_an_empty_bed() {
    // Villager document 5.4 and 13.4. A ceiling two cells over the floor
    // leaves no room to stand on the bed.
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    for x in 1..=6 {
      for z in 10..=14 {
        let at = BlockPos::new(x, 66, z);
        put(&mut world, at, BlockKind::Rock(RockKind::Stone));
      }
    }
    world.difficulty = haiku_world::Difficulty::Hard;
    let zombie = beast(&mut store, &world, MobKind::Zombie, 5.5, 9.5);
    let bite = DamageSource::new(DamageType::MobAttack).by(zombie, false);
    let outcome = within(&mut world, &mut player, &mut rng, |ctx| {
      store.hurt(id, &bite, 100.0, ctx)
    });
    assert!(outcome.is_some_and(|outcome| outcome.killed));
    assert_eq!(mob(&mut store, id).kind, MobKind::ZombieVillager);
    assert!(!state(&store, id).is_asleep() && is_empty_bed(&world, BED));
    let body = &store.get(id).expect("in the store").body;
    assert!(world.collisions(body.aabb()).is_empty(), "it has room");
    let next = settler(&mut store, &world, 8.5, 9.5);
    assert!(store.claims.take(BED, PlaceKind::Bed.room(), next));
  }

  #[test]
  fn r576_a_bell_wakes_a_sleeper_and_it_goes_back_to_bed_later() {
    // Villager document 7 and 13.2.
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    store.take_dirty_chunks();
    store.ring(BlockPos::new(8, 64, 8), &mut world);
    assert!(!state(&store, id).is_asleep() && is_empty_bed(&world, BED));
    assert_eq!(store.take_dirty_chunks(), vec![HOME], "it is saved");
    for tick in 0..299 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      assert!(!state(&store, id).is_asleep(), "asleep after {tick} ticks");
    }
    assert!(state(&store, id).is_hiding());
    let gap = (feet(&store, id) - BED.center()).horizontal_length();
    assert!(gap < 3.0, "it is {gap} blocks from its bed");
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert!(state(&store, id).is_asleep(), "it lies down again");
  }

  #[test]
  fn r574_a_villager_rises_beside_a_bed_under_a_low_ceiling() {
    // A ceiling two cells over the floor leaves no room to stand on a bed.
    let (mut world, mut player, mut store, mut rng, id) = sleeper();
    for x in 1..=6 {
      for z in 10..=14 {
        let at = BlockPos::new(x, 66, z);
        put(&mut world, at, BlockKind::Rock(RockKind::Stone));
      }
    }
    live(&mut store, &mut world, &mut player, &mut rng, 20);
    assert!(state(&store, id).is_asleep(), "it does not mind");
    world.clock.set(24_020);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!state(&store, id).is_asleep());
    let cell = feet_cell(feet(&store, id));
    assert_eq!(cell.y, 64);
    let gap = (cell.x - 3).abs().min((cell.x - 4).abs());
    assert_eq!(gap + (cell.z - 12).abs(), 1, "it is at {cell:?}");
  }
}
