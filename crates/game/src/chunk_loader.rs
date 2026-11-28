//! ChunkLoader: worker threads for terrain.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use haiku_core::ChunkPos;
use haiku_gen::Generator;
use haiku_world::Chunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fewest terrain worker threads (architecture section 6).
const MIN_TERRAIN_THREADS: usize = 1;

/// The most terrain worker threads (architecture section 6).
const MAX_TERRAIN_THREADS: usize = 4;

/// Cores kept free of terrain workers (architecture section 6).
const RESERVED_CORES: usize = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Terrain workers that turn chunk positions into `Terrain` chunks.
///
/// Requests go out on one channel and finished chunks come back on
/// another. Workers share the generator through an `Arc` and never touch
/// the world, so the main thread alone inserts the results (architecture
/// section 6). Decoration, light, and spawning stay on the main thread.
#[derive(Debug)]
pub struct ChunkLoader {
  /// Positions waiting for a worker; dropped at shutdown.
  requests: Sender<ChunkPos>,
  /// Finished chunks, in the order the workers finished them.
  results: Receiver<(ChunkPos, Chunk)>,
  /// The worker threads.
  workers: Vec<JoinHandle<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkLoader {
  /// The number of terrain workers for a machine with `cores` cores.
  ///
  /// Two cores stay free for the main thread and the renderer, and the
  /// count stays within 1 to 4 (architecture section 6).
  pub fn thread_count(cores: usize) -> usize {
    cores
      .saturating_sub(RESERVED_CORES)
      .clamp(MIN_TERRAIN_THREADS, MAX_TERRAIN_THREADS)
  }

  /// Starts `threads` workers that generate terrain with `generator`.
  ///
  /// # Panics
  ///
  /// When `threads` is 0, or a worker thread cannot start.
  pub fn new(generator: Arc<Generator>, threads: usize) -> ChunkLoader {
    assert!(threads >= 1, "a chunk loader needs at least one thread");
    let (request_tx, request_rx) = channel::<ChunkPos>();
    let (result_tx, result_rx) = channel::<(ChunkPos, Chunk)>();
    let jobs = Arc::new(Mutex::new(request_rx));
    let mut workers = Vec::with_capacity(threads);
    for index in 0..threads {
      let generator = Arc::clone(&generator);
      let jobs = Arc::clone(&jobs);
      let results = result_tx.clone();
      let handle = thread::Builder::new()
        .name(format!("terrain-{index}"))
        .spawn(move || work(&generator, &jobs, &results))
        .expect("a terrain worker thread starts");
      workers.push(handle);
    }
    ChunkLoader {
      requests: request_tx,
      results: result_rx,
      workers,
    }
  }

  /// Asks a worker for the terrain of `pos`.
  ///
  /// The caller must not request a position twice before its chunk is
  /// polled, nor one that is already loaded.
  ///
  /// # Panics
  ///
  /// When every worker has stopped.
  pub fn request(&mut self, pos: ChunkPos) {
    self
      .requests
      .send(pos)
      .expect("a terrain worker is running to take the request");
  }

  /// Takes every chunk finished since the last poll.
  ///
  /// # Panics
  ///
  /// When a worker thread has stopped before shutdown, which means it
  /// panicked and the chunks it held are lost.
  pub fn poll(&mut self) -> Vec<(ChunkPos, Chunk)> {
    assert!(
      !self.workers.iter().any(JoinHandle::is_finished),
      "a terrain worker stopped before shutdown"
    );
    let mut done = Vec::new();
    loop {
      match self.results.try_recv() {
        Ok(item) => done.push(item),
        Err(TryRecvError::Empty) => break,
        Err(TryRecvError::Disconnected) => {
          panic!("every terrain worker stopped");
        }
      }
    }
    done
  }

  /// Stops the workers and waits for them to finish.
  ///
  /// Chunks still in flight are discarded; the caller saves the world
  /// first.
  ///
  /// # Panics
  ///
  /// When a worker thread panicked.
  pub fn shutdown(self) {
    let ChunkLoader {
      requests,
      results,
      workers,
    } = self;
    drop(requests);
    drop(results);
    for handle in workers {
      handle.join().expect("a terrain worker did not panic");
    }
  }
}

/// The body of one terrain worker: take a position, generate its terrain,
/// and send the chunk back, until the requests end.
fn work(
  generator: &Generator,
  jobs: &Mutex<Receiver<ChunkPos>>,
  results: &Sender<(ChunkPos, Chunk)>,
) {
  loop {
    let next = {
      let queue = jobs
        .lock()
        .expect("no worker panics while holding the job queue");
      queue.recv()
    };
    let Ok(pos) = next else {
      return;
    };
    let chunk = generator.generate_terrain(pos);
    if results.send((pos, chunk)).is_err() {
      return;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn thread_count_keeps_two_cores_free() {
    assert_eq!(ChunkLoader::thread_count(8), 4);
    assert_eq!(ChunkLoader::thread_count(4), 2);
  }

  #[test]
  fn thread_count_stays_in_range() {
    assert_eq!(ChunkLoader::thread_count(0), 1);
    assert_eq!(ChunkLoader::thread_count(2), 1);
    assert_eq!(ChunkLoader::thread_count(64), 4);
  }
}
