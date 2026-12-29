//! LandQueue: the waiting jobs as the main thread and the terrain workers
//! share them (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::{Condvar, Mutex, MutexGuard};

use haiku_world::ChunkRegion;

use crate::land_job::LandJob;
use crate::land_lanes::LandLanes;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The message of the invariant that the lock is never poisoned: it is
/// held for one step on the lanes, never while a job runs or is waited
/// for.
const NO_PANIC_INSIDE: &str = "nothing panics while it holds the land jobs";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The lanes of `LandLanes` behind a lock, and the bell that wakes a
/// worker when a job comes in.
///
/// A channel would not do: the regions have to pass the terrain that has
/// waited longer, and a save takes back what no worker has begun.
#[derive(Debug, Default)]
pub(crate) struct LandQueue {
  /// The jobs that wait.
  lanes: Mutex<LandLanes>,
  /// Rung for each job that comes in, and for all when the queue closes.
  bell: Condvar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandQueue {
  /// Adds `job` and wakes a worker that waits.
  pub(crate) fn push(&self, job: LandJob) {
    self.open().push(job);
    self.bell.notify_one();
  }

  /// The next job, for a worker. Waits until there is one, and returns
  /// `None` once the queue is closed.
  pub(crate) fn take(&self) -> Option<LandJob> {
    let mut lanes = self.open();
    loop {
      if lanes.is_closed() {
        return None;
      }
      if let Some(job) = lanes.pop() {
        return Some(job);
      }
      lanes = self.bell.wait(lanes).expect(NO_PANIC_INSIDE);
    }
  }

  /// Takes back the regions that no worker has begun, in order.
  pub(crate) fn take_regions(&self) -> Vec<ChunkRegion> {
    self.open().take_regions()
  }

  /// Sends every worker home once its running job is done. What still
  /// waits is dropped.
  pub(crate) fn close(&self) {
    self.open().close();
    self.bell.notify_all();
  }

  /// The lanes, locked.
  fn open(&self) -> MutexGuard<'_, LandLanes> {
    self.lanes.lock().expect(NO_PANIC_INSIDE)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::ChunkPos;
  use std::sync::Arc;
  use std::thread;

  #[test]
  fn r584_a_worker_that_waits_is_woken_by_a_job_and_by_the_end() {
    let queue = Arc::new(LandQueue::default());
    let worker = {
      let queue = Arc::clone(&queue);
      thread::spawn(move || {
        let mut seen = Vec::new();
        while let Some(LandJob::Terrain(pos)) = queue.take() {
          queue.close();
          seen.push(pos);
        }
        seen
      })
    };
    let first = ChunkPos::new(3, 4);
    queue.push(LandJob::Terrain(first));
    // The worker closes the queue at its first job, so it ends whether or
    // not it was waiting when the job came in.
    assert_eq!(worker.join().expect("the worker ends"), vec![first]);
    queue.push(LandJob::Terrain(ChunkPos::new(5, 6)));
    assert!(queue.take().is_none(), "a closed queue gives nothing out");
  }
}
