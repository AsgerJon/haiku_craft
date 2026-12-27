//! How villagers notice an iron golem, and how they call one (villager
//! document, 13.3; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{MobKind, StateFlags};
use haiku_core::{Aabb, BlockPos, EntityId, Vec3};

use super::villagers::living_villager;
use super::{block_feet, EntityStore};
use crate::golem_call::GolemCall;
use crate::item_entity::is_tangible;
use crate::mob_tick_context::MobTickContext;
use crate::spawn_reason::SpawnReason;
use crate::stand::feet_cell;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two looks of a villager for an iron golem (13.3).
const LOOK_PACE: u64 = 200;

/// How far it notices one, in cells (13.3).
const LOOK_RANGE: f64 = 16.0;

/// How far from the caller the villagers count, in cells (13.3).
const CALL_RANGE: f64 = 10.0;

/// The ticks within which a villager must have slept to qualify (13.3).
const SLEPT_WITHIN: u64 = 24_000;

/// Ticks for which a villager does not qualify after it noticed an iron
/// golem or stood near a call that brought one (13.3).
const CONTENT_TICKS: u64 = 600;

/// How many random spots one call tries (13.3).
const SPOTS: u32 = 10;

/// How far such a spot is from the caller sideways at most, in cells along
/// x and along z (13.3).
const SPOT_SIDE: i32 = 8;

/// How far it is up or down at most, in cells (13.3).
const SPOT_UP: i32 = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Lets the villager with its feet at `feet` look for an iron golem when
  /// its turn has come, every 200 ticks (villager document, 13.3). A new
  /// one and one that was just loaded look at once.
  ///
  /// APPROX: "within 16 cells" goes from feet to feet and needs no free line
  /// between the eyes, as test 7 of the document is worded.
  pub(super) fn look_for_golem(
    &self,
    villager: &mut Villager,
    feet: Vec3,
    now: u64,
  ) {
    if now < villager.day.golem_look {
      return;
    }
    villager.day.golem_look = now + LOOK_PACE;
    let mut golems = self.census.golems.iter();
    if golems.any(|seen| (seen.feet - feet).length() <= LOOK_RANGE) {
      villager.golem_seen = Some(now);
      villager.day.unsaved = true;
    }
  }

  /// Lets the villager `caller` call for an iron golem (villager document,
  /// 13.3). It comes when enough living villagers within 10 cells qualify,
  /// the caller included, and there is a spot for it. No villager within
  /// that range qualifies for another call in the next 600 ticks. Returns
  /// whether it came.
  ///
  /// It walks over all entities. A call comes after a talk, and every 100
  /// ticks of a panic.
  ///
  /// APPROX: the distance goes from feet to feet. The document does not ask
  /// that the others panic too, so the calm ones count. Those that run only
  /// since another one has warned them do not count for a panic (16.8;
  /// R577).
  ///
  /// # Panics
  ///
  /// When `caller` is not in the store.
  pub(super) fn call_golem(
    &mut self,
    caller: EntityId,
    why: GolemCall,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let now = ctx.world.game_time;
    let feet = self.entities[&caller].body.pos;
    let near: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| (e.body.pos - feet).length() <= CALL_RANGE)
      .filter(|e| living_villager(e).is_some())
      .map(|e| e.id)
      .collect();
    let willing = near
      .iter()
      .map(|&id| self.villager(id))
      .filter(|villager| qualifies(villager, now))
      .filter(|villager| {
        let warned = villager.day.alarm.is_only_warned();
        !(warned && why == GolemCall::Panicking)
      })
      .count();
    if willing < why.needed() || !self.bring_golem(feet, ctx) {
      return false;
    }
    for id in near {
      self.villager_mut(id).golem_seen = Some(now);
      self.mark_home(id);
    }
    true
  }

  /// Puts an iron golem near a villager with its feet at `feet`, on one of
  /// up to 10 random spots (13.3). Returns whether one of them worked.
  ///
  /// APPROX: a spot is a random column at most 8 cells away along x and z,
  /// and in it the highest place that fits, at most 6 cells up or down. A
  /// random height would fail most of the time on flat ground.
  fn bring_golem(
    &mut self,
    feet: Vec3,
    ctx: &mut MobTickContext<'_>,
  ) -> bool {
    let from = feet_cell(feet);
    for _ in 0..SPOTS {
      let dx = ctx.rng.range_i32(-SPOT_SIDE, SPOT_SIDE);
      let dz = ctx.rng.range_i32(-SPOT_SIDE, SPOT_SIDE);
      for dy in (-SPOT_UP..=SPOT_UP).rev() {
        let at = from.add(dx, dy, dz);
        if !self.fits_golem(at, ctx) {
          continue;
        }
        let why = SpawnReason::VillagerCall;
        let kind = MobKind::IronGolem;
        let spot = block_feet(at);
        // The summon looks at the blocks, so an error means no room.
        let made = self.summon(kind, spot, why, &*ctx.world, ctx.rng);
        if made.is_ok() {
          return true;
        }
      }
    }
    false
  }

  /// Whether an iron golem can come to the cell `at`, as far as `summon`
  /// does not look at it: the floor carries it, the cell and the one above
  /// it are dry, and no creature and no player is in its way (13.3).
  ///
  /// APPROX: any fluid counts as water. The two cells have to be free; a
  /// golem is 2.7 blocks high and 1.4 wide, and `summon` asks for that.
  fn fits_golem(&self, at: BlockPos, ctx: &MobTickContext<'_>) -> bool {
    let w = &*ctx.world;
    let carries = w.block(at.add(0, -1, 0)).is_some_and(|floor| {
      let info = w.content().blocks.info(floor);
      info.flags.contains(StateFlags::SPAWNABLE_ON)
    });
    let dry = w.fluid(at).is_none() && w.fluid(at.add(0, 1, 0)).is_none();
    if !(carries && dry) {
      return false;
    }
    let def = self.content.mob(MobKind::IronGolem);
    let room = Aabb::of_body(block_feet(at), def.width, def.height);
    let player = is_tangible(ctx.player)
      && ctx.player.body.aabb().intersects(&room);
    !player && self.boxes_in(room).is_empty()
  }
}

/// Whether `villager` qualifies for a call at the time `now`: it slept
/// within the last 24,000 ticks, and has not noticed an iron golem nor stood
/// near a call that brought one in the last 600 (13.3).
fn qualifies(villager: &Villager, now: u64) -> bool {
  let rested = villager
    .last_slept
    .is_some_and(|then| now.saturating_sub(then) < SLEPT_WITHIN);
  let content = villager
    .golem_seen
    .is_some_and(|then| now.saturating_sub(then) < CONTENT_TICKS);
  rested && !content
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::{beast, within, NIGHT};
  use crate::entity_store::village_day::tests::{
    live, mob, put, scene, state, wall_in,
  };
  use crate::entity_store::village_talk::tests::{own, stander};
  use haiku_content::{
    BlockKind, Content, DamageSource, DamageType, RockKind,
  };
  use haiku_core::Rng;
  use haiku_player::Player;
  use haiku_world::World;

  /// The game time at which the tests begin, so that there is a day of time
  /// before it.
  const NOW: u64 = 30_000;

  /// The middle of the pen of the tests.
  const PEN: BlockPos = BlockPos::new(8, 64, 8);

  /// The field at the clock time `time`, and `n` villagers that have slept,
  /// `gap` blocks apart in a row from x = 7.5 on.
  fn folk(
    time: u64,
    n: u8,
    gap: f64,
  ) -> (World, Player, EntityStore, Vec<EntityId>) {
    let (mut world, player, mut store) = scene(time);
    world.game_time = NOW;
    let ids = (0..n)
      .map(|i| {
        let x = 7.5 + gap * f64::from(i);
        let id = stander(&mut store, &world, x);
        own(&mut store, id).last_slept = Some(NOW);
        id
      })
      .collect();
    (world, player, store, ids)
  }

  /// How many iron golems live in `store`.
  fn golems(store: &EntityStore) -> usize {
    store.living_feet(MobKind::IronGolem).len()
  }

  #[test]
  fn r576_five_that_talk_or_three_that_panic_bring_a_golem() {
    // Villager document 13.3, and tests 7 and 8 of section 14.1.
    let causes = [(GolemCall::Talking, 5), (GolemCall::Panicking, 3)];
    for (why, needed) in causes {
      for n in [needed - 1, needed] {
        let (mut world, mut player, mut store, ids) = folk(100, n, 2.0);
        let mut rng = Rng::new(5);
        store.take_dirty_chunks();
        let came = within(&mut world, &mut player, &mut rng, |ctx| {
          store.call_golem(ids[0], why, ctx)
        });
        assert_eq!(came, n == needed, "{n} for {why:?}");
        assert_eq!(golems(&store), usize::from(came));
        let seen = came.then_some(NOW);
        for id in ids {
          assert_eq!(state(&store, id).golem_seen, seen);
        }
        assert_eq!(!store.take_dirty_chunks().is_empty(), came);
      }
    }
  }

  #[test]
  fn r576_who_did_not_sleep_or_saw_a_golem_does_not_qualify() {
    // Villager document 13.3, with three for a panic.
    let day_ago = NOW - SLEPT_WITHIN;
    let cases = [
      (None, None, false),
      (Some(day_ago), None, false),
      (Some(day_ago + 1), None, true),
      (Some(NOW), Some(NOW - CONTENT_TICKS + 1), false),
      (Some(NOW), Some(NOW - CONTENT_TICKS), true),
    ];
    for (slept, seen, want) in cases {
      let (mut world, mut player, mut store, ids) = folk(100, 3, 2.0);
      let villager = own(&mut store, ids[2]);
      villager.last_slept = slept;
      villager.golem_seen = seen;
      let mut rng = Rng::new(5);
      let came = within(&mut world, &mut player, &mut rng, |ctx| {
        store.call_golem(ids[0], GolemCall::Panicking, ctx)
      });
      assert_eq!(came, want, "slept {slept:?}, saw one {seen:?}");
    }
  }

  #[test]
  fn r577_a_villager_that_was_only_warned_does_not_count_for_a_panic() {
    // Villager document 16.8, Warning others.
    for warned in [true, false] {
      let (mut world, mut player, mut store, ids) = folk(100, 3, 2.0);
      let alarm = &mut own(&mut store, ids[2]).day.alarm;
      if warned {
        alarm.warn(Vec3::new(20.5, 64.0, 8.5));
      }
      let mut rng = Rng::new(5);
      let came = within(&mut world, &mut player, &mut rng, |ctx| {
        store.call_golem(ids[0], GolemCall::Panicking, ctx)
      });
      assert_eq!(came, !warned);
    }
  }

  #[test]
  fn r576_the_next_call_comes_600_ticks_after_one_that_worked() {
    // Villager document 13.3. The fourth one stands 12 cells away.
    let (mut world, mut player, mut store, ids) = folk(100, 4, 4.0);
    let mut rng = Rng::new(5);
    let mut call = |store: &mut EntityStore, world: &mut World| {
      within(world, &mut player, &mut rng, |ctx| {
        store.call_golem(ids[0], GolemCall::Panicking, ctx)
      })
    };
    assert!(call(&mut store, &mut world));
    assert_eq!(state(&store, ids[2]).golem_seen, Some(NOW));
    assert_eq!(state(&store, ids[3]).golem_seen, None, "too far away");
    world.game_time += CONTENT_TICKS - 1;
    assert!(!call(&mut store, &mut world));
    world.game_time += 1;
    assert!(call(&mut store, &mut world));
    assert_eq!(golems(&store), 2);
  }

  #[test]
  fn r576_a_call_without_a_spot_changes_nothing() {
    // Villager document 13.3: "If no spot works, nothing happens and the
    // villagers may try again." In the air there is no floor.
    let (mut world, mut player, mut store, ids) = folk(100, 3, 2.0);
    let mut rng = Rng::new(5);
    let lift = |store: &mut EntityStore, y: f64| {
      for &id in &ids {
        store.get_mut(id).expect("in the store").body.pos.y = y;
      }
    };
    let mut call = |store: &mut EntityStore| {
      within(&mut world, &mut player, &mut rng, |ctx| {
        store.call_golem(ids[0], GolemCall::Panicking, ctx)
      })
    };
    lift(&mut store, 80.0);
    assert!(!call(&mut store));
    assert_eq!(state(&store, ids[0]).golem_seen, None);
    lift(&mut store, 64.0);
    assert!(call(&mut store));
  }

  #[test]
  fn r576_a_golem_needs_a_dry_floor_with_nobody_on_it() {
    // Villager document 13.3.
    let (mut world, mut player, mut store, _) = folk(100, 1, 2.0);
    player.body.pos = Vec3::new(20.5, 64.0, 20.5);
    put(&mut world, BlockPos::new(1, 64, 1), BlockKind::Water);
    put(&mut world, BlockPos::new(4, 65, 1), BlockKind::Water);
    put(&mut world, BlockPos::new(1, 63, 4), BlockKind::Air);
    let cases = [
      ((12, 64, 12), true, "the open floor"),
      ((12, 65, 12), false, "in the air"),
      ((1, 64, 1), false, "in water"),
      ((4, 64, 1), false, "with its head in water"),
      ((1, 64, 4), false, "over a hole"),
      ((7, 64, 8), false, "on a villager"),
      ((20, 64, 20), false, "on the player"),
    ];
    let mut rng = Rng::new(5);
    within(&mut world, &mut player, &mut rng, |ctx| {
      for ((x, y, z), want, where_) in cases {
        let at = BlockPos::new(x, y, z);
        assert_eq!(store.fits_golem(at, ctx), want, "{where_}");
      }
      // Under a ceiling two cells high there is no room for it.
      let from = Vec3::new(7.5, 64.0, 8.5);
      let stone = BlockKind::Rock(RockKind::Stone);
      for x in -2..=17 {
        for z in -2..=18 {
          for y in 66..=71 {
            put(ctx.world, BlockPos::new(x, y, z), stone);
          }
        }
      }
      assert!(!store.bring_golem(from, ctx));
    });
    assert_eq!(golems(&store), 0);
  }

  #[test]
  fn r576_test_7_five_that_talk_at_the_bell_call_a_golem() {
    // Villager document 14.1, test 7.
    let (mut world, mut player, mut store, _) = folk(9_100, 5, 2.0);
    put(&mut world, BlockPos::new(10, 64, 12), BlockKind::Bell);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 60);
    assert_eq!(golems(&store), 1);
    live(&mut store, &mut world, &mut player, &mut rng, 500);
    assert_eq!(golems(&store), 1, "one is enough");
  }

  #[test]
  fn r576_test_8_a_golem_in_view_keeps_them_from_calling_another() {
    // Villager document 14.1, test 8.
    let (mut world, mut player, mut store, ids) = folk(9_100, 5, 2.0);
    put(&mut world, BlockPos::new(10, 64, 12), BlockKind::Bell);
    beast(&mut store, &world, MobKind::IronGolem, 10.5, 16.5);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    for &id in &ids {
      assert_eq!(state(&store, id).golem_seen, Some(NOW + 1));
    }
    live(&mut store, &mut world, &mut player, &mut rng, 500);
    let spoke = ids.iter().any(|&id| state(&store, id).day.talk_from > 0);
    assert!(spoke, "they talked");
    assert_eq!(golems(&store), 1);
  }

  #[test]
  fn r576_three_that_panic_for_100_ticks_call_a_golem() {
    // Villager document 13.3. The pen keeps them together.
    let (mut world, mut player, mut store, ids) = folk(NIGHT, 3, 1.0);
    let mut rng = Rng::new(5);
    wall_in(&mut world, PEN);
    let fall = DamageSource::new(DamageType::Fall);
    for id in ids {
      let hurt = mob(&mut store, id).hurt(&fall, 1.0, Content::get());
      assert!(hurt.is_some(), "the fall hurts");
    }
    live(&mut store, &mut world, &mut player, &mut rng, 99);
    assert_eq!(golems(&store), 0);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(golems(&store), 1);
  }
}
