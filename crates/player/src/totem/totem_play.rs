//! TotemPlay: one pop that is running, on the clock of the game (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::rc::Rc;

use super::{TotemAnimation, TotemCue, TotemView};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One pop of a totem that is running: its animation, and its age in ticks
/// of the game.
#[derive(Clone, Debug)]
pub struct TotemPlay {
  /// The animation that runs.
  animation: Rc<TotemAnimation>,
  /// The game's own animation, when it runs beside that of a pack.
  item: Option<Rc<TotemAnimation>>,
  /// The side that a flight swings out to, 1 or -1.
  side: f32,
  /// The ticks since the pop.
  age: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemPlay {
  /// A pop that begins now and shows `animation`. `own` is the game's own
  /// animation, which runs beside one that does not hide it, and `side`
  /// is 1 or -1, the side that a flight swings out to.
  pub fn new(
    animation: Rc<TotemAnimation>,
    own: &Rc<TotemAnimation>,
    side: f32,
  ) -> TotemPlay {
    let item = if animation.hide_vanilla_item {
      None
    } else {
      Some(Rc::clone(own))
    };
    TotemPlay {
      animation,
      item,
      side,
      age: 0,
    }
  }

  /// The animation that runs.
  pub fn animation(&self) -> &Rc<TotemAnimation> {
    &self.animation
  }

  /// Goes on by one tick.
  pub fn advance(&mut self) {
    self.age = self.age.saturating_add(1);
  }

  /// Whether the pop is over: no picture is left, and the opening sound
  /// has faded out. The sound of an animation may run on by itself.
  pub fn is_over(&self) -> bool {
    let item = self.item.as_ref().map_or(0, |a| a.duration_ticks);
    let faded = if self.fades() {
      let shown = &self.animation;
      shown.vanilla_sound_ticks + shown.vanilla_sound_fade_ticks
    } else {
      0
    };
    self.age >= self.animation.duration_ticks.max(item).max(faded)
  }

  /// What this tick asks of the sounds. The tick of the pop itself asks
  /// for those that start with it.
  ///
  /// The game's own sound plays when the animation does not mute it, or
  /// when it opens with it. APPROX: an animation that opens with it and
  /// does not mute it lets it play to its end, with no fade.
  pub fn cues(&self) -> Vec<TotemCue> {
    let shown = &self.animation;
    let opening = shown.vanilla_sound_ticks;
    let mut cues = Vec::new();
    if self.age == 0 && (!shown.mute_vanilla_sound || opening > 0) {
      cues.push(TotemCue::OwnStarts);
    }
    let fade = shown.vanilla_sound_fade_ticks;
    if self.fades() && self.age >= opening && self.age <= opening + fade {
      let gone = self.age - opening;
      let level = if gone >= fade {
        0.0
      } else {
        1.0 - gone as f32 / fade as f32
      };
      cues.push(TotemCue::OwnLevel(level));
    }
    if self.age == opening && opening < shown.duration_ticks {
      cues.push(TotemCue::TrackStarts);
    }
    if self.age == shown.duration_ticks && shown.stop_sound_at_end {
      cues.push(TotemCue::TrackStops);
    }
    cues
  }

  /// The pictures to draw, the farthest one first, with the share
  /// `partial` of the running tick gone. There are none once the last
  /// picture is over, and two while the game's own totem flies behind the
  /// animation of a pack.
  pub fn views(&self, partial: f32) -> Vec<TotemView<'_>> {
    let mut views = Vec::new();
    for animation in self.item.iter().chain(Some(&self.animation)) {
      if self.age < animation.duration_ticks {
        views.push(TotemView {
          animation,
          elapsed: self.age as f32 + partial,
          side: self.side,
        });
      }
    }
    views
  }

  /// Whether the game's own sound opens the animation and fades out.
  fn fades(&self) -> bool {
    self.animation.mute_vanilla_sound
      && self.animation.vanilla_sound_ticks > 0
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::totem::TotemFrames;

  /// An animation with the defaults and `ticks` ticks.
  fn plain(ticks: u32) -> TotemAnimation {
    let frames = TotemFrames::Files(Vec::new());
    let mut animation = TotemAnimation::new("x", frames);
    animation.duration_ticks = ticks;
    animation
  }

  /// The cues of a pop of `animation`, with the tick each comes at, until
  /// it is over.
  fn cues(animation: TotemAnimation) -> Vec<(u32, TotemCue)> {
    let own = Rc::new(TotemAnimation::built_in());
    let mut play = TotemPlay::new(Rc::new(animation), &own, 1.0);
    let mut all = Vec::new();
    loop {
      all.extend(play.cues().into_iter().map(|cue| (play.age, cue)));
      if play.is_over() {
        return all;
      }
      play.advance();
    }
  }

  #[test]
  fn r580_the_built_in_pop_sounds_once_and_lasts_40_ticks() {
    let own = Rc::new(TotemAnimation::built_in());
    let mut play = TotemPlay::new(Rc::clone(&own), &own, 1.0);
    assert_eq!(play.cues()[0], TotemCue::OwnStarts);
    for _ in 0..39 {
      play.advance();
      assert!(!play.is_over());
    }
    let views = play.views(0.5);
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].elapsed, 39.5);
    play.advance();
    assert!(play.is_over());
    assert!(play.views(0.0).is_empty());
  }

  #[test]
  fn r580_a_muted_pop_plays_only_the_sound_of_its_animation() {
    let wanted = vec![(0, TotemCue::TrackStarts), (3, TotemCue::TrackStops)];
    assert_eq!(cues(plain(3)), wanted);
    let mut runs_on = plain(3);
    runs_on.stop_sound_at_end = false;
    assert_eq!(cues(runs_on), vec![(0, TotemCue::TrackStarts)]);
  }

  #[test]
  fn r580_the_opening_sound_fades_under_the_sound_of_the_animation() {
    let mut a = plain(5);
    a.vanilla_sound_ticks = 2;
    a.vanilla_sound_fade_ticks = 4;
    let wanted = vec![
      (0, TotemCue::OwnStarts),
      (2, TotemCue::OwnLevel(1.0)),
      (2, TotemCue::TrackStarts),
      (3, TotemCue::OwnLevel(0.75)),
      (4, TotemCue::OwnLevel(0.5)),
      (5, TotemCue::OwnLevel(0.25)),
      (5, TotemCue::TrackStops),
      // The pictures are over, and the fade is not.
      (6, TotemCue::OwnLevel(0.0)),
    ];
    assert_eq!(cues(a.clone()), wanted);
    // Without ticks for the fade the sound is cut.
    a.vanilla_sound_fade_ticks = 0;
    assert_eq!(cues(a.clone())[1], (2, TotemCue::OwnLevel(0.0)));
    // And one that is not muted plays to its end.
    a.mute_vanilla_sound = false;
    let wanted = vec![
      (0, TotemCue::OwnStarts),
      (2, TotemCue::TrackStarts),
      (5, TotemCue::TrackStops),
    ];
    assert_eq!(cues(a), wanted);
  }

  #[test]
  fn r580_a_pack_may_let_the_totem_fly_behind_its_pictures() {
    let mut a = plain(10);
    a.hide_vanilla_item = false;
    let own = Rc::new(TotemAnimation::built_in());
    let mut play = TotemPlay::new(Rc::new(a), &own, -1.0);
    let names: Vec<&str> = play
      .views(0.0)
      .iter()
      .map(|view| view.animation.name.as_str())
      .collect();
    assert_eq!(names, ["built_in", "x"]);
    for _ in 0..10 {
      play.advance();
    }
    assert!(!play.is_over(), "the totem still flies");
    let views = play.views(0.0);
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].animation.name, "built_in");
    assert_eq!((views[0].elapsed, views[0].side), (10.0, -1.0));
  }
}
