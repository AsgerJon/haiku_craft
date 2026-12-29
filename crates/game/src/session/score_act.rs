//! ScoreAct: one thing that the score of the dragon does at its tick
//! (docs/dragon_design.md, 10.6 and 24.2; R647, R702, R703).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_content::BlockKind;
use haiku_core::Rgb;
use haiku_mobs::BurstKind;

use super::score_ring::ScoreRing;
use super::score_spot::ScoreSpot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What is heard or seen at one tick of a table (`score_rows.rs`), or with
/// something that happens in the fight (`score_news.rs`).
/// `Session::perform` does it.
///
/// What goes on for longer and follows from a clock alone is in no row: the
/// music (`score_music.rs`), the mood and the motes (`score_mood.rs`), and
/// the beams and round lights (`score_glow.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ScoreAct {
  /// A sound at this pitch, 1 as it was recorded.
  Sound(Sound, f32, ScoreSpot),
  /// The sound of a block of this kind that breaks.
  Breaks(BlockKind, ScoreSpot),
  /// A beat of her heart at this pitch, which her bar and her heart show.
  Beat(f32),
  /// The tick of the clock of a crystal with this number, 0 to 18: its
  /// sound, the ring along the ground, and the one up the well.
  Tick(u8),
  /// An Enderman screams, as long as not too many do at once.
  Scream,
  /// A flash over his picture: its colour, its strength, and the ticks until
  /// it is gone.
  Flash(Rgb, f32, u32),
  /// The flash of a crystal, which goes by how far he is from it, and the
  /// blaze behind its tower.
  Glare,
  /// His picture shakes by this much, 0 to 1.
  Shake(f32),
  /// The same for one who is within so many blocks of `ScoreSpot::There`.
  ShakeWithin(f32, f64),
  /// A burst of dust, embers or splinters.
  Burst(BurstKind, ScoreSpot),
  /// A burst of pieces of a block of this kind.
  Rubble(BlockKind, ScoreSpot),
  /// A ring of light. That of a blast brings those round it along, and the
  /// wave spills over the gallery and over the rim of the glass.
  Ring(ScoreRing),
  /// The beams light up for a moment.
  Flare,
  /// The embers of a fireball lie at `ScoreSpot::There` from now on.
  Lie,
  /// Silence: all that still sounds ends, but for what he hears of himself.
  Quiet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
