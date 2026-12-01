//! MeshWorkers: the threads that turn section snapshots into meshes
//! (architecture section 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use haiku_content::Content;

use crate::lod::Lod;
use crate::mesh_builder::MeshBuilder;
use crate::section_mesh::SectionMesh;
use crate::section_snapshot::SectionSnapshot;
use crate::texture_atlas::TextureAtlas;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cores kept free for the main thread and the system (architecture
/// section 6).
const RESERVED_CORES: usize = 2;

/// Fewest mesh threads (architecture section 6).
const MIN_THREADS: usize = 1;

/// Most mesh threads (architecture section 6).
const MAX_THREADS: usize = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One snapshot to mesh, with its smooth lighting setting and its level of
/// detail (R365).
type Job = (SectionSnapshot, bool, Lod);

/// A pool of mesh threads fed from one job channel (architecture 6).
///
/// Workers read only their own snapshots and the shared catalog and atlas,
/// never the `World`. Dropping the pool closes the job channel and joins
/// every thread.
#[derive(Debug)]
pub struct MeshWorkers {
  jobs: Option<Sender<Job>>,
  results: Receiver<SectionMesh>,
  handles: Vec<JoinHandle<()>>,
  in_flight: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshWorkers {
  /// Starts `clamp(cores - 2, 1, 4)` mesh threads (architecture 6).
  ///
  /// # Panics
  ///
  /// When the operating system reports no CPU count, or a thread cannot
  /// be started.
  pub fn new(
    content: &'static Content,
    atlas: Arc<TextureAtlas>,
  ) -> MeshWorkers {
    let cores = thread::available_parallelism()
      .expect("the operating system reports no CPU count")
      .get();
    let count = cores
      .saturating_sub(RESERVED_CORES)
      .clamp(MIN_THREADS, MAX_THREADS);
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (result_tx, result_rx) = mpsc::channel::<SectionMesh>();
    let queue = Arc::new(Mutex::new(job_rx));
    let mut handles = Vec::with_capacity(count);
    for i in 0..count {
      let queue = Arc::clone(&queue);
      let results = result_tx.clone();
      let atlas = Arc::clone(&atlas);
      let handle = thread::Builder::new()
        .name(format!("mesh-worker-{i}"))
        .spawn(move || run(queue, results, content, atlas))
        .expect("a mesh worker thread can be started");
      handles.push(handle);
    }
    drop(result_tx);
    MeshWorkers {
      jobs: Some(job_tx),
      results: result_rx,
      handles,
      in_flight: 0,
    }
  }

  /// The number of mesh threads running.
  #[cfg(test)]
  pub fn thread_count(&self) -> usize {
    self.handles.len()
  }

  /// The number of submitted snapshots whose meshes are not yet taken.
  pub fn in_flight(&self) -> usize {
    self.in_flight
  }

  /// Queues `snapshot` for meshing with the given smooth lighting setting
  /// and level of detail (R365).
  ///
  /// # Panics
  ///
  /// When every mesh thread has stopped, which means one of them panicked.
  pub fn submit(
    &mut self,
    snapshot: SectionSnapshot,
    smooth_lighting: bool,
    lod: Lod,
  ) {
    let jobs = self.jobs.as_ref().expect("the job channel is open");
    jobs
      .send((snapshot, smooth_lighting, lod))
      .expect("the mesh threads stopped before the job was sent");
    self.in_flight += 1;
  }

  /// Takes every mesh finished so far, without waiting for the rest.
  ///
  /// # Panics
  ///
  /// When every mesh thread has stopped while jobs are still in flight.
  pub fn take_finished(&mut self) -> Vec<SectionMesh> {
    let mut done = Vec::new();
    loop {
      match self.results.try_recv() {
        Ok(mesh) => done.push(mesh),
        Err(TryRecvError::Empty) => break,
        Err(TryRecvError::Disconnected) => panic!(
          "the mesh threads stopped with {} jobs in flight",
          self.in_flight
        ),
      }
    }
    self.in_flight -= done.len();
    done
  }
}

impl Drop for MeshWorkers {
  fn drop(&mut self) {
    drop(self.jobs.take());
    for handle in self.handles.drain(..) {
      if handle.join().is_err() && !thread::panicking() {
        panic!("a mesh worker thread panicked");
      }
    }
  }
}

/// The loop of one mesh thread: take a job, mesh it, send the mesh back.
///
/// The thread stops when the job channel closes or the result receiver
/// is gone.
fn run(
  queue: Arc<Mutex<Receiver<Job>>>,
  results: Sender<SectionMesh>,
  content: &'static Content,
  atlas: Arc<TextureAtlas>,
) {
  loop {
    let job = {
      let receiver = queue.lock().expect("the mesh job queue is poisoned");
      receiver.recv()
    };
    let Ok((snapshot, smooth, lod)) = job else {
      return;
    };
    let mesh =
      MeshBuilder::new(content, &atlas, &snapshot, smooth).build_lod(lod);
    if results.send(mesh).is_err() {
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
  use crate::section_snapshot::SIDE;
  use haiku_content::{Biome, BlockKind, BlockStateId, RockKind};
  use haiku_core::SectionPos;
  use std::time::Duration;

  #[test]
  fn workers_mesh_a_submitted_snapshot() {
    let content = Content::get();
    let atlas = Arc::new(TextureAtlas::build(content));
    let mut workers = MeshWorkers::new(content, atlas);
    assert!(workers.thread_count() >= MIN_THREADS);
    assert!(workers.thread_count() <= MAX_THREADS);
    let count = SIDE * SIDE * SIDE;
    let snap = SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      9,
      vec![BlockStateId::AIR; count],
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    );
    workers.submit(snap, true, Lod::Near);
    assert_eq!(workers.in_flight(), 1);
    let mut got = Vec::new();
    for _ in 0..5000 {
      got.extend(workers.take_finished());
      if !got.is_empty() {
        break;
      }
      thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got.len(), 1, "the mesh thread did not answer");
    assert!(got[0].is_empty());
    assert_eq!(got[0].revision(), 9);
    assert_eq!(workers.in_flight(), 0);
  }

  #[test]
  fn r365_workers_return_the_level_they_were_given() {
    let content = Content::get();
    let atlas = Arc::new(TextureAtlas::build(content));
    let mut workers = MeshWorkers::new(content, atlas);
    let count = SIDE * SIDE * SIDE;
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let mut states = vec![BlockStateId::AIR; count];
    states[(2 * SIDE + 2) * SIDE + 2] = stone;
    let snap = SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      4,
      states,
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    );
    workers.submit(snap, false, Lod::Far);
    let mut got = Vec::new();
    for _ in 0..5000 {
      got.extend(workers.take_finished());
      if !got.is_empty() {
        break;
      }
      thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got.len(), 1, "the mesh thread did not answer");
    assert_eq!(got[0].lod(), Lod::Far);
    assert_eq!(got[0].revision(), 4);
    assert_eq!(got[0].triangle_count(), 12, "one lone block at LOD 2");
  }
}
