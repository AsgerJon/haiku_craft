//! MiningSpeed: how fast a tool breaks a block (Spec 6.2.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::content::HAND_SPEED;
use crate::Enchantment;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of `Content::mining_speed` (Spec 4.1.1, 6.2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiningSpeed {
  /// The tool's speed on this block, 1.0 by hand.
  pub speed: f32,
  /// Whether the break is a correct-tool harvest (drops and the /30
  /// divisor) (L1444).
  pub correct: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MiningSpeed {
  /// The speed with Efficiency at `level` added (Spec 10.8.3, 10.8.4).
  ///
  /// The bonus is level squared plus 1 (L4851), and it applies only when
  /// the tool already mines faster than bare hand (L4870). A slower tool
  /// keeps its speed, and `correct` is unchanged either way. Level 0
  /// adds nothing.
  ///
  /// # Panics
  ///
  /// When `level` is above 5, the maximum of Efficiency (L4851).
  pub fn with_efficiency(self, level: u8) -> MiningSpeed {
    let bonus = Enchantment::efficiency_bonus(level);
    if bonus > 0.0 && self.speed > HAND_SPEED {
      MiningSpeed {
        speed: self.speed + bonus,
        correct: self.correct,
      }
    } else {
      self
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{
    BlockKind, BlockStateId, Content, ItemKind, RockKind, ToolKind,
    ToolMaterial,
  };

  fn stone_state(c: &Content) -> BlockStateId {
    c.blocks.default_state(BlockKind::Rock(RockKind::Stone))
  }

  #[test]
  fn r335_efficiency_adds_the_square_plus_one_to_a_faster_tool() {
    let speed = MiningSpeed {
      speed: 6.0,
      correct: true,
    };
    let more = speed.with_efficiency(3);
    assert_eq!(more.speed, 16.0, "6 plus 3 squared plus 1 (L4851)");
    assert!(more.correct, "the harvest flag is unchanged");
  }

  #[test]
  fn r335_efficiency_keeps_a_slower_tool_and_bare_hand_as_they_are() {
    let slow = MiningSpeed {
      speed: 0.5,
      correct: false,
    };
    assert_eq!(slow.with_efficiency(5), slow, "below bare hand (L4870)");
    let hand = MiningSpeed {
      speed: 1.0,
      correct: true,
    };
    assert_eq!(hand.with_efficiency(5), hand, "equal to bare hand");
  }

  #[test]
  fn r335_level_zero_adds_nothing() {
    let speed = MiningSpeed {
      speed: 6.0,
      correct: true,
    };
    assert_eq!(speed.with_efficiency(0), speed);
  }

  #[test]
  fn r335_efficiency_applies_only_where_the_tool_beats_hand() {
    // A right tool on stone is faster than hand (L4870), so it gains.
    let c = Content::get();
    let stone = stone_state(c);
    let iron_pick = c.items.id(ItemKind::Tool(
      ToolKind::Pickaxe,
      ToolMaterial::Iron,
    ));
    let sword = c.items.id(ItemKind::Tool(
      ToolKind::Sword,
      ToolMaterial::Iron,
    ));
    let base = c.mining_speed(Some(iron_pick), stone);
    assert!(base.speed > 1.0, "the iron pickaxe mines stone faster");
    let eff = base.with_efficiency(2);
    assert_eq!(eff.speed, base.speed + 5.0, "level 2 adds 2 squared + 1");
    assert_eq!(eff.correct, base.correct);
    // A sword on stone mines at bare-hand speed, so nothing is added.
    let wrong = c.mining_speed(Some(sword), stone);
    assert_eq!(wrong.speed, 1.0, "a sword mines stone at hand speed");
    assert_eq!(wrong.with_efficiency(5), wrong);
    // Bare hand gains nothing either.
    let hand = c.mining_speed(None, stone);
    assert_eq!(hand.with_efficiency(5), hand);
  }
}
