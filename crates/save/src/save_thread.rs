//! SaveThread: the main thread's end of the save thread (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::any::Any;
use std::sync::mpsc::{
  channel, Receiver, RecvTimeoutError, Sender, TryRecvError,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::save_job::SaveJob;
use crate::save_reply::SaveReply;
use crate::save_worker::SaveWorker;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The thread that encodes and writes a world, with the jobs sent to it
/// and the answers that came back (R585).
///
/// Every job has a number, one higher than the one before. A panic of the
/// thread is a panic of the next call here, with the same message. When
/// this is dropped, the thread finishes the jobs it was sent, and the drop
/// waits for that.
#[derive(Debug)]
pub(crate) struct SaveThread {
  /// Where the jobs go, until the thread is told to stop.
  jobs: Option<Sender<(u64, SaveJob)>>,
  /// The answers, in the order of the jobs.
  replies: Receiver<SaveReply>,
  /// The thread, until it was joined.
  handle: Option<JoinHandle<()>>,
  /// The number of the last job sent.
  sent: u64,
  /// The number of the last job that is over.
  over: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SaveThread {
  /// Starts the thread of `worker`.
  ///
  /// # Panics
  ///
  /// When the thread cannot start.
  pub(crate) fn start(worker: SaveWorker) -> SaveThread {
    let (job_tx, job_rx) = channel::<(u64, SaveJob)>();
    let (reply_tx, reply_rx) = channel::<SaveReply>();
    let handle = thread::Builder::new()
      .name("save".to_owned())
      .spawn(move || worker.run(&job_rx, &reply_tx))
      .expect("the save thread starts");
    SaveThread {
      jobs: Some(job_tx),
      replies: reply_rx,
      handle: Some(handle),
      sent: 0,
      over: 0,
    }
  }

  /// Sends `job` and returns its number.
  ///
  /// # Panics
  ///
  /// With the message of the thread, when it panicked.
  pub(crate) fn send(&mut self, job: SaveJob) -> u64 {
    self.sent += 1;
    let jobs = self.jobs.as_ref().expect("the save thread takes jobs");
    if jobs.send((self.sent, job)).is_err() {
      self.fail();
    }
    self.sent
  }

  /// The number of jobs that are not over yet.
  pub(crate) fn backlog(&self) -> usize {
    usize::try_from(self.sent - self.over).expect("a backlog fits a usize")
  }

  /// The next answer, if one is there.
  ///
  /// # Panics
  ///
  /// With the message of the thread, when it panicked.
  pub(crate) fn try_reply(&mut self) -> Option<SaveReply> {
    match self.replies.try_recv() {
      Ok(reply) => Some(self.count(reply)),
      Err(TryRecvError::Empty) => None,
      Err(TryRecvError::Disconnected) => self.fail(),
    }
  }

  /// Waits for the next answer. The caller sees to it that one is due.
  ///
  /// # Panics
  ///
  /// With the message of the thread, when it panicked.
  pub(crate) fn wait_reply(&mut self) -> SaveReply {
    match self.replies.recv() {
      Ok(reply) => self.count(reply),
      Err(_) => self.fail(),
    }
  }

  /// Ends the thread once its jobs are done, and waits for that.
  ///
  /// # Panics
  ///
  /// With the message of the thread, when it panicked.
  pub(crate) fn stop(mut self) {
    self.jobs = None;
    let handle = self.handle.take().expect("the save thread is running");
    if let Err(cause) = handle.join() {
      panic!("the save thread panicked: {}", message_of(cause.as_ref()));
    }
  }

  /// Waits for the next answer, but for no longer than `limit`.
  ///
  /// # Panics
  ///
  /// With the message of the thread, when it panicked.
  pub(crate) fn reply_within(
    &mut self,
    limit: Duration,
  ) -> Option<SaveReply> {
    match self.replies.recv_timeout(limit) {
      Ok(reply) => Some(self.count(reply)),
      Err(RecvTimeoutError::Timeout) => None,
      Err(RecvTimeoutError::Disconnected) => self.fail(),
    }
  }

  /// Notes that the job of `reply` is over, and gives the reply back. A
  /// refused job ends all that were sent after it, which the thread passes
  /// over.
  fn count(&mut self, reply: SaveReply) -> SaveReply {
    self.over = if reply.result.is_ok() {
      reply.job
    } else {
      self.sent
    };
    reply
  }

  /// Panics with the message of the thread, which has stopped before it
  /// was told to.
  fn fail(&mut self) -> ! {
    let handle = self.handle.take().expect("the save thread was running");
    match handle.join() {
      Err(cause) => {
        panic!("the save thread panicked: {}", message_of(cause.as_ref()))
      }
      Ok(()) => panic!("the save thread stopped before the save closed"),
    }
  }
}

impl Drop for SaveThread {
  fn drop(&mut self) {
    self.jobs = None;
    let Some(handle) = self.handle.take() else {
      return;
    };
    if handle.join().is_err() {
      // Its own message is on stderr. A second panic here could meet one
      // that is under way.
      eprintln!("haiku_craft: the save thread had panicked");
    }
  }
}

/// The text of the panic `cause`.
fn message_of(cause: &(dyn Any + Send)) -> &str {
  if let Some(text) = cause.downcast_ref::<&'static str>() {
    return text;
  }
  match cause.downcast_ref::<String>() {
    Some(text) => text,
    None => "with no message",
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
