//! WakeView: the state of the screen of the bath, and all that moves on it
//! (docs/aether_design.md, 11.3; R620).
//!
//! Every movement is a function of the seconds of the frame
//! (`ScreenLayout`), and each of them ends. So two frames after the last
//! one are equal, and the second is not painted (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::wake_at::WakeAt;
use crate::wake_card::WakeCard;
use crate::wake_field::WakeField;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seconds in which the white goes after the screen has opened out of
/// it (APPROX, R620).
const WHITE_GOES: f32 = 1.2;

/// The seconds in which the white comes back before he wakes (APPROX, R620).
const WHITE_COMES: f32 = 0.5;

/// The second in which the first island comes out of the clouds (APPROX,
/// R620).
const FIRST_COMES: f32 = 0.25;

/// The seconds from one island to the next (APPROX, R620).
const NEXT_COMES: f32 = 0.07;

/// The place from which on all islands come together (APPROX, R620).
const LAST_PLACE: usize = 11;

/// The seconds in which an island comes (APPROX, R620).
const COMES_IN: f32 = 0.6;

/// The seconds of a glide of the field (APPROX, R620).
const GLIDES: f32 = 0.28;

/// The seconds after the opening in which only Escape counts, in the first
/// dream, whose screen nobody expects (APPROX, R620).
const DEAF_AT_FIRST: f32 = 0.6;

/// The same in every later dream (APPROX, R620).
const DEAF_LATER: f32 = 0.3;

/// How far off a pointer that lies still may be, in canvas units: its place
/// is rounded anew when the GUI scale changes, and a key shakes the table
/// (APPROX, R620).
const SHAKES: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `Screen::Wake` holds (R620). All moments are seconds as
/// `Game::seconds` counts them.
#[derive(Clone, Debug, PartialEq)]
pub struct WakeView {
  /// The place that is picked, if one is.
  pub(crate) picked: Option<WakeAt>,
  /// How far the field is scrolled, in canvas units, once its glide is over.
  pub(crate) offset: i32,
  /// How far it was scrolled when that glide began.
  from: i32,
  /// The moment in which it began.
  moved: f32,
  /// The moment in which the screen opened.
  pub(crate) opened: f32,
  /// The seconds after it in which only Escape counts.
  deaf: f32,
  /// The place that he has chosen and the moment in which he did, while the
  /// white comes back.
  leaves: Option<(WakeAt, f32)>,
  /// Where the pointer lay when a key picked last, or when the screen opened
  /// with a place picked. It points at nothing there until it moves, or the
  /// sentence would speak of another place than the one that is picked.
  pub(crate) rests: Option<(i32, i32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WakeView {
  /// The screen as it opens at the second `now` with `picked` picked, in his
  /// `first` dream or a later one.
  pub(crate) fn opened(
    now: f32,
    first: bool,
    picked: Option<WakeAt>,
  ) -> WakeView {
    WakeView {
      picked,
      offset: 0,
      from: 0,
      moved: now,
      opened: now,
      deaf: if first { DEAF_AT_FIRST } else { DEAF_LATER },
      leaves: None,
      rests: None,
    }
  }

  /// Follows the pointer to `(x, y)`: it points again once it has left the
  /// place where it lay still.
  pub(crate) fn follow_pointer(&mut self, (x, y): (i32, i32)) {
    self.rests = self.rests.filter(|&(was_x, was_y)| {
      (x - was_x).abs() <= SHAKES && (y - was_y).abs() <= SHAKES
    });
  }

  /// Puts the field at `offset` without a glide.
  pub(crate) fn begin_at(&mut self, offset: i32) {
    self.offset = offset;
    self.from = offset;
  }

  /// Whether a click or a key other than Escape counts at `now`: some time
  /// after the opening, and until he has chosen.
  pub(crate) fn hears(&self, now: f32) -> bool {
    now - self.opened >= self.deaf && !self.is_leaving()
  }

  /// Whether he has chosen where he wakes.
  pub(crate) fn is_leaving(&self) -> bool {
    self.leaves.is_some()
  }

  /// The place among `cards` of the one that is picked. `None` also for one
  /// that is no longer among them.
  pub(crate) fn place_in(&self, cards: &[WakeCard]) -> Option<usize> {
    let picked = self.picked?;
    cards.iter().position(|card| card.at == picked)
  }

  /// Picks the place `at`. Returns whether another one was picked before, or
  /// none.
  pub(crate) fn pick(&mut self, at: WakeAt) -> bool {
    self.picked.replace(at) != Some(at)
  }

  /// Chooses the place of `card` at `now`, so that the white comes back.
  /// Returns whether it does: nobody wakes where nothing is left, nor twice.
  pub(crate) fn choose(&mut self, card: &WakeCard, now: f32) -> bool {
    if !card.open || self.is_leaving() {
      return false;
    }
    self.leaves = Some((card.at, now));
    true
  }

  /// The place where he wakes, once the white is full.
  pub(crate) fn wakes_at(&self, now: f32) -> Option<WakeAt> {
    let (at, since) = self.leaves?;
    (now - since >= WHITE_COMES).then_some(at)
  }

  /// Lets the field glide from where it is at `now` to `offset`. One that is
  /// on its way there already goes on.
  pub(crate) fn glide_to(&mut self, offset: i32, now: f32) {
    if offset == self.offset {
      return;
    }
    self.from = self.gliding(now);
    self.offset = offset;
    self.moved = now;
  }

  /// How far the field is scrolled at `now` on `field`, which has no more
  /// rows than it has, however large the canvas has become.
  pub(crate) fn offset_on(&self, field: &WakeField, now: f32) -> i32 {
    self.gliding(now).clamp(0, field.last_offset())
  }

  /// How far the glide has come at `now`.
  fn gliding(&self, now: f32) -> i32 {
    let way = (self.offset - self.from) as f32;
    let part = slowing((now - self.moved) / GLIDES);
    self.from + (way * part).round() as i32
  }

  /// How much of the island in the `place`-th place of those in view has
  /// come at `now`, from 0 to 1.
  pub(crate) fn comes(&self, place: usize, now: f32) -> f32 {
    let waits = FIRST_COMES + NEXT_COMES * place.min(LAST_PLACE) as f32;
    slowing((now - self.opened - waits) / COMES_IN)
  }

  /// How white the canvas is at `now`, from 0 to 1: as the screen opens out
  /// of the full white, and as it goes back into it.
  pub(crate) fn white(&self, now: f32) -> f32 {
    let left = 1.0 - ((now - self.opened) / WHITE_GOES).clamp(0.0, 1.0);
    let back = self.leaves.map_or(0.0, |(_, since)| {
      ((now - since) / WHITE_COMES).clamp(0.0, 1.0)
    });
    back.max(left * left)
  }
}

/// How far a movement has come after the part `part` of its time: fast at
/// first, and slowing down.
fn slowing(part: f32) -> f32 {
  let left = 1.0 - part.clamp(0.0, 1.0);
  1.0 - left * left
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::{BlockPos, DimensionId};

  /// The place of a bed at x `x`.
  fn bed(x: i32) -> WakeAt {
    WakeAt::Home(DimensionId::Overworld, BlockPos::new(x, 64, 0))
  }

  /// The card of that bed, which stands or is gone.
  fn card(x: i32, open: bool) -> WakeCard {
    WakeCard {
      at: bed(x),
      name: "Plains".to_owned(),
      line: format!("{x} blocks east"),
      told: String::new(),
      light: 0,
      open,
    }
  }

  #[test]
  fn r620_nothing_counts_at_first_and_longer_in_the_first_dream() {
    for (first, deaf) in [(true, 0.6), (false, 0.3)] {
      let view = WakeView::opened(10.0, first, None);
      assert!(!view.hears(10.0), "a click that was meant for the world");
      assert!(!view.hears(10.0 + deaf - 0.01));
      assert!(view.hears(10.0 + deaf + 0.01));
      assert!(view.hears(500.0));
    }
  }

  #[test]
  fn r620_a_pointer_that_lay_still_points_again_once_it_has_moved() {
    let mut view = WakeView::opened(0.0, false, None);
    assert_eq!(view.rests, None);
    view.rests = Some((480, 270));
    for shaken in [(480, 270), (481, 268), (478, 272)] {
      view.follow_pointer(shaken);
      assert_eq!(view.rests, Some((480, 270)), "{shaken:?}");
    }
    view.follow_pointer((483, 270));
    assert_eq!(view.rests, None);
    view.follow_pointer((480, 270));
    assert_eq!(view.rests, None, "also when it comes back");
  }

  #[test]
  fn r620_he_picks_and_then_chooses_what_is_not_gone() {
    let mut view = WakeView::opened(0.0, true, None);
    let cards = [card(1, true), card(2, false)];
    assert_eq!(view.place_in(&cards), None, "nothing at first");
    assert!(view.pick(bed(2)));
    assert!(!view.pick(bed(2)), "it was picked already");
    assert_eq!(view.place_in(&cards), Some(1));
    assert!(!view.choose(&cards[1], 5.0), "nothing is left there");
    assert_eq!(view.wakes_at(60.0), None);
    assert!(view.pick(bed(1)));
    assert!(view.choose(&cards[0], 5.0));
    assert!(!view.hears(5.1), "he is on his way");
    assert!(!view.choose(&cards[0], 5.4), "it does not begin anew");
    assert_eq!(view.wakes_at(5.45), None, "the white is not full yet");
    assert_eq!(view.wakes_at(5.55), Some(bed(1)));
    // A home that has left the list is not picked any more.
    assert_eq!(view.place_in(&cards[1..]), None);
  }

  #[test]
  fn r620_the_white_goes_in_1_2_seconds_and_comes_back_in_half_a_second() {
    let mut view = WakeView::opened(0.0, false, None);
    assert_eq!(view.white(0.0), 1.0, "it opens out of the full white");
    assert!((view.white(0.6) - 0.25).abs() < 1e-6);
    assert_eq!(view.white(1.2), 0.0);
    assert_eq!(view.white(900.0), 0.0);
    assert!(view.choose(&card(1, true), 2.0));
    assert_eq!(view.white(2.0), 0.0);
    assert!((view.white(2.25) - 0.5).abs() < 1e-6);
    assert_eq!(view.white(2.5), 1.0);
    assert_eq!(view.white(3.0), 1.0, "until the world has him");
    // Chosen at once, the white turns back and does not jump.
    let mut view = WakeView::opened(0.0, false, None);
    let before = view.white(0.4);
    assert!(view.choose(&card(1, true), 0.4));
    assert_eq!(view.white(0.4), before);
  }

  #[test]
  fn r620_the_islands_come_one_after_the_other_and_then_stand_still() {
    let view = WakeView::opened(0.0, false, None);
    assert_eq!(view.comes(0, 0.25), 0.0);
    assert!((view.comes(0, 0.55) - 0.75).abs() < 1e-5, "it slows down");
    assert_eq!(view.comes(0, 0.86), 1.0);
    assert_eq!(view.comes(1, 0.31), 0.0);
    assert!(view.comes(1, 0.33) > 0.0);
    // The last of them is there after 1.62 seconds.
    assert!(view.comes(11, 1.6) < 1.0);
    assert_eq!(view.comes(11, 1.6), view.comes(64, 1.6));
    assert_eq!(view.comes(64, 1.63), 1.0);
  }

  #[test]
  fn r620_a_glide_slows_down_and_turns_where_it_is() {
    let field = WakeField::of((960, 540), 20);
    let mut view = WakeView::opened(0.0, false, None);
    view.begin_at(168);
    assert_eq!(view.offset_on(&field, 0.0), 168, "no glide at first");
    view.glide_to(214, 1.0);
    assert_eq!(view.offset_on(&field, 1.0), 168);
    // Three quarters of the 46 units, 34.5, after half the time.
    let after_half = view.offset_on(&field, 1.14);
    assert!((202..=203).contains(&after_half), "{after_half}");
    // The same end again does not hold it up.
    view.glide_to(214, 1.14);
    assert_eq!(view.offset_on(&field, 1.29), 214);
    view.glide_to(0, 2.0);
    let half_way = view.offset_on(&field, 2.14);
    view.glide_to(168, 2.14);
    assert_eq!(view.offset_on(&field, 2.14), half_way, "no jump");
    assert_eq!(view.offset_on(&field, 2.43), 168);
    // On a canvas that shows them all it does not scroll.
    let large = WakeField::of((1920, 1080), 20);
    assert_eq!(view.offset_on(&large, 9.0), 0);
  }
}
