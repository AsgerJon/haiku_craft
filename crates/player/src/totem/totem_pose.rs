//! TotemPose: where and how one picture of a pop is drawn (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where and how one picture of a pop is drawn: a flat rectangle on the
/// screen. Lengths are in pixels of the screen that the pose was made
/// for, measured from its top left corner, and may lie outside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TotemPose {
  /// The centre, from the left.
  pub x: f32,
  /// The centre, from the top.
  pub y: f32,
  /// The width of the rectangle. A picture that is seen from its edge has
  /// none.
  pub width: f32,
  /// The height of the rectangle.
  pub height: f32,
  /// The turn about the centre, in degrees clockwise.
  pub rotation: f32,
  /// Whether the picture is mirrored from left to right, before the turn.
  pub mirrored: bool,
  /// The opacity, from 0 to 1. It scales that of the picture's texels.
  pub alpha: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemPose {
  /// Whether there is anything to draw. It is false for a screen without
  /// pixels, as of a minimised window.
  pub fn is_visible(&self) -> bool {
    self.width > 0.0 && self.height > 0.0 && self.alpha > 0.0
  }

  /// Where the corners of the picture lie on the screen, from the left and
  /// from the top: its top left, top right, bottom right and bottom left
  /// corner, in this order. The mirroring is in them, so a renderer lays
  /// the picture over them as it is.
  pub fn corners(&self) -> [(f32, f32); 4] {
    let (sin, cos) = self.rotation.to_radians().sin_cos();
    let across = self.across() / 2.0;
    let down = self.height / 2.0;
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
      let (dx, dy) = (u * across, v * down);
      (self.x + dx * cos - dy * sin, self.y + dx * sin + dy * cos)
    })
  }

  /// What finds the place in the picture that shows at a point of the
  /// screen, given from the left and from the top. The place is given as
  /// shares of the width from the left and of the height from the top,
  /// each from 0 up to but not 1. It is `None` where the picture is not.
  ///
  /// It is the inverse of `corners`, for a renderer that goes through the
  /// pixels of the screen: the turn is worked out once, here, and not
  /// again for each of them.
  pub fn finder(&self) -> impl Fn(f32, f32) -> Option<(f32, f32)> {
    let pose = *self;
    let (sin, cos) = pose.rotation.to_radians().sin_cos();
    let (across, down) = (1.0 / pose.across(), 1.0 / pose.height);
    let visible = pose.is_visible();
    move |x, y| {
      let (dx, dy) = (x - pose.x, y - pose.y);
      let u = 0.5 + (dx * cos + dy * sin) * across;
      let v = 0.5 + (dy * cos - dx * sin) * down;
      let inside = (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v);
      (visible && inside).then_some((u, v))
    }
  }

  /// The width, below 0 for a mirrored picture.
  fn across(&self) -> f32 {
    if self.mirrored {
      -self.width
    } else {
      self.width
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A picture 40 wide and 20 high about (100, 50), upright.
  fn upright() -> TotemPose {
    TotemPose {
      x: 100.0,
      y: 50.0,
      width: 40.0,
      height: 20.0,
      rotation: 0.0,
      mirrored: false,
      alpha: 1.0,
    }
  }

  /// Asserts that the two points are the same but for rounding.
  fn near(at: (f32, f32), wanted: (f32, f32)) {
    let far = (at.0 - wanted.0).abs().max((at.1 - wanted.1).abs());
    assert!(far < 1e-3, "{at:?} is not {wanted:?}");
  }

  #[test]
  fn r580_the_corners_of_an_upright_picture() {
    let corners = upright().corners();
    near(corners[0], (80.0, 40.0));
    near(corners[1], (120.0, 40.0));
    near(corners[2], (120.0, 60.0));
    near(corners[3], (80.0, 60.0));
  }

  #[test]
  fn r580_a_turn_is_clockwise_and_a_mirror_swaps_left_and_right() {
    let mut pose = upright();
    pose.rotation = 90.0;
    // The top left corner goes to the top right of the turned rectangle.
    near(pose.corners()[0], (110.0, 30.0));
    near(pose.corners()[1], (110.0, 70.0));
    pose.rotation = 0.0;
    pose.mirrored = true;
    near(pose.corners()[0], (120.0, 40.0));
    near(pose.corners()[1], (80.0, 40.0));
  }

  #[test]
  fn r580_a_point_of_the_screen_finds_its_place_in_the_picture() {
    let mut pose = upright();
    let place = pose.finder();
    near(place(90.0, 45.0).expect("inside"), (0.25, 0.25));
    assert_eq!(place(79.0, 50.0), None);
    assert_eq!(place(100.0, 61.0), None);
    pose.mirrored = true;
    let place = pose.finder();
    near(place(90.0, 45.0).expect("inside"), (0.75, 0.25));
    // Turned and mirrored, a corner still finds its own place.
    pose.rotation = 30.0;
    let corners = pose.corners();
    let place = pose.finder();
    let inner = |at: (f32, f32)| {
      let (x, y) = (at.0 * 0.5 + 50.0, at.1 * 0.5 + 25.0);
      place(x, y).expect("half way to the corner is inside")
    };
    near(inner(corners[0]), (0.25, 0.25));
    near(inner(corners[2]), (0.75, 0.75));
  }

  #[test]
  fn r580_nothing_is_drawn_without_size_or_opacity() {
    assert!(upright().is_visible());
    for change in 0..3 {
      let mut pose = upright();
      match change {
        0 => pose.width = 0.0,
        1 => pose.height = 0.0,
        _ => pose.alpha = 0.0,
      }
      assert!(!pose.is_visible());
      assert_eq!(pose.finder()(100.0, 50.0), None);
    }
  }
}
