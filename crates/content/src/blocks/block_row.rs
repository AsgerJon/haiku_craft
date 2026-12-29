//! BlockRow: one catalog row, the source of a `BlockDef`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability, FluidKind,
  FortuneRule, HarvestTier, PropertyKey, PropertySpec, RenderLayer, SilkRule,
  StateFlags, TintKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ground friction of ordinary blocks (Spec 5.3.1).
const DEFAULT_FRICTION: f32 = 0.6;

/// Walking speed factor of ordinary blocks (Spec 5.3.1).
const DEFAULT_SPEED_FACTOR: f32 = 1.0;

/// Jump factor of ordinary blocks (Spec 5.3.1).
const DEFAULT_JUMP_FACTOR: f32 = 1.0;

/// Fall damage factor of ordinary blocks (architecture 3.2).
const DEFAULT_FALL_DAMAGE_FACTOR: f32 = 1.0;

/// Light opacity of an opaque block (Spec 1.7.1 (L293)).
const OPAQUE: u8 = 15;

/// Stack size of block items (Spec 6.1.2 (L2364)).
const DEFAULT_STACK: u8 = 64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One block of a catalog family table (crates/content/README.md).
///
/// A row starts from a template (`BlockRow::SOLID` or
/// `BlockRow::PLANT`) and names every field that differs. The
/// templates leave `name`, `display_name`, `hardness`, and
/// `resistance` unset (empty or NaN), so a row that forgets one makes
/// `BlockRegistry::build` panic.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BlockRow {
  /// The block this row defines.
  pub kind: BlockKind,
  /// Snake_case name from the display name ("stone_bricks").
  pub name: &'static str,
  /// English display name ("Stone Bricks").
  pub display_name: &'static str,
  /// Hardness; 0 breaks at once, -1 never (L1443).
  pub hardness: f32,
  /// Blast resistance (Spec 5.6.3).
  pub resistance: f32,
  /// The tool whose mineable tag holds the block (L1779-L1782).
  pub mineable: Option<ToolKind>,
  /// Whether drops need a correct tool (L1444).
  pub requires_tool: bool,
  /// The minimum tool tier for drops (L1451-L1461).
  pub harvest_tier: HarvestTier,
  /// The loot rule (L1465).
  pub loot: BlockLoot,
  /// What Silk Touch changes about the drop (L1466; R675).
  pub silk: SilkRule,
  /// What Fortune changes about the drop (L1467; R675).
  pub fortune: FortuneRule,
  /// Experience dropped on mining, inclusive (L1616).
  pub xp: Option<(u8, u8)>,
  /// Fire odds, or `None` for a block that never burns (L1484).
  pub flammability: Option<Flammability>,
  /// Lava can set it alight (L1496).
  pub ignited_by_lava: bool,
  /// Ground friction (Ice 0.98 (L1612)).
  pub friction: f32,
  /// Walking speed factor (Soul Sand 0.4 (L1610)).
  pub speed_factor: f32,
  /// Jump factor.
  pub jump_factor: f32,
  /// Fall damage factor (Hay Bale 0.2, Bed 0.5 (L1711)).
  pub fall_damage_factor: f32,
  /// Bounce restitution on landing (Bed 0.75 (L1711)).
  pub bounce: f32,
  /// The geometry family.
  pub model: BlockModel,
  /// The property schema, usually a `property_schemas` constant.
  pub properties: &'static [PropertySpec],
  /// Collision override (Soul Sand, Mud, Powder Snow (L1560)).
  pub collision: CollisionRule,
  /// Light opacity of the full-shape states (Spec 1.7.1).
  pub opacity: u8,
  /// Light emitted, only while lit when the block has `Lit` (L1500). A
  /// `Candle` model emits this per candle (L1735, R236). A `SeaPickle`
  /// emits this for one pickle, 3 more per extra pickle, and only while
  /// it holds water (L1734, R238). A block with `Charges` (the Respawn
  /// Anchor) emits this times its charge divided by 4 (L1725, R240).
  pub light: u8,
  /// Row flags only (`StateFlags::ROW_FLAGS`).
  pub flags: StateFlags,
  /// The fluid of a `BlockModel::Fluid` block, or the water source a
  /// submerged plant always holds (Seagrass, Kelp (L1687)(L870)).
  pub fluid: Option<FluidKind>,
  /// The draw pass.
  pub render_layer: RenderLayer,
  /// The colour multiplier.
  pub tint: TintKind,
  /// Stack size of the block's item, or `None` for no item.
  pub item_stack: Option<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockRow {
  /// An opaque full cube that drops itself, needs no tool, does not
  /// burn, and has default physics. Rows override what differs.
  pub const SOLID: BlockRow = BlockRow {
    kind: BlockKind::Air,
    name: "",
    display_name: "",
    hardness: f32::NAN,
    resistance: f32::NAN,
    mineable: None,
    requires_tool: false,
    harvest_tier: HarvestTier::None,
    loot: BlockLoot::Itself,
    silk: SilkRule::ByLoot,
    fortune: FortuneRule::NoDifference,
    xp: None,
    flammability: None,
    ignited_by_lava: false,
    friction: DEFAULT_FRICTION,
    speed_factor: DEFAULT_SPEED_FACTOR,
    jump_factor: DEFAULT_JUMP_FACTOR,
    fall_damage_factor: DEFAULT_FALL_DAMAGE_FACTOR,
    bounce: 0.0,
    model: BlockModel::Cube,
    properties: &[],
    collision: CollisionRule::Model,
    opacity: OPAQUE,
    light: 0,
    flags: StateFlags::SOLID,
    fluid: None,
    render_layer: RenderLayer::Solid,
    tint: TintKind::None,
    item_stack: Some(DEFAULT_STACK),
  };

  /// A plant without collision (Spec 4.4.7 (L1683)): `Cross` model,
  /// no opacity, cutout, washed away by fluids (L1862).
  pub const PLANT: BlockRow = BlockRow {
    model: BlockModel::Cross,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  };

  /// Checks the fields a template leaves unset and the row flags.
  ///
  /// # Panics
  ///
  /// When the name or display name is empty or not plain snake_case,
  /// hardness or resistance is NaN, a derived flag is set, a `Fluid`
  /// model lacks its fluid, or another model holds a fluid that is not
  /// water or also declares `Waterlogged`.
  pub fn validate(&self) {
    let kind = self.kind;
    assert!(!self.name.is_empty(), "{kind:?}: name is not set");
    assert!(
      self
        .name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
      "{kind:?}: name {:?} is not snake_case",
      self.name
    );
    assert!(
      !self.display_name.is_empty(),
      "{kind:?}: display name is not set"
    );
    assert!(!self.hardness.is_nan(), "{kind:?}: hardness is not set");
    assert!(!self.resistance.is_nan(), "{kind:?}: resistance is not set");
    assert!(
      !self.flags.intersects(StateFlags::DERIVED),
      "{kind:?}: row sets a derived flag"
    );
    match (self.model, self.fluid) {
      (BlockModel::Fluid, None) => {
        panic!("{kind:?}: the Fluid model needs its fluid")
      }
      (BlockModel::Fluid, Some(_)) | (_, None) => {}
      (_, Some(fluid)) => assert!(
        fluid == FluidKind::Water
          && !self
            .properties
            .iter()
            .any(|p| p.key == PropertyKey::Waterlogged),
        "{kind:?}: a submerged block holds water and has no Waterlogged"
      ),
    }
    assert!(
      self.mineable != Some(ToolKind::Sword),
      "{kind:?}: swords have no mineable tag [L1779-L1782]"
    );
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const GOOD: BlockRow = BlockRow {
    kind: BlockKind::Dirt,
    name: "dirt",
    display_name: "Dirt",
    hardness: 0.5,
    resistance: 0.5,
    ..BlockRow::SOLID
  };

  #[test]
  fn a_complete_row_validates() {
    GOOD.validate();
  }

  #[test]
  #[should_panic(expected = "hardness is not set")]
  fn a_row_without_hardness_is_rejected() {
    BlockRow {
      hardness: f32::NAN,
      ..GOOD
    }
    .validate();
  }

  #[test]
  #[should_panic(expected = "not snake_case")]
  fn a_name_with_capitals_is_rejected() {
    BlockRow {
      name: "Dirt",
      ..GOOD
    }
    .validate();
  }

  #[test]
  #[should_panic(expected = "derived flag")]
  fn a_row_cannot_set_derived_flags() {
    BlockRow {
      flags: StateFlags::FULL_CUBE,
      ..GOOD
    }
    .validate();
  }
}
