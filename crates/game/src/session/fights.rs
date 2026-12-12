//! The fights of the stronghold in the session (stronghold design 9.1,
//! 11.1, 11.2; R534): the start, the waves behind closed gates, the win
//! and the loss.
//!
//! One fight runs at most, for the one player: it starts when a player
//! without the arena's credit stands on the arena floor, and ends in a
//! win (the credit is granted, the gates open, the lamps are lit) or a
//! loss (the defenders vanish and the gates open). A save and a reload
//! in the middle of a fight is a loss on load (APPROX): the fight is
//! runtime state, and `tick_fights` removes the defenders that a loaded
//! chunk brings back, since no running fight owns them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{Aabb, BlockPos, ChunkPos, Rng, Vec3, CHUNK_WIDTH};
use haiku_gen::{CellBox, PlanPart, PointKind, ARENA_PLACE_SLOTS};
use haiku_mobs::{Defender, SummonError};
use haiku_player::GameMode;
use haiku_world::{ChunkStatus, Difficulty, SetBlockFlags};

use super::Session;
use crate::defender_unit::DefenderUnit;
use crate::fight::Fight;
use crate::wave_plan::WavePlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the player a creature is placed, in cells, while a place
/// that far can be found. APPROX: the design gives no figure.
const PLAYER_DISTANCE: f64 = 8.0;

/// The cells above the floor that the arena clears for a creature when
/// no free place was found: the tallest defender is 2.4 high (R490).
const RECLAIM_HEIGHT: i32 = 3;

/// The salt of the stream that places creatures (R534).
const PLACE_SALT: u64 = 0x504C_4143_455F_3534;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: runs the fight of the stronghold the player is in
  /// (stronghold design 11.1, R534).
  ///
  /// It first removes every living defender that no running fight owns:
  /// those that a loaded chunk brought back after a save in the middle of
  /// a fight, and those of a fight that ended in another dimension. Then
  /// a running fight is advanced, or a new one is started when the
  /// player stands on an arena floor without its credit.
  pub(super) fn tick_fights(&mut self) {
    let running = self.fight.as_ref().map(|f| f.key());
    self.entities.remove_defenders_except(running);
    let here = self.arena_here();
    match running {
      Some(key) => self.advance_fight(key, here),
      None => {
        if let Some(key) = here {
          self.maybe_start_fight(key);
        }
      }
    }
  }

  /// The arena the player stands in, as `(site, level, arena)`, or
  /// `None` when he is in no arena of a stronghold. The gates and the
  /// doors are not the floor of an arena.
  fn arena_here(&self) -> Option<(u32, u8, u8)> {
    let place = self.stronghold_place()?;
    let plan = self.stronghold_plan()?;
    if plan.is_sanctuary() {
      return None;
    }
    let arena = match place.part {
      PlanPart::FirstRank => 0,
      PlanPart::SecondRank => 1,
      PlanPart::Champion => 2,
      _ => return None,
    };
    Some((self.stronghold_index()?, place.level, arena))
  }

  /// Starts the fight of `key` when the rules allow (design 11.1).
  fn maybe_start_fight(&mut self, key: (u32, u8, u8)) {
    let (site, level, arena) = key;
    let spectator = self.player.game_mode == GameMode::Spectator;
    if self.player.dead || spectator {
      return;
    }
    if self.level.strongholds.has_credit(site, level, arena) {
      return;
    }
    let Some(cells) = self.sync.cells_of(site) else {
      return;
    };
    let plan = std::sync::Arc::clone(
      self.stronghold_plan().expect("the player is in a plan"),
    );
    let room = *plan
      .boxes_of(part_of(arena))
      .find(|b| b.level == level)
      .expect("the plan names the arena the player stands in");
    // The arena and its gates must be in loaded chunks: the gates to
    // close, and the arena so that every defender a save left in it is
    // loaded, and swept, before the fight begins.
    if !cells.gates_loaded(&self.world, level, arena)
      || !self.box_is_full(&room.area)
    {
      return;
    }
    // The gates must be clear of the player's body, which a gate would
    // trap.
    let body = self.player.body.aabb();
    let gate_hit = cells.gate_cells(level, arena).iter().any(|p| {
      let lo = Vec3::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
      Aabb::new(lo, lo + Vec3::new(1.0, 1.0, 1.0)).intersects(&body)
    });
    if gate_hit {
      return;
    }
    if self.world.difficulty == Difficulty::Peaceful {
      // APPROX: no creature can exist on Peaceful, so the fight is won
      // at once on entry; the design says nothing about Peaceful.
      self.level.strongholds.grant(site, level, arena);
      self.chat.push(format!(
        "Level {level}, {}: won at once, there are no creatures on \
Peaceful.",
        arena_name(arena)
      ));
      self.sync.ask();
      self.reconcile_stronghold();
      return;
    }
    let content = self.world.content();
    let waves = WavePlan::draw(self.level.seed, site, level, arena, content);
    let seed = self.level.seed as u64 ^ PLACE_SALT;
    let rng = Rng::new(seed.wrapping_add(self.world.game_time));
    let fight = Fight::new(key, room.area, room.feet, waves, rng);
    self.fight = Some(fight);
    cells.set_gates(&mut self.world, level, arena, true);
    self.sync.ask();
    self.summon_wave(0);
    self.chat.push(format!(
      "Level {level}, {}: the gates close.",
      arena_name(arena)
    ));
  }

  /// Advances the running fight `key`: ends it when it is lost or won,
  /// and summons the next wave when the present one has fallen.
  fn advance_fight(
    &mut self,
    key: (u32, u8, u8),
    here: Option<(u32, u8, u8)>,
  ) {
    // A dead player, one who left the arena (a teleport or a change of
    // dimension; the closed gates stop him on foot), and a body that is
    // no longer in the stronghold lose it.
    if self.player.dead || here != Some(key) {
      self.finish_fight(false);
      return;
    }
    // APPROX: if the difficulty was set to Peaceful in the middle of a
    // fight, the fight is won at once, as on entry.
    if self.world.difficulty == Difficulty::Peaceful {
      self.finish_fight(true);
      return;
    }
    if self.entities.living_defenders(key) > 0 {
      return;
    }
    let fight = self.fight.as_ref().expect("a fight runs");
    if fight.is_last_wave() {
      self.finish_fight(true);
    } else {
      let next = fight.wave + 1;
      self.summon_wave(next);
    }
  }

  /// Ends the running fight: the defenders vanish, the gates open, and
  /// on a win the credit is granted and the lamps of the arena are lit
  /// (design 11.1).
  ///
  /// A fight that is lost in another dimension, or after the chunks of
  /// its gates unloaded, cannot write its gates: the block pass opens them
  /// when the chunks load again.
  fn finish_fight(&mut self, won: bool) {
    let fight = self.fight.take().expect("a fight runs");
    let (site, level, arena) = fight.key();
    self.entities.remove_defenders_except(None);
    if let Some(cells) = self.sync.cells_of(site) {
      cells.set_gates(&mut self.world, level, arena, false);
    }
    if won {
      let first = self.level.strongholds.grant(site, level, arena);
      if first {
        self.chat.push(format!(
          "Level {level}, {}: won. The gates open and the lights come on.",
          arena_name(arena)
        ));
      }
    } else {
      self.chat.push(format!(
        "Level {level}, {}: lost. The defenders vanish and the gates \
open.",
        arena_name(arena)
      ));
    }
    self.sync.ask();
    self.reconcile_stronghold();
  }

  /// Summons the wave `index` of the running fight.
  ///
  /// # Panics
  ///
  /// When no free place for a creature is found in the arena, or the
  /// world refuses a summon for a reason other than a blocked place.
  fn summon_wave(&mut self, index: usize) {
    let fight = self.fight.as_mut().expect("a fight runs");
    fight.wave = index;
    let units = fight.plan.waves[index].clone();
    let key = fight.key();
    let mut rng = fight.rng.clone();
    let home = fight.home;
    let mark = Defender::new(key, home.lo, home.hi);
    let mut taken: Vec<Vec3> = Vec::new();
    for unit in units {
      let feet = self.place_defender(&unit, mark, &mut rng, &taken);
      taken.push(feet);
    }
    let fight = self.fight.as_mut().expect("a fight runs");
    fight.rng = rng;
    let n = u32::try_from(taken.len()).expect("a wave fits u32");
    fight.summoned += n;
  }

  /// Summons one defender in its arena and returns the feet point.
  ///
  /// The places are the plan's defender places of the arena's interior
  /// (R541): floor, shallow water or the top of a ledge, never lava. They
  /// are tried in a drawn order, those `PLAYER_DISTANCE` from the player
  /// first, and first the ones no creature of this wave took. When a
  /// wave has more creatures than places, the later ones share a place.
  /// When every place is blocked, by blocks the player set, the arena
  /// takes one back: its cells are cleared and the creature stands
  /// there (APPROX: the design has no rule for a blocked arena, and a
  /// blocked floor must neither stop a fight nor crash the game).
  fn place_defender(
    &mut self,
    unit: &DefenderUnit,
    mark: Defender,
    rng: &mut Rng,
    taken: &[Vec3],
  ) -> Vec3 {
    let spec = unit.spec(mark);
    let (_, level, arena) = mark.key();
    let player = self.player.body.pos;
    let mut places: Vec<Vec3> = self
      .defender_places(level, arena)
      .iter()
      .map(|c| {
        Vec3::new(
          f64::from(c.x) + 0.5,
          f64::from(c.y),
          f64::from(c.z) + 0.5,
        )
      })
      .collect();
    assert!(
      !places.is_empty(),
      "the plan names no defender place for arena {:?}",
      mark.key()
    );
    for i in (1..places.len()).rev() {
      let n = u32::try_from(i + 1).expect("a few places fit u32");
      places.swap(i, rng.below(n) as usize);
    }
    let near =
      |p: &Vec3| (*p - player).horizontal_length() < PLAYER_DISTANCE;
    let used = |p: &Vec3| taken.iter().any(|t| (*t - *p).length() < 1.0);
    places.sort_by_key(|p| (used(p), near(p)));
    for feet in &places {
      let got = self.entities.summon_defender(
        &spec,
        *feet,
        &self.world,
        &mut self.rng,
      );
      match got {
        Ok(_) => return *feet,
        Err(SummonError::Obstructed) => continue,
        Err(e) => panic!(
          "a defender of arena {:?} cannot be summoned at {feet:?}: {e}",
          mark.key()
        ),
      }
    }
    let feet = places[0];
    let base = BlockPos::containing(feet);
    let air = self.world.content().blocks.default_state(BlockKind::Air);
    for up in 0..RECLAIM_HEIGHT {
      let cell = base.add(0, up, 0);
      self
        .world
        .set_block(cell, air, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("an arena cell {cell:?} refused: {e:?}"));
    }
    let got =
      self
        .entities
        .summon_defender(&spec, feet, &self.world, &mut self.rng);
    if let Err(e) = got {
      panic!(
        "a {:?} of arena {:?} cannot stand at the cleared {feet:?}: {e}",
        unit.kind,
        mark.key()
      );
    }
    feet
  }

  /// The feet cells where a defender of `arena` on `level` may stand at
  /// the start of its wave, as the plan near the player names them for
  /// the interior it drew (R541).
  fn defender_places(&self, level: u8, arena: u8) -> Vec<BlockPos> {
    let Some((_, plan)) = self.stronghold_watch().near_plan() else {
      return Vec::new();
    };
    plan
      .points_of(PointKind::DefenderPlace)
      .filter(|p| p.level == level && p.slot / ARENA_PLACE_SLOTS == arena)
      .map(|p| p.pos)
      .collect()
  }

  /// Notes that a defender of a fight has fallen (R534). The win does not
  /// depend on it, since the fight counts the living, but the count is
  /// kept for the checks.
  pub(super) fn note_defender_died(&mut self, tag: Defender) {
    if let Some(fight) = self.fight.as_mut() {
      if fight.key() == tag.key() {
        fight.fallen += 1;
      }
    }
  }

  /// Whether every chunk that the cells of `area` lie in is loaded and
  /// `Full`.
  fn box_is_full(&self, area: &CellBox) -> bool {
    let chunks = |a: usize| {
      area.lo[a].div_euclid(CHUNK_WIDTH)..=area.hi[a].div_euclid(CHUNK_WIDTH)
    };
    chunks(0).all(|cx| {
      chunks(2).all(|cz| {
        self
          .world
          .chunk(ChunkPos::new(cx, cz))
          .is_some_and(|c| c.status == ChunkStatus::Full)
      })
    })
  }

  /// The running fight, if any.
  pub fn fight(&self) -> Option<&Fight> {
    self.fight.as_ref()
  }
}

/// The plan part of the arena `arena`.
///
/// # Panics
///
/// When `arena` is not 0 to 2.
fn part_of(arena: u8) -> PlanPart {
  match arena {
    0 => PlanPart::FirstRank,
    1 => PlanPart::SecondRank,
    2 => PlanPart::Champion,
    _ => panic!("an arena is 0 to 2, got {arena}"),
  }
}

/// The name of the arena `arena` for the chat.
fn arena_name(arena: u8) -> &'static str {
  match arena {
    0 => "first rank arena",
    1 => "second rank arena",
    _ => "champion arena",
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, PropertyKey};
  use haiku_gen::PlanPart;
  use haiku_mobs::EntityKind;
  use haiku_save::RecordChange;
  use haiku_world::Difficulty;

  use super::super::stronghold_fixture::{
    arena_part, full_cells, go, is_kind, kill_defenders, living, middle,
    open, reopen, room, run, run_until, scratch, site_of, stand,
    wait_ring,
  };
  use super::*;
  use crate::stronghold_cells::StrongholdCells;

  /// Everything that one fixture test needs of the world.
  struct Scene {
    session: Session,
    dir: std::path::PathBuf,
    site: u32,
    level: u8,
    plan: std::sync::Arc<haiku_gen::StrongholdPlan>,
    cells: StrongholdCells,
  }

  /// A session on a new world, with the stronghold nearest to the
  /// origin, its first built level and its cells.
  fn scene(tag: &str) -> Scene {
    let dir = scratch(tag);
    let session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    Scene {
      session,
      dir,
      site: site.index,
      level: site.first_number(),
      plan,
      cells,
    }
  }

  impl Scene {
    /// Goes to the middle of the arena `arena` of the first level.
    fn enter(&mut self, arena: u8) {
      let b = room(&self.plan, arena_part(arena), self.level);
      go(&mut self.session, middle(&b));
    }

    /// Goes to the staging hall of the first level.
    fn go_hall(&mut self) {
      let b = room(&self.plan, PlanPart::Staging, self.level);
      go(&mut self.session, middle(&b));
    }

    /// Whether every gate cell of `arena` holds `kind`.
    fn gates_are(&self, arena: u8, kind: BlockKind) -> bool {
      let all = self.cells.gate_cells(self.level, arena);
      let cells = full_cells(&self.session, all);
      assert!(!cells.is_empty(), "the arena has gates in loaded chunks");
      cells.iter().all(|c| is_kind(&self.session, *c, kind))
    }

    /// Whether every lamp of `arena` is lit (`true`) or unlit.
    fn lamps_lit(&self, arena: u8, lit: bool) -> bool {
      let b = &Content::get().blocks;
      let lamp = b.default_state(BlockKind::WardedLamp);
      let want = if lit {
        b.with_value(lamp, PropertyKey::Lit, 1)
      } else {
        lamp
      };
      let all = self.cells.lamp_cells(self.level, arena);
      let cells = full_cells(&self.session, all);
      assert!(!cells.is_empty(), "the arena has lamps in loaded chunks");
      cells
        .iter()
        .all(|c| self.session.world.block(*c) == Some(want))
    }

    /// The wave plan the world draws for `arena` of the first level.
    fn waves(&self, arena: u8) -> WavePlan {
      WavePlan::draw(
        crate::session::stronghold_fixture::SEED,
        self.site,
        self.level,
        arena,
        Content::get(),
      )
    }

    /// The record changes of the next `n` ticks, all together.
    fn changes_over(&mut self, n: u32) -> Vec<RecordChange> {
      let mut all = Vec::new();
      for _ in 0..n {
        run(&mut self.session, 1);
        all.extend_from_slice(self.session.stronghold_changes());
      }
      all
    }
  }

  #[test]
  fn r534_a_fight_starts_on_the_floor_and_runs_its_waves_in_order() {
    let mut t = scene("waves");
    let arena = 0;
    let waves = t.waves(arena);
    t.go_hall();
    assert!(t.session.fight().is_none(), "the hall starts nothing");
    assert!(t.gates_are(arena, BlockKind::Air));
    assert!(t.lamps_lit(arena, false));
    t.enter(arena);
    let fight = t.session.fight().expect("the fight started on entry");
    assert_eq!(fight.key(), (t.site, t.level, arena));
    assert_eq!(fight.wave, 0);
    // The gates close and the first wave stands.
    assert!(t.gates_are(arena, BlockKind::WardedGrate));
    assert_eq!(living(&t.session), waves.waves[0].len());
    let kinds = |s: &Session| {
      let mut v: Vec<_> = s
        .entities
        .defenders()
        .iter()
        .map(|(id, _, _)| match &s.entities.get(*id).unwrap().kind {
          EntityKind::Mob(m) => format!("{:?}", m.kind),
          _ => panic!("a mob"),
        })
        .collect();
      v.sort();
      v
    };
    let mut want: Vec<String> =
      waves.waves[0].iter().map(|u| format!("{:?}", u.kind)).collect();
    want.sort();
    assert_eq!(kinds(&t.session), want, "the drawn creatures");
    // Each wave comes when the last of the one before has fallen.
    let mut fallen = 0;
    for (i, wave) in waves.waves.iter().enumerate() {
      let fight = t.session.fight().expect("still running");
      assert_eq!(fight.wave, i);
      assert_eq!(living(&t.session), wave.len(), "wave {i}");
      assert!(t.gates_are(arena, BlockKind::WardedGrate), "wave {i}");
      // A wave that is not fully down does not bring the next.
      if wave.len() > 1 {
        let ids: Vec<_> = t.session.entities.defenders();
        let first = ids[0].0;
        if let EntityKind::Mob(m) =
          &mut t.session.entities.get_mut(first).unwrap().kind
        {
          m.health = 0.0;
        }
        run(&mut t.session, 3);
        assert_eq!(t.session.fight().expect("running").wave, i);
        fallen += 1;
      }
      let rest = kill_defenders(&mut t.session);
      if i + 1 < waves.waves.len() {
        run(&mut t.session, 3);
        fallen += rest as u32;
        assert_eq!(t.session.fight().expect("running").fallen, fallen);
      }
    }
    // The last wave fell: the fight is won.
    let changes = t.changes_over(4);
    assert!(t.session.fight().is_none(), "the fight ended");
    assert_eq!(living(&t.session), 0);
    let record = t.session.stronghold_record();
    assert!(record.has_credit(t.site, t.level, arena));
    assert!(!record.has_credit(t.site, t.level, 1));
    let granted = changes
      .iter()
      .filter(|c| matches!(c, RecordChange::Granted { .. }))
      .count();
    assert_eq!(granted, 1, "the credit is granted once: {changes:?}");
    assert!(t.gates_are(arena, BlockKind::Air), "the gates open");
    assert!(t.lamps_lit(arena, true), "the lights come on");
    // Nothing was farmed: no item and no orb lies in the arena. Only
    // the arena is looked at: elsewhere in the loaded chunks an animal
    // may have left an item of its own (a hen's egg), which is no drop
    // of the fight.
    let home = room(&t.plan, arena_part(arena), t.level).area;
    assert!(t
      .session
      .entities
      .ids()
      .iter()
      .map(|id| t.session.entities.get(*id).unwrap())
      .filter(|e| home.contains(BlockPos::containing(e.body.pos)))
      .all(|e| matches!(e.kind, EntityKind::Mob(_))));
  }

  #[test]
  fn r534_a_blocked_floor_does_not_stop_the_next_wave() {
    // A player who fills the arena floor with blocks must not crash the
    // game or skip a wave: the arena clears a place for each creature.
    let mut t = scene("blocked");
    let arena = 0;
    let waves = t.waves(arena);
    t.enter(arena);
    assert!(t.session.fight().is_some(), "the fight started");
    let b = room(&t.plan, arena_part(arena), t.level);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(haiku_content::RockKind::Stone));
    let here = BlockPos::containing(t.session.player.body.pos);
    let (lo, hi) = (b.area.lo, b.area.hi);
    for x in lo[0]..=hi[0] {
      for z in lo[2]..=hi[2] {
        if (x - here.x).abs() <= 1 && (z - here.z).abs() <= 1 {
          continue;
        }
        for y in b.feet..b.feet + 3 {
          t.session
            .world
            .set_block(BlockPos::new(x, y, z), stone, SetBlockFlags::DEFAULT)
            .expect("the arena is loaded");
        }
      }
    }
    kill_defenders(&mut t.session);
    run_until(&mut t.session, "the second wave", None, |s| {
      s.fight().is_some_and(|f| f.wave == 1)
    });
    assert_eq!(living(&t.session), waves.waves[1].len(), "all of wave 2");
  }

  #[test]
  fn r534_a_won_arena_stays_empty_and_another_fight_leaves_it_won() {
    let mut t = scene("empty");
    t.session.stronghold_record_mut().grant(t.site, t.level, 0);
    t.enter(0);
    run(&mut t.session, 40);
    assert!(t.session.fight().is_none(), "no fight with the credit");
    assert_eq!(living(&t.session), 0);
    assert!(t.gates_are(0, BlockKind::Air));
    assert!(t.lamps_lit(0, true), "a won arena's lamps are lit");
    // The next arena is still a fight, and the won one is not touched.
    t.enter(1);
    assert_eq!(t.session.fight().expect("started").arena, 1);
    assert!(t.gates_are(0, BlockKind::Air));
    assert!(t.lamps_lit(1, false));
    // Walking back into the won arena ends the fight as lost, and the
    // won arena stays empty.
    t.enter(0);
    run(&mut t.session, 3);
    assert!(t.session.fight().is_none());
    assert_eq!(living(&t.session), 0);
  }

  #[test]
  fn r534_dying_loses_the_fight_resets_it_and_keeps_earlier_wins() {
    let mut t = scene("death");
    t.session.stronghold_record_mut().grant(t.site, t.level, 0);
    t.enter(1);
    assert!(t.session.fight().is_some());
    assert!(t.gates_are(1, BlockKind::WardedGrate));
    let before = t.session.stronghold_record().clone();
    t.session.player.health = 0.0;
    run_until(&mut t.session, "the death", None, |s| s.player.dead);
    run(&mut t.session, 2);
    assert!(t.session.fight().is_none(), "a dead player loses");
    assert_eq!(living(&t.session), 0, "the defenders vanish");
    assert_eq!(t.session.stronghold_record(), &before, "nothing won");
    assert!(t.session.stronghold_record().has_credit(t.site, t.level, 0));
    assert!(t.gates_are(1, BlockKind::Air), "the gates open");
    assert!(t.lamps_lit(0, true), "an earlier win stays won");
    assert!(t.lamps_lit(1, false));
    // The fight can start again.
    t.session.respawn();
    run_until(&mut t.session, "the respawn", None, |s| !s.player.dead);
    t.enter(1);
    let fight = t.session.fight().expect("it starts again");
    assert_eq!(fight.wave, 0);
    assert_eq!(fight.fallen, 0);
    assert_eq!(living(&t.session), t.waves(1).waves[0].len());
  }

  #[test]
  fn r534_leaving_the_arena_by_teleport_loses_the_fight() {
    let mut t = scene("leave");
    t.enter(2);
    assert!(t.session.fight().is_some());
    assert!(t.gates_are(2, BlockKind::WardedGrate));
    t.go_hall();
    assert!(t.session.fight().is_none());
    assert_eq!(living(&t.session), 0);
    assert!(t.gates_are(2, BlockKind::Air));
    assert!(!t.session.stronghold_record().has_credit(t.site, t.level, 2));
    assert!(t.session.stronghold_record().touched_sites().is_empty());
  }

  #[test]
  fn r534_a_reload_in_the_middle_of_a_fight_is_a_loss_on_load() {
    let mut t = scene("reload");
    t.enter(1);
    let first = t.waves(1).waves[0].len();
    assert_eq!(living(&t.session), first);
    // The creatures are written with their chunk, tagged.
    let Scene { session, dir, .. } = t;
    session.close().expect("saves");
    let mut again = reopen(&dir);
    let at = again.player.body.pos;
    wait_ring(&mut again, at);
    run(&mut again, 3);
    // The old creatures are gone and a new fight began: exactly one
    // wave stands, not two.
    let fight = again.fight().expect("the player is in the arena");
    assert_eq!((fight.wave, fight.fallen), (0, 0));
    assert_eq!(living(&again), first, "no creature of the old fight");
    assert!(
      !again.stronghold_record().has_credit(
        again.stronghold_index().expect("inside"),
        fight.level,
        fight.arena
      ),
      "a reload in a fight wins nothing"
    );
  }

  #[test]
  fn r534_gates_that_a_save_holds_closed_open_when_their_chunks_load() {
    let mut t = scene("stale_gates");
    // The arena is won, so that standing in it starts nothing.
    t.session.stronghold_record_mut().grant(t.site, t.level, 1);
    t.enter(1);
    assert!(t.session.fight().is_none());
    assert!(t.gates_are(1, BlockKind::Air));
    // A save of a lost fight: the gates are grates and no fight runs.
    t.cells.set_gates(&mut t.session.world, t.level, 1, true);
    for pos in t.cells.chunks().to_vec() {
      if let Some(chunk) = t.session.world.chunk_mut(pos) {
        chunk.dirty = true;
      }
    }
    assert!(t.gates_are(1, BlockKind::WardedGrate));
    let (site, level) = (t.site, t.level);
    let Scene { session, dir, .. } = t;
    session.close().expect("saves");
    let mut again = reopen(&dir);
    let at = again.player.body.pos;
    wait_ring(&mut again, at);
    run(&mut again, 3);
    let plan = again.generator.stronghold_plan(
      &again.generator.stronghold_site_nearest(0, 0),
    );
    let cells = StrongholdCells::of(&plan, Content::get());
    let gate = full_cells(&again, cells.gate_cells(level, 1));
    assert!(!gate.is_empty(), "the gate chunks are loaded");
    assert!(
      gate.iter().all(|c| is_kind(&again, *c, BlockKind::Air)),
      "the gates of a won arena open on load"
    );
    assert!(again.stronghold_record().has_credit(site, level, 1));
  }

  #[test]
  fn r534_on_peaceful_a_fight_is_won_at_once_on_entry() {
    let mut t = scene("peaceful");
    t.session.world.difficulty = Difficulty::Peaceful;
    t.enter(0);
    run(&mut t.session, 3);
    assert!(t.session.fight().is_none());
    assert_eq!(living(&t.session), 0, "no creature exists on Peaceful");
    assert!(t.session.stronghold_record().has_credit(t.site, t.level, 0));
    assert!(t.gates_are(0, BlockKind::Air));
    assert!(t.lamps_lit(0, true));
    // The second arena is won on entry too, in its turn.
    t.enter(1);
    run(&mut t.session, 3);
    assert!(t.session.stronghold_record().has_credit(t.site, t.level, 1));
  }

  #[test]
  fn r534_defenders_in_a_real_arena_stay_inside_it() {
    let mut t = scene("home");
    t.enter(2);
    let fight = t.session.fight().expect("started");
    let home = fight.home;
    for _ in 0..150 {
      t.session.player.health = 20.0;
      run(&mut t.session, 1);
      for (id, tag, alive) in t.session.entities.defenders() {
        if !alive {
          continue;
        }
        let at = t.session.entities.get(id).unwrap().body.pos;
        assert!(tag.holds(at), "a defender left its box: {at:?}");
        assert_eq!((tag.home_lo, tag.home_hi), (home.lo, home.hi));
      }
    }
    assert!(living(&t.session) > 0);
  }

  #[test]
  fn r534_the_gate_does_not_close_on_a_body_that_overlaps_it() {
    let mut t = scene("gate_body");
    // The feet are in the arena, one tenth from the wall, and the body
    // reaches into the gate cells of that wall: no fight starts, so that
    // the grate does not close on him.
    let gate = t.cells.gate_cells(t.level, 0)[0];
    let b = room(&t.plan, PlanPart::FirstRank, t.level);
    let south = gate.z > b.area.hi[2];
    let z = if south {
      f64::from(b.area.hi[2]) + 0.9
    } else {
      f64::from(b.area.lo[2]) + 0.1
    };
    let edge = Vec3::new(f64::from(gate.x) + 0.5, f64::from(b.feet), z);
    go(&mut t.session, edge);
    run(&mut t.session, 3);
    let place = t.session.stronghold_place().expect("in the plan");
    assert_eq!(place.part, PlanPart::FirstRank, "the feet are inside");
    assert!(t.session.fight().is_none(), "the gate would trap him");
    // One step in, the fight starts.
    let inside = Vec3::new(edge.x, edge.y, f64::from(gate.z) - 3.5);
    let inside = if south {
      inside
    } else {
      Vec3::new(edge.x, edge.y, f64::from(gate.z) + 4.5)
    };
    stand(&mut t.session, inside);
    run(&mut t.session, 2);
    assert!(t.session.fight().is_some());
  }
}
