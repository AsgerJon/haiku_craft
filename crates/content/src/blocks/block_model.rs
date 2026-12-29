//! BlockModel: the geometry family of a block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PropertyKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Keys of a slab (L1598).
const SLAB_KEYS: [PropertyKey; 2] =
  [PropertyKey::SlabType, PropertyKey::Waterlogged];

/// Keys of stairs (L1597).
const STAIRS_KEYS: [PropertyKey; 4] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::Half,
  PropertyKey::StairsShape,
  PropertyKey::Waterlogged,
];

/// Keys of a fence or pane: four connections (L1557).
const CONNECTED_KEYS: [PropertyKey; 5] = [
  PropertyKey::North,
  PropertyKey::East,
  PropertyKey::South,
  PropertyKey::West,
  PropertyKey::Waterlogged,
];

/// Keys of the shape of a fence gate (L1659). Its powered state is no shape
/// input (R625).
const GATE_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::Open,
  PropertyKey::InWall,
];

/// Keys of a wall (L1600).
const WALL_KEYS: [PropertyKey; 6] = [
  PropertyKey::Up,
  PropertyKey::WallNorth,
  PropertyKey::WallEast,
  PropertyKey::WallSouth,
  PropertyKey::WallWest,
  PropertyKey::Waterlogged,
];

/// Keys of a bed (L1530).
const BED_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::BedPart,
  PropertyKey::Occupied,
];

/// Keys of a chest (L1741).
const CHEST_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::ChestType,
  PropertyKey::Waterlogged,
];

/// Keys of a ladder: wall side and water (L1512).
const LADDER_KEYS: [PropertyKey; 2] =
  [PropertyKey::HorizontalFacing, PropertyKey::Waterlogged];

/// Keys of scaffolding: water only (L1512). Its distance and bottom
/// states are not built (R230).
const SCAFFOLDING_KEYS: [PropertyKey; 1] = [PropertyKey::Waterlogged];

/// Keys of a lantern (L1564).
const LANTERN_KEYS: [PropertyKey; 2] =
  [PropertyKey::Hanging, PropertyKey::Waterlogged];

/// Keys of a vine: the faces it covers (L1687)(L1518).
const VINE_KEYS: [PropertyKey; 5] = [
  PropertyKey::Up,
  PropertyKey::North,
  PropertyKey::East,
  PropertyKey::South,
  PropertyKey::West,
];

/// Keys of a sculk vein: the faces it covers, the floor among them (L6081;
/// R680).
const MULTIFACE_KEYS: [PropertyKey; 6] = [
  PropertyKey::Up,
  PropertyKey::North,
  PropertyKey::East,
  PropertyKey::South,
  PropertyKey::West,
  PropertyKey::Down,
];

/// Keys of a cocoa pod: the side its log is on, and its age (L1687).
const COCOA_KEYS: [PropertyKey; 2] =
  [PropertyKey::HorizontalFacing, PropertyKey::Age];

/// Keys of a pointed dripstone or sulfur spike: its thickness and its
/// vertical direction (L1589, R250).
const SPELEOTHEM_KEYS: [PropertyKey; 2] = [
  PropertyKey::SpeleothemThickness,
  PropertyKey::VerticalDirection,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a block's shapes and mesh are built from its state (Spec 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockModel {
  /// Not drawn and without boxes (air).
  Invisible,
  /// A full cube.
  Cube,
  /// A full cube with an axis (logs).
  Column,
  /// Crossed planes without collision (plants, saplings) (L1565).
  Cross,
  /// Crossed planes that hang from the block above, across the whole
  /// width and the lower half of the top (R224, APPROX shape).
  HangingPlant,
  /// Crossed planes that hang from the block above, narrow, as a spore
  /// blossom (R224, APPROX shape).
  HangingBlossom,
  /// Crossed planes of an amethyst cluster standing on the block below
  /// (R224, APPROX shape).
  CrystalCluster,
  /// Crossed planes of a large amethyst bud (R224, APPROX shape).
  CrystalLarge,
  /// Crossed planes of a medium amethyst bud (R224, APPROX shape).
  CrystalMedium,
  /// Crossed planes of a small amethyst bud (R224, APPROX shape).
  CrystalSmall,
  /// A crop whose outline grows with `Age` (L1565).
  Crop,
  /// A slab (L1552).
  Slab,
  /// Stairs (L1553).
  Stairs,
  /// A fence: post and arms, tall collision (L1557).
  Fence,
  /// A fence gate (L1555).
  FenceGate,
  /// A wall (L1556).
  Wall,
  /// A pane or bars (L1557).
  Pane,
  /// A carpet, 1 high (L1558).
  Carpet,
  /// Snow layers (L1559).
  SnowLayer,
  /// A fluid surface without boxes (Spec 5.2.1).
  Fluid,
  /// A standing torch (L1564).
  Torch,
  /// A torch on a wall (L1564).
  WallTorch,
  /// A ladder against a wall (L1564).
  Ladder,
  /// Scaffolding: a thin top plate and four corner posts, with the plate
  /// as its collision (L1751; the sizes are APPROX, R230).
  Scaffolding,
  /// A bed half, 9 high (L1564).
  Bed,
  /// A chest, 14 high (L1563).
  Chest,
  /// A cactus (L1561).
  Cactus,
  /// A lantern (L1564).
  Lantern,
  /// Fire, without boxes (Spec 5.5.1).
  Fire,
  /// Farmland and Dirt Path, 15 high (L1560).
  Farmland,
  /// A crop stem whose outline grows with `Age` (L1689).
  Stem,
  /// A chain: a thin rod along its `Axis` (L1557).
  Chain,
  /// A lightning rod: a thin rod along its `Facing` (L1718).
  Rod,
  /// A vine: thin panels on the faces it covers, no collision (L1687).
  Vine,
  /// A sculk vein: the panels of a vine, and one on the floor of its cell
  /// too, no collision (L6081; R680, APPROX: the spec gives no size).
  Multiface,
  /// Crossed planes of a standing twisting vine or a big dripleaf stem: a
  /// 12 wide cross from the floor to the top of its cell (R251, R252,
  /// APPROX shape: the spec gives no size). Its collision is none.
  Strand,
  /// A lily pad: 14 wide and flat, on water (L1561).
  LilyPad,
  /// One to four sea pickles: a 4 wide box each, in a cluster whose
  /// footprint grows with the count (L1561 widths; the layout is APPROX,
  /// R238). Its collision is none.
  SeaPickle,
  /// One to four turtle eggs: a 6 wide box each, in a cluster 14 wide from
  /// two eggs up (L1561 widths; the layout is APPROX, R238). Its collision
  /// is none.
  TurtleEgg,
  /// Frogspawn: a flat box on the water surface (APPROX, R238: the spec
  /// gives no size). Its collision is none.
  Frogspawn,
  /// A cocoa pod on the side of a log, larger with `Age` (L1687).
  Cocoa,
  /// A sculk sensor: a low box across the floor of its cell, 2 high
  /// (R228, APPROX: the spec gives no size). Used by both sensors.
  SculkSensor,
  /// A composter: four walls 2 thick and 16 high around an open interior
  /// (R231, APPROX: the spec gives no shape). Its level is not drawn.
  Composter,
  /// One to four candles: a 2 by 6 by 2 box each, at fixed offsets in the
  /// cell (L1561 sizes; the layout is APPROX, R235). Its collision is none.
  Candle,
  /// A shulker box: a base over the half of its cell that its `Facing`
  /// points away from, with its lid drawn apart from the mesh (R681). Its
  /// collision and its outline are the whole cell.
  ShulkerBox,
  /// A cake: a box 14 by 14 and 8 high, shrunk on its +X side by 2 pixels
  /// per bite (L1564 sizes; the bite width is APPROX, R239). Its outline
  /// and collision are the same box.
  Cake,
  /// A Candle Cake: the cake box, 14 by 14 and 8 high (L1564), with one
  /// candle of the candle size (L1561) centred on its top (APPROX, R260:
  /// the spec gives no layout). Its collision is the cake box, since a
  /// candle has none; its outline is both boxes.
  CandleCake,
  /// A flower pot: a small box in the middle of its cell (APPROX, R239: the
  /// spec gives only "small box"). Its collision is the same box.
  FlowerPot,
  /// An anvil: a base, a column, and a top, turned by its `HorizontalFacing`
  /// (APPROX, R243: L1564 gives only "slim custom shapes", no sizes). Its
  /// collision is the same boxes.
  Anvil,
  /// An enchanting table: one box 12 high across its whole cell (L1564
  /// gives the height; the footprint is APPROX, R244). Its collision is
  /// the same box.
  EnchantingTable,
  /// A cauldron: four walls and a floor around an open top (APPROX, R245:
  /// L1564 gives only "slim custom shapes", so the sizes are ours). Its
  /// collision is the same boxes. Its level is not read (R245).
  Cauldron,
  /// A brewing stand: a base 14 wide and 2 high, and a rod 2 wide and 14
  /// high, both centred (L1564 sizes; the centring is APPROX, R245). Its
  /// collision is the same boxes.
  BrewingStand,
  /// A hopper: a bowl, a funnel, and a spout, turned by its `HopperFacing`
  /// (APPROX, R246: L1564 gives only "slim custom shapes", so the boxes are
  /// ours). Its collision is the same boxes.
  Hopper,
  /// A lectern: a base, a post, and a book rest, centred (APPROX, R246: the
  /// spec gives only "slim custom shapes"). Its collision is the same boxes.
  Lectern,
  /// A bell: one box centred in its cell (APPROX, R246: the spec gives no
  /// shape). Its collision is the same box.
  Bell,
  /// A Nether Portal: a pane 4 thick in the middle of its cell, across its
  /// `HorizontalAxis`, with no collision (Spec 1.3.2, 1.3.6 (L166), R249).
  NetherPortal,
  /// An End Portal: a flat surface 12 high with nothing under it and no
  /// sides, and with no collision. The spec gives no shape, so the height is
  /// ours (APPROX, R392, R662).
  EndPortal,
  /// A pointed dripstone or sulfur spike: four bands of 4 pixels stacked
  /// from its attached face, each narrower than the one below, turned by
  /// its `VerticalDirection` (APPROX, R250: L1564 gives only "slim custom
  /// shapes", so the insets are ours). Its collision is the same boxes.
  Pointed,
  /// A chorus plant's central post: a 4 wide box from the floor to the top
  /// of its cell, with no connected arms (APPROX, R252: L6081 names the
  /// multipart arms, but no connection rule is given). Its collision is
  /// none (L1565, APPROX).
  ChorusPost,
  /// A campfire: a low box across the whole cell, 7 high (APPROX, R253:
  /// L1564 names no campfire shape, so the height is ours). Its collision
  /// is the same box.
  Campfire,
  /// A decorated pot: a box 12 wide and 16 high, centred (APPROX, R253:
  /// the spec gives no pot shape, so the box is ours). Its collision is the
  /// same box.
  DecoratedPot,
  /// Redstone Wire (R300): a flat dot on the floor of its cell, with no
  /// collision. The connection lines are not drawn (gap, R300).
  RedstoneWire,
  /// Lever (R301, L1564): a base plate and a handle on the attach face,
  /// with no collision. The handle does not tilt for its state (gap,
  /// R301).
  Lever,
  /// Button (R301, L1564, L1663): a small box on the attach face, 4 deep
  /// when unpressed and 2 deep when pressed (L1564; the pressed depth is
  /// inferred, L1564), with no collision (APPROX, R301).
  Button,
  /// Pressure plate (R302, L1562, L1565): a flat box 14 by 14 across and
  /// 1 high on the floor of its cell, with no collision. Pressed it is 0.5
  /// high, which the whole-pixel shapes do not draw (gap, R302).
  PressurePlate,
  /// Weighted pressure plate (R302, L1562): the shape of the
  /// `PressurePlate`, which the spec says the weighted plates share. The
  /// pressed height is the same gap (R302).
  WeightedPressurePlate,
  /// Repeater or Comparator (R304): a flat slab across the whole cell, 2
  /// high (APPROX: the spec names no diode shape), with no collision
  /// (APPROX, as the other flat redstone parts). Its picture is the plain
  /// file, or the `_on` file while powered.
  Diode,
  /// Piston or Sticky Piston (R309): a full cube with a picture on each
  /// face, the front, the back, and the sides (`part_role_in`, APPROX).
  /// Its shape is the cube, extended or not (L2256).
  Piston,
  /// Piston Head (R309, L2265): a plate 4 thick on the front of its cell
  /// and a 4 by 4 pole back to the base, both with the head's facing
  /// (APPROX: the spec gives no head shape). Its plate is drawn with the
  /// picture of its type (`part_role_in`).
  PistonHead,
  /// Rail (R310, L1534, L1565): a flat picture on the floor of its cell,
  /// turned to its `RailShape` (a straight east-west rail is turned a
  /// quarter turn), with no collision. An ascending shape is drawn as a
  /// slope (APPROX, R310). The corner picture is not turned (gap, R310).
  Rail,
  /// Tripwire string (R311, L2217, L1565): a thin box along its axis, one
  /// wide across it, with no collision (APPROX, R311). Its picture is the
  /// pack's tripwire file on each face.
  Tripwire,
  /// Tripwire Hook (R311, L2218, L1565): a small box on its attach face,
  /// with no collision (APPROX, R311).
  TripwireHook,
  /// A wooden or iron door (R372, L1655): a panel 3 thick (L1554) that
  /// lies on the face behind its facing when closed and on its hinge side
  /// when open (APPROX, R372). Both halves draw the same panel. Its
  /// collision is the panel, as the outline is (L1554).
  Door,
  /// A wooden or iron trapdoor (R373, L1554, L1657): a panel 3 thick that
  /// lies flat on the floor of its cell when closed (the bottom half) or on
  /// its ceiling (the top half), and stands against its facing side when
  /// open. Its collision is the panel, as the outline is (L1554).
  Trapdoor,
  /// A standing sign (R374, L1667): a board on a post in the middle of its
  /// cell. The board is turned by quarter turns of its `Rotation`, so the
  /// other twelve steps are a gap (R374). Its size is APPROX (L1667 gives
  /// none). Its collision is none (L1667).
  StandingSign,
  /// A wall sign (R374, L1667): a board 2 thick against the wall behind its
  /// `HorizontalFacing` (APPROX, R374: the spec gives no size). Its
  /// collision is none (L1667).
  WallSign,
  /// A ceiling hanging sign (R374, L1667): a board hung below the top of
  /// its cell (APPROX, R374). Its chains are not drawn (gap, R374), so
  /// `Attached` does not change its shape. Its collision is none (L1667).
  HangingSign,
  /// A wall hanging sign (R374, L1667): a board 2 thick against the wall
  /// behind its `HorizontalFacing`, hung lower than a wall sign (APPROX,
  /// R374). Its collision is none (L1667).
  WallHangingSign,
  /// A standing banner (R375, L1520, L1710): a board on a post, turned by
  /// the quarter turns of its `Rotation`, as the standing sign's is (R375).
  /// Its size is APPROX (L1710 gives none). Its collision is none (APPROX).
  StandingBanner,
  /// A wall banner (R375, L1710): a board against the wall behind its
  /// `HorizontalFacing` (APPROX, R375: the spec gives no size). Its
  /// collision is none (APPROX).
  WallBanner,
  /// A coral plant, live or dead (L1753; R376): a cluster of three small
  /// boxes on a solid top. Its layout and heights are APPROX (R376: the
  /// spec gives no size). Its collision is none.
  CoralPlant,
  /// A coral fan on a solid top (L1753; R376): two crossed plates. Its
  /// size is APPROX (R376). Its collision is none.
  CoralFan,
  /// A coral wall fan (L1753; R376): a plate against the wall behind its
  /// `HorizontalFacing` (APPROX, R376). Its collision is none.
  CoralWallFan,
  /// A pedestal (stronghold spec 4, 6.1; R528): a base, a shaft, and a top
  /// plate whose top is the full height of the cell, so an item can float
  /// above it. The sizes are APPROX (the spec gives no shape). Its
  /// collision is the same boxes.
  Pedestal,
  /// A brazier (stronghold spec 14.1; R528): a foot, a stem, and a bowl
  /// with a low wall, centred in its cell. The sizes are APPROX (the spec
  /// gives no shape). Its collision is the same boxes.
  Brazier,
  /// A wing mount (end ship design 7.1; R600): a plate and a peg on the
  /// wall behind its `HorizontalFacing`. The sizes are APPROX. Its
  /// collision is none.
  WingMount,
  /// A helm (end ship design 7.1; R600): a foot and a post, and before the
  /// post, on the side of its `HorizontalFacing`, a wheel of four bars and
  /// four spokes, 14 pixels across. The sizes are APPROX. Its collision is
  /// the foot and the post.
  Helm,
  /// A cell of a wing gate (R632): shut a pane 4 thick in the middle of the
  /// wall, along its `HorizontalAxis`, and nothing at all while it is
  /// `Open`. The sizes are APPROX. The gate itself is drawn apart from the
  /// mesh, as one piece.
  WingGate,
  /// A cell of a tally gate (R695): shut a pane 8 thick in the middle of the
  /// wall, which runs across its `HorizontalFacing`, and nothing at all
  /// while it is `Open`. The sizes are APPROX. No cell of it is in the mesh:
  /// the session lists the gates that a frame draws
  /// (`haiku_core::TallySight`).
  TallyGate,
  /// An End Portal Frame: one box 13 high across its whole cell, and with
  /// its `Eye` in, the eye as a box 8 wide and 3 high in the middle of its
  /// top (APPROX, R662: the spec gives no sizes; these are what the pictures
  /// of the resource packs leave room for). Its collision is the same boxes.
  EndPortalFrame,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockModel {
  /// The keys every block of this model must declare.
  ///
  /// The registry panics when a row omits one, since the shapes read
  /// them.
  pub fn required_keys(self) -> &'static [PropertyKey] {
    match self {
      BlockModel::Column => &[PropertyKey::Axis],
      BlockModel::RedstoneWire => &[PropertyKey::Power],
      BlockModel::PressurePlate => &[PropertyKey::Powered],
      BlockModel::WeightedPressurePlate => &[PropertyKey::Power],
      BlockModel::Lever | BlockModel::Button => &[
        PropertyKey::AttachFace,
        PropertyKey::HorizontalFacing,
        PropertyKey::Powered,
      ],
      BlockModel::Crop | BlockModel::Stem => &[PropertyKey::Age],
      BlockModel::Slab => &SLAB_KEYS,
      BlockModel::Stairs => &STAIRS_KEYS,
      BlockModel::Fence | BlockModel::Pane => &CONNECTED_KEYS,
      BlockModel::FenceGate => &GATE_KEYS,
      BlockModel::Wall => &WALL_KEYS,
      BlockModel::Candle => &[PropertyKey::Candles],
      BlockModel::SeaPickle => &[PropertyKey::Pickles],
      BlockModel::TurtleEgg => &[PropertyKey::Eggs],
      BlockModel::SnowLayer => &[PropertyKey::Layers],
      BlockModel::Fluid => &[PropertyKey::Level],
      BlockModel::WallTorch => &[PropertyKey::HorizontalFacing],
      BlockModel::Anvil => &[PropertyKey::HorizontalFacing],
      BlockModel::Hopper => &[PropertyKey::HopperFacing],
      BlockModel::Ladder => &LADDER_KEYS,
      BlockModel::Scaffolding => &SCAFFOLDING_KEYS,
      BlockModel::Bed => &BED_KEYS,
      BlockModel::Chest => &CHEST_KEYS,
      BlockModel::Lantern => &LANTERN_KEYS,
      BlockModel::Chain => &[PropertyKey::Axis],
      BlockModel::Rod => &[PropertyKey::Facing],
      BlockModel::Vine => &VINE_KEYS,
      BlockModel::Multiface => &MULTIFACE_KEYS,
      BlockModel::Cocoa => &COCOA_KEYS,
      BlockModel::Composter => &[PropertyKey::Level],
      BlockModel::Cake => &[PropertyKey::Bites],
      BlockModel::NetherPortal => &[PropertyKey::HorizontalAxis],
      BlockModel::PistonHead | BlockModel::ShulkerBox => {
        &[PropertyKey::Facing]
      }
      BlockModel::Rail => &[PropertyKey::RailShape],
      BlockModel::Tripwire => &[PropertyKey::HorizontalAxis],
      BlockModel::WingGate => &[
        PropertyKey::HorizontalAxis,
        PropertyKey::GateCell,
        PropertyKey::Open,
      ],
      BlockModel::TallyGate => &[
        PropertyKey::HorizontalFacing,
        PropertyKey::TallyCell,
        PropertyKey::Marks,
        PropertyKey::Open,
      ],
      BlockModel::TripwireHook => &[
        PropertyKey::AttachFace,
        PropertyKey::HorizontalFacing,
      ],
      BlockModel::Door => &[
        PropertyKey::HorizontalFacing,
        PropertyKey::Hinge,
        PropertyKey::Open,
      ],
      BlockModel::Trapdoor => &[
        PropertyKey::HorizontalFacing,
        PropertyKey::Half,
        PropertyKey::Open,
      ],
      BlockModel::StandingSign | BlockModel::StandingBanner => {
        &[PropertyKey::Rotation]
      }
      BlockModel::WallSign
      | BlockModel::WallHangingSign
      | BlockModel::WallBanner
      | BlockModel::WingMount
      | BlockModel::Helm
      | BlockModel::CoralWallFan => &[PropertyKey::HorizontalFacing],
      BlockModel::EndPortalFrame => &[PropertyKey::Eye],
      BlockModel::Pointed => &SPELEOTHEM_KEYS,
      BlockModel::Invisible
      | BlockModel::CoralPlant
      | BlockModel::CoralFan
      | BlockModel::Pedestal
      | BlockModel::Brazier
      | BlockModel::Cube
      | BlockModel::EndPortal
      | BlockModel::Cross
      | BlockModel::HangingPlant
      | BlockModel::HangingBlossom
      | BlockModel::CrystalCluster
      | BlockModel::CrystalLarge
      | BlockModel::CrystalMedium
      | BlockModel::CrystalSmall
      | BlockModel::Carpet
      | BlockModel::Torch
      | BlockModel::Diode
      | BlockModel::Cactus
      | BlockModel::Farmland
      | BlockModel::Fire
      | BlockModel::SculkSensor
      | BlockModel::CandleCake
      | BlockModel::Frogspawn
      | BlockModel::FlowerPot
      | BlockModel::EnchantingTable
      | BlockModel::Cauldron
      | BlockModel::BrewingStand
      | BlockModel::Lectern
      | BlockModel::Bell
      | BlockModel::LilyPad
      | BlockModel::ChorusPost
      | BlockModel::Campfire
      | BlockModel::DecoratedPot
      | BlockModel::Piston
      | BlockModel::HangingSign
      | BlockModel::Strand => &[],
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_4_2_stairs_need_facing_half_shape_and_water() {
    assert_eq!(BlockModel::Stairs.required_keys().len(), 4);
    assert!(BlockModel::Cube.required_keys().is_empty());
  }

  #[test]
  fn spec_4_3_the_new_shapes_read_their_keys() {
    assert_eq!(BlockModel::Chain.required_keys(), &[PropertyKey::Axis]);
    assert_eq!(BlockModel::Rod.required_keys(), &[PropertyKey::Facing]);
    assert_eq!(BlockModel::Vine.required_keys().len(), 5);
    assert_eq!(BlockModel::Multiface.required_keys().len(), 6, "R680");
    assert_eq!(BlockModel::Cocoa.required_keys().len(), 2);
    assert!(BlockModel::Fire.required_keys().is_empty());
  }

  #[test]
  fn r230_scaffolding_reads_only_its_water_key() {
    let keys = BlockModel::Scaffolding.required_keys();
    assert_eq!(keys, &[PropertyKey::Waterlogged]);
  }

  #[test]
  fn r231_composter_declares_its_level() {
    let keys = BlockModel::Composter.required_keys();
    assert_eq!(keys, &[PropertyKey::Level]);
  }

  #[test]
  fn r235_a_candle_reads_its_candle_count() {
    let keys = BlockModel::Candle.required_keys();
    assert_eq!(keys, &[PropertyKey::Candles]);
  }

  #[test]
  fn r681_a_shulker_box_reads_its_facing_for_its_shape() {
    let keys = BlockModel::ShulkerBox.required_keys();
    assert_eq!(keys, &[PropertyKey::Facing]);
  }

  #[test]
  fn r238_pickles_and_eggs_read_their_counts_and_frogspawn_none() {
    assert_eq!(
      BlockModel::SeaPickle.required_keys(),
      &[PropertyKey::Pickles]
    );
    assert_eq!(BlockModel::TurtleEgg.required_keys(), &[PropertyKey::Eggs]);
    assert!(BlockModel::Frogspawn.required_keys().is_empty());
  }

  #[test]
  fn r239_a_cake_reads_its_bites_and_a_flower_pot_reads_no_key() {
    assert_eq!(BlockModel::Cake.required_keys(), &[PropertyKey::Bites]);
    assert!(BlockModel::FlowerPot.required_keys().is_empty());
  }

  #[test]
  fn r243_an_anvil_reads_its_horizontal_facing() {
    let keys = BlockModel::Anvil.required_keys();
    assert_eq!(keys, &[PropertyKey::HorizontalFacing]);
  }

  #[test]
  fn r244_an_enchanting_table_reads_no_key_for_its_shape() {
    assert!(BlockModel::EnchantingTable.required_keys().is_empty());
  }

  #[test]
  fn r245_a_cauldron_and_a_brewing_stand_read_no_key_for_their_shape() {
    assert!(BlockModel::Cauldron.required_keys().is_empty());
    assert!(BlockModel::BrewingStand.required_keys().is_empty());
  }

  #[test]
  fn r246_a_hopper_reads_its_facing_and_a_lectern_or_bell_reads_none() {
    assert_eq!(
      BlockModel::Hopper.required_keys(),
      &[PropertyKey::HopperFacing]
    );
    assert!(BlockModel::Lectern.required_keys().is_empty());
    assert!(BlockModel::Bell.required_keys().is_empty());
  }

  #[test]
  fn r249_a_nether_portal_reads_its_horizontal_axis() {
    assert_eq!(
      BlockModel::NetherPortal.required_keys(),
      &[PropertyKey::HorizontalAxis]
    );
  }

  #[test]
  fn r392_an_end_portal_reads_no_key_for_its_shape() {
    assert!(BlockModel::EndPortal.required_keys().is_empty());
  }

  #[test]
  fn r251_a_twisting_vine_strand_reads_no_key_for_its_shape() {
    assert!(BlockModel::Strand.required_keys().is_empty());
  }

  #[test]
  fn r528_a_pedestal_and_a_brazier_read_no_key_for_their_shape() {
    assert!(BlockModel::Pedestal.required_keys().is_empty());
    assert!(BlockModel::Brazier.required_keys().is_empty());
  }

  #[test]
  fn r600_a_wing_mount_and_a_helm_read_their_facing() {
    let facing = &[PropertyKey::HorizontalFacing];
    assert_eq!(BlockModel::WingMount.required_keys(), facing);
    assert_eq!(BlockModel::Helm.required_keys(), facing);
  }

  #[test]
  fn r632_a_wing_gate_reads_its_axis_its_cell_and_whether_it_is_open() {
    let keys = BlockModel::WingGate.required_keys();
    let (axis, cell) = (PropertyKey::HorizontalAxis, PropertyKey::GateCell);
    assert_eq!(keys, &[axis, cell, PropertyKey::Open]);
  }

  #[test]
  fn r695_a_tally_gate_needs_its_side_its_cell_its_marks_and_open() {
    let want = [
      PropertyKey::HorizontalFacing,
      PropertyKey::TallyCell,
      PropertyKey::Marks,
      PropertyKey::Open,
    ];
    assert_eq!(BlockModel::TallyGate.required_keys(), &want);
  }

  #[test]
  fn r252_a_chorus_post_reads_no_key_for_its_shape() {
    assert!(BlockModel::ChorusPost.required_keys().is_empty());
  }

  #[test]
  fn r253_a_campfire_and_a_decorated_pot_read_no_key_for_their_shape() {
    assert!(BlockModel::Campfire.required_keys().is_empty());
    assert!(BlockModel::DecoratedPot.required_keys().is_empty());
  }

  #[test]
  fn r260_a_candle_cake_reads_no_key_for_its_shape() {
    assert!(BlockModel::CandleCake.required_keys().is_empty());
  }

  #[test]
  fn r301_a_lever_and_a_button_read_face_facing_and_power() {
    let want = [
      PropertyKey::AttachFace,
      PropertyKey::HorizontalFacing,
      PropertyKey::Powered,
    ];
    assert_eq!(BlockModel::Lever.required_keys(), &want);
    assert_eq!(BlockModel::Button.required_keys(), &want);
  }

  #[test]
  fn r300_redstone_wire_reads_its_power_only() {
    let keys = BlockModel::RedstoneWire.required_keys();
    assert_eq!(keys, &[PropertyKey::Power]);
  }

  #[test]
  fn r302_a_plate_reads_powered_and_a_weighted_plate_reads_power() {
    let plate = BlockModel::PressurePlate.required_keys();
    assert_eq!(plate, &[PropertyKey::Powered]);
    let weighted = BlockModel::WeightedPressurePlate.required_keys();
    assert_eq!(weighted, &[PropertyKey::Power]);
  }

  #[test]
  fn r304_a_diode_reads_no_key_for_its_shape() {
    assert!(BlockModel::Diode.required_keys().is_empty());
  }

  #[test]
  fn r309_a_piston_reads_no_key_and_its_head_reads_its_facing() {
    assert!(BlockModel::Piston.required_keys().is_empty());
    let head = BlockModel::PistonHead.required_keys();
    assert_eq!(head, &[PropertyKey::Facing]);
  }

  #[test]
  fn r310_a_rail_reads_its_shape_only() {
    let keys = BlockModel::Rail.required_keys();
    assert_eq!(keys, &[PropertyKey::RailShape]);
  }

  #[test]
  fn r311_a_tripwire_reads_its_axis_and_a_hook_reads_face_and_facing() {
    let keys = BlockModel::Tripwire.required_keys();
    assert_eq!(keys, &[PropertyKey::HorizontalAxis]);
    let hook = BlockModel::TripwireHook.required_keys();
    assert_eq!(
      hook,
      &[PropertyKey::AttachFace, PropertyKey::HorizontalFacing]
    );
  }

  #[test]
  fn r372_a_door_reads_its_facing_hinge_and_open_state() {
    let keys = BlockModel::Door.required_keys();
    assert_eq!(
      keys,
      &[
        PropertyKey::HorizontalFacing,
        PropertyKey::Hinge,
        PropertyKey::Open,
      ]
    );
  }

  #[test]
  fn r374_a_standing_sign_reads_its_rotation_and_a_wall_sign_its_facing() {
    assert_eq!(
      BlockModel::StandingSign.required_keys(),
      &[PropertyKey::Rotation]
    );
    let facing = &[PropertyKey::HorizontalFacing];
    assert_eq!(BlockModel::WallSign.required_keys(), facing);
    assert_eq!(BlockModel::WallHangingSign.required_keys(), facing);
  }

  #[test]
  fn r374_a_ceiling_hanging_sign_reads_no_key_for_its_shape() {
    assert!(BlockModel::HangingSign.required_keys().is_empty());
  }

  #[test]
  fn r375_a_banner_reads_its_rotation_or_its_facing() {
    assert_eq!(
      BlockModel::StandingBanner.required_keys(),
      &[PropertyKey::Rotation]
    );
    let facing = &[PropertyKey::HorizontalFacing];
    assert_eq!(BlockModel::WallBanner.required_keys(), facing);
  }

  #[test]
  fn r376_a_coral_wall_fan_reads_its_facing_and_the_others_read_none() {
    // L1753 names the wall fan without a facing, so the facing is APPROX.
    let facing = &[PropertyKey::HorizontalFacing];
    assert_eq!(BlockModel::CoralWallFan.required_keys(), facing);
    assert!(BlockModel::CoralPlant.required_keys().is_empty());
    assert!(BlockModel::CoralFan.required_keys().is_empty());
  }

  #[test]
  fn r373_a_trapdoor_reads_its_facing_half_and_open_state() {
    let keys = BlockModel::Trapdoor.required_keys();
    assert_eq!(
      keys,
      &[
        PropertyKey::HorizontalFacing,
        PropertyKey::Half,
        PropertyKey::Open,
      ]
    );
  }
}
