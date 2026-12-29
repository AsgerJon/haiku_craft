//! BlockDef: one registered block and its state range.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockKind, BlockLoot, BlockModel, BlockStateId, Flammability, FortuneRule,
  HarvestTier, PropertyKey, PropertySpec, SilkRule, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block as the registry holds it (architecture 3.2, 4.1).
///
/// Built from a catalog `BlockRow`; the state fields are assigned at
/// registration.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockDef {
  /// The block.
  pub kind: BlockKind,
  /// Snake_case name used on disk and in commands (architecture 4.2).
  pub name: &'static str,
  /// English display name.
  pub display_name: &'static str,
  /// The property schema; the last property varies fastest.
  pub properties: &'static [PropertySpec],
  /// The first state of the block's range.
  pub first_state: BlockStateId,
  /// How many states the block has.
  pub state_count: u16,
  /// The state of `PropertySpec::default` values.
  pub default_state: BlockStateId,
  /// Hardness; 0 breaks at once, -1 never (Spec 4.1.1).
  pub hardness: f32,
  /// Blast resistance (Spec 5.6.3).
  pub resistance: f32,
  /// The tool whose mineable tag holds the block (Spec 4.6.1).
  pub mineable: Option<ToolKind>,
  /// Whether drops need a correct tool (Spec 4.1.1).
  pub requires_tool: bool,
  /// The minimum tier for drops (Spec 4.1.2).
  pub harvest_tier: HarvestTier,
  /// The loot rule (Spec 4.1.3).
  pub loot: BlockLoot,
  /// What Silk Touch changes about the drop (Spec 4.1.3; R675).
  pub silk: SilkRule,
  /// What Fortune changes about the drop (Spec 4.1.3; R675).
  pub fortune: FortuneRule,
  /// Experience on mining, inclusive (Spec 4.4.4).
  pub xp: Option<(u8, u8)>,
  /// Fire odds, `None` for blocks that never burn (Spec 4.1.5).
  pub flammability: Option<Flammability>,
  /// Lava can set it alight (L1496).
  pub ignited_by_lava: bool,
  /// Ground friction, 0.6 by default (Spec 5.3.1).
  pub friction: f32,
  /// Walking speed factor, 1.0 by default.
  pub speed_factor: f32,
  /// Jump factor, 1.0 by default.
  pub jump_factor: f32,
  /// Fall damage factor, 1.0 by default (Hay Bale 0.2, Bed 0.5).
  pub fall_damage_factor: f32,
  /// Bounce restitution on landing (Bed 0.75 (L1711)).
  pub bounce: f32,
  /// The geometry family.
  pub model: BlockModel,
  /// Stack size of the block's item, `None` when it has no item.
  pub item_stack: Option<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockDef {
  /// The position of `key` in the schema, or `None`.
  ///
  /// `None` is not an error: the caller asks whether this block has
  /// `key` at all, and absence is an answer to that question, not
  /// invalid input (R81).
  pub fn property_index(&self, key: PropertyKey) -> Option<usize> {
    self.properties.iter().position(|p| p.key == key)
  }

  /// Whether `s` lies in this block's state range.
  pub fn owns(&self, s: BlockStateId) -> bool {
    let first = self.first_state.0;
    s.0 >= first && s.0 - first < self.state_count
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
