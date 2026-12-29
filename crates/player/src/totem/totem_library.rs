//! TotemLibrary: the totem animations of the packs, in the order of their
//! turns (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{TotemAnimation, TotemFault};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The totem animations of the packs, in the order in which the pops take
/// turns through them, the game's own, and what is wrong with the packs.
#[derive(Clone, Debug)]
pub struct TotemLibrary {
  /// The animations of the packs, in the order of their turns.
  animations: Vec<Rc<TotemAnimation>>,
  /// The game's own animation.
  own: Rc<TotemAnimation>,
  /// What was left out of the packs, and why.
  faults: Vec<TotemFault>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemLibrary {
  /// The library of `animations`, given in any order, with the `faults`
  /// that reading them found.
  ///
  /// The turns go by `order`, lowest first; equal numbers go by name, and
  /// animations without a number come after all others, by name too (the
  /// README, `order`).
  ///
  /// An animation whose name is empty, or holds a sign that cannot be
  /// written in a line of text, is left out with a fault, and so is one
  /// whose name another animation before it in `animations` has, whatever
  /// the case of its letters, since a command could not tell them apart
  /// (APPROX).
  pub fn new(
    animations: Vec<TotemAnimation>,
    faults: Vec<TotemFault>,
  ) -> TotemLibrary {
    let mut faults = faults;
    let mut kept: Vec<Rc<TotemAnimation>> = Vec::new();
    for animation in animations {
      let name = &animation.name;
      let taken = kept.iter().any(|a| a.name.eq_ignore_ascii_case(name));
      let reason = if name.is_empty() || name.chars().any(char::is_control) {
        "its name is no line of text"
      } else if taken {
        "another animation has this name"
      } else {
        kept.push(Rc::new(animation));
        continue;
      };
      faults.push(TotemFault {
        name: animation.name.escape_debug().to_string(),
        reason: reason.to_string(),
      });
    }
    kept.sort_by(|a, b| place(a).cmp(&place(b)));
    TotemLibrary {
      animations: kept,
      own: Rc::new(TotemAnimation::built_in()),
      faults,
    }
  }

  /// Asks `try_clip` about every clip of the animations, and takes out each
  /// one that it refuses, with its reason as a fault of the animation. An
  /// animation that has no clip left plays silently. A clip that one
  /// animation lists several times is asked about once.
  pub fn check_tracks<F>(&mut self, mut try_clip: F)
  where
    F: FnMut(&Path) -> Result<(), String>,
  {
    for slot in &mut self.animations {
      let animation = Rc::make_mut(slot);
      let name = &animation.name;
      let faults = &mut self.faults;
      let mut asked: HashMap<PathBuf, bool> = HashMap::new();
      animation.tracks.retain(|track| {
        if let Some(good) = asked.get(&track.file) {
          return *good;
        }
        let answer = try_clip(&track.file);
        asked.insert(track.file.clone(), answer.is_ok());
        match answer {
          Ok(()) => true,
          Err(reason) => {
            faults.push(TotemFault {
              name: name.clone(),
              reason,
            });
            false
          }
        }
      });
    }
  }

  /// The animations of the packs, in the order of their turns.
  pub fn animations(&self) -> &[Rc<TotemAnimation>] {
    &self.animations
  }

  /// The game's own animation.
  pub fn own(&self) -> &Rc<TotemAnimation> {
    &self.own
  }

  /// What was left out of the packs, and why.
  pub fn faults(&self) -> &[TotemFault] {
    &self.faults
  }

  /// The animation of a pack that is called `name`, whatever the case of
  /// its letters, or `None`.
  pub fn named(&self, name: &str) -> Option<&Rc<TotemAnimation>> {
    let same = |a: &&Rc<TotemAnimation>| a.name.eq_ignore_ascii_case(name);
    self.animations.iter().find(same)
  }

  /// The number of the turn, from 0, at which the animation `name` plays,
  /// or `None` when the packs bring none of that name.
  pub fn turn_of(&self, name: &str) -> Option<usize> {
    self.animations.iter().position(|a| a.name == name)
  }

  /// The animation of the turn `turn`, counted from 0. After the last
  /// animation the first one comes again, and without any the game's own
  /// takes every turn.
  pub fn at_turn(&self, turn: usize) -> &Rc<TotemAnimation> {
    if self.animations.is_empty() {
      &self.own
    } else {
      &self.animations[turn % self.animations.len()]
    }
  }
}

/// The library without packs: only the game's own animation plays.
impl Default for TotemLibrary {
  fn default() -> TotemLibrary {
    TotemLibrary::new(Vec::new(), Vec::new())
  }
}

/// What the order of the turns goes by: the numbered animations first, by
/// their number and then by their name.
fn place(animation: &TotemAnimation) -> (bool, Option<i64>, &str) {
  let name = animation.name.as_str();
  (animation.order.is_none(), animation.order, name)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::totem::{TotemFrames, TotemTrack};

  /// An animation called `name` at the place `order`.
  fn named(name: &str, order: Option<i64>) -> TotemAnimation {
    let frames = TotemFrames::Files(Vec::new());
    let mut animation = TotemAnimation::new(name, frames);
    animation.order = order;
    animation
  }

  /// The names of the turns of `library`, from the first, `count` of them.
  fn turns(library: &TotemLibrary, count: usize) -> Vec<&str> {
    (0..count)
      .map(|turn| library.at_turn(turn).name.as_str())
      .collect()
  }

  #[test]
  fn r580_the_turns_go_by_number_then_name_and_start_over() {
    let animations = vec![
      named("b", None),
      named("d", Some(2)),
      named("a", None),
      named("c", Some(2)),
      named("e", Some(-1)),
    ];
    let library = TotemLibrary::new(animations, Vec::new());
    let wanted = ["e", "c", "d", "a", "b", "e", "c"];
    assert_eq!(turns(&library, 7), wanted);
    assert_eq!(library.turn_of("a"), Some(3));
    assert_eq!(library.turn_of("z"), None);
    assert!(library.faults().is_empty());
  }

  #[test]
  fn r580_without_packs_the_built_in_animation_takes_every_turn() {
    let library = TotemLibrary::default();
    assert!(library.animations().is_empty());
    assert_eq!(turns(&library, 2), ["built_in", "built_in"]);
    assert!(library.named("built_in").is_none());
  }

  #[test]
  fn r580_a_name_is_found_in_any_case_and_only_once() {
    let animations = vec![
      named("Dance", Some(1)),
      named("dance", None),
      named("a\nb", None),
    ];
    let library = TotemLibrary::new(animations, Vec::new());
    let found = library.named("dANCE").expect("the first one");
    assert_eq!(found.order, Some(1));
    assert_eq!(library.animations().len(), 1);
    let names: Vec<&str> =
      library.faults().iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["dance", "a\\nb"]);
  }

  #[test]
  fn r580_a_clip_that_does_not_load_is_taken_out_with_its_reason() {
    let track = |file: &str| TotemTrack {
      file: PathBuf::from(file),
      volume: 1.0,
      pitch: 1.0,
      weight: 1,
    };
    let mut first = named("a", Some(1));
    first.tracks = vec![track("bad"), track("good"), track("bad")];
    let mut second = named("b", Some(2));
    second.tracks = vec![track("bad")];
    let mut library = TotemLibrary::new(vec![first, second], Vec::new());
    let mut asked = 0;
    library.check_tracks(|file| {
      asked += 1;
      if file == Path::new("good") {
        Ok(())
      } else {
        Err(format!("{} is no clip", file.display()))
      }
    });
    assert_eq!(asked, 3, "once for each clip of an animation");
    let animations = library.animations();
    assert_eq!(animations.len(), 2, "both still play");
    assert_eq!(animations[0].tracks, [track("good")]);
    assert!(animations[1].tracks.is_empty());
    let faults: Vec<String> = library
      .faults()
      .iter()
      .map(|f| format!("{}: {}", f.name, f.reason))
      .collect();
    assert_eq!(faults, ["a: bad is no clip", "b: bad is no clip"]);
  }
}
