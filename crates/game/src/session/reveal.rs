//! The reveal: when the last champion of a stronghold has fallen the
//! walls of the shrine in the deep hall sink and show the lit Nether
//! portal (stronghold design 13.2, T14; R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_core::{DimensionId, Vec3};
use haiku_gen::{PlanPart, StrongholdPlan};
use haiku_save::{RecordChange, StrongholdEntry, STRONGHOLD_LEVELS};

use super::Session;
use crate::reveal_run::RevealRun;
use crate::stronghold_cells::StrongholdCells;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The level whose champion's credit reveals the portal: the last, 5
/// (design 13.2).
const LAST_LEVEL: u8 = STRONGHOLD_LEVELS;

/// The layers of walls of a shrine: the plan's shrine is 5 cells high.
const SHRINE_LAYERS: u32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: begins the sinking of the shrine when the record holds
  /// the credit of the last champion and the stronghold is not revealed
  /// yet, steps it, and when it has run its 200 ticks sets `revealed` in
  /// the record, for good (design 13.2; R538).
  ///
  /// The credit alone starts it, so the same code runs when the champion
  /// falls, when a command grants the credit, and when a world is loaded
  /// whose save was made in the middle of a sinking: the record said
  /// `unrevealed` then, the blocks stand whole, and the sinking begins
  /// again. The step asks for a pass of the block sync, which writes the
  /// layers (`reconcile_stronghold`).
  pub(super) fn tick_reveal(&mut self) {
    let now = self.world.game_time;
    if self.dimension == DimensionId::Overworld {
      self.begin_reveal_by_credit(now);
    }
    let Some(mut run) = self.reveal_run else {
      return;
    };
    let site = run.site();
    let entry = self.level.strongholds.entry(site);
    let reset = self
      .record_changes
      .iter()
      .any(|c| matches!(c, RecordChange::Reset { site: s } if *s == site));
    let lost = !run.forced() && !entry.has_champion_credit(LAST_LEVEL);
    if entry.revealed() || reset || lost {
      self.reveal_run = None;
      return;
    }
    if run.is_done(now) {
      self.level.strongholds.reveal(site);
      self.reveal_run = None;
      self.sync.ask();
      return;
    }
    let gone = run.layers_gone(now, SHRINE_LAYERS);
    if run.show(gone) {
      self.sync.ask();
    }
    self.reveal_run = Some(run);
  }

  /// Starts the sinking for the stronghold near the player when its
  /// record holds the credit of the last champion and it is not revealed
  /// (design 13.2).
  fn begin_reveal_by_credit(&mut self, now: u64) {
    if self.reveal_run.is_some() {
      return;
    }
    let Some((site, plan)) = self.stronghold.near_plan() else {
      return;
    };
    if plan.is_sanctuary() {
      return;
    }
    let index = site.index;
    let entry = self.level.strongholds.entry(index);
    if entry.revealed() || !entry.has_champion_credit(LAST_LEVEL) {
      return;
    }
    // The sinking waits until the shrine is there to be seen and written.
    let seen = self
      .sync
      .cells_of(index)
      .is_some_and(|cells| cells.shrine_loaded(&self.world));
    if !seen {
      return;
    }
    let at = shrine_centre(plan);
    self.reveal_run = Some(RevealRun::new(index, now, false));
    self.play_sound(Sound::Reveal, at);
  }

  /// How many layers of the shrine walls of `site` are gone now: all of
  /// them in a revealed stronghold, those the running sinking has taken
  /// when it is under way, none otherwise (design 13.2; R538).
  pub(super) fn shrine_gone(
    &self,
    site: u32,
    entry: &StrongholdEntry,
    cells: &StrongholdCells,
  ) -> u32 {
    let layers = cells.shrine_layers();
    if entry.revealed() {
      return layers;
    }
    match self.reveal_run.filter(|r| r.site() == site) {
      Some(run) => run.layers_gone(self.world.game_time, layers),
      None => 0,
    }
  }

  /// What the command `stronghold reveal` does for `site`: the same as
  /// the credit of the last champion, so the shrine sinks as it does
  /// then. A stronghold whose shrine is not in loaded chunks has none to
  /// watch, and is revealed at once; its blocks follow the record when
  /// its chunks load. Returns the line the command prints (R532, R538).
  pub(crate) fn reveal_command(&mut self, site: u32) -> String {
    if self.level.strongholds.revealed(site) {
      return format!("The portal of stronghold {site} was already revealed");
    }
    if self.reveal_run.is_some_and(|r| r.site() == site) {
      return format!("The shrine of stronghold {site} is already sinking");
    }
    // One sinking runs at a time (the slot holds one run); a second
    // command must not silently replace the first one.
    if let Some(other) = self.reveal_run.map(|r| r.site()) {
      return format!(
        "The shrine of stronghold {other} is sinking; wait until it is done"
      );
    }
    let near = self.dimension == DimensionId::Overworld
      && self.stronghold.near_plan().is_some_and(|(s, plan)| {
        s.index == site && !plan.is_sanctuary()
      })
      && self
        .sync
        .cells_of(site)
        .is_some_and(|cells| cells.shrine_loaded(&self.world));
    if !near {
      self.level.strongholds.reveal(site);
      return format!("Revealed the portal of stronghold {site}");
    }
    let at = self
      .stronghold
      .near_plan()
      .map(|(_, plan)| shrine_centre(plan))
      .expect("the stronghold is near");
    let now = self.world.game_time;
    self.reveal_run = Some(RevealRun::new(site, now, true));
    self.play_sound(Sound::Reveal, at);
    format!("The shrine of stronghold {site} begins to sink")
  }

  /// The sinking that is under way, if any (R538).
  pub fn reveal_run(&self) -> Option<&RevealRun> {
    self.reveal_run.as_ref()
  }
}

/// The middle of the shrine of `plan`, where its sinking is heard from.
///
/// # Panics
///
/// When the plan has no shrine, which a stronghold plan always has.
fn shrine_centre(plan: &StrongholdPlan) -> Vec3 {
  let b = plan
    .boxes_of(PlanPart::Shrine)
    .next()
    .expect("every stronghold plan has its shrine");
  let mid = |i: usize| f64::from(b.area.lo[i] + b.area.hi[i]) / 2.0 + 0.5;
  Vec3::new(mid(0), mid(1), mid(2))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::{HashSet, VecDeque};

  use haiku_content::{BlockKind, Content};
  use haiku_core::BlockPos;
  use haiku_gen::{PointKind, StrongholdRole, StrongholdSite};

  use super::super::stronghold_fixture::{
    full_cells, go, is_kind, middle, open, reopen, room, run, run_until,
    scratch, site_of, stand,
  };
  use super::*;
  use crate::command::Command;

  /// Runs the command line in `session`.
  fn command(session: &mut Session, line: &str) -> Vec<String> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .lines
  }

  /// The cells a walker can reach from `from` inside the deep hall,
  /// moving between cells that are not solid. A shrine wall counts as
  /// open when `sunk`.
  fn reach(
    plan: &StrongholdPlan,
    from: BlockPos,
    sunk: bool,
  ) -> HashSet<BlockPos> {
    let hall = plan
      .boxes_of(PlanPart::DeepHall)
      .next()
      .expect("a deep hall")
      .area;
    let open = |p: BlockPos| match plan.role_at(p) {
      Some(r) => {
        hall.contains(p)
          && (!r.is_solid() || (sunk && r == StrongholdRole::ShrineWall))
      }
      None => false,
    };
    let mut seen = HashSet::new();
    let mut todo = VecDeque::new();
    assert!(open(from), "the walk starts in the open");
    seen.insert(from);
    todo.push_back(from);
    while let Some(p) = todo.pop_front() {
      for (dx, dy, dz) in [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
      ] {
        let q = BlockPos::new(p.x + dx, p.y + dy, p.z + dz);
        if open(q) && seen.insert(q) {
          todo.push_back(q);
        }
      }
    }
    seen
  }

  /// A cell of the camp where a walker stands: air at its feet level.
  fn camp_cell(plan: &StrongholdPlan) -> BlockPos {
    let camp = plan.boxes_of(PlanPart::Camp).next().expect("a camp");
    BlockPos::new(
      (camp.area.lo[0] + camp.area.hi[0]) / 2,
      camp.feet,
      camp.area.lo[2] + 1,
    )
  }

  /// How many wall cells of each layer of the shrine stand, and how many
  /// of the cells that lie in loaded chunks there are.
  fn standing(
    session: &Session,
    cells: &StrongholdCells,
  ) -> Vec<(usize, usize)> {
    (0..cells.shrine_layers())
      .map(|layer| {
        let all = cells.shrine_cells(layer);
        let seen = full_cells(session, all);
        let walls = seen
          .iter()
          .filter(|c| session.world.block(**c) == Some(cells.shrine_state()))
          .count();
        (walls, seen.len())
      })
      .collect()
  }

  /// Ticks until the game time is `at`.
  fn until(session: &mut Session, at: u64) {
    while session.world.game_time < at {
      run(session, 1);
    }
  }

  #[test]
  fn r538_t14_the_portal_cannot_be_reached_while_the_shrine_stands() {
    let site = StrongholdSite::new(1, 0, (100, 200), 70);
    let plan = StrongholdPlan::stronghold(&site);
    let portal: Vec<BlockPos> = plan
      .points_of(PointKind::PortalCell)
      .filter(|p| p.level == 0)
      .map(|p| p.pos)
      .collect();
    assert_eq!(portal.len(), 9, "three by three cells");
    let arrival = plan
      .points_of(PointKind::DeepArrival)
      .next()
      .expect("an arrival")
      .pos;
    let from = camp_cell(&plan);
    let closed = reach(&plan, from, false);
    assert!(closed.len() > 1_000, "the hall's air was walked");
    for p in &portal {
      assert!(!closed.contains(p), "{p:?} is reached through the shrine");
    }
    assert!(!closed.contains(&arrival), "the arrival is shut in");
    let sunk = reach(&plan, from, true);
    for p in &portal {
      assert!(sunk.contains(p), "{p:?} is not reached after the sinking");
    }
    assert!(sunk.contains(&arrival));
  }

  #[test]
  fn r538_the_shrine_has_five_layers_of_walls_from_the_roof_down() {
    let site = StrongholdSite::new(1, 0, (100, 200), 70);
    let plan = StrongholdPlan::stronghold(&site);
    let cells = StrongholdCells::of(&plan, Content::get());
    assert_eq!(cells.shrine_layers(), SHRINE_LAYERS);
    let top = cells.shrine_cells(0);
    // The four corner posts are the accent since R541. They are no
    // wall: they stay standing round the portal after the sinking.
    assert_eq!(top.len(), 31, "a roof of 7 by 5 less the four posts");
    for layer in 1..SHRINE_LAYERS {
      let ring = cells.shrine_cells(layer);
      assert_eq!(ring.len(), 16, "the ring round 5 by 3, less the posts");
      let y = ring[0].y;
      assert!(ring.iter().all(|c| c.y == y));
      assert_eq!(y, top[0].y - i32::try_from(layer).expect("small"));
    }
    for layer in 0..SHRINE_LAYERS {
      for c in cells.shrine_cells(layer) {
        let role = plan.role_at(*c);
        assert_eq!(role, Some(StrongholdRole::ShrineWall), "{c:?}");
      }
    }
    let sanctuary = StrongholdPlan::sanctuary(&site);
    let none = StrongholdCells::of(&sanctuary, Content::get());
    assert_eq!(none.shrine_layers(), 0, "a sanctuary has no shrine");
  }

  #[test]
  fn r538_t14_the_shrine_sinks_when_the_last_champion_falls() {
    let dir = scratch("reveal");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    go(&mut session, middle(&room(&plan, PlanPart::Camp, 0)));
    // Closed: every wall stands, and the portal stands inside.
    let before = standing(&session, &cells);
    for (layer, (walls, seen)) in before.iter().enumerate() {
      assert!(*seen > 0 && walls == seen, "layer {layer}: {before:?}");
    }
    let portal: Vec<BlockPos> = plan
      .points_of(PointKind::PortalCell)
      .filter(|p| p.level == 0)
      .map(|p| p.pos)
      .collect();
    for p in &portal {
      assert!(is_kind(&session, *p, BlockKind::NetherPortal), "{p:?}");
    }
    assert!(session.reveal_run().is_none());
    run(&mut session, 50);
    assert!(!session.stronghold_record().revealed(site.index));
    // The credit of level 4's champion is not the last.
    command(&mut session, "stronghold credit 4 champion");
    run(&mut session, 5);
    assert!(session.reveal_run().is_none(), "only the last champion");
    // The last champion's credit starts the sinking.
    command(&mut session, "stronghold credit 5 champion");
    run(&mut session, 2);
    let start = session.reveal_run().expect("the sinking began").start();
    assert!(!session.reveal_run().expect("running").forced());
    until(&mut session, start + 100);
    run(&mut session, 1);
    let mid = standing(&session, &cells);
    assert_eq!(mid[0].0, 0, "the roof is gone: {mid:?}");
    assert_eq!(mid[1].0, 0, "and the next layer: {mid:?}");
    for (layer, (walls, seen)) in mid.iter().enumerate().skip(2) {
      assert_eq!(walls, seen, "layer {layer} still stands: {mid:?}");
    }
    assert!(!session.stronghold_record().revealed(site.index));
    until(&mut session, start + 205);
    run(&mut session, 2);
    assert!(session.stronghold_record().revealed(site.index), "for good");
    assert!(session.reveal_run().is_none());
    let after = standing(&session, &cells);
    assert!(after.iter().all(|(walls, seen)| *walls == 0 && *seen > 0));
    for p in &portal {
      assert!(is_kind(&session, *p, BlockKind::NetherPortal), "{p:?}");
    }
    // The frame stands too.
    for f in plan.points_of(PointKind::PortalFrame).filter(|p| p.level == 0)
    {
      assert!(is_kind(&session, f.pos, BlockKind::WardedObsidian));
    }
    session.close().expect("closes");
  }

  #[test]
  fn r538_the_reveal_command_drives_the_same_sinking() {
    let dir = scratch("reveal_cmd");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    go(&mut session, middle(&room(&plan, PlanPart::Camp, 0)));
    let said = command(&mut session, "stronghold reveal");
    assert!(said[0].contains("begins to sink"), "{said:?}");
    let run_now = *session.reveal_run().expect("a forced sinking");
    assert!(run_now.forced());
    assert!(!session.stronghold_record().revealed(site.index));
    let again = command(&mut session, "stronghold reveal");
    assert!(again[0].contains("already sinking"), "{again:?}");
    until(&mut session, run_now.start() + 100);
    run(&mut session, 1);
    let mid = standing(&session, &cells);
    assert_eq!(mid[0].0, 0, "the same steps: {mid:?}");
    assert!(mid[4].0 > 0, "the lowest layer still stands: {mid:?}");
    until(&mut session, run_now.start() + 205);
    run(&mut session, 2);
    assert!(session.stronghold_record().revealed(site.index));
    let after = standing(&session, &cells);
    assert!(after.iter().all(|(walls, _)| *walls == 0), "{after:?}");
    let last = command(&mut session, "stronghold reveal");
    assert!(last[0].contains("already revealed"), "{last:?}");
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_save_in_the_middle_of_the_sinking_loads_whole_and_sinks_again() {
    let dir = scratch("reveal_save");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    let camp = middle(&room(&plan, PlanPart::Camp, 0));
    go(&mut session, camp);
    command(&mut session, "stronghold credit 5 champion");
    run(&mut session, 2);
    let start = session.reveal_run().expect("running").start();
    until(&mut session, start + 100);
    run(&mut session, 1);
    assert_eq!(standing(&session, &cells)[0].0, 0, "half sunk at the save");
    session.close().expect("closes");
    let mut session = reopen(&dir);
    assert!(!session.stronghold_record().revealed(site.index));
    assert!(session.stronghold_record().has_champion_credit(site.index, 5));
    // The sinking begins when the shrine's chunks are loaded, and in the
    // tick it begins the walls stand whole again, though the chunk was
    // saved with two layers gone.
    stand(&mut session, camp);
    run_until(&mut session, "the sinking to begin", Some(camp), |s| {
      s.reveal_run().is_some()
    });
    let again = standing(&session, &cells);
    for (layer, (walls, seen)) in again.iter().enumerate() {
      assert!(*seen > 0 && walls == seen, "layer {layer}: {again:?}");
    }
    let restart = session.reveal_run().expect("it sinks again").start();
    go(&mut session, camp);
    until(&mut session, restart + 205);
    run(&mut session, 2);
    assert!(session.stronghold_record().revealed(site.index));
    let done = standing(&session, &cells);
    assert!(done.iter().all(|(walls, _)| *walls == 0), "{done:?}");
    session.close().expect("closes");
    // A revealed stronghold loads with no shrine walls.
    let mut session = reopen(&dir);
    go(&mut session, camp);
    let loaded = standing(&session, &cells);
    assert!(loaded.iter().all(|(walls, seen)| *walls == 0 && *seen > 0));
    assert!(session.reveal_run().is_none());
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_stale_chunk_is_set_right_by_the_record() {
    let dir = scratch("reveal_stale");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let cells = StrongholdCells::of(&plan, Content::get());
    go(&mut session, middle(&room(&plan, PlanPart::Camp, 0)));
    // A wall that a stale chunk lost comes back while unrevealed.
    let wall = cells.shrine_cells(2)[0];
    session
      .world
      .set_block(
        wall,
        haiku_content::BlockStateId::AIR,
        haiku_world::SetBlockFlags::RAW,
      )
      .expect("loaded");
    run(&mut session, 25);
    assert_eq!(session.world.block(wall), Some(cells.shrine_state()));
    // And a wall that the record has no use for goes once revealed.
    session.stronghold_record_mut().reveal(site.index);
    run(&mut session, 3);
    assert!(standing(&session, &cells).iter().all(|(w, _)| *w == 0));
    session.close().expect("closes");
  }
}
