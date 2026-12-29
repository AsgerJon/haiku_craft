//! TotemKeyframe: where the picture of a totem animation is at one point
//! in time, and the way between two of them (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::TotemEasing;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the picture of a totem animation is at one point in time (the
/// README, "Keyframes").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TotemKeyframe {
  /// The point in time: 0 is the start of the animation and 1 its end.
  pub time: f32,
  /// The centre as a share of the width of the screen, from the left.
  pub x: f32,
  /// The centre as a share of the height of the screen, from the top.
  pub y: f32,
  /// A shift of the centre to the right, in pixels of the window.
  pub offset_x: f32,
  /// A shift of the centre down, in pixels of the window.
  pub offset_y: f32,
  /// The height of the picture as a share of the height of the screen.
  pub size: f32,
  /// The turn of the picture, in degrees clockwise.
  pub rotation: f32,
  /// The opacity, from 0 to 1.
  pub alpha: f32,
  /// Whether the picture is mirrored from left to right. It holds until
  /// the next keyframe.
  pub flip: bool,
  /// The shape of the way that arrives here.
  pub easing: TotemEasing,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemKeyframe {
  /// What the first keyframe has where its file says nothing: the centre
  /// of the screen with no shift, half as high as the screen, and fully
  /// opaque. APPROX: the README names no time, turn, mirroring or easing
  /// for it, so it stands at the start, upright, not mirrored, and with
  /// the first easing of the list.
  pub const FIRST: TotemKeyframe = TotemKeyframe {
    time: 0.0,
    x: 0.5,
    y: 0.5,
    offset_x: 0.0,
    offset_y: 0.0,
    size: 0.5,
    rotation: 0.0,
    alpha: 1.0,
    flip: false,
    easing: TotemEasing::Linear,
  };

  /// Where the picture is at `time` on the way through `path`, whose
  /// times do not decrease. Before the first keyframe it stands at the
  /// first, and after the last one at the last. Of several keyframes at
  /// the same time the last one counts from that time on.
  ///
  /// # Panics
  ///
  /// When `path` is empty.
  pub fn at(path: &[TotemKeyframe], time: f32) -> TotemKeyframe {
    let first = path.first().expect("a path has a keyframe");
    let Some(index) = path.iter().rposition(|k| k.time <= time) else {
      return *first;
    };
    match path.get(index + 1) {
      Some(next) => path[index].toward(next, time),
      None => path[index],
    }
  }

  /// The place at `time` between this keyframe and `next`, which is later
  /// than `time`.
  fn toward(&self, next: &TotemKeyframe, time: f32) -> TotemKeyframe {
    let part = (time - self.time) / (next.time - self.time);
    let done = next.easing.apply(part);
    let mix = |from: f32, to: f32| from + (to - from) * done;
    TotemKeyframe {
      time,
      x: mix(self.x, next.x),
      y: mix(self.y, next.y),
      offset_x: mix(self.offset_x, next.offset_x),
      offset_y: mix(self.offset_y, next.offset_y),
      size: mix(self.size, next.size),
      rotation: mix(self.rotation, next.rotation),
      alpha: mix(self.alpha, next.alpha),
      flip: self.flip,
      easing: next.easing,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A keyframe at `time` with its centre at `x` and the defaults.
  fn key(time: f32, x: f32) -> TotemKeyframe {
    TotemKeyframe {
      time,
      x,
      ..TotemKeyframe::FIRST
    }
  }

  #[test]
  fn r580_one_keyframe_holds_the_picture_still() {
    let path = [key(0.25, 0.3)];
    for time in [0.0, 0.25, 0.7, 1.0] {
      assert_eq!(TotemKeyframe::at(&path, time), path[0], "{time}");
    }
  }

  #[test]
  fn r580_the_picture_glides_between_two_keyframes() {
    let mut end = key(1.0, 1.0);
    end.alpha = 0.0;
    end.rotation = 90.0;
    end.offset_y = 8.0;
    let at = TotemKeyframe::at(&[key(0.5, 0.0), end], 0.75);
    assert_eq!((at.x, at.alpha), (0.5, 0.5));
    assert_eq!((at.rotation, at.offset_y), (45.0, 4.0));
    let before = TotemKeyframe::at(&[key(0.5, 0.0), end], 0.1);
    assert_eq!(before.x, 0.0, "it waits at the first keyframe");
  }

  #[test]
  fn r580_the_easing_is_that_of_the_keyframe_it_arrives_at() {
    let mut slow = key(0.0, 0.0);
    slow.easing = TotemEasing::Step;
    let mut end = key(1.0, 1.0);
    end.easing = TotemEasing::EaseIn;
    assert_eq!(TotemKeyframe::at(&[slow, end], 0.5).x, 0.25);
    end.easing = TotemEasing::Step;
    assert_eq!(TotemKeyframe::at(&[slow, end], 0.9).x, 0.0);
    assert_eq!(TotemKeyframe::at(&[slow, end], 1.0).x, 1.0);
  }

  #[test]
  fn r580_the_mirroring_holds_until_the_next_keyframe() {
    let mut mirrored = key(0.0, 0.0);
    mirrored.flip = true;
    let path = [mirrored, key(0.5, 1.0), key(1.0, 1.0)];
    assert!(TotemKeyframe::at(&path, 0.49).flip);
    assert!(!TotemKeyframe::at(&path, 0.5).flip);
  }

  #[test]
  fn r580_two_keyframes_at_one_time_are_a_jump() {
    let path = [key(0.0, 0.0), key(0.5, 0.0), key(0.5, 1.0), key(1.0, 1.0)];
    assert_eq!(TotemKeyframe::at(&path, 0.49).x, 0.0);
    assert_eq!(TotemKeyframe::at(&path, 0.5).x, 1.0);
  }
}
