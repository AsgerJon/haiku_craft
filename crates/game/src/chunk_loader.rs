//! ChunkLoader: worker threads for terrain, its decoration, and the
//! decoding of saved chunks.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc::{
  channel, Receiver, RecvTimeoutError, Sender, TryRecvError,
};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use haiku_core::{ChunkPos, DimensionId};
use haiku_gen::Generator;
use haiku_save::StoredChunk;
use haiku_world::ChunkRegion;

use crate::land_job::LandJob;
use crate::land_queue::LandQueue;
use crate::new_land::NewLand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fewest terrain worker threads (architecture section 6).
const MIN_TERRAIN_THREADS: usize = 1;

/// The most terrain worker threads (architecture section 6, R584).
/// APPROX: our own limit. Eight make more land than the main thread can
/// light and the mesh workers can mesh.
const MAX_TERRAIN_THREADS: usize = 8;

/// The cores of the machine for each terrain worker (R584). APPROX: half
/// of the cores make land. The other half is for the main thread and for
/// the mesh workers, which are at most four.
const CORES_PER_THREAD: usize = 2;

/// How often a wait for a lent region looks whether the workers still
/// run, so that the end of one is not waited for in vain. APPROX: our
/// own; a worker needs 5 to 12 ms for a region.
const WORKER_CHECK: Duration = Duration::from_millis(50);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Terrain workers that make land ready for the world: they turn chunk
/// positions into `Terrain` chunks, decode the bytes of saved chunks, and
/// decorate regions of nine chunks (R584).
///
/// The jobs wait in one queue, in which the regions go first, and the
/// results come back on two channels. The workers share the generator
/// through an `Arc` and never touch the world: a region is taken out of
/// it before it comes here, and the main thread alone puts the results in
/// (architecture section 6). Light and spawning stay on the main thread.
///
/// Dropping the loader sends the workers home without waiting for them.
#[derive(Debug)]
pub struct ChunkLoader {
  /// The jobs that wait for a worker; closed at the end.
  jobs: Arc<LandQueue>,
  /// Finished chunks, in the order the workers finished them.
  results: Receiver<NewLand>,
  /// Decorated regions, in the order the workers finished them.
  decorated: Receiver<ChunkRegion>,
  /// The regions lent to the workers and not yet taken back.
  lent: usize,
  /// The chunks asked for, new or saved, and not yet taken.
  asked: usize,
  /// The worker threads.
  workers: Vec<JoinHandle<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkLoader {
  /// The number of terrain workers for a machine with `cores` cores: half
  /// of them, and 1 to 8 (architecture section 6, R584).
  pub fn thread_count(cores: usize) -> usize {
    let half = cores / CORES_PER_THREAD;
    half.clamp(MIN_TERRAIN_THREADS, MAX_TERRAIN_THREADS)
  }

  /// Starts `threads` workers that make land with `generator`.
  ///
  /// # Panics
  ///
  /// When `threads` is 0, or a worker thread cannot start.
  pub fn new(generator: Arc<Generator>, threads: usize) -> ChunkLoader {
    assert!(threads >= 1, "a chunk loader needs at least one thread");
    let jobs = Arc::new(LandQueue::default());
    let (result_tx, result_rx) = channel::<NewLand>();
    let (decorated_tx, decorated_rx) = channel::<ChunkRegion>();
    let mut workers = Vec::with_capacity(threads);
    for index in 0..threads {
      let generator = Arc::clone(&generator);
      let jobs = Arc::clone(&jobs);
      let results = result_tx.clone();
      let decorated = decorated_tx.clone();
      let handle = thread::Builder::new()
        .name(format!("terrain-{index}"))
        .spawn(move || work(&generator, &jobs, &results, &decorated))
        .expect("a terrain worker thread starts");
      workers.push(handle);
    }
    ChunkLoader {
      jobs,
      results: result_rx,
      decorated: decorated_rx,
      lent: 0,
      asked: 0,
      workers,
    }
  }

  /// The number of workers.
  pub fn threads(&self) -> usize {
    self.workers.len()
  }

  /// The regions that were lent and have not come back.
  pub fn lent(&self) -> usize {
    self.lent
  }

  /// The chunks that were asked for and that `next_land` has not given.
  pub fn asked(&self) -> usize {
    self.asked
  }

  /// Asks a worker for the terrain of `pos`.
  ///
  /// The caller must not request a position twice before its chunk is
  /// taken, nor one that is already loaded.
  pub fn request(&mut self, pos: ChunkPos) {
    self.jobs.push(LandJob::Terrain(pos));
    self.asked += 1;
  }

  /// Has a worker check and decode the saved chunk `stored`, its ticks set
  /// for the game time `asked`. It counts as asked for, like terrain.
  pub fn decode(&mut self, stored: StoredChunk, asked: u64) {
    self.jobs.push(LandJob::Decode { stored, asked });
    self.asked += 1;
  }

  /// Lends `region` to a worker, which decorates it. It comes back with
  /// `poll_regions` or `recall`.
  pub fn lend(&mut self, region: ChunkRegion) {
    self.jobs.push(LandJob::Decorate(region));
    self.lent += 1;
  }

  /// Takes the next finished chunk, `None` when none is ready.
  ///
  /// They come one at a time, so that the caller can stop when his time is
  /// up. The rest waits here.
  ///
  /// # Panics
  ///
  /// When a worker thread has stopped before shutdown, which means it
  /// panicked and the chunks it held are lost.
  pub fn next_land(&mut self) -> Option<NewLand> {
    match self.results.try_recv() {
      Ok(land) => {
        self.asked -= 1;
        Some(land)
      }
      Err(TryRecvError::Empty) => {
        self.check_workers();
        None
      }
      Err(TryRecvError::Disconnected) => {
        panic!("every terrain worker stopped");
      }
    }
  }

  /// Takes every region that was decorated since the last call.
  ///
  /// # Panics
  ///
  /// As `next_land`.
  pub fn poll_regions(&mut self) -> Vec<ChunkRegion> {
    self.check_workers();
    let done: Vec<ChunkRegion> = self.decorated.try_iter().collect();
    self.lent -= done.len();
    done
  }

  /// Takes back every region that is lent, and returns two lists: those
  /// that no worker had begun, which are as they were, and those that are
  /// decorated. A region that a worker has begun is waited for, so the
  /// wait is as long as the longest running job: 5 to 12 ms, and no more
  /// with a long queue.
  ///
  /// # Panics
  ///
  /// As `next_land`, also when a worker stops during the wait.
  pub fn recall(&mut self) -> (Vec<ChunkRegion>, Vec<ChunkRegion>) {
    let untouched = self.jobs.take_regions();
    self.lent -= untouched.len();
    let mut done = Vec::with_capacity(self.lent);
    while self.lent > 0 {
      match self.decorated.recv_timeout(WORKER_CHECK) {
        Ok(region) => {
          done.push(region);
          self.lent -= 1;
        }
        Err(RecvTimeoutError::Timeout) => self.check_workers(),
        Err(RecvTimeoutError::Disconnected) => {
          panic!("every terrain worker stopped");
        }
      }
    }
    (untouched, done)
  }

  /// Stops the workers and waits for them to finish.
  ///
  /// Terrain still in flight is discarded, as the generator makes it anew,
  /// and so are saved chunks, which are still on the disk.
  /// The caller saves the world first, and takes back the regions before
  /// that (`recall`): they hold chunks of the world.
  ///
  /// # Panics
  ///
  /// When a region is still lent, or a worker thread panicked.
  pub fn shutdown(mut self) {
    assert_eq!(self.lent, 0, "land of the world is still with the workers");
    self.jobs.close();
    for handle in self.workers.drain(..) {
      handle.join().expect("a terrain worker did not panic");
    }
  }

  /// Panics when a worker has stopped, which it does only at the end or in
  /// a panic of its own.
  fn check_workers(&self) {
    assert!(
      !self.workers.iter().any(JoinHandle::is_finished),
      "a terrain worker stopped before shutdown"
    );
  }
}

impl Drop for ChunkLoader {
  fn drop(&mut self) {
    self.jobs.close();
  }
}

/// The body of one terrain worker: take a job, do it, and send the result
/// back, until the queue closes.
fn work(
  generator: &Generator,
  jobs: &LandQueue,
  results: &Sender<NewLand>,
  decorated: &Sender<ChunkRegion>,
) {
  while let Some(job) = jobs.take() {
    let heard = match job {
      LandJob::Decorate(mut region) => {
        generator.decorate(&mut region);
        decorated.send(region).is_ok()
      }
      LandJob::Terrain(pos) => {
        let chunk = generator.generate_terrain(pos);
        results.send(NewLand::Made(Box::new(chunk))).is_ok()
      }
      LandJob::Decode { stored, asked } => {
        let land = match stored.decode(asked, generator.content()) {
          Ok(chunk) => {
            ready_plans(generator, chunk.chunk.pos);
            NewLand::Read {
              loaded: Box::new(chunk),
              asked,
            }
          }
          Err(reason) => NewLand::Bad { stored, reason },
        };
        results.send(land).is_ok()
      }
    };
    if !heard {
      return;
    }
  }
}

/// Has the plans built of the strongholds, or in the Nether the sanctuaries,
/// that reach into the chunk `pos`, which was read from the save. The tick
/// that takes the chunk in asks for them, for its signs and its spawners
/// (`Session::place_lore`, `Session::seed_ring_spawners`), and a plan takes
/// longer than a tick has (R611). In new land the worker that decorates the
/// chunk has them already.
fn ready_plans(generator: &Generator, pos: ChunkPos) {
  match generator.dimension() {
    DimensionId::Overworld => {
      for site in generator.stronghold_sites_meeting(pos) {
        generator.stronghold_plan(&site);
      }
    }
    DimensionId::Nether => {
      for site in generator.sanctuaries_meeting(pos) {
        generator.sanctuary_plan(&site);
      }
    }
    DimensionId::End | DimensionId::Aether => {}
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::{DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkStatus, World};

  /// The seed of the test land. Our own choice.
  const SEED: i64 = 11;

  /// The longest that a test waits for a worker, in steps of 1 ms.
  const PATIENCE: u32 = 60_000;

  /// Waits a step for the workers.
  fn wait_a_step() {
    thread::sleep(Duration::from_millis(1));
  }

  /// A generator of the test land.
  fn generator() -> Arc<Generator> {
    Arc::new(Generator::new(SEED, Content::get()))
  }

  /// The region of bare terrain around `centre`.
  fn terrain_region(generator: &Generator, centre: ChunkPos) -> ChunkRegion {
    let mut world = World::new(SEED, Rng::new(1), Content::get());
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = ChunkPos::new(centre.x + x, centre.z + z);
        world.insert_chunk(generator.generate_terrain(pos));
      }
    }
    world.take_region(centre).expect("the nine chunks are loaded")
  }

  /// The status of the middle chunk of `region`.
  fn middle_status(region: &mut ChunkRegion) -> ChunkStatus {
    region.center_chunk_mut().status
  }

  #[test]
  fn r584_half_of_the_cores_make_land() {
    assert_eq!(ChunkLoader::thread_count(4), 2);
    assert_eq!(ChunkLoader::thread_count(8), 4);
    assert_eq!(ChunkLoader::thread_count(12), 6);
    assert_eq!(ChunkLoader::thread_count(16), 8);
  }

  #[test]
  fn thread_count_stays_in_range() {
    assert_eq!(ChunkLoader::thread_count(0), 1);
    assert_eq!(ChunkLoader::thread_count(1), 1);
    assert_eq!(ChunkLoader::thread_count(2), 1);
    assert_eq!(ChunkLoader::thread_count(64), 8);
  }

  #[test]
  fn r584_a_worker_decorates_a_region_as_the_main_thread_does() {
    let generator = generator();
    let mut here = terrain_region(&generator, ChunkPos::new(2, -3));
    let mut loader = ChunkLoader::new(Arc::clone(&generator), 1);
    loader.lend(here.clone());
    assert_eq!(loader.lent(), 1);
    let mut back = Vec::new();
    for _ in 0..PATIENCE {
      back.extend(loader.poll_regions());
      if !back.is_empty() {
        break;
      }
      wait_a_step();
    }
    generator.decorate(&mut here);
    assert_eq!(back.len(), 1, "the worker did not answer");
    assert!(back[0] == here, "the region differs");
    assert_eq!(loader.lent(), 0);
    loader.shutdown();
  }

  #[test]
  fn r584_a_recall_brings_every_region_back_whole() {
    let generator = generator();
    let land = terrain_region(&generator, ChunkPos::new(0, 0));
    let mut loader = ChunkLoader::new(generator, 1);
    for _ in 0..3 {
      loader.lend(land.clone());
    }
    let (untouched, done) = loader.recall();
    // How many the one worker has done by now is a matter of time.
    assert_eq!(untouched.len() + done.len(), 3);
    assert!(untouched.iter().all(|region| *region == land), "changed");
    for mut region in done {
      assert_eq!(middle_status(&mut region), ChunkStatus::Decorated);
    }
    assert_eq!(loader.lent(), 0);
    assert!(loader.poll_regions().is_empty(), "each came back once");
    loader.shutdown();
  }

  #[test]
  fn r584_the_chunks_that_are_asked_for_come_one_at_a_time() {
    let generator = generator();
    let mut loader = ChunkLoader::new(Arc::clone(&generator), 1);
    let asked = [ChunkPos::new(4, 0), ChunkPos::new(-2, 7)];
    for pos in asked {
      loader.request(pos);
    }
    assert_eq!(loader.asked(), 2);
    let mut came = Vec::new();
    for _ in 0..PATIENCE {
      if came.len() == asked.len() {
        break;
      }
      match loader.next_land() {
        Some(NewLand::Made(chunk)) => came.push(*chunk),
        Some(other) => panic!("no saved chunk was asked for: {other:?}"),
        None => wait_a_step(),
      }
      assert_eq!(loader.asked(), asked.len() - came.len());
    }
    // One worker answers in the order of the questions.
    let want = asked.map(|pos| generator.generate_terrain(pos));
    assert!(came == want, "the terrain differs");
    assert!(loader.next_land().is_none());
    loader.shutdown();
  }

  #[test]
  #[should_panic(expected = "terrain worker stopped")]
  fn r584_a_panic_of_a_worker_stops_the_next_look() {
    let mut loader = ChunkLoader::new(generator(), 2);
    // No block of this chunk has a coordinate in the i32 range.
    loader.request(ChunkPos::new(i32::MAX, 0));
    for _ in 0..PATIENCE {
      assert!(loader.next_land().is_none(), "there is no such chunk");
      wait_a_step();
    }
  }

  #[test]
  #[should_panic(expected = "terrain worker stopped")]
  fn r584_a_panic_of_a_worker_ends_the_wait_for_its_region() {
    // The middle chunk begins one block beyond the i32 range.
    let centre = ChunkPos::new(1 << 27, 0);
    let mut world = World::new(SEED, Rng::new(1), Content::get());
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = ChunkPos::new(centre.x + x, z);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    let region = world.take_region(centre).expect("nine chunks");
    let mut loader = ChunkLoader::new(generator(), 2);
    loader.lend(region);
    for _ in 0..PATIENCE {
      if loader.workers.iter().any(JoinHandle::is_finished) {
        break;
      }
      wait_a_step();
    }
    loader.recall();
  }

  #[test]
  #[should_panic(expected = "still with the workers")]
  fn r584_a_loader_with_land_on_loan_does_not_shut_down() {
    let generator = generator();
    let land = terrain_region(&generator, ChunkPos::new(0, 0));
    let mut loader = ChunkLoader::new(generator, 1);
    loader.lend(land);
    loader.shutdown();
  }
}
