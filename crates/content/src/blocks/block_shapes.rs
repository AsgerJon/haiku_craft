//! Block shapes: the collision and outline boxes of each state.
//!
//! Free functions serving `BlockRegistry` (architecture R34). Boxes
//! are `[x0, y0, z0, x1, y1, z1]` in sixteenths of a block (Spec 4.3
//! (L1551)); the registry converts them to `Aabb` values.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockModel, ChestType, CollisionRule, Half, PropertyKey, PropertySpec,
  SlabType, StairsShape, WallSide,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A full block is 16 pixels on each side (L1551).
const FULL: u8 = 16;

/// The middle of a block, where slabs and stair quarters split (L1552).
const HALF: u8 = 8;

/// A cell-filling box.
const FULL_BOX: [u8; 6] = [0, 0, 0, FULL, FULL, FULL];

/// Fence and pane post: 4 wide, from 6 to 10 (L1557).
const POST: (u8, u8) = (6, 10);

/// Fence and pane arms: 2 wide, from 7 to 9 (L1557).
const ARM: (u8, u8) = (7, 9);

/// Collision height of fences, gates, and walls (L1555) (fences and
/// walls APPROX, crates/content/README.md).
const BARRIER_HEIGHT: u8 = 24;

/// Fence gate leaf: 4 thick, from 6 to 10 (L1555).
const GATE: (u8, u8) = (6, 10);

/// How far an in-wall gate is lowered (APPROX; (L1659) gives none).
const GATE_IN_WALL_DROP: u8 = 3;

/// Wall post: 8 wide, from 4 to 12 (L1556).
const WALL_POST: (u8, u8) = (4, 12);

/// Wall arms: 6 wide, from 5 to 11 (L1556).
const WALL_ARM: (u8, u8) = (5, 11);

/// Height of a low wall arm (L1556).
const WALL_LOW: u8 = 11;

/// Carpet height (L1558).
const CARPET: u8 = 1;

/// Height of one snow layer (L1559).
const SNOW_LAYER: u8 = 2;

/// Farmland and Dirt Path height (L1560).
const FARMLAND: u8 = 15;

/// Cactus footprint: 14 wide, from 1 to 15 (L1561).
const CACTUS: (u8, u8) = (1, 15);

/// Cactus collision height (L1561).
const CACTUS_COLLISION: u8 = 15;

/// Chest footprint: 14 by 14, from 1 to 15 (L1563).
const CHEST: (u8, u8) = (1, 15);

/// Chest height (L1563).
const CHEST_HEIGHT: u8 = 14;

/// Bed height, legs included (L1564).
const BED_HEIGHT: u8 = 9;

/// Ladder thickness against its wall (L1564).
const LADDER: u8 = 3;

/// Lantern body: 6 wide, 7 high (L1564).
const LANTERN_BODY: (u8, u8, u8) = (5, 11, 7);

/// Lantern lid: 4 wide, 2 high (L1564).
const LANTERN_LID: (u8, u8, u8) = (6, 10, 2);

/// How far a hanging lantern sits above a standing one (APPROX).
const LANTERN_HANG: u8 = 1;

/// Torch stem: 2 wide (L1564); its height 10 is APPROX.
const TORCH: (u8, u8, u8) = (7, 9, 10);

/// Wall torch: from 3 to 13 high, 5 deep from the wall (APPROX).
const WALL_TORCH: (u8, u8, u8) = (3, 13, 5);

/// Plant outline: 12 wide (L1565); its height 12 is APPROX.
const PLANT: (u8, u8, u8) = (2, 14, 12);

/// Stem outline: 2 wide (APPROX).
const STEM: (u8, u8) = (7, 9);

/// Chain and lightning rod cross-section: 4 wide, from 6 to 10. APPROX:
/// L1557 gives chains 3 by 3, which needs half pixels, and L1718 gives
/// the rod no shape.
const ROD: (u8, u8) = (6, 10);

/// Vine panel thickness against each covered face (APPROX).
const VINE: u8 = 1;

/// Lily pad: 14 wide, from 1 to 15 (L1561); 1.5 high, rounded down to
/// whole pixels (APPROX).
const LILY_PAD: (u8, u8, u8) = (1, 15, 1);

/// Cocoa pod at age 0: 4 wide and 5 high, growing by 2 in each per age,
/// with its top at 12 (APPROX; L1687 gives no sizes).
const COCOA: (u8, u8, u8) = (4, 5, 12);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The (collision, outline) boxes of one state.
///
/// `props` is the block's schema and `values` the state's values in
/// schema order.
///
/// # Panics
///
/// When the schema lacks a key the model reads, or a `Height` rule is
/// 0 or above 24.
pub(crate) fn state_shapes(
  model: BlockModel,
  rule: CollisionRule,
  props: &[PropertySpec],
  values: &[u8],
) -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
  let (collision, outline) = model_shapes(model, props, values);
  let collision = match rule {
    CollisionRule::Model => collision,
    CollisionRule::Empty => Vec::new(),
    CollisionRule::Height(h) => {
      assert!(
        h > 0 && h <= BARRIER_HEIGHT,
        "collision height {h} is outside 1..=24"
      );
      vec![[0, 0, 0, FULL, h, FULL]]
    }
  };
  (collision, outline)
}

/// The model's own (collision, outline) boxes.
fn model_shapes(
  model: BlockModel,
  props: &[PropertySpec],
  values: &[u8],
) -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
  let get = |key: PropertyKey| -> u8 { value(props, values, key) };
  match model {
    BlockModel::Invisible | BlockModel::Fluid | BlockModel::Fire => {
      (Vec::new(), Vec::new())
    }
    BlockModel::Cube | BlockModel::Column => same(vec![FULL_BOX]),
    BlockModel::Cross => {
      let (lo, hi, h) = PLANT;
      (Vec::new(), vec![[lo, 0, lo, hi, h, hi]])
    }
    BlockModel::Crop => {
      let h = growth_height(props, values);
      (Vec::new(), vec![[0, 0, 0, FULL, h, FULL]])
    }
    BlockModel::Stem => {
      let h = growth_height(props, values);
      (Vec::new(), vec![[STEM.0, 0, STEM.0, STEM.1, h, STEM.1]])
    }
    BlockModel::Slab => {
      same(slab(SlabType::from_index(get(PropertyKey::SlabType))))
    }
    BlockModel::Stairs => same(stairs(
      get(PropertyKey::HorizontalFacing),
      Half::from_index(get(PropertyKey::Half)),
      StairsShape::from_index(get(PropertyKey::StairsShape)),
    )),
    BlockModel::Fence | BlockModel::Pane => {
      let sides = [
        get(PropertyKey::North) == 1,
        get(PropertyKey::East) == 1,
        get(PropertyKey::South) == 1,
        get(PropertyKey::West) == 1,
      ];
      let outline = connected(sides, FULL);
      if model == BlockModel::Fence {
        (connected(sides, BARRIER_HEIGHT), outline)
      } else {
        (outline.clone(), outline)
      }
    }
    BlockModel::FenceGate => {
      let facing = get(PropertyKey::HorizontalFacing);
      let top = if get(PropertyKey::InWall) == 1 {
        FULL - GATE_IN_WALL_DROP
      } else {
        FULL
      };
      let outline = vec![gate_leaf(facing, top)];
      let collision = if get(PropertyKey::Open) == 1 {
        Vec::new()
      } else {
        vec![gate_leaf(facing, BARRIER_HEIGHT)]
      };
      (collision, outline)
    }
    BlockModel::Wall => {
      let sides = [
        WallSide::from_index(get(PropertyKey::WallNorth)),
        WallSide::from_index(get(PropertyKey::WallEast)),
        WallSide::from_index(get(PropertyKey::WallSouth)),
        WallSide::from_index(get(PropertyKey::WallWest)),
      ];
      let up = get(PropertyKey::Up) == 1;
      (wall(up, sides, Some(BARRIER_HEIGHT)), wall(up, sides, None))
    }
    BlockModel::Carpet => same(vec![[0, 0, 0, FULL, CARPET, FULL]]),
    BlockModel::SnowLayer => {
      let layers = get(PropertyKey::Layers);
      let outline = vec![[0, 0, 0, FULL, layers * SNOW_LAYER, FULL]];
      let below = (layers - 1) * SNOW_LAYER;
      let collision = if below == 0 {
        Vec::new()
      } else {
        vec![[0, 0, 0, FULL, below, FULL]]
      };
      (collision, outline)
    }
    BlockModel::Torch => {
      let (lo, hi, h) = TORCH;
      (Vec::new(), vec![[lo, 0, lo, hi, h, hi]])
    }
    BlockModel::WallTorch => {
      let wall_side = opposite(get(PropertyKey::HorizontalFacing));
      let (y0, y1, depth) = WALL_TORCH;
      let b = against(wall_side, depth, TORCH.0, TORCH.1, y0, y1);
      (Vec::new(), vec![b])
    }
    BlockModel::Ladder => {
      let wall_side = opposite(get(PropertyKey::HorizontalFacing));
      same(vec![against(wall_side, LADDER, 0, FULL, 0, FULL)])
    }
    BlockModel::Bed => same(vec![[0, 0, 0, FULL, BED_HEIGHT, FULL]]),
    BlockModel::Chest => same(vec![chest(
      get(PropertyKey::HorizontalFacing),
      ChestType::from_index(get(PropertyKey::ChestType)),
    )]),
    BlockModel::Cactus => {
      let (lo, hi) = CACTUS;
      (
        vec![[lo, 0, lo, hi, CACTUS_COLLISION, hi]],
        vec![[lo, 0, lo, hi, FULL, hi]],
      )
    }
    BlockModel::Lantern => same(lantern(get(PropertyKey::Hanging) == 1)),
    BlockModel::Farmland => same(vec![[0, 0, 0, FULL, FARMLAND, FULL]]),
    BlockModel::Chain => same(vec![rod(get(PropertyKey::Axis))]),
    BlockModel::Rod => {
      same(vec![rod(facing_axis(get(PropertyKey::Facing)))])
    }
    BlockModel::Vine => {
      let faces = [
        get(PropertyKey::Up) == 1,
        get(PropertyKey::North) == 1,
        get(PropertyKey::East) == 1,
        get(PropertyKey::South) == 1,
        get(PropertyKey::West) == 1,
      ];
      (Vec::new(), vine(faces))
    }
    BlockModel::LilyPad => {
      let (lo, hi, h) = LILY_PAD;
      same(vec![[lo, 0, lo, hi, h, hi]])
    }
    BlockModel::Cocoa => same(vec![cocoa(
      get(PropertyKey::HorizontalFacing),
      get(PropertyKey::Age),
    )]),
  }
}

/// The same boxes for collision and outline.
fn same(boxes: Vec<[u8; 6]>) -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
  (boxes.clone(), boxes)
}

/// The value of `key` in a state.
///
/// # Panics
///
/// When the schema lacks `key`.
fn value(props: &[PropertySpec], values: &[u8], key: PropertyKey) -> u8 {
  let i = props
    .iter()
    .position(|p| p.key == key)
    .unwrap_or_else(|| panic!("the model reads {key:?}, which is absent"));
  values[i]
}

/// Outline height of a crop or stem: the age fraction of a block.
fn growth_height(props: &[PropertySpec], values: &[u8]) -> u8 {
  let i = props
    .iter()
    .position(|p| p.key == PropertyKey::Age)
    .expect("a growing model reads Age");
  let spec = props[i];
  let step = u16::from(values[i] - spec.min) + 1;
  let height = step * u16::from(FULL) / spec.count();
  u8::try_from(height).expect("a fraction of 16 fits a byte")
}

/// The side opposite horizontal facing `f` (N 0, E 1, S 2, W 3).
fn opposite(f: u8) -> u8 {
  (f + 2) % 4
}

/// A box of `depth` against horizontal side `side`, spanning
/// `lat0..lat1` along the wall and `y0..y1` vertically.
fn against(
  side: u8,
  depth: u8,
  lat0: u8,
  lat1: u8,
  y0: u8,
  y1: u8,
) -> [u8; 6] {
  match side {
    0 => [lat0, y0, 0, lat1, y1, depth],
    1 => [FULL - depth, y0, lat0, FULL, y1, lat1],
    2 => [lat0, y0, FULL - depth, lat1, y1, FULL],
    3 => [0, y0, lat0, depth, y1, lat1],
    _ => panic!("horizontal side {side} is outside 0..=3"),
  }
}

/// Slab boxes (L1552).
fn slab(t: SlabType) -> Vec<[u8; 6]> {
  match t {
    SlabType::Bottom => vec![[0, 0, 0, FULL, HALF, FULL]],
    SlabType::Top => vec![[0, HALF, 0, FULL, FULL, FULL]],
    SlabType::Double => vec![FULL_BOX],
  }
}

/// Whether quadrant `(xq, zq)` lies on horizontal side `side`.
///
/// `xq` 0 is the west half, `zq` 0 the north half.
fn on_side(side: u8, xq: u8, zq: u8) -> bool {
  match side {
    0 => zq == 0,
    1 => xq == 1,
    2 => zq == 1,
    _ => xq == 0,
  }
}

/// Stairs boxes (L1553): a half slab plus quarters on the other half.
///
/// The step rises on the facing side. "Left" is the facing turned
/// counter-clockwise seen from above (North's left is West); inner
/// corners add the back quarter on that side, outer corners keep only
/// the front quarter on it (our convention, recorded in the README).
fn stairs(facing: u8, half: Half, shape: StairsShape) -> Vec<[u8; 6]> {
  let (base, step) = match half {
    Half::Bottom => ((0, HALF), (HALF, FULL)),
    Half::Top => ((HALF, FULL), (0, HALF)),
  };
  let left = (facing + 3) % 4;
  let right = (facing + 1) % 4;
  let back = opposite(facing);
  let mut boxes = vec![[0, base.0, 0, FULL, base.1, FULL]];
  let wanted = |xq: u8, zq: u8| -> bool {
    let front = on_side(facing, xq, zq);
    match shape {
      StairsShape::Straight => front,
      StairsShape::OuterLeft => front && on_side(left, xq, zq),
      StairsShape::OuterRight => front && on_side(right, xq, zq),
      StairsShape::InnerLeft => {
        front || (on_side(back, xq, zq) && on_side(left, xq, zq))
      }
      StairsShape::InnerRight => {
        front || (on_side(back, xq, zq) && on_side(right, xq, zq))
      }
    }
  };
  let mut quarters = Vec::new();
  for xq in 0..2 {
    for zq in 0..2 {
      if wanted(xq, zq) {
        quarters.push((xq, zq));
      }
    }
  }
  let front_pair = quarters
    .iter()
    .filter(|(xq, zq)| on_side(facing, *xq, *zq))
    .count()
    == 2;
  if front_pair {
    boxes.push(against(facing, HALF, 0, FULL, step.0, step.1));
  }
  for (xq, zq) in quarters {
    if front_pair && on_side(facing, xq, zq) {
      continue;
    }
    let (x0, z0) = (xq * HALF, zq * HALF);
    boxes.push([x0, step.0, z0, x0 + HALF, step.1, z0 + HALF]);
  }
  boxes
}

/// A fence or pane: post and the connected arms, `height` high.
fn connected(sides: [bool; 4], height: u8) -> Vec<[u8; 6]> {
  let mut boxes = vec![[POST.0, 0, POST.0, POST.1, height, POST.1]];
  for (side, on) in sides.into_iter().enumerate() {
    if on {
      boxes.push(arm(side as u8, ARM, POST, height));
    }
  }
  boxes
}

/// An arm from side `side` to the inner edge of `inner`, `lat` wide.
fn arm(side: u8, lat: (u8, u8), inner: (u8, u8), height: u8) -> [u8; 6] {
  match side {
    0 => [lat.0, 0, 0, lat.1, height, inner.0],
    1 => [inner.1, 0, lat.0, FULL, height, lat.1],
    2 => [lat.0, 0, inner.1, lat.1, height, FULL],
    3 => [0, 0, lat.0, inner.0, height, lat.1],
    _ => panic!("horizontal side {side} is outside 0..=3"),
  }
}

/// A fence gate leaf across the facing axis, `top` high (L1555).
///
/// North and South gates (0, 2) span X; East and West ones span Z.
fn gate_leaf(facing: u8, top: u8) -> [u8; 6] {
  if matches!(facing, 0 | 2) {
    [0, 0, GATE.0, FULL, top, GATE.1]
  } else {
    [GATE.0, 0, 0, GATE.1, top, FULL]
  }
}

/// Wall boxes (L1556); `collision` replaces every height when set.
fn wall(
  up: bool,
  sides: [WallSide; 4],
  collision: Option<u8>,
) -> Vec<[u8; 6]> {
  let height = |visible: u8| -> u8 {
    match collision {
      Some(h) => h,
      None => visible,
    }
  };
  let mut boxes = Vec::new();
  if up {
    let h = height(FULL);
    boxes.push([WALL_POST.0, 0, WALL_POST.0, WALL_POST.1, h, WALL_POST.1]);
  }
  for (side, s) in sides.into_iter().enumerate() {
    let visible = match s {
      WallSide::None => continue,
      WallSide::Low => WALL_LOW,
      WallSide::Tall => FULL,
    };
    boxes.push(arm(side as u8, WALL_ARM, (HALF, HALF), height(visible)));
  }
  boxes
}

/// A chest box; a double chest half reaches its partner's side.
///
/// A Left half's partner lies clockwise of its facing, a Right half's
/// counter-clockwise (our convention, recorded in the README).
fn chest(facing: u8, t: ChestType) -> [u8; 6] {
  let mut b = [CHEST.0, 0, CHEST.0, CHEST.1, CHEST_HEIGHT, CHEST.1];
  let partner = match t {
    ChestType::Single => return b,
    ChestType::Left => (facing + 1) % 4,
    ChestType::Right => (facing + 3) % 4,
  };
  match partner {
    0 => b[2] = 0,
    1 => b[3] = FULL,
    2 => b[5] = FULL,
    _ => b[0] = 0,
  }
  b
}

/// The axis of six-way facing `f`, in `Direction::index` order (down
/// and up are Y, north and south Z, west and east X).
fn facing_axis(f: u8) -> u8 {
  match f / 2 {
    0 => 1,
    1 => 2,
    2 => 0,
    _ => panic!("facing {f} is outside 0..=5"),
  }
}

/// A rod along an axis: `Axis::index` 0 is X, 1 is Y, 2 is Z.
fn rod(axis: u8) -> [u8; 6] {
  let (lo, hi) = ROD;
  match axis {
    0 => [0, lo, lo, FULL, hi, hi],
    1 => [lo, 0, lo, hi, FULL, hi],
    2 => [lo, lo, 0, hi, hi, FULL],
    _ => panic!("axis {axis} is outside 0..=2"),
  }
}

/// Vine panels: `faces` is up, north, east, south, west.
fn vine(faces: [bool; 5]) -> Vec<[u8; 6]> {
  let panels = [
    [0, FULL - VINE, 0, FULL, FULL, FULL],
    [0, 0, 0, FULL, FULL, VINE],
    [FULL - VINE, 0, 0, FULL, FULL, FULL],
    [0, 0, FULL - VINE, FULL, FULL, FULL],
    [0, 0, 0, VINE, FULL, FULL],
  ];
  faces
    .into_iter()
    .zip(panels)
    .filter(|&(on, _)| on)
    .map(|(_, b)| b)
    .collect()
}

/// A cocoa pod against horizontal side `log` (the side its log is on).
fn cocoa(log: u8, age: u8) -> [u8; 6] {
  let (width, height, top) = COCOA;
  let w = width + 2 * age;
  let h = height + 2 * age;
  let lat0 = HALF - w / 2;
  against(log, w, lat0, lat0 + w, top - h, top)
}

/// Lantern body and lid (L1564).
fn lantern(hanging: bool) -> Vec<[u8; 6]> {
  let y = if hanging { LANTERN_HANG } else { 0 };
  let (b0, b1, bh) = LANTERN_BODY;
  let (l0, l1, lh) = LANTERN_LID;
  vec![
    [b0, y, b0, b1, y + bh, b1],
    [l0, y + bh, l0, l1, y + bh + lh, l1],
  ]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_3_bottom_slab_is_8_high() {
    assert_eq!(slab(SlabType::Bottom), vec![[0, 0, 0, 16, 8, 16]]);
  }

  #[test]
  fn spec_4_3_straight_stairs_add_one_half_box() {
    let b = stairs(0, Half::Bottom, StairsShape::Straight);
    assert_eq!(b, vec![[0, 0, 0, 16, 8, 16], [0, 8, 0, 16, 16, 8]]);
  }

  #[test]
  fn spec_4_3_corner_stairs_add_or_remove_a_quarter() {
    let outer = stairs(0, Half::Bottom, StairsShape::OuterLeft);
    assert_eq!(outer, vec![[0, 0, 0, 16, 8, 16], [0, 8, 0, 8, 16, 8]]);
    let inner = stairs(0, Half::Top, StairsShape::InnerLeft);
    assert_eq!(inner.len(), 3);
    assert_eq!(inner[0], [0, 8, 0, 16, 16, 16]);
  }

  #[test]
  fn spec_4_3_one_snow_layer_has_no_collision() {
    let props = [PropertySpec::new(PropertyKey::Layers, 1, 8, 1)];
    let (c, o) = model_shapes(BlockModel::SnowLayer, &props, &[1]);
    assert!(c.is_empty());
    assert_eq!(o, vec![[0, 0, 0, 16, 2, 16]]);
  }

  #[test]
  fn spec_4_3_chains_and_rods_follow_their_axis() {
    assert_eq!(rod(1), [6, 0, 6, 10, 16, 10]);
    let props = [PropertySpec::new(PropertyKey::Facing, 0, 5, 1)];
    let (c, o) = model_shapes(BlockModel::Rod, &props, &[5]);
    assert_eq!(o, vec![rod(0)]);
    assert_eq!(c, o);
    let (_, up) = model_shapes(BlockModel::Rod, &props, &[1]);
    assert_eq!(up, vec![rod(1)]);
    let (_, north) = model_shapes(BlockModel::Rod, &props, &[2]);
    assert_eq!(north, vec![rod(2)]);
  }

  #[test]
  fn spec_4_3_vines_have_no_collision() {
    let props = [
      PropertySpec::flag(PropertyKey::Up, false),
      PropertySpec::flag(PropertyKey::North, false),
      PropertySpec::flag(PropertyKey::East, false),
      PropertySpec::flag(PropertyKey::South, false),
      PropertySpec::flag(PropertyKey::West, false),
    ];
    let (c, o) = model_shapes(BlockModel::Vine, &props, &[0, 1, 0, 0, 1]);
    assert!(c.is_empty());
    assert_eq!(o, vec![[0, 0, 0, 16, 16, 1], [0, 0, 0, 1, 16, 16]]);
  }

  #[test]
  fn spec_4_3_lily_pad_is_14_wide() {
    let (c, o) = model_shapes(BlockModel::LilyPad, &[], &[]);
    assert_eq!(o, vec![[1, 0, 1, 15, 1, 15]]);
    assert_eq!(c, o);
  }

  #[test]
  fn cocoa_pods_grow_against_their_log() {
    assert_eq!(cocoa(0, 0), [6, 7, 0, 10, 12, 4]);
    assert_eq!(cocoa(2, 2), [4, 3, 8, 12, 12, 16]);
  }

  #[test]
  fn spec_4_3_height_rule_replaces_collision_only() {
    let (c, o) =
      state_shapes(BlockModel::Cube, CollisionRule::Height(14), &[], &[]);
    assert_eq!(c, vec![[0, 0, 0, 16, 14, 16]]);
    assert_eq!(o, vec![FULL_BOX]);
  }
}
