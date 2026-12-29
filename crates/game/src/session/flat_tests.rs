//! Tests of a session in a superflat world (the playtest report of
//! 2026-12-28, issue 13; R665). Compiled for tests only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind};
use haiku_core::{BlockPos, DimensionId, Vec3};
use haiku_mobs::EntityKind;
use haiku_player::GameMode;
use haiku_world::{FlatPreset, WorldType};

use super::stronghold_fixture::{
  go, is_kind, open_type, reopen, run, scratch,
};
use super::Session;
use crate::command::Command;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The land of the tests: grass at Y -61.
const FLAT: WorldType = WorldType::Flat(FlatPreset::CLASSIC);

/// A place on the grass, in the middle of a block.
const FEET: Vec3 = Vec3::new(8.5, -60.0, 8.5);

/// Ticks in which a thrown eye has risen, hung and dropped again: its 60 of
/// flight and as many for the fall.
const EYE_TICKS: u32 = 120;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// What the command `line` answers in `session`, as the text of its error.
fn refusal(session: &mut Session, line: &str) -> String {
  Command::parse(line, Content::get())
    .unwrap_or_else(|e| panic!("{line}: {e}"))
    .execute(session)
    .expect_err("the command is refused")
    .to_string()
}

/// Where the eyes of ender lie as items in `session`.
fn eyes(session: &Session) -> Vec<Vec3> {
  let c = Content::get();
  let store = &session.entities;
  store
    .ids()
    .into_iter()
    .filter_map(|id| store.get(id))
    .filter(|e| match &e.kind {
      EntityKind::Item(item) => {
        item.stack.def(c).kind == ItemKind::EyeOfEnder
      }
      _ => false,
    })
    .map(|e| e.body.pos)
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r665_the_stronghold_commands_are_refused_in_a_flat_world() {
  let dir = scratch("flat_commands");
  let mut session = open_type(&dir, FLAT);
  for dimension in [DimensionId::Overworld, DimensionId::Nether] {
    if session.dimension() != dimension {
      session.switch_dimension(dimension).expect("it opens");
    }
    for line in ["locate stronghold", "stronghold status"] {
      let said = refusal(&mut session, line);
      assert!(said.contains("superflat"), "{dimension:?}, {line}: {said}");
    }
  }
  session.close().expect("closes");
}

#[test]
fn r665_an_eye_thrown_in_a_flat_world_comes_down_where_it_was_thrown() {
  let dir = scratch("flat_eye");
  let mut session = open_type(&dir, FLAT);
  session.world.rules.spawn_mobs = false;
  go(&mut session, FEET);
  // A spectator picks nothing up.
  session.player.set_game_mode(GameMode::Spectator);
  session.throw_eye(FEET + Vec3::new(0.0, 1.6, 0.0));
  run(&mut session, EYE_TICKS);
  let found = eyes(&session);
  assert_eq!(found.len(), 1, "it is not lost");
  let off = found[0] - FEET;
  assert!(off.horizontal_length() < 1.5, "it drifted by {off:?}");
  session.close().expect("closes");
}

#[test]
fn r665_the_places_of_a_stronghold_are_none_in_a_flat_world() {
  let dir = scratch("flat_places");
  let mut session = open_type(&dir, FLAT);
  session.world.rules.spawn_mobs = false;
  go(&mut session, FEET);
  let at = BlockPos::containing(FEET);
  assert_eq!(session.provision_chest_at(at), None);
  assert!(!session.renew_kits_at_bed(at));
  assert!(session.stronghold_site().is_none());
  // The land came from the workers: grass to stand on, and air.
  let ground = at.add(0, -1, 0);
  assert!(is_kind(&session, ground, BlockKind::GrassBlock));
  assert!(is_kind(&session, at, BlockKind::Air));
  session.close().expect("closes");
  // The type is read back with the level, and the land with it.
  let session = reopen(&dir);
  assert_eq!(session.level.world_type, FLAT);
  assert!(!session.generator.has_strongholds());
  session.close().expect("closes");
}

#[test]
fn r665_the_way_back_from_the_nether_leads_to_the_flat_land() {
  let dir = scratch("flat_back");
  let mut session = open_type(&dir, FLAT);
  for dimension in [DimensionId::Nether, DimensionId::Overworld] {
    session.switch_dimension(dimension).expect("it opens");
  }
  let spawn = session.generator.find_spawn();
  assert_eq!(spawn, BlockPos::new(0, -60, 0));
  session.close().expect("closes");
}
