//! NeedleView: which picture of an Ender Compass a viewer sees (design
//! 6.4; R537).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::{Content, ItemKind};
use haiku_core::{DimensionId, Vec3};
use haiku_items::{CompassReading, ItemStack};

use crate::scene::Scene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of needle pictures of a compass, the pack's `compass_00` to
/// `compass_31` (R537).
pub(crate) const NEEDLE_FRAMES: usize = 32;

/// The index of the glowing picture, after the 32 needle pictures: the
/// picture of the needle straight ahead, brightened (R537, APPROX: the
/// design says only that the needle stops and glows).
pub(crate) const GLOW_FRAME: usize = NEEDLE_FRAMES;

/// The number of compass pictures in the sheet: the needle pictures and
/// the glowing one (R537).
pub(crate) const COMPASS_TILES: usize = NEEDLE_FRAMES + 1;

/// The picture whose needle points straight ahead, up on the screen. In
/// the pack's pictures the red tip of `compass_00` points down and each
/// next picture turns it a 32nd of a turn clockwise, so the tip is up at
/// picture 16 (R537).
const AHEAD_FRAME: i64 = REST_FRAME as i64;

/// The picture shown where there is no viewer to read, such as the title
/// screen: the needle straight ahead (R537).
pub(crate) const REST_FRAME: usize = 16;

/// How many pictures a spinning needle passes per game tick (R537,
/// APPROX: the design says only that the needle spins). One picture per
/// tick turns it once in 1.6 seconds.
const SPIN_FRAMES_PER_TICK: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where a viewer stands, which way it faces, which dimension it is in
/// and what the game time is, so that the needle of an Ender Compass can
/// be chosen (R537).
///
/// The renderer builds one per frame from the scene, and hands it to
/// every place that shows an item: the hotbar, the inventory, the hand,
/// a pedestal, a dropped item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NeedleView {
  /// Where the viewer stands.
  at: Vec3,
  /// The way the viewer faces, as the body's yaw in degrees.
  yaw: f32,
  /// The dimension of the viewer, or None for a world whose rules are
  /// none of the three dimensions' (the door is in no such world, so a
  /// needle there spins).
  dimension: Option<DimensionId>,
  /// The game time in ticks, with the partial tick, which turns a
  /// spinning needle.
  time: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NeedleView {
  /// The view of the player of `scene` (R537). The place is that of the
  /// partial tick, and the facing that of the view (R586). For one aboard
  /// an End ship it is the place in the land where he is seen (R603).
  pub(crate) fn of(scene: &Scene<'_>) -> NeedleView {
    let body = &scene.player.body;
    let partial = scene.partial_tick;
    NeedleView::new(
      body.lerp_pos(partial) + scene.eye_drift.at(partial),
      scene.seen_look().0,
      DimensionId::ALL
        .into_iter()
        .find(|d| d.dimension_type() == scene.world.dimension),
      scene.world.game_time as f64 + f64::from(partial),
    )
  }

  /// A view at `at` facing `yaw` degrees in `dimension` at `time` ticks.
  pub(crate) fn new(
    at: Vec3,
    yaw: f32,
    dimension: Option<DimensionId>,
    time: f64,
  ) -> NeedleView {
    NeedleView {
      at,
      yaw,
      dimension,
      time,
    }
  }

  /// The picture of `stack` for this viewer, or None when the stack is
  /// no Ender Compass. The picture is 0 to 31 for a needle at a bearing
  /// or a spinning one, and `GLOW_FRAME` when the viewer has arrived.
  pub(crate) fn frame(
    &self,
    stack: &ItemStack,
    content: &Content,
  ) -> Option<usize> {
    if stack.def(content).kind != ItemKind::EnderCompass {
      return None;
    }
    let reading = match self.dimension {
      Some(dimension) => CompassReading::of(
        stack.compass.as_ref(),
        dimension,
        self.at,
        self.yaw,
      ),
      None => CompassReading::Spinning,
    };
    Some(frame_of(reading, self.time))
  }
}

/// The picture of a compass for `reading` at game time `time` (R537).
///
/// A bearing is the angle from the viewer's facing to the door, positive
/// to the right. The needle then turns that far clockwise from straight
/// up, to the nearest 32nd of a turn. A needle that has arrived shows
/// the glowing picture, and a spinning one passes the pictures in order.
pub(crate) fn frame_of(reading: CompassReading, time: f64) -> usize {
  match reading {
    CompassReading::Bearing { bearing, .. } => {
      let steps = (bearing / TAU * NEEDLE_FRAMES as f64).round() as i64;
      (AHEAD_FRAME + steps).rem_euclid(NEEDLE_FRAMES as i64) as usize
    }
    CompassReading::Arrived => GLOW_FRAME,
    CompassReading::Spinning => {
      let passed = (time * SPIN_FRAMES_PER_TICK).floor() as i64;
      passed.rem_euclid(NEEDLE_FRAMES as i64) as usize
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::BlockPos;
  use haiku_items::CompassTarget;

  fn content() -> &'static Content {
    Content::get()
  }

  fn bound(x: i32, z: i32) -> ItemStack {
    ItemStack::of(ItemKind::EnderCompass, 1, content()).with_compass(
      CompassTarget {
        door: BlockPos::new(x, 70, z),
        dimension: DimensionId::Overworld,
      },
      content(),
    )
  }

  fn view(yaw: f32, dimension: DimensionId) -> NeedleView {
    NeedleView::new(Vec3::new(0.5, 70.0, 0.5), yaw, Some(dimension), 0.0)
  }

  #[test]
  fn r537_a_bearing_ahead_shows_the_needle_up() {
    assert_eq!(
      frame_of(CompassReading::Bearing { bearing: 0.0, cells: 99.0 }, 0.0),
      16
    );
  }

  #[test]
  fn r537_a_door_to_the_right_turns_the_needle_clockwise() {
    // A quarter turn to the right is 8 pictures on from straight up.
    let quarter = std::f64::consts::FRAC_PI_2;
    let right = CompassReading::Bearing { bearing: quarter, cells: 50.0 };
    let left = CompassReading::Bearing { bearing: -quarter, cells: 50.0 };
    let behind = CompassReading::Bearing {
      bearing: std::f64::consts::PI,
      cells: 50.0,
    };
    assert_eq!(frame_of(right, 0.0), 24);
    assert_eq!(frame_of(left, 0.0), 8);
    // Straight behind is the picture of the red tip down, 0.
    assert_eq!(frame_of(behind, 0.0), 0);
  }

  #[test]
  fn r537_every_bearing_around_the_circle_has_a_needle_picture() {
    let mut seen = [false; NEEDLE_FRAMES];
    for k in 0..360 {
      let bearing = (f64::from(k) - 180.0).to_radians();
      let reading = CompassReading::Bearing { bearing, cells: 80.0 };
      let frame = frame_of(reading, 0.0);
      assert!(frame < NEEDLE_FRAMES, "bearing {k} gave {frame}");
      seen[frame] = true;
    }
    assert!(seen.iter().all(|s| *s), "some picture is never chosen");
  }

  #[test]
  fn r537_neighbouring_bearings_have_neighbouring_pictures() {
    let step = std::f64::consts::TAU / NEEDLE_FRAMES as f64;
    for k in 0..NEEDLE_FRAMES {
      let bearing = k as f64 * step - std::f64::consts::PI;
      let a = frame_of(
        CompassReading::Bearing { bearing, cells: 80.0 },
        0.0,
      );
      let b = frame_of(
        CompassReading::Bearing { bearing: bearing + step, cells: 80.0 },
        0.0,
      );
      assert_eq!((a + 1) % NEEDLE_FRAMES, b, "step {k}");
    }
  }

  #[test]
  fn r537_arrived_shows_the_glow_whatever_the_time() {
    for time in [0.0, 17.3, 99_999.0] {
      assert_eq!(frame_of(CompassReading::Arrived, time), GLOW_FRAME);
    }
  }

  #[test]
  fn r537_a_spinning_needle_advances_with_game_time() {
    let at = |t: f64| frame_of(CompassReading::Spinning, t);
    assert_eq!(at(0.0), 0);
    assert_eq!(at(1.0), 1);
    assert_eq!(at(1.9), 1);
    assert_eq!(at(31.0), 31);
    assert_eq!(at(32.0), 0);
    assert_eq!(at(1_000_000.5), 1_000_000 % 32);
  }

  #[test]
  fn r537_the_view_picks_the_picture_by_the_holders_facing() {
    // The door is 500 cells along +Z. Facing +Z (yaw 0) it is ahead;
    // facing -X (yaw 90) it is on the left, and facing +X (yaw -90) on
    // the right, a quarter turn each way.
    let stack = bound(0, 500);
    let ahead = view(0.0, DimensionId::Overworld);
    assert_eq!(ahead.frame(&stack, content()), Some(16));
    let turned = view(90.0, DimensionId::Overworld);
    assert_eq!(turned.frame(&stack, content()), Some(8));
    let other_way = view(-90.0, DimensionId::Overworld);
    assert_eq!(other_way.frame(&stack, content()), Some(24));
  }

  #[test]
  fn r537_another_dimension_or_no_binding_spins_and_near_arrives() {
    let stack = bound(0, 500);
    let mut nether = view(0.0, DimensionId::Nether);
    nether.time = 5.0;
    assert_eq!(nether.frame(&stack, content()), Some(5));
    let unbound = ItemStack::of(ItemKind::EnderCompass, 1, content());
    let mut home = view(0.0, DimensionId::Overworld);
    home.time = 7.0;
    assert_eq!(home.frame(&unbound, content()), Some(7));
    let near = bound(3, 3);
    assert_eq!(home.frame(&near, content()), Some(GLOW_FRAME));
    let mut unknown = home;
    unknown.dimension = None;
    unknown.time = 9.0;
    assert_eq!(unknown.frame(&stack, content()), Some(9));
  }

  #[test]
  fn r537_only_an_ender_compass_has_a_needle() {
    let stick = ItemStack::of(ItemKind::Stick, 1, content());
    let v = view(0.0, DimensionId::Overworld);
    assert_eq!(v.frame(&stick, content()), None);
  }
}
