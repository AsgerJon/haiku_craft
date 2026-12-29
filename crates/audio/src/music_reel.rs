//! MusicReel: the frames of a track in turn, also of one that goes round
//! (docs/dragon_design.md, 10.2; architecture R647).
//!
//! A track that goes round has no end: the last half second of a round is
//! mixed over the first of the next one, so nobody hears a cut. To know the
//! last frames when they come, the reel reads so many ahead.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;
use std::iter::Fuse;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The frames of a track in turn, a left and a right sample each. `I` gives
/// those of one round, and `F` opens the track at its beginning once more.
pub(crate) struct MusicReel<I, F> {
  /// The frames of this round.
  frames: Fuse<I>,
  /// Opens the next round, or gives `None` when that cannot be done. It is
  /// `None` itself for a track that does not go round.
  again: Option<F>,
  /// How many frames of a round are mixed over the beginning of the next.
  fold: usize,
  /// The frames that were read and not given yet, `fold` of them between
  /// two calls. None for a track that does not go round.
  ahead: VecDeque<[f32; 2]>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<I, F> MusicReel<I, F>
where
  I: Iterator<Item = [f32; 2]>,
  F: FnMut() -> Option<I>,
{
  /// The reel of a track that begins with `frames`. With `again` it goes
  /// round, and `fold` frames of each round are mixed over the next one.
  pub(crate) fn new(
    frames: I,
    again: Option<F>,
    fold: usize,
  ) -> MusicReel<I, F> {
    MusicReel {
      frames: frames.fuse(),
      again,
      fold,
      ahead: VecDeque::new(),
    }
  }

  /// Mixes what is left of the round before over the beginning of this one.
  ///
  /// APPROX (R647): the old one falls with the cosine of a quarter turn and
  /// the new one rises with its sine, which keeps the loudness of two pieces
  /// that have nothing to do with each other.
  fn mix_over(&mut self) {
    let parts = self.ahead.len() as f32 + 1.0;
    for (place, old) in self.ahead.iter_mut().enumerate() {
      let Some(new) = self.frames.next() else {
        return;
      };
      let turn = (place as f32 + 1.0) / parts * FRAC_PI_2;
      let (rise, fall) = turn.sin_cos();
      old[0] = old[0] * fall + new[0] * rise;
      old[1] = old[1] * fall + new[1] * rise;
    }
  }
}

impl<I, F> Iterator for MusicReel<I, F>
where
  I: Iterator<Item = [f32; 2]>,
  F: FnMut() -> Option<I>,
{
  type Item = [f32; 2];

  /// The next frame, or `None` at the end of a track that does not go round
  /// or that cannot be opened again.
  fn next(&mut self) -> Option<[f32; 2]> {
    while self.again.is_some() && self.ahead.len() <= self.fold {
      if let Some(frame) = self.frames.next() {
        self.ahead.push_back(frame);
        continue;
      }
      match self.again.as_mut().and_then(|again| again()) {
        Some(frames) => {
          self.frames = frames.fuse();
          self.mix_over();
        }
        None => self.again = None,
      }
      break;
    }
    self.ahead.pop_front().or_else(|| self.frames.next())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The frames of the track of these tests.
  const LENGTH: usize = 1000;

  /// The frames that its rounds are mixed over.
  const FOLD: usize = 100;

  /// Opens a round once more, for a track that never asks for it.
  type Again = fn() -> Option<std::vec::IntoIter<[f32; 2]>>;

  /// One round of a track: two tones, one in each ear, which are not at the
  /// same place at its end as at its beginning.
  fn round() -> impl Iterator<Item = [f32; 2]> {
    (0..LENGTH).map(|at| {
      let at = at as f32;
      [(at * 0.05).sin(), (at * 0.083).cos() * 0.5]
    })
  }

  /// The largest step between two frames that follow each other.
  fn largest_step(frames: &[[f32; 2]]) -> f32 {
    let steps = frames.windows(2).map(|pair| {
      let step = |ear: usize| (pair[1][ear] - pair[0][ear]).abs();
      step(0).max(step(1))
    });
    steps.fold(0.0, f32::max)
  }

  #[test]
  fn r647_a_track_that_is_told_once_is_given_as_it_is() {
    let once: Option<Again> = None;
    let frames: Vec<[f32; 2]> = round().collect();
    let mut reel = MusicReel::new(frames.clone().into_iter(), once, FOLD);
    let all: Vec<[f32; 2]> = reel.by_ref().collect();
    assert_eq!(all, frames);
    assert_eq!(reel.next(), None, "the end stays the end");
  }

  #[test]
  fn r647_a_track_that_goes_round_is_mixed_over_its_own_beginning() {
    let own: Vec<[f32; 2]> = round().collect();
    let reel = MusicReel::new(round(), Some(|| Some(round())), FOLD);
    let two: Vec<[f32; 2]> = reel.take(2 * LENGTH).collect();
    assert_eq!(two.len(), 2 * LENGTH, "it has no end");
    let seam = LENGTH - FOLD;
    assert_eq!(two[..seam], own[..seam], "as it is up to the seam");
    // Behind the seam the second round goes on from where it was mixed in,
    // up to the next seam.
    assert_eq!(two[LENGTH..2 * seam], own[FOLD..LENGTH - FOLD]);
    // In the seam both are heard, the old one less and the new one more.
    let (first, last) = (two[seam], two[LENGTH - 1]);
    assert!((first[0] - own[seam][0]).abs() < 0.05, "{first:?}");
    assert!((last[0] - own[FOLD - 1][0]).abs() < 0.05, "{last:?}");
    // The tones may meet and be louder by the root of two for a moment, so
    // that much is allowed, and a cut would be far more.
    let cut = (own[0][1] - own[LENGTH - 1][1]).abs();
    let step = largest_step(&two);
    assert!(step < 1.5 * largest_step(&own), "{step}");
    assert!(cut > 3.0 * step, "a plain cut has a step of {cut}");
  }

  #[test]
  fn r647_a_track_that_cannot_be_opened_again_is_played_to_its_end() {
    let mut asked = 0;
    let again = || {
      asked += 1;
      None
    };
    let own: Vec<[f32; 2]> = round().collect();
    let reel = MusicReel::new(own.clone().into_iter(), Some(again), FOLD);
    let all: Vec<[f32; 2]> = reel.collect();
    assert_eq!(all, own, "nothing is lost");
    assert_eq!(asked, 1);
  }

  #[test]
  fn r647_a_track_without_a_frame_ends_and_does_not_hang() {
    let none = || std::iter::empty::<[f32; 2]>();
    let mut reel = MusicReel::new(none(), Some(|| Some(none())), FOLD);
    assert_eq!(reel.next(), None);
  }
}
