//! BlockRegistry: every block, its states, and their shapes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};

use haiku_core::{Aabb, Vec3};

use crate::blocks::block_row::BlockRow;
use crate::blocks::block_shapes::{drawn_shape, state_shapes};
use crate::{
  BlockDef, BlockId, BlockKind, BlockLoot, BlockModel, BlockStateId,
  FluidKind, FluidState, FortuneRule, PropertyKey, PropertySpec, ShapeId,
  SlabType, StateFlags, StateInfo, StateParseError, UnknownBlockName,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of distinct `BlockStateId` values (architecture 4.1).
const STATE_LIMIT: u32 = 1 << 16;

/// Pixels per block in shape boxes (L1551).
const PIXELS: f64 = 16.0;

/// The largest light level (Spec 4.1.6 (L1500)).
const MAX_LIGHT: u8 = 15;

/// The light each sea pickle beyond the first adds: 6, 9, 12, 15 (L1734,
/// R238).
const SEA_PICKLE_LIGHT_STEP: u8 = 3;

/// Layers of a full snow block (L1520).
const FULL_SNOW_LAYERS: u8 = 8;

/// The Respawn Anchor's full charge, and the divisor of its light: the light
/// is the row light times the charge, divided by this (L1520, L1725, R240).
const MAX_CHARGE: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block catalog with per-state data (architecture 3.2, 4.1).
#[derive(Clone, Debug, PartialEq)]
pub struct BlockRegistry {
  defs: Vec<BlockDef>,
  states: Vec<StateInfo>,
  shapes: Vec<Vec<Aabb>>,
  shape_ids: HashMap<Vec<[u8; 6]>, ShapeId>,
  by_kind: HashMap<BlockKind, BlockId>,
  by_name: HashMap<&'static str, BlockId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockRegistry {
  /// Registers the rows of `tables` in order; ids follow that order.
  ///
  /// # Panics
  ///
  /// When a row fails validation (`BlockRow::validate`), names a kind
  /// outside `BlockKind::all` or one already registered, reuses a
  /// name, has a bad property schema or loot rule, when the states
  /// exceed 65,536, or when the first block is not Air with one state.
  pub(crate) fn build(tables: &[&[BlockRow]]) -> BlockRegistry {
    let full: Vec<[u8; 6]> = vec![[0, 0, 0, 16, 16, 16]];
    let mut reg = BlockRegistry {
      defs: Vec::new(),
      states: Vec::new(),
      shapes: Vec::new(),
      shape_ids: HashMap::new(),
      by_kind: HashMap::new(),
      by_name: HashMap::new(),
    };
    assert_eq!(reg.intern(Vec::new()), ShapeId::EMPTY);
    assert_eq!(reg.intern(full), ShapeId::FULL);
    let valid: HashSet<BlockKind> = BlockKind::all().into_iter().collect();
    for table in tables {
      for row in table.iter() {
        reg.register(row, &valid);
      }
    }
    let air = reg.defs.first().expect("no block rows were registered");
    assert!(
      air.kind == BlockKind::Air && air.state_count == 1,
      "the first block must be Air with one state (architecture 4.1)"
    );
    reg
  }

  /// Adds one row.
  fn register(&mut self, row: &BlockRow, valid: &HashSet<BlockKind>) {
    row.validate();
    let kind = row.kind;
    assert!(
      valid.contains(&kind),
      "{kind:?} is not a v1 combination (BlockKind::all)"
    );
    assert!(
      !self.by_kind.contains_key(&kind),
      "{kind:?} is registered twice"
    );
    assert!(
      !self.by_name.contains_key(row.name),
      "{kind:?}: name {} is taken",
      row.name
    );
    validate_schema(row);
    validate_loot(row);
    validate_fortune(row);
    assert!(
      row.light <= MAX_LIGHT && row.opacity <= MAX_LIGHT,
      "{kind:?}: light and opacity must be 0..=15"
    );
    let count: u32 = row
      .properties
      .iter()
      .map(|p| u32::from(p.count()))
      .product();
    let first = self.states.len() as u32;
    assert!(
      first + count <= STATE_LIMIT,
      "{kind:?}: the catalog exceeds 65,536 states (architecture 4.1)"
    );
    let id = BlockId(
      u16::try_from(self.defs.len()).expect("fewer blocks than states"),
    );
    let defaults: Vec<u8> =
      row.properties.iter().map(|p| p.default).collect();
    let first_state = BlockStateId(first as u16);
    let default_local = local_index(row.properties, &defaults);
    for local in 0..count {
      let values = local_values(row.properties, local as u16);
      let info = self.state_info(row, id, &values);
      self.states.push(info);
    }
    self.by_kind.insert(kind, id);
    self.by_name.insert(row.name, id);
    self.defs.push(BlockDef {
      kind,
      name: row.name,
      display_name: row.display_name,
      properties: row.properties,
      first_state,
      state_count: count as u16,
      default_state: BlockStateId(first_state.0 + default_local),
      hardness: row.hardness,
      resistance: row.resistance,
      mineable: row.mineable,
      requires_tool: row.requires_tool,
      harvest_tier: row.harvest_tier,
      loot: row.loot,
      silk: row.silk,
      fortune: row.fortune,
      xp: row.xp,
      flammability: row.flammability,
      ignited_by_lava: row.ignited_by_lava,
      friction: row.friction,
      speed_factor: row.speed_factor,
      jump_factor: row.jump_factor,
      fall_damage_factor: row.fall_damage_factor,
      bounce: row.bounce,
      model: row.model,
      item_stack: row.item_stack,
    });
  }

  /// The per-state facts of one state of `row`.
  fn state_info(
    &mut self,
    row: &BlockRow,
    id: BlockId,
    values: &[u8],
  ) -> StateInfo {
    let get = |key: PropertyKey| -> Option<u8> {
      row
        .properties
        .iter()
        .position(|p| p.key == key)
        .map(|i| values[i])
    };
    let waterlogged = get(PropertyKey::Waterlogged) == Some(1);
    let submerged = row.model != BlockModel::Fluid && row.fluid.is_some();
    let emission = match get(PropertyKey::Lit) {
      Some(0) => 0,
      _ if row.model == BlockModel::Candle => {
        let count = get(PropertyKey::Candles)
          .expect("the Candle model requires Candles (validated)");
        row
          .light
          .checked_mul(count)
          .filter(|&l| l <= MAX_LIGHT)
          .expect("a candle's light times its count is 0..=15 (R236)")
      }
      // A sea pickle gives its row light for one pickle, plus the step for
      // each pickle more, but only while it holds water (L1734, R238).
      _ if row.model == BlockModel::SeaPickle => {
        if waterlogged {
          let count = get(PropertyKey::Pickles)
            .expect("the Sea Pickle model requires Pickles (validated)");
          row
            .light
            .checked_add(SEA_PICKLE_LIGHT_STEP * (count - 1))
            .filter(|&l| l <= MAX_LIGHT)
            .expect("a sea pickle's light is 0..=15 (R238)")
        } else {
          0
        }
      }
      // A Respawn Anchor gives its light times its charge divided by 4, so
      // charge 1 to 4 gives 3, 7, 11, and 15 (L1725, R240).
      _ if get(PropertyKey::Charges).is_some() => {
        let charge = get(PropertyKey::Charges)
          .expect("the charge arm checked that Charges is set");
        row
          .light
          .checked_mul(charge)
          .map(|l| l / MAX_CHARGE)
          .filter(|&l| l <= MAX_LIGHT)
          .expect("a charged block's light is 0..=15 (R240)")
      }
      _ => row.light,
    };
    let opacity = match row.model {
      BlockModel::Slab => {
        let double = SlabType::Double.index();
        if get(PropertyKey::SlabType) == Some(double) {
          row.opacity
        } else {
          0
        }
      }
      BlockModel::Stairs => 0,
      BlockModel::SnowLayer => {
        if get(PropertyKey::Layers) == Some(FULL_SNOW_LAYERS) {
          row.opacity
        } else {
          0
        }
      }
      _ => row.opacity,
    };
    let (collision_px, outline_px) =
      state_shapes(row.model, row.collision, row.properties, values);
    let collision = self.intern(collision_px);
    let outline = self.intern(outline_px);
    let drawn = match drawn_shape(row.model, row.properties, values) {
      Some(drawn_px) => self.intern(drawn_px),
      None => outline,
    };
    let fluid = match (row.model, row.fluid) {
      (BlockModel::Fluid, Some(kind)) => {
        let level = get(PropertyKey::Level)
          .expect("the Fluid model requires Level (validated)");
        Some(FluidState::from_level(kind, level))
      }
      (_, Some(kind)) => Some(FluidState::source(kind)),
      _ if waterlogged => Some(FluidState::source(FluidKind::Water)),
      _ => None,
    };
    let mut flags = row.flags;
    if row.kind == BlockKind::Air {
      flags = flags.union(StateFlags::AIR);
    }
    if collision == ShapeId::FULL {
      flags = flags.union(StateFlags::FULL_CUBE);
    }
    if collision != ShapeId::EMPTY {
      flags = flags.union(StateFlags::MOTION_BLOCKING);
    }
    if waterlogged || submerged {
      flags = flags.union(StateFlags::WATERLOGGED);
    }
    if row.flammability.is_some() && !waterlogged && !submerged {
      flags = flags.union(StateFlags::FLAMMABLE);
    }
    StateInfo {
      block: id,
      opacity,
      emission,
      flags,
      collision,
      outline,
      drawn,
      fluid,
      render_layer: row.render_layer,
      tint: row.tint,
    }
  }

  /// The id of a pixel box list, adding it when new.
  fn intern(&mut self, boxes: Vec<[u8; 6]>) -> ShapeId {
    if let Some(&id) = self.shape_ids.get(&boxes) {
      return id;
    }
    let id = ShapeId(
      u16::try_from(self.shapes.len()).expect("fewer shapes than states"),
    );
    let aabbs = boxes
      .iter()
      .map(|b| {
        let px = |v: u8| f64::from(v) / PIXELS;
        Aabb::new(
          Vec3::new(px(b[0]), px(b[1]), px(b[2])),
          Vec3::new(px(b[3]), px(b[4]), px(b[5])),
        )
      })
      .collect();
    self.shapes.push(aabbs);
    self.shape_ids.insert(boxes, id);
    id
  }

  /// The number of blocks.
  pub fn len(&self) -> usize {
    self.defs.len()
  }

  /// Whether no block is registered (never true after `build`).
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// The number of states over all blocks.
  pub fn state_count(&self) -> usize {
    self.states.len()
  }

  /// Every block definition, indexed by `BlockId`.
  pub fn defs(&self) -> &[BlockDef] {
    &self.defs
  }

  /// The definition of block `id`.
  ///
  /// # Panics
  ///
  /// When `id` is not a registered block.
  pub fn def(&self, id: BlockId) -> &BlockDef {
    self
      .defs
      .get(id.index())
      .unwrap_or_else(|| panic!("{id:?} is not a registered block"))
  }

  /// The id of `kind`.
  ///
  /// # Panics
  ///
  /// When `kind` has no row.
  pub fn id(&self, kind: BlockKind) -> BlockId {
    match self.try_id(kind) {
      Some(id) => id,
      None => panic!("{kind:?} is not registered"),
    }
  }

  /// The id of `kind`, or `None` when it has no row.
  pub fn try_id(&self, kind: BlockKind) -> Option<BlockId> {
    self.by_kind.get(&kind).copied()
  }

  /// The block named `n` ("stone_bricks").
  ///
  /// # Errors
  ///
  /// An `UnknownBlockName` carrying `n` when no block has that name;
  /// the text comes from outside the code, so it may be wrong (C6).
  pub fn by_name(&self, n: &str) -> Result<BlockId, UnknownBlockName> {
    match self.by_name.get(n) {
      Some(&id) => Ok(id),
      None => Err(UnknownBlockName {
        name: n.to_string(),
      }),
    }
  }

  /// The default state of `kind`.
  ///
  /// # Panics
  ///
  /// When `kind` has no row.
  pub fn default_state(&self, kind: BlockKind) -> BlockStateId {
    self.def(self.id(kind)).default_state
  }

  /// The per-state facts of `s` (the hot path).
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn info(&self, s: BlockStateId) -> &StateInfo {
    &self.states[s.index()]
  }

  /// The block that owns `s`.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn block_of(&self, s: BlockStateId) -> BlockId {
    self.info(s).block
  }

  /// The kind of the block that owns `s`.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn kind_of(&self, s: BlockStateId) -> BlockKind {
    self.def(self.block_of(s)).kind
  }

  /// The value of `key` in `s`, or `None` when the block lacks `key`.
  ///
  /// `None` is not an error: the caller asks whether the block has
  /// `key` at all, and absence is an answer to that question, not
  /// invalid input (R81).
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn value(&self, s: BlockStateId, key: PropertyKey) -> Option<u8> {
    let def = self.def(self.block_of(s));
    let i = def.property_index(key)?;
    let local = s.0 - def.first_state.0;
    Some(local_values(def.properties, local)[i])
  }

  /// `s` with `key` set to `v`.
  ///
  /// # Panics
  ///
  /// When `s` is not registered, its block lacks `key`, or `v` is
  /// outside the block's range for `key`.
  pub fn with_value(
    &self,
    s: BlockStateId,
    key: PropertyKey,
    v: u8,
  ) -> BlockStateId {
    let def = self.def(self.block_of(s));
    let i = def
      .property_index(key)
      .unwrap_or_else(|| panic!("{} has no property {key:?}", def.name));
    let spec = def.properties[i];
    assert!(
      spec.contains(v),
      "{}: {key:?} value {v} is outside {}..={}",
      def.name,
      spec.min,
      spec.max
    );
    let local = s.0 - def.first_state.0;
    let mut values = local_values(def.properties, local);
    values[i] = v;
    BlockStateId(def.first_state.0 + local_index(def.properties, &values))
  }

  /// The boxes of shape `id`, block-local in 0..1.
  ///
  /// # Panics
  ///
  /// When `id` is not a registered shape.
  pub fn shape(&self, id: ShapeId) -> &[Aabb] {
    &self.shapes[id.index()]
  }

  /// The state as text: "oak_stairs[facing=north,half=bottom,...]".
  ///
  /// Every property is written, in schema order; a block without
  /// properties is its bare name.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub fn describe(&self, s: BlockStateId) -> String {
    let def = self.def(self.block_of(s));
    if def.properties.is_empty() {
      return def.name.to_string();
    }
    let local = s.0 - def.first_state.0;
    let values = local_values(def.properties, local);
    let pairs: Vec<String> = def
      .properties
      .iter()
      .zip(values)
      .map(|(p, v)| format!("{}={}", p.key.name(), p.key.value_text(v)))
      .collect();
    format!("{}[{}]", def.name, pairs.join(","))
  }

  /// The state `text` names, the inverse of `describe`.
  ///
  /// Properties left out take their defaults.
  ///
  /// # Errors
  ///
  /// A `StateParseError` naming the first problem: a property list
  /// without its closing bracket, an unknown block name, an entry
  /// without `=`, an unknown or repeated key, a value its key does not
  /// know, or a value outside the block's range.
  pub fn parse_state(
    &self,
    text: &str,
  ) -> Result<BlockStateId, StateParseError> {
    let (name, inner) = match text.split_once('[') {
      Some((name, rest)) => match rest.strip_suffix(']') {
        Some(inner) => (name, Some(inner)),
        None => {
          return Err(StateParseError::UnclosedBracket {
            text: text.to_string(),
          });
        }
      },
      None => (text, None),
    };
    let id = self
      .by_name(name)
      .map_err(|e| StateParseError::UnknownBlock { name: e.name })?;
    let def = self.def(id);
    let block = def.name;
    let mut values: Vec<u8> =
      def.properties.iter().map(|p| p.default).collect();
    let mut seen = vec![false; values.len()];
    if let Some(inner) = inner.filter(|i| !i.is_empty()) {
      for entry in inner.split(',') {
        let (key, value_text) = match entry.split_once('=') {
          Some(pair) => pair,
          None => {
            return Err(StateParseError::MissingEquals {
              block,
              entry: entry.to_string(),
            });
          }
        };
        let i = match def.properties.iter().position(|p| p.key.name() == key)
        {
          Some(i) => i,
          None => {
            return Err(StateParseError::UnknownProperty {
              block,
              key: key.to_string(),
            });
          }
        };
        let spec = def.properties[i];
        if seen[i] {
          return Err(StateParseError::RepeatedProperty {
            block,
            key: spec.key,
          });
        }
        seen[i] = true;
        let v = spec
          .key
          .parse_value(value_text)
          .map_err(|source| StateParseError::BadValue { block, source })?;
        if !spec.contains(v) {
          return Err(StateParseError::OutOfRange {
            block,
            key: spec.key,
            value: v,
            min: spec.min,
            max: spec.max,
          });
        }
        values[i] = v;
      }
    }
    Ok(BlockStateId(
      def.first_state.0 + local_index(def.properties, &values),
    ))
  }
}

/// The stride of property `i`: the product of the later counts.
fn stride(props: &[PropertySpec], i: usize) -> u32 {
  props[i + 1..]
    .iter()
    .map(|p| u32::from(p.count()))
    .product()
}

/// The local index of `values` (mixed radix, last fastest; 4.1).
fn local_index(props: &[PropertySpec], values: &[u8]) -> u16 {
  let local: u32 = props
    .iter()
    .zip(values)
    .enumerate()
    .map(|(i, (p, &v))| u32::from(v - p.min) * stride(props, i))
    .sum();
  u16::try_from(local).expect("a block has at most 65,536 states")
}

/// The property values of local index `local`, in schema order.
fn local_values(props: &[PropertySpec], local: u16) -> Vec<u8> {
  props
    .iter()
    .enumerate()
    .map(|(i, p)| {
      let digit =
        (u32::from(local) / stride(props, i)) % u32::from(p.count());
      p.min + digit as u8
    })
    .collect()
}

/// Checks a row's property schema against its model.
///
/// # Panics
///
/// When a spec fails `PropertySpec::validate`, a key repeats, or a
/// key the model reads is missing.
fn validate_schema(row: &BlockRow) {
  for (i, p) in row.properties.iter().enumerate() {
    p.validate(row.name);
    assert!(
      !row.properties[i + 1..].iter().any(|q| q.key == p.key),
      "{}: property {:?} appears twice",
      row.name,
      p.key
    );
  }
  for key in row.model.required_keys() {
    assert!(
      row.properties.iter().any(|p| p.key == *key),
      "{}: the {:?} model needs {key:?}",
      row.name,
      row.model
    );
  }
}

/// Checks that a row's loot rule fits the row.
///
/// # Panics
///
/// When a rule drops the block's own item but the block has none, a
/// rule reads a key the block lacks, a count range is reversed, or a
/// chance lies outside 0..=1.
fn validate_loot(row: &BlockRow) {
  let name = row.name;
  let has = |key: PropertyKey| row.properties.iter().any(|p| p.key == key);
  let chance_ok = |c: f32| (0.0..=1.0).contains(&c);
  let drops_itself = matches!(
    row.loot,
    BlockLoot::Itself
      | BlockLoot::ItemChance { .. }
      | BlockLoot::Slab
      | BlockLoot::LowerHalf
      | BlockLoot::BedHead
      | BlockLoot::Leaves { .. }
      | BlockLoot::Amount { .. }
  );
  assert!(
    !drops_itself || row.item_stack.is_some(),
    "{name}: {:?} drops the block's item, but it has none",
    row.loot
  );
  match row.loot {
    BlockLoot::Item { min, max, .. } => {
      assert!(min <= max, "{name}: loot count {min}..={max} is reversed");
    }
    BlockLoot::ItemChance {
      chance, min, max, ..
    } => {
      assert!(chance_ok(chance), "{name}: chance {chance} is not 0..=1");
      assert!(min <= max, "{name}: loot count {min}..={max} is reversed");
    }
    BlockLoot::Chance { chance, .. } => {
      assert!(chance_ok(chance), "{name}: chance {chance} is not 0..=1");
    }
    BlockLoot::ShearsOr {
      chance, min, max, ..
    } => {
      assert!(chance_ok(chance), "{name}: chance {chance} is not 0..=1");
      assert!(min <= max, "{name}: loot count {min}..={max} is reversed");
    }
    BlockLoot::Leaves {
      sapling_chance,
      stick_chance,
      apple_chance,
      ..
    } => {
      for c in [sapling_chance, stick_chance, apple_chance] {
        assert!(chance_ok(c), "{name}: chance {c} is not 0..=1");
      }
    }
    BlockLoot::SnowLayers { .. } => {
      assert!(has(PropertyKey::Layers), "{name}: SnowLayers needs Layers");
    }
    BlockLoot::Slab => {
      assert!(has(PropertyKey::SlabType), "{name}: Slab needs SlabType");
    }
    BlockLoot::LowerHalf => {
      assert!(
        has(PropertyKey::DoubleBlockHalf),
        "{name}: LowerHalf needs DoubleBlockHalf"
      );
    }
    BlockLoot::BedHead => {
      assert!(has(PropertyKey::BedPart), "{name}: BedHead needs BedPart");
    }
    BlockLoot::Crop {
      ripe_min,
      ripe_max,
      seed_min,
      seed_max,
      rare,
      ..
    } => {
      assert!(has(PropertyKey::Age), "{name}: Crop needs Age");
      assert!(ripe_min <= ripe_max, "{name}: ripe count is reversed");
      assert!(seed_min <= seed_max, "{name}: seed count is reversed");
      if let Some((_, c)) = rare {
        assert!(chance_ok(c), "{name}: chance {c} is not 0..=1");
      }
    }
    BlockLoot::Stem { .. } => {
      assert!(has(PropertyKey::Age), "{name}: Stem needs Age");
    }
    BlockLoot::Amount { key } => {
      assert!(
        has(key) && key.is_integer(),
        "{name}: Amount needs the integer property {key:?}"
      );
    }
    BlockLoot::ToolOr { tools, .. } => {
      assert!(!tools.is_empty(), "{name}: ToolOr names no tool");
    }
    BlockLoot::Itself | BlockLoot::Nothing | BlockLoot::Potted { .. } => {}
  }
  if let Some((lo, hi)) = row.xp {
    assert!(lo <= hi, "{name}: experience {lo}..={hi} is reversed");
  }
}

/// Checks that a row's Fortune rule fits its loot rule (R675).
///
/// # Panics
///
/// When the loot has nothing the rule could change, a chance lies outside
/// 0..=1, or the limit of `Adds` is below what the block gives anyway.
fn validate_fortune(row: &BlockRow) {
  let name = row.name;
  let chances_ok =
    |all: &[f32]| all.iter().all(|c| (0.0..=1.0).contains(c));
  let counted = matches!(
    row.loot,
    BlockLoot::Item { .. }
      | BlockLoot::ShearsOr { .. }
      | BlockLoot::ToolOr { .. }
      | BlockLoot::Crop { .. }
  );
  let fits = match row.fortune {
    FortuneRule::NoDifference => true,
    FortuneRule::Multiplies | FortuneRule::Adds { most: None } => counted,
    FortuneRule::Adds { most: Some(most) } => match row.loot {
      BlockLoot::Item { max, .. } => max <= most,
      _ => counted,
    },
    FortuneRule::Chances(raised) => {
      let rare = matches!(
        row.loot,
        BlockLoot::Chance { .. } | BlockLoot::ItemChance { .. }
      );
      rare && chances_ok(&raised)
    }
    FortuneRule::Leaves {
      sapling,
      stick,
      apple,
    } => {
      matches!(row.loot, BlockLoot::Leaves { .. })
        && chances_ok(&sapling)
        && chances_ok(&stick)
        && chances_ok(&apple)
    }
  };
  assert!(
    fits,
    "{name}: {:?} does not fit the loot {:?}",
    row.fortune,
    row.loot
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::catalog::blocks::stone_and_rock::STONE_AND_ROCK;
  use crate::{
    CropKind, Half, ItemKind, PropertyValueError, RockKind, StairsShape,
  };

  /// Air as the technical table will hold it.
  const AIR: BlockRow = BlockRow {
    kind: BlockKind::Air,
    name: "air",
    display_name: "Air",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Invisible,
    opacity: 0,
    flags: StateFlags::REPLACEABLE,
    loot: BlockLoot::Nothing,
    item_stack: None,
    ..BlockRow::SOLID
  };

  /// A few non-exemplar shapes, so the round trips cover them.
  const SHAPED: &[BlockRow] = &[
    BlockRow {
      kind: BlockKind::RockStairs(RockKind::Stone),
      name: "stone_stairs",
      display_name: "Stone Stairs",
      hardness: 1.5,
      resistance: 6.0,
      model: BlockModel::Stairs,
      properties: PropertySpec::STAIRS,
      ..BlockRow::SOLID
    },
    BlockRow {
      kind: BlockKind::RockSlab(RockKind::Stone),
      name: "stone_slab",
      display_name: "Stone Slab",
      hardness: 2.0,
      resistance: 6.0,
      model: BlockModel::Slab,
      properties: PropertySpec::SLAB,
      loot: BlockLoot::Slab,
      ..BlockRow::SOLID
    },
    BlockRow {
      kind: BlockKind::RockWall(RockKind::Cobblestone),
      name: "cobblestone_wall",
      display_name: "Cobblestone Wall",
      hardness: 2.0,
      resistance: 6.0,
      model: BlockModel::Wall,
      properties: PropertySpec::WALL,
      ..BlockRow::SOLID
    },
    BlockRow {
      kind: BlockKind::SnowLayer,
      name: "snow",
      display_name: "Snow",
      hardness: 0.1,
      resistance: 0.1,
      model: BlockModel::SnowLayer,
      properties: PropertySpec::SNOW_LAYER,
      loot: BlockLoot::SnowLayers {
        per_layer: ItemKind::Snowball,
      },
      ..BlockRow::SOLID
    },
  ];

  fn registry() -> BlockRegistry {
    BlockRegistry::build(&[&[AIR], STONE_AND_ROCK, SHAPED])
  }

  #[test]
  fn spec_4_2_every_state_round_trips_through_text() {
    let reg = registry();
    for s in 0..reg.state_count() {
      let s = BlockStateId(s as u16);
      let text = reg.describe(s);
      assert_eq!(reg.parse_state(&text), Ok(s), "{text}");
    }
  }

  #[test]
  fn spec_4_2_states_are_contiguous_per_block() {
    let reg = registry();
    let mut next = 0u16;
    for def in reg.defs() {
      assert_eq!(def.first_state.0, next, "{}", def.name);
      for i in 0..def.state_count {
        assert_eq!(reg.block_of(BlockStateId(next + i)), reg.id(def.kind));
      }
      next += def.state_count;
    }
    assert_eq!(usize::from(next), reg.state_count());
  }

  #[test]
  fn air_is_block_zero_and_state_zero() {
    let reg = registry();
    assert_eq!(reg.id(BlockKind::Air), BlockId::AIR);
    assert_eq!(reg.default_state(BlockKind::Air), BlockStateId::AIR);
    assert!(reg.info(BlockStateId::AIR).flags.contains(StateFlags::AIR));
    assert_eq!(reg.info(BlockStateId::AIR).collision, ShapeId::EMPTY);
  }

  #[test]
  fn spec_4_2_default_state_holds_every_default() {
    let reg = registry();
    for def in reg.defs() {
      for p in def.properties {
        assert_eq!(reg.value(def.default_state, p.key), Some(p.default));
      }
    }
    let deepslate = reg.default_state(BlockKind::Rock(RockKind::Deepslate));
    assert_eq!(reg.describe(deepslate), "deepslate[axis=y]");
    let stairs = reg.default_state(BlockKind::RockStairs(RockKind::Stone));
    assert_eq!(
      reg.describe(stairs),
      "stone_stairs[facing=north,half=bottom,shape=straight,\
       waterlogged=false]"
    );
  }

  #[test]
  fn spec_4_2_with_value_changes_one_property_only() {
    let reg = registry();
    let s = reg.default_state(BlockKind::RockStairs(RockKind::Stone));
    let t = reg.with_value(s, PropertyKey::Half, Half::Top.index());
    let u = reg.with_value(
      t,
      PropertyKey::StairsShape,
      StairsShape::OuterRight.index(),
    );
    assert_eq!(reg.value(u, PropertyKey::Half), Some(1));
    assert_eq!(reg.value(u, PropertyKey::StairsShape), Some(4));
    assert_eq!(reg.value(u, PropertyKey::HorizontalFacing), Some(0));
    assert_eq!(
      reg.with_value(u, PropertyKey::Half, 0),
      reg.with_value(s, PropertyKey::StairsShape, 4)
    );
  }

  #[test]
  fn spec_4_4_2_stairs_have_80_states_and_walls_324() {
    let reg = registry();
    let id = reg.id(BlockKind::RockStairs(RockKind::Stone));
    assert_eq!(reg.def(id).state_count, 80);
    let id = reg.id(BlockKind::RockWall(RockKind::Cobblestone));
    assert_eq!(reg.def(id).state_count, 324);
  }

  #[test]
  fn spec_4_3_waterlogged_and_shape_facts_are_derived() {
    let reg = registry();
    let slab = reg.default_state(BlockKind::RockSlab(RockKind::Stone));
    assert_eq!(reg.info(slab).opacity, 0);
    assert!(reg.info(slab).fluid.is_none());
    let wet = reg.with_value(slab, PropertyKey::Waterlogged, 1);
    assert!(reg.info(wet).flags.contains(StateFlags::WATERLOGGED));
    assert!(reg.info(wet).fluid.expect("waterlogged").is_source());
    let double = reg.with_value(slab, PropertyKey::SlabType, 2);
    assert_eq!(reg.info(double).collision, ShapeId::FULL);
    assert_eq!(reg.info(double).opacity, 15);
    let stone = reg.default_state(BlockKind::Rock(RockKind::Stone));
    assert!(reg.info(stone).flags.contains(StateFlags::FULL_CUBE));
    let shape = reg.shape(reg.info(slab).outline);
    assert_eq!(shape.len(), 1);
    assert_eq!(shape[0].max.y, 0.5);
  }

  #[test]
  fn parse_state_rejects_bad_text() {
    let reg = registry();
    assert_eq!(
      reg.parse_state("no_such_block"),
      Err(StateParseError::UnknownBlock {
        name: "no_such_block".to_string(),
      })
    );
    assert_eq!(
      reg.parse_state("deepslate[axis=w]"),
      Err(StateParseError::BadValue {
        block: "deepslate",
        source: PropertyValueError::UnknownValue {
          key: PropertyKey::Axis,
          text: "w".to_string(),
        },
      })
    );
    assert_eq!(
      reg.parse_state("deepslate[colour=red]"),
      Err(StateParseError::UnknownProperty {
        block: "deepslate",
        key: "colour".to_string(),
      })
    );
    assert_eq!(
      reg.parse_state("deepslate[axis=x,axis=z]"),
      Err(StateParseError::RepeatedProperty {
        block: "deepslate",
        key: PropertyKey::Axis,
      })
    );
    assert_eq!(
      reg.parse_state("deepslate[axis=x"),
      Err(StateParseError::UnclosedBracket {
        text: "deepslate[axis=x".to_string(),
      })
    );
    assert_eq!(
      reg.parse_state("deepslate[axis]"),
      Err(StateParseError::MissingEquals {
        block: "deepslate",
        entry: "axis".to_string(),
      })
    );
    assert_eq!(
      reg.parse_state("snow[layers=9]"),
      Err(StateParseError::BadValue {
        block: "snow",
        source: PropertyValueError::OutOfBounds {
          key: PropertyKey::Layers,
          value: 9,
          min: 1,
          max: 8,
        },
      })
    );
    assert!(matches!(
      reg.parse_state("snow[layers=many]"),
      Err(StateParseError::BadValue {
        source: PropertyValueError::NotAnInteger { .. },
        ..
      })
    ));
    let x = reg.parse_state("deepslate[axis=x]").expect("valid text");
    assert_eq!(reg.value(x, PropertyKey::Axis), Some(0));
    assert_eq!(
      reg.parse_state("deepslate"),
      Ok(reg.default_state(BlockKind::Rock(RockKind::Deepslate)))
    );
  }

  #[test]
  fn by_name_returns_the_id_or_the_rejected_text() {
    let reg = registry();
    assert_eq!(
      reg.by_name("deepslate"),
      Ok(reg.id(BlockKind::Rock(RockKind::Deepslate)))
    );
    assert_eq!(
      reg.by_name("Deepslate"),
      Err(UnknownBlockName {
        name: "Deepslate".to_string(),
      })
    );
    assert_eq!(
      reg.by_name(""),
      Err(UnknownBlockName {
        name: String::new(),
      })
    );
  }

  #[test]
  fn value_is_none_only_when_the_block_lacks_the_key() {
    let reg = registry();
    let stone = reg.default_state(BlockKind::Rock(RockKind::Stone));
    assert_eq!(reg.value(stone, PropertyKey::Axis), None);
    let id = reg.block_of(stone);
    assert_eq!(reg.def(id).property_index(PropertyKey::Axis), None);
    let slab = reg.default_state(BlockKind::RockSlab(RockKind::Stone));
    let def = reg.def(reg.block_of(slab));
    assert!(def.property_index(PropertyKey::SlabType).is_some());
  }

  #[test]
  fn parse_state_rejects_a_value_outside_the_block_range() {
    const AGE_3: &[BlockRow] = &[BlockRow {
      kind: BlockKind::Crop(CropKind::Beetroots),
      name: "beetroots",
      display_name: "Beetroots",
      hardness: 0.0,
      resistance: 0.0,
      model: BlockModel::Crop,
      properties: PropertySpec::AGE_3,
      item_stack: None,
      loot: BlockLoot::Nothing,
      ..BlockRow::PLANT
    }];
    let reg = BlockRegistry::build(&[&[AIR], AGE_3]);
    assert_eq!(
      reg.parse_state("beetroots[age=5]"),
      Err(StateParseError::OutOfRange {
        block: "beetroots",
        key: PropertyKey::Age,
        value: 5,
        min: 0,
        max: 3,
      })
    );
  }

  #[test]
  #[should_panic(expected = "first block must be Air")]
  fn air_must_come_first() {
    BlockRegistry::build(&[STONE_AND_ROCK, &[AIR]]);
  }

  #[test]
  #[should_panic(expected = "registered twice")]
  fn a_kind_cannot_have_two_rows() {
    BlockRegistry::build(&[&[AIR], STONE_AND_ROCK, STONE_AND_ROCK]);
  }

  #[test]
  #[should_panic(expected = "not a v1 combination")]
  fn spec_4_4_2_calcite_has_no_stairs() {
    let row = BlockRow {
      kind: BlockKind::RockStairs(RockKind::Calcite),
      name: "calcite_stairs",
      ..SHAPED[0].clone()
    };
    BlockRegistry::build(&[&[AIR], &[row]]);
  }

  #[test]
  #[should_panic(expected = "model needs")]
  fn a_model_key_cannot_be_missing() {
    let row = BlockRow {
      properties: PropertySpec::AXIS,
      ..SHAPED[0].clone()
    };
    BlockRegistry::build(&[&[AIR], &[row]]);
  }

  #[test]
  #[should_panic(expected = "appears twice")]
  fn a_property_cannot_repeat() {
    const TWICE: &[PropertySpec] = &[
      PropertySpec::new(PropertyKey::Axis, 0, 2, 1),
      PropertySpec::new(PropertyKey::Axis, 0, 2, 1),
    ];
    let row = BlockRow {
      properties: TWICE,
      ..STONE_AND_ROCK[0].clone()
    };
    BlockRegistry::build(&[&[AIR], &[row]]);
  }

  #[test]
  #[should_panic(expected = "exceeds 65,536 states")]
  fn spec_4_1_state_space_is_capped_at_u16() {
    const HUGE: &[PropertySpec] = &[
      PropertySpec::new(PropertyKey::Age, 0, 25, 0),
      PropertySpec::new(PropertyKey::Level, 0, 15, 0),
      PropertySpec::new(PropertyKey::Moisture, 0, 7, 0),
      PropertySpec::new(PropertyKey::Distance, 1, 7, 1),
      PropertySpec::new(PropertyKey::Layers, 1, 8, 1),
    ];
    let row = BlockRow {
      properties: HUGE,
      ..STONE_AND_ROCK[0].clone()
    };
    BlockRegistry::build(&[&[AIR], &[row]]);
  }

  #[test]
  #[should_panic(expected = "outside 0..=2")]
  fn with_value_rejects_out_of_range_values() {
    let reg = registry();
    let s = reg.default_state(BlockKind::Rock(RockKind::Deepslate));
    reg.with_value(s, PropertyKey::Axis, 3);
  }

  #[test]
  #[should_panic(expected = "has no property")]
  fn with_value_rejects_missing_keys() {
    let reg = registry();
    let s = reg.default_state(BlockKind::Rock(RockKind::Stone));
    reg.with_value(s, PropertyKey::Axis, 0);
  }
}
