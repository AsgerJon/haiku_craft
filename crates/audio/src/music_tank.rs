//! MusicTank: the frames of a track between the thread that decodes them
//! and the audio thread (docs/dragon_design.md, 10.2; architecture R647).
//!
//! It is a ring of cells with one writer, a `MusicFeed`, and one reader, a
//! `MusicSource`. Each counts the frames that it has moved, and tells the
//! other with a store that is ordered after its cells (Release), which the
//! other loads before it touches them (Acquire). So nobody waits, no lock is
//! taken and no unsafe code is needed: a cell is the bits of a sample in an
//! `AtomicU32`. A second writer or reader would lose frames or hear some
//! twice, and do no other harm.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The frames of a track that are decoded and not heard yet: a left and a
/// right sample each.
#[derive(Debug)]
pub(crate) struct MusicTank {
  /// The bits of the samples, the left and the right one of each frame side
  /// by side.
  cells: Vec<AtomicU32>,
  /// How many frames were put in, counted by the writer. It wraps.
  put: AtomicUsize,
  /// How many frames were taken out, counted by the reader. It wraps.
  taken: AtomicUsize,
  /// The frames that the file has for a second.
  rate: AtomicU32,
  /// Whether the last frame of the track is in.
  ended: AtomicBool,
  /// Whether nobody takes frames any more.
  closed: AtomicBool,
  /// Whether the reader had to wait for frames while the track played.
  dry: AtomicBool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicTank {
  /// The frames that the tank of a track has room for: 1.5 seconds and 0.5
  /// MB (APPROX, R647).
  pub(crate) const FRAMES: usize = 65_536;

  /// An empty tank with room for `frames` frames.
  ///
  /// # Panics
  ///
  /// When `frames` is no power of two: the counts wrap, and the place of a
  /// frame must not jump then.
  pub(crate) fn new(frames: usize) -> MusicTank {
    assert!(frames.is_power_of_two(), "a tank with room for {frames}");
    MusicTank {
      cells: (0..2 * frames).map(|_| AtomicU32::new(0)).collect(),
      put: AtomicUsize::new(0),
      taken: AtomicUsize::new(0),
      rate: AtomicU32::new(SAMPLE_RATE_HZ),
      ended: AtomicBool::new(false),
      closed: AtomicBool::new(false),
      dry: AtomicBool::new(false),
    }
  }

  /// How many frames wait in the tank. The writer may see some too many and
  /// the reader some too few, never the other way round.
  pub(crate) fn held(&self) -> usize {
    let put = self.put.load(Ordering::Acquire);
    put.wrapping_sub(self.taken.load(Ordering::Acquire))
  }

  /// How many frames there is room for.
  pub(crate) fn room(&self) -> usize {
    self.cells.len() / 2 - self.held()
  }

  /// Puts in the first of `frames`, as many as there is room for, and
  /// returns how many these are. For the writer alone.
  pub(crate) fn put(&self, frames: &[[f32; 2]]) -> usize {
    let fitting = self.room().min(frames.len());
    let first = self.put.load(Ordering::Relaxed);
    for (on, [left, right]) in frames[..fitting].iter().enumerate() {
      let place = self.place(first.wrapping_add(on));
      self.cells[place].store(left.to_bits(), Ordering::Relaxed);
      self.cells[place + 1].store(right.to_bits(), Ordering::Relaxed);
    }
    let put = first.wrapping_add(fitting);
    self.put.store(put, Ordering::Release);
    fitting
  }

  /// Takes out the frame that has waited longest, or gives `None` when the
  /// tank is empty. For the reader alone.
  pub(crate) fn take(&self) -> Option<[f32; 2]> {
    if self.held() == 0 {
      return None;
    }
    let taken = self.taken.load(Ordering::Relaxed);
    let place = self.place(taken);
    let sample = |cell: usize| {
      f32::from_bits(self.cells[cell].load(Ordering::Relaxed))
    };
    let frame = [sample(place), sample(place + 1)];
    let taken = taken.wrapping_add(1);
    self.taken.store(taken, Ordering::Release);
    Some(frame)
  }

  /// The cell of the left sample of the frame with the number `count`.
  fn place(&self, count: usize) -> usize {
    2 * (count % (self.cells.len() / 2))
  }

  /// Tells how many frames of the track a second has. The writer does it
  /// before its first frame.
  pub(crate) fn set_rate(&self, hertz: u32) {
    self.rate.store(hertz, Ordering::Relaxed);
  }

  /// How many frames of the track a second has.
  pub(crate) fn rate(&self) -> u32 {
    self.rate.load(Ordering::Relaxed)
  }

  /// Tells that no more frames come. For the writer alone.
  pub(crate) fn end(&self) {
    self.ended.store(true, Ordering::Release);
  }

  /// Whether no more frames come. A reader that asks this first and finds
  /// the tank empty after it has had all of them.
  pub(crate) fn is_ended(&self) -> bool {
    self.ended.load(Ordering::Acquire)
  }

  /// Tells that nobody takes frames any more.
  pub(crate) fn close(&self) {
    self.closed.store(true, Ordering::Relaxed);
  }

  /// Whether nobody takes frames any more.
  pub(crate) fn is_closed(&self) -> bool {
    self.closed.load(Ordering::Relaxed)
  }

  /// Tells that the track fell silent for want of frames.
  pub(crate) fn tell_dry(&self) {
    self.dry.store(true, Ordering::Relaxed);
  }

  /// Whether the track has fallen silent for want of frames.
  pub(crate) fn ran_dry(&self) -> bool {
    self.dry.load(Ordering::Relaxed)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::thread;

  use super::*;

  /// The frame with the number `count` of a track that tells its frames
  /// apart, and its left from its right. It is exact in f32.
  fn frame(count: u32) -> [f32; 2] {
    [count as f32, -(count as f32)]
  }

  #[test]
  fn r647_a_tank_takes_what_it_has_room_for_and_gives_it_back() {
    let tank = MusicTank::new(8);
    assert_eq!((tank.held(), tank.room()), (0, 8));
    assert_eq!(tank.take(), None);
    let frames: Vec<[f32; 2]> = (0..12).map(frame).collect();
    assert_eq!(tank.put(&frames), 8, "it is full");
    assert_eq!(tank.put(&frames[8..]), 0);
    for count in 0..5 {
      assert_eq!(tank.take(), Some(frame(count)));
    }
    assert_eq!((tank.held(), tank.room()), (3, 5));
    // It goes over the end of the cells.
    assert_eq!(tank.put(&frames[8..]), 4);
    for count in 5..12 {
      assert_eq!(tank.take(), Some(frame(count)));
    }
    assert_eq!(tank.take(), None);
    assert!(!tank.is_ended() && !tank.is_closed() && !tank.ran_dry());
  }

  #[test]
  fn r647_the_counts_of_a_tank_may_wrap() {
    let tank = MusicTank::new(4);
    let late = usize::MAX - 1;
    tank.put.store(late, Ordering::Relaxed);
    tank.taken.store(late, Ordering::Relaxed);
    let frames: Vec<[f32; 2]> = (0..4).map(frame).collect();
    assert_eq!(tank.put(&frames), 4);
    assert_eq!((tank.held(), tank.room()), (4, 0));
    for wanted in frames {
      assert_eq!(tank.take(), Some(wanted));
    }
    assert_eq!((tank.held(), tank.room()), (0, 4));
  }

  #[test]
  fn r647_every_frame_comes_in_order_to_a_slow_and_to_a_fast_reader() {
    const COUNT: u32 = 200_000;
    let all: Vec<[f32; 2]> = (0..COUNT).map(frame).collect();
    for slow_reader in [true, false] {
      let tank = MusicTank::new(1024);
      let (mut read, mut wrong) = (0_u32, 0_u32);
      thread::scope(|scope| {
        scope.spawn(|| {
          let mut rest = &all[..];
          while !rest.is_empty() {
            let put = tank.put(&rest[..rest.len().min(300)]);
            rest = &rest[put..];
            if put == 0 || !slow_reader {
              thread::yield_now();
            }
          }
          tank.end();
        });
        loop {
          let ended = tank.is_ended();
          match tank.take() {
            Some(got) => {
              // Counted and not asserted: the writer waits for the reader.
              wrong += u32::from(got != frame(read));
              read += 1;
              if slow_reader && read.is_multiple_of(64) {
                thread::yield_now();
              }
            }
            None if ended => break,
            None => thread::yield_now(),
          }
        }
      });
      assert_eq!((read, wrong), (COUNT, 0), "slow: {slow_reader}");
    }
  }
}
