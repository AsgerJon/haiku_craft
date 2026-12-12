//! The pedestals of the ritual in the session (design 6.3, 6.4; R533):
//! the ritual's tick, the binding of the compass, and the reading of a
//! held compass.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemKind;
use haiku_core::ChunkPos;
use haiku_items::{CompassReading, CompassTarget, Hand};
use haiku_player::{
  advance_ritual, complete_ritual, running_keystones, RitualStep,
};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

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
  pub(super) fn tick_pedestals(&mut self, ticking: &[ChunkPos]) {
    for keystone in running_keystones(&self.block_entities) {
      if !ticking.contains(&keystone.chunk()) {
        continue;
      }
      let step =
        advance_ritual(&self.world, &mut self.block_entities, keystone);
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

  /// The reading of the Ender Compass in `hand`, for the player's place
  /// and heading, or `None` when the hand holds no compass (design 6.4;
  /// R533). An unbound compass spins.
  pub fn held_compass_reading(&self, hand: Hand) -> Option<CompassReading> {
    let stack = self.player.inventory.hand(hand)?;
    if stack.def(self.world.content()).kind != ItemKind::EnderCompass {
      return None;
    }
    let body = &self.player.body;
    Some(CompassReading::of(
      stack.compass.as_ref(),
      self.dimension,
      body.pos,
      body.yaw,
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

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::rc::Rc;

  use haiku_audio::Audio;
  use haiku_content::{BlockKind, Content};
  use haiku_core::{BlockPos, DimensionHeights, DimensionId, Rng, Vec3};
  use haiku_items::{
    figure_cells, BlockEntity, ItemStack, Pedestal, RITUAL_TICKS,
  };
  use haiku_player::{start_ritual_after_set, GameMode};
  use haiku_save::{
    ChunkLoad, ChunkRecord, LevelData, SaveLayout, WorldSave,
  };
  use haiku_world::{
    Chunk, ChunkStatus, Clock, Difficulty, GameRules, SetBlockFlags, Weather,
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
    let put = |session: &mut Session, p: BlockPos, kind: BlockKind| {
      let state = c.blocks.default_state(kind);
      session
        .world
        .set_block(p, state, SetBlockFlags::RAW)
        .expect("the cell is in the loaded chunk");
    };
    put(&mut session, KEY, BlockKind::KeystonePedestal);
    for cell in figure_cells(KEY) {
      put(&mut session, cell, BlockKind::Pedestal);
      let mut p = Pedestal::new();
      p.set(ItemStack::of(ItemKind::EyeOfEnder, 1, c));
      session
        .block_entities
        .insert(cell, BlockEntity::Pedestal(Box::new(p)));
    }
    session
  }

  fn start(session: &mut Session) {
    let first = figure_cells(KEY)[0];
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
    let c = Content::get();
    let mut session = figure_session("reload");
    start(&mut session);
    run(&mut session, 40);
    // The chunk is written as `save_all` writes it and read back.
    let chunk = session.world.chunk(KEY.chunk()).expect("loaded");
    let entries = session.block_entities.in_chunk(KEY.chunk());
    let record = ChunkRecord::capture(
      chunk,
      &entries,
      &[],
      session.world.game_time,
      Vec::new(),
      c,
    );
    session.save.save_chunks(vec![record]).expect("the chunk is written");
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
}
