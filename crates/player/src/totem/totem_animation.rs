//! TotemAnimation: one animation of a totem's pop, with every field of its
//! file (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, TICKS_PER_SECOND};

use super::{
  TotemFrames, TotemKeyframe, TotemMotion, TotemSource, TotemTrack,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name of the game's own animation, which plays when no pack brings
/// one.
const BUILT_IN_NAME: &str = "built_in";

/// The ticks of an animation whose file does not say, and of the game's
/// own (the README, `duration_ticks`).
const DURATION_TICKS: u32 = 40;

/// The pictures in a second of an animation whose file does not say (the
/// README, `fps`).
const FPS: f32 = 20.0;

/// The ticks in which the game's own sound fades out where the file does
/// not say (the README, `vanilla_sound_fade_ticks`).
const FADE_TICKS: u32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One animation of a totem's pop: the fields of its file, as the README
/// lists them under `totem_animations/NAME.json`.
///
/// The files of the pictures and of the sounds are only named here. Who
/// draws the animation loads the pictures of `frames`, and who reads the
/// packs puts the files of `sound` in `tracks`.
#[derive(Clone, Debug, PartialEq)]
pub struct TotemAnimation {
  /// The name: that of the file, without its ending.
  pub name: String,
  /// The place in the order of the pops, lowest first, or `None` for a
  /// place after all numbered ones.
  pub order: Option<i64>,
  /// How long the animation lasts, in ticks. It is at least 1.
  pub duration_ticks: u32,
  /// The pictures.
  pub frames: TotemFrames,
  /// The pictures shown in a second. It is above 0.
  pub fps: f32,
  /// Whether the pictures start over when they run out before the end;
  /// otherwise the last one stays.
  pub loop_frames: bool,
  /// The width of the drawn picture over its height, or `None` for that
  /// of the first picture.
  pub aspect_ratio: Option<f32>,
  /// The full name of the sound event, or `None` for no sound.
  pub sound: Option<String>,
  /// The volume slider of the sound.
  pub sound_source: TotemSource,
  /// The volume of the sound, from 0 to 1.
  pub sound_volume: f32,
  /// The pitch of the sound. It is above 0.
  pub sound_pitch: f32,
  /// Whether the sound is cut off when the animation ends.
  pub stop_sound_at_end: bool,
  /// Whether the game's own flight of the totem is left out.
  pub hide_vanilla_item: bool,
  /// Whether the game's own particles are left out. The game has no
  /// particles, so it changes nothing yet.
  pub hide_vanilla_particles: bool,
  /// Whether the game's own totem sound is left out.
  pub mute_vanilla_sound: bool,
  /// When above 0, the animation opens with the game's own sound: it
  /// plays for these ticks and fades out, and the sound and the pictures
  /// of the animation start after them.
  pub vanilla_sound_ticks: u32,
  /// The ticks in which the opening sound fades out.
  pub vanilla_sound_fade_ticks: u32,
  /// How the picture moves.
  pub motion: TotemMotion,
  /// The opacity of the whole animation, from 0 to 1.
  pub alpha: f32,
  /// The size of the picture under the flight of the totem, as a share of
  /// the usual one.
  pub size_scale: f32,
  /// Whether the file asks for the player's face on the pictures. The
  /// face is not drawn yet (a gap): the animation plays without it.
  pub player_face: bool,
  /// The clip files of `sound`, one of which plays. The file of an
  /// animation does not name them, so they are empty until the reader of
  /// the packs has found them.
  pub tracks: Vec<TotemTrack>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemAnimation {
  /// The animation `name` with the pictures `frames` and the README's
  /// default for every other field. APPROX: the README names no default
  /// for `keyframes`, so an animation without any stands still where the
  /// first keyframe's defaults put it.
  pub fn new(name: &str, frames: TotemFrames) -> TotemAnimation {
    TotemAnimation {
      name: name.to_string(),
      order: None,
      duration_ticks: DURATION_TICKS,
      frames,
      fps: FPS,
      loop_frames: true,
      aspect_ratio: None,
      sound: None,
      sound_source: TotemSource::Player,
      sound_volume: 1.0,
      sound_pitch: 1.0,
      stop_sound_at_end: true,
      hide_vanilla_item: true,
      hide_vanilla_particles: false,
      mute_vanilla_sound: true,
      vanilla_sound_ticks: 0,
      vanilla_sound_fade_ticks: FADE_TICKS,
      motion: TotemMotion::Keyframes(vec![TotemKeyframe::FIRST]),
      alpha: 1.0,
      size_scale: 1.0,
      player_face: false,
      tracks: Vec::new(),
    }
  }

  /// The game's own animation: the picture of the totem flies at the
  /// viewer for 40 ticks, with the game's own sound.
  pub fn built_in() -> TotemAnimation {
    TotemAnimation {
      motion: TotemMotion::Flight,
      mute_vanilla_sound: false,
      ..TotemAnimation::new(BUILT_IN_NAME, TotemFrames::Item)
    }
  }

  /// The width of the drawn picture over its height, for a first picture
  /// of `width` by `height` texels.
  ///
  /// # Panics
  ///
  /// When the picture has no texels.
  pub fn aspect(&self, width: u32, height: u32) -> f32 {
    assert!(width > 0 && height > 0, "a picture has texels");
    self.aspect_ratio.unwrap_or(width as f32 / height as f32)
  }

  /// Which of the `count` pictures shows `elapsed` ticks after the start,
  /// counted from 0. The first one is held through the ticks of the
  /// opening sound.
  ///
  /// # Panics
  ///
  /// When `count` is 0.
  pub fn frame_at(&self, elapsed: f32, count: usize) -> usize {
    assert!(count > 0, "an animation has a picture");
    let running = (elapsed - self.vanilla_sound_ticks as f32).max(0.0);
    let index = (running * self.fps / TICKS_PER_SECOND as f32) as usize;
    if self.loop_frames {
      index % count
    } else {
      index.min(count - 1)
    }
  }

  /// The clip that plays as the `pick`-th sound of the session, each as
  /// often as its weight says, or `None` without clips.
  ///
  /// A mix of `pick` decides. Where the game's own sound opens the
  /// animation, `pick` grows by two from pop to pop, and its remainder
  /// alone would give the same one of two clips every time.
  pub fn track_at(&self, pick: u64) -> Option<&TotemTrack> {
    let all: u64 = self.tracks.iter().map(|t| u64::from(t.weight)).sum();
    let mut left = mix64(pick).checked_rem(all)?;
    self.tracks.iter().find(|track| {
      let weight = u64::from(track.weight);
      let here = left < weight;
      left = left.saturating_sub(weight);
      here
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// An animation with the defaults.
  fn plain() -> TotemAnimation {
    TotemAnimation::new("x", TotemFrames::Files(Vec::new()))
  }

  #[test]
  fn r580_the_defaults_are_those_of_the_readme() {
    let a = plain();
    assert_eq!((a.order, a.duration_ticks, a.fps), (None, 40, 20.0));
    assert!(a.loop_frames && a.stop_sound_at_end);
    assert!(a.hide_vanilla_item && a.mute_vanilla_sound);
    assert!(!a.hide_vanilla_particles && !a.player_face);
    assert!(a.aspect_ratio.is_none() && a.sound.is_none());
    assert_eq!(a.sound_source, TotemSource::Player);
    assert_eq!((a.sound_volume, a.sound_pitch), (1.0, 1.0));
    assert_eq!(a.vanilla_sound_ticks, 0);
    assert_eq!(a.vanilla_sound_fade_ticks, 20);
    assert_eq!((a.alpha, a.size_scale), (1.0, 1.0));
    assert_eq!(a.motion.name(), "keyframes");
  }

  #[test]
  fn r580_the_built_in_animation_is_the_flight_of_the_item() {
    let a = TotemAnimation::built_in();
    assert_eq!(a.frames, TotemFrames::Item);
    assert_eq!(a.motion, TotemMotion::Flight);
    assert_eq!(a.duration_ticks, 40);
    assert!(!a.mute_vanilla_sound, "it has the game's own sound");
  }

  #[test]
  fn r580_the_first_picture_gives_the_shape_unless_the_file_does() {
    let mut a = plain();
    assert_eq!(a.aspect(182, 256), 182.0 / 256.0);
    a.aspect_ratio = Some(1.5);
    assert_eq!(a.aspect(182, 256), 1.5);
  }

  #[test]
  fn r580_the_pictures_follow_their_rate_and_loop_or_hold() {
    let mut a = plain();
    // One picture a tick at 20 a second.
    assert_eq!(a.frame_at(0.0, 3), 0);
    assert_eq!(a.frame_at(1.9, 3), 1);
    assert_eq!(a.frame_at(3.0, 3), 0, "it starts over");
    a.loop_frames = false;
    assert_eq!(a.frame_at(30.0, 3), 2, "the last one stays");
    // At 6 a second a picture takes three ticks and a third.
    a.fps = 6.0;
    assert_eq!(a.frame_at(3.3, 3), 0);
    assert_eq!(a.frame_at(3.4, 3), 1);
    assert_eq!(a.frame_at(10.0, 9), 3);
  }

  #[test]
  fn r580_the_first_picture_waits_for_the_opening_sound() {
    let mut a = plain();
    a.vanilla_sound_ticks = 8;
    assert_eq!(a.frame_at(8.9, 5), 0);
    assert_eq!(a.frame_at(9.0, 5), 1);
  }

  #[test]
  fn r580_every_clip_is_heard_as_often_as_its_weight_says() {
    let mut a = plain();
    assert!(a.track_at(1).is_none(), "it has no clip");
    for (file, weight) in [("one", 1), ("two", 3)] {
      a.tracks.push(TotemTrack {
        file: file.into(),
        volume: 1.0,
        pitch: 1.0,
        weight,
      });
    }
    // Every second count, as in pops that open with the game's own sound.
    let heavy = (1..=400_u64)
      .map(|pop| a.track_at(pop * 2).expect("a clip"))
      .filter(|track| track.weight == 3)
      .count();
    assert!((270..=330).contains(&heavy), "{heavy} of 400, not about 300");
  }
}
