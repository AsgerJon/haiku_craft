//! The blocks of the stronghold near the player, kept in step with the
//! record and the fight, and the rule of the safe rooms (stronghold
//! design 8.4, 10.1, 11.1, 11.4; R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Aabb;
use haiku_player::GameMode;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two removals of the hostile creatures that stand in
/// a part of a plan and are no defenders. APPROX: the design says such a
/// creature "cannot enter" a safe part, and the owner wants none beside a
/// wave (R670); a creature cannot walk in (the structure is sealed and
/// natural spawning is refused there), so this catches only what a
/// command or an egg puts there, within half a second.
const SAFE_SWEEP_PERIOD: u64 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: follows the stronghold or sanctuary near the player, and
  /// when a pass is due makes its wards and arena lamps agree with the
  /// record and its gates with the running fight (R534), sets the gates
  /// where none stands yet (R697), and lights the central
  /// lamps of the arenas, which burn whatever the record says, so that a
  /// stronghold of chunks made before them is mended when its chunks
  /// load (R544). A chunk of the box that loads also loses every Ward
  /// block that the plan does not name (R549), and the corbels over the
  /// gates of its arenas while no fight runs (R698). It also removes the
  /// hostile creatures that stand in a part of it, and brings the rooms that
  /// were written before R629 to the plan (`halls.rs`), and with each pass
  /// the signs and the vaults of land from before R669 (`lore.rs`).
  ///
  /// A pass is due when the near plan changes, when a chunk of its box
  /// is loaded or unloaded, when the record changed at this stronghold,
  /// when a fight asked, and once a second, so "when a chunk of a
  /// stronghold loads, set its wards, gates and lamps from the record"
  /// holds whenever the chunks are `Full`. It runs after the record's
  /// changes were drained, so a change by command is applied in the tick
  /// that follows it.
  pub(super) fn tick_stronghold_blocks(&mut self) {
    let near = self
      .stronghold
      .near_plan()
      .map(|(site, plan)| (site.index, std::sync::Arc::clone(plan)));
    let Some((site, plan)) = near else {
      self.sync.clear();
      return;
    };
    let cells = self.sync.follow(site, &plan, self.world.content());
    let now = self.world.game_time;
    if now.is_multiple_of(SAFE_SWEEP_PERIOD) {
      self.entities.remove_hostiles_in(cells.swept_zones());
    }
    self.mend_halls(&plan);
    if plan.is_sanctuary() {
      return;
    }
    let mask = cells.loaded_mask(&self.world);
    let changed = self.record_changes.iter().any(|c| c.site() == site);
    if self.sync.is_due(mask, changed, now) {
      self.reconcile_stronghold();
      self.mend_rewards(&plan);
    }
  }

  /// Makes the wards, gates and arena lamps of the stronghold near the
  /// player agree with the record and the running fight, now. Returns
  /// how many cells it changed. Does nothing when no stronghold is near.
  ///
  /// A gate that nobody bars stays as `tick_tallies` has it (R697).
  pub(super) fn reconcile_stronghold(&mut self) -> u32 {
    let Some((site, _)) = self.stronghold.near_plan() else {
      return 0;
    };
    let site = site.index;
    let Some(cells) = self.sync.cells_of(site) else {
      return 0;
    };
    let entry = self.level.strongholds.entry(site);
    let running = self
      .fight
      .as_ref()
      .filter(|f| f.site == site)
      .map(|f| (f.level, f.arena));
    // R697: no gate comes to be round a body.
    let goes_through = self.player.game_mode == GameMode::Spectator;
    let him = (!goes_through).then(|| self.player.body.aabb());
    let entities = &self.entities;
    let stands = |cell: Aabb| {
      him.is_some_and(|him| him.intersects(&cell)) || entities.occupied(cell)
    };
    let mut changed =
      cells.reconcile(&mut self.world, &entry, running, &stands);
    // R698: the corbels of old land make room for the crowns of the gates.
    changed += cells.clear_crowns(&mut self.world, running);
    // R538: the walls of the shrine follow the record and the sinking.
    let gone = self.shrine_gone(site, &entry, &cells);
    changed += cells.reconcile_shrine(&mut self.world, gone);
    let mask = cells.loaded_mask(&self.world);
    // R549: a chunk of the box that became `Full` since the last pass
    // loses the Ward blocks that the plan does not name. A chunk made
    // before R544 holds such blocks under the last ward.
    let fresh = mask & !self.sync.mask();
    changed += cells.clear_stray_wards(&mut self.world, fresh);
    self.sync.made(mask, self.world.game_time);
    changed
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, MobKind, PropertyKey};
  use haiku_core::{Aabb, BlockPos, Rng, Vec3};
  use haiku_gen::PlanPart;
  use haiku_mobs::SpawnReason;
  use haiku_world::SetBlockFlags;

  use super::super::stronghold_fixture::{
    full_cells, go, is_kind, middle, open, reopen, room, run, scratch,
    site_of,
  };
  use super::*;
  use crate::command::Command;
  use crate::stronghold_cells::StrongholdCells;

  /// Runs the command line in `session`.
  fn command(session: &mut Session, line: &str) {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
      .unwrap_or_else(|e| panic!("{line}: {e}"));
  }

  /// A walk of the player's body from `from`, 3 cells west, over the
  /// real blocks: how far it got, in cells.
  fn walk_west(session: &Session, from: Vec3) -> f64 {
    let body = Aabb::of_body(from, 0.6, 1.8);
    let done = session
      .world
      .move_aabb(body, Vec3::new(-3.0, 0.0, 0.0), 0.6);
    -done.motion.x
  }

  #[test]
  fn r534_t12_a_ward_passes_only_the_holder_of_the_credit_above() {
    let dir = scratch("wards");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    let credits = cells.ward_credits();
    // Wards stand before every level after the first and before the last
    // flight, and name the credit of the level above.
    let first = site.first_number();
    let want: Vec<u8> = (first..=5).collect();
    assert_eq!(credits, want, "one ward for each champion");
    let credit = credits[0];
    let ward = *plan
      .boxes_of(PlanPart::Ward)
      .find(|b| b.slot == credit)
      .expect("the ward box");
    assert_eq!(ward.level, credit + 1);
    // The body stands on the stair east of the ward, which crosses the
    // south side of the ring at its east end.
    let at = Vec3::new(
      f64::from(ward.area.lo[0]) + 2.5,
      f64::from(ward.area.lo[1]),
      f64::from(ward.area.lo[2] + ward.area.hi[2]) / 2.0 + 0.5,
    );
    go(&mut session, at);
    let ward_state = cells.ward_state();
    let cell = cells.ward_cells(credit)[0];
    assert_eq!(session.world.block(cell), Some(ward_state));
    // No credit: the body is stopped at the ward.
    assert!(
      walk_west(&session, at) < 1.5,
      "the ward stops a player without the credit"
    );
    // The credit, by command: the ward is gone within a tick.
    command(&mut session, &format!("stronghold credit {credit} champion"));
    run(&mut session, 2);
    assert!(cells
      .ward_cells(credit)
      .iter()
      .all(|c| is_kind(&session, *c, BlockKind::Air)));
    assert!(
      walk_west(&session, at) > 2.9,
      "the holder of the credit walks through"
    );
    // The first arena's credit alone does not do: only the champion's.
    command(&mut session, &format!("stronghold uncredit {credit} champion"));
    run(&mut session, 2);
    assert!(cells
      .ward_cells(credit)
      .iter()
      .all(|c| session.world.block(*c) == Some(ward_state)));
    assert!(walk_west(&session, at) < 1.5, "the credit was taken away");
    command(&mut session, &format!("stronghold credit {credit} first"));
    run(&mut session, 2);
    assert!(walk_west(&session, at) < 1.5, "the first rank is not enough");
    // A ward that a stale chunk brings back wrong is set right again.
    session
      .world
      .set_block(cell, haiku_content::BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("loaded");
    run(&mut session, 25);
    assert_eq!(session.world.block(cell), Some(ward_state));
    session.close().expect("closes");
  }

  #[test]
  fn r534_wards_are_set_from_the_record_when_their_chunks_load() {
    let dir = scratch("wards_load");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    let credits = cells.ward_credits();
    assert!(credits.len() >= 2, "a site builds at least three levels");
    // The record holds the first champion's credit before any chunk of
    // the stronghold is loaded.
    let first = credits[0];
    command(&mut session, &format!("stronghold credit {first} champion"));
    let ward = *plan
      .boxes_of(PlanPart::Ward)
      .find(|b| b.slot == first)
      .expect("the ward box");
    let at = Vec3::new(
      f64::from(ward.area.lo[0]) + 2.5,
      f64::from(ward.area.lo[1]),
      f64::from(ward.area.lo[2] + ward.area.hi[2]) / 2.0 + 0.5,
    );
    go(&mut session, at);
    let open_cells = full_cells(&session, cells.ward_cells(first));
    assert!(!open_cells.is_empty());
    assert!(open_cells
      .iter()
      .all(|c| is_kind(&session, *c, BlockKind::Air)));
    let ward_state = cells.ward_state();
    let shut = full_cells(&session, cells.ward_cells(credits[1]));
    assert!(!shut.is_empty(), "the next ward is in a loaded chunk");
    assert!(shut
      .iter()
      .all(|c| session.world.block(*c) == Some(ward_state)));
    let record = session.stronghold_record();
    assert!(record.has_champion_credit(site.index, first));
    session.close().expect("closes");
  }

  #[test]
  fn r534_the_lamps_of_an_arena_follow_its_credit_and_stale_lamps_mend() {
    let dir = scratch("lamps");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let level = site.first_number();
    let cells = StrongholdCells::of(&plan, Content::get());
    let hall = room(&plan, PlanPart::Staging, level);
    go(&mut session, middle(&hall));
    let b = &Content::get().blocks;
    let lamp = b.default_state(BlockKind::WardedLamp);
    let lit = b.with_value(lamp, haiku_content::PropertyKey::Lit, 1);
    let state_of = |s: &Session, arena: u8| -> Vec<_> {
      full_cells(s, cells.lamp_cells(level, arena))
        .iter()
        .filter_map(|c| s.world.block(*c))
        .collect()
    };
    assert!(!state_of(&session, 1).is_empty(), "lamps in loaded chunks");
    assert!(state_of(&session, 1).iter().all(|s| *s == lamp));
    command(&mut session, &format!("stronghold credit {level} second"));
    run(&mut session, 2);
    let got = state_of(&session, 1);
    assert!(!got.is_empty() && got.iter().all(|s| *s == lit));
    assert!(state_of(&session, 0).iter().all(|s| *s == lamp));
    // A command that takes the credit away puts the lamps out.
    command(&mut session, &format!("stronghold uncredit {level} second"));
    run(&mut session, 2);
    assert!(state_of(&session, 1).iter().all(|s| *s == lamp));
    session.close().expect("closes");
  }

  #[test]
  fn r544_the_central_lamps_are_lit_and_a_stale_chunk_is_mended() {
    // The central lamps burn from the moment the world is made, with no
    // credit, and a chunk of a stronghold made before they were planned,
    // whose cells are bricks of the floor, gets them when it loads.
    let dir = scratch("central");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let level = site.first_number();
    let cells = StrongholdCells::of(&plan, Content::get());
    let hall = room(&plan, PlanPart::Staging, level);
    go(&mut session, middle(&hall));
    let b = &Content::get().blocks;
    let lamp = b.default_state(BlockKind::WardedLamp);
    let lit = b.with_value(lamp, PropertyKey::Lit, 1);
    let central: Vec<BlockPos> = (0..3)
      .flat_map(|arena| cells.central_lamp_cells(level, arena).to_vec())
      .collect();
    let loaded = full_cells(&session, &central);
    assert!(loaded.len() >= 12, "{} central lamps loaded", loaded.len());
    for c in &loaded {
      assert_eq!(session.world.block(*c), Some(lit), "lit at {c:?}");
    }
    // The rim lamps of the same arenas are still out: no credit.
    let rim = full_cells(&session, cells.lamp_cells(level, 0));
    assert!(!rim.is_empty());
    assert!(rim.iter().all(|c| session.world.block(*c) == Some(lamp)));
    // A stale chunk: the cells hold the floor's brick, as in an old world.
    let brick = b.default_state(BlockKind::WardedStoneBricks);
    for c in &loaded {
      session
        .world
        .set_block(*c, brick, SetBlockFlags::RAW)
        .expect("loaded");
    }
    run(&mut session, 25);
    for c in &loaded {
      assert_eq!(session.world.block(*c), Some(lit), "mended at {c:?}");
    }
    session.close().expect("closes");
  }

  #[test]
  fn r698_the_corbels_of_old_land_go_from_over_the_gates() {
    let dir = scratch("corbels");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let hall = room(&plan, PlanPart::Staging, site.first_number());
    go(&mut session, middle(&hall));
    let crowns = full_cells(&session, &haiku_gen::crown_cells(&plan));
    assert!(!crowns.is_empty(), "gates in loaded chunks");
    let b = &Content::get().blocks;
    let brick = b.default_state(BlockKind::WardedStoneBricks);
    for c in &crowns {
      assert!(is_kind(&session, *c, BlockKind::Air), "new land: {c:?}");
      // As the land was written before.
      session
        .world
        .set_block(*c, brick, SetBlockFlags::RAW)
        .expect("loaded");
    }
    run(&mut session, 25);
    for c in &crowns {
      assert!(is_kind(&session, *c, BlockKind::Air), "gone at {c:?}");
    }
    session.close().expect("closes");
  }

  #[test]
  fn r549_a_stray_ward_of_an_old_chunk_goes_when_the_chunk_loads() {
    let dir = scratch("stray_ward");
    let mut session = open(&dir);
    let (_, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    let ward_state = cells.ward_state();
    let camp = middle(&room(&plan, PlanPart::Camp, 0));
    go(&mut session, camp);
    // The last ward of the Well stair is the lowest one. A chunk made
    // before R544 holds it one cell lower, so its lowest row lies under
    // the ward of the plan, where the plan has a stair.
    let last = *plan
      .boxes_of(PlanPart::Ward)
      .min_by_key(|b| b.area.lo[1])
      .expect("a stronghold has wards");
    let a = last.area;
    let stray: Vec<BlockPos> = (a.lo[2]..=a.hi[2])
      .map(|z| BlockPos::new(a.lo[0], a.lo[1] - 1, z))
      .collect();
    assert_eq!(full_cells(&session, &stray).len(), stray.len());
    for c in &stray {
      assert!(!is_kind(&session, *c, BlockKind::Ward), "new at {c:?}");
      session
        .world
        .set_block(*c, ward_state, SetBlockFlags::RAW)
        .expect("loaded");
    }
    // A pass over chunks that were loaded before leaves them: only a
    // chunk that loads is read. So the save holds the stray Wards.
    run(&mut session, 25);
    for c in &stray {
      assert!(is_kind(&session, *c, BlockKind::Ward), "kept at {c:?}");
    }
    session.close().expect("closes");
    let mut again = reopen(&dir);
    go(&mut again, camp);
    for c in &stray {
      assert!(is_kind(&again, *c, BlockKind::Air), "gone at {c:?}");
    }
    // The wards of the plan stand: the record holds no credit.
    let wards = full_cells(&again, cells.ward_cells(last.slot));
    assert_eq!(wards.len(), cells.ward_cells(last.slot).len());
    assert!(wards
      .iter()
      .all(|c| again.world.block(*c) == Some(ward_state)));
    again.close().expect("closes");
  }

  #[test]
  fn r534_a_hostile_creature_in_a_safe_room_is_removed() {
    let dir = scratch("safe");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let level = site.first_number();
    let hall = room(&plan, PlanPart::Staging, level);
    let at = middle(&hall);
    go(&mut session, at);
    let mut rng = Rng::new(3);
    let feet = Vec3::new(at.x + 3.0, at.y, at.z);
    let world = &session.world;
    let zombie = session
      .entities
      .summon(MobKind::Zombie, feet, SpawnReason::Command, world, &mut rng)
      .expect("a command may summon in a hall");
    let pig = session
      .entities
      .summon(
        MobKind::Pig,
        Vec3::new(at.x - 3.0, at.y, at.z),
        SpawnReason::Command,
        world,
        &mut rng,
      )
      .expect("free");
    assert!(session.entities.get(zombie).is_some());
    run(&mut session, 12);
    assert!(session.entities.get(zombie).is_none(), "removed");
    assert!(session.entities.get(pig).is_some(), "a pig may stay");
    session.close().expect("closes");
  }
}
