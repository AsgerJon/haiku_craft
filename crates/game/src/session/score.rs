//! The score of the story of the dragon: which sounds, which music, which
//! light and which shake belong to each moment of it
//! (docs/dragon_design.md, 10.2 to 10.6 and 24.2; R640, R647, R702, R703).
//!
//! THE FIGHT AND THE STORY ONLY TELL. No other part of the story plays a
//! sound or draws a light. In each tick the score reads where the record
//! stands, what has happened in the fight, which crystal rang and how long
//! he still falls. The tables are in `score_rows.rs`, and `score_clocks.rs`
//! says which of their rows are due, so that none is played twice.
//!
//! What goes on for longer follows from the record alone and is worked out
//! anew each time: the music (`score_music.rs`), the mood of the End
//! (`score_mood.rs`), the beams and the round lights (`score_glow.rs`). What
//! begins at a tick and goes by its age is in `score_lights.rs`.
//!
//! All of it is for one who is near the stage, and for the fall. The clocks
//! and the dread are heard from 40 blocks at most, wherever he is, so they
//! end when he leaves, and what is left of the dread begins anew when he
//! comes back. Behind the loading screen no clock runs and nothing begins.
//! One who goes there through a gate leaves the music behind too.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{
  BlockAction, BlockSound, MusicCue, MusicTrack, Sound, VoicePlace,
};
use haiku_core::{
  BlockPos, DimensionId, DragonAct, DragonRecord, EntityId, Rgb,
  TowerStage, Vec3,
};
use haiku_mobs::{BurstKind, DragonFight, EndMood, EndSight, FightEvent};

use super::score_act::ScoreAct;
use super::score_clocks::ScoreClocks;
use super::score_glow::{
  light_balls, light_beams, light_crystals, light_her, light_house,
  light_surges, light_wreck,
};
use super::score_lights::ScoreLights;
use super::score_mood::{bled, mood_of, motes_of, wind_of};
use super::score_music::{cue_of, fade_of, fall_ticks, FALL_AT};
use super::score_news::{acts_of, place_of};
use super::score_ring::ScoreRing;
use super::score_rows::{reach_of, tick_pitch, FIRST_BEAT, PLAIN_REACH};
use super::score_spot::ScoreSpot;
use super::score_time::ScoreTime;
use super::score_trial::ScoreTrial;
use super::{toward, Session};
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The refusal of a sub-command that is none of the score. Own text (APPROX,
/// R647).
const NOT_THE_SCORE: &str = "That is no part of the score";

/// The seconds in which the music fades when he leaves the End (APPROX,
/// R647).
const LEAVES: f32 = 1.0;

/// The ticks for which the music plays on unheard for one who has gone too
/// far from the stage: who comes back by then finds it where it is, and not
/// at its beginning (APPROX, R647).
const PLAYS_ON: u32 = 600;

/// The ticks from beat to beat of her heart with one part of it left, with
/// two, and so on to six (docs/dragon_design.md, 10.6; APPROX).
const BEATS: [u32; 6] = [10, 12, 15, 18, 20, 22];

/// What a beat adds to the light of the land (docs/dragon_design.md, 10.5;
/// APPROX).
const BEAT_LIGHT: f32 = 0.02;

/// The ticks into its clip after which the rush of a pass is there
/// (docs/dragon_design.md, 10.3).
const RUSH_TICKS: u32 = 69;

/// So many ticks more than in the tick before are another pass, and not the
/// same one laid anew (APPROX, R647).
const NEXT_PASS: u32 = 40;

/// The ticks for which she waits for his eyes until she growls
/// (docs/dragon_design.md, 8.2; APPROX).
const WAITS_FOR: u32 = 20;

/// The most screams of Endermen in a span of so many ticks, and their
/// pitches one after the other (docs/dragon_design.md, 10.6; the span is
/// APPROX, R647).
const SCREAMS: ([f32; 4], u32) = ([0.9, 0.97, 1.03, 1.1], 40);

/// A growl of the fight is left out for so many ticks after another one that
/// the score has played (APPROX, R647).
const GROWLS_APART: u32 = 20;

/// The colour of the flash of a crystal, and its ticks: hard, white and
/// short, so that the ring is seen that comes after it (APPROX, R703).
const GLARE: (Rgb, u32) = (Rgb::from_hex(0xFF_FF_FF), 6);

/// Its strength in the tower itself, near it, and the blocks up to which
/// that is so and at which nothing is left of it (docs/dragon_design.md,
/// 24.2; APPROX, R703).
const GLARES: (f32, f32, f64, f64) = (0.85, 0.85, 40.0, 160.0);

/// The light that the blaze of a crystal adds to all of the land at its
/// brightest, for whoever is near the stage (APPROX, R703).
const BLAZE_LIGHT: f32 = 0.4;

/// The colours between which the rings of the ticks of a crystal go, as its
/// light does, and that of the ring of the wreck and of the wave (the last
/// is APPROX, R647).
const RINGS: (Rgb, Rgb, Rgb) = (
  Rgb::from_hex(0xD0_7C_FF),
  Rgb::from_hex(0xFF_30_20),
  Rgb::from_hex(0xFF_D8_F8),
);

/// The colours of the ring of a blast, of the light round it and of the mist
/// that it drags behind (APPROX, R703).
const BURST_RINGS: [(ScoreRing, Rgb); 3] = [
  (ScoreRing::Bursts, Rgb::from_hex(0xFF_FF_FF)),
  (ScoreRing::Shines, Rgb::from_hex(0xE0_A8_FF)),
  (ScoreRing::Drags, Rgb::from_hex(0xB0_70_F0)),
];

/// What one hears and feels as the ring of a blast passes him: the pitch of
/// the wind, how hard it shakes him who is near, and the blocks at which the
/// shake is half of that (APPROX, R703).
const PASSES: (f32, f32, f64) = (0.9, 0.7, 60.0);

/// The number of the last tick of a crystal.
const LAST_TICK: f32 = 18.0;

/// The layers from the top of the obsidian floor up to the glass
/// (docs/dragon_design.md, 5).
const WELL: f64 = 112.0;

/// Those up to the gallery, over which the wave spills too.
const GALLERY: f64 = 96.0;

/// Where her first growl comes from, from the middle of the stage: far in
/// the north and high up (APPROX, R647).
const NORTH: Vec3 = Vec3::new(0.0, 150.0, -300.0);

/// Where her side is as long as nobody has seen her, from the middle of the
/// stage (APPROX, R647).
const NOT_SEEN: Vec3 = Vec3::new(0.0, 34.0, 0.0);

/// Where the last stone falls past the harbour, from the middle of its
/// island and from his height: in the west, where the edge is bare (APPROX,
/// R647).
const LAST_STONE: Vec3 = Vec3::new(-100.0, 20.0, 20.0);

/// The blocks from the middle of the stage, counted level, within which the
/// light of the harbour turns for him and its motes float (APPROX, R647).
const BY_THE_HARBOUR: f64 = 300.0;

/// The ticks before the landing from which on the beam of the lighthouse
/// turns (docs/dragon_design.md, 10.6).
const LIGHT_TURNS: u32 = 120;

/// How much of the mood of the story comes or goes in a tick when he comes
/// to the stage or leaves it, how fast the sky turns red when a tower has
/// blown up, and how fast the motes come (APPROX, R647).
const STEPS: (f32, f32, f32) = (1.0 / 40.0, 1.0 / 240.0, 0.02);

/// How far before him a trial plays, in blocks (APPROX, R647).
const TRIAL_AHEAD: f64 = 20.0;

/// Less than this, in blocks, is no way.
const HAIR: f64 = 1e-3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the score needs from tick to tick (R640, R647). Runtime only: it
/// follows the clocks of the record of the story, and is empty outside of
/// the End.
#[derive(Debug, Default)]
pub(super) struct ScoreWatch {
  /// The clocks as they were heard last.
  clocks: ScoreClocks,
  /// The lights that go by their age.
  lights: ScoreLights,
  /// Whether a tick has been told since he came to the End.
  begun: bool,
  /// Whether the clips of the fight were asked for.
  readied: bool,
  /// The table that a command has run without her.
  trial: Option<ScoreTrial>,
  /// The music that a command has play.
  tune: Option<MusicTrack>,
  /// The music as it was asked for last.
  cue: Option<MusicCue>,
  /// The ticks since he was near the stage.
  away: u32,
  /// The ticks since the music of the fall began, as long as he has not left
  /// the End. It is told once: after a load no one can say that it was not
  /// heard, so it begins in the fall alone.
  fall: Option<u32>,
  /// Whether he was near the stage in the tick before.
  near: bool,
  /// The trips of the session as they were counted last, those from gate to
  /// gate within the End among them (`Session::travels`).
  trips: u64,
  /// The last place of her heart.
  her: Option<Vec3>,
  /// How much of the mood of the story he sees, 0 far from the stage.
  present: f32,
  /// The last mood that the story had.
  tone: EndMood,
  /// The mood in the tick before and now.
  mood: [EndMood; 2],
  /// How far the sky has turned red, 0 to 1.
  red: f32,
  /// The light of the motes in the tick before and now.
  motes: [f32; 2],
  /// How loud the wind of his fall is, 0 to 1.
  wind: f32,
  /// The ticks until her heart beats again.
  beat_in: u32,
  /// The ticks for which she has waited for his eyes.
  waited: u32,
  /// The ticks until she passes him, and whether her rush was heard; `None`
  /// while there is no pass.
  pass: Option<(u32, bool)>,
  /// The ticks since a growl of hers.
  growled: Option<u32>,
  /// The screams of the span that runs, and the ticks that are left of it.
  screams: (usize, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreWatch {
  /// Whether the music of the fall has begun and is not over at `time`. The
  /// tick in which it begins is `FALL_AT` of the wreck, or the first one
  /// after a load in the fall.
  fn falls(&mut self, time: &ScoreTime) -> bool {
    self.fall = match (self.fall, time.act) {
      (Some(ticks), DragonAct::Falling | DragonAct::Gone) => {
        Some(ticks.saturating_add(1))
      }
      (None, DragonAct::Falling) if time.clock >= FALL_AT => Some(0),
      _ => None,
    };
    self.fall.is_some_and(|ticks| ticks < fall_ticks())
  }

  /// Takes note of the `trips` of the session so far. Returns whether he has
  /// gone through a gate within the End since the tick before, while he was
  /// near the stage and the story stood at `act`.
  ///
  /// It goes by the trips and not by the arrival, which is over already when
  /// the land of the other place was there. From the wreck on no gate is
  /// open, and what is heard then goes on wherever he is.
  fn sets_out(&mut self, trips: u64, act: DragonAct) -> bool {
    let before = std::mem::replace(&mut self.trips, trips);
    before != trips && self.near && act < DragonAct::Falling
  }

  /// Takes note of whether he is `near` the stage while the story stands at
  /// `act`. Returns whether he has come to it in this tick, and whether he
  /// has left it with sounds behind him that have to end. The bell, the last
  /// roar and the stone that falls go on when he has landed.
  fn moves(&mut self, near: bool, act: DragonAct) -> (bool, bool) {
    let before = std::mem::replace(&mut self.near, near);
    (near && !before, before && !near && act < DragonAct::Falling)
  }

  /// The pitch of a scream, or `None` when enough of them scream already.
  fn scream(&mut self) -> Option<f32> {
    let (pitches, span) = SCREAMS;
    if self.screams.1 == 0 {
      self.screams = (0, span);
    }
    let pitch = pitches.get(self.screams.0).copied()?;
    self.screams.0 += 1;
    Some(pitch)
  }

  /// The pitch of the rush of a pass when it is due: she passes him in
  /// `left` ticks. It begins as long before that as it takes, and when there
  /// is less time it is played as much faster. When it could not be there in
  /// time at all, there is none.
  fn rush(&mut self, left: Option<u32>) -> Option<f32> {
    let Some(left) = left else {
      self.pass = None;
      return None;
    };
    let (last, heard) = self.pass.unwrap_or((left, false));
    let heard = heard && left <= last + NEXT_PASS;
    let begins = !heard && left <= RUSH_TICKS;
    self.pass = Some((left, heard || begins));
    let in_time = 2 * left > RUSH_TICKS;
    (begins && in_time).then(|| RUSH_TICKS as f32 / left as f32)
  }

  /// The fire of the fight is out, since it is over or begins anew: the
  /// light of the embers goes with it (`DragonFight` forgets them).
  pub(super) fn put_out_fire(&mut self) {
    self.lights.put_out();
  }

  /// One tick of all that is counted here.
  fn step(&mut self) {
    self.lights.step();
    self.growled = self.growled.map(|ticks| ticks.saturating_add(1));
    self.screams.1 = self.screams.1.saturating_sub(1);
  }
}

// The tick.
impl Session {
  /// Tick step after everything that moves a body, and before the bars:
  /// plays the rows of the score that are due, and works out the music, the
  /// mood, the motes and the wind.
  ///
  /// The clips of the fight are decoded when he comes to the End while she
  /// lives, also behind the loading screen (`Audio::ready_fight`). A trip
  /// from the stage to another place of the End ends all of it at once, as a
  /// change of dimension does.
  pub(super) fn tick_score(&mut self) {
    if self.dimension != DimensionId::End {
      self.audio.set_music(None, LEAVES);
      self.score = ScoreWatch::default();
      return;
    }
    if self.score.sets_out(self.travels, self.level.dragon.act) {
      self.audio.leave_places();
      self.audio.set_music(None, LEAVES);
      self.score = ScoreWatch {
        readied: self.score.readied,
        trips: self.travels,
        ..ScoreWatch::default()
      };
    }
    if self.level.dragon.act < DragonAct::Gone && !self.score.readied {
      self.score.readied = true;
      self.audio.ready_fight();
    }
    if self.curtain || self.arrival.is_some() {
      return;
    }
    let near = self.near_stage();
    self.tell_score(near);
  }

  /// One tick of the score for one who is `near` the stage or not. The wreck
  /// and a trial are heard everywhere.
  fn tell_score(&mut self, near: bool) {
    self.score.step();
    if self.level.dragon.act > DragonAct::Angry {
      // From the deciding hit on nothing burns him any more.
      self.score.put_out_fire();
    }
    self.step_trial();
    let tried = self.score.trial.is_some();
    let time = self.score_time();
    let near = near || tried || time.act == DragonAct::Falling;
    let (returns, leaves) = self.score.moves(near, time.act);
    if leaves {
      // What is heard from the side of a tower would go along with him, and
      // would be heard twice when he comes back.
      self.audio.leave_places();
    }
    if near && !tried {
      self.look_for_her(&time);
    }
    let due = self.score.clocks.hear(&time, returns);
    if near {
      for (tower, act) in due {
        let there = match tower {
          Some(tower) => self.pit(tower),
          None => self.her_place(),
        };
        self.perform(act, tower, there);
      }
      self.beat_on(&time);
      self.wait_and_rush(&time);
      self.meet_ring();
    }
    if !tried {
      if near {
        self.tell_news(&time);
      }
      self.tell_fall();
    }
    self.play_music(&time, near);
    self.set_mood(&time, near);
  }

  /// Goes on by one tick in the trial of a command, if there is one. When it
  /// is over the story is heard again, from its next row on, by one who is
  /// near the stage. For any other the last sounds of the trial go on, but
  /// not its music, which would last for five minutes where she is gone.
  fn step_trial(&mut self) {
    let goes_on = match &mut self.score.trial {
      Some(trial) => trial.step(),
      None => return,
    };
    if !goes_on {
      self.score.trial = None;
      self.score.near = false;
      self.score.fall = None;
      self.score.clocks = ScoreClocks::default();
    }
  }

  /// Where the story stands that is heard: that of the trial, or the true
  /// one.
  fn score_time(&self) -> ScoreTime {
    match &self.score.trial {
      Some(trial) => trial.time(),
      None => ScoreTime::of(&self.level.dragon),
    }
  }

  /// Takes note of where her heart is. In the wreck, in which the fight has
  /// dropped her, the last place stays.
  fn look_for_her(&mut self, time: &ScoreTime) {
    let mut sight = EndSight::default();
    self.show_fight(&mut sight, 1.0);
    let heart = sight.dragon.map(|pose| pose.heart);
    if heart.is_some() || time.act < DragonAct::Falling {
      self.score.her = heart;
    }
  }

  /// What has happened in the fight in this tick, and the crystals that
  /// rang.
  fn tell_news(&mut self, time: &ScoreTime) {
    for event in self.fight_news().to_vec() {
      let heard = self.score.growled.is_some_and(|t| t < GROWLS_APART);
      if event == FightEvent::Growl && heard {
        continue;
      }
      let there = place_of(&event).unwrap_or_else(|| self.her_place());
      for act in acts_of(&event, time) {
        self.perform(act, None, there);
      }
    }
    for (tower, at) in self.crystal_rings().to_vec() {
      self.score.lights.strike(usize::from(tower));
      let spot = ScoreSpot::There;
      let ring = ScoreAct::Sound(Sound::GlassyRing, 1.2, spot);
      self.perform(ring, None, at);
    }
  }

  /// The rows of the fall and of the time after the landing. They are his
  /// and go by no distance from the stage.
  fn tell_fall(&mut self) {
    let (left, landed) = (self.ticks_to_land(), self.landed_since());
    let mut due = self.score.clocks.hear_fall(left);
    due.extend(self.score.clocks.hear_landing(landed));
    let there = self.place();
    for (tower, act) in due {
      self.perform(act, tower, there);
    }
  }

  /// The pulse of phase two: her heart beats, the faster the less is left of
  /// it. Its first beat is a row of the table of the lock.
  fn beat_on(&mut self, time: &ScoreTime) {
    let beats = match time.act {
      DragonAct::Angry => true,
      DragonAct::LockBreaks => time.clock > FIRST_BEAT,
      _ => false,
    };
    if !beats {
      return;
    }
    self.score.beat_in = self.score.beat_in.saturating_sub(1);
    if self.score.beat_in == 0 {
      let there = self.her_place();
      self.perform(ScoreAct::Beat(1.0), None, there);
    }
  }

  /// The rush of a pass, which has to be there when she is, and the soft
  /// growl with which she calls one who does not look at her.
  fn wait_and_rush(&mut self, time: &ScoreTime) {
    let there = self.her_place();
    let angry = time.act == DragonAct::Angry;
    let left = self.passes_in().filter(|_| angry);
    if let Some(pitch) = self.score.rush(left) {
      let rush = ScoreAct::Sound(Sound::DragonRush, pitch, ScoreSpot::Her);
      self.perform(rush, None, there);
    }
    let waits = time.act == DragonAct::ByHand
      && time.clock == DragonRecord::WAITS_AT;
    self.score.waited = if waits { self.score.waited + 1 } else { 0 };
    // The first of these ticks is no waiting yet.
    if self.score.waited == WAITS_FOR + 1 {
      let growl =
        ScoreAct::Sound(Sound::DragonGrowl, 0.8, ScoreSpot::Softly);
      self.perform(growl, None, there);
    }
  }

  /// The ring of a blast passes him: a gust that he hears from the side of
  /// its tower, and a shake, both the less the farther he is from it (R703).
  /// It is so over the whole stage, once for each blast.
  fn meet_ring(&mut self) {
    let here = self.place();
    let Some(from) = self.score.lights.passes(here) else {
      return;
    };
    let (pitch, force, half) = PASSES;
    let spot = ScoreSpot::There;
    let gust = ScoreAct::Sound(Sound::WellBursts, pitch, spot);
    self.perform(gust, None, from);
    let away = (here - from).horizontal_length();
    let share = half / (half + away);
    self.perform(ScoreAct::Shake(force * share as f32), None, from);
  }

  /// Asks for the music of this tick (`cue_of`), or for that of a command.
  ///
  /// One who goes too far from the stage hears none, but for `PLAYS_ON`
  /// ticks the track goes on unheard: one that ends begins anew.
  fn play_music(&mut self, time: &ScoreTime, near: bool) {
    let falls = self.score.falls(time);
    let tune = self.score.tune;
    let wanted = match tune {
      Some(track) => Some(MusicCue::of(track)),
      None => {
        let inside = near && self.is_in_a_tower(time);
        cue_of(time, inside, self.player.dead, falls)
      }
    };
    let there = near || tune.is_some() || time.act >= DragonAct::Falling;
    let score = &mut self.score;
    let last = score.cue;
    score.away = if there {
      0
    } else {
      score.away.saturating_add(1)
    };
    let cue = if there {
      wanted
    } else {
      let plays_on = wanted.is_some() && score.away <= PLAYS_ON;
      last
        .filter(|_| plays_on)
        .map(|cue| MusicCue { level: 0.0, ..cue })
    };
    score.cue = cue;
    self.audio.set_music(cue, fade_of(last, cue));
  }

  /// Works out the mood, the motes and the wind of this tick.
  fn set_mood(&mut self, time: &ScoreTime, near: bool) {
    let landed = self.landed_here();
    let left = self.ticks_to_land();
    let body = &self.player.body;
    let falls = time.act == DragonAct::Falling
      && self.score.trial.is_none()
      && !body.on_ground
      && !self.player.dead
      && !self.player.is_gliding();
    let speed = body.velocity.length();
    let motes = motes_of(time, near, landed);
    let red = bled(time);
    let there = if near || landed.is_some() { 1.0 } else { 0.0 };
    let (comes, bleeds, float) = STEPS;
    let score = &mut self.score;
    let first = !std::mem::replace(&mut score.begun, true);
    if first {
      score.motes[1] = motes;
    }
    // A load finds it as it is, and a command shows the whole of it.
    if first || score.trial.is_some() {
      score.red = red;
      score.present = there;
    } else {
      score.red = toward(score.red, red, bleeds);
      score.present = toward(score.present, there, comes);
    }
    if let Some(mood) = mood_of(time, score.red, landed) {
      score.tone = mood;
    }
    let mut mood = EndMood::STILL.toward(score.tone, score.present);
    let pulses =
      matches!(time.act, DragonAct::LockBreaks | DragonAct::Angry);
    if near && pulses && score.lights.beat_shines() {
      mood.light += BEAT_LIGHT;
    }
    if near {
      // The light map takes no more than the whole of it, and that is there
      // already when a command blows her up right after a crystal.
      let blaze = BLAZE_LIGHT * score.lights.blazes();
      mood.light = (mood.light + blaze).min(1.0);
    }
    score.mood = [if first { mood } else { score.mood[1] }, mood];
    let before = score.motes[1];
    score.motes = [before, toward(before, motes, float)];
    score.wind = if falls { wind_of(speed, left) } else { 0.0 };
  }
}

// What a row does, and where.
impl Session {
  /// Does `act`, which belongs to the tower `tower` or to none. `there` is
  /// the place of what it belongs to.
  ///
  /// # Panics
  ///
  /// When an act without a tower names a part of one.
  fn perform(&mut self, act: ScoreAct, tower: Option<usize>, there: Vec3) {
    match act {
      ScoreAct::Sound(sound, pitch, spot) => {
        if sound == Sound::DragonGrowl {
          self.score.growled = Some(0);
        }
        let place = self.voice(spot, reach_of(sound), tower, there);
        self.play_pitched(sound, pitch, place);
      }
      ScoreAct::Breaks(kind, spot) => {
        let place = self.voice(spot, PLAIN_REACH, tower, there);
        self.sound_count += 1;
        let block = (BlockSound::of_kind(kind), BlockAction::Break);
        self.audio.play_block_at(block, self.sound_count, place);
      }
      ScoreAct::Beat(pitch) => {
        let beat = Sound::DragonHeart;
        let reach = reach_of(beat);
        let place = self.voice(ScoreSpot::Her, reach, tower, there);
        self.play_pitched(beat, pitch, place);
        let hearts = self.score_time().hearts.clamp(1, DragonRecord::HEARTS);
        self.score.beat_in = BEATS[usize::from(hearts) - 1];
        self.score.lights.beat();
        self.beat_bars();
      }
      ScoreAct::Tick(number) => {
        let spot = ScoreSpot::Floor;
        let tick = Sound::CrystalTick;
        let place = self.voice(spot, reach_of(tick), tower, there);
        self.play_pitched(tick, tick_pitch(number), place);
        let at = self.spot(spot, tower, there);
        let (first, last, _) = RINGS;
        let share = (f32::from(number) / LAST_TICK).min(1.0);
        let rgb = first.lerp(last, share);
        for ring in [ScoreRing::Runs, ScoreRing::Climbs] {
          self.score.lights.ring(at, ring, rgb);
        }
      }
      ScoreAct::Scream => {
        if let Some(pitch) = self.score.scream() {
          let scream = Sound::EndermanScreams;
          let spot = ScoreSpot::There;
          let place = self.voice(spot, reach_of(scream), tower, there);
          self.play_pitched(scream, pitch, place);
        }
      }
      ScoreAct::Flash(rgb, strength, ticks) => {
        self.score.lights.flash(rgb, strength, ticks);
      }
      ScoreAct::Glare => {
        let strength = self.glare(tower);
        self.score.lights.flash(GLARE.0, strength, GLARE.1);
        let at = self.spot(ScoreSpot::Floor, tower, there);
        self.score.lights.blaze(at);
      }
      ScoreAct::Shake(force) => self.score.lights.shake_by(force),
      ScoreAct::ShakeWithin(force, blocks) => {
        if (there - self.place()).length() <= blocks {
          self.score.lights.shake_by(force);
        }
      }
      ScoreAct::Burst(kind, spot) => {
        let at = self.spot(spot, tower, there);
        self.score.lights.burst(at, kind);
      }
      ScoreAct::Rubble(kind, spot) => {
        let at = self.spot(spot, tower, there);
        let state = self.world.content().blocks.default_state(kind);
        self.score.lights.burst(at, BurstKind::Rubble(state));
      }
      ScoreAct::Ring(ScoreRing::Breaks) => {
        let at = self.stage_middle();
        self.score.lights.ring(at, ScoreRing::Breaks, RINGS.2);
      }
      ScoreAct::Ring(ScoreRing::Bursts) => {
        let at = self.spot(ScoreSpot::Floor, tower, there);
        for (ring, rgb) in BURST_RINGS {
          self.score.lights.ring(at, ring, rgb);
        }
      }
      ScoreAct::Ring(ScoreRing::Spills) => {
        let floor = self.spot(ScoreSpot::Floor, tower, there);
        for up in [GALLERY, WELL] {
          let at = floor + Vec3::new(0.0, up, 0.0);
          self.score.lights.ring(at, ScoreRing::Spills, RINGS.2);
        }
      }
      ScoreAct::Ring(ring) => {
        let at = self.spot(ScoreSpot::Floor, tower, there);
        self.score.lights.ring(at, ring, RINGS.2);
      }
      ScoreAct::Flare => self.score.lights.flare(),
      ScoreAct::Lie => self.score.lights.lie(there),
      // Each voice fades within some 40 ms.
      ScoreAct::Quiet => self.audio.leave_places(),
    }
  }

  /// Starts `sound` from `place` at `pitch` times the speed of its clip.
  ///
  /// # Panics
  ///
  /// When `pitch` is not from 0.5 to 2, which a clip is held to (L6259).
  fn play_pitched(&mut self, sound: Sound, pitch: f32, place: VoicePlace) {
    assert!((0.5..=2.0).contains(&pitch), "{sound:?} at pitch {pitch}");
    self.sound_count += 1;
    self.audio.play_sound_at(sound, self.sound_count, pitch, place);
  }

  /// Where a sound is heard from that belongs to `spot` and carries `reach`
  /// blocks. Hers go along with her head, as long as she is near enough to
  /// be heard well (`ScoreSpot::most`).
  fn voice(
    &self,
    spot: ScoreSpot,
    reach: f64,
    tower: Option<usize>,
    there: Vec3,
  ) -> VoicePlace {
    let at = self.spot(spot, tower, there);
    let most = spot.most(reach);
    let ear = self.player.eye_pos();
    let far = (at - ear).length();
    let tried = self.score.trial.is_some();
    let head = self.dragon_head(1.0).filter(|_| !tried);
    match (spot, head) {
      (ScoreSpot::Wings, Some(head)) => {
        VoicePlace::Entity(EntityId::DRAGON, head)
      }
      (ScoreSpot::Her, Some(head)) if (head - ear).length() <= most => {
        VoicePlace::Entity(EntityId::DRAGON, head)
      }
      (ScoreSpot::Softly, _) if far > HAIR => {
        VoicePlace::At(ear + (at - ear) * (most / far))
      }
      _ => VoicePlace::Toward(at, most),
    }
  }

  /// The place of `spot`, for an act of the tower `tower` or of none that
  /// belongs to the place `there`.
  ///
  /// # Panics
  ///
  /// When the floor or the crown of a tower is asked for and there is none.
  fn spot(
    &self,
    spot: ScoreSpot,
    tower: Option<usize>,
    there: Vec3,
  ) -> Vec3 {
    let floor = || {
      let tower = tower.expect("only the rows of a crystal name its tower");
      self.pit(tower)
    };
    match spot {
      ScoreSpot::Her | ScoreSpot::Wings | ScoreSpot::Softly => {
        self.her_place()
      }
      ScoreSpot::There | ScoreSpot::Beside => there,
      ScoreSpot::Floor => floor(),
      ScoreSpot::Crown => floor() + Vec3::new(0.0, WELL, 0.0),
      ScoreSpot::North => self.stage_middle() + NORTH,
      ScoreSpot::Wreck => self.wreck_place(),
      ScoreSpot::Rim => {
        let clock = self.score_time().clock as f32;
        let middle = self.stage_middle();
        let way = self.place() - middle;
        let way = Vec3::new(way.x, 0.0, way.z);
        let out = if way.length() > HAIR {
          way.normalized()
        } else {
          Vec3::new(0.0, 0.0, 1.0)
        };
        middle + out * f64::from(ScoreRing::wreck_radius(clock))
      }
      ScoreSpot::Plough => {
        let her = self.her_place();
        Vec3::new(her.x, self.stage_middle().y, her.z)
      }
      ScoreSpot::Bell => self.generator.harbour_town().bell().center(),
      ScoreSpot::Void => {
        let middle = self.generator.harbour().centre().center();
        let height = self.place().y - middle.y;
        middle + LAST_STONE + Vec3::new(0.0, height, 0.0)
      }
    }
  }

  /// The middle of the stage, on its ground.
  fn stage_middle(&self) -> Vec3 {
    if let Some(trial) = &self.score.trial {
      return trial.at;
    }
    let BlockPos { x, y, z } = self.generator.stage_plan().middle();
    Vec3::new(f64::from(x), f64::from(y), f64::from(z))
  }

  /// The middle of the top of the obsidian floor of the tower `tower`.
  fn pit(&self, tower: usize) -> Vec3 {
    if let Some(trial) = &self.score.trial {
      return trial.at;
    }
    let floor = self.generator.stage_plan().tower(tower).floor();
    floor.center() + Vec3::new(0.0, 0.5, 0.0)
  }

  /// The middles of the four crystals as they float.
  fn seats(&self) -> [Vec3; 4] {
    let plan = self.generator.stage_plan();
    std::array::from_fn(|tower| {
      let cells = plan.tower(tower).crystal();
      let middle = |axis: usize| {
        f64::from(cells.lo[axis] + cells.hi[axis] + 1) * 0.5
      };
      Vec3::new(middle(0), middle(1), middle(2))
    })
  }

  /// The place of her heart, or where she would be.
  fn her_place(&self) -> Vec3 {
    match (&self.score.trial, self.score.her) {
      (Some(trial), _) => trial.her(),
      (None, Some(heart)) => heart,
      (None, None) => self.stage_middle() + NOT_SEEN,
    }
  }

  /// Where she blew up: at her last place, or in the middle of the island
  /// for one who has seen nothing of it since a load. It is on the ground:
  /// she falls on her head, and her heart is 27 blocks over that then. One
  /// who lies on a hill blows up there and not under it (R701).
  fn wreck_place(&self) -> Vec3 {
    let seen = self.score.her.filter(|_| self.score.trial.is_none());
    let Some(heart) = seen else {
      return self.stage_middle();
    };
    let cell = BlockPos::containing(heart);
    let ground = self.generator.stage_plan().ground(cell.x, cell.z);
    let lies = ground.map(|feet| f64::from(feet) + DragonFight::LIES);
    let y = lies.map_or(heart.y, |lies| heart.y.min(lies));
    Vec3::new(heart.x, y, heart.z)
  }

  /// Whether he is in a tower that stands. After its blast there is no
  /// inside any more.
  fn is_in_a_tower(&self, time: &ScoreTime) -> bool {
    if self.score.trial.is_some() {
      return false;
    }
    let at = BlockPos::containing(self.place());
    let plan = self.generator.stage_plan();
    time.towers.iter().enumerate().any(|(number, tower)| {
      matches!(tower.stage, TowerStage::Whole | TowerStage::Broken)
        && plan.tower(number).body().contains(at)
    })
  }

  /// How strong the flash of the crystal of the tower `tower` is for him:
  /// the strongest in the tower itself, and nothing far away.
  fn glare(&self, tower: Option<usize>) -> f32 {
    let (inside, near, from, to) = GLARES;
    let there = self.place();
    let floor = self.spot(ScoreSpot::Floor, tower, there);
    let holds = tower
      .filter(|_| self.score.trial.is_none())
      .is_some_and(|tower| {
        let body = self.generator.stage_plan().tower(tower).body();
        body.contains(BlockPos::containing(there))
      });
    if holds {
      return inside;
    }
    let away = (there - floor).length();
    near * (1.0 - ((away - from) / (to - from)).clamp(0.0, 1.0)) as f32
  }

  /// Whether he is at the harbour or over it, counted level.
  fn is_by_the_harbour(&self) -> bool {
    let away = self.place() - self.stage_middle();
    away.horizontal_length() <= BY_THE_HARBOUR
  }

  /// The ticks since he has landed, while he stays there. In a trial there
  /// is no landing.
  fn landed_here(&self) -> Option<u32> {
    let landed = self.landed_since()?;
    let here = self.score.trial.is_none() && self.is_by_the_harbour();
    here.then_some(landed)
  }
}

// What the others ask for.
impl Session {
  /// Puts the mood, the beams, the round lights, the rings, the bursts, the
  /// motes and the shake into `sight` as they are `partial` of the way to
  /// the next tick. The dragon and the crystals are in it already.
  pub(super) fn show_score(&self, sight: &mut EndSight, partial: f32) {
    let partial = partial.clamp(0.0, 1.0);
    let score = &self.score;
    let [before, now] = score.mood;
    sight.mood = if before == now {
      now
    } else {
      before.toward(now, partial)
    };
    let [before, now] = score.motes;
    sight.motes = before + (now - before) * partial;
    score.lights.show(sight, partial);
    let time = self.score_time();
    let ticks = self.world.game_time as f64 + f64::from(partial);
    let mut swell = 0.0;
    if sight.dragon.is_some() || !sight.crystals.is_empty() {
      let seats = self.seats();
      light_surges(sight, &time, &seats, partial);
      let flare = score.lights.flared(partial);
      swell = light_beams(sight, &time, &seats, flare, ticks, partial);
      let struck = score.lights.struck_since(partial);
      light_crystals(sight, &time, &seats, &struck, partial);
    }
    light_her(sight, &time, score.lights.swollen(partial), swell, partial);
    light_balls(sight);
    if time.act == DragonAct::Falling {
      let clock = time.clock as f32 + partial;
      light_wreck(sight, self.wreck_place(), clock);
    }
    if self.light_turns(&time) {
      let lamp = self.generator.harbour_town().light().center();
      light_house(sight, lamp, ticks);
    }
  }

  /// Whether the beam of the lighthouse turns: from shortly before his
  /// landing on, and then always for one who is at the harbour.
  fn light_turns(&self, time: &ScoreTime) -> bool {
    let soon = || self.ticks_to_land().is_some_and(|t| t <= LIGHT_TURNS);
    self.score.trial.is_none()
      && match time.act {
        DragonAct::Falling => soon(),
        DragonAct::Gone => self.is_by_the_harbour(),
        _ => false,
      }
  }

  /// The colour of a flash over the picture and how much of it, last in
  /// `veil`.
  pub(super) fn flash_veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    self.score.lights.veil(partial.clamp(0.0, 1.0))
  }

  /// How loud the wind of the story is, 0 to 1 (`play_wind`).
  pub(super) fn story_wind(&self) -> f32 {
    self.score.wind
  }

  /// `dragon music` and `dragon score` (`dragon_command`): a track by
  /// itself, and a table of the score without her, 20 blocks before him.
  ///
  /// # Errors
  ///
  /// `OutOfRange` for a tick at which the scene is over, and `Failed` for a
  /// sub-command that is none of the score.
  pub(super) fn score_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    let told = match op {
      DragonOp::Music(tune) => {
        self.score.tune = tune;
        match tune {
          Some(MusicTrack::Fight) => "The music of the fight".to_owned(),
          Some(MusicTrack::Anger) => "The music of her anger".to_owned(),
          Some(MusicTrack::Fall) => "The music of the fall".to_owned(),
          None => "The music of the story again".to_owned(),
        }
      }
      DragonOp::Score(scene, tick) => {
        let ahead = Vec3::from_angles(self.player.body.yaw, 0.0);
        let at = self.place() + ahead * TRIAL_AHEAD;
        let trial = ScoreTrial::new(scene, tick, at);
        let refused = CommandError::OutOfRange {
          what: "tick",
          value: i64::from(tick),
        };
        self.score.trial = Some(trial.ok_or(refused)?);
        // The dread of the true story, or of the trial before this one.
        self.audio.leave_places();
        self.score.clocks = ScoreClocks::before_all();
        self.audio.ready_fight();
        format!("The score of {}, from tick {tick} on", scene.name())
      }
      _ => return Err(CommandError::Failed(NOT_THE_SCORE.to_owned())),
    };
    Ok(CommandOutput::line(told))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::ops::Range;
  use std::path::{Path, PathBuf};

  use haiku_core::{EndGate, StoryTick, Tower};
  use haiku_mobs::LightRing;

  use super::super::score_clock::ScoreClock;
  use super::super::score_rows::acts_in;
  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;
  use crate::score_scene::ScoreScene;

  /// A session in the End, far from the stage, in a folder of the name
  /// `tag`, which it gives too.
  fn the_end(tag: &str) -> (Session, PathBuf) {
    let dir = scratch(tag);
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    stand(&mut session, Vec3::new(100.5, 51.0, 0.5));
    (session, dir)
  }

  /// Ends the test of `session`, whose folder is `dir`.
  fn done(session: Session, dir: &Path) {
    drop(session);
    std::fs::remove_dir_all(dir).expect("scratch dir removed");
  }

  /// How many sounds the table of `clock` has in `ticks`.
  fn sounds(clock: ScoreClock, ticks: Range<u32>) -> u64 {
    let acts = acts_in(clock, ticks);
    let heard = acts.iter().filter(|act| {
      matches!(
        act,
        ScoreAct::Sound(..)
          | ScoreAct::Breaks(..)
          | ScoreAct::Beat(_)
          | ScoreAct::Tick(_)
      )
    });
    heard.count() as u64
  }

  /// `ticks` ticks of the story in the record, moved by hand, and of the
  /// score for one who is near the stage.
  fn go_on(session: &mut Session, ticks: u32) {
    for _ in 0..ticks {
      session.level.dragon.tick(StoryTick {
        on_stage: true,
        left_platform: true,
        sees_her: true,
        landed: false,
      });
      session.tell_score(true);
    }
  }

  #[test]
  fn r647_a_command_runs_each_table_without_her() {
    let (mut session, dir) = the_end("r647_trial");
    for (scene, clock, over) in [
      (ScoreScene::Coming, ScoreClock::Coming, 282),
      (ScoreScene::Crystal, ScoreClock::Crystal, Tower::BLAST + 100),
      (ScoreScene::Arrows, ScoreClock::ByArrows, 250),
      (ScoreScene::Hand, ScoreClock::ByHand, 247),
      (ScoreScene::Wreck, ScoreClock::Wreck, 400),
    ] {
      let before = session.sound_count;
      let told = session.score_command(DragonOp::Score(scene, 0));
      assert!(told.expect("it runs").lines[0].contains(scene.name()));
      for tick in 0..over {
        session.tick_score();
        assert!(session.score.trial.is_some(), "{scene:?} at {tick}");
      }
      let wanted = sounds(clock, 0..over);
      assert!(wanted > 0);
      // The ring of the blast passes him, which is in no table.
      let gust = u64::from(scene == ScoreScene::Crystal);
      let heard = session.sound_count - before;
      assert_eq!(heard, wanted + gust, "{scene:?}");
      if scene == ScoreScene::Wreck {
        let fall = MusicCue::of(MusicTrack::Fall);
        assert_eq!(session.score.cue, Some(fall));
      }
      session.tick_score();
      assert!(session.score.trial.is_none(), "{scene:?} is over");
      assert_eq!(session.score.cue, None, "{scene:?}");
    }
    let late = session.score_command(DragonOp::Score(ScoreScene::Hand, 247));
    let refused = CommandError::OutOfRange {
      what: "tick",
      value: 247,
    };
    assert_eq!(late, Err(refused));
    assert!(session.score_command(DragonOp::Come).is_err());
    done(session, &dir);
  }

  #[test]
  fn r647_the_music_of_a_trial_ends_with_it_where_she_is_gone() {
    let (mut session, dir) = the_end("r647_trial_gone");
    session.level.dragon.act = DragonAct::Gone;
    session
      .score_command(DragonOp::Score(ScoreScene::Wreck, 0))
      .expect("it runs");
    for _ in 0..400 {
      session.tick_score();
    }
    let fall = Some(MusicCue::of(MusicTrack::Fall));
    assert_eq!(session.score.cue, fall);
    session.tick_score();
    assert!(session.score.trial.is_none(), "it is over");
    assert_eq!(session.score.cue, None);
    done(session, &dir);
  }

  #[test]
  fn r647_the_first_tick_of_the_wreck_is_white_and_shakes() {
    let (mut session, dir) = the_end("r647_white");
    session
      .score_command(DragonOp::Score(ScoreScene::Wreck, 0))
      .expect("it runs");
    session.tick_score();
    let (rgb, much) = session.flash_veil(1.0).expect("it flashes");
    assert_eq!(rgb, Rgb::from_hex(0xFF_FF_FF));
    assert!((much - 0.85).abs() < 1e-6, "{much}");
    let mut sight = EndSight::default();
    session.show_score(&mut sight, 0.5);
    assert_eq!(sight.mood, EndMood::WHITE);
    assert!(sight.shake > 0.95 && sight.shake <= 1.0);
    assert_eq!(sight.bursts.len(), 3);
    assert_eq!(sight.halos.len(), 1, "the light of the explosion");
    for _ in 0..29 {
      session.tick_score();
    }
    assert_eq!(session.flash_veil(0.0), None);
    let mut sight = EndSight::default();
    session.show_score(&mut sight, 0.5);
    assert_eq!(sight.rings.len(), 1, "it runs since tick 4");
    assert!(sight.bursts.len() > 3 && sight.bursts.len() <= 24);
    done(session, &dir);
  }

  #[test]
  fn r703_the_wreck_right_after_a_blast_is_no_brighter_than_white() {
    let (mut session, dir) = the_end("r703_white");
    let blast = DragonOp::Score(ScoreScene::Crystal, Tower::BLAST - 1);
    session.score_command(blast).expect("it runs");
    for _ in 0..3 {
      session.tick_score();
    }
    assert!(session.score.lights.blazes() > 0.9);
    let wreck = DragonOp::Score(ScoreScene::Wreck, 0);
    session.score_command(wreck).expect("it runs");
    session.tick_score();
    assert!(session.score.lights.blazes() > 0.8, "it still burns");
    // `LightMap::build_in` of haiku_render panics beyond 1.
    assert_eq!(session.score.mood[1].light, 1.0);
    done(session, &dir);
  }

  #[test]
  fn r647_nothing_is_heard_or_seen_at_his_old_island() {
    let (mut session, dir) = the_end("r647_old_island");
    let here = session.sound_count;
    for act in DragonAct::ALL {
      if act == DragonAct::Falling {
        continue;
      }
      session.score = ScoreWatch::default();
      session.level.dragon.act = act;
      session.level.dragon.towers = [Tower::DOWN; 4];
      for clock in 0..30 {
        session.level.dragon.clock = clock;
        session.tell_score(false);
        assert_eq!(session.score.cue, None, "{act:?}: no track");
      }
      let mut sight = EndSight::default();
      session.show_score(&mut sight, 0.5);
      assert_eq!(sight.mood, EndMood::STILL, "{act:?}");
      assert_eq!((sight.shake, sight.motes), (0.0, 0.0), "{act:?}");
      assert!(sight.bursts.is_empty() && sight.rings.is_empty());
      assert_eq!(session.flash_veil(0.5), None);
      assert_eq!(session.story_wind(), 0.0);
    }
    assert_eq!(session.sound_count, here, "no sound");
    done(session, &dir);
  }

  #[test]
  fn r647_the_track_plays_on_unheard_for_one_who_comes_back() {
    let (mut session, dir) = the_end("r647_border");
    session.level.dragon.act = DragonAct::Circling;
    let fight = MusicCue::of(MusicTrack::Fight);
    let unheard = MusicCue {
      level: 0.0,
      ..fight
    };
    session.tell_score(true);
    assert_eq!(session.score.cue, Some(fight));
    assert_eq!(session.score.mood[1], EndMood::HERS);
    for _ in 0..PLAYS_ON {
      session.tell_score(false);
      assert_eq!(session.score.cue, Some(unheard));
    }
    assert_eq!(session.score.mood[1], EndMood::STILL);
    session.tell_score(true);
    assert_eq!(session.score.cue, Some(fight));
    for _ in 0..=PLAYS_ON {
      session.tell_score(false);
    }
    assert_eq!(session.score.cue, None, "he has gone for good");
    done(session, &dir);
  }

  #[test]
  fn r647_a_gate_within_the_end_leaves_the_stage_behind_at_once() {
    let (mut session, dir) = the_end("r647_gate");
    session.level.dragon.act = DragonAct::Circling;
    session.tick_score();
    assert!(session.score.readied && !session.score.near);
    let fight = Some(MusicCue::of(MusicTrack::Fight));
    // The land of the other place may be there before the next tick of the
    // score, and then there is no arrival any more.
    for lands in [false, true] {
      session.tell_score(true);
      assert_eq!(session.score.cue, fight);
      assert_eq!(session.score.mood[1], EndMood::HERS);
      session.take_gate(EndGate::Old).expect("the disk takes it");
      if lands {
        session.arrival = None;
      }
      let here = session.sound_count;
      for _ in 0..3 {
        session.tick_score();
        assert_eq!(session.score.cue, None, "no track: {lands}");
        assert_eq!(session.score.mood, [EndMood::STILL; 2], "{lands}");
        assert!(session.score.readied && !session.score.near);
      }
      assert_eq!(session.sound_count, here, "no sound: {lands}");
      session.arrival = None;
    }
    done(session, &dir);
  }

  #[test]
  fn r647_the_story_is_heard_in_a_tower_as_the_tables_have_it() {
    let (mut session, dir) = the_end("r647_story");
    let site = session.generator.stage_plan().tower(1);
    let gallery = site.floor().center() + Vec3::new(5.0, 96.0, 0.0);
    stand(&mut session, gallery);
    session.tell_score(true);
    let start = session.sound_count;
    go_on(&mut session, 1 + DragonRecord::COMES);
    let coming = sounds(ScoreClock::Coming, 0..DragonRecord::COMES);
    assert_eq!(session.sound_count - start, coming);
    let level = |session: &Session| {
      session.score.cue.expect("there is music").level
    };
    assert_eq!(level(&session), 0.6, "he is inside");

    let start = session.sound_count;
    assert!(session.level.dragon.break_glass(1));
    go_on(&mut session, Tower::LANDS);
    assert_eq!(level(&session), 0.35, "the clock runs");
    let mut sight = EndSight::default();
    session.show_score(&mut sight, 0.5);
    assert_eq!(sight.rings.len(), 2, "one runs out, one climbs up to him");
    // The wave comes out of the well and runs over gallery and rim.
    go_on(&mut session, Tower::SURGES - Tower::LANDS);
    let mut sight = EndSight::default();
    session.show_score(&mut sight, 0.5);
    let over = |ring: &&LightRing| {
      ring.at.y > gallery.y && ring.width == 3.0
    };
    assert_eq!(sight.rings.iter().filter(over).count(), 2);
    assert!(sight.shake > 0.7, "{}", sight.shake);
    go_on(&mut session, Tower::BLAST - Tower::SURGES);
    let (rgb, much) = session.flash_veil(1.0).expect("the blast flashes");
    assert_eq!(rgb, Rgb::from_hex(0xFF_FF_FF), "white");
    assert!((much - 0.85).abs() < 1e-6, "{much}: in the tower itself");
    let dark = session.score.mood[1].light;
    go_on(&mut session, 1);
    let light = session.score.mood[1].light;
    assert!(light > dark + 0.3, "{light}: it lights the land");
    let mut sight = EndSight::default();
    session.show_score(&mut sight, 0.5);
    let leans = |ring: &&LightRing| ring.slope != (0.0, 0.0);
    assert_eq!(sight.rings.iter().filter(leans).count(), 3, "one ring");
    go_on(&mut session, 9);
    // One sound more than the table has: the ring has passed him.
    let crystal = sounds(ScoreClock::Crystal, 0..Tower::BLAST + 7);
    assert_eq!(session.sound_count - start, crystal + 1);
    assert_eq!(level(&session), 1.0, "there is no inside any more");
    done(session, &dir);
  }

  #[test]
  fn r647_the_embers_of_the_fight_go_out_with_it() {
    let (mut session, dir) = the_end("r647_embers");
    session.level.dragon.act = DragonAct::Angry;
    session.level.dragon.towers = [Tower::DOWN; 4];
    let here = session.place();
    let rings = |session: &Session| {
      let mut sight = EndSight::default();
      session.show_score(&mut sight, 0.5);
      sight.rings.len()
    };
    session.tell_score(true);
    session.perform(ScoreAct::Lie, None, here);
    session.tell_score(true);
    assert_eq!(rings(&session), 1, "they lie and burn");
    // The deciding hit, from which on nothing hurts him.
    session.level.dragon.act = DragonAct::ByArrows;
    session.tell_score(true);
    assert_eq!(rings(&session), 0);
    // A command, or his waking after a death, lets the fight begin anew.
    session.level.dragon.act = DragonAct::Circling;
    session.perform(ScoreAct::Lie, None, here);
    assert_eq!(rings(&session), 1);
    session.resume_fight();
    assert_eq!(rings(&session), 0);
    done(session, &dir);
  }

  #[test]
  fn r647_the_flash_of_a_crystal_goes_by_how_far_he_is() {
    let (mut session, dir) = the_end("r647_glare");
    let pit = session.pit(2);
    for (away, wanted) in [(30.0, 0.85), (100.0, 0.425), (170.0, 0.0)] {
      stand(&mut session, pit + Vec3::new(away, 0.0, 0.0));
      let strength = session.glare(Some(2));
      assert!((strength - wanted).abs() < 1e-3, "{away}: {strength}");
    }
    stand(&mut session, pit + Vec3::new(3.0, 80.0, 0.0));
    assert_eq!(session.glare(Some(2)), 0.85);
    // The clock is heard from below, and as if it were 40 blocks away.
    let reach = reach_of(Sound::CrystalTick);
    let spot = ScoreSpot::Floor;
    let voice = session.voice(spot, reach, Some(2), Vec3::ZERO);
    assert_eq!(voice, VoicePlace::Toward(pit, 40.0));
    done(session, &dir);
  }

  #[test]
  fn r647_her_heart_beats_faster_the_less_is_left_of_it() {
    let (mut session, dir) = the_end("r647_pulse");
    session.level.dragon.act = DragonAct::Angry;
    session.level.dragon.towers = [Tower::DOWN; 4];
    for (hearts, ticks) in [(6, 22), (3, 15), (2, 12), (1, 10)] {
      session.score = ScoreWatch::default();
      session.level.dragon.hearts = hearts;
      let mut beats = Vec::new();
      for tick in 0..100_u32 {
        let before = session.sound_count;
        session.tell_score(true);
        if session.sound_count > before {
          beats.push(tick);
          let light = session.score.mood[1].light;
          assert!((light - EndMood::ANGER.light - 0.02).abs() < 1e-6);
        }
      }
      let wanted: Vec<u32> = (0..100).step_by(ticks).collect();
      assert_eq!(beats, wanted, "{hearts} parts are left");
    }
    done(session, &dir);
  }

  #[test]
  fn r647_the_wreck_is_heard_once_with_its_music_and_not_after_a_load() {
    let (mut session, dir) = the_end("r647_wreck");
    session.level.dragon.act = DragonAct::ByArrows;
    session.level.dragon.clock = DragonRecord::BY_ARROWS - 1;
    session.tell_score(true);
    let start = session.sound_count;
    go_on(&mut session, 1);
    assert_eq!(session.level.dragon.act, DragonAct::Falling);
    assert_eq!(session.score.cue, None, "silence before it begins");
    go_on(&mut session, FALL_AT);
    let fall = Some(MusicCue::of(MusicTrack::Fall));
    assert_eq!(session.score.cue, fall);
    go_on(&mut session, 100);
    let wreck = sounds(ScoreClock::Wreck, 0..282);
    assert_eq!(session.sound_count - start, wreck);
    // It goes on when he has landed, wherever he is.
    session.level.dragon.act = DragonAct::Gone;
    session.tell_score(false);
    assert_eq!(session.score.cue, fall);
    // After a load in the fall the rows go on and the music begins. After
    // one that comes later it does not.
    session.score = ScoreWatch::default();
    session.tell_score(false);
    assert_eq!(session.score.cue, None);
    session.score = ScoreWatch::default();
    session.level.dragon.act = DragonAct::Falling;
    session.level.dragon.clock = 40;
    let start = session.sound_count;
    session.tell_score(false);
    assert_eq!(session.sound_count, start, "row 40 was heard before");
    assert_eq!(session.score.cue, None, "it is not time yet");
    go_on(&mut session, 20);
    assert_eq!(session.sound_count, start + 1, "the row of tick 60");
    go_on(&mut session, FALL_AT - 60);
    assert_eq!(session.score.cue, fall);
    done(session, &dir);
  }

  #[test]
  fn r647_she_growls_once_for_one_who_does_not_look() {
    let (mut session, dir) = the_end("r647_waits");
    session.level.dragon.act = DragonAct::ByHand;
    session.level.dragon.clock = DragonRecord::WAITS_AT;
    let start = session.sound_count;
    for tick in 0..100 {
      session.tell_score(true);
      let wanted = u64::from(tick >= WAITS_FOR);
      assert_eq!(session.sound_count - start, wanted, "{tick}");
    }
    let growl = reach_of(Sound::DragonGrowl);
    let soft = ScoreSpot::Softly;
    let voice = session.voice(soft, growl, None, Vec3::ZERO);
    let VoicePlace::At(at) = voice else {
      panic!("it stands still: {voice:?}");
    };
    let away = (at - session.player.eye_pos()).length();
    assert!((away - 150.0).abs() < 1e-6, "{away}: softly");
    done(session, &dir);
  }

  #[test]
  fn r701_she_blows_up_on_the_ground_on_which_she_lies_or_falls() {
    let (mut session, dir) = the_end("r701_wreck_place");
    let middle = session.stage_middle();
    let mut wreck = |east: f64, up: f64, south: f64| {
      let heart = middle + Vec3::new(east, up, south);
      session.score.her = Some(heart);
      let off = session.wreck_place() - middle;
      assert_eq!((off.x, off.z), (east, south));
      off.y
    };
    // She has fallen on her head, with her heart 27 blocks over it.
    assert_eq!(wreck(0.5, 27.0, 0.5), DragonFight::LIES);
    // She lies on the northern hill, which is 12 layers high.
    let lies = 12.0 + DragonFight::LIES;
    assert_eq!(wreck(4.5, lies, -111.5), lies);
    // Before one who looks out over the edge she lies in the air.
    assert_eq!(wreck(300.0, 1.0, 0.5), 1.0);
    session.score.her = None;
    assert_eq!(session.wreck_place(), middle, "after a load");
    done(session, &dir);
  }

  #[test]
  fn r647_a_track_is_tried_and_all_of_it_ends_with_the_end() {
    let (mut session, dir) = the_end("r647_tune");
    session
      .score_command(DragonOp::Music(Some(MusicTrack::Anger)))
      .expect("it plays");
    session.tick_score();
    let anger = MusicCue::of(MusicTrack::Anger);
    assert_eq!(session.score.cue, Some(anger));
    session
      .score_command(DragonOp::Music(None))
      .expect("it ends");
    session.tick_score();
    assert_eq!(session.score.cue, None);
    session
      .score_command(DragonOp::Score(ScoreScene::Wreck, 0))
      .expect("it runs");
    session.tick_score();
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    session.tick_score();
    assert!(session.score.trial.is_none() && session.score.cue.is_none());
    assert_eq!(session.flash_veil(0.5), None);
    done(session, &dir);
  }

  #[test]
  fn r647_what_sounds_from_a_tower_ends_when_he_leaves_the_stage() {
    let mut watch = ScoreWatch::default();
    let crystal = DragonAct::Circling;
    for (near, wanted) in [
      (false, (false, false)),
      (true, (true, false)),
      (true, (false, false)),
      // He runs over the edge, and stands at the arrival a tick later.
      (false, (false, true)),
      (true, (true, false)),
    ] {
      assert_eq!(watch.moves(near, crystal), wanted);
    }
    // The bell and the last roar go on when he has landed.
    assert_eq!(watch.moves(false, DragonAct::Gone), (false, false));

    watch.near = true;
    assert!(watch.sets_out(1, crystal), "through a gate");
    assert!(!watch.sets_out(1, crystal), "once");
    assert!(!watch.sets_out(2, DragonAct::Falling), "no gate is open");
    watch.near = false;
    assert!(!watch.sets_out(3, crystal), "from his old island");
  }

  #[test]
  fn r647_the_rush_is_there_when_she_is() {
    let mut watch = ScoreWatch::default();
    let mut rushes = |counts: &[u32]| -> Vec<f32> {
      let mut out = Vec::new();
      for &left in counts {
        out.extend(watch.rush(Some(left)));
      }
      watch.rush(None);
      out
    };
    // Laid anew on the way in, it comes no second time.
    assert_eq!(rushes(&[90, 70, 69, 68, 74, 69, 30, 0]), [1.0]);
    assert_eq!(rushes(&[46, 45]), [1.5]);
    // The next pass has its own, also when she is not told of as gone.
    assert_eq!(rushes(&[69, 2, 240, 70, 69]), [1.0, 1.0]);
    assert!(rushes(&[20, 19]).is_empty(), "too late for it");
    let fastest = rushes(&[35])[0];
    assert!(fastest > 1.9 && fastest <= 2.0, "{fastest}");
  }

  #[test]
  fn r647_no_more_than_four_of_them_scream_at_once() {
    let mut watch = ScoreWatch::default();
    let all: Vec<f32> = (0..24).filter_map(|_| watch.scream()).collect();
    assert_eq!(all, [0.9, 0.97, 1.03, 1.1]);
    for _ in 0..39 {
      watch.step();
    }
    assert_eq!(watch.scream(), None);
    watch.step();
    assert_eq!(watch.scream(), Some(0.9));
  }
}
