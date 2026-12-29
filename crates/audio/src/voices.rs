//! Voices: every sound that plays, but for the loops (architecture R608).
//!
//! A tick asks for a sound with `request`, and the frame that it belongs to
//! starts it with `follow`. `follow` works out anew how each voice is heard
//! from where the player is and looks in that frame, and tells it through
//! the atomics of its line. So a creeper that hisses is heard from its own
//! side while the player turns and while it runs.
//!
//! WHAT IT COSTS, by estimate and not measured: for each voice in a frame a
//! look at one entity, some 60 multiplications and four stores, 0.1 to 0.3
//! microseconds, so less than 10 for all 32.
//!
//! No device is needed here: `follow` hands out the sources that begin, and
//! `DeviceOutput` gives them to the mixer.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use crate::heard::Heard;
use crate::hearing::Hearing;
use crate::sound_group::SoundGroup;
use crate::sound_volumes::SoundVolumes;
use crate::totem_voice::TotemVoice;
use crate::voice::Voice;
use crate::voice_call::VoiceCall;
use crate::voice_desk::VoiceDesk;
use crate::voice_place::VoicePlace;
use crate::voice_source::VoiceSource;
use crate::volume_slider::VolumeSlider;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most voices at once (APPROX, own value, R608; L6263 names a limit and
/// no count). One that gives way to another fades beside it for some 40 ms.
/// The loops and the two sounds of a totem do not count.
const MOST_VOICES: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every sound that plays, but for the loops.
pub(crate) struct Voices {
  /// What holds for all of them.
  desk: Arc<VoiceDesk>,
  /// The places of the volume sliders (R609).
  volumes: SoundVolumes,
  /// The sounds that were asked for since the last frame.
  calls: Vec<VoiceCall>,
  /// The voices that play or are held, at most `MOST_VOICES`.
  playing: Vec<Voice>,
  /// The sounds of a totem's pop, by `TotemVoice::index` (R580).
  totem: [Option<Voice>; TotemVoice::COUNT],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Voices {
  /// No voice, and every one to come at its full loudness.
  pub(crate) fn new() -> Voices {
    Voices {
      desk: Arc::new(VoiceDesk::new()),
      volumes: SoundVolumes::default(),
      calls: Vec::new(),
      playing: Vec::new(),
      totem: [None, None],
    }
  }

  /// Asks for a sound, which the next `follow` starts.
  pub(crate) fn request(&mut self, call: VoiceCall) {
    self.calls.push(call);
  }

  /// Lets every voice follow its source and the player, and starts the
  /// sounds that were asked for and are in range, but for those whose volume
  /// slider is at 0 (L6259; R609). Returns their sources for the device.
  pub(crate) fn follow(
    &mut self,
    hearing: &Hearing<'_>,
  ) -> Vec<VoiceSource> {
    self.playing.retain(|voice| !voice.is_over());
    for voice in &mut self.playing {
      voice.follow(hearing, &self.volumes);
    }
    let mut sources = Vec::new();
    for mut call in std::mem::take(&mut self.calls) {
      let level = self.volumes.level(call.slider);
      if level <= 0.0 {
        continue;
      }
      let Some(heard) = hearing.hear(&mut call.place, call.range) else {
        continue;
      };
      let heard = heard.scaled(call.gain).raised(level);
      if !self.make_room(heard.loudness(), call.own) {
        continue;
      }
      let (voice, source) = Voice::start(call, heard, &self.desk);
      self.playing.push(voice);
      sources.push(source);
    }
    sources
  }

  /// Whether there is room for a voice as loud as `loud`. With as many as
  /// there may be the quietest one ends for it, unless it is louder than the
  /// new one. One of the player's own never gives way, and to one of his own
  /// every other does.
  fn make_room(&mut self, loud: f32, own: bool) -> bool {
    if self.playing.len() < MOST_VOICES {
      return true;
    }
    let others = self.playing.iter().enumerate().filter(|(_, v)| !v.own);
    let quietest = others.min_by(|(_, a), (_, b)| a.loud.total_cmp(&b.loud));
    let Some((place, voice)) = quietest else {
      return false;
    };
    if !own && voice.loud >= loud {
      return false;
    }
    voice.end();
    self.playing.swap_remove(place);
    true
  }

  /// Ends every voice that does not come from the player himself, and
  /// forgets what was asked for: what lies in a dimension that he leaves.
  pub(crate) fn leave_places(&mut self) {
    self.calls.retain(|call| call.place.is_own());
    self.playing.retain(|voice| {
      let stays = voice.place.is_own();
      if !stays {
        voice.end();
      }
      stays
    });
  }

  /// Ends every voice but those of a totem, and forgets what was asked for.
  pub(crate) fn end_all(&mut self) {
    self.calls.clear();
    for voice in self.playing.drain(..) {
      voice.end();
    }
  }

  /// Holds every voice where it is, that of a totem too, or lets them go on.
  pub(crate) fn hold(&self, held: bool) {
    self.desk.hold(held);
  }

  /// Sets the places of the volume sliders. The voices that play go by
  /// them from the next `follow` on, and those of a totem, which no frame
  /// touches, at once (R609).
  pub(crate) fn set_volumes(&mut self, volumes: SoundVolumes) {
    self.volumes = volumes;
    for voice in self.totem.iter().flatten() {
      voice.refresh(&self.volumes);
    }
  }

  /// The places of the volume sliders.
  pub(crate) fn volumes(&self) -> &SoundVolumes {
    &self.volumes
  }

  /// Sets the share of its loudness that every voice has, held to 0 to 1.
  pub(crate) fn set_share(&self, share: f32) {
    self.desk.set_share(share);
  }

  /// The share of its loudness that every voice has.
  pub(crate) fn share(&self) -> f32 {
    self.desk.share()
  }

  /// Starts `samples` as the sound `totem` of a totem's pop, at `pitch` and
  /// `gain` and in both ears, in place of the one that it played (R580). It
  /// goes by the volume slider of `group` (R609).
  pub(crate) fn start_totem(
    &mut self,
    totem: TotemVoice,
    group: SoundGroup,
    samples: Arc<[f32]>,
    pitch: f32,
    gain: f32,
  ) -> VoiceSource {
    let place = VoicePlace::Own(0.0);
    let slider = VolumeSlider::Group(group);
    let call = VoiceCall {
      samples,
      pitch,
      gain,
      slider,
      range: f64::INFINITY,
      place,
      own: true,
    };
    let level = self.volumes.level(slider);
    let heard = Heard::OWN.scaled(gain).raised(level);
    let (voice, source) = Voice::start(call, heard, &self.desk);
    self.set_totem_level(totem, 0.0);
    self.totem[totem.index()] = Some(voice);
    source
  }

  /// Sets a sound of a totem's pop to the share `level` of its level, or
  /// ends it at 0 (R580).
  pub(crate) fn set_totem_level(&mut self, totem: TotemVoice, level: f32) {
    let slot = &mut self.totem[totem.index()];
    if level > 0.0 {
      if let Some(voice) = slot {
        voice.set_level(level.min(1.0), &self.volumes);
      }
    } else if let Some(voice) = slot.take() {
      voice.end();
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::MobKind;
  use haiku_core::{EntityId, Vec3};

  use super::*;
  use crate::listener::Listener;
  use crate::SAMPLE_RATE_HZ;

  /// The creature of the tests.
  const CREEPER: EntityId = EntityId(9);

  /// A sound of a second from `place`, at the gain `gain`.
  fn sound(place: VoicePlace, gain: f32) -> VoiceCall {
    VoiceCall {
      samples: Arc::from(vec![1.0_f32; SAMPLE_RATE_HZ as usize]),
      pitch: 1.0,
      gain,
      slider: VolumeSlider::Group(SoundGroup::Blocks),
      range: 16.0,
      place,
      own: place.is_own(),
    }
  }

  /// A frame of a player who stands at the origin and looks along `yaw`,
  /// while the creature is at `creeper`. Returns the sources that begin.
  fn frame(
    voices: &mut Voices,
    yaw: f32,
    creeper: Option<Vec3>,
  ) -> Vec<VoiceSource> {
    voices.follow(&Hearing {
      listener: Listener::new(Vec3::ZERO, yaw),
      entity: &|id: EntityId| creeper.filter(|_| id == CREEPER),
      seen: &|at: Vec3| at,
    })
  }

  /// The levels in the left and in the right ear 50 ms further on.
  fn listen(source: &mut VoiceSource) -> (f32, f32) {
    let mut heard = (0.0, 0.0);
    for _ in 0..SAMPLE_RATE_HZ / 20 {
      let left = source.next().expect("it plays on");
      heard = (left, source.next().expect("two ears"));
    }
    heard
  }

  /// Runs `source` to its end.
  fn run_out(source: VoiceSource) {
    assert!(source.count() > 0);
  }

  #[test]
  fn r608_a_hiss_changes_its_side_while_the_player_turns_and_it_runs() {
    let mut voices = Voices::new();
    let left = Vec3::new(4.0, 0.0, 0.0);
    voices.request(sound(VoicePlace::Entity(CREEPER, left), 1.0));
    let mut sources = frame(&mut voices, 0.0, Some(left));
    let mut hiss = sources.pop().expect("it begins with the frame");
    assert!(sources.is_empty());
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let (l, r) = listen(&mut hiss);
    assert!(near(l, 0.75) && near(r, 0.1875), "at his left: {l} {r}");
    // He turns round, and hears the same hiss at his right.
    assert!(frame(&mut voices, 180.0, Some(left)).is_empty());
    let (l, r) = listen(&mut hiss);
    assert!(near(l, 0.1875) && near(r, 0.75), "at his right: {l} {r}");
    // It comes nearer, and is louder.
    let close = Vec3::new(1.0, 0.0, 0.0);
    frame(&mut voices, 180.0, Some(close));
    let (_, r) = listen(&mut hiss);
    assert!(near(r, 0.9375), "3 blocks nearer: {r}");
    // It is gone, and its hiss stays; he turns back, and it is at his left.
    frame(&mut voices, 0.0, None);
    let (l, _) = listen(&mut hiss);
    assert!(near(l, 0.9375), "where it was: {l}");
    assert_eq!(voices.playing[0].place, VoicePlace::At(close));
  }

  #[test]
  fn r608_what_is_out_of_range_does_not_begin_and_may_come_back() {
    let mut voices = Voices::new();
    let far = Vec3::new(0.0, 0.0, 17.0);
    voices.request(sound(VoicePlace::At(far), 1.0));
    assert!(frame(&mut voices, 0.0, None).is_empty());
    assert!(voices.playing.is_empty() && voices.calls.is_empty());
    let near = Vec3::new(0.0, 0.0, 8.0);
    voices.request(sound(VoicePlace::Entity(CREEPER, near), 1.0));
    let mut hiss = frame(&mut voices, 0.0, Some(near));
    assert_eq!(hiss.len(), 1);
    frame(&mut voices, 0.0, Some(far));
    assert!(listen(&mut hiss[0]).0 < 1e-3, "it has run off");
    frame(&mut voices, 0.0, Some(near));
    assert!(listen(&mut hiss[0]).0 > 0.3, "and is back");
  }

  #[test]
  fn r608_a_voice_that_has_ended_is_let_go() {
    let mut voices = Voices::new();
    voices.request(sound(VoicePlace::Own(0.0), 1.0));
    for source in frame(&mut voices, 0.0, None) {
      assert_eq!(voices.playing.len(), 1);
      run_out(source);
    }
    frame(&mut voices, 0.0, None);
    assert!(voices.playing.is_empty());
  }

  #[test]
  fn r608_the_quietest_gives_way_and_never_one_of_the_players_own() {
    let mut voices = Voices::new();
    let at = |z: f64| VoicePlace::At(Vec3::new(0.0, 0.0, z));
    // The player's own is the quietest of all.
    voices.request(sound(VoicePlace::Own(0.0), 0.01));
    for _ in 1..MOST_VOICES {
      voices.request(sound(at(8.0), 1.0));
    }
    assert_eq!(frame(&mut voices, 0.0, None).len(), MOST_VOICES);
    let far = |voices: &Voices, z: f64| {
      voices.playing.iter().filter(|v| v.place == at(z)).count()
    };
    // One that is farther off is not started.
    voices.request(sound(at(12.0), 1.0));
    assert!(frame(&mut voices, 0.0, None).is_empty());
    // One that is nearer takes the place of another.
    voices.request(sound(at(4.0), 1.0));
    assert_eq!(frame(&mut voices, 0.0, None).len(), 1);
    assert_eq!(voices.playing.len(), MOST_VOICES);
    assert_eq!((far(&voices, 4.0), far(&voices, 8.0)), (1, 30));
    // One of his own always finds a place, however quiet it is, until all
    // are his.
    for own in 2..=MOST_VOICES {
      voices.request(sound(VoicePlace::Own(0.0), 0.01));
      assert_eq!(frame(&mut voices, 0.0, None).len(), 1, "own {own}");
      assert_eq!(voices.playing.len(), MOST_VOICES);
    }
    voices.request(sound(at(0.0), 1.0));
    voices.request(sound(VoicePlace::Own(0.0), 1.0));
    assert!(frame(&mut voices, 0.0, None).is_empty());
  }

  #[test]
  fn r608_a_change_of_dimension_ends_what_lies_in_the_old_one() {
    let mut voices = Voices::new();
    let here = Vec3::new(0.0, 0.0, 2.0);
    let places = [
      VoicePlace::At(here),
      VoicePlace::Entity(CREEPER, here),
      VoicePlace::Toward(here, 6.0),
      VoicePlace::Own(1.6),
    ];
    for place in places {
      voices.request(sound(place, 1.0));
    }
    let sources = frame(&mut voices, 0.0, Some(here));
    assert_eq!(sources.len(), 4);
    voices.request(sound(VoicePlace::At(here), 1.0));
    voices.leave_places();
    assert_eq!(voices.playing.len(), 1);
    assert!(voices.playing[0].own && voices.calls.is_empty());
    let second = SAMPLE_RATE_HZ as usize;
    let to_the_end: Vec<bool> = sources
      .into_iter()
      .map(|source| source.count() == 2 * second)
      .collect();
    assert_eq!(to_the_end, [false, false, false, true]);
  }

  #[test]
  fn r608_leaving_a_world_ends_every_voice() {
    let mut voices = Voices::new();
    voices.request(sound(VoicePlace::Own(0.0), 1.0));
    let mut sources = frame(&mut voices, 0.0, None);
    let hurt = sources.pop().expect("it begins");
    voices.request(sound(VoicePlace::Own(0.0), 1.0));
    // A world is left from the pause menu, which holds its sounds.
    voices.hold(true);
    voices.end_all();
    assert!(voices.playing.is_empty() && voices.calls.is_empty());
    assert!(hurt.count() < SAMPLE_RATE_HZ as usize, "it is cut short");
  }

  #[test]
  fn r580_a_sound_of_a_pop_is_faded_and_ended_while_it_plays() {
    let mut voices = Voices::new();
    let pop = |voices: &mut Voices, gain: f32| {
      let clip = Arc::from(vec![1.0_f32; SAMPLE_RATE_HZ as usize]);
      let players = SoundGroup::Players;
      voices.start_totem(TotemVoice::Own, players, clip, 1.0, gain)
    };
    let full = Heard::OWN.loudness();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let mut first = pop(&mut voices, 0.5);
    let (l, r) = listen(&mut first);
    assert!(near(l, 0.5 * full) && near(r, l), "{l} {r}");
    voices.set_totem_level(TotemVoice::Own, 0.5);
    assert!(near(listen(&mut first).0, 0.25 * full));
    // No frame touches it, and the end of the voices does not either.
    frame(&mut voices, 90.0, None);
    voices.end_all();
    assert!(near(listen(&mut first).0, 0.25 * full));
    // The next one takes its place, and 0 ends that.
    let mut second = pop(&mut voices, 1.0);
    assert!(first.count() < SAMPLE_RATE_HZ as usize / 5);
    assert!(near(listen(&mut second).0, full));
    voices.set_totem_level(TotemVoice::Own, 0.0);
    assert!(second.count() < SAMPLE_RATE_HZ as usize / 5);
    voices.set_totem_level(TotemVoice::Own, 1.0);
  }

  #[test]
  fn r609_a_slider_is_heard_at_once_and_at_0_nothing_begins() {
    let mut voices = Voices::new();
    let at = Vec3::new(0.0, 0.0, 8.0);
    let hiss = || VoiceCall {
      slider: VolumeSlider::Mob(MobKind::Creeper),
      ..sound(VoicePlace::At(at), 1.0)
    };
    voices.request(hiss());
    let mut sources = frame(&mut voices, 0.0, None);
    let mut playing = sources.pop().expect("it begins");
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let whole = listen(&mut playing).0;
    assert!(whole > 0.3, "{whole}");
    // Its own slider, the one of its group and the master, while it plays.
    let mut volumes = SoundVolumes::default();
    for (level, wanted) in [(0.5, 0.5), (0.0, 0.0), (1.5, 1.5)] {
      volumes.set_mob(MobKind::Creeper, level);
      voices.set_volumes(volumes);
      frame(&mut voices, 0.0, None);
      let heard = listen(&mut playing).0;
      assert!(near(heard, wanted * whole), "{level}: {heard}");
    }
    volumes.set_group(SoundGroup::Hostile, 0.0);
    voices.set_volumes(volumes);
    voices.request(hiss());
    voices.request(sound(VoicePlace::At(at), 1.0));
    assert_eq!(frame(&mut voices, 0.0, None).len(), 1, "a block alone");
    assert!(near(listen(&mut playing).0, 0.0), "and the hiss is still");
  }

  #[test]
  fn r609_a_slider_is_heard_in_the_sound_of_a_totem_that_plays() {
    let mut voices = Voices::new();
    let clip = Arc::from(vec![1.0_f32; SAMPLE_RATE_HZ as usize]);
    let (own, players) = (TotemVoice::Own, SoundGroup::Players);
    let mut pop = voices.start_totem(own, players, clip, 1.0, 1.0);
    let full = Heard::OWN.loudness();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(near(listen(&mut pop).0, full));
    voices.set_totem_level(own, 0.5);
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Players, 0.5);
    voices.set_volumes(volumes);
    assert!(near(listen(&mut pop).0, 0.25 * full), "both count");
    volumes.set_group(SoundGroup::Master, 0.0);
    voices.set_volumes(volumes);
    assert!(near(listen(&mut pop).0, 0.0), "off");
    voices.set_volumes(SoundVolumes::default());
    assert!(near(listen(&mut pop).0, 0.5 * full), "and back");
  }

  #[test]
  fn r609_a_raised_voice_beside_the_player_is_held_to_1() {
    let mut voices = Voices::new();
    let mut volumes = SoundVolumes::default();
    volumes.set_mob(MobKind::Cow, 2.0);
    voices.set_volumes(volumes);
    voices.request(VoiceCall {
      slider: VolumeSlider::Mob(MobKind::Cow),
      ..sound(VoicePlace::At(Vec3::ZERO), 1.0)
    });
    let mut moo = frame(&mut voices, 0.0, None).pop().expect("it begins");
    let (l, r) = listen(&mut moo);
    assert!(l.hypot(r) <= 1.0 + 1e-3, "{l} {r}");
  }
}
