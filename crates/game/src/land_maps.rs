//! LandMaps: the maps of the points of a dream, read from the saved land on
//! a thread of their own (docs/aether_design.md, 10.2; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use haiku_content::Content;
use haiku_core::{BlockPos, DimensionId};
use haiku_save::{LandReader, RegionPos};
use haiku_world::LandMap;

use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The maps of one dream, and the one thread that reads them (R619).
///
/// All other dimensions lie on the disk while the player dreams and do not
/// change, so nothing is locked and nothing is read twice. The maps come in
/// the order in which the points were given, each when it is whole. Dropping
/// this ends the thread between two chunks, some 3 ms, and waits for that.
#[derive(Debug)]
pub(crate) struct LandMaps {
  /// The maps that have come.
  maps: HashMap<WakeAt, LandMap>,
  /// The maps that the thread has finished.
  arrivals: Receiver<(WakeAt, LandMap)>,
  /// Tells the thread that nobody wants the rest.
  ended: Arc<AtomicBool>,
  /// The thread, until it was joined.
  thread: Option<JoinHandle<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandMaps {
  /// Starts the thread that reads the land round each of `points` out of the
  /// world folder `world`, one point after the other.
  ///
  /// # Panics
  ///
  /// When the thread cannot start.
  pub(crate) fn start(
    world: PathBuf,
    points: Vec<(WakeAt, DimensionId, BlockPos)>,
    c: &'static Content,
  ) -> LandMaps {
    let (finished, arrivals) = channel();
    let ended = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&ended);
    let thread = thread::Builder::new()
      .name("land-maps".to_owned())
      .spawn(move || read_maps(&world, &points, c, &stop, &finished))
      .expect("the thread of the maps starts");
    LandMaps {
      maps: HashMap::new(),
      arrivals,
      ended,
      thread: Some(thread),
    }
  }

  /// Takes in the maps that are finished, and never waits for one.
  ///
  /// # Panics
  ///
  /// When the thread panicked. Its own message is on stderr.
  pub(crate) fn poll(&mut self) {
    loop {
      match self.arrivals.try_recv() {
        Ok((at, map)) => {
          self.maps.insert(at, map);
        }
        Err(TryRecvError::Empty) => return,
        Err(TryRecvError::Disconnected) => break,
      }
    }
    // The thread is over, with its last map or by a panic.
    if let Some(thread) = self.thread.take() {
      assert!(thread.join().is_ok(), "the thread of the maps panicked");
    }
  }

  /// The map of the point `at`, or `None` while it has not come.
  pub(crate) fn of(&self, at: WakeAt) -> Option<&LandMap> {
    self.maps.get(&at)
  }
}

impl Drop for LandMaps {
  fn drop(&mut self) {
    self.ended.store(true, Ordering::Relaxed);
    let Some(thread) = self.thread.take() else {
      return;
    };
    if thread.join().is_err() {
      // Its own message is on stderr. A second panic here could meet one
      // that is under way.
      eprintln!("haiku_craft: the thread of the maps had panicked");
    }
  }
}

/// The map of the land round `centre` of `dimension` in the world folder
/// `world`, read here and now and not on a thread: for a picture of saved
/// land without a game, as the test of haiku_craft writes it. It changes no
/// file.
pub fn read_land(
  world: &Path,
  dimension: DimensionId,
  centre: BlockPos,
  c: &'static Content,
) -> LandMap {
  let mut reader = LandReader::new(world, c);
  let stop = AtomicBool::new(false);
  read_map(&mut reader, dimension, centre, c, &stop)
    .expect("nobody stops this reading")
}

/// The work of the thread: reads the map of each of `points` and sends it,
/// until `stop` is set or nobody listens.
fn read_maps(
  world: &Path,
  points: &[(WakeAt, DimensionId, BlockPos)],
  c: &'static Content,
  stop: &AtomicBool,
  finished: &Sender<(WakeAt, LandMap)>,
) {
  let mut reader = LandReader::new(world, c);
  for &(at, dimension, centre) in points {
    let map = read_map(&mut reader, dimension, centre, c, stop);
    let Some(map) = map else {
      return;
    };
    if finished.send((at, map)).is_err() {
      return;
    }
  }
}

/// Reads the map round `centre` of `dimension`, or `None` when `stop` was
/// set before it was whole.
///
/// A chunk that is missing or damaged leaves its columns empty, and they are
/// drawn as cloud. It is not told here: the loader of the game sets damaged
/// land aside, with its notice, when the player goes there (R54).
fn read_map(
  reader: &mut LandReader,
  dimension: DimensionId,
  centre: BlockPos,
  c: &'static Content,
  stop: &AtomicBool,
) -> Option<LandMap> {
  let roofed = dimension.dimension_type().has_ceiling;
  let mut map = LandMap::new(centre, roofed);
  let mut chunks = LandMap::chunks(centre);
  // Region by region, since the reader keeps one of them open.
  chunks.sort_by_key(|&pos| {
    let region = RegionPos::of(pos);
    (region.z, region.x)
  });
  for pos in chunks {
    if stop.load(Ordering::Relaxed) {
      return None;
    }
    if let Ok(Some(chunk)) = reader.chunk(dimension, pos) {
      map.take(&chunk, c);
    }
  }
  Some(map)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::{Duration, Instant};

  /// How long a test waits for a map.
  const WAIT: Duration = Duration::from_secs(60);

  #[test]
  fn r619_the_maps_come_in_the_order_of_the_points() {
    // No world is there, so no land is read, and each map comes all the
    // same: it is finished, and empty.
    let world = std::env::temp_dir()
      .join(format!("haiku_land_maps_none_{}", std::process::id()));
    assert!(!world.exists());
    let home = |dimension: DimensionId, x: i32| {
      let pos = BlockPos::new(x, 64, 0);
      (WakeAt::Home(dimension, pos), dimension, pos)
    };
    let spawn = BlockPos::new(8, 70, 8);
    let points = vec![
      home(DimensionId::Nether, 900),
      (WakeAt::WorldSpawn, DimensionId::Overworld, spawn),
      home(DimensionId::Overworld, -5),
    ];
    let mut maps =
      LandMaps::start(world.clone(), points.clone(), Content::get());
    for (at, dimension, pos) in points {
      let (came, map) =
        maps.arrivals.recv_timeout(WAIT).expect("the map comes");
      assert_eq!((came, map.centre()), (at, pos));
      assert_eq!(read_land(&world, dimension, pos, Content::get()), map);
      assert_eq!((map.mark(), map.top(0, 0)), (None, None));
    }
    // The thread is over then, and it is joined without a wait.
    let begun = Instant::now();
    while maps.thread.is_some() {
      assert!(begun.elapsed() < WAIT, "the thread goes on");
      maps.poll();
      thread::sleep(Duration::from_millis(1));
    }
    maps.poll();
    assert!(!world.exists(), "the reader made a folder");
  }
}
