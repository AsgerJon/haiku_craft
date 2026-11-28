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
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
