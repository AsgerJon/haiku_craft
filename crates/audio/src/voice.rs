//! Voice: a sound that plays, as the game holds it (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use crate::heard::Heard;
use crate::hearing::Hearing;
use crate::sound_volumes::SoundVolumes;
use crate::voice_call::VoiceCall;
use crate::voice_desk::VoiceDesk;
use crate::voice_line::VoiceLine;
use crate::voice_place::VoicePlace;
use crate::voice_source::VoiceSource;
use crate::volume_slider::VolumeSlider;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sound that plays, as the game holds it: where it comes from, and the
/// line to its `VoiceSource` on the audio thread.
pub(crate) struct Voice {
  /// Where it comes from.
  pub(crate) place: VoicePlace,
  /// Its gain at the source, without its volume slider.
  gain: f32,
  /// The volume slider that it goes by (R609).
  slider: VolumeSlider,
  /// The share of its gain that a sound of the player himself is set to.
  part: f32,
  /// The distance in blocks at which it falls silent.
  range: f64,
  /// Whether it is one of the player's own (`VoiceCall::own`).
  pub(crate) own: bool,
  /// Its level in the louder ear when it was last looked at, 0 out of range.
  pub(crate) loud: f32,
  /// The line to its source.
  line: Arc<VoiceLine>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Voice {
  /// Starts the sound `call`, which is heard as `heard` now, its gain and
  /// the level of its volume slider in it.
  pub(crate) fn start(
    call: VoiceCall,
    heard: Heard,
    desk: &Arc<VoiceDesk>,
  ) -> (Voice, VoiceSource) {
    let line = Arc::new(VoiceLine::new(heard));
    let source = VoiceSource::new(
      call.samples,
      call.pitch,
      Arc::clone(&line),
      Arc::clone(desk),
    );
    let voice = Voice {
      place: call.place,
      gain: call.gain,
      slider: call.slider,
      part: 1.0,
      range: call.range,
      own: call.own,
      loud: heard.loudness(),
      line,
    };
    (voice, source)
  }

  /// Has the voice be heard from where its source is now, at the level that
  /// its slider of `volumes` gives now.
  pub(crate) fn follow(
    &mut self,
    hearing: &Hearing<'_>,
    volumes: &SoundVolumes,
  ) {
    let level = volumes.level(self.slider);
    let heard = hearing.hear(&mut self.place, self.range);
    let heard = heard.map(|heard| heard.scaled(self.gain).raised(level));
    self.loud = heard.map_or(0.0, Heard::loudness);
    self.line.set(heard);
  }

  /// Has a sound that the player hears of himself play at the share `level`
  /// of its gain, and at that of its slider of `volumes`.
  pub(crate) fn set_level(&mut self, level: f32, volumes: &SoundVolumes) {
    self.part = level;
    self.refresh(volumes);
  }

  /// Has a sound that the player hears of himself go by its slider of
  /// `volumes` now, at the share of its gain that it was set to (R609).
  pub(crate) fn refresh(&self, volumes: &SoundVolumes) {
    let heard = Heard::OWN.scaled(self.gain * self.part);
    self.line.set(Some(heard.raised(volumes.level(self.slider))));
  }

  /// Has the voice fall silent and end, within some 40 ms.
  pub(crate) fn end(&self) {
    self.line.end();
  }

  /// Whether the voice has ended.
  pub(crate) fn is_over(&self) -> bool {
    self.line.is_over()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
