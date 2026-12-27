//! Commands with a coordinate beyond the world limits of Spec 1.1.1
//! (L57) are refused, and do not end the game (R572).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_core::Vec3;
use haiku_game::{CommandError, CreateWorldOptions, Game, GameConfig};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Command lines with one coordinate beyond the world limits, each with
/// the axis its error names.
const FAR_LINES: [(&str, &str); 9] = [
  ("tp 3000000000 64 0", "x"),
  ("tp ~1e300 ~ ~", "x"),
  ("tp 0 1e10 0", "y"),
  ("tp 0 64 -30000001", "z"),
  ("tp 2147483640 64 0", "x"),
  ("summon zombie 1e10 64 0", "x"),
  ("setblock 1e10 64 0 stone", "x"),
  ("fill 0 64 1e10 0 64 0 stone", "z"),
  ("fill 0 64 0 0 -1e10 0 stone", "y"),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new world with commands allowed, in the scratch folder of `tag`.
fn open(tag: &str) -> Game {
  let dir = std::env::temp_dir()
    .join(format!("haiku_far_{tag}_{}", std::process::id()));
  fs::create_dir_all(&dir).expect("scratch dir");
  let config = GameConfig::in_game_dir(dir, 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  options.commands_allowed = true;
  game.create_world(options).expect("world created");
  game
}

/// Where the player's feet are.
fn feet(game: &Game) -> Vec3 {
  game.session().expect("a world is open").player.body.pos
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r572_a_far_coordinate_is_refused_by_every_command_with_a_position() {
  let mut game = open("refused");
  let before = feet(&game);
  for (line, axis) in FAR_LINES {
    match game.run_command(line) {
      Err(CommandError::OutOfRange { what, .. }) => {
        assert_eq!(what, axis, "{line}");
      }
      other => panic!("{line}: {other:?}"),
    }
    assert_eq!(feet(&game), before, "{line} moves nobody");
  }
}

#[test]
fn r572_the_edge_of_the_world_is_still_a_place() {
  let mut game = open("edge");
  let set = game.run_command("setblock 30000000 64 0 stone");
  assert!(
    matches!(set, Err(CommandError::Failed(_))),
    "inside the limits, but no chunk is loaded there: {set:?}"
  );
  game
    .run_command("tp 30000000 64 -30000000")
    .expect("L57 limits a position to 30,000,000 blocks");
  assert_eq!(feet(&game), Vec3::new(3.0e7, 64.0, -3.0e7));
}
