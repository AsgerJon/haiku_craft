//! MovingTile: a tile whose picture changes with time, such as water, lava
//! and fire, from a strip of frames in a resource pack (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use serde_json::Value;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Game ticks in one second, the unit of a frame time (L5907).
const TICKS_PER_SECOND: f64 = 20.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The frames of one moving tile and the order they are shown in.
///
/// The sheet holds the first frame until the first change. The tiles of
/// the strip are known by the block file they were read from
/// (`TexturePack::moving_of`), not by their texels (R564).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MovingTile {
  /// The texels of each frame, from the top of the strip.
  frames: Vec<Vec<u32>>,
  /// The frames in showing order, each with the tick at which it ends,
  /// counted from the start of a round. The ticks are summed in 64 bits:
  /// one frame time may be as long as `u32::MAX` ticks, so a round of a
  /// few frames passes 32 bits (R564).
  order: Vec<(usize, u64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MovingTile {
  /// The moving tile of `frames`, shown as the pack's animation file
  /// `meta` says: `animation.frametime` ticks for each frame (1 without
  /// it), in the order of `animation.frames` (top to bottom without it),
  /// where an entry is a frame number or an object with its own `time`.
  ///
  /// Returns None when `meta` describes no animation, or one that shows
  /// the first frame of the strip only, which the sheet holds already. An
  /// order of one frame other than the first is kept, so that the sheet
  /// comes to show the frame it names (R564). The blending that
  /// `interpolate` asks for is not done (gap, R556).
  ///
  /// # Errors
  ///
  /// The reason, when the file is not JSON, or names a frame the strip
  /// does not have, or a time of 0.
  pub(crate) fn from_meta(
    frames: Vec<Vec<u32>>,
    meta: &[u8],
  ) -> Result<Option<MovingTile>, String> {
    let meta: Value =
      serde_json::from_slice(meta).map_err(|err| err.to_string())?;
    let Some(animation) = meta.get("animation") else {
      return Ok(None);
    };
    if frames.len() < 2 {
      return Ok(None);
    }
    let usual = match animation.get("frametime") {
      Some(time) => ticks_of(time)?,
      None => 1,
    };
    let mut order = Vec::new();
    // No list held in memory has the 2^32 entries that it takes to pass
    // 64 bits with times of at most `u32::MAX`.
    let mut end = 0_u64;
    match animation.get("frames").and_then(Value::as_array) {
      Some(entries) => {
        for entry in entries {
          let index = entry.get("index").unwrap_or(entry);
          let index = index
            .as_u64()
            .and_then(|i| usize::try_from(i).ok())
            .filter(|i| *i < frames.len())
            .ok_or_else(|| format!("{entry} is no frame of the strip"))?;
          end += u64::from(match entry.get("time") {
            Some(time) => ticks_of(time)?,
            None => usual,
          });
          order.push((index, end));
        }
      }
      None => {
        for index in 0..frames.len() {
          end += u64::from(usual);
          order.push((index, end));
        }
      }
    }
    // The sheet holds the first frame of the strip, so only an order that
    // shows another frame needs a tile. An empty order shows none.
    if order.iter().all(|(index, _)| *index == 0) {
      return Ok(None);
    }
    Ok(Some(MovingTile { frames, order }))
  }

  /// The frame that the sheet shows before the first change.
  pub(crate) fn first(&self) -> &[u32] {
    &self.frames[0]
  }

  /// The texels of frame `index`.
  pub(crate) fn frame(&self, index: usize) -> &[u32] {
    &self.frames[index]
  }

  /// The number of the frame shown at `seconds`.
  pub(crate) fn frame_at(&self, seconds: f64) -> usize {
    // A round is at least one tick long: `from_meta` keeps no empty
    // order, and every frame time is above 0 (`ticks_of`).
    let round = self.order[self.order.len() - 1].1;
    let tick = (seconds.max(0.0) * TICKS_PER_SECOND) as u64 % round;
    let shown = self.order.iter().find(|(_, end)| tick < *end);
    shown.expect("a tick of the round lies before its end").0
  }
}

/// The ticks that `time` of an animation file names.
///
/// # Errors
///
/// The reason, when it is not a whole number above 0.
fn ticks_of(time: &Value) -> Result<u32, String> {
  time
    .as_u64()
    .and_then(|t| u32::try_from(t).ok())
    .filter(|t| *t > 0)
    .ok_or_else(|| format!("{time} is no frame time"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn strip(count: u32) -> Vec<Vec<u32>> {
    (0..count).map(|i| vec![i; 4]).collect()
  }

  #[test]
  fn r556_frames_follow_the_order_and_time_of_the_file() {
    let meta = br#"{"animation": {"frametime": 2, "frames": [
      2, {"index": 0, "time": 5}, 1]}}"#;
    let tile = MovingTile::from_meta(strip(3), meta)
      .expect("the file reads")
      .expect("it moves");
    let at = |tick: u32| tile.frame_at((f64::from(tick) + 0.5) / 20.0);
    assert_eq!((0..2).map(at).collect::<Vec<_>>(), vec![2; 2]);
    assert_eq!((2..7).map(at).collect::<Vec<_>>(), vec![0; 5]);
    assert_eq!((7..9).map(at).collect::<Vec<_>>(), vec![1; 2]);
    assert_eq!(at(9), 2, "the round starts again");
  }

  #[test]
  fn r556_a_file_without_an_order_plays_the_strip_down() {
    let tile = MovingTile::from_meta(strip(3), br#"{"animation": {}}"#)
      .expect("the file reads")
      .expect("it moves");
    let shown: Vec<usize> = (0..4)
      .map(|t| tile.frame_at((f64::from(t) + 0.5) / 20.0))
      .collect();
    assert_eq!(shown, vec![0, 1, 2, 0]);
  }

  #[test]
  fn r556_a_file_about_something_else_moves_nothing() {
    let meta = br#"{"texture": {"mipmap_strategy": "cutout"}}"#;
    assert_eq!(MovingTile::from_meta(strip(3), meta), Ok(None));
  }

  #[test]
  fn r556_a_frame_outside_the_strip_is_refused() {
    let meta = br#"{"animation": {"frames": [0, 7]}}"#;
    assert!(MovingTile::from_meta(strip(3), meta).is_err());
  }

  #[test]
  fn r564_frame_times_that_pass_32_bits_are_summed() {
    // The longest time a file may name, on three frames: a round of
    // nearly 3 * 2^32 ticks.
    let meta = br#"{"animation": {"frametime": 4294967295}}"#;
    let tile = MovingTile::from_meta(strip(3), meta)
      .expect("the file reads")
      .expect("it moves");
    let long = f64::from(u32::MAX);
    let at = |tick: f64| tile.frame_at((tick + 0.5) / TICKS_PER_SECOND);
    assert_eq!(at(0.0), 0);
    assert_eq!(at(long - 1.0), 0);
    assert_eq!(at(long), 1);
    assert_eq!(at(2.0 * long), 2);
    assert_eq!(at(3.0 * long), 0, "the round starts again");
    // Four frames of 2^30 ticks make a round of 2^32 ticks, which is 0
    // in 32 bits and was a division by zero.
    let meta = br#"{"animation": {"frametime": 1073741824}}"#;
    let tile = MovingTile::from_meta(strip(4), meta)
      .expect("the file reads")
      .expect("it moves");
    assert_eq!(tile.frame_at(0.0), 0);
    assert_eq!(tile.frame_at(1_073_741_824.5 / TICKS_PER_SECOND), 1);
  }

  #[test]
  fn r564_an_order_of_one_frame_shows_that_frame() {
    let meta = br#"{"animation": {"frames": [2]}}"#;
    let tile = MovingTile::from_meta(strip(3), meta)
      .expect("the file reads")
      .expect("it shows another frame than the first");
    assert_eq!(tile.frame_at(0.0), 2);
    assert_eq!(tile.frame_at(9.0), 2);
    // The first frame alone, or no frame at all, moves nothing.
    let first = br#"{"animation": {"frames": [0]}}"#;
    assert_eq!(MovingTile::from_meta(strip(3), first), Ok(None));
    let twice = br#"{"animation": {"frames": [0, {"index": 0}]}}"#;
    assert_eq!(MovingTile::from_meta(strip(3), twice), Ok(None));
    let none = br#"{"animation": {"frames": []}}"#;
    assert_eq!(MovingTile::from_meta(strip(3), none), Ok(None));
  }
}
