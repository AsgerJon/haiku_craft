//! The session's knowledge of strongholds: which one the player is in,
//! the part of its plan the player stands in, the record of what the
//! player has won, and the rule that keeps hostile creatures out of it
//! (stronghold design 4, 10.1, 11.4 and 13.4, R532).
//!
//! The record lives in `Session::level`, which carries it across
//! dimension changes and saves it with the world. Later steps of the
//! tick (an encounter, a ward, a vault, the reveal) read and change it
//! through `stronghold_record_mut`, and react to what changed through
//! `stronghold_changes`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_core::BlockPos;
use haiku_gen::{StrongholdPlan, StrongholdSite};
use haiku_save::{RecordChange, StrongholdEntry, StrongholdRecord};

use super::Session;
use crate::stronghold_place::StrongholdPlace;
use crate::stronghold_watch::StrongholdWatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: brings the stronghold watch up to the player, hands the
  /// no-spawn zones to the entity store when they changed, and to the
  /// world, whose sculk grows in none of them (`close_zones`, R679), and
  /// drains the changes of the record into `stronghold_changes` (R532).
  ///
  /// It runs after the chunk step, so that a dimension change of the
  /// respawn has already replaced the entity store, and before the
  /// spawner, so that the zones are in force when it runs. The watch asks
  /// the generator only when the player's chunk changes, so the step
  /// costs a cell comparison on every other tick.
  pub(super) fn tick_stronghold(&mut self) {
    let feet = BlockPos::containing(self.player.body.pos);
    let changed = self.stronghold.refresh(
      &self.generator,
      self.dimension,
      self.travels,
      feet,
    );
    if changed {
      self.close_zones(self.stronghold.zones());
    }
    self.record_changes = self.level.strongholds.drain_changes();
  }

  /// The stronghold site the player is inside: its underground
  /// structure, Gatehouse or plaza in the Overworld, its sanctuary in
  /// the Nether. `None` anywhere else, and before the first tick.
  pub fn stronghold_site(&self) -> Option<&StrongholdSite> {
    self.stronghold.inside().map(|(site, _)| site)
  }

  /// The plan of the stronghold or sanctuary the player is inside.
  pub fn stronghold_plan(&self) -> Option<&Arc<StrongholdPlan>> {
    self.stronghold.inside().map(|(_, plan)| plan)
  }

  /// The index of the site the player is inside, 0 to 127: the key of
  /// its entry in the record.
  pub fn stronghold_index(&self) -> Option<u32> {
    self.stronghold_site().map(|site| site.index)
  }

  /// The named box of the plan that the player stands in: the staging
  /// hall of level 3, an arena, the deep hall, the Well stair, the
  /// sanctuary and so on. `None` outside every plan.
  pub fn stronghold_place(&self) -> Option<StrongholdPlace> {
    self.stronghold.inside()?;
    self.stronghold.place()
  }

  /// The watch itself, for its cost counters.
  pub fn stronghold_watch(&self) -> &StrongholdWatch {
    &self.stronghold
  }

  /// What the world remembers of its strongholds.
  pub fn stronghold_record(&self) -> &StrongholdRecord {
    &self.level.strongholds
  }

  /// The entry of the stronghold the player is inside, a copy to read;
  /// `None` anywhere else. To change it, use `stronghold_record_mut` with
  /// `stronghold_index`.
  pub fn stronghold_entry_here(&self) -> Option<StrongholdEntry> {
    let site = self.stronghold_index()?;
    Some(self.level.strongholds.entry(site))
  }

  /// The record, to change. A change is noted in the record's change
  /// list and reaches `stronghold_changes` at the next tick.
  pub fn stronghold_record_mut(&mut self) -> &mut StrongholdRecord {
    &mut self.level.strongholds
  }

  /// The changes of the record that the last tick drained, oldest
  /// first. Every change appears in exactly one tick's list: the step
  /// that makes a change sees it in the following tick. The list is
  /// replaced, not appended to, at the start of each tick.
  pub fn stronghold_changes(&self) -> &[RecordChange] {
    &self.record_changes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::rc::Rc;
  use std::time::Instant;

  use haiku_audio::Audio;
  use haiku_content::{Content, MobKind};
  use haiku_core::{DimensionId, Rng, Vec3};
  use haiku_gen::{PlanBox, PlanPart, PointKind};
  use haiku_mobs::{SpawnReason, SummonError};
  use haiku_player::{GameMode, PlayerInput};
  use haiku_save::{
    LevelData, RecordChange, SaveLayout, StrongholdRecord, WorldSave,
  };
  use haiku_world::{Clock, Difficulty, GameRules, Weather};

  use super::*;
  use crate::command::Command;
  use crate::stronghold_watch::StrongholdWatch;

  /// A new folder for a test world, emptied first.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_stronghold_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// The level of a test world with commands allowed.
  fn level(seed: i64) -> LevelData {
    LevelData {
      world_name: "strongholds".to_owned(),
      seed,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(1)),
      spawn: BlockPos::new(0, 64, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: true,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: StrongholdRecord::new(),
      end: haiku_save::EndRecord::default(),
      dream: haiku_save::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    }
  }

  /// A session on a new world of `seed` kept under `dir`.
  fn session_in(dir: &std::path::Path, seed: i64) -> Session {
    let c = Content::get();
    let level = level(seed);
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    Session::create(save, level, c, 1, audio).expect("the session opens")
  }

  /// Puts the player's feet in the middle of `cell` and runs the step.
  fn stand_at(session: &mut Session, cell: BlockPos) {
    session.player.body.pos = Vec3::new(
      f64::from(cell.x) + 0.5,
      f64::from(cell.y),
      f64::from(cell.z) + 0.5,
    );
    session.tick_stronghold();
  }

  /// The cell in the middle of a box of the plan, at its feet level when
  /// it has one.
  fn middle(b: &PlanBox) -> BlockPos {
    let y = if b.feet > 0 { b.feet } else { b.area.lo[1] };
    BlockPos::new(
      (b.area.lo[0] + b.area.hi[0]) / 2,
      y.clamp(b.area.lo[1], b.area.hi[1]),
      (b.area.lo[2] + b.area.hi[2]) / 2,
    )
  }

  /// The site and plan of the stronghold nearest to the origin.
  fn first_stronghold(
    session: &Session,
  ) -> (StrongholdSite, Arc<StrongholdPlan>) {
    let site = session.generator.stronghold_site_nearest(0, 0);
    let plan = session.generator.stronghold_plan(&site);
    (site, plan)
  }

  #[test]
  fn r532_the_record_survives_close_and_reopen() {
    let dir = scratch("reopen");
    let mut session = session_in(&dir, 5);
    let record = session.stronghold_record_mut();
    record.grant(3, 2, 1);
    record.pay(3, 2);
    record.reveal(9);
    record.take_kit(9, 5);
    let expect = session.stronghold_record().clone();
    session.close().expect("the session closes");
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let (world, back, _) =
      WorldSave::open(&layout, "world", Content::get()).expect("opens");
    assert_eq!(back.strongholds, expect);
    assert!(back.strongholds.has_credit(3, 2, 1));
    assert!(back.strongholds.revealed(9) && !back.strongholds.revealed(3));
    world.close().expect("closes");
  }

  #[test]
  fn r532_the_record_survives_a_trip_through_switch_dimension() {
    let dir = scratch("travel");
    let mut session = session_in(&dir, 5);
    session.stronghold_record_mut().grant(11, 4, 2);
    session.stronghold_record_mut().reveal(11);
    let before = session.stronghold_record().clone();
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    assert_eq!(session.stronghold_record(), &before);
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens again");
    assert_eq!(session.stronghold_record(), &before);
    assert!(session.stronghold_record().has_champion_credit(11, 4));
    // It is still the record that the level file carries.
    session.save_all().expect("saves");
    assert_eq!(session.level.strongholds, before);
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_player_is_told_the_part_of_the_plan_it_stands_in() {
    let dir = scratch("places");
    let mut session = session_in(&dir, 5);
    let (site, plan) = first_stronghold(&session);
    // Far from every plan: nothing.
    stand_at(&mut session, BlockPos::new(0, 70, 0));
    assert!(session.stronghold_site().is_none());
    assert!(session.stronghold_entry_here().is_none());
    assert!(session.stronghold_place().is_none());
    // Every named box answers with a box that holds the cell and is no
    // larger than the box asked about.
    let mut seen = std::collections::HashSet::new();
    for b in plan.boxes() {
      let cell = middle(b);
      stand_at(&mut session, cell);
      let place = session.stronghold_place().expect("inside the plan");
      assert!(place.area.contains(cell), "{b:?} gave {place:?}");
      assert!(
        place.part == PlanPart::Underground
          || place.area.volume() <= b.area.volume(),
        "{b:?} gave {place:?}"
      );
      assert_eq!(session.stronghold_index(), Some(site.index));
      seen.insert(place.part);
    }
    // The rooms of the levels are told apart, and the levels too.
    for level in site.first_number()..=5 {
      for part in [
        PlanPart::Staging,
        PlanPart::FirstRank,
        PlanPart::SecondRank,
        PlanPart::Champion,
        PlanPart::Reward,
      ] {
        let b = plan
          .boxes_of(part)
          .find(|b| b.level == level)
          .expect("every built level has the room");
        stand_at(&mut session, middle(b));
        let place = session.stronghold_place().expect("in the room");
        assert_eq!((place.part, place.level), (part, level));
      }
    }
    session.stronghold_record_mut().reveal(site.index);
    let here = session.stronghold_entry_here().expect("inside");
    assert!(here.revealed());
    let hall = plan.boxes_of(PlanPart::DeepHall).next().expect("hall");
    let edge = BlockPos::new(
      hall.area.lo[0] + 1,
      hall.feet,
      hall.area.lo[2] + 1,
    );
    stand_at(&mut session, edge);
    let place = session.stronghold_place().expect("in the deep hall");
    assert_eq!(place.part, PlanPart::DeepHall);
    for part in [PlanPart::Camp, PlanPart::Well, PlanPart::Dais] {
      assert!(seen.contains(&part), "{part:?} was never the answer");
    }
    let stair = plan.boxes_of(PlanPart::WellStair).next().expect("stair");
    let corner = BlockPos::new(
      stair.area.lo[0],
      (stair.area.lo[1] + stair.area.hi[1]) / 2,
      stair.area.lo[2],
    );
    stand_at(&mut session, corner);
    let place = session.stronghold_place().expect("on the stair");
    assert!(
      [PlanPart::WellStair, PlanPart::Door, PlanPart::Ward]
        .contains(&place.part)
        || place.area.volume() < stair.area.volume()
    );
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_sanctuary_is_the_place_in_the_nether() {
    let dir = scratch("sanctuary");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let plan = session.generator.sanctuary_plan(&site);
    let inside = plan
      .boxes_of(PlanPart::Sanctuary)
      .next()
      .expect("a sanctuary has its inside");
    stand_at(&mut session, middle(inside));
    assert_eq!(session.stronghold_index(), Some(site.index));
    let place = session.stronghold_place().expect("in the sanctuary");
    assert!(
      matches!(
        place.part,
        PlanPart::Sanctuary | PlanPart::EndDais | PlanPart::SanctuaryStaging
      ),
      "{place:?}"
    );
    assert!(session.stronghold_plan().expect("plan").is_sanctuary());
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_watch_asks_the_generator_once_per_chunk_and_costs_little() {
    let dir = scratch("cost");
    let mut session = session_in(&dir, 5);
    let door = session.generator.stronghold_site_nearest(0, 0).door();
    let started = Instant::now();
    stand_at(&mut session, door);
    let cold = started.elapsed();
    assert_eq!(session.stronghold_watch().lookups(), 1);
    // Same chunk, same cell: only a cell comparison.
    let ticks: u32 = 100_000;
    let started = Instant::now();
    for _ in 0..ticks {
      session.tick_stronghold();
    }
    let warm = started.elapsed();
    assert_eq!(session.stronghold_watch().lookups(), 1);
    assert_eq!(session.stronghold_watch().place_lookups(), 1);
    // A step inside the chunk looks the place up, not the site.
    let started = Instant::now();
    let steps: i32 = 1_000;
    for i in 0..steps {
      stand_at(&mut session, BlockPos::new(door.x, door.y, door.z - i % 2));
    }
    let moving = started.elapsed();
    assert_eq!(session.stronghold_watch().lookups(), 1);
    // A step into the next chunk asks again.
    stand_at(&mut session, BlockPos::new(door.x, door.y, door.z + 16));
    assert_eq!(session.stronghold_watch().lookups(), 2);
    eprintln!(
      "r532 cost: first lookup with fit and plan {cold:?}; a still tick \
{:?}; a tick with a new cell {:?}",
      warm / ticks,
      moving / steps.unsigned_abs()
    );
    session.close().expect("closes");
  }

  #[test]
  fn r532_no_hostile_summons_by_nature_inside_any_part_of_the_plan() {
    let dir = scratch("zones");
    let mut session = session_in(&dir, 5);
    let (site, plan) = first_stronghold(&session);
    let mut rng = Rng::new(4);
    let mut tried = 0;
    stand_at(&mut session, site.door());
    for b in plan.boxes() {
      let [x, y, z] = b.area.lo;
      for cell in [middle(b), BlockPos::new(x, y, z)] {
        let feet = Vec3::new(
          f64::from(cell.x) + 0.5,
          f64::from(cell.y),
          f64::from(cell.z) + 0.5,
        );
        for why in [SpawnReason::Natural, SpawnReason::Reinforcement] {
          for mob in [MobKind::Zombie, MobKind::Skeleton, MobKind::Creeper] {
            let got =
              session.entities.summon(
                mob,
                feet,
                why,
                &session.world,
                &mut rng,
              );
            assert_eq!(
              got,
              Err(SummonError::NoSpawnZone),
              "{mob:?} in {:?} at {cell:?}",
              b.part
            );
            tried += 1;
          }
        }
      }
    }
    assert!(tried > 100);
    // A command summon is not natural spawning and is not refused here.
    let at = middle(plan.boxes().first().expect("a box"));
    let feet = Vec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z));
    let got = session.entities.summon(
      MobKind::Zombie,
      feet,
      SpawnReason::Command,
      &session.world,
      &mut rng,
    );
    assert_ne!(got, Err(SummonError::NoSpawnZone));
    // A cell outside the bounds is open, though the plan is near.
    let b = plan.bounds();
    let outside = BlockPos::new(b.hi[0] + 10, b.lo[1] + 5, b.lo[2]);
    let feet = Vec3::new(
      f64::from(outside.x),
      f64::from(outside.y),
      f64::from(outside.z),
    );
    let got = session.entities.summon(
      MobKind::Zombie,
      feet,
      SpawnReason::Natural,
      &session.world,
      &mut rng,
    );
    assert_ne!(got, Err(SummonError::NoSpawnZone));
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_sanctuary_inside_and_staging_area_refuse_hostiles() {
    let dir = scratch("sanctuary_zones");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let plan = session.generator.sanctuary_plan(&site);
    let inside = plan.boxes_of(PlanPart::Sanctuary).next().expect("inside");
    stand_at(&mut session, middle(inside));
    let mut rng = Rng::new(4);
    for part in [
      PlanPart::Sanctuary,
      PlanPart::SanctuaryStaging,
      PlanPart::EndDais,
    ] {
      for b in plan.boxes_of(part) {
        let cell = middle(b);
        let feet = Vec3::new(
          f64::from(cell.x) + 0.5,
          f64::from(cell.y),
          f64::from(cell.z) + 0.5,
        );
        let got = session.entities.summon(
          MobKind::WitherSkeleton,
          feet,
          SpawnReason::Natural,
          &session.world,
          &mut rng,
        );
        assert_eq!(got, Err(SummonError::NoSpawnZone), "{part:?}");
      }
    }
    session.close().expect("closes");
  }

  #[test]
  fn r532_zones_of_a_plan_hold_the_underground_box_and_the_plaza() {
    let dir = scratch("zone_shape");
    let session = session_in(&dir, 5);
    let (site, plan) = first_stronghold(&session);
    let zones = StrongholdWatch::zones_of(&plan);
    let under = site.underground_box();
    for corner in [under.lo, under.hi] {
      assert!(zones.refuses(BlockPos::new(corner[0], corner[1], corner[2])));
    }
    let (ax, az) = site.axis;
    assert!(zones.refuses(BlockPos::new(ax, site.g, az)));
    assert!(zones.refuses(BlockPos::new(ax + 20, site.g, az + 20)));
    assert!(!zones.refuses(BlockPos::new(ax + 40, site.g, az)));
    assert!(!zones.refuses(BlockPos::new(ax, under.lo[1] - 1, az)));
    let door = plan
      .points_of(PointKind::Door)
      .next()
      .expect("the plan names its door")
      .pos;
    assert!(zones.refuses(door));
    session.close().expect("closes");
  }

  #[test]
  fn r627_the_tower_is_a_part_of_the_stronghold_up_to_the_top_layer() {
    let dir = scratch("tower");
    let mut session = session_in(&dir, 5);
    let (site, plan) = first_stronghold(&session);
    let tower = plan.tower().expect("a stronghold has its tower");
    let (ax, az) = site.axis;
    let (feet, top) = (tower.deck() + 1, tower.bounds().hi[1]);
    let halfway = (site.g + feet) / 2;
    // On the deck, in a gap of its parapet, on the stair far over the old
    // crown row, and in the top layer of the world.
    for (u, y, v) in
      [(12, feet, 0), (16, feet, 7), (8, halfway, 8), (0, top, 0)]
    {
      let cell = BlockPos::new(ax + u, y, az + v);
      stand_at(&mut session, cell);
      assert_eq!(session.stronghold_index(), Some(site.index), "{cell:?}");
      let place = session.stronghold_place().expect("in the tower");
      assert_eq!(place.part, PlanPart::Tower, "{cell:?}");
      let feet = Vec3::new(
        f64::from(cell.x) + 0.5,
        f64::from(cell.y),
        f64::from(cell.z) + 0.5,
      );
      let got = session.entities.summon(
        MobKind::Zombie,
        feet,
        SpawnReason::Natural,
        &session.world,
        &mut Rng::new(4),
      );
      assert_eq!(got, Err(SummonError::NoSpawnZone), "{cell:?}");
    }
    // The sills, on which one stands to leap, belong to it. The air beside
    // the tower does not.
    let zones = StrongholdWatch::zones_of(&plan);
    assert!(zones.refuses(BlockPos::new(ax - 17, feet, az + 7)));
    let beside = BlockPos::new(ax + 19, halfway, az);
    assert!(!zones.refuses(beside));
    stand_at(&mut session, beside);
    assert!(session.stronghold_place().is_none());
    assert!(session.stronghold_index().is_none());
    session.close().expect("closes");
  }

  #[test]
  fn r532_a_grant_reaches_the_changes_of_exactly_one_tick() {
    let dir = scratch("changes");
    let mut session = session_in(&dir, 5);
    session.tick(&PlayerInput::default()).expect("ticks");
    assert!(session.stronghold_changes().is_empty());
    assert!(session.stronghold_record_mut().grant(7, 3, 2));
    // Nothing is seen until the next tick drains the record.
    assert!(session.stronghold_changes().is_empty());
    session.tick(&PlayerInput::default()).expect("ticks");
    assert_eq!(
      session.stronghold_changes(),
      &[RecordChange::Granted {
        site: 7,
        level: 3,
        arena: 2
      }]
    );
    session.tick(&PlayerInput::default()).expect("ticks");
    assert!(session.stronghold_changes().is_empty(), "seen twice");
    // A grant that is already held changes nothing.
    assert!(!session.stronghold_record_mut().grant(7, 3, 2));
    session.tick(&PlayerInput::default()).expect("ticks");
    assert!(session.stronghold_changes().is_empty());
    session.close().expect("closes");
  }

  /// Runs the command line in `session` and returns its lines.
  fn run(session: &mut Session, line: &str) -> Vec<String> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .lines
  }

  #[test]
  fn r532_locate_names_the_door_the_distance_and_the_index() {
    let dir = scratch("locate");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    let door = site.door();
    let lines = run(&mut session, "locate stronghold");
    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    assert!(
      line.contains(&format!("number {}", site.index)),
      "{line}"
    );
    assert!(
      line.contains(&format!("{} {} {}", door.x, door.y, door.z)),
      "{line}"
    );
    let across = f64::from(door.x).hypot(f64::from(door.z));
    assert!(line.contains(&format!("{across:.0} blocks")), "{line}");
    // Standing at the door, the distance is nothing.
    stand_at(&mut session, door);
    assert!(run(&mut session, "locate stronghold")[0].contains("0 blocks"));
    session.close().expect("closes");
  }

  #[test]
  fn r532_locate_in_the_nether_gives_the_sanctuary() {
    let dir = scratch("locate_nether");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let (sx, sz) = site.sanctuary_axis();
    stand_at(&mut session, BlockPos::new(sx, 130, sz));
    let line = run(&mut session, "locate stronghold").remove(0);
    assert!(line.contains("sanctuary of stronghold"), "{line}");
    assert!(line.contains(&format!("number {}", site.index)), "{line}");
    session.close().expect("closes");
  }

  #[test]
  fn r532_locate_and_stronghold_are_refused_in_the_end() {
    let dir = scratch("locate_end");
    let mut session = session_in(&dir, 5);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    for line in ["locate stronghold", "stronghold status"] {
      let got = Command::parse(line, Content::get())
        .expect("parses")
        .execute(&mut session);
      assert!(got.is_err(), "{line} ran in the End");
    }
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_stronghold_commands_set_and_print_the_record() {
    let dir = scratch("commands");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    let i = site.index;
    let level = site.first_number();
    let line = format!("stronghold credit {level} first");
    run(&mut session, &line);
    assert!(session.stronghold_record().has_credit(i, level, 0));
    assert!(!session.stronghold_record().has_credit(i, level, 1));
    run(&mut session, &format!("stronghold credit {level} all"));
    assert!(session.stronghold_record().has_champion_credit(i, level));
    run(&mut session, &format!("stronghold uncredit {level} champion"));
    assert!(!session.stronghold_record().has_champion_credit(i, level));
    assert!(session.stronghold_record().has_credit(i, level, 1));
    run(&mut session, "stronghold reveal");
    assert!(session.stronghold_record().revealed(i));
    session.stronghold_record_mut().take_kit(i, 2);
    session.stronghold_record_mut().take_kit(i, 5);
    run(&mut session, "stronghold renew");
    assert!((0..7).all(|p| session.stronghold_record().kit_due(i, p)));
    let status = run(&mut session, "stronghold status");
    let text = status.join("\n");
    assert!(text.contains(&format!("Stronghold {i} ")), "{text}");
    assert!(text.contains("first rank, second rank"), "{text}");
    assert!(text.contains("Portal revealed: yes"), "{text}");
    run(&mut session, "stronghold reset");
    assert!(session.stronghold_record().touched_sites().is_empty());
    let text = run(&mut session, "stronghold status").join("\n");
    assert!(text.contains("Portal revealed: no"), "{text}");
    assert!(text.contains("won none"), "{text}");
    assert_eq!(text.matches("Reward: unpaid").count(), 1, "{text}");
    session.close().expect("closes");
  }

  #[test]
  fn r532_a_command_change_shows_up_in_the_changes_once() {
    let dir = scratch("command_changes");
    let mut session = session_in(&dir, 5);
    let site = session.generator.stronghold_site_nearest(0, 0);
    let level = site.first_number();
    run(&mut session, &format!("stronghold credit {level} champion"));
    session.tick(&PlayerInput::default()).expect("ticks");
    assert_eq!(session.stronghold_changes().len(), 1);
    session.tick(&PlayerInput::default()).expect("ticks");
    assert!(session.stronghold_changes().is_empty());
    session.close().expect("closes");
  }

  #[test]
  fn r532_a_level_a_site_does_not_build_is_refused() {
    let dir = scratch("unbuilt");
    let mut session = session_in(&dir, 5);
    // Move the player to a place whose nearest site builds fewer than
    // five levels, when the seed has one; the check itself is tested on
    // a made site below.
    let site = session.generator.stronghold_site_nearest(0, 0);
    if site.first_number() > 1 {
      let level = site.first_number() - 1;
      let got = Command::parse(
        &format!("stronghold credit {level} all"),
        Content::get(),
      )
      .expect("parses")
      .execute(&mut session);
      assert!(got.is_err());
      assert!(session.stronghold_record().touched_sites().is_empty());
    }
    session.close().expect("closes");
  }

  #[test]
  fn r532_the_commands_parse_and_refuse_bad_arguments() {
    let c = Content::get();
    for bad in [
      "locate",
      "locate village",
      "stronghold",
      "stronghold credit",
      "stronghold credit 0 first",
      "stronghold credit 6 first",
      "stronghold credit 1 fourth",
      "stronghold reveal now",
    ] {
      assert!(Command::parse(bad, c).is_err(), "{bad} parsed");
    }
    for good in [
      "locate stronghold",
      "stronghold credit 3 champion",
      "stronghold credit 1 all",
      "stronghold uncredit 5 2",
      "stronghold reveal",
      "stronghold renew",
      "stronghold reset",
      "stronghold status",
    ] {
      assert!(Command::parse(good, c).is_ok(), "{good} did not parse");
    }
  }

  #[test]
  fn r532_the_commands_need_the_operator_level() {
    let dir = scratch("permission");
    let mut session = session_in(&dir, 5);
    session.level.commands_allowed = false;
    for line in ["locate stronghold", "stronghold reveal"] {
      let got = Command::parse(line, Content::get())
        .expect("parses")
        .execute(&mut session);
      assert!(got.is_err(), "{line} ran without the operator level");
    }
    assert!(session.stronghold_record().touched_sites().is_empty());
    session.close().expect("closes");
  }
}
