//! The pedestals of the ritual in the session (design 6.3, 6.4; R533):
//! the ritual's tick, the binding of the compass, the reading of a held
//! compass, and what the pedestals and the ritual sound like (R610).
//!
//! The sounds of a ritual go by the clock of its keystone. The clock is
//! saved with the chunk and comes to each tick once, so a ritual that is
//! loaded in the middle goes on with the cues that are left, and one that
//! stands still is silent.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_content::ItemKind;
use haiku_core::{BlockPos, ChunkPos, DimensionId, Vec3};
use haiku_items::{
  BlockEntity, CompassReading, CompassTarget, Hand, RITUAL_TICKS,
};
use haiku_player::{
  advance_ritual, complete_ritual, running_keystones, RitualStep,
};

use super::{block_centre, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The pitches of the chime for the twelve eyes, as they are set and as they
/// go round the ring in the ritual: a major scale from its fourth note up to
/// the keynote (APPROX, R610). Twelve notes of a scale take an octave and a
/// fifth.
const NOTES: [f32; 12] = [
  0.6, 0.675, 0.75, 0.84375, 0.9, 1.0125, 1.125, 1.2, 1.35, 1.5, 1.6875, 1.8,
];

/// What is heard of a ritual: the tick of it, the sound, its pitch, and the
/// eye that it comes from, by its pedestal in x and z from the keystone, or
/// `None` for the keystone itself (APPROX, R610).
///
/// The chimes go round the ring, ever closer together, up to the flash,
/// which the renderer has from tick 90 on. The clips of the flash swell and
/// are loudest 8 to 18 ticks after their start. So the flash plays at twice
/// the speed: it is loudest while it is seen, and has sunk when the eyes go
/// and the compass locks at tick 100. By the measured peaks of the clips,
/// all that sounds at the keystone comes to 0.9 of the loudest that one clip
/// can be.
const CUES: [Cue; 17] = [
  (1, Sound::RitualStart, 1.0, None),
  (1, Sound::RitualVoice, 1.0, None),
  (20, Sound::RitualChime, NOTES[0], Some((-1, -2))),
  (30, Sound::RitualChime, NOTES[1], Some((0, -2))),
  (39, Sound::RitualChime, NOTES[2], Some((1, -2))),
  (47, Sound::RitualChime, NOTES[3], Some((2, -1))),
  (55, Sound::RitualChime, NOTES[4], Some((2, 0))),
  (62, Sound::RitualChime, NOTES[5], Some((2, 1))),
  (68, Sound::RitualChime, NOTES[6], Some((1, 2))),
  (74, Sound::RitualChime, NOTES[7], Some((0, 2))),
  (79, Sound::RitualChime, NOTES[8], Some((-1, 2))),
  (83, Sound::RitualChime, NOTES[9], Some((-2, 1))),
  (86, Sound::RitualChime, NOTES[10], Some((-2, 0))),
  (88, Sound::RitualChime, NOTES[11], Some((-2, -1))),
  (90, Sound::RitualFlash, 2.0, None),
  (RITUAL_TICKS, Sound::EyesSpent, 1.0, None),
  (RITUAL_TICKS, Sound::CompassMade, 1.0, None),
];

/// The share of the ritual after which the eyes slide toward the keystone,
/// as the renderer draws them (R537).
const SLIDE_START: f64 = 0.3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cue of a ritual: its tick, its sound, its pitch, and the eye that it
/// comes from (R610; see `CUES`).
type Cue = (u16, Sound, f32, Option<(i32, i32)>);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Step 8c: counts down each running ritual whose keystone lies in the
  /// ticking set, one tick (design 6.3; R533). A ritual in a chunk that
  /// does not tick stands still, and its clock is saved with the chunk.
  ///
  /// When the clock reaches 0 the twelve eyes are used up and a compass
  /// bound to the door of the Gatehouse of the stronghold nearest to the
  /// keystone lies on it (design 6.4). The ritual runs in the Overworld
  /// only, so the generator here is the Overworld's.
  ///
  /// A superflat world has no Gatehouse that the compass could point to.
  /// A ritual there ends in the tick in which it starts, with nothing heard,
  /// and the eyes stay on display, as in another dimension (APPROX, R665).
  ///
  /// Each step is heard (`hear_ritual`; R610).
  pub(super) fn tick_pedestals(&mut self, ticking: &[ChunkPos]) {
    if !self.generator.has_strongholds() {
      self.end_vain_rituals();
      return;
    }
    let running = running_keystones(&self.block_entities);
    self.hear_lost_keystones(&running);
    for keystone in running {
      if !ticking.contains(&keystone.chunk()) {
        continue;
      }
      let step =
        advance_ritual(&self.world, &mut self.block_entities, keystone);
      self.hear_ritual(keystone, step);
      if step != RitualStep::Done {
        continue;
      }
      let site = self
        .generator
        .stronghold_site_nearest(keystone.x, keystone.z);
      let target = CompassTarget {
        door: site.door(),
        dimension: self.dimension,
      };
      let c = self.world.content();
      complete_ritual(&mut self.block_entities, keystone, target, c);
    }
  }

  /// Ends every ritual that runs, with nothing made and the eyes where they
  /// lie (R665).
  fn end_vain_rituals(&mut self) {
    for keystone in running_keystones(&self.block_entities) {
      let Some(BlockEntity::Pedestal(e)) =
        self.block_entities.get_mut(keystone)
      else {
        panic!("the keystone at {keystone:?} keeps the clock of its ritual");
      };
      e.cancel_ritual();
    }
  }

  /// Plays the item that was set on the pedestal at `pos` (R610). With an
  /// Eye of Ender the chime of the ritual sounds, a note higher for each of
  /// the `eyes` that lay on the other pedestals of its figure, so the player
  /// hears that he gets somewhere. Where no ritual can start it is always
  /// the lowest note.
  ///
  /// The note is that of the chime, which has one clip. The three clips of
  /// an eye that is set lie up to 1.33 to 1 apart in pitch and come in no
  /// order, so no line of notes could be heard on them.
  pub(super) fn pedestal_set(&mut self, pos: BlockPos, eyes: Option<usize>) {
    let at = block_centre(pos);
    let Some(eyes) = eyes else {
      self.play_at_pitch(Sound::PedestalSet, 1.0, at);
      return;
    };
    self.play_at_pitch(Sound::EyeSet, 1.0, at);
    self.play_at_pitch(Sound::RitualChime, NOTES[eyes], at);
  }

  /// Plays the eye that went into the End Portal Frame at `pos` (the owner:
  /// "We need sound effects when inserting ender eyes into the end portals";
  /// R692): the eye, and with it the chime of the pedestals, a note higher
  /// for each of the `eyes` that the ring held already. The one that has
  /// `opened` the portal is followed by the sound of the portal itself.
  pub(super) fn eye_framed(
    &mut self,
    pos: BlockPos,
    eyes: usize,
    opened: Option<BlockPos>,
  ) {
    self.pedestal_set(pos, Some(eyes));
    if let Some(middle) = opened {
      let at = block_centre(middle);
      self.play_at_pitch(Sound::PortalOpens, 1.0, at);
    }
  }

  /// Plays what `step` of the ritual at `keystone` sounds like (R610): the
  /// cues of the tick that its clock has come to, or the end of a ritual
  /// that is broken off. A ritual that waits is silent.
  fn hear_ritual(&mut self, keystone: BlockPos, step: RitualStep) {
    if matches!(step, RitualStep::Cancelled | RitualStep::Done) {
      self.rituals.retain(|k| *k != keystone);
    }
    match step {
      RitualStep::Paused => {}
      RitualStep::Cancelled => self.hear_broken_ritual(keystone),
      RitualStep::Running | RitualStep::Done => self.hear_cues(keystone),
    }
  }

  /// Plays the cues of the tick that the ritual at `keystone` has come to
  /// (R610).
  fn hear_cues(&mut self, keystone: BlockPos) {
    let Some(BlockEntity::Pedestal(e)) = self.block_entities.get(keystone)
    else {
      panic!("the keystone at {keystone:?} keeps the clock of its ritual");
    };
    let tick = RITUAL_TICKS - e.ritual_left();
    for (due, sound, pitch, eye) in CUES {
      if due == tick {
        self.play_at_pitch(sound, pitch, cue_place(keystone, eye, tick));
      }
    }
  }

  /// Plays the end of each ritual whose keystone went since the last tick,
  /// and keeps the `running` ones for the next (R610). The clock goes with
  /// the keystone, so no step tells of it. A keystone whose chunk was
  /// unloaded, or that lies in the dimension the player has left, has kept
  /// its clock and is silent.
  fn hear_lost_keystones(&mut self, running: &[BlockPos]) {
    let before = std::mem::replace(&mut self.rituals, running.to_vec());
    if self.dimension != DimensionId::Overworld {
      return;
    }
    for keystone in before {
      let loaded = self.world.block(keystone).is_some();
      if loaded && !running.contains(&keystone) {
        self.hear_broken_ritual(keystone);
      }
    }
  }

  /// Plays the end of a ritual with nothing made (R610).
  fn hear_broken_ritual(&mut self, keystone: BlockPos) {
    self.play_at_pitch(Sound::RitualBroken, 1.0, block_centre(keystone));
  }

  /// The reading of the Ender Compass in `hand`, for the player's place in
  /// the land and his heading, or `None` when the hand holds no compass
  /// (design 6.4; R533, R605). An unbound compass spins.
  pub fn held_compass_reading(&self, hand: Hand) -> Option<CompassReading> {
    let stack = self.player.inventory.hand(hand)?;
    if stack.def(self.world.content()).kind != ItemKind::EnderCompass {
      return None;
    }
    Some(CompassReading::of(
      stack.compass.as_ref(),
      self.dimension,
      self.place(),
      self.player.body.yaw,
    ))
  }

  /// The line that shows the reading of the compass in the main hand, or
  /// else the off hand (R533), for example "Ender compass: 312 cells, to
  /// the left". Until the needle is drawn this is how the owner reads it.
  pub fn compass_line(&self) -> Option<String> {
    [Hand::Main, Hand::Off]
      .into_iter()
      .find_map(|hand| self.held_compass_reading(hand))
      .map(|reading| reading.describe())
  }
}

/// Where a cue of the ritual at `keystone` is heard at its tick (R610): at
/// the middle of the keystone, or at the eye of the pedestal that lies `eye`
/// in x and z from it. That is where the renderer has the eye on its way to
/// the keystone. APPROX: how high it has risen is left out.
fn cue_place(
  keystone: BlockPos,
  eye: Option<(i32, i32)>,
  tick: u16,
) -> Vec3 {
  let middle = block_centre(keystone);
  let Some((dx, dz)) = eye else {
    return middle;
  };
  let gone = f64::from(tick) / f64::from(RITUAL_TICKS);
  let way = ((gone - SLIDE_START) / (1.0 - SLIDE_START)).clamp(0.0, 1.0);
  let left = 1.0 - way * way * (3.0 - 2.0 * way);
  middle + Vec3::new(f64::from(dx) * left, 0.0, f64::from(dz) * left)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::BTreeSet;
  use std::path::Path;
  use std::rc::Rc;
  use std::thread;
  use std::time::{Duration, Instant};

  use haiku_audio::{Audio, SoundBank, SAMPLE_RATE_HZ};
  use haiku_content::{BlockKind, BlockStateId, Content};
  use haiku_core::{DimensionHeights, Rng, TICKS_PER_SECOND};
  use haiku_gen::Generator;
  use haiku_items::{figure_cells, ItemStack, Pedestal, FIGURE_OFFSETS};
  use haiku_player::{start_ritual_after_set, GameMode, PlayerEvent};
  use haiku_save::{
    ChunkCapture, ChunkLoad, LevelData, SaveLayout, WorldSave,
  };
  use haiku_world::{
    Chunk, ChunkStatus, Clock, Difficulty, FlatPreset, GameRules,
    SetBlockFlags, Weather, WorldType,
  };

  /// The keystone of the test figure, inside chunk (0, 0).
  const KEY: BlockPos = BlockPos::new(8, 64, 8);

  /// A new folder for a test world, emptied first.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_pedestals_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A session on a new empty world kept under `dir`, with chunk (0, 0)
  /// loaded and a figure of pedestals around `KEY`, each of the twelve
  /// holding an eye, and no ritual running yet.
  fn figure_session(tag: &str) -> Session {
    let c = Content::get();
    let dir = scratch(tag);
    let level = LevelData {
      world_name: "pedestals".to_owned(),
      seed: 7,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(1)),
      spawn: BlockPos::new(0, 64, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: false,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: haiku_save::StrongholdRecord::new(),
      end: haiku_save::EndRecord::default(),
      dream: haiku_save::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    let mut session =
      Session::create(save, level, c, 1, audio).expect("the session opens");
    let mut chunk = Chunk::new(KEY.chunk(), DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
    put_figure(&mut session, KEY);
    session
  }

  /// Puts a figure of pedestals around the keystone cell `key`, each of the
  /// twelve holding an eye.
  fn put_figure(session: &mut Session, key: BlockPos) {
    let c = Content::get();
    let put = |session: &mut Session, p: BlockPos, kind: BlockKind| {
      let state = c.blocks.default_state(kind);
      session
        .world
        .set_block(p, state, SetBlockFlags::RAW)
        .expect("the cell is in the loaded chunk");
    };
    put(session, key, BlockKind::KeystonePedestal);
    for cell in figure_cells(key) {
      put(session, cell, BlockKind::Pedestal);
      let mut p = Pedestal::new();
      p.set(ItemStack::of(ItemKind::EyeOfEnder, 1, c));
      session
        .block_entities
        .insert(cell, BlockEntity::Pedestal(Box::new(p)));
    }
  }

  fn start(session: &mut Session) {
    start_at(session, KEY);
  }

  fn start_at(session: &mut Session, key: BlockPos) {
    let first = figure_cells(key)[0];
    assert!(start_ritual_after_set(
      &session.world,
      &mut session.block_entities,
      first
    ));
  }

  fn ritual_left(session: &Session) -> u16 {
    match session.block_entities.get(KEY) {
      Some(BlockEntity::Pedestal(p)) => p.ritual_left(),
      other => panic!("the keystone holds a pedestal, not {other:?}"),
    }
  }

  fn keystone_item(session: &Session) -> Option<ItemStack> {
    match session.block_entities.get(KEY) {
      Some(BlockEntity::Pedestal(p)) => p.item().cloned(),
      _ => None,
    }
  }

  fn run(session: &mut Session, ticks: u16) {
    let chunks = session.world.chunk_positions();
    for _ in 0..ticks {
      session.tick_pedestals(&chunks);
    }
  }

  #[test]
  fn r533_the_ritual_binds_the_compass_to_the_nearest_gatehouse_door() {
    let c = Content::get();
    let mut session = figure_session("binds");
    start(&mut session);
    run(&mut session, RITUAL_TICKS - 1);
    assert_eq!(ritual_left(&session), 1, "one tick to go");
    assert_eq!(keystone_item(&session), None);
    run(&mut session, 1);
    let site = session.generator.stronghold_site_nearest(KEY.x, KEY.z);
    let compass = keystone_item(&session).expect("the compass floats");
    assert_eq!(compass.def(c).kind, ItemKind::EnderCompass);
    let target = compass.compass.expect("the compass is bound");
    assert_eq!(target.door, site.door(), "the Generator's answer");
    assert_eq!(target.dimension, DimensionId::Overworld);
    for cell in figure_cells(KEY) {
      let Some(BlockEntity::Pedestal(p)) = session.block_entities.get(cell)
      else {
        panic!("the pedestal at {cell:?} remains");
      };
      assert!(p.item().is_none(), "the eye at {cell:?} is gone");
    }
  }

  #[test]
  fn r665_a_ritual_makes_nothing_in_a_superflat_world() {
    let c = Content::get();
    let mut session = figure_session("flat");
    session.generator = std::sync::Arc::new(Generator::for_world(
      WorldType::Flat(FlatPreset::CLASSIC),
      DimensionId::Overworld,
      7,
      c,
    ));
    start(&mut session);
    run(&mut session, RITUAL_TICKS + 1);
    assert!(running_keystones(&session.block_entities).is_empty());
    assert_eq!(keystone_item(&session), None, "no compass");
    for cell in figure_cells(KEY) {
      let Some(BlockEntity::Pedestal(p)) = session.block_entities.get(cell)
      else {
        panic!("the pedestal at {cell:?} remains");
      };
      assert!(p.item().is_some(), "the eye at {cell:?} is kept");
    }
  }

  #[test]
  fn r533_a_ritual_in_a_chunk_that_does_not_tick_stands_still() {
    let mut session = figure_session("stands");
    start(&mut session);
    for _ in 0..5 {
      session.tick_pedestals(&[]);
    }
    assert_eq!(ritual_left(&session), RITUAL_TICKS);
    run(&mut session, 5);
    assert_eq!(ritual_left(&session), RITUAL_TICKS - 5);
  }

  #[test]
  fn r533_a_ritual_survives_a_save_and_reload_in_the_middle() {
    let mut session = figure_session("reload");
    start(&mut session);
    run(&mut session, 40);
    // The chunk is written as `save_all` writes it and read back.
    let chunk = session.world.chunk(KEY.chunk()).expect("loaded");
    let entries = session.block_entities.in_chunk(KEY.chunk());
    let copy = ChunkCapture {
      chunk: chunk.clone(),
      block_entities: entries
        .into_iter()
        .map(|(pos, entity)| (pos, entity.clone()))
        .collect(),
      ticks: Vec::new(),
      game_time: session.world.game_time,
      entity_blob: Vec::new(),
    };
    session.save.save_chunks(vec![copy]).expect("the chunk is written");
    let load = session
      .save
      .load_chunk(KEY.chunk(), session.world.game_time)
      .expect("the chunk reads back");
    let ChunkLoad::Loaded(loaded) = load else {
      panic!("the written chunk loads");
    };
    session.block_entities = haiku_items::BlockEntities::new();
    for (pos, entity) in loaded.block_entities {
      session.block_entities.insert(pos, entity);
    }
    assert_eq!(ritual_left(&session), RITUAL_TICKS - 40, "the clock kept");
    run(&mut session, RITUAL_TICKS - 40);
    let compass = keystone_item(&session).expect("the compass floats");
    assert!(compass.compass.is_some());
  }

  #[test]
  fn r533_the_held_compass_reads_for_its_holder() {
    let c = Content::get();
    let mut session = figure_session("reading");
    let door = BlockPos::new(900, 70, -300);
    let bound = ItemStack::of(ItemKind::EnderCompass, 1, c).with_compass(
      haiku_items::CompassTarget {
        door,
        dimension: DimensionId::Overworld,
      },
      c,
    );
    assert_eq!(session.compass_line(), None, "no compass in hand");
    *session.player.inventory.hand_mut(Hand::Off) = Some(bound);
    session.player.body.pos = Vec3::new(0.5, 70.0, 0.5);
    session.player.body.yaw = 0.0;
    let line = session.compass_line().expect("a compass in the off hand");
    assert!(line.starts_with("Ender compass: 949 cells"), "{line}");
    session.player.body.pos = Vec3::new(905.0, 70.0, -295.0);
    assert_eq!(
      session.compass_line().as_deref(),
      Some("Ender compass: arrived")
    );
    session.dimension = DimensionId::Nether;
    assert_eq!(
      session.compass_line().as_deref(),
      Some("Ender compass: spinning")
    );
    session.dimension = DimensionId::Overworld;
    // A compass given by command is unbound and spins.
    let bare = ItemStack::of(ItemKind::EnderCompass, 1, c);
    *session.player.inventory.hand_mut(Hand::Main) = Some(bare);
    assert_eq!(
      session.compass_line().as_deref(),
      Some("Ender compass: spinning")
    );
  }

  /// Takes the pedestal at `p` out of the world with its entity.
  fn take_away(session: &mut Session, p: BlockPos) {
    session
      .world
      .set_block(p, BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("the cell is in the loaded chunk");
    session.block_entities.remove(p);
  }

  /// How many sounds `ticks` ticks of the pedestals start.
  fn heard(session: &mut Session, ticks: u16) -> u64 {
    let before = session.sound_count;
    run(session, ticks);
    session.sound_count - before
  }

  /// How many cues are due after tick `from`, up to tick `to`.
  fn due(from: u16, to: u16) -> u64 {
    let due = CUES.iter().filter(|cue| from < cue.0 && cue.0 <= to);
    due.count() as u64
  }

  #[test]
  fn r610_the_chimes_go_round_the_ring_ever_faster_and_higher() {
    let chimes: Vec<_> = CUES
      .into_iter()
      .filter(|cue| cue.1 == Sound::RitualChime)
      .collect();
    let eyes: Vec<(i32, i32)> = chimes
      .iter()
      .map(|cue| cue.3.expect("a chime has its eye"))
      .collect();
    let ring: BTreeSet<_> = eyes.iter().copied().collect();
    assert_eq!(ring, BTreeSet::from(FIGURE_OFFSETS), "each eye once");
    for (n, (x, z)) in eyes.iter().enumerate() {
      let (nx, nz) = eyes[(n + 1) % 12];
      let far = (nx - x).abs().max((nz - z).abs());
      assert_eq!(far, 1, "the eye after {n} is the next on the ring");
    }
    let pitches: Vec<f32> = chimes.iter().map(|cue| cue.2).collect();
    assert_eq!(pitches, NOTES);
    let gaps: Vec<u16> =
      chimes.windows(2).map(|two| two[1].0 - two[0].0).collect();
    assert!(gaps.windows(2).all(|two| two[0] >= two[1]), "{gaps:?}");
    assert_eq!((chimes[0].0, chimes[11].0), (20, 88));
  }

  #[test]
  fn r610_the_notes_rise_within_the_pitches_of_a_clip() {
    assert!(NOTES.windows(2).all(|two| two[0] < two[1]));
    assert!(NOTES.iter().all(|note| (0.5..=2.0).contains(note)));
    assert!(CUES.windows(2).all(|two| two[0].0 <= two[1].0), "in order");
    assert_eq!(CUES[16].0, RITUAL_TICKS, "the compass is the last");
  }

  #[test]
  fn r610_a_chime_comes_from_its_eye_on_the_way_to_the_keystone() {
    let middle = block_centre(KEY);
    let eye = Some((-1, 2));
    let away = |tick: u16| cue_place(KEY, eye, tick) - middle;
    assert_eq!(cue_place(KEY, None, 50), middle);
    assert_eq!(away(20), Vec3::new(-1.0, 0.0, 2.0), "over its pedestal");
    // Half of the way at tick 65, and at the keystone at the end.
    assert!((away(65) - Vec3::new(-0.5, 0.0, 1.0)).length() < 1e-9);
    assert!(away(RITUAL_TICKS).length() < 1e-9);
  }

  #[test]
  fn r610_each_cue_of_a_ritual_is_heard_once_at_its_tick() {
    let mut session = figure_session("cues");
    assert_eq!(heard(&mut session, 5), 0, "no ritual, no sound");
    start(&mut session);
    for tick in 1..=RITUAL_TICKS {
      let sounds = heard(&mut session, 1);
      assert_eq!(sounds, due(tick - 1, tick), "tick {tick}");
    }
    assert_eq!(session.sound_count, 17);
    assert!(keystone_item(&session).is_some(), "the compass is made");
    assert_eq!(heard(&mut session, 50), 0, "and all is still");
    // The keystone of a ritual that is over is broken in silence.
    take_away(&mut session, KEY);
    assert_eq!(heard(&mut session, 5), 0);
  }

  #[test]
  fn r610_a_ritual_that_stands_still_is_silent() {
    let mut session = figure_session("cues_still");
    start(&mut session);
    run(&mut session, 19);
    let before = session.sound_count;
    for _ in 0..50 {
      session.tick_pedestals(&[]);
    }
    assert_eq!(session.sound_count, before, "its chunk does not tick");
    assert_eq!(heard(&mut session, 1), 1, "the first chime comes after");
  }

  #[test]
  fn r610_a_ritual_that_is_loaded_goes_on_with_the_cues_that_are_left() {
    let mut session = figure_session("cues_load");
    start(&mut session);
    // The clock as a world that was left at tick 47 has it.
    let Some(BlockEntity::Pedestal(p)) = session.block_entities.get_mut(KEY)
    else {
      panic!("the keystone holds a pedestal");
    };
    for _ in 0..47 {
      p.advance_ritual();
    }
    assert_eq!(heard(&mut session, 7), 0, "not the chime of tick 47 again");
    let left = heard(&mut session, RITUAL_TICKS - 54);
    assert_eq!(left, due(47, RITUAL_TICKS));
    assert_eq!(left, 11, "eight chimes and the three of the end");
  }

  #[test]
  fn r610_two_rituals_at_once_each_have_their_sounds() {
    let mut session = figure_session("cues_two");
    let above = BlockPos::new(KEY.x, KEY.y + 10, KEY.z);
    put_figure(&mut session, above);
    start(&mut session);
    let mut sounds = heard(&mut session, 30);
    assert_eq!(sounds, due(0, 30));
    start_at(&mut session, above);
    sounds += heard(&mut session, 70);
    assert_eq!(sounds, 17 + due(0, 70), "the first is over");
    sounds += heard(&mut session, 30);
    assert_eq!(sounds, 34);
  }

  #[test]
  fn r610_a_ritual_that_is_broken_off_is_heard_once() {
    // One of the twelve, which the step tells of, and the keystone, whose
    // clock is gone with it.
    for (tag, gone) in [("ring", figure_cells(KEY)[5]), ("key", KEY)] {
      let mut session = figure_session(&format!("cues_{tag}"));
      start(&mut session);
      run(&mut session, 40);
      take_away(&mut session, gone);
      assert_eq!(heard(&mut session, 1), 1, "{tag}");
      assert_eq!(heard(&mut session, 80), 0, "{tag}: nothing after it");
    }
  }

  #[test]
  fn r610_a_keystone_that_is_unloaded_or_left_behind_is_silent() {
    let mut session = figure_session("cues_away");
    start(&mut session);
    run(&mut session, 40);
    let far = BlockPos::new(KEY.x + 160, KEY.y, KEY.z);
    session.rituals = vec![far];
    session.hear_lost_keystones(&[KEY]);
    assert_eq!(session.rituals, [KEY]);
    session.dimension = DimensionId::Nether;
    session.hear_lost_keystones(&[]);
    assert_eq!(session.sound_count, due(0, 40));
  }

  #[test]
  fn r610_each_use_of_a_pedestal_is_heard() {
    let mut session = figure_session("cues_uses");
    let pos = figure_cells(KEY)[0];
    let mut uses = vec![
      (PlayerEvent::PedestalTaken { pos }, 1),
      (PlayerEvent::PedestalSet { pos, eyes: None }, 1),
    ];
    // An eye is heard as it is set, and with its note.
    for n in 0..12 {
      uses.push((PlayerEvent::PedestalSet { pos, eyes: Some(n) }, 2));
    }
    for (event, sounds) in uses {
      let what = format!("{event:?}");
      let before = session.sound_count;
      session.route_player_event(event, &[]);
      assert_eq!(session.sound_count - before, sounds, "{what}");
    }
  }

  /// The windows of a tick in which the loudness is measured.
  const WINDOWS: usize = 10;

  /// The bank of the real sound folder, which must open.
  fn real_bank() -> SoundBank {
    let folder =
      Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds");
    SoundBank::open(&folder).expect("the sound folder opens")
  }

  /// The most of `levels`.
  fn most(levels: &[f32]) -> f32 {
    levels.iter().copied().fold(0.0, f32::max)
  }

  /// The loudest that `sound` is at `pitch`, at its source, in each window
  /// after its start, whichever of its clips it takes.
  fn peaks(bank: &SoundBank, sound: Sound, pitch: f32) -> Vec<f32> {
    let clips: BTreeSet<_> =
      bank.sound_clips(sound).iter().map(|clip| &clip.path).collect();
    let rate = f64::from(SAMPLE_RATE_HZ) * f64::from(pitch);
    let tick = rate / f64::from(TICKS_PER_SECOND);
    let span = tick as usize / WINDOWS;
    let mut played = BTreeSet::new();
    let mut out: Vec<f32> = Vec::new();
    // The clips are decoded on a thread of the bank (R608).
    bank.ready(sound);
    let started = Instant::now();
    for pick in 0..40 {
      let (clip, samples) = loop {
        if let Some(found) = bank.render(sound, pick) {
          break found;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "it hangs");
        thread::sleep(Duration::from_millis(1));
      };
      let gain = clip.gain(sound.volume());
      if !played.insert(clip.path) {
        continue;
      }
      for (window, part) in samples.chunks(span).enumerate() {
        let peak = part.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
        if window == out.len() {
          out.push(0.0);
        }
        out[window] = out[window].max(peak * gain);
      }
    }
    assert_eq!(played.len(), clips.len(), "{sound:?}: every clip came");
    out
  }

  #[test]
  fn r610_the_flash_is_loudest_before_the_compass_lies_there() {
    let bank = real_bank();
    let cue = |sound: Sound| -> Cue {
      let found = CUES.into_iter().find(|cue| cue.1 == sound);
      found.expect("the ritual has the sound")
    };
    let (from, flash, pitch, _) = cue(Sound::RitualFlash);
    let (end, lock, lock_pitch, _) = cue(Sound::CompassMade);
    let levels = peaks(&bank, flash, pitch);
    let (seen, rest) = levels.split_at(usize::from(end - from) * WINDOWS);
    let (seen, rest) = (most(seen), most(rest));
    assert!(rest < seen, "{rest} after the flash, {seen} in it");
    let lock = most(&peaks(&bank, lock, lock_pitch));
    assert!(rest < lock, "{rest} beside the lock at {lock}");
  }

  #[test]
  fn r610_the_ritual_is_never_louder_than_one_clip_can_be() {
    let bank = real_bank();
    let mut sum = vec![0.0_f32; 400 * WINDOWS];
    for (due, sound, pitch, _) in CUES {
      let start = usize::from(due) * WINDOWS;
      for (n, peak) in peaks(&bank, sound, pitch).into_iter().enumerate() {
        sum[start + n] += peak;
      }
    }
    let loudest = most(&sum);
    assert!(loudest <= 1.0, "together they come to {loudest}");
    assert!(loudest > 0.5, "the clips are read: {loudest}");
  }
}
