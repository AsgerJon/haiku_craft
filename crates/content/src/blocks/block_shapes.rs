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

/// Thickness of a leaf of an open fence gate (APPROX, R625: the documents
/// give no size). A player is 9.6 pixels wide (L3932), so he walks between
/// the two leaves, which stand 10 pixels apart, and through no wood.
const GATE_LEAF_DEPTH: u8 = 3;

/// Wall post: 8 wide, from 4 to 12 (L1556).
const WALL_POST: (u8, u8) = (4, 12);

/// Wall arms: 6 wide, from 5 to 11 (L1556).
const WALL_ARM: (u8, u8) = (5, 11);

/// Height of a low wall arm (L1556).
const WALL_LOW: u8 = 11;

/// Carpet height (L1558).
const CARPET: u8 = 1;

/// Thickness of a door's panel, 3 sixteenths (L1554; R372).
const DOOR_DEPTH: u8 = 3;

/// The post and board of a sign are centred on this 2 wide strip (APPROX,
/// R374: L1667 gives no size).
const SIGN_STRIP: (u8, u8) = (7, 9);

/// The height of a standing sign's post from the floor (APPROX, R374).
const SIGN_POST_HEIGHT: u8 = 8;

/// The height span of a standing sign's board (APPROX, R374).
const SIGN_BOARD: (u8, u8) = (8, 16);

/// The height span of a wall sign's board (APPROX, R374).
const SIGN_WALL_BOARD: (u8, u8) = (4, 12);

/// The height span of a hanging sign's board, on a wall or a ceiling
/// (APPROX, R374).
const SIGN_HANGING_BOARD: (u8, u8) = (2, 10);

/// Thickness of a wall sign's board against its wall (APPROX, R374).
const SIGN_WALL_DEPTH: u8 = 2;

/// The post and board of a banner sit on this 2 wide strip (APPROX, R375:
/// L1710 gives no size).
const BANNER_STRIP: (u8, u8) = (7, 9);

/// The height of a standing banner's post, the full height of its cell
/// (APPROX, R375).
const BANNER_POLE_HEIGHT: u8 = 16;

/// The height span of a standing banner's board (APPROX, R375).
const BANNER_BOARD: (u8, u8) = (6, 16);

/// The height span of a wall banner's board (APPROX, R375). Its depth is
/// the wall sign's, `SIGN_WALL_DEPTH` (APPROX, R375).
const BANNER_WALL_BOARD: (u8, u8) = (4, 14);

/// The height span of a coral wall fan's plate (APPROX, R376: L1753 gives
/// no size). Its depth is the wall sign's, `SIGN_WALL_DEPTH` (APPROX).
const CORAL_WALL_PLATE: (u8, u8) = (3, 13);

/// The three boxes of a coral plant, low and clustered (APPROX, R376:
/// L1753 gives no size or layout).
const CORAL_PLANT_BOXES: [[u8; 6]; 3] = [
  [2, 0, 2, 7, 7, 7],
  [8, 0, 4, 13, 10, 9],
  [4, 0, 9, 9, 6, 14],
];

/// The two crossed plates of a coral fan on a solid top (APPROX, R376).
const CORAL_FAN_PLATES: [[u8; 6]; 2] = [
  [2, 0, 7, 14, 7, 9],
  [7, 0, 2, 9, 7, 14],
];

/// The outline box of Redstone Wire (L1565, R300): a flat box 10 of 16
/// across, centred (APPROX: the size is ours).
const REDSTONE_WIRE_OUTLINE: [u8; 6] = [3, 0, 3, 13, 1, 13];

/// The outline box of a pressure plate, weighted or not (L1562, L1565,
/// R302): 14 by 14 across and 1 high, on the floor of the cell. The
/// pressed height of 0.5 is not drawn, as the shapes are whole pixels
/// (gap, R302).
const PRESSURE_PLATE_OUTLINE: [u8; 6] = [1, 0, 1, 15, 1, 15];

/// The outline box of a rail (L1565, R310): a flat box 12 of 16 across and
/// 1 high, centred. APPROX: the spec says only "a small box centered in the
/// block", so the size is ours.
const RAIL_OUTLINE: [u8; 6] = [2, 0, 2, 14, 1, 14];

/// The outline box of a tripwire string along the x axis (R311): the full
/// cell long, 2 high from the floor, and 2 thick across. APPROX: L1565
/// names no size for the string.
const TRIPWIRE_X_OUTLINE: [u8; 6] = [0, 1, 7, 16, 3, 9];

/// The outline box of a tripwire string along the z axis (R311, APPROX).
const TRIPWIRE_Z_OUTLINE: [u8; 6] = [7, 1, 0, 9, 3, 16];

/// The lateral extent of a tripwire hook's box, 6 to 10 of 16 (R311,
/// APPROX: the spec names no size).
const HOOK_LATERAL: (u8, u8) = (6, 10);

/// The depth of a wall hook's box from its wall (R311, APPROX).
const HOOK_DEPTH: u8 = 4;

/// The height span of a wall hook's box, 5 to 11 of 16 (R311, APPROX).
const HOOK_SPAN: (u8, u8) = (5, 11);

/// The height of a floor or ceiling hook's box (R311, APPROX).
const HOOK_FLOOR_HEIGHT: u8 = 4;

/// The outline box of a Repeater or a Comparator (R304): a slab across the
/// whole cell and 2 high. APPROX: the spec names no diode shape, so the
/// size is ours.
const DIODE_OUTLINE: [u8; 6] = [0, 0, 0, FULL, 2, FULL];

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

/// Chest height (L1563), with the lid shut.
const CHEST_HEIGHT: u8 = 14;

/// Height of a chest's body, below its lid (R223). The lid is drawn apart
/// from the body, hinged at this height, and its top is `CHEST_HEIGHT`.
pub const CHEST_BODY_HEIGHT: u8 = 10;

/// Bed height, legs included (L1564).
const BED_HEIGHT: u8 = 9;

/// Ladder thickness against its wall (L1564).
const LADDER: u8 = 3;

/// Scaffolding top plate: the full width, 2 thick at the top of the cell.
/// APPROX: L1751 gives only "collision only on top", no size (R230).
const SCAFFOLD_PLATE: u8 = 2;

/// Scaffolding corner post: 2 by 2 at each corner, below the plate.
/// APPROX: the spec gives no post size (R230).
const SCAFFOLD_POST: u8 = 2;

/// Lantern body: 6 wide, 7 high (L1564).
const LANTERN_BODY: (u8, u8, u8) = (5, 11, 7);

/// Lantern lid: 4 wide, 2 high (L1564).
const LANTERN_LID: (u8, u8, u8) = (6, 10, 2);

/// Composter wall thickness, for each of its four walls (APPROX: the spec
/// gives no shape, R231). The walls are as tall as the block.
const COMPOSTER_WALL: u8 = 2;

/// Cake footprint: 14 by 14, from 1 to 15 (L1564 gives the 14 width; the
/// depth is APPROX, R239).
const CAKE_FOOTPRINT: (u8, u8) = (1, 15);

/// Cake height at full (L1564).
const CAKE_HEIGHT: u8 = 8;

/// Width a cake loses on its +X side per bite (APPROX: L1564 says it
/// shrinks per bite and gives no amount, R239).
const CAKE_BITE: u8 = 2;

/// The lower corner, on x and z, of the candle of a Candle Cake: 7, which
/// centres a 2 wide candle in the 16 wide cell (APPROX, R260: L1561 gives
/// the candle's size, not its place on a cake).
const CANDLE_CAKE_LO: u8 = (FULL - CANDLE_SIDE) / 2;

/// Flower pot footprint: 6 by 6, from 5 to 11, centred (APPROX: L1741 says
/// only "small box", R239).
const FLOWER_POT_FOOTPRINT: (u8, u8) = (5, 11);

/// Flower pot height (APPROX, R239).
const FLOWER_POT_HEIGHT: u8 = 6;

/// How far a hanging lantern sits above a standing one (APPROX).
const LANTERN_HANG: u8 = 1;

/// Torch stem: 2 wide (L1564); its height 10 is APPROX.
const TORCH: (u8, u8, u8) = (7, 9, 10);

/// Wall torch: from 3 to 13 high, 5 deep from the wall (APPROX).
const WALL_TORCH: (u8, u8, u8) = (3, 13, 5);

/// Lever base plate: 3 deep from its mount, 6 wide (APPROX, R301: L1564
/// names the lever's slim shape and gives no size).
const LEVER_PLATE_DEPTH: u8 = 3;

/// Lever base plate extent across its face, 5 to 11 (APPROX, R301).
const LEVER_PLATE: (u8, u8) = (5, 11);

/// Lever handle: 2 wide, reaching 9 from the wall (APPROX, R301).
const LEVER_HANDLE: (u8, u8) = (7, 9);

/// Lever handle depth from a wall mount (APPROX, R301).
const LEVER_HANDLE_DEPTH: u8 = 9;

/// Lever handle height from a floor or ceiling mount (APPROX, R301).
const LEVER_HANDLE_REACH: u8 = 13;

/// Button footprint across its face: 6 wide (L1564), 5 to 11.
const BUTTON_WIDTH: (u8, u8) = (5, 11);

/// Button height on a wall: 4 high, centred on 8 (APPROX, R301).
const BUTTON_SPAN: (u8, u8) = (6, 10);

/// Button depth unpressed: 4 deep (L1564).
const BUTTON_DEPTH: u8 = 4;

/// Button depth pressed: 2 deep (L1564, inferred).
const BUTTON_PRESSED_DEPTH: u8 = 2;

/// Floor and ceiling button height unpressed, and pressed (APPROX, R301:
/// the spec gives no height for a floor button).
const BUTTON_FLOOR_HEIGHT: (u8, u8) = (2, 1);

/// Footprint depth of a floor or ceiling button: 4 deep (L1564), 6 to 10.
const BUTTON_FLOOR_DEPTH: (u8, u8) = (6, 10);

/// Plant outline: 12 wide (L1565); its height 12 is APPROX.
const PLANT: (u8, u8, u8) = (2, 14, 12);

/// Outline of a hanging plant (Hanging Roots, Pale Hanging Moss): the
/// whole width, the lower half of the cell's top (R224, APPROX).
const HANGING_PLANT: [u8; 6] = [0, 8, 0, 16, 16, 16];

/// Outline of a spore blossom: narrow, hung from the block above (R224,
/// APPROX).
const HANGING_BLOSSOM: [u8; 6] = [4, 8, 4, 12, 16, 12];

/// Outline of a standing twisting vine: a 12 wide cross from the floor to
/// the top of its cell (R251, APPROX: the spec gives no size). A big
/// dripleaf stem uses it too (R252).
const STRAND: [u8; 6] = [2, 0, 2, 14, 16, 14];

/// The central post of a chorus plant: 4 wide, from 6 to 10, and full
/// height (R252, APPROX: the spec gives no size).
const CHORUS_POST: (u8, u8) = (6, 10);

/// Height of a campfire's low box, in pixels, across the whole cell
/// (APPROX, R253: L1564 gives no campfire size).
const CAMPFIRE_HEIGHT: u8 = 7;

/// The footprint of a decorated pot's box, from 2 to 14 pixels across
/// (APPROX, R253: L1564 gives no pot size). It is FULL high.
const POT_FOOTPRINT: (u8, u8) = (2, 14);

/// Outlines of the amethyst crystals, standing on the block below (R224,
/// APPROX): a cluster, then large, medium, and small buds.
const CRYSTAL_CLUSTER: [u8; 6] = [4, 0, 4, 12, 9, 12];
const CRYSTAL_LARGE: [u8; 6] = [5, 0, 5, 11, 6, 11];
const CRYSTAL_MEDIUM: [u8; 6] = [5, 0, 5, 11, 5, 11];
const CRYSTAL_SMALL: [u8; 6] = [6, 0, 6, 10, 3, 10];

/// Candle width and height: 2 wide, 6 high (L1561), each candle (R235).
const CANDLE_SIDE: u8 = 2;
const CANDLE_HEIGHT: u8 = 6;

/// The lower corners `(x, z)` of the candles of one block, for 1 to 4
/// candles (R235, APPROX: L1561 gives the sizes, not the layout). Each
/// candle is 2 from the next, so the cluster stays inside the block.
const CANDLE_CORNERS: [&[(u8, u8)]; 4] = [
  &[(7, 7)],
  &[(5, 5), (9, 9)],
  &[(5, 5), (9, 5), (7, 9)],
  &[(5, 5), (9, 5), (5, 9), (9, 9)],
];

/// Sea pickle width: 4 pixels per pickle (L1561, R238).
const PICKLE_SIDE: u8 = 4;

/// Sea pickle height: 6 high for one pickle, 7 for two or more (L1561
/// gives 6 to 7; the split is APPROX, R238).
const PICKLE_HEIGHT_ONE: u8 = 6;
const PICKLE_HEIGHT_MANY: u8 = 7;

/// The lower corners `(x, z)` of the sea pickles of one block, for 1 to 4
/// pickles (R238, APPROX: L1561 gives the widths 4, 10, 12, and 12 for
/// one to four, not the layout). The cluster spans those widths.
const PICKLE_CORNERS: [&[(u8, u8)]; 4] = [
  &[(6, 6)],
  &[(3, 6), (9, 6)],
  &[(2, 6), (10, 6), (6, 2)],
  &[(2, 2), (10, 2), (2, 10), (10, 10)],
];

/// Turtle egg width and height: 6 wide, 7 high (L1561 gives 7 high; the
/// 6 wide is APPROX, R238).
const EGG_SIDE: u8 = 6;
const EGG_HEIGHT: u8 = 7;

/// The lower corners `(x, z)` of the turtle eggs of one block, for 1 to 4
/// eggs (R238, APPROX: L1561 gives 14 wide for two or more, not the
/// layout). Two or more eggs span 14 pixels.
const EGG_CORNERS: [&[(u8, u8)]; 4] = [
  &[(5, 5)],
  &[(1, 5), (9, 5)],
  &[(1, 1), (9, 1), (5, 9)],
  &[(1, 1), (9, 1), (1, 9), (9, 9)],
];

/// Frogspawn: a flat box 12 wide and 2 high (R238, APPROX: the spec gives
/// no size).
const FROGSPAWN: [u8; 6] = [2, 0, 2, 14, 2, 14];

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

/// Height of a sculk sensor, on the floor of its cell (R228, APPROX: the
/// spec gives no size). Its collision is the same low box, which a walker
/// steps over.
const SCULK_SENSOR_HEIGHT: u8 = 2;

/// The drawn base of a shulker box that opens upward, in its cell: a plate
/// 4 high and on it, up to the middle of the cell, a cross. In the four
/// corners that the cross leaves free stand the legs of the lid, which is
/// drawn apart from the mesh (R681; read off the box's sheet in the pack,
/// where the sides of the lid have a gap 8 wide and 4 high between two legs,
/// and those of the base a part as large that stands up into it). Its
/// collision and its outline are the whole cell, `FULL_BOX`.
const SHULKER_BASE: [[u8; 6]; 4] = [
  [0, 0, 0, FULL, 4, FULL],
  [4, 4, 0, 12, HALF, FULL],
  [0, 4, 4, 4, HALF, 12],
  [12, 4, 4, FULL, HALF, 12],
];

/// The span of a Nether Portal pane across its thin axis, 6 to 10 (R249,
/// the portal model of the certified texture data).
const NETHER_PORTAL_PANE: (u8, u8) = (6, 10);

/// The base of an anvil: 12 by 12, from 2 to 14, and 4 high (APPROX, R243:
/// L1564 gives only "slim custom shapes", so these sizes are ours).
const ANVIL_BASE: [u8; 6] = [2, 0, 2, 14, 4, 14];

/// The column of an anvil: 6 wide, from 5 to 11, rising from the base to
/// the top (APPROX, R243).
const ANVIL_COLUMN: (u8, u8) = (5, 11);

/// The height at which an anvil's top starts, 4 below the cell's top
/// (APPROX, R243).
const ANVIL_TOP_Y: u8 = 12;

/// The span of an anvil's top across its facing axis: the whole cell, from
/// 0 to 16 (APPROX, R243).
const ANVIL_TOP_WIDE: (u8, u8) = (0, 16);

/// The span of an anvil's top along its facing axis: 10 deep, from 3 to 13
/// (APPROX, R243).
const ANVIL_TOP_DEEP: (u8, u8) = (3, 13);

/// The height of an enchanting table (L1564). Its footprint is the whole
/// cell, as the spec gives only the height (APPROX, R244).
const ENCHANTING_TABLE_HEIGHT: u8 = 12;

/// The height of the surface of an End Portal, a little under the rim of its
/// frame (APPROX, R662).
const END_PORTAL_HEIGHT: u8 = 12;

/// The box of an End Portal Frame. The picture of its side fills 13 of 16
/// rows (APPROX, R662).
const END_FRAME_BOX: [u8; 6] = [0, 0, 0, FULL, 13, FULL];

/// The box of the eye on an End Portal Frame. The eye fills the 8 texels in
/// the middle of its picture, and its sides are in the rows over them
/// (APPROX, R662).
const END_EYE_BOX: [u8; 6] = [4, 13, 4, 12, FULL, 12];

/// The box of an enchanting table: 16 across, 12 high, and 16 deep (R244).
const ENCHANTING_TABLE_BOX: [u8; 6] =
  [0, 0, 0, FULL, ENCHANTING_TABLE_HEIGHT, FULL];

/// The thickness of a cauldron's four walls and of its floor (APPROX, R245:
/// L1564 gives only "slim custom shapes", so these sizes are ours).
const CAULDRON_WALL: u8 = 2;

/// The base of a brewing stand, as (low, high, height): 14 wide and 2 high
/// (L1564), centred in its cell (APPROX, R245: the centring is ours).
const BREWING_BASE: (u8, u8, u8) = (1, 15, 2);

/// The rod of a brewing stand, as (low, high, height): 2 wide and 14 high
/// (L1564), centred in its cell, and standing on the floor under the base
/// (APPROX, R245: the centring is ours).
const BREWING_ROD: (u8, u8, u8) = (7, 9, 14);

/// The sizes of a hopper (APPROX, R246: L1564 gives only "slim custom
/// shapes", so these are ours). Its bowl walls are `HOPPER_WALL` thick and
/// rise from `HOPPER_BOWL_LOW` to the top of the cell. Its floor is a ring
/// from `HOPPER_BOWL_LOW` to `HOPPER_FLOOR_TOP` around `HOPPER_HOLE`. Its
/// funnel is the same walls from `HOPPER_FUNNEL_LOW` up to the bowl, and
/// its spout is `HOPPER_SPOUT` wide, to `HOPPER_SIDE_TOP` high on a side.
const HOPPER_WALL: u8 = 2;

/// The lowest height of a hopper's bowl walls and floor (APPROX, R246).
const HOPPER_BOWL_LOW: u8 = 10;

/// The top of a hopper's bowl floor (APPROX, R246).
const HOPPER_FLOOR_TOP: u8 = 11;

/// The hole in a hopper's floor, from 4 to 12 on each horizontal axis
/// (APPROX, R246).
const HOPPER_HOLE: (u8, u8) = (4, 12);

/// The lower edge of a hopper's funnel (APPROX, R246).
const HOPPER_FUNNEL_LOW: u8 = 4;

/// The width of a hopper's spout, from 6 to 10 (APPROX, R246).
const HOPPER_SPOUT: (u8, u8) = (6, 10);

/// The top of a hopper's spout on a side (APPROX, R246).
const HOPPER_SIDE_TOP: u8 = 8;

/// The box of a bell: 8 wide and 10 high, centred from 3 to 13 (APPROX,
/// R246: the spec gives no shape for a bell).
const BELL_BOX: [u8; 6] = [4, 3, 4, 12, 13, 12];

/// The base of a lectern: 12 wide and 2 high, centred (APPROX, R246).
const LECTERN_BASE: [u8; 6] = [2, 0, 2, 14, 2, 14];

/// The post of a lectern: 6 wide, from 2 up to 12, centred (APPROX, R246).
const LECTERN_POST: [u8; 6] = [5, 2, 5, 11, 12, 11];

/// The book rest of a lectern: the whole width, 2 high, from 12 to 14
/// (APPROX, R246: the spec gives no shape, and the rest is not slanted).
const LECTERN_REST: [u8; 6] = [0, 12, 0, 16, 14, 16];

/// The base of a pedestal: 12 wide and 2 high, centred (APPROX, R528: the
/// spec gives no shape).
const PEDESTAL_BASE: [u8; 6] = [2, 0, 2, 14, 2, 14];

/// The shaft of a pedestal: 8 wide, from 2 up to 13, centred (APPROX,
/// R528).
const PEDESTAL_SHAFT: [u8; 6] = [4, 2, 4, 12, 13, 12];

/// The top plate of a pedestal: 14 wide, from 13 to the full height of the
/// cell, so an item floats above a top at 16 (R528, stronghold spec 6.1;
/// the width is APPROX).
const PEDESTAL_PLATE: [u8; 6] = [1, 13, 1, 15, 16, 15];

/// The foot of a brazier: 6 wide and 3 high, centred (APPROX, R528).
const BRAZIER_FOOT: [u8; 6] = [5, 0, 5, 11, 3, 11];

/// The stem of a brazier: 4 wide, from 3 up to 8, centred (APPROX, R528).
const BRAZIER_STEM: [u8; 6] = [6, 3, 6, 10, 8, 10];

/// The floor of a brazier's bowl: 12 wide and 2 high, from 8 to 10
/// (APPROX, R528).
const BRAZIER_FLOOR: [u8; 6] = [2, 8, 2, 14, 10, 14];

/// The wall of a brazier's bowl: 2 thick, from 10 up to 13 (APPROX, R528).
const BRAZIER_WALL: (u8, u8, u8) = (2, 10, 13);

/// The plate of a wing mount: 6 by 6 and 2 thick, against its wall, as
/// (lowest, highest, thickness) (APPROX, R600).
const MOUNT_PLATE: (u8, u8, u8) = (5, 11, 2);

/// The peg of a wing mount: 2 by 2, and 6 out from its wall, as (lowest,
/// highest, reach) (APPROX, R600).
const MOUNT_PEG: (u8, u8, u8) = (7, 9, 6);

/// The foot of a helm: 8 wide and 2 high, centred (APPROX, R600).
const HELM_FOOT: [u8; 6] = [4, 0, 4, 12, 2, 12];

/// The post of a helm: 4 wide, from 2 up to the hub of the wheel at 10,
/// centred (APPROX, R600).
const HELM_POST: [u8; 6] = [6, 2, 6, 10, 10, 10];

/// The wheel of a helm lies this far in from the face that its facing
/// names, from its front to its back: just before the post (APPROX, R600).
const HELM_WHEEL: (u8, u8) = (4, 6);

/// The four bars and the four spokes of a helm's wheel, each as its span
/// across and its span up, in pixels: the bars above, below, left and
/// right, then the spokes in the same order (APPROX, R600). The ring is 14
/// across and 14 high, and the spokes meet at its middle, 8 across and 9
/// up.
const HELM_RING: [((u8, u8), (u8, u8)); 8] = [
  ((1, 15), (14, 16)),
  ((1, 15), (2, 4)),
  ((1, 3), (4, 14)),
  ((13, 15), (4, 14)),
  ((7, 9), (10, 14)),
  ((7, 9), (4, 8)),
  ((3, 8), (8, 10)),
  ((8, 13), (8, 10)),
];

/// The leaves of a wing gate: 4 thick in the middle of the wall, from 6 to
/// 10 (APPROX, R632).
const WING_GATE_LEAF: (u8, u8) = (6, 10);

/// The leaves of a tally gate that is shut: 8 thick in the middle of the
/// wall, from 4 to 12 (APPROX, R695). A body of 0.6 that leans on it has its
/// middle 0.05 before the cell of the gate. One 4 thick, as the leaves of a
/// wing gate, would let the middle into that cell, where he is no longer in
/// the arena, and the wave would be lost.
const TALLY_LEAF: (u8, u8) = (4, 12);

/// The thickness of a piston head's plate, the part on its front (APPROX,
/// R309: the spec gives no head shape; the game's plate is 4 thick).
const PISTON_PLATE: u8 = 4;

/// The span of a piston head's pole across its cell, centred (APPROX,
/// R309; the pole is 4 by 4 as in the game).
const PISTON_POLE: (u8, u8) = (6, 10);

/// The height of one band of a pointed dripstone or sulfur spike: four
/// bands make the cell (APPROX, R250: L1564 gives no size).
const SPELEOTHEM_BAND: u8 = 4;

/// The insets from each side of the four bands of a speleothem, counted
/// from its attached face, for each thickness in `PropertyKey` order: tip
/// merge, tip, frustum, middle, base (APPROX, R250: L1538 and L1589 name
/// the thicknesses, but give no sizes). The tip merge is a column; the
/// others narrow toward the free end, and the tip is the narrowest.
const SPELEOTHEM_INSETS: [[u8; 4]; 5] = [
  [5, 5, 5, 5],
  [6, 7, 7, 7],
  [5, 6, 7, 7],
  [4, 5, 6, 7],
  [3, 4, 5, 6],
];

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

/// The boxes that the mesh of a section draws for one state, where they are
/// not its outline: of a chest and of a shulker box the part below the lid,
/// since the lid moves and is drawn apart (R223, R681). `None` for a model
/// that is drawn as its outline.
///
/// # Panics
///
/// When the schema lacks a key the model reads.
pub(crate) fn drawn_shape(
  model: BlockModel,
  props: &[PropertySpec],
  values: &[u8],
) -> Option<Vec<[u8; 6]>> {
  let get = |key: PropertyKey| -> u8 { value(props, values, key) };
  match model {
    BlockModel::Chest => {
      let footprint = chest_footprint(
        get(PropertyKey::HorizontalFacing),
        ChestType::from_index(get(PropertyKey::ChestType)),
      );
      Some(vec![chest_box(footprint, CHEST_BODY_HEIGHT)])
    }
    BlockModel::ShulkerBox => {
      let facing = get(PropertyKey::Facing);
      Some(SHULKER_BASE.map(|b| tipped(b, facing)).to_vec())
    }
    _ => None,
  }
}

/// The box `b` of a body that points up, for the same body when it points to
/// `facing`, a `Direction` index (R681). The body must look the same from
/// all four sides, since only its top is told where to go.
///
/// # Panics
///
/// When `facing` is above 5, which the key never gives.
fn tipped(b: [u8; 6], facing: u8) -> [u8; 6] {
  let [x0, low, z0, x1, high, z1] = b;
  let (far_low, far_high) = (FULL - high, FULL - low);
  match facing {
    0 => [x0, far_low, z0, x1, far_high, z1],
    1 => b,
    2 => [x0, z0, far_low, x1, z1, far_high],
    3 => [x0, z0, low, x1, z1, high],
    4 => [far_low, x0, z0, far_high, x1, z1],
    5 => [low, x0, z0, high, x1, z1],
    _ => panic!("a facing is 0 to 5, not {facing}"),
  }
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
    BlockModel::Cube | BlockModel::Column | BlockModel::Piston => {
      same(vec![FULL_BOX])
    }
    BlockModel::PistonHead => {
      let (plate, pole) = piston_head_boxes(get(PropertyKey::Facing));
      same(vec![plate, pole])
    }
    BlockModel::Cross => {
      let (lo, hi, h) = PLANT;
      (Vec::new(), vec![[lo, 0, lo, hi, h, hi]])
    }
    BlockModel::HangingPlant => (Vec::new(), vec![HANGING_PLANT]),
    BlockModel::HangingBlossom => (Vec::new(), vec![HANGING_BLOSSOM]),
    BlockModel::Strand => (Vec::new(), vec![STRAND]),
    BlockModel::ChorusPost => {
      let (lo, hi) = CHORUS_POST;
      (Vec::new(), vec![[lo, 0, lo, hi, FULL, hi]])
    }
    BlockModel::Campfire => {
      same(vec![[0, 0, 0, FULL, CAMPFIRE_HEIGHT, FULL]])
    }
    BlockModel::DecoratedPot => {
      let (lo, hi) = POT_FOOTPRINT;
      same(vec![[lo, 0, lo, hi, FULL, hi]])
    }
    BlockModel::CrystalCluster => (Vec::new(), vec![CRYSTAL_CLUSTER]),
    BlockModel::CrystalLarge => (Vec::new(), vec![CRYSTAL_LARGE]),
    BlockModel::CrystalMedium => (Vec::new(), vec![CRYSTAL_MEDIUM]),
    BlockModel::CrystalSmall => (Vec::new(), vec![CRYSTAL_SMALL]),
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
      if get(PropertyKey::Open) == 1 {
        // R625: the open passage has no collision (L1555). A look, an arrow
        // or a creature's sight meets the two leaves only.
        (Vec::new(), open_gate_leaves(facing, top))
      } else {
        let collision = vec![gate_leaf(facing, BARRIER_HEIGHT)];
        (collision, vec![gate_leaf(facing, top)])
      }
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
    // R300: no collision (L1565); the outline is a small box centred in the
    // cell (L1565). APPROX: the box size is ours, the spec gives none.
    BlockModel::RedstoneWire => (Vec::new(), vec![REDSTONE_WIRE_OUTLINE]),
    // R302: a plate has no collision (L1565) and one outline box (L1562).
    BlockModel::PressurePlate | BlockModel::WeightedPressurePlate => {
      (Vec::new(), vec![PRESSURE_PLATE_OUTLINE])
    }
    // R304: a diode is a 2 high slab with no collision (APPROX).
    BlockModel::Diode => (Vec::new(), vec![DIODE_OUTLINE]),
    // R310: a rail has no collision (L1565) and one small flat outline box.
    BlockModel::Rail => (Vec::new(), vec![RAIL_OUTLINE]),
    // R311: a tripwire string is a thin box along its axis, with no
    // collision (L1565; the size is APPROX).
    BlockModel::Tripwire => {
      let outline = if get(PropertyKey::HorizontalAxis) == 0 {
        TRIPWIRE_X_OUTLINE
      } else {
        TRIPWIRE_Z_OUTLINE
      };
      (Vec::new(), vec![outline])
    }
    // R311: a tripwire hook is a small box on its attach face, with no
    // collision (L1565; the size is APPROX).
    BlockModel::TripwireHook => (
      Vec::new(),
      hook_boxes(
        get(PropertyKey::AttachFace),
        get(PropertyKey::HorizontalFacing),
      ),
    ),
    // R372: a door's panel is the collision and the outline (L1554). It
    // lies behind the facing when closed, and on the hinge side when open.
    BlockModel::Door => same(vec![door_panel(
      get(PropertyKey::HorizontalFacing),
      get(PropertyKey::Hinge),
      get(PropertyKey::Open) == 1,
    )]),
    // R373: a trapdoor's panel is the collision and the outline (L1554). It
    // lies flat in its half when closed, and stands on its facing side when
    // open (L1657).
    BlockModel::Trapdoor => same(vec![trapdoor_panel(
      get(PropertyKey::HorizontalFacing),
      get(PropertyKey::Half),
      get(PropertyKey::Open) == 1,
    )]),
    // R374: a standing sign is its post and its board, turned by the quarter
    // turn of its rotation (L1520). Its collision is none (L1667, by the
    // row's `CollisionRule::Empty`).
    BlockModel::StandingSign => {
      same(standing_sign(get(PropertyKey::Rotation)))
    }
    // R374: a wall sign and a wall hanging sign are boards against the wall
    // behind their facing (L1667), at different heights (APPROX).
    BlockModel::WallSign => same(vec![wall_board(
      get(PropertyKey::HorizontalFacing),
      SIGN_WALL_BOARD,
    )]),
    BlockModel::WallHangingSign => same(vec![wall_board(
      get(PropertyKey::HorizontalFacing),
      SIGN_HANGING_BOARD,
    )]),
    // R374: a ceiling hanging sign is one board hung in its cell. Its chains
    // and its attachment are not drawn (gap, R374).
    BlockModel::HangingSign => same(vec![hanging_board()]),
    // R375: a standing banner is its post and its board, turned by the
    // quarter turn of its rotation (L1520). Its collision is none (APPROX).
    BlockModel::StandingBanner => {
      same(standing_banner(get(PropertyKey::Rotation)))
    }
    // R375: a wall banner is a board against the wall behind its facing.
    BlockModel::WallBanner => same(vec![wall_board(
      get(PropertyKey::HorizontalFacing),
      BANNER_WALL_BOARD,
    )]),
    // R376: the coral plant and fan have no collision (L1561 gives no coral
    // size, so the boxes are APPROX); the wall fan is a plate on its wall.
    BlockModel::CoralPlant => (Vec::new(), CORAL_PLANT_BOXES.to_vec()),
    BlockModel::CoralFan => (Vec::new(), CORAL_FAN_PLATES.to_vec()),
    BlockModel::CoralWallFan => (
      Vec::new(),
      vec![wall_board(
        get(PropertyKey::HorizontalFacing),
        CORAL_WALL_PLATE,
      )],
    ),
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
    // R301: a lever and a button have no collision (APPROX, L1564 names
    // slim custom shapes but no collision).
    BlockModel::Lever => (
      Vec::new(),
      lever_boxes(
        get(PropertyKey::AttachFace),
        get(PropertyKey::HorizontalFacing),
      ),
    ),
    BlockModel::Button => (
      Vec::new(),
      button_boxes(
        get(PropertyKey::AttachFace),
        get(PropertyKey::HorizontalFacing),
        get(PropertyKey::Powered) == 1,
      ),
    ),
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
    BlockModel::Scaffolding => scaffolding(),
    BlockModel::Bed => same(vec![[0, 0, 0, FULL, BED_HEIGHT, FULL]]),
    BlockModel::Chest => {
      let footprint = chest_footprint(
        get(PropertyKey::HorizontalFacing),
        ChestType::from_index(get(PropertyKey::ChestType)),
      );
      // The whole chest with its lid, so that a look at the lid meets it
      // (R682). The mesh draws the body only (`drawn_shape`).
      same(vec![chest_box(footprint, CHEST_HEIGHT)])
    }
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
    BlockModel::Vine | BlockModel::Multiface => {
      let faces = [
        get(PropertyKey::Up) == 1,
        get(PropertyKey::North) == 1,
        get(PropertyKey::East) == 1,
        get(PropertyKey::South) == 1,
        get(PropertyKey::West) == 1,
      ];
      let mut panels = vine(faces);
      // R680: a sculk vein lies on the floor of its cell too.
      if model == BlockModel::Multiface && get(PropertyKey::Down) == 1 {
        panels.push([0, 0, 0, FULL, VINE, FULL]);
      }
      (Vec::new(), panels)
    }
    BlockModel::Candle => (Vec::new(), candles(get(PropertyKey::Candles))),
    BlockModel::SeaPickle => {
      (Vec::new(), pickles(get(PropertyKey::Pickles)))
    }
    BlockModel::TurtleEgg => (Vec::new(), eggs(get(PropertyKey::Eggs))),
    BlockModel::Frogspawn => (Vec::new(), vec![FROGSPAWN]),
    BlockModel::LilyPad => {
      let (lo, hi, h) = LILY_PAD;
      same(vec![[lo, 0, lo, hi, h, hi]])
    }
    BlockModel::Cocoa => same(vec![cocoa(
      get(PropertyKey::HorizontalFacing),
      get(PropertyKey::Age),
    )]),
    BlockModel::SculkSensor => {
      same(vec![[0, 0, 0, FULL, SCULK_SENSOR_HEIGHT, FULL]])
    }
    BlockModel::Composter => same(composter_walls()),
    // R681: base and lid together, whichever way the box opens. The mesh
    // draws the base only (`drawn_shape`).
    BlockModel::ShulkerBox => same(vec![FULL_BOX]),
    BlockModel::Cake => {
      let (lo, hi) = CAKE_FOOTPRINT;
      let bites = get(PropertyKey::Bites);
      same(vec![[lo, 0, lo, hi - CAKE_BITE * bites, CAKE_HEIGHT, hi]])
    }
    BlockModel::CandleCake => {
      // The cake collides; the candle on its top adds to the outline only.
      let (lo, hi) = CAKE_FOOTPRINT;
      let cake = [lo, 0, lo, hi, CAKE_HEIGHT, hi];
      let end = CANDLE_CAKE_LO + CANDLE_SIDE;
      let candle = [
        CANDLE_CAKE_LO,
        CAKE_HEIGHT,
        CANDLE_CAKE_LO,
        end,
        CAKE_HEIGHT + CANDLE_HEIGHT,
        end,
      ];
      (vec![cake], vec![cake, candle])
    }
    BlockModel::FlowerPot => {
      let (lo, hi) = FLOWER_POT_FOOTPRINT;
      same(vec![[lo, 0, lo, hi, FLOWER_POT_HEIGHT, hi]])
    }
    BlockModel::Anvil => same(anvil(get(PropertyKey::HorizontalFacing))),
    BlockModel::EnchantingTable => same(vec![ENCHANTING_TABLE_BOX]),
    BlockModel::Cauldron => same(cauldron_boxes()),
    BlockModel::BrewingStand => same(brewing_stand_boxes()),
    BlockModel::Hopper => same(hopper_boxes(get(PropertyKey::HopperFacing))),
    BlockModel::Lectern => same(lectern_boxes()),
    BlockModel::Bell => same(vec![BELL_BOX]),
    BlockModel::Pedestal => {
      same(vec![PEDESTAL_BASE, PEDESTAL_SHAFT, PEDESTAL_PLATE])
    }
    BlockModel::Brazier => same(brazier_boxes()),
    // R600: the hook of the great wings stops nobody.
    BlockModel::WingMount => {
      (Vec::new(), mount_boxes(get(PropertyKey::HorizontalFacing)))
    }
    // R600: one walks through the wheel and is stopped by the post.
    BlockModel::Helm => {
      let post = vec![HELM_FOOT, HELM_POST];
      let mut all = post.clone();
      all.extend(helm_wheel(get(PropertyKey::HorizontalFacing)));
      (post, all)
    }
    // R632: an open gate stops neither a body nor an arrow nor the aim.
    BlockModel::WingGate => {
      if get(PropertyKey::Open) == 1 {
        same(Vec::new())
      } else {
        let along = get(PropertyKey::HorizontalAxis);
        same(vec![upright_pane(along, WING_GATE_LEAF)])
      }
    }
    // R695: as the wing gate. The wall runs across the way to the arena, so
    // along x (0) when that lies in the north or the south.
    BlockModel::TallyGate => {
      if get(PropertyKey::Open) == 1 {
        same(Vec::new())
      } else {
        let along = get(PropertyKey::HorizontalFacing) % 2;
        same(vec![upright_pane(along, TALLY_LEAF)])
      }
    }
    BlockModel::NetherPortal => {
      (Vec::new(), vec![nether_portal(get(PropertyKey::HorizontalAxis))])
    }
    // APPROX, R392, R662: the spec gives no shape for the End Portal, so it
    // reaches from the floor up to its surface, with no collision (L166).
    BlockModel::EndPortal => {
      (Vec::new(), vec![[0, 0, 0, FULL, END_PORTAL_HEIGHT, FULL]])
    }
    BlockModel::EndPortalFrame => {
      let mut boxes = vec![END_FRAME_BOX];
      if get(PropertyKey::Eye) == 1 {
        boxes.push(END_EYE_BOX);
      }
      same(boxes)
    }
    BlockModel::Pointed => same(pointed(
      get(PropertyKey::SpeleothemThickness),
      get(PropertyKey::VerticalDirection),
    )),
  }
}

/// The boxes of a pointed dripstone or sulfur spike (APPROX, R250): four
/// bands of 4 pixels stacked from its attached face, each inset from the
/// sides by the row of `SPELEOTHEM_INSETS` for its thickness. Direction 0
/// is up, attached below; direction 1 is down, attached above.
///
/// # Panics
///
/// When `thickness` is above 4 or `direction` above 1, which the keys
/// never give.
fn pointed(thickness: u8, direction: u8) -> Vec<[u8; 6]> {
  assert!(
    direction <= 1,
    "a speleothem direction is 0 or 1, not {direction}"
  );
  let Some(row) = SPELEOTHEM_INSETS.get(usize::from(thickness)) else {
    panic!("a speleothem thickness is 0 to 4, not {thickness}");
  };
  (0..4_u8)
    .map(|band| {
      let inset = row[usize::from(band)];
      let rise = band * SPELEOTHEM_BAND;
      let (y0, y1) = if direction == 0 {
        (rise, rise + SPELEOTHEM_BAND)
      } else {
        (FULL - rise - SPELEOTHEM_BAND, FULL - rise)
      };
      [inset, y0, inset, FULL - inset, y1, FULL - inset]
    })
    .collect()
}

/// The pane of a Nether Portal along `axis` (0 is x, 1 is z): 4 thick and
/// centred, from 6 to 10 across the other horizontal axis (R249, the
/// portal model of the certified texture data).
///
/// # Panics
///
/// When `axis` is above 1, which the `HorizontalAxis` key never gives.
fn nether_portal(axis: u8) -> [u8; 6] {
  upright_pane(axis, NETHER_PORTAL_PANE)
}

/// A pane as wide and as high as its cell along `axis` (0 is x, 1 is z),
/// between `lo` and `hi` across the other horizontal axis.
///
/// # Panics
///
/// When `axis` is above 1, which the `HorizontalAxis` key never gives.
fn upright_pane(axis: u8, (lo, hi): (u8, u8)) -> [u8; 6] {
  match axis {
    0 => [0, 0, lo, FULL, FULL, hi],
    1 => [lo, 0, 0, hi, FULL, FULL],
    _ => panic!("a horizontal axis is 0 or 1, not {axis}"),
  }
}

/// The same boxes for collision and outline.
fn same(boxes: Vec<[u8; 6]>) -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
  (boxes.clone(), boxes)
}

/// The boxes of `count` candles, one 2 by 6 by 2 box each (R235).
///
/// # Panics
///
/// When `count` is outside 1 to 4.
fn candles(count: u8) -> Vec<[u8; 6]> {
  assert!(
    (1..=4).contains(&count),
    "a candle block holds 1 to 4 candles, got {count}"
  );
  let side = CANDLE_SIDE;
  CANDLE_CORNERS[usize::from(count) - 1]
    .iter()
    .map(|&(x, z)| [x, 0, z, x + side, CANDLE_HEIGHT, z + side])
    .collect()
}

/// The boxes of `count` sea pickles (R238).
///
/// # Panics
///
/// When `count` is outside 1 to 4.
fn pickles(count: u8) -> Vec<[u8; 6]> {
  assert!(
    (1..=4).contains(&count),
    "a sea pickle block holds 1 to 4 pickles, got {count}"
  );
  let height = match count {
    1 => PICKLE_HEIGHT_ONE,
    _ => PICKLE_HEIGHT_MANY,
  };
  cluster(PICKLE_CORNERS[usize::from(count) - 1], PICKLE_SIDE, height)
}

/// The boxes of `count` turtle eggs (R238).
///
/// # Panics
///
/// When `count` is outside 1 to 4.
fn eggs(count: u8) -> Vec<[u8; 6]> {
  assert!(
    (1..=4).contains(&count),
    "a turtle egg block holds 1 to 4 eggs, got {count}"
  );
  cluster(EGG_CORNERS[usize::from(count) - 1], EGG_SIDE, EGG_HEIGHT)
}

/// One square box of `side` by `height` by `side` at each lower corner.
fn cluster(corners: &[(u8, u8)], side: u8, height: u8) -> Vec<[u8; 6]> {
  corners
    .iter()
    .map(|&(x, z)| [x, 0, z, x + side, height, z + side])
    .collect()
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

/// Scaffolding boxes (L1751): the top plate, and four corner posts that
/// stand under it. The collision is the plate alone (R230, APPROX).
/// The boxes of a tripwire hook (R311). `attach` is the `AttachFace` index
/// and `facing` the `HorizontalFacing` index. A wall hook sits against its
/// wall, and a floor or ceiling hook is a low or high box (APPROX).
fn hook_boxes(attach: u8, facing: u8) -> Vec<[u8; 6]> {
  let (lo, hi) = HOOK_LATERAL;
  match attach {
    0 => vec![[lo, 0, lo, hi, HOOK_FLOOR_HEIGHT, hi]],
    2 => vec![[lo, FULL - HOOK_FLOOR_HEIGHT, lo, hi, FULL, hi]],
    _ => {
      let (ylo, yhi) = HOOK_SPAN;
      vec![against(opposite(facing), HOOK_DEPTH, lo, hi, ylo, yhi)]
    }
  }
}

/// The boxes of a lever (R301). `attach` is the `AttachFace` index and
/// `facing` the `HorizontalFacing` index, which for a wall mount points
/// away from the wall. A floor or ceiling lever has no facing shape
/// (APPROX).
fn lever_boxes(attach: u8, facing: u8) -> Vec<[u8; 6]> {
  let (lo, hi) = LEVER_PLATE;
  let (hlo, hhi) = LEVER_HANDLE;
  match attach {
    // Floor: the plate on the floor, the handle standing on it.
    0 => vec![
      [lo, 0, lo, hi, LEVER_PLATE_DEPTH, hi],
      [hlo, LEVER_PLATE_DEPTH, hlo, hhi, LEVER_HANDLE_REACH, hhi],
    ],
    // Ceiling: the mirror of the floor.
    2 => vec![
      [lo, FULL - LEVER_PLATE_DEPTH, lo, hi, FULL, hi],
      [
        hlo,
        FULL - LEVER_HANDLE_REACH,
        hlo,
        hhi,
        FULL - LEVER_PLATE_DEPTH,
        hhi,
      ],
    ],
    // Wall: the plate on the wall, the handle leaning out from it.
    _ => {
      let side = opposite(facing);
      vec![
        against(side, LEVER_PLATE_DEPTH, lo, hi, lo, hi),
        against(side, LEVER_HANDLE_DEPTH, hlo, hhi, lo, LEVER_HANDLE_REACH),
      ]
    }
  }
}

/// The boxes of a button (R301): 6 wide, 4 deep unpressed and 2 deep
/// pressed on a wall (L1564). A floor or ceiling button has the same
/// footprint and a height of 2 unpressed or 1 pressed (APPROX).
fn button_boxes(attach: u8, facing: u8, pressed: bool) -> Vec<[u8; 6]> {
  let (lo, hi) = BUTTON_WIDTH;
  let (zlo, zhi) = BUTTON_FLOOR_DEPTH;
  let (floor_unpressed, floor_pressed) = BUTTON_FLOOR_HEIGHT;
  let floor_height = if pressed {
    floor_pressed
  } else {
    floor_unpressed
  };
  match attach {
    0 => vec![[lo, 0, zlo, hi, floor_height, zhi]],
    2 => vec![[lo, FULL - floor_height, zlo, hi, FULL, zhi]],
    _ => {
      let depth = if pressed {
        BUTTON_PRESSED_DEPTH
      } else {
        BUTTON_DEPTH
      };
      let (ylo, yhi) = BUTTON_SPAN;
      vec![against(opposite(facing), depth, lo, hi, ylo, yhi)]
    }
  }
}

fn scaffolding() -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
  let top = FULL - SCAFFOLD_PLATE;
  let p = SCAFFOLD_POST;
  let plate = [0, top, 0, FULL, FULL, FULL];
  let far = FULL - p;
  let corners = [(0, 0), (far, 0), (0, far), (far, far)];
  let mut outline = vec![plate];
  for (x0, z0) in corners {
    outline.push([x0, 0, z0, x0 + p, top, z0 + p]);
  }
  (vec![plate], outline)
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

/// The two leaves of an open fence gate, `top` high (L1555; R625). Each is
/// half of the shut gate, 8 long, turned by a quarter about the post at its
/// end, so that it reaches from the back of the post toward `facing`. The
/// post is the part of the leaf inside `GATE`. APPROX: the side, the length
/// and the thickness are ours.
fn open_gate_leaves(facing: u8, top: u8) -> Vec<[u8; 6]> {
  let far = FULL - GATE_LEAF_DEPTH;
  let (lo, hi) = if matches!(facing, 0 | 3) {
    (GATE.1 - HALF, GATE.1)
  } else {
    (GATE.0, GATE.0 + HALF)
  };
  if matches!(facing, 0 | 2) {
    vec![
      [0, 0, lo, GATE_LEAF_DEPTH, top, hi],
      [far, 0, lo, FULL, top, hi],
    ]
  } else {
    vec![
      [lo, 0, 0, hi, top, GATE_LEAF_DEPTH],
      [lo, 0, far, hi, top, FULL],
    ]
  }
}

/// The panel box of a door (L1554; R372). A closed panel lies on the face
/// opposite its facing (APPROX, R372: the spec names no side). An open panel
/// swings to the face on its hinge side: the left of the facing is the next
/// face counter-clockwise, and the right is the next face clockwise.
fn door_panel(facing: u8, hinge: u8, open: bool) -> [u8; 6] {
  let side = if !open {
    (facing + 2) % 4
  } else if hinge == 0 {
    (facing + 3) % 4
  } else {
    (facing + 1) % 4
  };
  door_face(side)
}

/// The full-height slab of `DOOR_DEPTH` on the face `side`: 0 is north,
/// 1 east, 2 south, and 3 west (R372).
fn door_face(side: u8) -> [u8; 6] {
  let far = FULL - DOOR_DEPTH;
  match side {
    0 => [0, 0, 0, FULL, FULL, DOOR_DEPTH],
    1 => [far, 0, 0, FULL, FULL, FULL],
    2 => [0, 0, far, FULL, FULL, FULL],
    _ => [0, 0, 0, DOOR_DEPTH, FULL, FULL],
  }
}

/// The panel box of a trapdoor (L1554, L1657; R373). Closed, it lies flat on
/// the floor of its cell for the bottom half (0) and on the ceiling for the
/// top half (1). Open, it stands on its facing side (L1657), the side that
/// `door_face` gives.
fn trapdoor_panel(facing: u8, half: u8, open: bool) -> [u8; 6] {
  if open {
    door_face(facing)
  } else if half == 0 {
    [0, 0, 0, FULL, DOOR_DEPTH, FULL]
  } else {
    [0, FULL - DOOR_DEPTH, 0, FULL, FULL, FULL]
  }
}

/// The boxes of a standing sign (APPROX, R374): a post from the floor and a
/// board across it. The board lies along x for rotations 0 to 3 and 8 to 11,
/// and along z for the others, so only the quarter turns of `rotation` are
/// drawn (gap, R374).
fn standing_sign(rotation: u8) -> Vec<[u8; 6]> {
  let (lo, hi) = SIGN_STRIP;
  let (blo, bhi) = SIGN_BOARD;
  let post = [lo, 0, lo, hi, SIGN_POST_HEIGHT, hi];
  let board = if (rotation / 4).is_multiple_of(2) {
    [0, blo, lo, FULL, bhi, hi]
  } else {
    [lo, blo, 0, hi, bhi, FULL]
  };
  vec![post, board]
}

/// The board of a wall sign (APPROX, R374): a slab 16 wide and `span` high,
/// `SIGN_WALL_DEPTH` thick, on the face of the wall behind `facing`. The
/// wall is on the side opposite the facing (L1667), as the door's panel is.
fn wall_board(facing: u8, span: (u8, u8)) -> [u8; 6] {
  let (lo, hi) = span;
  let t = SIGN_WALL_DEPTH;
  match (facing + 2) % 4 {
    0 => [0, lo, 0, FULL, hi, t],
    1 => [FULL - t, lo, 0, FULL, hi, FULL],
    2 => [0, lo, FULL - t, FULL, hi, FULL],
    _ => [0, lo, 0, t, hi, FULL],
  }
}

/// The board of a ceiling hanging sign (APPROX, R374): 16 wide across the
/// cell, `SIGN_HANGING_BOARD` high, and centred on the strip of a sign.
fn hanging_board() -> [u8; 6] {
  let (lo, hi) = SIGN_STRIP;
  let (blo, bhi) = SIGN_HANGING_BOARD;
  [0, blo, lo, FULL, bhi, hi]
}

/// The boxes of a standing banner (APPROX, R375): a post from the floor and
/// a board across it, turned as a standing sign's board is (R374).
fn standing_banner(rotation: u8) -> Vec<[u8; 6]> {
  let (lo, hi) = BANNER_STRIP;
  let (blo, bhi) = BANNER_BOARD;
  let post = [lo, 0, lo, hi, BANNER_POLE_HEIGHT, hi];
  let board = if (rotation / 4).is_multiple_of(2) {
    [0, blo, lo, FULL, bhi, hi]
  } else {
    [lo, blo, 0, hi, bhi, FULL]
  };
  vec![post, board]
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
fn chest_footprint(facing: u8, t: ChestType) -> [u8; 4] {
  // [x0, z0, x1, z1] in sixteenths: a half reaches to its partner.
  let mut b = [CHEST.0, CHEST.0, CHEST.1, CHEST.1];
  let partner = match t {
    ChestType::Single => return b,
    ChestType::Left => (facing + 1) % 4,
    ChestType::Right => (facing + 3) % 4,
  };
  match partner {
    0 => b[1] = 0,
    1 => b[2] = FULL,
    2 => b[3] = FULL,
    _ => b[0] = 0,
  }
  b
}

/// The box of a chest half with `footprint` and `height`, from the floor.
fn chest_box(footprint: [u8; 4], height: u8) -> [u8; 6] {
  [footprint[0], 0, footprint[1], footprint[2], height, footprint[3]]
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

/// Anvil boxes (APPROX, R243): a base, a column, and a top. The top is 16
/// wide across the facing and 10 deep along it, so the anvil is narrower
/// than a cube. North and South (0 and 2) run the top along X; East and
/// West (1 and 3) run it along Z.
fn anvil(facing: u8) -> Vec<[u8; 6]> {
  let (c0, c1) = ANVIL_COLUMN;
  let column = [c0, ANVIL_BASE[4], c0, c1, ANVIL_TOP_Y, c1];
  let (w0, w1) = ANVIL_TOP_WIDE;
  let (d0, d1) = ANVIL_TOP_DEEP;
  let top = if matches!(facing, 0 | 2) {
    [w0, ANVIL_TOP_Y, d0, w1, FULL, d1]
  } else {
    [d0, ANVIL_TOP_Y, w0, d1, FULL, w1]
  };
  vec![ANVIL_BASE, column, top]
}

/// The plate and the pole of a piston head facing `facing`, a `Direction`
/// index (APPROX, R309). The plate is `PISTON_PLATE` thick on the front of
/// the cell, the full 16 across; the pole is `PISTON_POLE` square, from the
/// plate back to the cell's far side, where the base stands.
///
/// # Panics
///
/// When `facing` is above 5, which the key never gives.
fn piston_head_boxes(facing: u8) -> ([u8; 6], [u8; 6]) {
  let (lo, hi) = PISTON_POLE;
  let t = PISTON_PLATE;
  match facing {
    // Down: the plate on the floor of the cell, the pole up.
    0 => ([0, 0, 0, FULL, t, FULL], [lo, t, lo, hi, FULL, hi]),
    // Up: the plate on the ceiling of the cell, the pole down.
    1 => ([0, FULL - t, 0, FULL, FULL, FULL], [lo, 0, lo, hi, FULL - t, hi]),
    // North: the plate on the north face, the pole toward the south.
    2 => ([0, 0, 0, FULL, FULL, t], [lo, lo, t, hi, hi, FULL]),
    // South: the plate on the south face, the pole toward the north.
    3 => ([0, 0, FULL - t, FULL, FULL, FULL], [lo, lo, 0, hi, hi, FULL - t]),
    // West: the plate on the west face, the pole toward the east.
    4 => ([0, 0, 0, t, FULL, FULL], [t, lo, lo, FULL, hi, hi]),
    // East: the plate on the east face, the pole toward the west.
    5 => ([FULL - t, 0, 0, FULL, FULL, FULL], [0, lo, lo, FULL - t, hi, hi]),
    _ => panic!("a facing is 0 to 5, not {facing}"),
  }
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

/// The four walls of a composter (R231, APPROX): each `COMPOSTER_WALL`
/// thick and as tall as the block, around an open interior. The interior
/// has no floor box, so the block below forms it.
fn composter_walls() -> Vec<[u8; 6]> {
  let t = COMPOSTER_WALL;
  let far = FULL - t;
  vec![
    [0, 0, 0, FULL, FULL, t],
    [0, 0, far, FULL, FULL, FULL],
    [0, 0, 0, t, FULL, FULL],
    [far, 0, 0, FULL, FULL, FULL],
  ]
}

/// The four walls and the floor of a cauldron (R245, APPROX): the walls are
/// `CAULDRON_WALL` thick and as tall as the block, and the floor is as thick
/// as a wall, so the top is open. The floor is the last box.
fn cauldron_boxes() -> Vec<[u8; 6]> {
  let t = CAULDRON_WALL;
  let far = FULL - t;
  vec![
    [0, 0, 0, FULL, FULL, t],
    [0, 0, far, FULL, FULL, FULL],
    [0, 0, 0, t, FULL, FULL],
    [far, 0, 0, FULL, FULL, FULL],
    [0, 0, 0, FULL, t, FULL],
  ]
}

/// The base and the rod of a brewing stand (R245, APPROX placement). The
/// rod stands on the floor of its cell and passes up through the base.
fn brewing_stand_boxes() -> Vec<[u8; 6]> {
  let (blo, bhi, bh) = BREWING_BASE;
  let (rlo, rhi, rh) = BREWING_ROD;
  vec![[blo, 0, blo, bhi, bh, bhi], [rlo, 0, rlo, rhi, rh, rhi]]
}

/// The boxes of a hopper (R246, APPROX): a bowl of four walls and a floor
/// ring around a hole, a funnel of four walls under the hole, and a spout.
/// Facing down (0), the spout is under the funnel. Facing a side (1 to 4:
/// north, south, west, east), the spout leaves the funnel through that side.
///
/// # Panics
///
/// When `facing` is above 4, which the `HopperFacing` key never gives.
fn hopper_boxes(facing: u8) -> Vec<[u8; 6]> {
  let t = HOPPER_WALL;
  let far = FULL - t;
  let (h0, h1) = HOPPER_HOLE;
  let (s0, s1) = HOPPER_SPOUT;
  let low = HOPPER_BOWL_LOW;
  let floor = HOPPER_FLOOR_TOP;
  let f = HOPPER_FUNNEL_LOW;
  let mut boxes = vec![
    [0, low, 0, FULL, FULL, t],
    [0, low, far, FULL, FULL, FULL],
    [0, low, t, t, FULL, far],
    [far, low, t, FULL, FULL, far],
    [t, low, t, far, floor, h0],
    [t, low, h1, far, floor, far],
    [t, low, h0, h0, floor, h1],
    [h1, low, h0, far, floor, h1],
    [h0, f, h0, h1, low, h0 + t],
    [h0, f, h1 - t, h1, low, h1],
    [h0, f, h0 + t, h0 + t, low, h1 - t],
    [h1 - t, f, h0 + t, h1, low, h1 - t],
  ];
  let top = HOPPER_SIDE_TOP;
  boxes.push(match facing {
    0 => [s0, 0, s0, s1, f, s1],
    1 => [s0, f, 0, s1, top, h0],
    2 => [s0, f, h1, s1, top, FULL],
    3 => [0, f, s0, h0, top, s1],
    4 => [h1, f, s0, FULL, top, s1],
    other => panic!("a hopper faces 0 to 4, not {other}"),
  });
  boxes
}

/// The boxes of a brazier (R528, APPROX): a foot, a stem, a bowl floor, and
/// four wall boxes around the bowl. The two north-south walls span the whole
/// width, and the two east-west walls fit between them.
fn brazier_boxes() -> Vec<[u8; 6]> {
  let (t, lo, hi) = BRAZIER_WALL;
  let (bl, bh) = (BRAZIER_FLOOR[0], BRAZIER_FLOOR[3]);
  vec![
    BRAZIER_FOOT,
    BRAZIER_STEM,
    BRAZIER_FLOOR,
    [bl, lo, bl, bh, hi, bl + t],
    [bl, lo, bh - t, bh, hi, bh],
    [bl, lo, bl + t, bl + t, hi, bh - t],
    [bh - t, lo, bl + t, bh, hi, bh - t],
  ]
}

/// The plate and the peg of a wing mount whose room lies toward `facing`,
/// on the wall behind it (R600, APPROX).
fn mount_boxes(facing: u8) -> Vec<[u8; 6]> {
  let wall = opposite(facing);
  [MOUNT_PLATE, MOUNT_PEG]
    .map(|(lo, hi, reach)| against(wall, reach, lo, hi, lo, hi))
    .to_vec()
}

/// The bars and spokes of the wheel of a helm whose steersman stands
/// toward `facing` (R600, APPROX).
fn helm_wheel(facing: u8) -> Vec<[u8; 6]> {
  let (near, far) = HELM_WHEEL;
  HELM_RING
    .map(|((lat0, lat1), (y0, y1))| match facing {
      0 => [lat0, y0, near, lat1, y1, far],
      1 => [FULL - far, y0, lat0, FULL - near, y1, lat1],
      2 => [lat0, y0, FULL - far, lat1, y1, FULL - near],
      3 => [near, y0, lat0, far, y1, lat1],
      _ => panic!("horizontal side {facing} is outside 0..=3"),
    })
    .to_vec()
}

/// The boxes of a lectern (R246, APPROX): a base, a post, and a book rest.
fn lectern_boxes() -> Vec<[u8; 6]> {
  vec![LECTERN_BASE, LECTERN_POST, LECTERN_REST]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r528_a_pedestal_has_a_base_a_shaft_and_a_plate_with_a_full_top() {
    let (collision, outline) =
      model_shapes(BlockModel::Pedestal, &[], &[]);
    assert_eq!(collision, outline, "the boxes collide as they show");
    assert_eq!(collision.len(), 3, "base, shaft, plate");
    let top = collision.iter().map(|b| b[4]).max();
    assert_eq!(top, Some(FULL), "the top is the full height of the cell");
    let bottom = collision.iter().map(|b| b[1]).min();
    assert_eq!(bottom, Some(0), "it stands on the floor of its cell");
  }

  #[test]
  fn r528_a_brazier_is_a_bowl_on_a_stem_inside_its_cell() {
    let (collision, outline) =
      model_shapes(BlockModel::Brazier, &[], &[]);
    assert_eq!(collision, outline, "the boxes collide as they show");
    assert_eq!(collision.len(), 7, "foot, stem, floor, four walls");
    for b in &collision {
      assert!(b[0] < b[3] && b[1] < b[4] && b[2] < b[5], "{b:?} is empty");
      assert!(b[3] <= FULL && b[4] <= FULL && b[5] <= FULL, "{b:?}");
    }
    let top = collision.iter().map(|b| b[4]).max();
    assert_eq!(top, Some(13), "the bowl is lower than the cell");
  }

  #[test]
  fn r600_a_wing_mount_hangs_on_the_wall_behind_its_facing() {
    let spec = PropertySpec::HORIZONTAL_FACING;
    // Toward the east: the wall is the west one, at x 0.
    let (collision, east) = model_shapes(BlockModel::WingMount, spec, &[1]);
    assert!(collision.is_empty(), "it stops nobody");
    assert_eq!(east, vec![[0, 5, 5, 2, 11, 11], [0, 7, 7, 6, 9, 9]]);
    // Toward the north: the wall is the south one, at z 16.
    let (_, north) = model_shapes(BlockModel::WingMount, spec, &[0]);
    assert_eq!(north, vec![[5, 5, 14, 11, 11, 16], [7, 7, 10, 9, 9, 16]]);
  }

  #[test]
  fn r600_the_wheel_of_a_helm_stands_before_its_post_on_every_side() {
    let spec = PropertySpec::HORIZONTAL_FACING;
    for facing in 0..4 {
      let (post, all) = model_shapes(BlockModel::Helm, spec, &[facing]);
      assert_eq!(post, vec![HELM_FOOT, HELM_POST], "facing {facing}");
      assert_eq!(all.len(), 10, "foot, post, four bars, four spokes");
      for b in &all[2..] {
        assert!(b[0] < b[3] && b[1] < b[4] && b[2] < b[5], "{b:?} empty");
        // The wheel lies between 4 and 6 from the face of the steersman.
        let span = match facing {
          0 => (b[2], b[5]),
          1 => (FULL - b[3], FULL - b[0]),
          2 => (FULL - b[5], FULL - b[2]),
          _ => (b[0], b[3]),
        };
        assert_eq!(span, HELM_WHEEL, "facing {facing}, {b:?}");
      }
    }
  }

  #[test]
  fn r632_a_shut_gate_is_a_pane_in_the_wall_and_an_open_one_is_nothing() {
    let spec = PropertySpec::WING_GATE;
    for cell in 0..9 {
      for lit in 0..2 {
        let shapes = |axis, open| {
          model_shapes(BlockModel::WingGate, spec, &[axis, cell, open, lit])
        };
        let along_x = vec![[0, 0, 6, 16, 16, 10]];
        assert_eq!(shapes(0, 0), (along_x.clone(), along_x));
        let along_z = vec![[6, 0, 0, 10, 16, 16]];
        assert_eq!(shapes(1, 0), (along_z.clone(), along_z));
        assert_eq!(shapes(0, 1), (vec![], vec![]), "cell {cell}");
        assert_eq!(shapes(1, 1), (vec![], vec![]), "cell {cell}");
      }
    }
  }

  #[test]
  fn r695_a_shut_tally_gate_is_a_pane_of_8_and_an_open_one_is_nothing() {
    let spec = PropertySpec::TALLY_GATE;
    // North, east, south, west: the side of the arena.
    let along_x = vec![[0, 0, 4, 16, 16, 12]];
    let along_z = vec![[4, 0, 0, 12, 16, 16]];
    let panes = [&along_x, &along_z, &along_x, &along_z];
    for (facing, pane) in (0_u8..).zip(panes) {
      for cell in 0..12 {
        for marks in 1..=5 {
          let shapes = |open| {
            let values = [facing, cell, marks, open];
            model_shapes(BlockModel::TallyGate, spec, &values)
          };
          assert_eq!(shapes(0), (pane.clone(), pane.clone()), "{facing}");
          assert_eq!(shapes(1), (vec![], vec![]), "{facing}, {cell}");
        }
      }
    }
    // A body leaning on it stays out of its cell with its middle.
    let (lo, _) = TALLY_LEAF;
    let half_a_body = 0.3;
    assert!(f64::from(lo) / 16.0 < half_a_body);
    assert!(f64::from(WING_GATE_LEAF.0) / 16.0 > half_a_body);
  }

  #[test]
  fn r302_a_pressure_plate_is_14_by_14_and_one_high_with_no_collision() {
    let (collision, outline) = model_shapes(
      BlockModel::PressurePlate,
      PropertySpec::PRESSURE_PLATE,
      &[0],
    );
    assert!(collision.is_empty(), "no collision (L1565)");
    assert_eq!(outline, vec![[1, 0, 1, 15, 1, 15]], "L1562");
    let (_, weighted) = model_shapes(
      BlockModel::WeightedPressurePlate,
      PropertySpec::WEIGHTED_PRESSURE_PLATE,
      &[7],
    );
    assert_eq!(weighted, outline, "the weighted plates share the shape");
  }

  #[test]
  fn r310_a_rail_is_a_flat_box_with_no_collision() {
    let (collision, outline) =
      model_shapes(BlockModel::Rail, PropertySpec::RAIL, &[0]);
    assert!(collision.is_empty(), "no collision (L1565)");
    assert_eq!(outline, vec![[2, 0, 2, 14, 1, 14]], "APPROX: 12 by 1");
  }

  #[test]
  fn r311_a_tripwire_string_is_a_thin_box_along_its_axis() {
    let wire = PropertySpec::TRIPWIRE;
    let (collision, x) =
      model_shapes(BlockModel::Tripwire, wire, &[0, 0, 0, 0]);
    assert!(collision.is_empty(), "no collision (L1565)");
    assert_eq!(x, vec![[0, 1, 7, 16, 3, 9]], "APPROX: long along x");
    let (_, z) = model_shapes(BlockModel::Tripwire, wire, &[1, 0, 0, 0]);
    assert_eq!(z, vec![[7, 1, 0, 9, 3, 16]], "APPROX: long along z");
  }

  #[test]
  fn r311_a_tripwire_hook_is_a_box_on_its_wall_with_no_collision() {
    // Facing east puts the wall on the west side (L1564, APPROX).
    assert_eq!(hook_boxes(1, 1), vec![[0, 5, 6, 4, 11, 10]]);
    assert_eq!(hook_boxes(0, 1), vec![[6, 0, 6, 10, 4, 10]]);
    assert_eq!(hook_boxes(2, 1), vec![[6, 12, 6, 10, 16, 10]]);
  }

  #[test]
  fn issue_torch_wall_box_touches_the_attached_face() {
    // The wall is opposite the facing, as in the other wall tests:
    // facing north puts it on the south side (L1564, APPROX).
    for facing in 0u8..4 {
      let (_, outline) = model_shapes(
        BlockModel::WallTorch,
        PropertySpec::HORIZONTAL_FACING,
        &[facing],
      );
      let b = outline[0];
      let touches = match opposite(facing) {
        0 => b[2] == 0,
        1 => b[3] == FULL,
        2 => b[5] == FULL,
        _ => b[0] == 0,
      };
      assert!(touches, "facing {facing}: box {b:?} is off its wall");
    }
  }

  #[test]
  fn r304_a_diode_is_a_2_high_slab_with_no_collision() {
    let (collision, outline) =
      model_shapes(BlockModel::Diode, PropertySpec::REPEATER, &[0, 0, 1]);
    assert!(collision.is_empty(), "no collision (APPROX)");
    assert_eq!(outline, vec![[0, 0, 0, 16, 2, 16]], "APPROX: 2 high");
    let values = &[1, 0, 0, 9];
    let (_, comparator) =
      model_shapes(BlockModel::Diode, PropertySpec::COMPARATOR, values);
    assert_eq!(comparator, outline, "the diodes share the shape");
  }

  #[test]
  fn r301_a_wall_button_is_6_wide_and_4_deep_unpressed() {
    // Facing north puts the wall on the south side (L1564).
    assert_eq!(button_boxes(1, 0, false), vec![[5, 6, 12, 11, 10, 16]]);
    assert_eq!(button_boxes(1, 0, true), vec![[5, 6, 14, 11, 10, 16]]);
  }

  #[test]
  fn r301_a_floor_and_ceiling_button_sit_on_their_face() {
    assert_eq!(button_boxes(0, 0, false), vec![[5, 0, 6, 11, 2, 10]]);
    assert_eq!(button_boxes(0, 0, true), vec![[5, 0, 6, 11, 1, 10]]);
    assert_eq!(button_boxes(2, 0, false), vec![[5, 14, 6, 11, 16, 10]]);
  }

  #[test]
  fn r301_a_wall_lever_is_a_plate_and_a_handle_on_its_wall() {
    // Facing north puts the wall on the south side.
    assert_eq!(
      lever_boxes(1, 0),
      vec![[5, 5, 13, 11, 11, 16], [7, 5, 7, 9, 13, 16]]
    );
  }

  #[test]
  fn r301_a_floor_lever_stands_on_its_plate_and_a_ceiling_one_hangs() {
    assert_eq!(
      lever_boxes(0, 0),
      vec![[5, 0, 5, 11, 3, 11], [7, 3, 7, 9, 13, 9]]
    );
    assert_eq!(
      lever_boxes(2, 0),
      vec![[5, 13, 5, 11, 16, 11], [7, 3, 7, 9, 13, 9]]
    );
  }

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
  fn r680_a_sculk_vein_has_a_panel_on_each_of_its_six_faces() {
    let props = PropertySpec::SCULK_VEIN;
    let boxes = |values: &[u8]| {
      let (c, o) = model_shapes(BlockModel::Multiface, props, values);
      assert!(c.is_empty(), "nobody bumps into a vein");
      o
    };
    assert_eq!(boxes(&[0, 0, 0, 0, 0, 1]), vec![[0, 0, 0, 16, 1, 16]]);
    assert_eq!(boxes(&[1, 0, 0, 0, 0, 0]), vec![[0, 15, 0, 16, 16, 16]]);
    assert_eq!(boxes(&[1; 6]).len(), 6);
    assert!(boxes(&[0; 6]).is_empty());
  }

  #[test]
  fn r252_a_chorus_post_is_a_full_height_post_with_no_collision() {
    let (c, o) = model_shapes(BlockModel::ChorusPost, &[], &[]);
    assert!(c.is_empty());
    assert_eq!(o, vec![[6, 0, 6, 10, 16, 10]]);
  }

  #[test]
  fn r252_a_chorus_flower_grows_from_two_to_sixteen_high() {
    let props = PropertySpec::AGE_5;
    let (c, o) = model_shapes(BlockModel::Stem, props, &[0]);
    assert!(c.is_empty());
    assert_eq!(o, vec![[7, 0, 7, 9, 2, 9]]);
    let (_, o) = model_shapes(BlockModel::Stem, props, &[5]);
    assert_eq!(o, vec![[7, 0, 7, 9, 16, 9]]);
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
  fn r228_a_sculk_sensor_is_a_low_box_on_the_floor() {
    let (c, o) =
      state_shapes(BlockModel::SculkSensor, CollisionRule::Model, &[], &[]);
    assert_eq!(o, vec![[0, 0, 0, 16, 2, 16]]);
    assert_eq!(c, o);
  }

  #[test]
  fn r231_a_composter_is_four_walls_around_an_open_middle() {
    let props = [PropertySpec::new(PropertyKey::Level, 0, 8, 0)];
    let (c, o) = model_shapes(BlockModel::Composter, &props, &[0]);
    assert_eq!(o.len(), 4, "one box per wall");
    assert_eq!(c, o, "the walls are the collision too");
    for b in &o {
      assert_eq!((b[1], b[4]), (0, FULL), "each wall is full height");
      let covers_middle = b[0] <= 8 && 8 < b[3] && b[2] <= 8 && 8 < b[5];
      assert!(!covers_middle, "the middle is open: {b:?}");
    }
  }

  #[test]
  fn r230_scaffolding_collides_only_on_its_top_plate() {
    let props = [PropertySpec::flag(PropertyKey::Waterlogged, false)];
    let (c, o) = model_shapes(BlockModel::Scaffolding, &props, &[0]);
    assert_eq!(c, vec![[0, 14, 0, 16, 16, 16]]);
    assert_eq!(o.len(), 5, "the plate and four corner posts");
    assert!(o.contains(&[0, 14, 0, 16, 16, 16]));
    let posts = [
      [0, 0, 0, 2, 14, 2],
      [14, 0, 0, 16, 14, 2],
      [0, 0, 14, 2, 14, 16],
      [14, 0, 14, 16, 14, 16],
    ];
    for post in posts {
      assert!(o.contains(&post), "missing post {post:?}");
    }
  }

  #[test]
  fn spec_4_3_height_rule_replaces_collision_only() {
    let (c, o) =
      state_shapes(BlockModel::Cube, CollisionRule::Height(14), &[], &[]);
    assert_eq!(c, vec![[0, 0, 0, 16, 14, 16]]);
    assert_eq!(o, vec![FULL_BOX]);
  }

  #[test]
  fn r235_one_candle_is_a_2_by_6_box_in_the_middle() {
    let props = [PropertySpec::new(PropertyKey::Candles, 1, 4, 1)];
    let (c, o) = model_shapes(BlockModel::Candle, &props, &[1]);
    assert!(c.is_empty(), "candles have no collision");
    assert_eq!(o, vec![[7, 0, 7, 9, 6, 9]]);
  }

  #[test]
  fn r681_a_shulker_box_is_met_as_a_whole_cell_and_drawn_as_its_base() {
    let props = [PropertySpec::new(PropertyKey::Facing, 0, 5, 1)];
    for facing in 0..6_u8 {
      let model = BlockModel::ShulkerBox;
      let rule = CollisionRule::Model;
      let (c, o) = state_shapes(model, rule, &props, &[facing]);
      assert_eq!(c, vec![FULL_BOX], "the whole cell collides");
      assert_eq!(o, vec![FULL_BOX], "and a look meets it on every side");
      let drawn = drawn_shape(model, &props, &[facing]).expect("a base");
      // The base fills the half of the cell that the lid moves away from.
      let axis = usize::from(facing_axis(facing));
      let up = facing % 2 == 1;
      let low = drawn.iter().map(|b| b[axis]).min().expect("four boxes");
      let high = drawn.iter().map(|b| b[axis + 3]).max().expect("four");
      let half = if up { (0, HALF) } else { (HALF, FULL) };
      assert_eq!((low, high), half, "facing {facing}");
      let volume: u32 = drawn
        .iter()
        .map(|b| {
          (0..3).map(|a| u32::from(b[a + 3] - b[a])).product::<u32>()
        })
        .sum();
      assert_eq!(volume, 16 * 16 * 4 + (16 * 16 - 4 * 4 * 4) * 4);
    }
  }

  #[test]
  fn r681_the_plate_of_the_base_lies_on_what_the_box_was_set_against() {
    let props = [PropertySpec::new(PropertyKey::Facing, 0, 5, 1)];
    let plates = [
      [0, 12, 0, 16, 16, 16],
      [0, 0, 0, 16, 4, 16],
      [0, 0, 12, 16, 16, 16],
      [0, 0, 0, 16, 16, 4],
      [12, 0, 0, 16, 16, 16],
      [0, 0, 0, 4, 16, 16],
    ];
    for (facing, plate) in (0_u8..).zip(plates) {
      let drawn = drawn_shape(BlockModel::ShulkerBox, &props, &[facing])
        .expect("a base");
      assert_eq!(drawn[0], plate, "facing {facing}");
    }
  }

  #[test]
  fn r682_a_look_at_the_lid_of_a_chest_meets_the_chest() {
    let props = [
      PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0),
      PropertySpec::new(PropertyKey::ChestType, 0, 2, 0),
    ];
    for facing in 0..4_u8 {
      for t in 0..3_u8 {
        let values = [facing, t];
        let (c, o) = model_shapes(BlockModel::Chest, &props, &values);
        assert_eq!(c, o, "the lid is met too");
        assert_eq!(o[0][4], CHEST_HEIGHT);
        let drawn = drawn_shape(BlockModel::Chest, &props, &values)
          .expect("a body");
        assert_eq!(drawn[0][4], CHEST_BODY_HEIGHT);
        assert_eq!(drawn[0][..4], o[0][..4], "over the same floor");
        assert_eq!(drawn[0][5], o[0][5]);
      }
    }
    assert_eq!(drawn_shape(BlockModel::Cube, &[], &[]), None);
  }

  #[test]
  fn r238_sea_pickles_span_4_10_12_and_12_pixels() {
    let props = [PropertySpec::new(PropertyKey::Pickles, 1, 4, 1)];
    let spans: Vec<u8> = (1..=4_u8)
      .map(|count| {
        let (c, o) = model_shapes(BlockModel::SeaPickle, &props, &[count]);
        assert!(c.is_empty(), "sea pickles have no collision");
        let lo = o.iter().map(|b| b[0]).min().expect("a box");
        let hi = o.iter().map(|b| b[3]).max().expect("a box");
        hi - lo
      })
      .collect();
    assert_eq!(spans, vec![4, 10, 12, 12]);
  }

  #[test]
  fn r238_turtle_eggs_span_6_then_14_pixels_and_stay_apart() {
    let props = [PropertySpec::new(PropertyKey::Eggs, 1, 4, 1)];
    let spans: Vec<u8> = (1..=4_u8)
      .map(|count| {
        let (_, o) = model_shapes(BlockModel::TurtleEgg, &props, &[count]);
        assert_eq!(o.len(), usize::from(count), "{count} eggs");
        for (i, a) in o.iter().enumerate() {
          assert_eq!(a[4] - a[1], 7, "each egg is 7 high");
          for b in &o[i + 1..] {
            let apart = a[0] + 6 <= b[0]
              || b[0] + 6 <= a[0]
              || a[2] + 6 <= b[2]
              || b[2] + 6 <= a[2];
            assert!(apart, "{a:?} overlaps {b:?}");
          }
        }
        let lo = o.iter().map(|b| b[0]).min().expect("a box");
        let hi = o.iter().map(|b| b[3]).max().expect("a box");
        hi - lo
      })
      .collect();
    assert_eq!(spans, vec![6, 14, 14, 14]);
  }

  #[test]
  fn r238_frogspawn_is_one_flat_box_with_no_collision() {
    let (c, o) = model_shapes(BlockModel::Frogspawn, &[], &[]);
    assert!(c.is_empty(), "frogspawn has no collision");
    assert_eq!(o, vec![FROGSPAWN]);
    assert_eq!(o[0][4] - o[0][1], 2, "2 high");
  }

  #[test]
  fn r235_candles_add_boxes_that_stay_apart_and_inside_the_cell() {
    let props = [PropertySpec::new(PropertyKey::Candles, 1, 4, 1)];
    for count in 1..=4_u8 {
      let (_, o) = model_shapes(BlockModel::Candle, &props, &[count]);
      assert_eq!(o.len(), usize::from(count), "{count} candles");
      for b in &o {
        assert!(b.iter().all(|&v| v <= 16), "{b:?} leaves the cell");
        assert_eq!(b[4] - b[1], 6, "each candle is 6 high");
      }
      for (i, a) in o.iter().enumerate() {
        for b in &o[i + 1..] {
          let apart = a[0] + 2 <= b[0]
            || b[0] + 2 <= a[0]
            || a[2] + 2 <= b[2]
            || b[2] + 2 <= a[2];
          assert!(apart, "{a:?} overlaps {b:?}");
        }
      }
    }
  }

  #[test]
  fn r239_a_whole_cake_is_14_wide_and_8_high_and_collides_as_it_draws() {
    let props = [PropertySpec::new(PropertyKey::Bites, 0, 6, 0)];
    let (c, o) = model_shapes(BlockModel::Cake, &props, &[0]);
    assert_eq!(o, vec![[1, 0, 1, 15, 8, 15]]);
    assert_eq!(c, o, "the cake collides as it draws");
  }

  #[test]
  fn r239_each_bite_takes_2_pixels_off_the_plus_x_side() {
    let props = [PropertySpec::new(PropertyKey::Bites, 0, 6, 0)];
    for bites in 0..=6_u8 {
      let (_, o) = model_shapes(BlockModel::Cake, &props, &[bites]);
      assert_eq!(o[0][3], 15 - 2 * bites, "{bites} bites");
      assert_eq!((o[0][0], o[0][2], o[0][5]), (1, 1, 15), "{bites} bites");
    }
  }

  #[test]
  fn r239_a_flower_pot_is_a_6_wide_box_standing_in_the_middle() {
    let (c, o) = model_shapes(BlockModel::FlowerPot, &[], &[]);
    assert_eq!(o, vec![[5, 0, 5, 11, 6, 11]]);
    assert_eq!(c, o);
  }

  #[test]
  fn r243_an_anvil_is_a_base_a_column_and_a_top() {
    let (c, o) = model_shapes(
      BlockModel::Anvil,
      PropertySpec::HORIZONTAL_FACING,
      &[0],
    );
    assert_eq!(o.len(), 3, "a base, a column, and a top");
    assert_eq!(o[0], [2, 0, 2, 14, 4, 14], "the base");
    assert_eq!(o[1], [5, 4, 5, 11, 12, 11], "the column");
    assert_eq!(o[2], [0, 12, 3, 16, 16, 13], "the top, along X");
    assert_eq!(c, o, "the collision is the same boxes");
  }

  #[test]
  fn r243_an_anvil_turns_its_top_with_its_facing() {
    let props = PropertySpec::HORIZONTAL_FACING;
    let (_, north) = model_shapes(BlockModel::Anvil, props, &[0]);
    let (_, east) = model_shapes(BlockModel::Anvil, props, &[1]);
    assert_eq!(north[2], [0, 12, 3, 16, 16, 13], "north runs along X");
    assert_eq!(east[2], [3, 12, 0, 13, 16, 16], "east runs along Z");
    assert_eq!(north[0], east[0], "the base does not turn");
    assert_eq!(north[1], east[1], "the column does not turn");
  }

  #[test]
  fn r244_an_enchanting_table_is_a_12_high_box_over_its_cell() {
    let (c, o) = model_shapes(BlockModel::EnchantingTable, &[], &[]);
    assert_eq!(o, vec![[0, 0, 0, 16, 12, 16]], "16 across, 12 high");
    assert_eq!(c, o, "the collision is the same box");
  }

  #[test]
  fn r245_a_cauldron_is_four_walls_and_a_floor_around_an_open_top() {
    let (c, o) = model_shapes(BlockModel::Cauldron, &[], &[]);
    assert_eq!(o.len(), 5, "four walls and a floor");
    assert_eq!(c, o, "the collision is the same boxes");
    for wall in &o[..4] {
      assert_eq!(wall[4], FULL, "each wall rises to the top: {wall:?}");
    }
    let covers = |p: [u8; 3]| {
      o.iter()
        .any(|b| (0..3).all(|a| b[a] <= p[a] && p[a] < b[a + 3]))
    };
    assert!(covers([8, 1, 8]), "the floor is under the middle");
    assert!(!covers([8, 8, 8]), "the middle above the floor is open");
  }

  #[test]
  fn r662_an_end_portal_frame_is_13_high_and_its_eye_stands_on_it() {
    let props = PropertySpec::END_PORTAL_FRAME;
    let (c, o) = model_shapes(BlockModel::EndPortalFrame, props, &[0]);
    assert_eq!(o, vec![[0, 0, 0, 16, 13, 16]]);
    assert_eq!(c, o, "the collision is the same boxes");
    let (c, o) = model_shapes(BlockModel::EndPortalFrame, props, &[1]);
    assert_eq!(o, vec![[0, 0, 0, 16, 13, 16], [4, 13, 4, 12, 16, 12]]);
    assert_eq!(c, o);
    let (c, o) = model_shapes(BlockModel::EndPortal, &[], &[]);
    assert_eq!((c, o), (Vec::new(), vec![[0, 0, 0, 16, 12, 16]]));
  }

  #[test]
  fn r245_a_brewing_stand_is_a_14_wide_base_and_a_2_wide_rod() {
    let (c, o) = model_shapes(BlockModel::BrewingStand, &[], &[]);
    assert_eq!(o, vec![[1, 0, 1, 15, 2, 15], [7, 0, 7, 9, 14, 9]]);
    assert_eq!(c, o, "the collision is the same boxes");
  }

  #[test]
  fn r246_a_hopper_is_a_bowl_a_funnel_and_a_spout_facing_down() {
    let props = PropertySpec::HOPPER;
    let (c, o) = model_shapes(BlockModel::Hopper, props, &[0]);
    assert_eq!(o.len(), 13, "bowl walls, floor, funnel walls, and spout");
    assert_eq!(o.last(), Some(&[6, 0, 6, 10, 4, 10]), "the spout");
    assert_eq!(c, o, "the collision is the same boxes");
    for wall in &o[..4] {
      assert_eq!(wall[4], FULL, "each bowl wall rises to the top");
    }
    let covers = |p: [u8; 3]| {
      o.iter()
        .any(|b| (0..3).all(|a| b[a] <= p[a] && p[a] < b[a + 3]))
    };
    assert!(covers([3, 10, 8]), "the floor ring is under the west side");
    assert!(!covers([8, 10, 8]), "the hole in the floor is open");
    assert!(!covers([8, 12, 8]), "the bowl above the floor is open");
  }

  #[test]
  fn r246_a_hopper_spout_leaves_through_its_facing_side() {
    let props = PropertySpec::HOPPER;
    let (_, north) = model_shapes(BlockModel::Hopper, props, &[1]);
    assert_eq!(north.last(), Some(&[6, 4, 0, 10, 8, 4]), "north");
    let (_, east) = model_shapes(BlockModel::Hopper, props, &[4]);
    assert_eq!(east.last(), Some(&[12, 4, 6, 16, 8, 10]), "east");
    assert_eq!(north[..12], east[..12], "the bowl does not turn");
  }

  #[test]
  #[should_panic(expected = "a hopper faces 0 to 4")]
  fn r246_a_hopper_facing_up_is_refused() {
    let _ =
      model_shapes(BlockModel::Hopper, PropertySpec::HOPPER, &[5]);
  }

  #[test]
  fn r246_a_lectern_is_a_base_a_post_and_a_book_rest() {
    let (c, o) = model_shapes(BlockModel::Lectern, &[], &[]);
    assert_eq!(
      o,
      vec![
        [2, 0, 2, 14, 2, 14],
        [5, 2, 5, 11, 12, 11],
        [0, 12, 0, 16, 14, 16],
      ]
    );
    assert_eq!(c, o, "the collision is the same boxes");
  }

  #[test]
  fn r246_a_bell_is_one_box_centred_in_its_cell() {
    let (c, o) = model_shapes(BlockModel::Bell, &[], &[]);
    assert_eq!(o, vec![[4, 3, 4, 12, 13, 12]]);
    assert_eq!(c, o, "the collision is the same box");
  }

  #[test]
  fn r250_a_base_stands_on_the_floor_and_narrows_upward() {
    let props = PropertySpec::SPELEOTHEM;
    let (c, o) = model_shapes(BlockModel::Pointed, props, &[4, 0]);
    assert_eq!(o.len(), 4, "four bands");
    assert_eq!(o[0], [3, 0, 3, 13, 4, 13], "widest band on the floor");
    assert_eq!(o[3], [6, 12, 6, 10, 16, 10], "narrowest band at the top");
    assert_eq!(c, o, "the collision is the same boxes");
  }

  #[test]
  fn r250_a_spike_hanging_from_above_is_turned_over() {
    let props = PropertySpec::SPELEOTHEM;
    let (_, o) = model_shapes(BlockModel::Pointed, props, &[4, 1]);
    assert_eq!(o[0], [3, 12, 3, 13, 16, 13], "the base is at the top");
    assert_eq!(o[3], [6, 0, 6, 10, 4, 10], "the tip points to the floor");
  }

  #[test]
  fn r250_a_tip_merge_is_a_full_height_column() {
    let props = PropertySpec::SPELEOTHEM;
    let (_, o) = model_shapes(BlockModel::Pointed, props, &[0, 0]);
    assert!(o.iter().all(|b| b[0] == 5 && b[3] == 11), "{o:?}");
    assert_eq!((o[0][1], o[3][4]), (0, 16), "from floor to top");
  }

  #[test]
  fn r250_every_thickness_narrows_toward_its_free_end() {
    // The boxes run from the attached face to the free end in both
    // directions, so each width is at most the one before it.
    let props = PropertySpec::SPELEOTHEM;
    for thickness in 0..5 {
      for direction in 0..2 {
        let values = [thickness, direction];
        let (_, o) = model_shapes(BlockModel::Pointed, props, &values);
        let widths: Vec<u8> = o.iter().map(|b| b[3] - b[0]).collect();
        assert!(
          widths.windows(2).all(|w| w[1] <= w[0]),
          "thickness {thickness}, direction {direction}: {widths:?}"
        );
      }
    }
  }

  #[test]
  fn r253_a_campfire_is_a_low_box_and_a_pot_is_a_full_height_box() {
    let (c, o) = model_shapes(BlockModel::Campfire, &[], &[]);
    assert_eq!(o, vec![[0, 0, 0, 16, 7, 16]], "APPROX height 7");
    assert_eq!(c, o, "the collision is the same box");
    let (c, o) = model_shapes(BlockModel::DecoratedPot, &[], &[]);
    assert_eq!(o, vec![[2, 0, 2, 14, 16, 14]], "APPROX 12 by 16 by 12");
    assert_eq!(c, o, "the collision is the same box");
  }

  #[test]
  fn r251_a_twisting_vine_strand_is_full_height_with_no_collision() {
    let (c, o) = model_shapes(BlockModel::Strand, &[], &[]);
    assert_eq!(o, vec![[2, 0, 2, 14, 16, 14]]);
    assert!(c.is_empty(), "a strand has no collision");
  }

  #[test]
  fn r251_a_hanging_vine_takes_the_top_half_of_its_cell() {
    let (c, o) = model_shapes(BlockModel::HangingPlant, &[], &[]);
    assert_eq!(o, vec![[0, 8, 0, 16, 16, 16]]);
    assert!(c.is_empty(), "a hanging plant has no collision");
  }

  #[test]
  fn r260_a_candle_cake_collides_as_its_cake_and_draws_the_candle_too() {
    let (c, o) = model_shapes(BlockModel::CandleCake, &[], &[]);
    assert_eq!(c, vec![[1, 0, 1, 15, 8, 15]], "the cake collides");
    assert_eq!(o, vec![[1, 0, 1, 15, 8, 15], [7, 8, 7, 9, 14, 9]]);
  }

  #[test]
  fn r260_the_candle_of_a_candle_cake_stands_centred_on_the_cake_top() {
    let (_, o) = model_shapes(BlockModel::CandleCake, &[], &[]);
    let candle = o[1];
    assert_eq!(candle[1], 8, "it stands on the cake top");
    assert_eq!(candle[4] - candle[1], 6, "6 high, as a candle (L1561)");
    assert_eq!(candle[3] - candle[0], 2, "2 wide, as a candle (L1561)");
    assert_eq!(candle[0] + candle[3], 16, "centred on x");
    assert_eq!(candle[2] + candle[5], 16, "centred on z");
    assert!(candle.iter().all(|&v| v <= 16), "inside the cell");
  }

  #[test]
  fn r309_a_piston_head_facing_north_has_a_plate_on_its_north_face() {
    let (plate, pole) = piston_head_boxes(2);
    assert_eq!(plate, [0, 0, 0, 16, 16, 4], "4 thick on the north");
    assert_eq!(pole, [6, 6, 4, 10, 10, 16], "the pole runs south");
  }

  #[test]
  fn r309_a_piston_head_turns_its_plate_with_its_facing() {
    let (up, _) = piston_head_boxes(1);
    assert_eq!(up, [0, 12, 0, 16, 16, 16], "the plate on the ceiling");
    let (east, _) = piston_head_boxes(5);
    assert_eq!(east, [12, 0, 0, 16, 16, 16], "the plate on the east");
    let (down, pole) = piston_head_boxes(0);
    assert_eq!(down, [0, 0, 0, 16, 4, 16], "the plate on the floor");
    assert_eq!(pole, [6, 4, 6, 10, 16, 10], "the pole rises from it");
  }

  #[test]
  fn r309_a_piston_is_a_full_cube_and_its_head_collides_as_its_two_boxes() {
    let (c, o) = model_shapes(BlockModel::Piston, &[], &[]);
    assert_eq!(c, vec![[0, 0, 0, 16, 16, 16]]);
    assert_eq!(o, c, "the cube, extended or not");
    let props = PropertySpec::PISTON_HEAD;
    let (c, o) = model_shapes(BlockModel::PistonHead, props, &[3, 0]);
    assert_eq!(c.len(), 2, "the plate and the pole");
    assert_eq!(c, o, "the outline is the same two boxes");
  }

  /// The (collision, outline) boxes of a fence gate that faces `facing`
  /// (R625).
  fn gate_boxes(
    facing: u8,
    open: bool,
    in_wall: bool,
  ) -> (Vec<[u8; 6]>, Vec<[u8; 6]>) {
    let values = [facing, u8::from(open), u8::from(in_wall), 0];
    model_shapes(BlockModel::FenceGate, PropertySpec::FENCE_GATE, &values)
  }

  #[test]
  fn r625_a_shut_gate_is_one_leaf_and_24_high_to_a_body() {
    for (facing, low, high) in [
      (0, [0, 0, 6, 16, 16, 10], [0, 0, 6, 16, 24, 10]),
      (1, [6, 0, 0, 10, 16, 16], [6, 0, 0, 10, 24, 16]),
      (2, [0, 0, 6, 16, 16, 10], [0, 0, 6, 16, 24, 10]),
      (3, [6, 0, 0, 10, 16, 16], [6, 0, 0, 10, 24, 16]),
    ] {
      let (collision, outline) = gate_boxes(facing, false, false);
      assert_eq!(outline, vec![low], "facing {facing}");
      assert_eq!(collision, vec![high], "facing {facing} (L1555)");
    }
  }

  #[test]
  fn r625_the_leaves_of_an_open_gate_turn_toward_its_facing() {
    for (facing, one, other) in [
      (0, [0, 0, 2, 3, 16, 10], [13, 0, 2, 16, 16, 10]),
      (1, [6, 0, 0, 14, 16, 3], [6, 0, 13, 14, 16, 16]),
      (2, [0, 0, 6, 3, 16, 14], [13, 0, 6, 16, 16, 14]),
      (3, [2, 0, 0, 10, 16, 3], [2, 0, 13, 10, 16, 16]),
    ] {
      let (collision, outline) = gate_boxes(facing, true, false);
      assert!(collision.is_empty(), "the passage is free (L1555)");
      assert_eq!(outline, vec![one, other], "facing {facing}");
    }
  }

  #[test]
  fn r625_a_gate_beside_a_wall_is_lowered_open_or_shut() {
    for facing in 0..4 {
      for open in [false, true] {
        let (collision, outline) = gate_boxes(facing, open, true);
        assert!(outline.iter().all(|b| b[4] == 13), "facing {facing}");
        assert!(collision.iter().all(|b| b[4] == 24), "still a fence");
      }
    }
  }

  #[test]
  fn r372_a_closed_door_panel_lies_behind_its_facing() {
    let door = PropertySpec::DOOR;
    // Facing north puts the panel on the south face, z 13 to 16.
    let (collision, outline) = model_shapes(BlockModel::Door, door, &[0; 5]);
    assert_eq!(outline, vec![[0, 0, 13, 16, 16, 16]], "APPROX side");
    assert_eq!(collision, outline, "the panel is the collision (L1554)");
    // Facing west puts the panel on the east face, x 13 to 16.
    let (_, west) = model_shapes(BlockModel::Door, door, &[3, 0, 0, 0, 0]);
    assert_eq!(west, vec![[13, 0, 0, 16, 16, 16]]);
  }

  #[test]
  fn r372_an_open_door_panel_swings_to_its_hinge_side() {
    let door = PropertySpec::DOOR;
    // Facing north with the left hinge: the west face, x 0 to 3.
    let (_, left) = model_shapes(BlockModel::Door, door, &[0, 0, 0, 1, 0]);
    assert_eq!(left, vec![[0, 0, 0, 3, 16, 16]], "left is west");
    // Facing north with the right hinge: the east face, x 13 to 16.
    let (_, right) = model_shapes(BlockModel::Door, door, &[0, 0, 1, 1, 0]);
    assert_eq!(right, vec![[13, 0, 0, 16, 16, 16]], "right is east");
  }

  #[test]
  fn r372_both_halves_draw_the_same_panel() {
    let door = PropertySpec::DOOR;
    let lower = model_shapes(BlockModel::Door, door, &[1, 0, 0, 1, 1]);
    let upper = model_shapes(BlockModel::Door, door, &[1, 1, 0, 1, 1]);
    assert_eq!(lower, upper, "the half is not a shape input (R372)");
  }

  #[test]
  fn r373_a_closed_bottom_trapdoor_lies_flat_on_the_floor() {
    let trap = PropertySpec::TRAPDOOR;
    // Facing north, bottom half, shut: a plate 3 high on the floor (L1657).
    let (collision, outline) =
      model_shapes(BlockModel::Trapdoor, trap, &[0, 0, 0, 0, 0]);
    assert_eq!(outline, vec![[0, 0, 0, 16, 3, 16]], "the floor plate");
    assert_eq!(collision, outline, "the panel is the collision (L1554)");
  }

  #[test]
  fn r373_a_closed_top_trapdoor_lies_flat_on_the_ceiling() {
    let trap = PropertySpec::TRAPDOOR;
    // The top half: a plate 3 high under the ceiling of the cell (L1657).
    let (collision, outline) =
      model_shapes(BlockModel::Trapdoor, trap, &[0, 1, 0, 0, 0]);
    assert_eq!(outline, vec![[0, 13, 0, 16, 16, 16]], "the ceiling plate");
    assert_eq!(collision, outline, "the panel is the collision (L1554)");
  }

  #[test]
  fn r373_an_open_trapdoor_stands_on_its_facing_side() {
    let trap = PropertySpec::TRAPDOOR;
    // Each facing puts the open panel on that side, whatever the half.
    let north: [[u8; 6]; 1] = [[0, 0, 0, 16, 16, 3]];
    let east: [[u8; 6]; 1] = [[13, 0, 0, 16, 16, 16]];
    let south: [[u8; 6]; 1] = [[0, 0, 13, 16, 16, 16]];
    let west: [[u8; 6]; 1] = [[0, 0, 0, 3, 16, 16]];
    let spots = [(0_u8, north), (1, east), (2, south), (3, west)];
    for (facing, want) in spots {
      for half in [0_u8, 1] {
        let values = [facing, half, 1, 0, 0];
        let (_, outline) = model_shapes(BlockModel::Trapdoor, trap, &values);
        assert_eq!(outline, want.to_vec(), "facing {facing}, half {half}");
      }
    }
  }

  #[test]
  fn r373_power_and_water_do_not_move_the_trapdoor_panel() {
    let trap = PropertySpec::TRAPDOOR;
    let shut = model_shapes(BlockModel::Trapdoor, trap, &[2, 1, 0, 0, 0]);
    let powered = model_shapes(BlockModel::Trapdoor, trap, &[2, 1, 0, 1, 1]);
    assert_eq!(shut, powered, "only the open state and half move it");
  }

  #[test]
  fn r374_a_standing_sign_is_a_post_and_a_board_across_its_rotation() {
    let sign = PropertySpec::SIGN;
    let (_, north) = model_shapes(BlockModel::StandingSign, sign, &[0, 0]);
    assert_eq!(north.len(), 2, "the post and the board (L1667)");
    assert_eq!(north[1], [0, 8, 7, 16, 16, 9], "across x at rotation 0");
    let (_, east) = model_shapes(BlockModel::StandingSign, sign, &[4, 0]);
    assert_eq!(east[1], [7, 8, 0, 9, 16, 16], "across z at rotation 4");
    let (_, half) = model_shapes(BlockModel::StandingSign, sign, &[8, 0]);
    assert_eq!(half, north, "half a turn is the same board");
  }

  #[test]
  fn r374_a_wall_sign_lies_on_the_wall_behind_its_facing() {
    let wall = PropertySpec::WALL_SIGN;
    // Facing north, the wall is south: the board is at z 14 to 16.
    let (_, north) = model_shapes(BlockModel::WallSign, wall, &[0, 0]);
    assert_eq!(north, vec![[0, 4, 14, 16, 12, 16]]);
    // Facing east, the wall is west: the board is at x 0 to 2.
    let (_, east) = model_shapes(BlockModel::WallSign, wall, &[1, 0]);
    assert_eq!(east, vec![[0, 4, 0, 2, 12, 16]]);
    // The wall hanging sign uses the same face, hung lower (APPROX).
    let (_, hung) = model_shapes(BlockModel::WallHangingSign, wall, &[0, 0]);
    assert_eq!(hung, vec![[0, 2, 14, 16, 10, 16]]);
  }

  #[test]
  fn r374_a_ceiling_hanging_sign_hangs_below_the_top_of_its_cell() {
    let hang = PropertySpec::HANGING_SIGN;
    let (_, outline) = model_shapes(BlockModel::HangingSign, hang, &[0, 0]);
    assert_eq!(outline, vec![[0, 2, 7, 16, 10, 9]]);
    let (_, attached) = model_shapes(BlockModel::HangingSign, hang, &[1, 0]);
    assert_eq!(outline, attached, "attached is a gap: no shape change");
  }

  #[test]
  fn r375_a_standing_banner_is_a_post_and_a_board_across_its_rotation() {
    let banner = PropertySpec::BANNER;
    let (_, north) = model_shapes(BlockModel::StandingBanner, banner, &[0]);
    assert_eq!(north.len(), 2, "the post and the board (APPROX, R375)");
    assert_eq!(north[0], [7, 0, 7, 9, 16, 9], "a full-height post");
    assert_eq!(north[1], [0, 6, 7, 16, 16, 9], "across x at rotation 0");
    let (_, east) = model_shapes(BlockModel::StandingBanner, banner, &[4]);
    assert_eq!(east[1], [7, 6, 0, 9, 16, 16], "across z at rotation 4");
    let (_, half) = model_shapes(BlockModel::StandingBanner, banner, &[8]);
    assert_eq!(half, north, "half a turn is the same board");
  }

  #[test]
  fn r375_a_wall_banner_lies_on_the_wall_behind_its_facing() {
    let wall = PropertySpec::WALL_BANNER;
    // Facing north, the wall is south: the board is at z 14 to 16.
    let (_, north) = model_shapes(BlockModel::WallBanner, wall, &[0]);
    assert_eq!(north, vec![[0, 4, 14, 16, 14, 16]]);
    // Facing east, the wall is west: the board is at x 0 to 2.
    let (_, east) = model_shapes(BlockModel::WallBanner, wall, &[1]);
    assert_eq!(east, vec![[0, 4, 0, 2, 14, 16]]);
  }

  #[test]
  fn r376_coral_plants_and_fans_are_low_boxes_with_no_collision() {
    for model in [BlockModel::CoralPlant, BlockModel::CoralFan] {
      let (c, o) = model_shapes(model, &[], &[]);
      assert!(c.is_empty(), "coral has no collision (R376)");
      assert!(!o.is_empty(), "coral has an outline (R376)");
      for b in &o {
        assert!(b.iter().all(|&v| v <= 16), "inside the cell");
        assert_eq!(b[1], 0, "stands on the floor");
      }
    }
    let (_, plant) = model_shapes(BlockModel::CoralPlant, &[], &[]);
    assert_eq!(plant.len(), 3, "three boxes (APPROX, R376)");
    let (_, fan) = model_shapes(BlockModel::CoralFan, &[], &[]);
    assert_eq!(fan.len(), 2, "two crossed plates (APPROX, R376)");
  }

  #[test]
  fn r376_a_coral_wall_fan_lies_on_the_wall_behind_its_facing() {
    let props = [PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0)];
    let (c, north) = model_shapes(BlockModel::CoralWallFan, &props, &[0]);
    assert!(c.is_empty(), "no collision (R376)");
    // Facing north, the wall is south, so the plate is at z 14 to 16.
    assert_eq!(north, vec![[0, 3, 14, 16, 13, 16]], "APPROX (R376)");
    // Facing east, the wall is west: the plate is at x 0 to 2.
    let (_, east) = model_shapes(BlockModel::CoralWallFan, &props, &[1]);
    assert_eq!(east, vec![[0, 3, 0, 2, 13, 16]], "APPROX (R376)");
  }
}
