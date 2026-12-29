//! ClipDecoder: the thread that decodes the clips of the sound folder, so
//! that no tick waits for one (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use crate::audio_error::AudioError;
use crate::step_pack::decode_clip;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A clip file and its samples, mono at `SAMPLE_RATE_HZ`, or why it has
/// none.
pub(crate) type Decoded = (PathBuf, Result<Arc<[f32]>, AudioError>);

/// The thread that decodes clip files, one after the other in the order in
/// which they are asked for. It ends with this handle, after the clip that
/// it is at.
pub(crate) struct ClipDecoder {
  /// The files to decode.
  orders: Sender<PathBuf>,
  /// The files that are done.
  done: Receiver<Decoded>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ClipDecoder {
  /// Starts the thread, which waits for files.
  ///
  /// # Panics
  ///
  /// When the thread cannot start.
  pub(crate) fn start() -> ClipDecoder {
    let (orders, files) = mpsc::channel::<PathBuf>();
    let (tell, done) = mpsc::channel::<Decoded>();
    let work = move || {
      for file in files {
        let samples = clip_samples(&file);
        if tell.send((file, samples)).is_err() {
          return;
        }
      }
    };
    thread::Builder::new()
      .name("sound clips".to_string())
      .spawn(work)
      .expect("the thread that decodes the clips starts");
    ClipDecoder { orders, done }
  }

  /// Has `file` decoded.
  ///
  /// A thread that has panicked takes no more files, and what it had not
  /// decoded stays silent. That is no reason to end the game, and the panic
  /// has told of itself on standard error.
  pub(crate) fn order(&self, file: PathBuf) {
    let _ = self.orders.send(file);
  }

  /// The next file that is done, or `None` when none is.
  pub(crate) fn take(&self) -> Option<Decoded> {
    self.done.try_recv().ok()
  }
}

/// The samples of the clip file `file`, decoded now.
///
/// # Errors
///
/// `AudioError::Clip` when it cannot be read or decoded, or lasts longer
/// than one clip may.
pub(crate) fn clip_samples(file: &Path) -> Result<Arc<[f32]>, AudioError> {
  match decode_clip(file) {
    Ok(samples) => Ok(Arc::from(samples)),
    Err(AudioError::StepPack { path, reason }) => {
      Err(AudioError::Clip { path, reason })
    }
    Err(other) => Err(other),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use super::*;

  #[test]
  fn r608_files_are_decoded_in_turn_and_a_bad_one_says_why() {
    let folder =
      Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds");
    let good = folder.join("random/pop.ogg");
    let missing = folder.join("no/such/clip.ogg");
    let decoder = ClipDecoder::start();
    for file in [&missing, &good] {
      decoder.order(file.clone());
    }
    let next = || {
      let wait = Duration::from_secs(60);
      decoder.done.recv_timeout(wait).expect("the thread works")
    };
    let (file, samples) = next();
    assert_eq!(file, missing);
    match samples {
      Err(AudioError::Clip { path, .. }) => assert_eq!(path, missing),
      other => panic!("there is no such file, got {other:?}"),
    }
    let (file, samples) = next();
    assert_eq!(file, good);
    let samples = samples.expect("the clip decodes");
    let same = decode_clip(&good).expect("the clip decodes");
    assert_eq!(samples[..], same[..]);
    assert!(decoder.take().is_none());
  }
}
