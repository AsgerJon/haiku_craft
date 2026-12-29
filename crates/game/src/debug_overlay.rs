//! DebugOverlay: the text lines of the F3 overlay (Spec 12.11.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Display;

use haiku_core::{BlockPos, VersionInfo, TICKS_PER_SECOND};

use crate::session::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The left and right text columns of the F3 overlay (L5904).
///
/// The overlay shows the game version, frame and tick rates, and the
/// player's position, speed, biome, and light when a world is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DebugOverlay {
  /// Whether Reduced Debug Info hides coordinates (L5904).
  reduced_info: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DebugOverlay {
  /// An overlay that hides coordinates when `reduced_info` is set.
  pub fn new(reduced_info: bool) -> DebugOverlay {
    DebugOverlay { reduced_info }
  }

  /// The left and right text columns for this frame.
  ///
  /// `fps` and `tps` come from the game loop. Without an open session
  /// only the version, FPS, and TPS lines appear. Entries that need
  /// the renderer or the operating system (memory, GPU, chunk render
  /// stats, system specs) are absent: haiku_game cannot see them.
  pub fn lines(
    &self,
    fps: f32,
    tps: f32,
    session: Option<&Session>,
  ) -> (Vec<String>, Vec<String>) {
    let mut left = vec![
      format!(
        "Haiku Craft {} {}",
        VersionInfo::CURRENT.name,
        VersionInfo::CURRENT.series
      ),
      format!("{fps:.0} FPS"),
      format!("{tps:.1} TPS"),
    ];
    let mut right = Vec::new();
    if let Some(session) = session {
      self.push_world_lines(session, &mut left, &mut right);
    }
    (left, right)
  }

  /// Appends the lines that describe the open world and player.
  ///
  /// The place and the speed of one aboard an End ship are those that he
  /// has in the land. Biome and light are read where his body is (R605).
  fn push_world_lines(
    &self,
    session: &Session,
    left: &mut Vec<String>,
    right: &mut Vec<String>,
  ) {
    let body = &session.player.body;
    let world = &session.world;
    let pos = session.place();
    let block = BlockPos::containing(pos);
    if !self.reduced_info {
      left.push(format!("XYZ {:.3} / {:.3} / {:.3}", pos.x, pos.y, pos.z));
      left.push(format!("Block {} {} {}", block.x, block.y, block.z));
      let chunk = block.chunk();
      left.push(format!("Chunk {} {}", chunk.x, chunk.z));
      let section = block.section();
      left
        .push(format!("Section {} {} {}", section.x, section.y, section.z));
    }
    let step = body.velocity + session.eye_drift().speed();
    let speed = step.horizontal_length() * f64::from(TICKS_PER_SECOND);
    left.push(format!("Speed {speed:.2} blocks/s"));
    let own = BlockPos::containing(body.pos);
    let biome = world.biome(own).map(|b| b.name());
    left.push(format!("Biome {}", describe(biome)));
    left.push(format!("Dimension {}", session.dimension().display_name()));
    // R533: the reading of a held Ender Compass, until the needle is drawn.
    if let Some(line) = session.compass_line() {
      left.push(line);
    }
    left.push(format!(
      "Light block {} sky {}",
      describe(world.block_light(own)),
      describe(world.sky_light(own))
    ));
    right.push(format!("Day {}", world.clock.day()));
    // Counted without the sorted list of their positions, since this is
    // done in every frame (R583).
    right.push(format!("Chunks loaded {}", world.loaded_chunks().count()));
  }
}

/// The value as text, or "not loaded" when its chunk is not loaded.
fn describe<T: Display>(value: Option<T>) -> String {
  match value {
    Some(v) => v.to_string(),
    None => "not loaded".to_string(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_11_1_header_lines_without_a_world() {
    let overlay = DebugOverlay::new(false);
    let (left, right) = overlay.lines(60.0, 20.0, None);
    let version = format!(
      "Haiku Craft {} {}",
      VersionInfo::CURRENT.name,
      VersionInfo::CURRENT.series
    );
    let expected =
      vec![version, "60 FPS".to_string(), "20.0 TPS".to_string()];
    assert_eq!(left, expected);
    assert!(right.is_empty());
  }

  #[test]
  fn spec_12_11_1_fps_is_a_whole_number_and_tps_has_one_decimal() {
    let (left, _right) = DebugOverlay::new(true).lines(59.6, 19.96, None);
    assert_eq!(left[1], "60 FPS");
    assert_eq!(left[2], "20.0 TPS");
  }

  #[test]
  fn spec_12_11_1_describe_marks_unloaded_values() {
    assert_eq!(describe(Some(7_u8)), "7");
    assert_eq!(describe::<u8>(None), "not loaded");
  }
}
