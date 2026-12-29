//! TallyVoice: what is heard of the gates before the challenge rooms, and at
//! which tick (docs/challenge_gates_design.md, 6; R697).
//!
//! The gates sing one tune, one note for each stroke. Every gate gets one
//! note further than the one before it, and only the fifth sings it to its
//! end. The other sounds go by the tick of a movement, as the tables of
//! `tally_track` do. All pitches and volumes are first guesses (APPROX),
//! which nobody has heard yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_core::{tally_of, TallyMove, TALLY_LEAD, TALLY_LEVELS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The pitch of each note of the tune: root, third, fifth, fourth, octave.
/// After four of them it hangs in the air (APPROX, R697).
const TUNE: [f32; TALLY_LEVELS] = [0.5, 0.595, 0.749, 0.667, 1.0];

/// On what each gate plays its notes, and how loud (APPROX, R697).
const NOTES: [&[(Sound, f32)]; TALLY_LEVELS] = [
  &[(Sound::XylophoneNote, 0.35)],
  &[(Sound::CowbellNote, 0.35)],
  &[(Sound::IronNote, 0.4)],
  &[(Sound::RitualChime, 0.45)],
  &[(Sound::GateNote, 0.5), (Sound::HarpNote, 0.3)],
];

/// What is heard as each gate opens, by the tick of the opening (APPROX,
/// R697). The design has the pitch 0.45 for the stone of gate 5; no clip is
/// played lower than 0.5 (L6259).
const OPENS: [&[Cue]; TALLY_LEVELS] = [
  &[
    (0, Sound::DoorOpens, 0.6, 0.5),
    (2, Sound::TrapdoorOpens, 0.55, 0.35),
    (4, Sound::TrapdoorOpens, 0.55, 0.35),
    (7, Sound::GateFlies, 0.7, 0.8),
    (11, Sound::ChainTight, 0.6, 1.0),
    (11, Sound::WoodBreaks, 0.6, 0.3),
    (13, Sound::ChainTight, 0.9, 0.3),
  ],
  &[
    (0, Sound::ChainMoves, 0.8, 0.4),
    (1, Sound::DoorOpens, 0.55, 0.8),
    (13, Sound::HeavyLands, 0.7, 0.3),
  ],
  &[
    (1, Sound::SwordDrawn, 0.6, 0.7),
    (5, Sound::GateMoves, 0.7, 0.6),
    (5, Sound::WheelTurns, 0.5, 0.4),
    (8, Sound::WheelTurns, 0.5, 0.4),
    (11, Sound::WheelTurns, 0.5, 0.4),
    (15, Sound::HeavyLands, 0.6, 0.6),
  ],
  &[
    (0, Sound::GuardWakes, 1.2, 0.5),
    (1, Sound::WaterSinks, 0.8, 0.6),
    (16, Sound::Chime, 0.8, 0.5),
  ],
  &[
    (0, Sound::LoomTakes, 0.8, 0.7),
    (1, Sound::Sweep, 0.5, 0.7),
    (5, Sound::LightReturns, 0.8, 0.6),
    (5, Sound::GateMoves, 0.5, 0.6),
  ],
];

/// What is heard as each gate slams, by the tick of the slam, and its bar
/// with it (APPROX, R697).
const SLAMS: [&[Cue]; TALLY_LEVELS] = [
  &[
    (5, Sound::DoorShuts, 0.55, 1.0),
    (5, Sound::WoodBreaks, 0.5, 0.35),
    (7, Sound::DoorShuts, 0.8, 0.25),
    (14, Sound::TrapdoorShuts, 0.8, 0.8),
    (16, Sound::TrapdoorShuts, 0.9, 0.3),
  ],
  &[
    (6, Sound::DoorShuts, 0.5, 1.0),
    (10, Sound::DrawbarSlides, 0.6, 0.8),
  ],
  &[
    (5, Sound::IronDoorShuts, 0.5, 0.9),
    (7, Sound::SwordFalls, 0.8, 0.9),
  ],
  &[
    (0, Sound::WaterRises, 0.8, 0.6),
    (7, Sound::HeavyLands, 0.5, 0.8),
    (8, Sound::GuardGlares, 0.7, 0.35),
  ],
  &[
    (5, Sound::HalvesMeet, 0.5, 0.3),
    (6, Sound::FireFlares, 0.6, 0.6),
  ],
];

/// What is heard of the bar of the gates 1 and 2 as it goes after a fight,
/// by the tick after its end (APPROX, R697). The others are barred by their
/// leaves, their sword and their cut, which are heard as they open.
const LIFTS: [&[Cue]; TALLY_LEVELS] = [
  &[(2, Sound::TrapdoorOpens, 0.7, 0.5)],
  &[(1, Sound::DrawbarSlides, 0.8, 0.4)],
  &[],
  &[],
  &[],
];

/// The hum under the notes of a win (APPROX, R697).
const WIN_HUMS: TallyVoice = TallyVoice {
  sound: Sound::BellHums,
  pitch: 0.8,
  level: 0.5,
};

/// What is heard when a fight is lost (APPROX, R697).
const LOSS: TallyVoice = TallyVoice {
  sound: Sound::RitualBroken,
  pitch: 0.7,
  level: 0.6,
};

/// How loud the soft closing of a gate is, as a part of the slam (APPROX,
/// R697).
const SOFTLY: f32 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sound of a movement: its tick, the sound, its pitch and its volume.
type Cue = (u32, Sound, f32, f32);

/// One sound of a gate (R697; `Audio::play_sound_level_at`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyVoice {
  /// The sound.
  pub(crate) sound: Sound,
  /// How fast its clip is played, from 0.5 to 2.
  pub(crate) pitch: f32,
  /// How loud it is at the gate, from 0 to 1.
  pub(crate) level: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyVoice {
  /// The note of the stroke `stroke` of gate `level`, from 0.
  ///
  /// # Panics
  ///
  /// When the gate has no such stroke.
  pub(crate) fn note(level: u8, stroke: u8) -> Vec<TallyVoice> {
    assert!(stroke < level, "gate {level} has no stroke {stroke}");
    let pitch = TUNE[usize::from(stroke)];
    let voices = tally_of(NOTES, level).iter();
    voices
      .map(|&(sound, level)| TallyVoice {
        sound,
        pitch,
        level,
      })
      .collect()
  }

  /// What is heard at gate `level` in the tick in which a fight has ended:
  /// when he has `won` all of its notes at once with a hum under them, and
  /// else the sound of what breaks off.
  pub(crate) fn end(level: u8, won: bool) -> Vec<TallyVoice> {
    if !won {
      return vec![LOSS];
    }
    let notes = (0..level).flat_map(|k| TallyVoice::note(level, k));
    notes.chain([WIN_HUMS]).collect()
  }

  /// What is heard of `moves` of gate `level` after its tick `from` and up
  /// to its tick `to`. From -1 on, tick 0 is among them.
  ///
  /// A gate that shuts softly is silent on its way (`softly`).
  pub(crate) fn of_move(
    level: u8,
    moves: TallyMove,
    from: f32,
    to: f32,
  ) -> Vec<TallyVoice> {
    let between = |cues: &[Cue], lead: u32| -> Vec<TallyVoice> {
      let due = |tick: u32| {
        let tick = (tick + lead) as f32;
        from < tick && tick <= to
      };
      let heard = cues.iter().filter(|(tick, ..)| due(*tick));
      heard
        .map(|&(_, sound, pitch, level)| TallyVoice {
          sound,
          pitch,
          level,
        })
        .collect()
    };
    match moves {
      TallyMove::Opening => between(tally_of(OPENS, level), 0),
      TallyMove::Slam => between(tally_of(SLAMS, level), 0),
      TallyMove::Won => {
        let mut heard = between(tally_of(LIFTS, level), 0);
        let lead = tally_of(TALLY_LEAD, level);
        heard.extend(between(tally_of(OPENS, level), lead));
        heard
      }
      TallyMove::Shut
      | TallyMove::Open
      | TallyMove::Closing
      | TallyMove::Barred => Vec::new(),
    }
  }

  /// What is heard as the leaves of gate `level` meet when it shuts by
  /// itself: the first sound of its slam, half as loud.
  pub(crate) fn softly(level: u8) -> TallyVoice {
    let (_, sound, pitch, loud) = tally_of(SLAMS, level)[0];
    TallyVoice {
      sound,
      pitch,
      level: loud * SOFTLY,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::tally_ticks;

  /// Every movement that is heard.
  const HEARD: [TallyMove; 3] =
    [TallyMove::Opening, TallyMove::Slam, TallyMove::Won];

  /// All that is heard of `moves` of gate `level`, with its tick.
  fn whole(level: u8, moves: TallyMove) -> Vec<(u32, TallyVoice)> {
    let ticks = 0..=tally_ticks(level, moves);
    ticks
      .flat_map(|tick| {
        let to = tick as f32;
        let heard = TallyVoice::of_move(level, moves, to - 1.0, to);
        heard.into_iter().map(move |voice| (tick, voice))
      })
      .collect()
  }

  #[test]
  fn r697_every_gate_gets_one_note_further_than_the_one_before_it() {
    let pitches = |level: u8| -> Vec<f32> {
      let notes = (0..level).flat_map(|k| TallyVoice::note(level, k));
      let first = NOTES[usize::from(level) - 1][0].0;
      notes.filter(|n| n.sound == first).map(|n| n.pitch).collect()
    };
    for level in 1..=5 {
      assert_eq!(pitches(level), TUNE[..usize::from(level)], "{level}");
    }
    let sounds: Vec<Sound> = NOTES.iter().map(|on| on[0].0).collect();
    for (place, sound) in sounds.iter().enumerate() {
      assert!(!sounds[..place].contains(sound), "each has its own voice");
    }
    // The fifth has a harp under every note of its bell.
    assert_eq!(TallyVoice::note(5, 4).len(), 2);
  }

  #[test]
  #[should_panic(expected = "gate 2 has no stroke 2")]
  fn r697_a_gate_has_no_more_notes_than_marks() {
    TallyVoice::note(2, 2);
  }

  #[test]
  fn r697_every_sound_is_one_that_can_be_played() {
    let mut all = vec![LOSS, WIN_HUMS];
    for level in 1..=5 {
      all.extend(TallyVoice::end(level, true));
      all.push(TallyVoice::softly(level));
      for moves in HEARD {
        all.extend(whole(level, moves).into_iter().map(|(_, v)| v));
      }
    }
    for voice in all {
      assert!((0.5..=2.0).contains(&voice.pitch), "{voice:?}");
      assert!(voice.level > 0.0 && voice.level <= 1.0, "{voice:?}");
    }
  }

  #[test]
  fn r697_each_sound_of_a_movement_is_heard_once_at_its_tick() {
    for level in 1..=5 {
      let opens = tally_of(OPENS, level);
      let slams = tally_of(SLAMS, level);
      let lifts = tally_of(LIFTS, level);
      let ticks = |heard: Vec<(u32, TallyVoice)>| -> Vec<u32> {
        heard.into_iter().map(|(tick, _)| tick).collect()
      };
      let of = |cues: &[Cue]| -> Vec<u32> {
        cues.iter().map(|cue| cue.0).collect()
      };
      assert_eq!(ticks(whole(level, TallyMove::Opening)), of(opens));
      assert_eq!(ticks(whole(level, TallyMove::Slam)), of(slams));
      // After a fight the bar goes first, and then the gate opens.
      let lead = tally_of(TALLY_LEAD, level);
      let mut want = of(lifts);
      want.extend(of(opens).into_iter().map(|tick| tick + lead));
      want.sort_unstable();
      assert_eq!(ticks(whole(level, TallyMove::Won)), want, "{level}");
    }
  }

  #[test]
  fn r697_the_end_of_a_fight_is_a_chord_or_a_break() {
    for level in 1..=5_u8 {
      let won = TallyVoice::end(level, true);
      let each = tally_of(NOTES, level).len();
      assert_eq!(won.len(), usize::from(level) * each + 1, "{level}");
      assert_eq!(won.last(), Some(&WIN_HUMS), "{level}");
      assert_eq!(TallyVoice::end(level, false), [LOSS], "{level}");
    }
  }
}
