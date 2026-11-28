//! ItemTag: the v1 item tags (Spec 4.6, 7.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An item group recipes and fuel rows name (L2797).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemTag {
  /// Any planks.
  Planks,
  /// Any log, wood, or stripped form.
  Logs,
  /// Any wool.
  Wool,
  /// Coal and Charcoal.
  Coals,
  /// Arrows (L2604).
  Arrows,
  /// Stone tool materials (L2406).
  StoneToolMaterials,
  /// Any sand.
  Sand,
  /// Any sapling.
  Saplings,
  /// Any small flower.
  SmallFlowers,
  /// Any wool carpet.
  WoolCarpets,
  /// Any bed.
  Beds,
  /// Any dye.
  Dyes,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemTag {
  /// Every member in declaration order.
  pub const ALL: [ItemTag; 12] = [
    ItemTag::Planks,
    ItemTag::Logs,
    ItemTag::Wool,
    ItemTag::Coals,
    ItemTag::Arrows,
    ItemTag::StoneToolMaterials,
    ItemTag::Sand,
    ItemTag::Saplings,
    ItemTag::SmallFlowers,
    ItemTag::WoolCarpets,
    ItemTag::Beds,
    ItemTag::Dyes,
  ];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
