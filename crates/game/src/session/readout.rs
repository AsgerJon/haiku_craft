//! The target readout of a session: what the crosshair is on (R545).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::EntityKind;
use haiku_world::{BlockHit, FluidMode};

use super::Session;
use crate::debug_option::DebugOption;
use crate::debug_options::DebugOptions;
use crate::target_readout::TargetReadout;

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
  /// The block that the rules would hit for `look`, a yaw and a pitch in
  /// degrees, or None when none is in reach (R586): the ray of `target`,
  /// from the eye of the last tick, along the look of a frame.
  pub fn block_along(&self, (yaw, pitch): (f32, f32)) -> Option<BlockHit> {
    let eye = self.player.eye_pos();
    let reach = Vec3::from_angles(yaw, pitch) * self.player.block_reach();
    self.world.raycast(eye, eye + reach, FluidMode::Ignore)
  }

  /// The lines of the target readout for what the crosshair is on, or no
  /// lines when "Target readout" is off or nothing is in reach (R545).
  ///
  /// The rays are those of use and attack: a creature within the entity
  /// reach and a block within the block reach, with fluids passed
  /// through. A creature wins over a block behind it, and a block nearer
  /// than the creature hides it, as it blocks a use on the creature
  /// (R431). The rays start at the eye and follow the look the player
  /// has now, so the readout is current to the last tick.
  pub fn target_lines(&self, options: &DebugOptions) -> Vec<String> {
    if !options.get(DebugOption::TargetReadout) {
      return Vec::new();
    }
    let readout = TargetReadout::new(*options);
    let content = self.world.content();
    let eye = self.player.eye_pos();
    let look = self.player.look();
    let entity_to = eye + look * self.player.entity_reach();
    let vehicle = self.player.vehicle;
    let hit = self.entities.raycast_past(eye, entity_to, vehicle);
    if let Some(hit) = hit {
      if !self.block_nearer(eye, look, hit.distance) {
        let entity = self
          .entities
          .get(hit.id)
          .expect("a ray hit names a live entity");
        if let EntityKind::Mob(mob) = &entity.kind {
          return readout.creature_lines(content, mob, entity.body.pos);
        }
        if let EntityKind::Boat(boat) = &entity.kind {
          // R568: a boat with a chest is named as its own item.
          let item = content.items.id(boat.item());
          return vec![content.items.def(item).display_name.to_string()];
        }
      }
    }
    let block_to = eye + look * self.player.block_reach();
    let Some(hit) = self.world.raycast(eye, block_to, FluidMode::Ignore)
    else {
      return Vec::new();
    };
    // A cell in a chunk that is not loaded has no block to name.
    match self.world.block(hit.pos) {
      Some(state) => readout.block_lines(content, state, hit.pos),
      None => Vec::new(),
    }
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
  use haiku_content::{
    BlockKind, Content, DamageSource, DamageType, MobKind, RockKind,
  };
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionId, EntityId, Rng, Vec3,
  };
  use haiku_mobs::SpawnReason;
  use haiku_player::GameMode;
  use haiku_save::{LevelData, SaveLayout, StrongholdRecord, WorldSave};
  use haiku_world::{
    Chunk, ChunkStatus, Clock, Difficulty, GameRules, SetBlockFlags,
    Weather,
  };

  /// A session on a new empty world kept under a folder of `tag`, with
  /// the nine chunks round the origin loaded and the player at the
  /// origin looking along +z at the height of the cells at y = 65.
  fn session_at_origin(tag: &str) -> Session {
    let dir = std::env::temp_dir()
      .join(format!("haiku_readout_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c = Content::get();
    let level = LevelData {
      world_name: "readout".to_owned(),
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
      strongholds: StrongholdRecord::new(),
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
      Session::create(save, level, c, 1, audio).expect("session opens");
    for dz in -1..=1 {
      for dx in -1..=1 {
        let mut chunk =
          Chunk::new(ChunkPos::new(dx, dz), DimensionHeights::OVERWORLD);
        chunk.status = ChunkStatus::Decorated;
        session.world.insert_chunk(chunk);
      }
    }
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    session.player.body.yaw = 0.0;
    session.player.body.pitch = 0.0;
    session
  }

  /// The options of the readout with every tick on.
  fn everything() -> DebugOptions {
    let mut options = DebugOptions::default();
    for option in DebugOption::ALL {
      options.set(option, true);
    }
    options
  }

  /// Writes the default state of `kind` at `pos`.
  fn put(session: &mut Session, pos: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(pos, state, SetBlockFlags::DEFAULT)
      .expect("the cell is in a loaded chunk");
  }

  /// Puts a zombie with its feet at `feet`.
  fn zombie_at(session: &mut Session, feet: Vec3) -> EntityId {
    session
      .entities
      .summon(
        MobKind::Zombie,
        feet,
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free")
  }

  #[test]
  fn r545_the_block_in_the_crosshair_is_named_with_its_cell() {
    let mut session = session_at_origin("block");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 3), stone);
    let lines = session.target_lines(&everything());
    assert_eq!(lines, ["Stone", "0 65 3"]);
  }

  #[test]
  fn r545_the_master_switch_hides_the_readout() {
    let mut session = session_at_origin("master");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 3), stone);
    let mut options = everything();
    options.set(DebugOption::TargetReadout, false);
    assert!(session.target_lines(&options).is_empty());
    // The readout follows the tick at once when it is switched on.
    options.set(DebugOption::TargetReadout, true);
    assert!(!session.target_lines(&options).is_empty());
  }

  #[test]
  fn r545_nothing_beyond_reach_gives_no_line() {
    let mut session = session_at_origin("reach");
    let stone = BlockKind::Rock(RockKind::Stone);
    // The block reach is 4.5 and the cell starts 9.5 from the eye.
    put(&mut session, BlockPos::new(0, 65, 10), stone);
    zombie_at(&mut session, Vec3::new(0.5, 64.0, 6.5));
    assert!(session.target_lines(&everything()).is_empty());
    let open = session_at_origin("reach_open");
    assert!(open.target_lines(&everything()).is_empty());
  }

  #[test]
  fn r545_fluids_are_passed_through_like_the_interaction_ray() {
    let mut session = session_at_origin("fluid");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 2), BlockKind::Water);
    put(&mut session, BlockPos::new(0, 65, 3), stone);
    let lines = session.target_lines(&everything());
    assert_eq!(lines, ["Stone", "0 65 3"]);
  }

  #[test]
  fn r545_a_creature_in_front_of_a_block_wins() {
    let mut session = session_at_origin("creature");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 4), stone);
    zombie_at(&mut session, Vec3::new(0.5, 64.0, 2.5));
    let lines = session.target_lines(&everything());
    assert_eq!(lines, ["Zombie", "Health 20 / 20", "0.5 64.0 2.5"]);
  }

  #[test]
  fn r545_a_block_in_front_of_a_creature_hides_it() {
    let mut session = session_at_origin("hidden");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 2), stone);
    zombie_at(&mut session, Vec3::new(0.5, 64.0, 3.5));
    let lines = session.target_lines(&everything());
    assert_eq!(lines, ["Stone", "0 65 2"]);
  }

  #[test]
  fn r545_health_follows_a_blow() {
    let mut session = session_at_origin("blow");
    let id = zombie_at(&mut session, Vec3::new(0.5, 64.0, 2.5));
    let before = session.target_lines(&everything());
    assert_eq!(before[1], "Health 20 / 20");
    let source =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId(0), true);
    let entity = session.entities.get_mut(id).expect("the zombie lives");
    let EntityKind::Mob(mob) = &mut entity.kind else {
      panic!("a zombie is a mob");
    };
    mob.hurt(&source, 5.0, Content::get()).expect("the blow lands");
    // The zombie's health is not a whole number after the blow, and
    // the readout shows it to one decimal.
    assert!((mob.health - 15.08).abs() < 0.01, "{}", mob.health);
    let after = session.target_lines(&everything());
    assert_eq!(after[1], "Health 15.1 / 20");
    // With "Creature health" off the line is gone, the name stays.
    let mut options = everything();
    options.set(DebugOption::CreatureHealth, false);
    let lines = session.target_lines(&options);
    assert_eq!(lines, ["Zombie", "0.5 64.0 2.5"]);
  }

  #[test]
  fn r545_the_readout_shows_in_every_game_mode() {
    let mut session = session_at_origin("modes");
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut session, BlockPos::new(0, 65, 3), stone);
    for mode in [
      GameMode::Survival,
      GameMode::Creative,
      GameMode::Adventure,
      GameMode::Spectator,
    ] {
      session.player.set_game_mode(mode);
      let lines = session.target_lines(&everything());
      assert_eq!(lines.first().map(String::as_str), Some("Stone"));
    }
  }
}
