//! The pop of a totem in the session: the clock, the sounds, the pictures
//! for the renderer, and the command `totem` (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::rc::Rc;

use haiku_audio::{SoundGroup, TotemVoice};
use haiku_core::mix64;
use haiku_player::{TotemCue, TotemLibrary, TotemSource, TotemView};

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::totem_op::TotemOp;
use crate::totem_stage::TotemStage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the side that a flight of the totem swings out to.
const SIDE_SALT: u64 = 58_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Takes the totem animations of the resource packs. The turns begin at
  /// the animation `next`, or at the first one when the packs bring none
  /// of that name. A pop that is running ends.
  pub fn set_totem_library(
    &mut self,
    library: Rc<TotemLibrary>,
    next: &str,
  ) {
    self.end_totem();
    self.totem = TotemStage::new(library, next);
  }

  /// The pictures of the pop that is running, the farthest one first, with
  /// the share `partial` of the running tick gone. They go over the HUD
  /// and under an open screen. Without a pop there are none.
  pub fn totem_views(&self, partial: f32) -> Vec<TotemView<'_>> {
    self.totem.views(partial)
  }

  /// The name of the totem animation whose turn is next, or `None` when no
  /// pack brings one.
  pub(crate) fn next_totem(&self) -> Option<&str> {
    self.totem.next_name()
  }

  /// Runs the pop by one tick, and begins one for a totem that the player
  /// spent in this tick, whatever hurt him.
  pub(super) fn tick_totem(&mut self) {
    // A pause or a portal trip held the sounds (`hush`).
    self.audio.hold_totem(false);
    let cues = self.totem.tick();
    self.hear_totem(cues);
    if self.player.take_popped().is_some() {
      let side = self.totem_side();
      let cues = self.totem.start_next(side);
      self.hear_totem(cues);
    }
  }

  /// Ends the pop that is running, and the sounds of the last one, which
  /// may play on after their animation. Returns whether a pop was running.
  pub(super) fn end_totem(&mut self) -> bool {
    self.hear_totem(vec![TotemCue::OwnLevel(0.0), TotemCue::TrackStops]);
    self.totem.stop()
  }

  /// Runs the command `totem`. A preview spends no totem and leaves the
  /// player as he is.
  ///
  /// # Errors
  ///
  /// `Failed` when no animation has the name to play.
  pub(crate) fn totem_command(
    &mut self,
    op: TotemOp,
  ) -> Result<CommandOutput, CommandError> {
    match op {
      TotemOp::Play(name) => {
        let side = self.totem_side();
        let cues = match name {
          None => self.totem.start_next(side),
          Some(name) => {
            let started = self.totem.start_named(&name, side);
            started.ok_or_else(|| {
              let text = format!("There is no totem animation {name}");
              CommandError::Failed(text)
            })?
          }
        };
        self.hear_totem(cues);
        let animation = self.totem.playing().expect("a pop has begun");
        let text = format!("Playing the totem animation {}", animation.name);
        Ok(CommandOutput::line(text))
      }
      TotemOp::Stop => {
        let text = if self.end_totem() {
          "Stopped the totem animation"
        } else {
          "No totem animation is playing"
        };
        Ok(CommandOutput::line(text.to_string()))
      }
      TotemOp::Info => Ok(CommandOutput {
        lines: self.totem.info(),
      }),
    }
  }

  /// The side that a flight beginning now swings out to: 1 or -1, by a
  /// coin that the game time throws. The random stream of the session is
  /// not used, so that a preview changes nothing in the world.
  fn totem_side(&self) -> f32 {
    if mix64(self.world.game_time ^ SIDE_SALT) & 1 == 0 {
      1.0
    } else {
      -1.0
    }
  }

  /// Does what a pop asks of the sounds.
  fn hear_totem(&mut self, cues: Vec<TotemCue>) {
    for cue in cues {
      match cue {
        TotemCue::OwnStarts => {
          self.sound_count += 1;
          self.audio.start_totem(self.sound_count);
        }
        TotemCue::OwnLevel(level) => {
          self.audio.set_totem_level(TotemVoice::Own, level);
        }
        TotemCue::TrackStarts => self.start_totem_track(),
        TotemCue::TrackStops => {
          self.audio.set_totem_level(TotemVoice::Track, 0.0);
        }
      }
    }
  }

  /// Starts the sound of the animation that is running, one of its clip
  /// files by the count of sounds played so far. An animation without
  /// clips is silent: what was wrong with its sound is known since the
  /// packs were read, when the clips were decoded too
  /// (`Game::set_totem_library`). A clip that was not and does not load
  /// is reported on standard error and by `totem info`, and the animation
  /// goes on without it.
  fn start_totem_track(&mut self) {
    let Some(shown) = self.totem.playing().cloned() else {
      return;
    };
    let pick = self.sound_count + 1;
    let Some(track) = shown.track_at(pick) else {
      return;
    };
    self.sound_count = pick;
    let volume = shown.sound_volume * track.volume;
    let pitch = shown.sound_pitch * track.pitch;
    let group = group_of(shown.sound_source);
    let started =
      self.audio.start_track(&track.file, group, volume, pitch);
    if let Err(error) = started {
      let reason = error.to_string();
      eprintln!("haiku_craft: totem animation {}: {reason}", shown.name);
      self.totem.note_fault(&shown.name, reason);
    }
  }
}

/// The volume slider that a totem animation of the source `source` goes by
/// (R609, R647). APPROX: the game has no slider for jukeboxes, weather,
/// voices and the interface, whose animations go by the master alone.
fn group_of(source: TotemSource) -> SoundGroup {
  match source {
    TotemSource::Music => SoundGroup::Music,
    TotemSource::Block => SoundGroup::Blocks,
    TotemSource::Hostile => SoundGroup::Hostile,
    TotemSource::Neutral => SoundGroup::Friendly,
    TotemSource::Player => SoundGroup::Players,
    TotemSource::Ambient => SoundGroup::Ambient,
    TotemSource::Master
    | TotemSource::Record
    | TotemSource::Weather
    | TotemSource::Voice
    | TotemSource::Ui => SoundGroup::Master,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
