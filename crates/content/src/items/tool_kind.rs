//! ToolKind: the material tools and the sword (Spec 6.2, 6.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A tool family made in every `ToolMaterial` (Spec 6.2.4, 6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolKind {
  /// Pickaxe (L2432).
  Pickaxe,
  /// Axe (L2433).
  Axe,
  /// Shovel (L2434).
  Shovel,
  /// Hoe (L2435).
  Hoe,
  /// Sword (L2473).
  Sword,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ToolKind {
  /// Every member in declaration order.
  pub const ALL: [ToolKind; 5] = [
    ToolKind::Pickaxe,
    ToolKind::Axe,
    ToolKind::Shovel,
    ToolKind::Hoe,
    ToolKind::Sword,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      ToolKind::Pickaxe => "pickaxe",
      ToolKind::Axe => "axe",
      ToolKind::Shovel => "shovel",
      ToolKind::Hoe => "hoe",
      ToolKind::Sword => "sword",
    }
  }

  /// Whether a blow with it puts a raised shield out of use for a while
  /// (L2546: an axe, and no other weapon of this game). It holds for the
  /// swing of a player and for the blow of a creature alike (R650).
  pub fn disables_shield(self) -> bool {
    self == ToolKind::Axe
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r650_an_axe_disables_a_shield_and_no_other_tool() {
    // [L2546]: "Other melee weapons do not disable it."
    for kind in ToolKind::ALL {
      let want = matches!(kind, ToolKind::Axe);
      assert_eq!(kind.disables_shield(), want, "{kind:?}");
    }
  }
}
