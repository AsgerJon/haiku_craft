//! TargetReadout: the text lines for what the crosshair is on (R545).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{BlockPos, Vec3};
use haiku_mobs::Mob;

use crate::debug_option::DebugOption;
use crate::debug_options::DebugOptions;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The longest a line of state pairs may be, in characters (R545).
///
/// APPROX: the owner named no limit. A fence or a wall has five or six
/// properties, whose pairs are about seventy characters in all, and the
/// canvas is at least 320 units wide at 6 units a glyph, so a line of 40
/// characters (240 units) always fits and leaves room at the sides.
pub const STATE_LINE_CHARS: usize = 40;

/// The separator between two state pairs on a line.
const PAIR_SEPARATOR: &str = ", ";

/// The word put before the name of a baby creature.
const BABY_WORD: &str = "Baby";

/// The word put before the name of a defender of a stronghold fight.
const DEFENDER_WORD: &str = "Defender";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Builds the lines of the target readout for one set of options (R545).
///
/// The first line is always the display name. The lines that follow are
/// the ticked extras: the state of a block, the health of a creature, the
/// coordinates of either. The readout draws them at the top centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetReadout {
  /// The ticks of the Debug window.
  options: DebugOptions,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TargetReadout {
  /// A readout that follows `options`.
  pub fn new(options: DebugOptions) -> TargetReadout {
    TargetReadout { options }
  }

  /// The lines for the block `state` at `pos`.
  ///
  /// The display name, then with "State information" the properties as
  /// `key=value` pairs in the order of the block's schema, wrapped at
  /// `STATE_LINE_CHARS` (nothing for a block without properties), then
  /// with "Coordinates" the cell as `x y z`.
  ///
  /// # Panics
  ///
  /// When `state` is not a registered state.
  pub fn block_lines(
    &self,
    c: &Content,
    state: BlockStateId,
    pos: BlockPos,
  ) -> Vec<String> {
    let def = c.blocks.def(c.blocks.block_of(state));
    let mut lines = vec![def.display_name.to_string()];
    if self.options.get(DebugOption::StateInformation) {
      let pairs: Vec<String> = def
        .properties
        .iter()
        .map(|spec| {
          let value = c
            .blocks
            .value(state, spec.key)
            .expect("a property of the schema has a value");
          format!("{}={}", spec.key.name(), spec.key.value_text(value))
        })
        .collect();
      lines.extend(wrap_pairs(&pairs));
    }
    if self.options.get(DebugOption::Coordinates) {
      lines.push(format!("{} {} {}", pos.x, pos.y, pos.z));
    }
    lines
  }

  /// The lines for `mob`, standing with its feet at `feet`.
  ///
  /// The display name, led by "Baby" for a baby and "Defender" for a
  /// defender of a fight, then with "Creature health" the health as
  /// `health / largest`, then with "Coordinates" the position to one
  /// decimal.
  pub fn creature_lines(
    &self,
    c: &Content,
    mob: &Mob,
    feet: Vec3,
  ) -> Vec<String> {
    let name = c.mob(mob.kind).display_name;
    let title = if mob.is_baby() {
      format!("{BABY_WORD} {name}")
    } else if mob.is_defender() {
      format!("{DEFENDER_WORD} {name}")
    } else {
      name.to_string()
    };
    let mut lines = vec![title];
    if self.options.get(DebugOption::CreatureHealth) {
      lines.push(format!(
        "Health {} / {}",
        figure(mob.health),
        figure(mob.max_health())
      ));
    }
    if self.options.get(DebugOption::Coordinates) {
      lines.push(format!("{:.1} {:.1} {:.1}", feet.x, feet.y, feet.z));
    }
    lines
  }
}

/// A health figure: whole numbers bare, others to one decimal.
fn figure(value: f32) -> String {
  let tenths = (value * 10.0).round() / 10.0;
  if tenths.fract() == 0.0 {
    format!("{tenths:.0}")
  } else {
    format!("{tenths:.1}")
  }
}

/// The pairs joined onto lines of at most `STATE_LINE_CHARS` characters.
/// A pair longer than the limit stands alone on its line.
fn wrap_pairs(pairs: &[String]) -> Vec<String> {
  let mut lines: Vec<String> = Vec::new();
  for pair in pairs {
    match lines.last_mut() {
      Some(line)
        if line.chars().count()
          + PAIR_SEPARATOR.len()
          + pair.chars().count()
          <= STATE_LINE_CHARS =>
      {
        line.push_str(PAIR_SEPARATOR);
        line.push_str(pair);
      }
      _ => lines.push(pair.clone()),
    }
  }
  lines
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, MobKind, RockKind};
  use haiku_core::Rng;
  use haiku_mobs::Defender;

  /// The options with the given ticks on.
  fn ticked(on: &[DebugOption]) -> DebugOptions {
    let mut options = DebugOptions::default();
    for option in on {
      options.set(*option, true);
    }
    options
  }

  /// The default state of `kind`.
  fn state_of(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  fn stone() -> BlockStateId {
    state_of(BlockKind::Rock(RockKind::Stone))
  }

  /// A new mob of `kind`.
  fn mob_of(kind: MobKind) -> Mob {
    Mob::new(kind, Content::get(), &mut Rng::new(3))
  }

  #[test]
  fn r545_a_block_without_properties_shows_its_name_alone() {
    let c = Content::get();
    let readout = TargetReadout::new(DebugOptions::default());
    let at = BlockPos::new(3, 64, -2);
    assert_eq!(readout.block_lines(c, stone(), at), ["Stone"]);
    // State information adds nothing for a block with no properties.
    let on = ticked(&[DebugOption::StateInformation]);
    let state = TargetReadout::new(on);
    assert_eq!(state.block_lines(c, stone(), at), ["Stone"]);
  }

  #[test]
  fn r545_coordinates_add_the_cell_when_ticked() {
    let c = Content::get();
    let at = BlockPos::new(3, 64, -2);
    let readout = TargetReadout::new(ticked(&[DebugOption::Coordinates]));
    assert_eq!(readout.block_lines(c, stone(), at), ["Stone", "3 64 -2"]);
  }

  #[test]
  fn r545_the_state_shows_as_pairs_in_schema_order() {
    let c = Content::get();
    let kind = BlockKind::Rock(RockKind::Stone);
    let plain = c.blocks.default_state(kind);
    assert_eq!(c.blocks.def(c.blocks.block_of(plain)).properties.len(), 0);
    // A block with properties: the first one found in the registry.
    let state = (0..c.blocks.state_count())
      .map(|i| BlockStateId(u16::try_from(i).expect("fits")))
      .find(|s| c.blocks.def(c.blocks.block_of(*s)).properties.len() >= 2)
      .expect("a block with two properties exists");
    let def = c.blocks.def(c.blocks.block_of(state));
    let on = ticked(&[DebugOption::StateInformation]);
    let readout = TargetReadout::new(on);
    let lines = readout.block_lines(c, state, BlockPos::new(0, 0, 0));
    assert_eq!(lines[0], def.display_name);
    let joined = lines[1..].join(PAIR_SEPARATOR);
    let expected: Vec<String> = def
      .properties
      .iter()
      .map(|p| {
        let v = c.blocks.value(state, p.key).expect("has the key");
        format!("{}={}", p.key.name(), p.key.value_text(v))
      })
      .collect();
    assert_eq!(joined, expected.join(PAIR_SEPARATOR));
  }

  #[test]
  fn r545_the_state_with_the_options_off_is_the_name_alone() {
    let c = Content::get();
    let state = c
      .blocks
      .parse_state("oak_stairs[facing=north]")
      .expect("the state text parses");
    let at = BlockPos::new(1, 2, 3);
    let readout = TargetReadout::new(DebugOptions::default());
    assert_eq!(readout.block_lines(c, state, at).len(), 1);
    let on = ticked(&[DebugOption::StateInformation]);
    let lines = TargetReadout::new(on).block_lines(c, state, at);
    assert!(lines.len() >= 2, "{lines:?}");
    assert!(lines[1].starts_with("facing=north"), "{lines:?}");
  }

  #[test]
  fn r545_long_state_wraps_into_lines_within_the_limit() {
    let pairs: Vec<String> = [
      "up=true",
      "north=none",
      "east=none",
      "south=none",
      "west=none",
      "waterlogged=false",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let lines = wrap_pairs(&pairs);
    assert!(lines.len() >= 2, "{lines:?}");
    for line in &lines {
      assert!(line.chars().count() <= STATE_LINE_CHARS, "{line}");
    }
    assert_eq!(lines.join(PAIR_SEPARATOR), pairs.join(PAIR_SEPARATOR));
    assert!(wrap_pairs(&[]).is_empty());
  }

  #[test]
  fn r545_a_creature_shows_name_health_and_position() {
    let c = Content::get();
    let on =
      ticked(&[DebugOption::CreatureHealth, DebugOption::Coordinates]);
    let zombie = mob_of(MobKind::Zombie);
    let feet = Vec3::new(3.46, 64.0, -2.5);
    let lines = TargetReadout::new(on).creature_lines(c, &zombie, feet);
    assert_eq!(lines, ["Zombie", "Health 20 / 20", "3.5 64.0 -2.5"]);
    // With the ticks off, the name stands alone.
    let off = TargetReadout::new(DebugOptions::default());
    assert_eq!(off.creature_lines(c, &zombie, feet), ["Zombie"]);
  }

  #[test]
  fn r545_health_shows_one_decimal_when_it_is_not_whole() {
    assert_eq!(figure(20.0), "20");
    assert_eq!(figure(7.5), "7.5");
    assert_eq!(figure(0.25), "0.3");
    assert_eq!(figure(19.96), "20");
    assert_eq!(figure(3.04), "3");
  }

  #[test]
  fn r545_a_baby_and_a_defender_are_named_as_such() {
    let c = Content::get();
    let readout = TargetReadout::new(DebugOptions::default());
    let at = Vec3::ZERO;
    let mut baby = mob_of(MobKind::Pig);
    baby.growth = -1000;
    assert!(baby.is_baby());
    assert_eq!(readout.creature_lines(c, &baby, at), ["Baby Pig"]);
    let mut defender = mob_of(MobKind::Skeleton);
    defender.make_defender(Defender::new((1, 2, 0), [0, 0, 0], [9, 9, 9]));
    assert_eq!(
      readout.creature_lines(c, &defender, at),
      ["Defender Skeleton"]
    );
  }
}
