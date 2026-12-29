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
use crate::packed_faces::PackedFaces;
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

/// One snapshot to mesh, with its smooth lighting setting, its level of
/// detail (R365), and whether its faces are packed for the GPU (R583).
type Job = (SectionSnapshot, bool, Lod, bool);

/// A job or a result with the number of the world it is of (R583).
type OfWorld<T> = (u64, T);

/// One finished mesh, with its faces packed when the job asked for it.
pub(crate) type BuiltMesh = (SectionMesh, Option<PackedFaces>);

/// A pool of mesh threads fed from one job channel (architecture 6).
///
/// Workers read only their own snapshots and the shared catalog and atlas,
/// never the `World`. Dropping the pool closes the job channel and joins
/// every thread.
#[derive(Debug)]
pub struct MeshWorkers {
  jobs: Option<Sender<OfWorld<Job>>>,
  results: Receiver<OfWorld<BuiltMesh>>,
  handles: Vec<JoinHandle<()>>,
  in_flight: usize,
  /// The number of the world that is drawn, counted from 0.
  world: u64,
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
    let (job_tx, job_rx) = mpsc::channel::<OfWorld<Job>>();
    let (result_tx, result_rx) = mpsc::channel::<OfWorld<BuiltMesh>>();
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
      world: 0,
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
  /// and level of detail (R365). With `pack` the faces come packed for the
  /// GPU, and the mesh without its vertices (R583).
  ///
  /// # Panics
  ///
  /// When every mesh thread has stopped, which means one of them panicked.
  pub fn submit(
    &mut self,
    snapshot: SectionSnapshot,
    smooth_lighting: bool,
    lod: Lod,
    pack: bool,
  ) {
    let jobs = self.jobs.as_ref().expect("the job channel is open");
    jobs
      .send((self.world, (snapshot, smooth_lighting, lod, pack)))
      .expect("the mesh threads stopped before the job was sent");
    self.in_flight += 1;
  }

  /// Drops the meshes of all jobs sent so far when they are finished, for
  /// a new world (R583). A section of it may be at the place and at the
  /// revision of one that is still being meshed for the old one.
  pub(crate) fn begin_world(&mut self) {
    self.world += 1;
  }

  /// Takes every mesh finished so far, without waiting for the rest.
  ///
  /// # Panics
  ///
  /// When every mesh thread has stopped while jobs are still in flight.
  pub(crate) fn take_finished(&mut self) -> Vec<BuiltMesh> {
    let mut done = Vec::new();
    loop {
      match self.results.try_recv() {
        Ok((world, built)) => {
          self.in_flight -= 1;
          if world == self.world {
            done.push(built);
          }
        }
        Err(TryRecvError::Empty) => break,
        Err(TryRecvError::Disconnected) => panic!(
          "the mesh threads stopped with {} jobs in flight",
          self.in_flight
        ),
      }
    }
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
  queue: Arc<Mutex<Receiver<OfWorld<Job>>>>,
  results: Sender<OfWorld<BuiltMesh>>,
  content: &'static Content,
  atlas: Arc<TextureAtlas>,
) {
  loop {
    let job = {
      let receiver = queue.lock().expect("the mesh job queue is poisoned");
      receiver.recv()
    };
    let Ok((world, (snapshot, smooth, lod, pack))) = job else {
      return;
    };
    let mut mesh =
      MeshBuilder::new(content, &atlas, &snapshot, smooth).build_lod(lod);
    let faces = pack.then(|| mesh.pack());
    if results.send((world, (mesh, faces))).is_err() {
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
    workers.submit(snap, true, Lod::Near, false);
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
    let (mesh, faces) = &got[0];
    assert!(mesh.is_empty());
    assert_eq!(mesh.revision(), 9);
    assert_eq!(*faces, None, "nobody asked for packed faces");
    assert_eq!(workers.in_flight(), 0);
  }

  #[test]
  fn r583_a_mesh_of_the_last_world_is_dropped() {
    let content = Content::get();
    let atlas = Arc::new(TextureAtlas::build(content));
    let mut workers = MeshWorkers::new(content, atlas);
    let count = SIDE * SIDE * SIDE;
    let snap = |revision: u32| {
      SectionSnapshot::from_parts(
        SectionPos { x: 0, y: 0, z: 0 },
        revision,
        vec![BlockStateId::AIR; count],
        vec![0; count],
        vec![15; count],
        vec![Biome::Plains; SIDE * SIDE],
      )
    };
    workers.submit(snap(1), true, Lod::Near, false);
    workers.begin_world();
    workers.submit(snap(2), true, Lod::Near, false);
    assert_eq!(workers.in_flight(), 2);
    let mut got = Vec::new();
    for _ in 0..5000 {
      got.extend(workers.take_finished());
      if workers.in_flight() == 0 {
        break;
      }
      thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(workers.in_flight(), 0, "the mesh threads did not answer");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0.revision(), 2);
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
    workers.submit(snap, false, Lod::Far, true);
    let mut got = Vec::new();
    for _ in 0..5000 {
      got.extend(workers.take_finished());
      if !got.is_empty() {
        break;
      }
      thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(got.len(), 1, "the mesh thread did not answer");
    let (mesh, faces) = &got[0];
    assert_eq!(mesh.lod(), Lod::Far);
    assert_eq!(mesh.revision(), 4);
    assert_eq!(mesh.triangle_count(), 12, "one lone block at LOD 2");
    let faces = faces.as_ref().expect("the faces were asked for (R583)");
    assert_eq!(faces.counts(), [6, 0, 0]);
  }
}
