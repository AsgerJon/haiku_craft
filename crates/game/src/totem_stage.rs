//! TotemStage: the pop that is running, and whose turn is next (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::rc::Rc;

use haiku_player::{
  TotemAnimation, TotemCue, TotemFault, TotemLibrary, TotemPlay, TotemView,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The line of `totem info` when no pack brings an animation.
const NO_ANIMATIONS: &str = "No resource pack brings a totem animation: \
the totem's own flight plays";

/// The line of `totem info` over the list of the animations.
const HEADING: &str = "Totem animations, in the order of their turns:";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pop that is running, if any, and whose turn is next (R580).
///
/// It knows no sounds: every step returns what it asks of them, and the
/// session plays them.
#[derive(Clone, Debug, Default)]
pub(crate) struct TotemStage {
  /// The animations of the packs, and the game's own.
  library: Rc<TotemLibrary>,
  /// The turns taken so far, from the first animation of the library.
  turn: usize,
  /// The pop that is running.
  play: Option<TotemPlay>,
  /// What was found wrong with the animations as they played.
  faults: Vec<TotemFault>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemStage {
  /// The stage for `library`, on which the turns begin at the animation
  /// `next`, or at the first one when there is none of that name.
  pub(crate) fn new(library: Rc<TotemLibrary>, next: &str) -> TotemStage {
    let turn = library.turn_of(next).unwrap_or(0);
    TotemStage {
      library,
      turn,
      play: None,
      faults: Vec::new(),
    }
  }

  /// Starts the animation whose turn it is, in place of one that is
  /// running, and moves the turn on. `side` is the side a flight swings
  /// out to, 1 or -1.
  pub(crate) fn start_next(&mut self, side: f32) -> Vec<TotemCue> {
    let animation = Rc::clone(self.library.at_turn(self.turn));
    self.turn = self.turn.wrapping_add(1);
    self.start(animation, side)
  }

  /// Starts the animation `name`, in place of one that is running. The
  /// turns stay as they are. It is `None` when no animation has that
  /// name.
  pub(crate) fn start_named(
    &mut self,
    name: &str,
    side: f32,
  ) -> Option<Vec<TotemCue>> {
    let animation = Rc::clone(self.library.named(name)?);
    Some(self.start(animation, side))
  }

  /// Starts `animation` and returns what it asks of the sounds: those of
  /// an earlier pop end first.
  fn start(
    &mut self,
    animation: Rc<TotemAnimation>,
    side: f32,
  ) -> Vec<TotemCue> {
    let play = TotemPlay::new(animation, self.library.own(), side);
    let mut cues = vec![TotemCue::OwnLevel(0.0), TotemCue::TrackStops];
    cues.extend(play.cues());
    self.play = Some(play);
    cues
  }

  /// Goes on by one tick, and returns what it asks of the sounds. A pop
  /// that is over leaves the stage.
  pub(crate) fn tick(&mut self) -> Vec<TotemCue> {
    let Some(play) = self.play.as_mut() else {
      return Vec::new();
    };
    play.advance();
    let cues = play.cues();
    if play.is_over() {
      self.play = None;
    }
    cues
  }

  /// Ends the pop that is running. Returns whether there was one.
  pub(crate) fn stop(&mut self) -> bool {
    self.play.take().is_some()
  }

  /// The animation that is running, if any.
  pub(crate) fn playing(&self) -> Option<&Rc<TotemAnimation>> {
    self.play.as_ref().map(TotemPlay::animation)
  }

  /// The pictures to draw, the farthest one first (`TotemPlay::views`).
  pub(crate) fn views(&self, partial: f32) -> Vec<TotemView<'_>> {
    self
      .play
      .as_ref()
      .map_or_else(Vec::new, |play| play.views(partial))
  }

  /// The name of the animation whose turn is next, or `None` when no pack
  /// brings one.
  pub(crate) fn next_name(&self) -> Option<&str> {
    if self.library.animations().is_empty() {
      return None;
    }
    Some(&self.library.at_turn(self.turn).name)
  }

  /// Keeps what was found wrong with the animation `name` as it played,
  /// once for each reason.
  pub(crate) fn note_fault(&mut self, name: &str, reason: String) {
    let fault = TotemFault {
      name: name.to_string(),
      reason,
    };
    if !self.faults.contains(&fault) {
      self.faults.push(fault);
    }
  }

  /// The lines of `totem info`: the animations in the order of their
  /// turns, which one is next, and what is wrong with the packs.
  pub(crate) fn info(&self) -> Vec<String> {
    let animations = self.library.animations();
    let mut lines = Vec::new();
    if animations.is_empty() {
      lines.push(NO_ANIMATIONS.to_string());
    } else {
      lines.push(HEADING.to_string());
      let next = self.turn % animations.len();
      for (turn, animation) in animations.iter().enumerate() {
        let mark = if turn == next { " (next)" } else { "" };
        lines.push(format!("{}. {}{mark}", turn + 1, describe(animation)));
      }
    }
    for fault in self.library.faults().iter().chain(&self.faults) {
      lines.push(format!("Fault in {}: {}", fault.name, fault.reason));
    }
    lines
  }
}

/// The name of `animation` with its length, its motion, and what it plays
/// without.
fn describe(animation: &TotemAnimation) -> String {
  let mut text = format!(
    "{}: {} ticks, {}",
    animation.name,
    animation.duration_ticks,
    animation.motion.name()
  );
  if animation.player_face {
    text.push_str(", without the player's face");
  }
  text
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_player::TotemFrames;

  /// A stage with the animations `names`, in this order.
  fn stage(names: &[&str], next: &str) -> TotemStage {
    let animations = names
      .iter()
      .zip(1..)
      .map(|(name, order)| {
        let frames = TotemFrames::Files(Vec::new());
        let mut animation = TotemAnimation::new(name, frames);
        animation.order = Some(order);
        animation
      })
      .collect();
    let library = TotemLibrary::new(animations, Vec::new());
    TotemStage::new(Rc::new(library), next)
  }

  /// The name of the animation that is running.
  fn playing(stage: &TotemStage) -> Option<&str> {
    stage.playing().map(|animation| animation.name.as_str())
  }

  #[test]
  fn r580_the_pops_take_turns_and_a_name_keeps_the_turn() {
    let mut stage = stage(&["a", "b"], "b");
    assert_eq!(stage.next_name(), Some("b"), "it goes on at the kept one");
    stage.start_next(1.0);
    assert_eq!(playing(&stage), Some("b"));
    assert_eq!(stage.next_name(), Some("a"));
    assert!(stage.start_named("B", 1.0).is_some());
    assert_eq!(playing(&stage), Some("b"));
    assert_eq!(stage.next_name(), Some("a"), "the turn stays");
    stage.start_next(1.0);
    assert_eq!(playing(&stage), Some("a"));
    assert!(stage.start_named("c", 1.0).is_none());
    assert_eq!(playing(&stage), Some("a"), "it plays on");
  }

  #[test]
  fn r580_a_kept_turn_whose_pack_is_gone_starts_at_the_top() {
    assert_eq!(stage(&["a", "b"], "gone").next_name(), Some("a"));
    assert_eq!(stage(&[], "gone").next_name(), None);
  }

  #[test]
  fn r580_a_second_pop_starts_anew_and_ends_the_sounds_of_the_first() {
    let mut stage = stage(&[], "");
    let ends = [TotemCue::OwnLevel(0.0), TotemCue::TrackStops];
    assert_eq!(stage.start_next(1.0)[..2], ends);
    for _ in 0..10 {
      stage.tick();
    }
    assert_eq!(stage.views(0.5)[0].elapsed, 10.5);
    let cues = stage.start_next(-1.0);
    assert_eq!(cues[..2], ends);
    assert_eq!(cues[2], TotemCue::OwnStarts);
    assert_eq!(stage.views(0.0)[0].elapsed, 0.0);
  }

  #[test]
  fn r580_a_pop_leaves_the_stage_at_its_end_or_when_it_is_stopped() {
    let mut stage = stage(&[], "");
    assert!(stage.tick().is_empty(), "nothing runs");
    stage.start_next(1.0);
    for _ in 0..39 {
      stage.tick();
    }
    assert_eq!(stage.views(0.0).len(), 1);
    stage.tick();
    assert!(stage.views(0.0).is_empty());
    assert!(!stage.stop(), "it ended by itself");
    stage.start_next(1.0);
    assert!(stage.stop());
    assert!(stage.views(0.0).is_empty());
  }

  #[test]
  fn r580_the_info_names_the_turns_the_next_one_and_the_faults() {
    let mut stage = stage(&["a", "b"], "b");
    stage.note_fault("b", "no sound".to_string());
    stage.note_fault("b", "no sound".to_string());
    let wanted = [
      "Totem animations, in the order of their turns:",
      "1. a: 40 ticks, keyframes",
      "2. b: 40 ticks, keyframes (next)",
      "Fault in b: no sound",
    ];
    assert_eq!(stage.info(), wanted);
    let none = TotemStage::default().info();
    assert_eq!(none.len(), 1);
    assert!(none[0].starts_with("No resource pack brings"), "{}", none[0]);
  }
}
