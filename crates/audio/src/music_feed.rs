//! MusicFeed: the thread that decodes a track while it plays
//! (docs/dragon_design.md, 10.2; architecture R647).
//!
//! A track is far too long to be decoded as a whole as the clips are: that
//! of the fall would take 106 MB. So each track that plays has a thread of
//! its own, which keeps its `MusicTank` full and sleeps most of the time.
//! What it costs, by estimate and not measured: less than 1 percent of a
//! core.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::music_file::MusicFile;
use crate::music_piece::MusicPiece;
use crate::music_reel::MusicReel;
use crate::music_tank::MusicTank;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The frames that a track that goes round is mixed over its own beginning
/// for: half a second (APPROX, R647).
pub(crate) const FOLD_FRAMES: usize = SAMPLE_RATE_HZ as usize / 2;

/// The frames that are decoded in one go (APPROX, R647).
const BATCH: usize = 4096;

/// How long the thread sleeps when the tank is full. A full one lasts for
/// 1.5 seconds, and for half of that at the highest pitch (APPROX, R647).
const REST: Duration = Duration::from_millis(100);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The work of the thread that decodes one track into its tank. It ends with
/// the last frame of the track, and when nobody takes frames any more.
pub(crate) struct MusicFeed {
  /// Where the track comes from.
  piece: MusicPiece,
  /// Whether it begins again when it is over.
  goes_round: bool,
  /// Where the frames go.
  tank: Arc<MusicTank>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicFeed {
  /// Starts the thread that fills `tank` with the track of `piece`, from
  /// its beginning.
  ///
  /// A piece that cannot be read or decoded, and a thread that does not
  /// start, are told on standard error, and the track is silent. That is no
  /// reason to end a fight.
  pub(crate) fn start(
    piece: &MusicPiece,
    goes_round: bool,
    tank: &Arc<MusicTank>,
  ) {
    let feed = MusicFeed {
      piece: piece.clone(),
      goes_round,
      tank: Arc::clone(tank),
    };
    let thread = thread::Builder::new().name("music".to_string());
    if let Err(error) = thread.spawn(move || feed.run()) {
      eprintln!("haiku_craft: no music, its thread did not start: {error}");
      tank.end();
    }
  }

  /// Decodes the track into the tank.
  fn run(&self) {
    let Some(first) = self.open() else {
      self.tank.end();
      return;
    };
    self.tank.set_rate(first.rate());
    let again = self.goes_round.then_some(|| self.open());
    self.pour(MusicReel::new(first, again, FOLD_FRAMES));
  }

  /// The track from its beginning, or `None` when it does not open, which
  /// is told on standard error.
  fn open(&self) -> Option<MusicFile> {
    match self.piece.open() {
      Ok(file) => Some(file),
      Err(error) => {
        eprintln!("haiku_craft: {error}");
        None
      }
    }
  }

  /// Keeps the tank full of `frames` until the last one is in, or until
  /// nobody takes them any more. That the track ran out of them is told once
  /// on standard error.
  fn pour(&self, mut frames: impl Iterator<Item = [f32; 2]>) {
    let tank = &self.tank;
    let mut told = false;
    let mut batch: Vec<[f32; 2]> = Vec::with_capacity(BATCH);
    while !tank.is_closed() {
      if !told && tank.ran_dry() {
        told = true;
        let name = self.piece.name();
        eprintln!("haiku_craft: the music {name} was decoded too late");
      }
      if tank.room() < BATCH {
        thread::sleep(REST);
        continue;
      }
      batch.clear();
      batch.extend(frames.by_ref().take(BATCH));
      tank.put(&batch);
      if batch.len() < BATCH {
        tank.end();
        return;
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::time::Instant;

  use super::*;
  use crate::sound_clip::SoundClip;

  /// A piece whose file is not there.
  fn missing() -> MusicPiece {
    MusicPiece::Listed(SoundClip {
      path: PathBuf::from("no/such/track.ogg"),
      volume: 1.0,
      attenuation: 16.0,
    })
  }

  /// A feed of `tank` whose file is not looked at.
  fn feed(tank: &Arc<MusicTank>) -> MusicFeed {
    MusicFeed {
      piece: missing(),
      goes_round: false,
      tank: Arc::clone(tank),
    }
  }

  /// Waits until `done`, but not for ever.
  fn wait_for(done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
      assert!(started.elapsed() < Duration::from_secs(60), "it hangs");
      thread::sleep(Duration::from_millis(1));
    }
  }

  #[test]
  fn r647_the_feed_keeps_the_tank_full_up_to_the_last_frame() {
    let tank = Arc::new(MusicTank::new(MusicTank::FRAMES));
    let count = MusicTank::FRAMES + 3 * BATCH + 7;
    let frames = (0..count).map(|at| [at as f32, 0.0]);
    let work = feed(&tank);
    let thread = thread::spawn(move || work.pour(frames));
    wait_for(|| tank.held() == MusicTank::FRAMES);
    assert!(!tank.is_ended());
    let mut read = 0;
    wait_for_frames(&tank, |frame| {
      assert_eq!(frame[0], read as f32);
      read += 1;
    });
    assert_eq!(read, count);
    thread.join().expect("the thread ends with the last frame");
  }

  /// Hands every frame of `tank` to `hear` until the last one.
  fn wait_for_frames(tank: &MusicTank, mut hear: impl FnMut([f32; 2])) {
    let started = Instant::now();
    loop {
      let ended = tank.is_ended();
      match tank.take() {
        Some(frame) => hear(frame),
        None if ended => return,
        None => {
          assert!(started.elapsed() < Duration::from_secs(60), "it hangs");
          thread::sleep(Duration::from_millis(1));
        }
      }
    }
  }

  #[test]
  fn r647_the_feed_ends_when_nobody_listens_any_more() {
    let tank = Arc::new(MusicTank::new(MusicTank::FRAMES));
    let work = feed(&tank);
    let endless = std::iter::repeat([0.5_f32, 0.5]);
    let thread = thread::spawn(move || work.pour(endless));
    wait_for(|| tank.room() < BATCH);
    tank.close();
    thread.join().expect("the thread ends");
    assert!(!tank.is_ended(), "the track itself was not over");
  }

  #[test]
  fn r647_a_track_without_its_file_ends_at_once() {
    for goes_round in [false, true] {
      let tank = Arc::new(MusicTank::new(MusicTank::FRAMES));
      MusicFeed::start(&missing(), goes_round, &tank);
      wait_for(|| tank.is_ended());
      assert_eq!(tank.held(), 0);
    }
  }
}
