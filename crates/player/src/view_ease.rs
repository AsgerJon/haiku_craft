//! ViewEase: what the view of the player takes on step by step, so that a
//! tick that changes it at once does not make the picture jump (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemUse;

use crate::bow_shot::FULL_DRAW_TICKS;
use crate::player::Player;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of the way to its new value that a tick takes. APPROX: our
/// own value, since no document says how the view follows a pose or a
/// sprint. Seven eighths of the way are done in three ticks.
const EASE: f64 = 0.5;

/// What is left of the way at which the value has arrived: a hundredth of
/// a block, or of the whole widening. APPROX: our own value, too small to
/// be seen as a step.
const ARRIVED: f64 = 0.01;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The values a frame reads between two ticks, each as it was in the last
/// tick and as it is now (R586). A new one is at rest: it shows what the
/// player is.
///
/// The rules read none of it. A pose moves the eye of the body at once, a
/// sprint has its speed at once, and an arrow leaves at once; only the
/// picture takes a few ticks to follow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewEase {
  /// How far the eye of the view is over the eye of the body, in blocks.
  eye: (f64, f64),
  /// The share of the widening of the field that a sprint has reached.
  sprint: (f64, f64),
  /// The share of the widening of the field that a flight has reached.
  flight: (f64, f64),
  /// The speed over the ground in blocks per tick, which the bobbing of
  /// the view grows with. It is 0 in the air.
  stride: (f64, f64),
  /// The power of the bow at the end of the tick that a frame draws now,
  /// or 0 when no bow is drawn.
  drawn: f64,
  /// What is left of the narrowing of the field of a bow that was let go,
  /// as a power from 0 to 1.
  loosed: (f64, f64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ViewEase {
  /// Takes over a tick in which the eye of the body rose by `rise` blocks,
  /// and which left the player sprinting and flying as `lens` says, with a
  /// bow whose power is `drawn` at the end of the next tick, and with the
  /// speed `stride` over the ground.
  fn tick(
    &mut self,
    rise: f64,
    lens: (bool, bool),
    drawn: f64,
    stride: f64,
  ) {
    let left = self.eye.1 - rise;
    self.eye = (left, eased(left, 0.0));
    let share = |on: bool| f64::from(u8::from(on));
    self.sprint = (self.sprint.1, eased(self.sprint.1, share(lens.0)));
    self.flight = (self.flight.1, eased(self.flight.1, share(lens.1)));
    self.stride = (self.stride.1, stride);
    let let_go = if drawn < self.drawn { self.drawn } else { 0.0 };
    let narrow = self.loosed.1 + let_go;
    self.loosed = (narrow, eased(narrow, 0.0));
    self.drawn = drawn;
  }

  /// How far the eye of the view is over the eye of the body at `partial`
  /// of the way to the next tick, in blocks.
  pub fn eye(&self, partial: f32) -> f64 {
    between(self.eye, partial)
  }

  /// The share of the widening of a sprint at `partial`, from 0 to 1.
  pub fn sprint(&self, partial: f32) -> f32 {
    between(self.sprint, partial) as f32
  }

  /// The share of the widening of a flight at `partial`, from 0 to 1.
  pub fn flight(&self, partial: f32) -> f32 {
    between(self.flight, partial) as f32
  }

  /// The speed over the ground at `partial`, in blocks per tick.
  pub fn stride(&self, partial: f32) -> f64 {
    between(self.stride, partial)
  }

  /// The power that a bow which was let go still narrows the field with at
  /// `partial`.
  pub fn loosed(&self, partial: f32) -> f32 {
    between(self.loosed, partial) as f32
  }
}

impl Player {
  /// What the view takes on step by step (R586).
  pub fn view(&self) -> &ViewEase {
    &self.view
  }

  /// Lets the view follow the tick that has just run, which began with the
  /// eye of the body `eye` blocks over its feet (R586).
  pub(crate) fn ease_view(&mut self, eye: f64) {
    let drawn = match self.using {
      Some(using) if using.kind == ItemUse::DrawBow => {
        let ticks = f64::from(using.ticks) + 1.0;
        let pull = (ticks / f64::from(FULL_DRAW_TICKS)).min(1.0);
        (pull * pull + 2.0 * pull) / 3.0
      }
      _ => 0.0,
    };
    let stride = if self.body.on_ground {
      self.body.velocity.horizontal_length()
    } else {
      0.0
    };
    let rise = self.body.params.eye_height - eye;
    let lens = (self.sprinting, self.abilities.flying);
    self.view.tick(rise, lens, drawn, stride);
  }

  /// Has the frames up to the next tick show the player where he is, for a
  /// tick that did not move him. Without this they would draw the way of
  /// the tick before it a second time (R586).
  pub(crate) fn stand_still(&mut self) {
    self.body.prev_pos = self.body.pos;
    self.body.prev_yaw = self.body.yaw;
    self.body.prev_pitch = self.body.pitch;
    self.walked_prev = self.walked;
  }

  /// Keeps a dead player still for the frames between two ticks (R586).
  ///
  /// Nothing moves him any more, but the place, the look and the counts of
  /// the tick of his death stayed as they were, so every tick drew the way
  /// from the one before it again, 20 times a second.
  pub(crate) fn lie_still(&mut self) {
    self.stand_still();
    self.using = None;
    self.damage_window.tick();
    self.ticks_since_swing = self.ticks_since_swing.saturating_add(1);
    self.ticks_since_hand_swing =
      self.ticks_since_hand_swing.saturating_add(1);
  }
}

/// `now` a tick closer to `goal`, or `goal` when little is left.
fn eased(now: f64, goal: f64) -> f64 {
  let next = now + (goal - now) * EASE;
  if (goal - next).abs() < ARRIVED {
    goal
  } else {
    next
  }
}

/// The value at `partial` of the way from the first of `pair` to the
/// second.
fn between((before, now): (f64, f64), partial: f32) -> f64 {
  before + (now - before) * f64::from(partial)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::game_mode::GameMode;
  use crate::item_use_state::ItemUseState;
  use haiku_content::{Content, ItemKind};
  use haiku_core::Vec3;
  use haiku_items::Hand;

  /// A player in a view that is at rest.
  fn player() -> Player {
    Player::new(Vec3::ZERO, GameMode::Survival, Content::get())
  }

  #[test]
  fn r586_the_eye_starts_where_it_was_and_comes_to_the_new_pose() {
    // A glide lowers the eye from 1.62 to 0.4 blocks in one tick. The
    // frame before it and the first one after it show the same height.
    let mut p = player();
    p.body.params.eye_height = 0.4;
    p.ease_view(1.62);
    let shown = |p: &Player, partial: f32| {
      p.body.params.eye_height + p.view().eye(partial)
    };
    assert!((shown(&p, 0.0) - 1.62).abs() < 1e-9);
    let mut last = shown(&p, 1.0);
    assert!(last < 1.62 && last > 0.4, "{last}");
    for tick in 0..10 {
      p.ease_view(0.4);
      assert!((shown(&p, 0.0) - last).abs() < 1e-9, "tick {tick}");
      last = shown(&p, 1.0);
    }
    assert_eq!(last, 0.4, "it arrives");
  }

  #[test]
  fn r586_a_sprint_and_a_flight_widen_the_field_step_by_step() {
    let mut p = player();
    p.sprinting = true;
    p.ease_view(p.body.params.eye_height);
    assert_eq!(p.view().sprint(0.0), 0.0);
    assert_eq!(p.view().sprint(1.0), 0.5);
    assert_eq!(p.view().flight(1.0), 0.0);
    for _ in 0..10 {
      p.ease_view(p.body.params.eye_height);
    }
    assert_eq!(p.view().sprint(0.0), 1.0);
    p.sprinting = false;
    p.abilities.flying = true;
    p.ease_view(p.body.params.eye_height);
    assert_eq!((p.view().sprint(0.0), p.view().sprint(1.0)), (1.0, 0.5));
    assert_eq!((p.view().flight(0.0), p.view().flight(1.0)), (0.0, 0.5));
  }

  #[test]
  fn r586_a_bow_that_is_let_go_leaves_its_narrowing_to_fade() {
    let mut p = player();
    p.using = Some(ItemUseState {
      hand: Hand::Main,
      item: Content::get().items.id(ItemKind::Bow),
      ticks: 60,
      kind: ItemUse::DrawBow,
    });
    p.ease_view(p.body.params.eye_height);
    assert_eq!(p.view().loosed(1.0), 0.0, "the draw itself narrows");
    p.using = None;
    p.ease_view(p.body.params.eye_height);
    assert_eq!(p.view().loosed(0.0), 1.0, "where the full draw was");
    assert_eq!(p.view().loosed(1.0), 0.5);
    for _ in 0..10 {
      p.ease_view(p.body.params.eye_height);
    }
    assert_eq!(p.view().loosed(1.0), 0.0);
  }

  #[test]
  fn r586_the_stride_is_that_of_the_ground_alone() {
    let mut p = player();
    p.body.on_ground = true;
    p.body.velocity = Vec3::new(0.0, 0.0, 0.2);
    p.ease_view(p.body.params.eye_height);
    assert_eq!((p.view().stride(0.0), p.view().stride(1.0)), (0.0, 0.2));
    p.body.on_ground = false;
    p.ease_view(p.body.params.eye_height);
    assert_eq!((p.view().stride(0.0), p.view().stride(1.0)), (0.2, 0.0));
  }
}
