//! The land round each point where the player can wake, as the dream shows
//! it (docs/aether_design.md, 10; R619).
//!
//! It is read anew in each dream, out of the files that the way into the
//! dream has just written, so no map is ever out of date and none is kept.
//! The save thread writes them while he falls asleep, so the maps begin once
//! it is through (R704).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};
use haiku_world::LandMap;

use super::Session;
use crate::land_maps::LandMaps;
use crate::point_state::PointState;
use crate::wake_at::WakeAt;
use crate::wake_point::WakePoint;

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
  /// Begins to read the maps when he is in the dream, and does nothing in
  /// any other dimension.
  ///
  /// All other dimensions have to be written by then (`poll_lands`), and
  /// nothing changes them until he leaves the dream. The points that he is
  /// shown are read first. The others follow, since one of them is shown
  /// when it turns out that its neighbour is gone.
  pub(super) fn read_lands(&mut self) {
    self.lands_due = false;
    if self.dimension != DimensionId::Aether {
      return;
    }
    let points = in_order(&self.wake_points(), &self.every_point());
    let world = self.save.dir().to_path_buf();
    let content = self.world.content();
    self.lands = Some(LandMaps::start(world, points, content));
  }

  /// Drops the maps and ends their thread, which takes a few milliseconds.
  /// Called before a change of dimension writes anything.
  pub(super) fn forget_lands(&mut self) {
    self.lands = None;
    self.lands_due = false;
  }

  /// Takes in the maps that were finished since the last tick. When some are
  /// due it begins to read them, as soon as no chunk of the land that he has
  /// left waits for the disk any more (R704). Until then he can wake at
  /// every point (`PointState::Coming`), and as long as the disk refuses
  /// that land too: a picture of how it was before would show him a bed that
  /// is gone.
  pub(super) fn poll_lands(&mut self) {
    if self.lands_due && !self.save.holds_other_land() {
      self.read_lands();
    }
    if let Some(lands) = &mut self.lands {
      lands.poll();
    }
  }

  /// The map of the land round the point `at`, or `None` while it has not
  /// come and outside the dream.
  pub fn land_map(&self, at: WakeAt) -> Option<&LandMap> {
    self.lands.as_ref()?.of(at)
  }

  /// What the map of `point` says of it: whether he can wake there.
  pub fn point_state(&self, point: &WakePoint) -> PointState {
    let map = self.land_map(point.at);
    PointState::of(point.at, map, self.world.content())
  }
}

/// The points to read, each once: those of `shown`, then the others of
/// `every`.
fn in_order(
  shown: &[WakePoint],
  every: &[WakePoint],
) -> Vec<(WakeAt, DimensionId, BlockPos)> {
  let mut points: Vec<(WakeAt, DimensionId, BlockPos)> = Vec::new();
  for point in shown.iter().chain(every) {
    if points.iter().all(|&(at, _, _)| at != point.at) {
      points.push((point.at, point.dimension, point.pos));
    }
  }
  points
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::Path;
  use std::thread;
  use std::time::{Duration, Instant};

  use haiku_content::{BlockKind, Content, DyeColor, RockKind};
  use haiku_core::DimensionHeights;
  use haiku_player::RespawnPoint;
  use haiku_save::ChunkCapture;
  use haiku_world::Chunk;

  use super::*;
  use crate::land_maps::read_land;
  use crate::session::stronghold_fixture::{open, reopen, scratch};

  /// How long a test waits for the maps.
  const WAIT: Duration = Duration::from_secs(120);

  /// The bed of the tests.
  const BED: BlockPos = BlockPos::new(20, 64, 7);

  /// A home of the Overworld at `pos`.
  fn home(pos: BlockPos) -> WakeAt {
    WakeAt::Home(DimensionId::Overworld, pos)
  }

  /// Saves a plain of stone round `BED`, and the bed on it, into the files
  /// of the Overworld, where `session` must be.
  fn save_land(session: &mut Session) {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let bed = c.blocks.default_state(BlockKind::Bed(DyeColor::Red));
    let mut captures = Vec::new();
    for pos in LandMap::chunks(BED) {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      for lz in 0..16 {
        for lx in 0..16 {
          chunk.set_raw(lx, 63, lz, stone, c);
        }
      }
      if pos == BED.chunk() {
        chunk.set_raw(4, 64, 7, bed, c);
      }
      captures.push(ChunkCapture {
        chunk,
        block_entities: Vec::new(),
        ticks: Vec::new(),
        game_time: 0,
        entity_blob: Vec::new(),
      });
    }
    session.save.save_chunks(captures).expect("the land is saved");
  }

  /// Polls until the map of every point of `session` has come.
  fn wait_for_maps(session: &mut Session) {
    let begun = Instant::now();
    loop {
      session.poll_lands();
      let points = session.wake_points();
      if points.iter().all(|p| session.land_map(p.at).is_some()) {
        return;
      }
      assert!(begun.elapsed() < WAIT, "the maps do not come");
      thread::sleep(Duration::from_millis(1));
    }
  }

  /// The maps of `points` in the Overworld of `world`, once all have come.
  fn maps_of(world: &Path, points: &[BlockPos]) -> LandMaps {
    let wanted =
      points.iter().map(|&p| (home(p), DimensionId::Overworld, p));
    let mut maps = LandMaps::start(
      world.to_path_buf(),
      wanted.collect(),
      Content::get(),
    );
    let begun = Instant::now();
    while points.iter().any(|&p| maps.of(home(p)).is_none()) {
      assert!(begun.elapsed() < WAIT, "the maps do not come");
      thread::sleep(Duration::from_millis(1));
      maps.poll();
    }
    maps
  }

  #[test]
  fn r619_the_dream_reads_the_land_and_forgets_it_at_its_end() {
    let dir = scratch("r619_lands");
    let mut s = open(&dir);
    save_land(&mut s);
    s.player.respawn = Some(RespawnPoint::bed(BED, 0.0));
    s.read_lands();
    assert!(s.lands.is_none(), "nothing is read outside the dream");
    s.switch_dimension(DimensionId::Aether).expect("he dreams");
    assert!(s.lands.is_none() && s.lands_due, "they come with a tick");
    s.poll_lands();
    assert!(s.lands.is_some() && !s.lands_due, "all of it is written");
    let points = s.wake_points();
    assert_eq!(points[0].at, home(BED));
    for point in &points {
      // Nothing was polled yet.
      assert_eq!(s.point_state(point), PointState::Coming);
    }
    wait_for_maps(&mut s);
    for point in &points {
      assert_eq!(s.point_state(point), PointState::Stands, "{point:?}");
    }
    let map = s.land_map(home(BED)).expect("it has come");
    assert_eq!(map.centre(), BED);
    assert!(map.top(-40, 40).is_some());
    let map = map.clone();
    // A world that is left in the dream opens in it, and reads anew.
    s.close().expect("the world closes");
    let mut s = reopen(&dir);
    assert_eq!(s.dimension(), DimensionId::Aether);
    assert!(s.lands.is_some());
    wait_for_maps(&mut s);
    assert_eq!(s.land_map(home(BED)), Some(&map));
    s.switch_dimension(DimensionId::Overworld).expect("he wakes");
    assert!(s.lands.is_none() && !s.lands_due);
    assert_eq!(s.land_map(home(BED)), None);
    assert_eq!(s.point_state(&points[0]), PointState::Coming);
    drop(s);
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r704_the_maps_wait_until_the_land_that_he_left_is_written() {
    let dir = scratch("r704_maps");
    let mut s = open(&dir);
    save_land(&mut s);
    s.player.respawn = Some(RespawnPoint::bed(BED, 0.0));
    // The bed has gone since the files were written, and the disk takes
    // nothing any more.
    let mut chunk = Chunk::new(BED.chunk(), DimensionHeights::OVERWORLD);
    chunk.dirty = true;
    s.world.insert_chunk(chunk);
    let regions = s.save.dir().join("overworld").join("region");
    let aside = s.save.dir().join("aside");
    fs::rename(&regions, &aside).expect("the folder goes");
    fs::write(&regions, b"in the way").expect("the file is written");
    s.switch_dimension(DimensionId::Aether).expect("he dreams");
    s.finish_saving().expect("play goes on");
    s.poll_lands();
    assert!(s.lands.is_none() && s.lands_due, "they would show his bed");
    let bed = s.wake_points()[0];
    assert_eq!(s.point_state(&bed), PointState::Coming);
    fs::remove_file(&regions).expect("the file goes");
    fs::rename(&aside, &regions).expect("the folder comes back");
    s.save_all().expect("there is room again");
    wait_for_maps(&mut s);
    assert_eq!(s.point_state(&bed), PointState::Gone);
    drop(s);
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r619_missing_and_damaged_land_is_unread_and_stays_as_it_is() {
    let dir = scratch("r619_unread");
    let mut s = open(&dir);
    save_land(&mut s);
    let world = s.save.dir().to_path_buf();
    let c = Content::get();
    let gone = BlockPos::new(BED.x + 1, BED.y, BED.z);
    let far = BlockPos::new(90_000, 64, -90_000);
    let state = |maps: &LandMaps, pos: BlockPos| {
      PointState::of(home(pos), maps.of(home(pos)), c)
    };
    let maps = maps_of(&world, &[BED, gone, far]);
    let here = read_land(&world, DimensionId::Overworld, BED, c);
    assert_eq!(maps.of(home(BED)), Some(&here), "it is the same land");
    assert_eq!(state(&maps, BED), PointState::Stands);
    assert_eq!(state(&maps, gone), PointState::Gone);
    assert_eq!(state(&maps, far), PointState::Unread, "no region");
    // The region of the bed is damaged.
    let regions = world.join("overworld").join("region");
    let region = regions.join("r.0.0.hcr");
    fs::write(&region, b"garbage").expect("writes the damage");
    let count = || fs::read_dir(&regions).expect("reads").count();
    let before = count();
    let maps = maps_of(&world, &[BED]);
    assert_eq!(state(&maps, BED), PointState::Unread, "damaged");
    let map = maps.of(home(BED)).expect("it has come");
    assert!(map.top(-40, 0).is_some(), "the region beside it is whole");
    assert_eq!(count(), before, "nothing is set aside");
    assert_eq!(fs::read(&region).expect("reads"), b"garbage");
    drop(s);
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r619_the_thread_ends_within_a_second_among_forty_points() {
    let dir = scratch("r619_forty");
    let mut s = open(&dir);
    save_land(&mut s);
    let points = (0..40).map(|up| {
      let pos = BlockPos::new(BED.x, BED.y + up, BED.z);
      (home(pos), DimensionId::Overworld, pos)
    });
    let world = s.save.dir().to_path_buf();
    let mut maps = LandMaps::start(world, points.collect(), Content::get());
    let begun = Instant::now();
    while maps.of(home(BED)).is_none() {
      assert!(begun.elapsed() < WAIT, "the first map does not come");
      thread::sleep(Duration::from_millis(1));
      maps.poll();
    }
    let begun = Instant::now();
    drop(maps);
    assert!(begun.elapsed() < Duration::from_secs(1), "it read on");
    drop(s);
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r619_the_points_that_are_shown_are_read_first() {
    let point = |x: i32| {
      let pos = BlockPos::new(x, 64, 0);
      WakePoint {
        at: home(pos),
        dimension: DimensionId::Overworld,
        pos,
        kind: None,
        day: None,
        yours: false,
        asleep_here: false,
      }
    };
    let every = [point(0), point(8), point(300)];
    let shown = [point(0), point(300)];
    let order: Vec<i32> =
      in_order(&shown, &every).iter().map(|(_, _, p)| p.x).collect();
    assert_eq!(order, vec![0, 300, 8]);
  }
}
