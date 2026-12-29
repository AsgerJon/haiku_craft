//! MeshBuilder: face culling, lighting, and tints of one section (Spec
//! 13.1.2 to 13.1.4 and 13.1.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockModel, BlockStateId, Content, FluidKind, FluidState,
  PropertyKey, RailShape, RenderLayer, RockKind, StateFlags, StateInfo,
  TallFlower, TintKind,
};
use haiku_core::{
  Aabb, Axis, BlockPos, Direction, Rgb, GATE_HEART, SECTION_SIZE,
};

use crate::biome_tint::{biome_tint, WHITE};
use crate::lod::Lod;
use crate::section_mesh::SectionMesh;
use crate::section_snapshot::SectionSnapshot;
use crate::shulker_picture::{box_uv, part_role};
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::{
  has_six_way_front, Front, TextureId, ROLE_BASE, ROLE_BOTTOM, ROLE_FRONT,
  ROLE_INNER, ROLE_LIT, ROLE_RAIL_CORNER, ROLE_SIDE, ROLE_STAGE_FIRST,
  ROLE_TOP,
};
use crate::vertex::Vertex;

mod cactus_fire;
mod coarse;
mod face_picture;
mod glass;
mod hanging;
mod plants;
mod portal_sheet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Face shade of the top face (Spec 13.1.3 (L6014)).
const SHADE_TOP: f32 = 1.0;

/// Face shade of the bottom face (Spec 13.1.3 (L6014)).
const SHADE_BOTTOM: f32 = 0.5;

/// Face shade of the north and south faces (Spec 13.1.3 (L6014)).
const SHADE_NORTH_SOUTH: f32 = 0.8;

/// Face shade of the west and east faces (Spec 13.1.3 (L6014)).
const SHADE_WEST_EAST: f32 = 0.6;

/// Shade of cross plants, whose shading is switched off (Spec 13.1.3
/// (L6014)).
const CROSS_SHADE: f32 = 1.0;

/// The height of the flat Redstone Wire dot above the floor of its cell
/// (APPROX, R300: the spec gives no height, and 1/64 is ours).
const WIRE_HEIGHT: f32 = 1.0 / 64.0;

/// The four corners of the Redstone Wire dot: the whole floor of its cell
/// at `WIRE_HEIGHT`, in the order `CROSS_UV` names (R300).
const WIRE_QUAD: [[f32; 3]; 4] = [
  [0.0, WIRE_HEIGHT, 0.0],
  [1.0, WIRE_HEIGHT, 0.0],
  [1.0, WIRE_HEIGHT, 1.0],
  [0.0, WIRE_HEIGHT, 1.0],
];

/// The height of a rail's flat picture above the floor of its cell (APPROX,
/// R310: the spec gives no height, and 1/16 is ours).
const RAIL_HEIGHT: f32 = 1.0 / 16.0;

/// The picture of a rail turned a quarter turn, for an east-west rail: the
/// `CROSS_UV` corners turned by 90 degrees (R310).
const ROTATED_UV: [[f32; 2]; 4] =
  [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];

/// Full light level, 15, which a surface that glows takes on every face
/// (Spec 13.1.3 (L5997), R254).
const FULL_LIGHT: f32 = 15.0;

/// Darkening per solid neighbour at a corner, as a fraction of the light
/// (architecture section 8, APPROX).
const AO_DARKEN_PER_SOLID: f32 = 0.2;

/// Occlusion count when both side neighbours of a corner are solid,
/// which hides the diagonal (architecture section 8).
const AO_BOTH_SIDES: u32 = 3;

/// Cells averaged for one smooth light sample (structural, R123).
const SAMPLES: f32 = 4.0;

/// The composter level whose top shows the ready file (APPROX: the top
/// level of L1741, R231).
const COMPOSTER_READY_LEVEL: u8 = 8;

/// The height of a brewing stand's base, 2 of 16 (L1564, R245). The base is
/// the box of a brewing stand whose top is this high, and the rod is not.
const BREWING_BASE_TOP: f32 = 2.0 / 16.0;

/// The height of the top of a Candle Cake's cake, 8 of 16 (L1564, R260).
/// The candle box of a Candle Cake starts here, on the cake's top.
const CANDLE_CAKE_TOP: f32 = 8.0 / 16.0;

/// The lowest top of a hopper's inside boxes, 10 of 16 (APPROX, R246). The
/// bowl floor and the funnel walls top out at this height or above, and
/// their tops face the bowl's hole, so they show the inside picture. The
/// spout tops sit lower and show the side picture.
const HOPPER_INSIDE_TOP: f32 = 10.0 / 16.0;

/// The six slot keys of a chiseled bookshelf (L1518, R239). Any one that is
/// set shows the filled picture on the horizontal faces (APPROX).
const SLOT_KEYS: [PropertyKey; 6] = [
  PropertyKey::Slot0Occupied,
  PropertyKey::Slot1Occupied,
  PropertyKey::Slot2Occupied,
  PropertyKey::Slot3Occupied,
  PropertyKey::Slot4Occupied,
  PropertyKey::Slot5Occupied,
];

/// The honey level whose front shows the honey file (APPROX: the top of the
/// 0 to 5 range of L1520, R232; the spec names no honey front).
const HONEY_FULL_LEVEL: u8 = 5;

/// The two diagonal planes of a cross plant, as four corners each in
/// block units (structural, R123; Spec 13.2.1 (L6075)).
const CROSS_PLANES: [[[f32; 3]; 4]; 2] = [
  [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 1.0],
    [0.0, 1.0, 0.0],
  ],
  [
    [1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
    [1.0, 1.0, 0.0],
  ],
];

/// Cells along one side of a section (Spec 13.1.2 (L5989)).
const SECTION_CELLS: usize = SECTION_SIZE as usize;

/// Texture coordinates of the four corners of a cross plane (structural,
/// R123).
const CROSS_UV: [[f32; 2]; 4] =
  [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

/// Triangle order of a quad with its normal on the positive side
/// (structural, R123).
const QUAD_FRONT: [usize; 6] = [0, 1, 2, 0, 2, 3];

/// Triangle order of a quad with its normal on the negative side
/// (structural, R123).
const QUAD_BACK: [usize; 6] = [0, 2, 1, 0, 3, 2];

/// Triangle order of both sides of a cross plane (structural, R123).
const CROSS_SIDES: [[usize; 6]; 2] = [QUAD_FRONT, QUAD_BACK];

/// How far a wall torch's base stands out from its wall, in blocks
/// (APPROX, R466: the spec gives no offset; half of the 2-wide stem of
/// L1564, so the stick's back touches its wall).
const WALL_TORCH_OUT: f32 = 0.0625;

/// The height of a wall torch's base in its cell, in blocks (own placement,
/// R167).
const WALL_TORCH_BASE: f32 = 0.3;

/// The length of a wall torch's stick, in blocks (own placement, R167).
const WALL_TORCH_LENGTH: f32 = 0.8;

/// How far a wall torch leans away from its wall, in degrees from upright
/// (own placement, R167).
const WALL_TORCH_LEAN: f32 = 22.5;

/// How far east the flower of a Sunflower stands in its cell, in blocks
/// (APPROX, R556).
const FLOWER_HEAD_X: f32 = 10.0 / 16.0;

/// The height of the leaf of a Big Dripleaf and of the two leaves of a Small
/// Dripleaf in their cells, in blocks (APPROX, R556).
const BIG_LEAF_Y: f32 = 15.0 / 16.0;
const SMALL_LEAF_Y: [f32; 2] = [8.0 / 16.0, 12.0 / 16.0];

/// How high the flames of a campfire start, in blocks (APPROX, R556).
const CAMPFIRE_FLAME_Y: f32 = 1.0 / 16.0;

/// The thickness of a lever's handle, in blocks (`block_shapes.rs`).
const LEVER_HANDLE_WIDTH: f32 = 2.0 / 16.0;

/// The height at which a potted plant starts and the width of its planes,
/// in blocks (APPROX, R556: the plant stands in the earth of the pot and is
/// narrower than one on the ground).
const POTTED_BASE: f32 = 4.0 / 16.0;
const POTTED_WIDTH: f32 = 11.0 / 16.0;

/// Corners of a face as (`u`, `v`) offsets of 0 or 1 (structural, R123).
const FACE_CORNERS: [(usize, usize); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];

/// The whole cell as one box in cell units (structural, R123; Spec 13.1.2
/// (L5991)).
const UNIT_BOX: CellBox = [[0.0; 3], [1.0; 3]];

/// The whole face of a cell in its plane, as `[u_min, u_max, v_min, v_max]`
/// (structural, R123).
const WHOLE_FACE: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

/// The divisor of a fill height: a fluid cell of amount `n` is `n / 9`
/// of a block tall (water document section 11).
const FILL_DIVISOR: f32 = 9.0;

/// How far inside its cell the sides and the bottom of the water of a
/// waterlogged block lie, in blocks (APPROX, own tunable, R572). The sides
/// of the block itself lie on the edge of the cell, and in one plane the
/// two would flicker.
const HELD_FLUID_INSET: f32 = 1.0 / 256.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A box in cell units as its `[min, max]` corners (structural, R123).
type CellBox = [[f32; 3]; 2];

/// Builds the triangles of one section from its snapshot.
///
/// Faces are culled when the neighbour fully covers them (Spec 13.1.2),
/// lit from the neighbour cell, optionally smoothed with ambient
/// occlusion (Spec 13.1.4), and tinted by the biome (Spec 13.1.7).
/// Slabs, stairs, fences, gates, walls, panes, carpets, snow layers,
/// and farmland are meshed box by box; the other drawn models are
/// meshed by `cell` (Spec 13.2.1). Glass blocks and glass panes, whose
/// pictures join over a window, are meshed in `glass.rs` (R615).
#[derive(Debug)]
pub struct MeshBuilder<'a> {
  content: &'static Content,
  atlas: &'a TextureAtlas,
  snapshot: &'a SectionSnapshot,
  smooth: bool,
  solid: Vec<Vertex>,
  cutout: Vec<Vertex>,
  translucent: Vec<Vertex>,
  /// The padded cells that hold a chest or a shulker box, whose lids are
  /// drawn apart (R223, R237).
  chests: Vec<[usize; 3]>,
  /// The padded cells that hold a sign, whose text is drawn on its front
  /// face apart from the mesh (R439).
  signs: Vec<[usize; 3]>,
  /// The padded cells that hold a pedestal or a keystone pedestal, whose
  /// item is drawn apart from the mesh (R537).
  pedestals: Vec<[usize; 3]>,
  /// The padded cells that hold a wing mount, whose great wings are drawn
  /// apart from the mesh (R600), and the middle cells of wing gates, which
  /// are drawn apart as a whole (R632).
  mounts: Vec<[usize; 3]>,
  /// The padded cells that hold a banner, which is drawn apart as a whole
  /// (R652).
  banners: Vec<[usize; 3]>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> MeshBuilder<'a> {
  /// A builder for `snapshot`; `smooth` turns on smooth lighting.
  pub fn new(
    content: &'static Content,
    atlas: &'a TextureAtlas,
    snapshot: &'a SectionSnapshot,
    smooth: bool,
  ) -> MeshBuilder<'a> {
    MeshBuilder {
      content,
      atlas,
      snapshot,
      smooth,
      solid: Vec::new(),
      cutout: Vec::new(),
      translucent: Vec::new(),
      chests: Vec::new(),
      signs: Vec::new(),
      pedestals: Vec::new(),
      mounts: Vec::new(),
      banners: Vec::new(),
    }
  }

  /// Meshes every cell of the section and returns the result.
  ///
  /// Invisible models have no mesh, and every other model is drawn.
  ///
  /// # Panics
  ///
  /// When a column block lacks its `axis` property, or a state is not
  /// registered in the catalog.
  pub fn build(mut self) -> SectionMesh {
    for y in 0..SECTION_CELLS {
      for z in 0..SECTION_CELLS {
        for x in 0..SECTION_CELLS {
          self.cell([x + 1, y + 1, z + 1]);
        }
      }
    }
    let pos = self.snapshot.pos();
    let revision = self.snapshot.revision();
    let (solid, cutout, translucent) =
      (self.solid, self.cutout, self.translucent);
    // The cells are padded by one on each side, so cell `c` is at local
    // `c - 1` in the section (R223).
    let origin = pos.min_block();
    let chests = self.chests.iter().map(|c| cell_pos(origin, *c)).collect();
    let signs = self.signs.iter().map(|c| cell_pos(origin, *c)).collect();
    let pedestals =
      self.pedestals.iter().map(|c| cell_pos(origin, *c)).collect();
    let mounts = self.mounts.iter().map(|c| cell_pos(origin, *c)).collect();
    let banners =
      self.banners.iter().map(|c| cell_pos(origin, *c)).collect();
    SectionMesh::new(
      pos,
      revision,
      Lod::Near,
      solid,
      cutout,
      translucent,
      chests,
    )
    .with_signs(signs)
    .with_pedestals(pedestals)
    .with_mounts(mounts)
    .with_banners(banners)
  }

  /// Meshes the section at level `lod` (R365).
  ///
  /// `Lod::Near` gives the full mesh of `build`, unchanged. The coarser
  /// levels group the same blocks, as `coarse.rs` describes.
  pub fn build_lod(self, lod: Lod) -> SectionMesh {
    match lod {
      Lod::Near => self.build(),
      Lod::Mid | Lod::Far => self.build_coarse(lod),
    }
  }

  /// Meshes the block at snapshot cell `cell`, if its model is drawn.
  fn cell(&mut self, cell: [usize; 3]) {
    let state = self.state_at(cell);
    if state == BlockStateId::AIR {
      return;
    }
    let info = *self.content.blocks.info(state);
    if let Some(first) = self.atlas.glass(info.block) {
      self.glass(cell, info, first);
      self.held_fluid(cell, info);
      return;
    }
    let model = self.content.blocks.def(info.block).model;
    let front = self.front_of(state);
    if matches!(model, BlockModel::Chest | BlockModel::ShulkerBox) {
      self.chests.push(cell);
    }
    if matches!(
      model,
      BlockModel::StandingSign
        | BlockModel::WallSign
        | BlockModel::HangingSign
        | BlockModel::WallHangingSign
    ) {
      self.signs.push(cell);
    }
    if model == BlockModel::Pedestal {
      self.pedestals.push(cell);
    }
    let gate_heart =
      model == BlockModel::WingGate && self.is_gate_heart(state);
    if model == BlockModel::WingMount || gate_heart {
      self.mounts.push(cell);
    }
    match model {
      BlockModel::Cube => self.cube(cell, info, None, front),
      BlockModel::Column => {
        let axis = self.column_axis(state);
        self.cube(cell, info, Some(axis), None);
      }
      BlockModel::Cross | BlockModel::Torch => self.cross(cell, info),
      BlockModel::RedstoneWire => self.flat_wire(cell, state, info),
      // R310: a rail is a flat picture on the floor, turned to its shape,
      // and a rising shape is drawn as a slope (APPROX).
      BlockModel::Rail => self.flat_rail(cell, state, info),
      // R311: a tripwire string and a hook are boxes with the outline shapes
      // of their state (block_shapes.rs), drawn with the pack's pictures.
      BlockModel::Tripwire | BlockModel::TripwireHook => {
        self.shaped(cell, info, None);
      }
      // R372: a door is its panel, drawn with the outline box of its state
      // (block_shapes.rs).
      BlockModel::Door => self.shaped(cell, info, None),
      // R373: a trapdoor is its panel, drawn with the outline box of its
      // state (block_shapes.rs) and the pack's picture for its name.
      BlockModel::Trapdoor => self.shaped(cell, info, None),
      // R374: a sign is its board, with its post when standing, drawn with
      // the outline boxes of its state (block_shapes.rs).
      BlockModel::StandingSign
      | BlockModel::WallSign
      | BlockModel::HangingSign
      | BlockModel::WallHangingSign => self.shaped(cell, info, None),
      // R652: a banner moves and shows its layers, so it is a figure that
      // is drawn apart (`banner_draw.rs`). Until then it was a stiff board
      // in the mesh (R375).
      BlockModel::StandingBanner | BlockModel::WallBanner => {
        self.banners.push(cell);
      }
      // R376: a coral plant, fan, or wall fan is its outline boxes (APPROX
      // shapes, block_shapes.rs), drawn with the pack's own file for it.
      BlockModel::CoralPlant
      | BlockModel::CoralFan
      | BlockModel::CoralWallFan => self.shaped(cell, info, None),
      BlockModel::HangingPlant
      | BlockModel::HangingBlossom
      | BlockModel::Strand
      | BlockModel::CrystalCluster
      | BlockModel::CrystalLarge
      | BlockModel::CrystalMedium
      | BlockModel::CrystalSmall => self.boxed_cross(cell, info),
      BlockModel::WallTorch => self.wall_torch(cell, state, info),
      // R301: a lever and a button are small boxes on their mount, drawn
      // with the outline boxes of their state (block_shapes.rs).
      BlockModel::Lever | BlockModel::Button => {
        self.shaped(cell, info, None);
      }
      // R302: a pressure plate is a thin box on the floor of its cell, drawn
      // with the outline box of its shape (block_shapes.rs).
      BlockModel::PressurePlate | BlockModel::WeightedPressurePlate => {
        self.shaped(cell, info, None);
      }
      // R304: a repeater or comparator is a flat slab with the outline box
      // of its shape (block_shapes.rs). Its faces show the powered tile
      // while on. The picture is not turned to the facing (gap, R304).
      BlockModel::Diode => self.shaped(cell, info, None),
      // R309: a piston is a cube whose faces take their pictures from
      // `part_role_in`, and its head is a plate and a pole
      // (block_shapes.rs).
      BlockModel::Piston => self.cube(cell, info, None, None),
      BlockModel::PistonHead => self.shaped(cell, info, None),
      // R457: water and lava are drawn to their fill height, with the top
      // corners blended with the cells around them (water document,
      // section 11). This supersedes the full cube of R144.
      BlockModel::Fluid => self.fluid(cell, info, 0.0),
      BlockModel::Slab
      | BlockModel::Stairs
      | BlockModel::Fence
      | BlockModel::FenceGate
      | BlockModel::Wall
      | BlockModel::Pane
      | BlockModel::Carpet
      | BlockModel::SnowLayer
      | BlockModel::Farmland
      | BlockModel::SculkSensor
      | BlockModel::Scaffolding
      | BlockModel::Bed
      | BlockModel::Composter
      | BlockModel::Candle
      | BlockModel::Chest
      | BlockModel::ShulkerBox
      | BlockModel::Cake
      | BlockModel::CandleCake
      | BlockModel::Anvil
      | BlockModel::EnchantingTable
      | BlockModel::Cauldron
      | BlockModel::BrewingStand
      | BlockModel::Hopper
      | BlockModel::Lectern
      | BlockModel::Pedestal
      | BlockModel::Brazier
      | BlockModel::Bell
      | BlockModel::NetherPortal
      | BlockModel::EndPortalFrame
      | BlockModel::Pointed
      | BlockModel::ChorusPost
      | BlockModel::DecoratedPot
      | BlockModel::WingMount
      | BlockModel::Helm => self.shaped(cell, info, front),
      BlockModel::EndPortal => self.portal_sheet(cell, info),
      BlockModel::Campfire => {
        self.shaped(cell, info, front);
        self.campfire_flames(cell, info);
      }
      BlockModel::FlowerPot => {
        self.shaped(cell, info, front);
        self.potted_plant(cell, info);
      }
      BlockModel::Crop
      | BlockModel::Stem
      | BlockModel::Cocoa
      | BlockModel::Vine
      | BlockModel::Multiface
      | BlockModel::LilyPad
      | BlockModel::SeaPickle
      | BlockModel::TurtleEgg
      | BlockModel::Frogspawn => self.plant(cell, state, info),
      BlockModel::Ladder
      | BlockModel::Lantern
      | BlockModel::Chain
      | BlockModel::Rod => self.hanging(cell, state, info),
      BlockModel::Cactus | BlockModel::Fire => {
        self.cactus_fire(cell, state, info)
      }
      // R632, R695: the leaves and the frame of a gate move and shine, so
      // none of its cells is in the mesh.
      BlockModel::Invisible
      | BlockModel::WingGate
      | BlockModel::TallyGate => {}
    }
    if model != BlockModel::Fluid {
      self.held_fluid(cell, info);
    }
  }

  /// Emits the faces of the fluid that a block at `cell` holds beside its
  /// own shape: the water around Seagrass and Kelp and of a waterlogged
  /// block (L1512, R572). The cells of water around it draw no face toward
  /// it (R457), so without these faces the surface has a hole there.
  ///
  /// A block that fills its whole cell, such as waterlogged leaves, shows
  /// none of its water (APPROX).
  fn held_fluid(&mut self, cell: [usize; 3], info: StateInfo) {
    let Some(held) = info.fluid else {
      return;
    };
    if info.flags.contains(StateFlags::FULL_CUBE) {
      return;
    }
    let blocks = &self.content.blocks;
    let source = blocks.default_state(match held.kind {
      FluidKind::Water => BlockKind::Water,
      FluidKind::Lava => BlockKind::Lava,
    });
    let fluid = *blocks.info(source);
    self.fluid(cell, fluid, HELD_FLUID_INSET);
  }

  /// Emits the faces of a full cube at `cell` that are not hidden.
  fn cube(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    axis: Option<Axis>,
    front: Option<Front>,
  ) {
    self.boxed(cell, info, axis, front, std::iter::once(UNIT_BOX));
  }

  /// Emits the faces of a slab or stairs at `cell`, box by box (Spec 4.3).
  /// Of a chest and a shulker box it is what lies below the lid
  /// (`StateInfo::drawn`; R223, R681).
  fn shaped(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    front: Option<Front>,
  ) {
    let content = self.content;
    let boxes = content.blocks.shape(info.drawn).iter().map(cell_box);
    self.boxed(cell, info, None, front, boxes);
  }

  /// Emits the faces of `boxes` at `cell` that are not hidden.
  ///
  /// A face on a cell boundary is lit from the neighbour outside it and
  /// may be hidden by that neighbour (Spec 13.1.2). A face on an inner
  /// plane is always drawn and lit from `cell` itself (Spec 13.1.2
  /// (L5991)).
  fn boxed(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    axis: Option<Axis>,
    front: Option<Front>,
    boxes: impl Iterator<Item = CellBox>,
  ) {
    // A Nether Portal glows: its faces take full light whatever the cells
    // around them hold (R254). So does a Sculk Catalyst in its bloom, though
    // it lights nothing more round it than at rest (R679, APPROX).
    let kind = self.content.blocks.def(info.block).kind;
    let glows = kind == BlockKind::NetherPortal || self.blooms_in(cell);
    // The top of a Wing Loom at work glows too, though the block lights
    // nothing round it (R600, APPROX; the End ship design, 15).
    let bright_top =
      kind == BlockKind::WingLoom && self.filled_top_in(cell, info);
    let one_sided = self.is_one_sided(info);
    let state = self.state_at(cell);
    let lid_way = self.lid_way(state, kind);
    for b in boxes {
      for face in Direction::ALL {
        let (a, u, v) = plane_axes(face);
        let (plane, edge) = if is_positive(face) {
          (b[1][a], 1.0)
        } else {
          (b[0][a], 0.0)
        };
        let area = [b[0][u], b[1][u], b[0][v], b[1][v]];
        let outside = if plane == edge {
          let neighbour = offset_cell(cell, offset_of(face));
          if self.hides(neighbour, info, face, area) {
            continue;
          }
          neighbour
        } else {
          cell
        };
        let texture = self.face_texture(cell, info, face, &b, axis, front);
        let tint = self.face_tint(info.tint, texture, cell);
        let picture = self.face_picture(state, info, face, &b);
        let layer = self.layer_for(info.render_layer, texture);
        for corner in quad_order(face) {
          let (cu, cv) = FACE_CORNERS[corner];
          let mut p = [0.0_f32; 3];
          p[a] = plane;
          p[u] = b[cu][u];
          p[v] = b[cv][v];
          let mut vertex =
            self.corner(face, cell, outside, p, texture, tint);
          if let Some(picture) = picture {
            vertex.uv = picture.uv(face, &b, p);
          }
          if let Some(way) = lid_way {
            vertex.uv = box_uv(face, way, p);
          }
          if glows || (bright_top && face == Direction::Up) {
            vertex.block_light = FULL_LIGHT;
            vertex.sky_light = FULL_LIGHT;
          }
          vertex.looks = one_sided.then_some(face);
          self.layer_mut(layer).push(vertex);
        }
      }
    }
  }

  /// Whether the faces of the block of `info` are seen from their outer side
  /// alone (R683).
  ///
  /// So are those of a closed block that one sees through: glass and panes
  /// of every kind, ice, the ward, and what else is in the translucent
  /// layer. Its far sides would show their inner side through the near ones,
  /// with their frame and their dark shade. A fluid is seen from inside too,
  /// and a Nether Portal is a sheet, so both keep two sides, as leaves and
  /// plants do.
  fn is_one_sided(&self, info: StateInfo) -> bool {
    if self.atlas.glass(info.block).is_some() {
      return true;
    }
    let model = self.content.blocks.def(info.block).model;
    info.render_layer == RenderLayer::Translucent
      && !matches!(model, BlockModel::Fluid | BlockModel::NetherPortal)
  }

  /// The layer a face with the tile `texture` is drawn in, for a block of
  /// layer `own` (R556). A solid block whose picture has holes, such as a
  /// door with its window, is cut out, or the holes would be black. A
  /// translucent block whose picture hides what is behind it, such as a
  /// beacon, is cut out too, or its far sides would show through.
  fn layer_for(&self, own: RenderLayer, texture: TextureId) -> RenderLayer {
    match own {
      RenderLayer::Solid if self.atlas.is_holed(texture) => {
        RenderLayer::Cutout
      }
      RenderLayer::Translucent if !self.atlas.is_veiled(texture) => {
        RenderLayer::Cutout
      }
      _ => own,
    }
  }

  /// The tile of `face` of the block at `cell`: the block's own picture
  /// for that face when it has one, else its oriented tile.
  ///
  /// The picture rules are tried in the order `boxed` has always used, and
  /// the first that applies gives the tile.
  fn face_texture(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    face: Direction,
    b: &CellBox,
    axis: Option<Axis>,
    front: Option<Front>,
  ) -> TextureId {
    if self.is_lever_plate(info, b) {
      // The plate of a lever is cobblestone; its file shows the handle only
      // (R556).
      let stone = BlockKind::Rock(RockKind::Cobblestone);
      TextureId::for_face(self.content.blocks.id(stone), face, None)
    } else if let Some(texture) = self.end_frame_part(info, b) {
      texture
    } else if self.inside_face_in(cell, info, face) {
      TextureId::for_inside(info.block)
    } else if face == Direction::Up && self.filled_top_in(cell, info) {
      TextureId::for_filled_top(info.block)
    } else if face != Direction::Down && self.blooms_in(cell) {
      // R679: the top is the one above, and no bloom is on the bottom.
      TextureId::for_lit(info.block)
    } else if self.lit_as_a_whole_in(cell) {
      TextureId::for_lit(info.block)
    } else if self.filled_side_in(cell, info, face) {
      TextureId::for_filled_side(info.block)
    } else if let Some(role) = self.part_role_in(cell, info, b, face) {
      TextureId::for_part(info.block, role)
    } else if let Some(state_tile) = self.speleothem_in(cell, info) {
      state_tile
    } else if let Some(hydrated) = self.hydration_in(cell, info, face) {
      hydrated
    } else if let Some(cracked) = self.cracked_in(cell, info) {
      cracked
    } else {
      TextureId::for_oriented(info.block, face, axis, front)
    }
  }

  /// Whether the neighbour at snapshot cell `beyond` hides the face `face`
  /// of a box of `info` that spans `area` in the plane of the face (Spec
  /// 13.1.2).
  ///
  /// The neighbour's boxes lying flush against the shared plane must cover
  /// `area`, and the neighbour must be opaque (solid layer) or the same
  /// block, so glass does not hide stone. A slab or stairs neighbour
  /// covers by its boxes; any other neighbour covers only as a full cube.
  /// A solid neighbour whose touching face is cut out for the holes of its
  /// picture (`layer_for`) hides the faces of its own kind only, or the
  /// holes would look into space that has no mesh (R564). A shulker box
  /// hides nothing, not even of a box of its colour: its lid is not in the
  /// mesh, and once that has moved away one looks at the box behind it
  /// (R681).
  fn hides(
    &self,
    beyond: [usize; 3],
    info: StateInfo,
    face: Direction,
    area: [f32; 4],
  ) -> bool {
    let neighbour = self.content.blocks.info(self.state_at(beyond));
    let same = neighbour.block == info.block;
    let opaque = neighbour.render_layer == RenderLayer::Solid || same;
    let has_lid = neighbour.drawn != neighbour.outline;
    if !opaque || has_lid {
      return false;
    }
    let content = self.content;
    let covered = match content.blocks.def(neighbour.block).model {
      BlockModel::Slab | BlockModel::Stairs => {
        let shape = content.blocks.shape(neighbour.outline);
        covers_area(area, &flush_areas(shape, face))
      }
      _ => neighbour.flags.contains(StateFlags::FULL_CUBE),
    };
    covered
      && (same || self.drawn_solid(beyond, *neighbour, face.opposite()))
  }

  /// Whether the face `face` of the block of `info` at snapshot cell
  /// `cell` is drawn in the solid layer, so that nothing shows through it
  /// (R564). Its tile is the one that `boxed` draws on that face of a
  /// whole cube, with the axis of a column and the front of any other
  /// block but a piston, as the block is meshed. It is looked up only for
  /// a block that has a tile with a hole: the question is asked for every
  /// buried face, and nearly all of them lie on blocks without one.
  fn drawn_solid(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    face: Direction,
  ) -> bool {
    if !self.atlas.has_holes(info.block) {
      return info.render_layer == RenderLayer::Solid;
    }
    let state = self.state_at(cell);
    let (axis, front) = match self.content.blocks.def(info.block).model {
      BlockModel::Column => (Some(self.column_axis(state)), None),
      BlockModel::Piston => (None, None),
      _ => (None, self.front_of(state)),
    };
    let texture =
      self.face_texture(cell, info, face, &UNIT_BOX, axis, front);
    self.layer_for(info.render_layer, texture) == RenderLayer::Solid
  }

  /// Emits the faces of the water or lava cell at `cell` that are not
  /// hidden (R457, water document section 11).
  ///
  /// A face against a cell holding the same fluid is not drawn, the
  /// bottom included (APPROX, R457: no face is drawn between two water
  /// cells, which the bottom would otherwise break). The top has one
  /// height per corner (`top_corner_heights`), each side rises from the
  /// base of the cell to the two corners of its edge, and the bottom is
  /// flat. The cube rule of `hides` still applies: to the top only when
  /// all four of its corners are full. The sides and the bottom lie
  /// `inset` blocks inside the cell, which is 0 for a cell of nothing but
  /// the fluid (R572).
  ///
  /// # Panics
  ///
  /// When `info` holds no fluid, which a fluid model always does.
  fn fluid(&mut self, cell: [usize; 3], info: StateInfo, inset: f32) {
    let fluid = info.fluid.expect("a fluid model holds a fluid (R457)");
    let top = self.top_corner_heights(cell, fluid.kind);
    let flat_top = top.iter().flatten().all(|&h| h >= 1.0);
    for face in Direction::ALL {
      let neighbour = offset_cell(cell, offset_of(face));
      if self.fluid_kind_in(neighbour) == Some(fluid.kind) {
        continue;
      }
      let covered = self.hides(neighbour, info, face, WHOLE_FACE);
      if covered && (face != Direction::Up || flat_top) {
        continue;
      }
      // The cell may hold a plant or a waterlogged block, whose own picture
      // rules (`face_texture`) say nothing about its water (R572).
      let texture = TextureId::for_oriented(info.block, face, None, None);
      let tint = self.face_tint(info.tint, texture, cell);
      let (axis, _, _) = plane_axes(face);
      let inward = match face {
        Direction::Up => 0.0,
        _ if is_positive(face) => -inset,
        _ => inset,
      };
      for corner in quad_order(face) {
        let mut p = fluid_corner(face, &top, corner);
        p[axis] += inward;
        let vertex = self.corner(face, cell, neighbour, p, texture, tint);
        self.layer_mut(info.render_layer).push(vertex);
      }
    }
  }

  /// The heights of the four top corners of the fluid cell at `cell`, of
  /// fluid `kind`, indexed `[x][z]` with 0 at the low side (R457, rule 2).
  fn top_corner_heights(
    &self,
    cell: [usize; 3],
    kind: FluidKind,
  ) -> [[f32; 2]; 2] {
    let mut out = [[0.0_f32; 2]; 2];
    for (x, column) in out.iter_mut().enumerate() {
      let dx = if x == 0 { -1 } else { 1 };
      for (z, height) in column.iter_mut().enumerate() {
        let dz = if z == 0 { -1 } else { 1 };
        let cells = [
          cell,
          offset_cell(cell, [dx, 0, 0]),
          offset_cell(cell, [0, 0, dz]),
          offset_cell(cell, [dx, 0, dz]),
        ];
        *height = self.corner_height(cells, kind);
      }
    }
    out
  }

  /// The height of one top corner, which the four cells around it share
  /// (R457, rule 2).
  ///
  /// It is full when one of the cells holds `kind` and is falling or has
  /// `kind` directly above it. Otherwise it is the mean fill height of the
  /// cells that hold `kind`. `cells[0]` is the cell itself, which holds
  /// `kind`, so the mean always has a count. The blending is ours (APPROX,
  /// R457): section 11 allows any blending that keeps the surface
  /// continuous across cell edges, and this one does, since the four cells
  /// are the same for each of the cells that share the corner.
  fn corner_height(&self, cells: [[usize; 3]; 4], kind: FluidKind) -> f32 {
    let mut full = false;
    let mut sum = 0.0_f32;
    let mut count = 0_u32;
    for c in cells {
      let Some(fluid) = self.fluid_in(c) else {
        continue;
      };
      if fluid.kind != kind {
        continue;
      }
      if self.fills_in(c, fluid) {
        full = true;
      }
      sum += nominal_fill(fluid);
      count += 1;
    }
    assert!(count > 0, "the corner's cell holds {kind:?} (R457)");
    if full {
      1.0
    } else {
      sum / count as f32
    }
  }

  /// Whether `fluid` at `cell` is full height: it is falling, or the cell
  /// above holds the same fluid (R457, rule 1).
  fn fills_in(&self, cell: [usize; 3], fluid: FluidState) -> bool {
    let above = offset_cell(cell, [0, 1, 0]);
    fluid.falling || self.fluid_kind_in(above) == Some(fluid.kind)
  }

  /// The fluid of the block at snapshot cell `cell`, if it holds one.
  fn fluid_in(&self, cell: [usize; 3]) -> Option<FluidState> {
    self.content.blocks.info(self.state_at(cell)).fluid
  }

  /// The kind of the fluid at snapshot cell `cell`, if it holds one.
  fn fluid_kind_in(&self, cell: [usize; 3]) -> Option<FluidKind> {
    self.fluid_in(cell).map(|fluid| fluid.kind)
  }

  /// One corner of a face at cell-unit position `p`, with its light and
  /// shade (Spec 13.1.4).
  fn corner(
    &self,
    face: Direction,
    cell: [usize; 3],
    outside: [usize; 3],
    p: [f32; 3],
    texture: TextureId,
    tint: Rgb,
  ) -> Vertex {
    let (_, u, v) = plane_axes(face);
    let mut along_u = [0; 3];
    along_u[u] = edge_step(p[u]);
    let mut along_v = [0; 3];
    along_v[v] = edge_step(p[v]);
    let side_u = offset_cell(outside, along_u);
    let side_v = offset_cell(outside, along_v);
    let diagonal = offset_cell(side_u, along_v);
    let (block_light, sky_light, ao) = if self.smooth {
      let cells = [outside, side_u, side_v, diagonal];
      let mut block_sum = 0.0;
      let mut sky_sum = 0.0;
      for c in cells {
        let (b, s) = self.light_at(c);
        block_sum += f32::from(b);
        sky_sum += f32::from(s);
      }
      let occluded = self.occlusion(side_u, side_v, diagonal);
      let ao = 1.0 - AO_DARKEN_PER_SOLID * occluded as f32;
      (block_sum / SAMPLES, sky_sum / SAMPLES, ao)
    } else {
      let (b, s) = self.light_at(outside);
      (f32::from(b), f32::from(s), 1.0)
    };
    Vertex {
      position: local_position(cell, p),
      uv: face_uv(face, p),
      tile: texture.index() as u32,
      block_light,
      sky_light,
      shade: face_shade(face) * ao,
      tint: unit_rgb(tint),
      looks: None,
    }
  }

  /// How many of the corner's three neighbours are solid (Spec 13.1.4).
  ///
  /// When both sides are solid the diagonal is counted as occluded too,
  /// which is the usual corner rule.
  fn occlusion(
    &self,
    side_u: [usize; 3],
    side_v: [usize; 3],
    diagonal: [usize; 3],
  ) -> u32 {
    let su = self.solid_at(side_u);
    let sv = self.solid_at(side_v);
    if su && sv {
      AO_BOTH_SIDES
    } else {
      u32::from(su) + u32::from(sv) + u32::from(self.solid_at(diagonal))
    }
  }

  /// Emits the two crossed planes of a plant at `cell` (Spec 13.2.1).
  fn cross(&mut self, cell: [usize; 3], info: StateInfo) {
    let value = |key| self.content.blocks.value(self.state_at(cell), key);
    let kind = self.content.blocks.def(info.block).kind;
    let bush = kind == BlockKind::SweetBerryBush;
    // A lit Redstone Torch shows its lit tile (R303), the halves of a tall
    // plant show their own (R556), and a berry bush that of its age.
    let texture = if self.lit_as_a_whole_in(cell) {
      TextureId::for_lit(info.block)
    } else if bush {
      let age = value(PropertyKey::Age).expect("a berry bush has an age");
      TextureId::for_part(info.block, ROLE_STAGE_FIRST + usize::from(age))
    } else if kind == BlockKind::BigDripleaf {
      // The leaf lies on the top of its stem (R556).
      let stem = self.content.blocks.id(BlockKind::BigDripleafStem);
      TextureId::for_face(stem, Direction::North, None)
    } else {
      let face = match value(PropertyKey::DoubleBlockHalf) {
        Some(1) => Direction::Up,
        Some(_) => Direction::Down,
        None => Direction::North,
      };
      TextureId::for_face(info.block, face, None)
    };
    self.cross_with(cell, info, texture);
    self.flower_head(cell, info);
    self.dripleaf(cell, info);
  }

  /// The flower of a Sunflower's upper half: its front picture on an upright
  /// plane that looks east, seen from both sides (R556, APPROX: the spec
  /// says only that it always faces east).
  fn flower_head(&mut self, cell: [usize; 3], info: StateInfo) {
    let blocks = &self.content.blocks;
    let sunflower = BlockKind::TallFlower(TallFlower::Sunflower);
    let state = self.state_at(cell);
    let half = blocks.value(state, PropertyKey::DoubleBlockHalf);
    if blocks.def(info.block).kind != sunflower || half != Some(1) {
      return;
    }
    let texture = TextureId::for_part(info.block, ROLE_FRONT);
    let plane = [
      [FLOWER_HEAD_X, 0.0, 1.0],
      [FLOWER_HEAD_X, 0.0, 0.0],
      [FLOWER_HEAD_X, 1.0, 0.0],
      [FLOWER_HEAD_X, 1.0, 1.0],
    ];
    self.planes(cell, info, texture, &[plane], WHITE);
  }

  /// The flat leaves of a dripleaf: the one of a Big Dripleaf over the whole
  /// cell, and two of the upper half of a Small Dripleaf, whose file shows a
  /// leaf in one quarter (R556, APPROX heights).
  fn dripleaf(&mut self, cell: [usize; 3], info: StateInfo) {
    let blocks = &self.content.blocks;
    let state = self.state_at(cell);
    let half = blocks.value(state, PropertyKey::DoubleBlockHalf);
    let flat = |y: f32| {
      [[0.0, y, 1.0], [1.0, y, 1.0], [1.0, y, 0.0], [0.0, y, 0.0]]
    };
    match blocks.def(info.block).kind {
      BlockKind::BigDripleaf => {
        let texture = TextureId::for_part(info.block, ROLE_TOP);
        self.planes(cell, info, texture, &[flat(BIG_LEAF_Y)], WHITE);
      }
      BlockKind::SmallDripleaf if half == Some(1) => {
        let texture = TextureId::for_part(info.block, ROLE_FRONT);
        let [a, b] = SMALL_LEAF_Y;
        let [p, q, r, s] = flat(b);
        let leaves = [flat(a), [r, s, p, q]];
        self.planes(cell, info, texture, &leaves, WHITE);
      }
      _ => {}
    }
  }

  /// The flames of a lit campfire: two crossed planes over it (R556).
  fn campfire_flames(&mut self, cell: [usize; 3], info: StateInfo) {
    if !self.lit_as_a_whole_in(cell) {
      return;
    }
    let flames = StateInfo {
      render_layer: RenderLayer::Cutout,
      ..info
    };
    let texture = TextureId::for_part(info.block, ROLE_INNER);
    let planes = CROSS_PLANES.map(|plane| {
      plane.map(|[x, y, z]| [x, y + CAMPFIRE_FLAME_Y, z])
    });
    self.planes(cell, flames, texture, &planes, WHITE);
  }

  /// Whether the box `b` of `info` is the plate of a lever, which is wider
  /// than its handle is thick.
  fn is_lever_plate(&self, info: StateInfo, b: &CellBox) -> bool {
    self.content.blocks.def(info.block).model == BlockModel::Lever
      && (0..3).all(|axis| b[1][axis] - b[0][axis] > LEVER_HANDLE_WIDTH)
  }

  /// The plant in a flower pot: two crossed planes over the pot with the
  /// plant's own tile (R556).
  fn potted_plant(&mut self, cell: [usize; 3], info: StateInfo) {
    let kind = self.content.blocks.def(info.block).kind;
    let BlockKind::Potted(potted) = kind else {
      return;
    };
    let plant = self.content.blocks.id(potted.plant());
    let texture = TextureId::for_face(plant, Direction::North, None);
    let state = self.content.blocks.def(plant).default_state;
    let plant_info = *self.content.blocks.info(state);
    let tint = self.face_tint(plant_info.tint, texture, cell);
    let cutout = StateInfo {
      render_layer: RenderLayer::Cutout,
      ..info
    };
    let planes = CROSS_PLANES.map(|plane| {
      plane.map(|[x, y, z]| {
        let across = |c: f32| 0.5 + (c - 0.5) * POTTED_WIDTH;
        [across(x), POTTED_BASE + y * (1.0 - POTTED_BASE), across(z)]
      })
    });
    self.planes(cell, cutout, texture, &planes, tint);
  }

  /// Emits the two crossed planes at `cell`, drawn with the tile `texture`
  /// (L6075). `cross` and the crop stages pick the tile.
  fn cross_with(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    texture: TextureId,
  ) {
    let tint = self.face_tint(info.tint, texture, cell);
    self.planes(cell, info, texture, &CROSS_PLANES, tint);
  }

  /// Emits `planes`, each given by its corners in the order of `CROSS_UV`
  /// in cell units, with the tile `texture` on both sides.
  fn planes(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    texture: TextureId,
    planes: &[[[f32; 3]; 4]],
    tint: Rgb,
  ) {
    let (block_light, sky_light) = self.light_at(cell);
    let local = local_position(cell, [0.0; 3]);
    for plane in planes {
      for order in CROSS_SIDES {
        for k in order {
          let p = plane[k];
          let position = [local[0] + p[0], local[1] + p[1], local[2] + p[2]];
          let vertex = Vertex {
            position,
            uv: CROSS_UV[k],
            tile: texture.index() as u32,
            block_light: f32::from(block_light),
            sky_light: f32::from(sky_light),
            shade: CROSS_SHADE,
            tint: unit_rgb(tint),
            looks: None,
          };
          self.layer_mut(info.render_layer).push(vertex);
        }
      }
    }
  }

  /// The flat dot of Redstone Wire (R300): one quad on the floor of the
  /// cell, drawn on both faces in the cutout layer. The dot takes the
  /// power tint of its level (Spec 13.1.7 (L6054)). The connection lines
  /// are not drawn (gap, R300).
  fn flat_wire(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let texture = TextureId::for_face(info.block, Direction::Up, None);
    let level = self.content.blocks.value(state, PropertyKey::Power);
    let level = level.expect("Redstone Wire has a power level");
    let tint = wire_tint(level);
    let (block_light, sky_light) = self.light_at(cell);
    let local = local_position(cell, [0.0; 3]);
    for order in CROSS_SIDES {
      for k in order {
        let p = WIRE_QUAD[k];
        let vertex = Vertex {
          position: [local[0] + p[0], local[1] + p[1], local[2] + p[2]],
          uv: CROSS_UV[k],
          tile: texture.index() as u32,
          block_light: f32::from(block_light),
          sky_light: f32::from(sky_light),
          shade: CROSS_SHADE,
          tint,
          looks: None,
        };
        self.layer_mut(info.render_layer).push(vertex);
      }
    }
  }

  /// The flat picture of a rail (R310): one quad on the floor of the cell,
  /// drawn on both faces in the cutout layer. An east-west shape turns the
  /// picture a quarter turn. A curve takes the corner picture (its own
  /// picture when the rail has none, gap). A rising shape is a slope from
  /// the floor at its low end to the top of the cell at its high end
  /// (APPROX, R310). A powered rail shows its `_on` picture while its flag
  /// is set.
  fn flat_rail(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let shape = self.content.blocks.value(state, PropertyKey::RailShape);
    let shape = RailShape::from_index(shape.expect("a rail has a shape"));
    let lit =
      self.content.blocks.value(state, PropertyKey::Powered) == Some(1);
    let corner = matches!(
      shape,
      RailShape::NorthEast
        | RailShape::NorthWest
        | RailShape::SouthEast
        | RailShape::SouthWest
    );
    let texture = if lit {
      TextureId::for_lit(info.block)
    } else if corner {
      TextureId::for_part(info.block, ROLE_RAIL_CORNER)
    } else {
      TextureId::for_face(info.block, Direction::Up, None)
    };
    let uv = if rail_turned(shape) { ROTATED_UV } else { CROSS_UV };
    let quad = rail_quad(rail_rise(shape));
    let (block_light, sky_light) = self.light_at(cell);
    let local = local_position(cell, [0.0; 3]);
    for order in CROSS_SIDES {
      for k in order {
        let p = quad[k];
        let vertex = Vertex {
          position: [local[0] + p[0], local[1] + p[1], local[2] + p[2]],
          uv: uv[k],
          tile: texture.index() as u32,
          block_light: f32::from(block_light),
          sky_light: f32::from(sky_light),
          shade: CROSS_SHADE,
          tint: [1.0, 1.0, 1.0],
          looks: None,
        };
        self.layer_mut(info.render_layer).push(vertex);
      }
    }
  }

  /// Crossed planes across the outline box of the cell (R224): the cross
  /// planes of `cross`, scaled from the unit cell into the box. A lit cave
  /// vine shows its lit tile (R251).
  fn boxed_cross(&mut self, cell: [usize; 3], info: StateInfo) {
    let texture = if self.lit_as_a_whole_in(cell) {
      TextureId::for_lit(info.block)
    } else {
      TextureId::for_face(info.block, Direction::North, None)
    };
    let tint = self.face_tint(info.tint, texture, cell);
    let (block_light, sky_light) = self.light_at(cell);
    let local = local_position(cell, [0.0; 3]);
    let bounds = self.content.blocks.shape(info.outline)[0];
    let lo = [
      bounds.min.x as f32,
      bounds.min.y as f32,
      bounds.min.z as f32,
    ];
    let size = [
      (bounds.max.x - bounds.min.x) as f32,
      (bounds.max.y - bounds.min.y) as f32,
      (bounds.max.z - bounds.min.z) as f32,
    ];
    for plane in &CROSS_PLANES {
      for order in CROSS_SIDES {
        for k in order {
          let p = plane[k];
          let position = [
            local[0] + lo[0] + p[0] * size[0],
            local[1] + lo[1] + p[1] * size[1],
            local[2] + lo[2] + p[2] * size[2],
          ];
          let vertex = Vertex {
            position,
            uv: CROSS_UV[k],
            tile: texture.index() as u32,
            block_light: f32::from(block_light),
            sky_light: f32::from(sky_light),
            shade: CROSS_SHADE,
            tint: unit_rgb(tint),
            looks: None,
          };
          self.layer_mut(info.render_layer).push(vertex);
        }
      }
    }
  }

  /// A wall torch: a stick leaning out from the wall it hangs from, drawn
  /// as two crossed planes like a standing torch. The stick stands
  /// `WALL_TORCH_OUT` blocks from the wall at `WALL_TORCH_BASE` height and
  /// leans `WALL_TORCH_LEAN` degrees away from the wall as it rises
  /// (own placement, R167). The wall is on the side opposite the facing.
  fn wall_torch(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let facing = self
      .content
      .blocks
      .value(state, PropertyKey::HorizontalFacing)
      .map(usize::from)
      .expect("a wall torch has a horizontal facing");
    // A wall torch is drawn with the texture of its standing torch, which
    // the pack names (R167).
    let standing = match self.content.blocks.def(info.block).kind {
      BlockKind::WallTorch => BlockKind::Torch,
      BlockKind::SoulWallTorch => BlockKind::SoulTorch,
      BlockKind::CopperWallTorch => BlockKind::CopperTorch,
      BlockKind::RedstoneWallTorch => BlockKind::RedstoneTorch,
      other => other,
    };
    // A lit Redstone Torch shows its lit tile (R303).
    let standing_id = self.content.blocks.id(standing);
    let texture = if self.lit_as_a_whole_in(cell) {
      TextureId::for_lit(standing_id)
    } else {
      TextureId::for_face(standing_id, Direction::North, None)
    };
    let tint = self.face_tint(info.tint, texture, cell);
    let (block_light, sky_light) = self.light_at(cell);
    let [fx, fz] = horizontal_unit(Direction::HORIZONTAL[facing]);
    let out = [fx, 0.0, fz];
    let across = [-fz, 0.0, fx];
    let (sin, cos) = WALL_TORCH_LEAN.to_radians().sin_cos();
    let up = [out[0] * sin, cos, out[2] * sin];
    let back = -0.5 + WALL_TORCH_OUT;
    let base = [0.5 + out[0] * back, WALL_TORCH_BASE, 0.5 + out[2] * back];
    let point = |s: f32, w: f32, side: [f32; 3]| -> [f32; 3] {
      let p = [
        base[0] + up[0] * WALL_TORCH_LENGTH * s + side[0] * 0.5 * w,
        base[1] + up[1] * WALL_TORCH_LENGTH * s,
        base[2] + up[2] * WALL_TORCH_LENGTH * s + side[2] * 0.5 * w,
      ];
      local_position(cell, p)
    };
    for side in [across, out] {
      let corners = [
        point(0.0, -1.0, side),
        point(0.0, 1.0, side),
        point(1.0, 1.0, side),
        point(1.0, -1.0, side),
      ];
      for order in CROSS_SIDES {
        for k in order {
          let vertex = Vertex {
            position: corners[k],
            uv: CROSS_UV[k],
            tile: texture.index() as u32,
            block_light: f32::from(block_light),
            sky_light: f32::from(sky_light),
            shade: CROSS_SHADE,
            tint: unit_rgb(tint),
            looks: None,
          };
          self.layer_mut(info.render_layer).push(vertex);
        }
      }
    }
  }

  /// The tint of a face: the biome colour when the tile is tinted and the
  /// block has a tint (Spec 13.1.7), white otherwise.
  fn face_tint(
    &self,
    kind: TintKind,
    texture: TextureId,
    cell: [usize; 3],
  ) -> Rgb {
    if kind == TintKind::None || !self.atlas.is_tinted(texture) {
      return WHITE;
    }
    let biome = self.snapshot.biome(cell[0], cell[2]);
    let origin = self.snapshot.pos().min_block();
    let wx = origin.x + cell[0] as i32 - 1;
    let wz = origin.z + cell[2] as i32 - 1;
    biome_tint(self.content, kind, biome, wx, wz)
  }

  /// The atlas tile list of one render layer, for appending to.
  fn layer_mut(&mut self, layer: RenderLayer) -> &mut Vec<Vertex> {
    match layer {
      RenderLayer::Solid => &mut self.solid,
      RenderLayer::Cutout => &mut self.cutout,
      RenderLayer::Translucent => &mut self.translucent,
    }
  }

  /// The state of snapshot cell `cell`.
  fn state_at(&self, cell: [usize; 3]) -> BlockStateId {
    self.snapshot.state(cell[0], cell[1], cell[2])
  }

  /// Whether `state`, a cell of a wing gate, is the middle one, from which
  /// the whole gate is drawn (R632).
  fn is_gate_heart(&self, state: BlockStateId) -> bool {
    let cell = self.content.blocks.value(state, PropertyKey::GateCell);
    cell == Some(GATE_HEART)
  }

  /// The block and sky light of snapshot cell `cell`.
  fn light_at(&self, cell: [usize; 3]) -> (u8, u8) {
    let block = self.snapshot.block_light(cell[0], cell[1], cell[2]);
    let sky = self.snapshot.sky_light(cell[0], cell[1], cell[2]);
    (block, sky)
  }

  /// Whether snapshot cell `cell` is a full, opaque cube.
  fn solid_at(&self, cell: [usize; 3]) -> bool {
    let info = self.content.blocks.info(self.state_at(cell));
    info.flags.contains(StateFlags::FULL_CUBE)
  }

  /// Whether the block at snapshot cell `cell` shows its filled top: a
  /// Composter at the ready level (R231), an inverted Daylight Detector
  /// (R306), a Wing Loom at work (R600), or a Sculk Catalyst in bloom
  /// (R679).
  fn filled_top_in(&self, cell: [usize; 3], info: StateInfo) -> bool {
    let state = self.state_at(cell);
    match self.content.blocks.def(info.block).kind {
      BlockKind::Composter => {
        self.content.blocks.value(state, PropertyKey::Level)
          == Some(COMPOSTER_READY_LEVEL)
      }
      BlockKind::DaylightDetector => {
        self.content.blocks.value(state, PropertyKey::Inverted) == Some(1)
      }
      BlockKind::WingLoom => {
        self.content.blocks.value(state, PropertyKey::Lit) == Some(1)
      }
      BlockKind::SculkCatalyst => self.blooms_in(cell),
      _ => false,
    }
  }

  /// Whether snapshot cell `cell` holds a Sculk Catalyst in its bloom
  /// (R679).
  fn blooms_in(&self, cell: [usize; 3]) -> bool {
    let state = self.state_at(cell);
    let blocks = &self.content.blocks;
    blocks.kind_of(state) == BlockKind::SculkCatalyst
      && blocks.value(state, PropertyKey::Bloom) == Some(1)
  }

  /// Whether the block at snapshot cell `cell` is lit as a whole, so that
  /// every face shows its lit tile: a lit Redstone Lamp (R233), a
  /// lit Candle of any colour (R235), a Cave Vines with berries (R251), a
  /// lit Campfire or Soul Campfire (R253), a lit Redstone Torch (R303), or a
  /// lit Brazier (R528), Warded Lamp (R531) or Ship Lamp (R600). A Repeater
  /// or Comparator is lit while powered (R304).
  fn lit_as_a_whole_in(&self, cell: [usize; 3]) -> bool {
    let state = self.state_at(cell);
    if self.content.blocks.kind_of(state).is_diode() {
      let powered = self.content.blocks.value(state, PropertyKey::Powered);
      return powered == Some(1);
    }
    let lit_kind = matches!(
      self.content.blocks.kind_of(state),
      BlockKind::RedstoneLamp
        | BlockKind::Candle
        | BlockKind::DyedCandle(_)
        | BlockKind::CopperBulb(_)
        | BlockKind::CaveVines
        | BlockKind::CaveVinesPlant
        | BlockKind::Campfire
        | BlockKind::SoulCampfire
        | BlockKind::RedstoneTorch
        | BlockKind::RedstoneWallTorch
        | BlockKind::Brazier
        | BlockKind::WardedLamp
        | BlockKind::ShipLamp
    );
    lit_kind && self.content.blocks.value(state, PropertyKey::Lit) == Some(1)
  }

  /// The state tile of a pointed dripstone or sulfur spike at snapshot cell
  /// `cell`, from its thickness and direction (R250), or None for any other
  /// block.
  fn speleothem_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
  ) -> Option<TextureId> {
    let state = self.state_at(cell);
    if !matches!(
      self.content.blocks.kind_of(state),
      BlockKind::PointedDripstone | BlockKind::SulfurSpike
    ) {
      return None;
    }
    let blocks = &self.content.blocks;
    let thickness = blocks.value(state, PropertyKey::SpeleothemThickness)?;
    let direction = blocks.value(state, PropertyKey::VerticalDirection)?;
    Some(TextureId::for_speleothem(info.block, thickness, direction))
  }

  /// The state tile of a dried ghast at snapshot cell `cell`, on `face`: its
  /// side, top, or bottom picture in its hydration state (R253, APPROX), or
  /// None for any other block.
  fn hydration_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    face: Direction,
  ) -> Option<TextureId> {
    let state = self.state_at(cell);
    let blocks = &self.content.blocks;
    if blocks.kind_of(state) != BlockKind::DriedGhast {
      return None;
    }
    let hydration = blocks.value(state, PropertyKey::Hydration)?;
    let face_role = match face {
      Direction::Up => ROLE_TOP,
      Direction::Down => ROLE_BOTTOM,
      _ => ROLE_SIDE,
    };
    Some(TextureId::for_hydration(info.block, hydration, face_role))
  }

  /// The cracked tile of the Turtle Egg at snapshot cell `cell`, when its
  /// hatch stage is 1 or 2 (R238), or None for any other block or stage.
  fn cracked_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
  ) -> Option<TextureId> {
    let state = self.state_at(cell);
    if self.content.blocks.kind_of(state) != BlockKind::TurtleEgg {
      return None;
    }
    let hatch = self.content.blocks.value(state, PropertyKey::Hatch)?;
    TextureId::for_cracked(info.block, hatch)
  }

  /// Whether `face` of the block at snapshot cell `cell` shows the inside
  /// picture: the top of a chest's body, which its lid uncovers (R223), or
  /// the +X face of a cake that has a bite out of it (APPROX, R239).
  fn inside_face_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    face: Direction,
  ) -> bool {
    match self.content.blocks.def(info.block).kind {
      kind if kind.is_chest() => face == Direction::Up,
      BlockKind::Cake => {
        face == Direction::East
          && self
            .content
            .blocks
            .value(self.state_at(cell), PropertyKey::Bites)
            .is_some_and(|bites| bites > 0)
      }
      _ => false,
    }
  }

  /// Whether the horizontal `face` of the block at snapshot cell `cell`
  /// shows its filled picture: a chiseled bookshelf with any slot holding
  /// an item (APPROX, R239). The spec names no facing, so every side counts.
  fn filled_side_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    face: Direction,
  ) -> bool {
    let kind = self.content.blocks.def(info.block).kind;
    if kind != BlockKind::ChiseledBookshelf
      || matches!(face, Direction::Up | Direction::Down)
    {
      return false;
    }
    let state = self.state_at(cell);
    SLOT_KEYS
      .iter()
      .any(|&key| self.content.blocks.value(state, key) == Some(1))
  }

  /// The part role of a face of box `b` of `info`, for a block whose parts
  /// have their own picture (R245, APPROX), or None for the other boxes.
  ///
  /// The walls of a Cauldron rise to the top of the cell, so its floor is
  /// the box whose top face is lower than that: the top of the floor shows
  /// the inside picture. The base of a Brewing Stand is the box whose top is
  /// `BREWING_BASE_TOP`, and every face of it shows the base picture. The
  /// candle of a Candle Cake is the box from `CANDLE_CAKE_TOP` up (R260).
  fn part_role_in(
    &self,
    cell: [usize; 3],
    info: StateInfo,
    b: &CellBox,
    face: Direction,
  ) -> Option<usize> {
    let model = self.content.blocks.def(info.block).model;
    if let Some(role) = self.state_role(self.state_at(cell), model, face) {
      return Some(role);
    }
    match model {
      // R309: a piston's front is its top picture, the face opposite its
      // front is its bottom, and the other four are its sides (APPROX).
      BlockModel::Piston => {
        let state = self.state_at(cell);
        let raw = self.content.blocks.value(state, PropertyKey::Facing)?;
        Some(piston_face_role(face, Direction::ALL[usize::from(raw)]))
      }
      // R309: a piston head's plate takes its top picture, or the sticky one
      // when it is sticky; the plate's other faces take the side picture,
      // and the pole takes the inner picture (APPROX).
      BlockModel::PistonHead => {
        let state = self.state_at(cell);
        let raw = self.content.blocks.value(state, PropertyKey::Facing)?;
        let facing = Direction::ALL[usize::from(raw)];
        if !is_plate(b, facing) {
          Some(ROLE_BOTTOM)
        } else if face != facing {
          Some(ROLE_SIDE)
        } else if self.content.blocks.value(state, PropertyKey::PistonType)
          == Some(1)
        {
          Some(ROLE_FRONT)
        } else {
          Some(ROLE_TOP)
        }
      }
      // R681: the base of a shulker box has its bottom behind the way it
      // opens, and its sides round that way.
      BlockModel::ShulkerBox => {
        let state = self.state_at(cell);
        let way = self.lid_way(state, self.content.blocks.kind_of(state))?;
        Some(part_role(face, way, ROLE_BOTTOM))
      }
      BlockModel::Cauldron
        if face == Direction::Up && b[1][1] < UNIT_BOX[1][1] =>
      {
        Some(ROLE_INNER)
      }
      BlockModel::BrewingStand if b[1][1] == BREWING_BASE_TOP => {
        Some(ROLE_BASE)
      }
      // The candle of a Candle Cake shows its candle's plain picture, or its
      // lit picture while lit, on every face (R260).
      BlockModel::CandleCake if b[0][1] == CANDLE_CAKE_TOP => {
        let state = self.state_at(cell);
        let lit = self.content.blocks.value(state, PropertyKey::Lit);
        Some(if lit == Some(1) { ROLE_LIT } else { ROLE_INNER })
      }
      BlockModel::Hopper
        if face == Direction::Up
          && b[1][1] >= HOPPER_INSIDE_TOP
          && b[1][1] < UNIT_BOX[1][1] =>
      {
        Some(ROLE_INNER)
      }
      _ => None,
    }
  }

  /// The way the lid of a shulker box of `kind` in `state` opens (R681), or
  /// None for any other block.
  fn lid_way(
    &self,
    state: BlockStateId,
    kind: BlockKind,
  ) -> Option<Direction> {
    if !kind.is_shulker_box() {
      return None;
    }
    let raw = self.content.blocks.value(state, PropertyKey::Facing)?;
    Some(Direction::from_index(usize::from(raw)))
  }

  /// The front of a block with a facing property, and whether it is lit
  /// (R200, R201), or None for a block with no facing.
  fn front_of(&self, state: BlockStateId) -> Option<Front> {
    let kind = self.content.blocks.kind_of(state);
    if has_six_way_front(kind) {
      // A barrel's lid faces its six-way facing, and shows its open top
      // while open (R223). A Dispenser, Dropper, Observer, or Crafter faces
      // its six-way facing, and has no lit front yet (R234, R244).
      let raw = self.content.blocks.value(state, PropertyKey::Facing)?;
      let open = kind == BlockKind::Barrel
        && self.content.blocks.value(state, PropertyKey::Open) == Some(1);
      return Some(Front {
        direction: Direction::ALL[usize::from(raw)],
        lit: open,
      });
    }
    let raw = self
      .content
      .blocks
      .value(state, PropertyKey::HorizontalFacing)?;
    let lit = self.shows_lit_front(state);
    Some(Front {
      direction: Direction::HORIZONTAL[usize::from(raw)],
      lit,
    })
  }

  /// Whether the front of `state` is its lit front: a lit furnace, or a
  /// Bee Nest or Beehive at the full honey level (R232).
  fn shows_lit_front(&self, state: BlockStateId) -> bool {
    let blocks = &self.content.blocks;
    match blocks.kind_of(state) {
      BlockKind::BeeNest | BlockKind::Beehive => {
        let level = blocks.value(state, PropertyKey::HoneyLevel);
        level == Some(HONEY_FULL_LEVEL)
      }
      _ => blocks.value(state, PropertyKey::Lit) == Some(1),
    }
  }

  /// The axis of a column block, from its `axis` property.
  fn column_axis(&self, state: BlockStateId) -> Axis {
    let raw = self
      .content
      .blocks
      .value(state, PropertyKey::Axis)
      .expect("a column block declares its axis");
    Axis::from_index(raw)
  }
}

/// The block position of the padded `cell` of a section at `origin`.
///
/// The cells are padded by one on each side, so cell `c` is at local
/// `c - 1` in the section (R223, R439).
fn cell_pos(origin: BlockPos, cell: [usize; 3]) -> BlockPos {
  BlockPos::new(
    origin.x + (cell[0] - 1) as i32,
    origin.y + (cell[1] - 1) as i32,
    origin.z + (cell[2] - 1) as i32,
  )
}

/// The tint of a Redstone Wire dot at `level` (R300, Spec 13.1.7 (L6054)):
/// dark red at 0 to bright red at 15. APPROX: the red channel runs from
/// 75 (0x4B) to 255 (0xFF), and the spec gives no values.
fn wire_tint(level: u8) -> [f32; 3] {
  let t = f32::from(level.min(15)) / 15.0;
  let dark = 75.0_f32 / 255.0;
  [dark + (1.0 - dark) * t, 0.0, 0.0]
}

/// Whether a rail's picture is turned a quarter turn: the east-west shapes,
/// straight or ascending (R310). The north-south picture is the file as the
/// pack has it.
fn rail_turned(shape: RailShape) -> bool {
  matches!(
    shape,
    RailShape::EastWest | RailShape::AscendingEast | RailShape::AscendingWest
  )
}

/// The direction a rising rail climbs toward, or `None` for a flat shape or
/// a curve (R310, APPROX).
fn rail_rise(shape: RailShape) -> Option<Direction> {
  match shape {
    RailShape::AscendingEast => Some(Direction::East),
    RailShape::AscendingWest => Some(Direction::West),
    RailShape::AscendingNorth => Some(Direction::North),
    RailShape::AscendingSouth => Some(Direction::South),
    _ => None,
  }
}

/// The four corners of a rail's picture, in the order `CROSS_UV` names
/// (R310). The floor is `RAIL_HEIGHT` up. A rising rail lifts the two
/// corners on its high side to one block up, so the picture slopes across
/// the cell.
fn rail_quad(rise: Option<Direction>) -> [[f32; 3]; 4] {
  let mut quad = [
    [0.0, RAIL_HEIGHT, 0.0],
    [1.0, RAIL_HEIGHT, 0.0],
    [1.0, RAIL_HEIGHT, 1.0],
    [0.0, RAIL_HEIGHT, 1.0],
  ];
  let high: &[usize] = match rise {
    Some(Direction::East) => &[1, 2],
    Some(Direction::West) => &[0, 3],
    Some(Direction::South) => &[2, 3],
    Some(Direction::North) => &[0, 1],
    _ => &[],
  };
  for &k in high {
    quad[k][1] = 1.0 + RAIL_HEIGHT;
  }
  quad
}

/// The texture coordinates of the point `p` of a cube's face `face`, with
/// `p` from 0 to 1 across the cube.
///
/// The left edge of a picture is at the left of one who looks at the face
/// from outside, so no face shows it mirrored (R556).
fn face_uv(face: Direction, p: [f32; 3]) -> [f32; 2] {
  match face {
    Direction::Up | Direction::Down => [p[0], p[2]],
    Direction::North => [1.0 - p[0], 1.0 - p[1]],
    Direction::South => [p[0], 1.0 - p[1]],
    Direction::West => [p[2], 1.0 - p[1]],
    Direction::East => [1.0 - p[2], 1.0 - p[1]],
  }
}

/// The triangle order of a face: front when its normal points positive.
fn quad_order(face: Direction) -> [usize; 6] {
  if is_positive(face) {
    QUAD_FRONT
  } else {
    QUAD_BACK
  }
}

/// The nominal fill height of a fluid of amount `n`, which is `n / 9` of
/// a block (water document section 11). Full height is set by the caller.
fn nominal_fill(fluid: FluidState) -> f32 {
  f32::from(fluid.amount) / FILL_DIVISOR
}

/// The cell-unit position of corner `corner` (an index into `FACE_CORNERS`)
/// of a fluid face, whose top corners sit at the heights `top` (R457).
fn fluid_corner(
  face: Direction,
  top: &[[f32; 2]; 2],
  corner: usize,
) -> [f32; 3] {
  let (cu, cv) = FACE_CORNERS[corner];
  let (a, u, v) = plane_axes(face);
  let mut p = [0.0_f32; 3];
  p[a] = if is_positive(face) { 1.0 } else { 0.0 };
  p[u] = cu as f32;
  p[v] = cv as f32;
  // The top corners rise to the height of their column, and the bottom
  // corners stay at 0. On a side the vertical axis is `u` or `v`.
  let height = top[p[0] as usize][p[2] as usize];
  if p[1] > 0.5 {
    p[1] = height;
  }
  p
}

/// The offset of one step towards `face`, as (x, y, z) steps.
fn offset_of(face: Direction) -> [i32; 3] {
  let (dx, dy, dz) = face.offset();
  [dx, dy, dz]
}

/// Whether `face` points towards the positive end of its axis.
fn is_positive(face: Direction) -> bool {
  offset_of(face).iter().sum::<i32>() > 0
}

/// The picture role of a face of a piston base facing `facing` (R309): the
/// front is the top picture, the face opposite the front is the bottom, and
/// the other four faces are the sides.
fn piston_face_role(face: Direction, facing: Direction) -> usize {
  if face == facing {
    ROLE_FRONT
  } else if face == facing.opposite() {
    ROLE_BOTTOM
  } else {
    ROLE_SIDE
  }
}

/// Whether the box `b` is the plate of a piston head facing `facing` (R309):
/// the plate spans the whole cell across the two axes that are not the
/// facing's, where the pole spans a quarter of it.
fn is_plate(b: &CellBox, facing: Direction) -> bool {
  let axis = usize::from(facing.axis().index());
  (0..3)
    .filter(|&a| a != axis)
    .all(|a| b[1][a] - b[0][a] > 0.5)
}

/// The axis of `face` and the two axes of its plane, as (axis, u, v).
fn plane_axes(face: Direction) -> (usize, usize, usize) {
  let axis = usize::from(face.axis().index());
  (axis, (axis + 1) % 3, (axis + 2) % 3)
}

/// The cell step a corner at `c` (cell units) lies towards: -1 at the low
/// edge, 1 at the high edge, 0 inside the cell (structural, R123).
fn edge_step(c: f32) -> i32 {
  if c >= 1.0 {
    1
  } else if c <= 0.0 {
    -1
  } else {
    0
  }
}

/// A block-unit box from the registry as a cell-unit box.
fn cell_box(b: &Aabb) -> CellBox {
  [
    [b.min.x as f32, b.min.y as f32, b.min.z as f32],
    [b.max.x as f32, b.max.y as f32, b.max.z as f32],
  ]
}

/// The (u, v) areas, as [u0, u1, v0, v1], of the boxes of a neighbour that
/// lie flush against the plane that `face` crosses into it (Spec 13.1.2).
fn flush_areas(boxes: &[Aabb], face: Direction) -> Vec<[f32; 4]> {
  let (axis, u, v) = plane_axes(face);
  let positive = is_positive(face);
  boxes
    .iter()
    .map(cell_box)
    .filter(|b| {
      if positive {
        b[0][axis] == 0.0
      } else {
        b[1][axis] == 1.0
      }
    })
    .map(|b| [b[0][u], b[1][u], b[0][v], b[1][v]])
    .collect()
}

/// Whether the rectangles `rects` cover `area`, each as [u0, u1, v0, v1].
///
/// Exact for boxes on the 1/16 grid: the grid cut by every edge of `area`
/// and of `rects` lies wholly inside or outside each rectangle, so the
/// middle of each grid cell decides it.
fn covers_area(area: [f32; 4], rects: &[[f32; 4]]) -> bool {
  let mut us = vec![area[0], area[1]];
  let mut vs = vec![area[2], area[3]];
  for r in rects {
    for c in [r[0], r[1]] {
      if c > area[0] && c < area[1] {
        us.push(c);
      }
    }
    for c in [r[2], r[3]] {
      if c > area[2] && c < area[3] {
        vs.push(c);
      }
    }
  }
  us.sort_by(f32::total_cmp);
  us.dedup();
  vs.sort_by(f32::total_cmp);
  vs.dedup();
  for du in us.windows(2) {
    for dv in vs.windows(2) {
      let mu = (du[0] + du[1]) / 2.0;
      let mv = (dv[0] + dv[1]) / 2.0;
      let found = rects
        .iter()
        .any(|r| r[0] <= mu && mu <= r[1] && r[2] <= mv && mv <= r[3]);
      if !found {
        return false;
      }
    }
  }
  true
}

/// The snapshot cell `c` moved by `d`.
///
/// # Panics
///
/// When the move leaves the snapshot's low side (the border is one cell
/// wide, so a neighbour of a section cell never does).
fn offset_cell(c: [usize; 3], d: [i32; 3]) -> [usize; 3] {
  let mut out = [0; 3];
  for k in 0..3 {
    let moved = c[k] as i64 + i64::from(d[k]);
    out[k] = usize::try_from(moved)
      .expect("a face neighbour lies in the snapshot border");
  }
  out
}

/// The section-local position of corner `p` (0 to 1 inside the cell) of
/// snapshot cell `cell`.
fn local_position(cell: [usize; 3], p: [f32; 3]) -> [f32; 3] {
  let mut out = [0.0; 3];
  for k in 0..3 {
    out[k] = (cell[k] - 1) as f32 + p[k];
  }
  out
}

/// The shade of a face (Spec 13.1.3 (L6014)).
fn face_shade(face: Direction) -> f32 {
  match face {
    Direction::Up => SHADE_TOP,
    Direction::Down => SHADE_BOTTOM,
    Direction::North | Direction::South => SHADE_NORTH_SOUTH,
    Direction::West | Direction::East => SHADE_WEST_EAST,
  }
}

/// A colour as three channel fractions in 0 to 1.
fn unit_rgb(c: Rgb) -> [f32; 3] {
  [
    f32::from(c.r) / 255.0,
    f32::from(c.g) / 255.0,
    f32::from(c.b) / 255.0,
  ]
}

/// The horizontal unit vector of `d` as (`x`, `z`), for a horizontal
/// direction (R167).
fn horizontal_unit(d: Direction) -> [f32; 2] {
  match d {
    Direction::East => [1.0, 0.0],
    Direction::West => [-1.0, 0.0],
    Direction::South => [0.0, 1.0],
    _ => [0.0, -1.0],
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;
  use haiku_content::{
    Biome, BlockKind, CopperStage, DyeColor, PropertyKey, RockKind,
    WoodType,
  };
  use haiku_core::SectionPos;

  /// A snapshot of section (0, 0, 0) with open sky and the given cells
  /// set (snapshot coordinates).
  fn snapshot_with(cells: &[([usize; 3], BlockStateId)]) -> SectionSnapshot {
    let count = SIDE * SIDE * SIDE;
    let mut states = vec![BlockStateId::AIR; count];
    for (c, state) in cells {
      states[(c[1] * SIDE + c[2]) * SIDE + c[0]] = *state;
    }
    SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      1,
      states,
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    )
  }

  #[test]
  fn spec_13_1_2_lone_cube_draws_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let kind = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(kind);
    let snap = snapshot_with(&[([9, 9, 9], stone)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn water_draws_its_faces_in_the_translucent_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let snap = snapshot_with(&[([9, 9, 9], water)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn water_against_stone_loses_the_shared_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let snap = snapshot_with(&[([9, 9, 9], water), ([10, 9, 9], stone)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 5 * 6);
  }

  /// How close two heights in blocks must be to count as equal (R457).
  const FILL_EPS: f32 = 1.0e-5;

  /// Whether `a` and `b` are the same height to within `FILL_EPS`.
  fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < FILL_EPS
  }

  /// The state of `kind` at `Level` value `level` (R457): 0 is a source,
  /// 1 to 7 flow with amount 8 - level, and 8 to 15 fall.
  fn fluid_at_level(
    content: &Content,
    kind: BlockKind,
    level: u8,
  ) -> BlockStateId {
    let base = content.blocks.default_state(kind);
    content.blocks.with_value(base, PropertyKey::Level, level)
  }

  /// The heights above the base of snapshot cell 9 of the top-face
  /// vertices that lie on the plane `x` = `at`.
  fn top_heights_at_x(verts: &[Vertex], at: f32) -> Vec<f32> {
    verts
      .iter()
      .filter(|v| v.shade == SHADE_TOP && near(v.position[0], at))
      .map(|v| v.position[1] - 8.0)
      .collect()
  }

  #[test]
  fn r457_a_lone_source_sits_at_eight_ninths() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let snap = snapshot_with(&[([9, 9, 9], water)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let tops = top_heights(mesh.layer(RenderLayer::Translucent));
    assert_eq!(tops.len(), 6);
    assert!(tops.iter().all(|&h| near(h, 8.0 / 9.0)), "{tops:?}");
  }

  #[test]
  fn r457_a_lone_trickle_sits_at_one_ninth() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let trickle = fluid_at_level(content, BlockKind::Water, 7);
    let amount = content.blocks.info(trickle).fluid.map(|f| f.amount);
    assert_eq!(amount, Some(1));
    let snap = snapshot_with(&[([9, 9, 9], trickle)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let tops = top_heights(mesh.layer(RenderLayer::Translucent));
    assert_eq!(tops.len(), 6);
    assert!(tops.iter().all(|&h| near(h, 1.0 / 9.0)), "{tops:?}");
  }

  #[test]
  fn r457_falling_water_is_full_height() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let falling = fluid_at_level(content, BlockKind::Water, 8);
    let fluid = content.blocks.info(falling).fluid;
    assert!(fluid.is_some_and(|f| f.falling && f.amount == 8));
    let snap = snapshot_with(&[([9, 9, 9], falling)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    let tops = top_heights(verts);
    assert_eq!(tops.len(), 6);
    assert!(tops.iter().all(|&h| near(h, 1.0)), "{tops:?}");
    let highest = verts
      .iter()
      .map(|v| v.position[1] - 8.0)
      .fold(0.0_f32, f32::max);
    assert!(near(highest, 1.0), "highest side: {highest}");
  }

  #[test]
  fn r457_water_under_water_has_no_top_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let snap = snapshot_with(&[([9, 9, 9], water), ([9, 10, 9], water)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    // The lower cell keeps its bottom and four sides, and the upper cell
    // keeps its top and four sides.
    assert_eq!(verts.len(), 10 * 6);
    let capped = verts
      .iter()
      .any(|v| v.shade == SHADE_TOP && near(v.position[1], 9.0));
    assert!(!capped, "the lower cell draws a top face");
  }

  #[test]
  fn r457_neighbours_share_their_corner_heights() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let source = content.blocks.default_state(BlockKind::Water);
    let flowing = fluid_at_level(content, BlockKind::Water, 1);
    let snap = snapshot_with(&[([9, 9, 9], source), ([10, 9, 9], flowing)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    // The shared edge lies at x = 9, between the two cells. Both tops take
    // the mean of 8/9 and 7/9 there.
    let shared = top_heights_at_x(verts, 9.0);
    assert!(!shared.is_empty());
    assert!(shared.iter().all(|&h| near(h, 7.5 / 9.0)), "{shared:?}");
    // The far edges keep the fill height of their own cell.
    let west = top_heights_at_x(verts, 8.0);
    assert!(!west.is_empty());
    assert!(west.iter().all(|&h| near(h, 8.0 / 9.0)), "{west:?}");
    let east = top_heights_at_x(verts, 10.0);
    assert!(!east.is_empty());
    assert!(east.iter().all(|&h| near(h, 7.0 / 9.0)), "{east:?}");
  }

  #[test]
  fn r457_no_face_is_drawn_between_two_water_cells() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let mut cells = Vec::new();
    for x in 9..=10 {
      for y in 9..=10 {
        for z in 9..=10 {
          cells.push(([x, y, z], water));
        }
      }
    }
    let snap = snapshot_with(&cells);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // A 2 by 2 by 2 block has 24 outer squares and no inner one.
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 24 * 6);
  }

  #[test]
  fn r457_a_side_face_rises_to_its_corner_heights() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let source = content.blocks.default_state(BlockKind::Water);
    let trickle = fluid_at_level(content, BlockKind::Water, 7);
    let snap = snapshot_with(&[([9, 9, 9], source), ([10, 9, 9], trickle)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    // The north face of the source lies at z = 8. Its corner at x = 8 is
    // 8/9 high, and its corner at x = 9 is the mean of 8/9 and 1/9, one
    // half. The bottom edge is at 0.
    let north_at = |x: f32| -> Vec<f32> {
      verts
        .iter()
        .filter(|v| v.shade == SHADE_NORTH_SOUTH)
        .filter(|v| near(v.position[0], x) && near(v.position[2], 8.0))
        .map(|v| v.position[1] - 8.0)
        .collect()
    };
    let west = north_at(8.0);
    assert!(west.iter().any(|&h| near(h, 8.0 / 9.0)), "{west:?}");
    assert!(
      west.iter().all(|&h| near(h, 0.0) || near(h, 8.0 / 9.0)),
      "{west:?}"
    );
    let east = north_at(9.0);
    assert!(east.iter().any(|&h| near(h, 0.5)), "{east:?}");
    assert!(
      east.iter().all(|&h| near(h, 0.0) || near(h, 0.5)),
      "{east:?}"
    );
  }

  #[test]
  fn r457_lava_follows_the_same_rule() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let lava = content.blocks.default_state(BlockKind::Lava);
    let lava_flow = fluid_at_level(content, BlockKind::Lava, 1);
    let water = content.blocks.default_state(BlockKind::Water);
    // Lava beside flowing lava shares the mean height, as water does.
    // Two lava sources stacked at (3, 3, 3) and (3, 4, 3) leave the lower
    // one without a top. Water beside lava is another fluid, so its face
    // toward the lava is drawn.
    let snap = snapshot_with(&[
      ([9, 9, 9], lava),
      ([10, 9, 9], lava_flow),
      ([3, 3, 3], lava),
      ([3, 4, 3], lava),
      ([12, 9, 9], lava),
      ([13, 9, 9], water),
    ]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    let shared = top_heights_at_x(solid, 9.0);
    assert!(!shared.is_empty());
    assert!(shared.iter().all(|&h| near(h, 7.5 / 9.0)), "{shared:?}");
    let capped = solid
      .iter()
      .any(|v| v.shade == SHADE_TOP && near(v.position[1], 3.0));
    assert!(!capped, "the lower lava cell draws a top face");
    let water_faces = mesh.layer(RenderLayer::Translucent);
    assert_eq!(water_faces.len(), 6 * 6);
  }

  #[test]
  fn r572_the_water_around_seagrass_closes_the_surface() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let grass = content.blocks.default_state(BlockKind::Seagrass);
    // Seagrass between two cells of water, in water one block deep.
    let snap = snapshot_with(&[
      ([8, 9, 9], water),
      ([9, 9, 9], grass),
      ([10, 9, 9], water),
    ]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    // Each of the three cells has a top, a bottom and two long sides, and
    // the row has two ends. No face lies between two of them.
    assert_eq!(verts.len(), (3 * 4 + 2) * 6);
    let tops = top_heights(verts);
    assert_eq!(tops.len(), 3 * 6);
    assert!(tops.iter().all(|&h| near(h, 8.0 / 9.0)), "{tops:?}");
    assert!(!mesh.layer(RenderLayer::Cutout).is_empty(), "the plant");
  }

  #[test]
  fn r572_seagrass_under_water_draws_no_water_top() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let grass = content.blocks.default_state(BlockKind::Seagrass);
    let snap = snapshot_with(&[([9, 9, 9], grass), ([9, 10, 9], water)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let verts = mesh.layer(RenderLayer::Translucent);
    // As two cells of water: the lower one has no top, and the upper one
    // no bottom.
    assert_eq!(verts.len(), 10 * 6);
    let tops = top_heights(verts);
    assert_eq!(tops.len(), 6);
    assert!(tops.iter().all(|&h| near(h, 1.0 + 8.0 / 9.0)), "{tops:?}");
  }

  #[test]
  fn r572_a_waterlogged_slab_shows_its_water_inside_its_cell() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let wet = |slab| {
      let dry = stone_slab(content, slab);
      let state =
        content.blocks.with_value(dry, PropertyKey::Waterlogged, 1);
      snapshot_with(&[([9, 9, 9], state)])
    };
    let snap = wet(0);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
    let verts = mesh.layer(RenderLayer::Translucent);
    assert_eq!(verts.len(), 6 * 6);
    let tops = top_heights(verts);
    assert!(tops.iter().all(|&h| near(h, 8.0 / 9.0)), "{tops:?}");
    // The faces show the tiles of water and not those of the slab.
    let water = content.blocks.id(BlockKind::Water);
    for face in Direction::ALL {
      let tile = TextureId::for_face(water, face, None).index() as u32;
      assert!(verts.iter().any(|v| v.tile == tile), "{face:?}");
    }
    // The sides stand a little inside the cell, behind those of the slab.
    let sides = verts.iter().filter(|v| v.shade == SHADE_WEST_EAST);
    let mut planes: Vec<f32> = sides.map(|v| v.position[0]).collect();
    planes.sort_by(f32::total_cmp);
    planes.dedup();
    let inset = HELD_FLUID_INSET;
    assert_eq!(planes, vec![8.0 + inset, 9.0 - inset]);
    // A double slab fills its cell, so none of its water shows.
    let snap = wet(2);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(mesh.layer(RenderLayer::Translucent).is_empty());
  }

  #[test]
  fn spec_13_1_2_touching_cubes_hide_their_shared_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let kind = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(kind);
    let snap = snapshot_with(&[([9, 9, 9], stone), ([10, 9, 9], stone)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 10 * 6);
  }

  #[test]
  fn spec_13_2_1_cross_plant_has_two_planes_each_side() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let grass = content.blocks.default_state(BlockKind::ShortGrass);
    let snap = snapshot_with(&[([9, 9, 9], grass)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * 2 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn a_torch_is_meshed_as_two_planes_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let torch = content.blocks.default_state(BlockKind::Torch);
    let snap = snapshot_with(&[([9, 9, 9], torch)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * 2 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn r303_a_lit_redstone_torch_shows_its_lit_tile_and_an_unlit_one_does_not()
  {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let lit = content.blocks.default_state(BlockKind::RedstoneTorch);
    let unlit = content.blocks.with_value(lit, PropertyKey::Lit, 0);
    let block = content.blocks.id(BlockKind::RedstoneTorch).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 2 * 2 * 6, "still two crossed planes");
    assert!(cutout.iter().all(|v| v.tile == lit_tile), "the lit tile");
    let snap = snapshot_with(&[([9, 9, 9], unlit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert!(cutout.iter().all(|v| v.tile != lit_tile), "no lit tile");
  }

  #[test]
  fn r304_a_powered_repeater_shows_its_lit_tile_and_not_an_unpowered_one() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let on = content.blocks.default_state(BlockKind::Repeater);
    let on = content.blocks.with_value(on, PropertyKey::Powered, 1);
    let off = content.blocks.with_value(on, PropertyKey::Powered, 0);
    let block = content.blocks.id(BlockKind::Repeater).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let snap = snapshot_with(&[([9, 9, 9], on)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert!(!cutout.is_empty(), "the slab is drawn");
    let all_lit = cutout.iter().all(|v| v.tile == lit_tile);
    assert!(all_lit, "the powered tile");
    let snap = snapshot_with(&[([9, 9, 9], off)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert!(cutout.iter().all(|v| v.tile != lit_tile), "no powered tile");
  }

  #[test]
  fn a_wall_torch_is_two_planes_leaning_out_from_its_wall() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let facing = content.blocks.with_value(
      content.blocks.default_state(BlockKind::WallTorch),
      PropertyKey::HorizontalFacing,
      0,
    );
    let snap = snapshot_with(&[([9, 9, 9], facing)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    // Two planes, each drawn on both sides: 2 * 2 * 6 vertices.
    assert_eq!(cutout.len(), 2 * 2 * 6);
    // Facing north, the wall is on the south side (z = 9 in mesh
    // coordinates is the south face of cell 9). The stick is at its base
    // 1/16 block from that wall (R466), and its top leans away from it.
    let low = cutout
      .iter()
      .min_by(|a, b| a.position[1].total_cmp(&b.position[1]));
    let high = cutout
      .iter()
      .max_by(|a, b| a.position[1].total_cmp(&b.position[1]));
    let (low, high) = (low.expect("vertices"), high.expect("vertices"));
    assert!(
      (low.position[2] - 8.9375).abs() < 1e-3,
      "base at {}",
      low.position[2]
    );
    assert!(
      high.position[2] < low.position[2] - 0.2,
      "the top does not lean away from the wall"
    );
  }

  #[test]
  fn issue_torch_wall_base_stands_against_its_wall() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    // The outward step of each facing as (x, z), in the order of
    // `Direction::HORIZONTAL`: north, east, south, west.
    let outward: [[f32; 2]; 4] =
      [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
    for facing in 0u8..4 {
      let out = outward[usize::from(facing)];
      let state = content.blocks.with_value(
        content.blocks.default_state(BlockKind::WallTorch),
        PropertyKey::HorizontalFacing,
        facing,
      );
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let cutout = mesh.layer(RenderLayer::Cutout);
      let low = cutout
        .iter()
        .map(|v| v.position[1])
        .fold(f32::INFINITY, f32::min);
      // Cell 9 spans 8 to 9 in mesh coordinates, so its centre is at
      // 8.5. The wall is the face half a block behind the centre, so
      // `gap` is the distance from the wall along the outward step.
      let gap = |p: [f32; 3]| {
        (p[0] - 8.5) * out[0] + (p[2] - 8.5) * out[1] + 0.5
      };
      // The base is the lowest part. Vertices inside the wall are hidden
      // in it, so only those on the torch's side count.
      let nearest = cutout
        .iter()
        .filter(|v| (v.position[1] - low).abs() < 1e-4)
        .map(|v| gap(v.position))
        .filter(|g| *g >= -1e-3)
        .fold(f32::INFINITY, f32::min);
      // The stem is 2 wide (L1564), so a base 1/16 out has its back on
      // the wall.
      assert!(
        nearest <= 1.0 / 16.0 + 1e-3,
        "facing {facing}: the base is {nearest} blocks from its wall"
      );
    }
  }

  #[test]
  fn spec_13_1_4_occluded_corner_is_darker_when_smooth() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let kind = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(kind);
    let cells = [([9, 9, 9], stone), ([10, 10, 9], stone)];
    let snap = snapshot_with(&cells);
    let flat = MeshBuilder::new(content, &atlas, &snap, false).build();
    let smooth = MeshBuilder::new(content, &atlas, &snap, true).build();
    let total = |mesh: &SectionMesh| -> f32 {
      mesh.layer(RenderLayer::Solid).iter().map(|v| v.shade).sum()
    };
    assert!(total(&smooth) < total(&flat), "no corner was occluded");
  }

  /// The state of a stone slab with `SlabType` value `slab` (0 is the
  /// bottom half, 1 the top half).
  fn stone_slab(content: &Content, slab: u8) -> BlockStateId {
    let base = content
      .blocks
      .default_state(BlockKind::RockSlab(RockKind::Stone));
    content.blocks.with_value(base, PropertyKey::SlabType, slab)
  }

  /// How many vertices of `verts` lie at `position[axis] == at` with the
  /// face shade `shade`. Each drawn face has six vertices.
  fn on_plane(verts: &[Vertex], axis: usize, at: f32, shade: f32) -> usize {
    verts
      .iter()
      .filter(|v| v.position[axis] == at && v.shade == shade)
      .count()
  }

  #[test]
  fn a_bottom_slab_alone_draws_six_faces_like_a_cube() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(&[([9, 9, 9], stone_slab(content, 0))]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
  }

  #[test]
  fn a_chest_alone_draws_its_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let chest = content.blocks.default_state(BlockKind::Chest);
    let snap = snapshot_with(&[([9, 9, 9], chest)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
  }

  #[test]
  fn r681_a_shulker_box_is_listed_for_its_lid_and_meshed_as_its_base() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let shulker = content.blocks.default_state(BlockKind::ShulkerBox);
    let id = content.blocks.id(BlockKind::ShulkerBox);
    let [side, bottom] = [ROLE_SIDE, ROLE_BOTTOM]
      .map(|role| TextureId::for_part(id, role).index() as u32);
    for way in Direction::ALL {
      let raw = way.index() as u8;
      let turned =
        content.blocks.with_value(shulker, PropertyKey::Facing, raw);
      let snap = snapshot_with(&[([9, 9, 9], turned)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert_eq!(mesh.chests(), &[BlockPos::new(8, 8, 8)]);
      assert!(mesh.layer(RenderLayer::Solid).is_empty());
      // The base is four boxes of six faces each, in the cutout layer.
      let base = mesh.layer(RenderLayer::Cutout);
      assert_eq!(base.len(), 4 * 6 * 6, "{way:?}");
      // It lies in the half of the cell behind the way the lid goes. How
      // high a corner is, it shows by its place in the picture too.
      let axis = usize::from(way.axis().index());
      for vertex in base {
        let at = vertex.position[axis] - 8.0;
        let high = if is_positive(way) { at } else { 1.0 - at };
        assert!((0.0..=0.5).contains(&high), "{way:?}: {high}");
        if vertex.tile == side {
          assert_eq!(vertex.uv[1], 1.0 - high, "{way:?}");
        } else {
          assert_eq!(vertex.tile, bottom, "{way:?}");
        }
      }
      let ends = base.iter().filter(|vertex| vertex.tile == bottom).count();
      assert_eq!(ends, 4 * 2 * 6, "{way:?}");
    }
  }

  #[test]
  fn r681_a_shulker_box_hides_no_face_of_the_box_beside_it() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let up = content.blocks.default_state(BlockKind::ShulkerBox);
    let raw = Direction::North.index() as u8;
    let north = content.blocks.with_value(up, PropertyKey::Facing, raw);
    let snap = snapshot_with(&[([9, 9, 9], up), ([10, 9, 9], north)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // The lid of the second one uncovers half a side of the first.
    let base = 4 * 6 * 6;
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * base);
  }

  #[test]
  fn r223_a_chest_is_listed_for_its_lid_and_meshed_as_its_body() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let chest = content.blocks.default_state(BlockKind::Chest);
    let snap = snapshot_with(&[([9, 9, 9], chest)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // The padded cell (9, 9, 9) is local (8, 8, 8) of the section at 0.
    assert_eq!(mesh.chests(), &[BlockPos::new(8, 8, 8)]);
  }

  #[test]
  fn r537_each_pedestal_is_listed_for_its_item() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    for kind in [BlockKind::Pedestal, BlockKind::KeystonePedestal] {
      let state = content.blocks.default_state(kind);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert_eq!(mesh.pedestals(), &[BlockPos::new(8, 8, 8)], "{kind:?}");
      assert!(mesh.chests().is_empty() && mesh.signs().is_empty());
      assert!(mesh.triangle_count() > 0, "the plinth itself is meshed");
    }
    // A section with other blocks lists none.
    let chest = content.blocks.default_state(BlockKind::Chest);
    let snap = snapshot_with(&[([9, 9, 9], chest)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(mesh.pedestals().is_empty());
  }

  #[test]
  fn r600_a_wing_mount_is_listed_for_its_wings_and_its_hook_is_meshed() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let mount = content.blocks.default_state(BlockKind::WingMount);
    let snap = snapshot_with(&[([9, 9, 9], mount)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.mounts(), &[BlockPos::new(8, 8, 8)]);
    assert!(mesh.pedestals().is_empty() && mesh.signs().is_empty());
    // The plate and the peg, two triangles for each of their six faces.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * 6 * 6);
    // The other blocks of the ship list none.
    for kind in [BlockKind::Helm, BlockKind::WingLoom, BlockKind::ShipLamp] {
      let state = content.blocks.default_state(kind);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert!(mesh.mounts().is_empty(), "{kind:?}");
      assert!(mesh.triangle_count() > 0, "{kind:?} is drawn");
    }
  }

  #[test]
  fn r652_a_banner_is_listed_and_no_longer_meshed() {
    use haiku_content::DyeColor;
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let red = DyeColor::Red;
    for kind in [BlockKind::Banner(red), BlockKind::WallBanner(red)] {
      let state = content.blocks.default_state(kind);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert_eq!(mesh.banners(), &[BlockPos::new(8, 8, 8)], "{kind:?}");
      assert_eq!(mesh.triangle_count(), 0, "{kind:?} is a figure");
      // The section is still drawn, and also seen from beside it.
      assert!(!mesh.is_empty() && mesh.has_extras() && mesh.reaches_out());
    }
  }

  #[test]
  fn r632_a_gate_is_listed_once_and_no_cell_of_it_is_meshed() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let blocks = &content.blocks;
    let gate = blocks.default_state(BlockKind::WingGate);
    // A gate along x whose lowest cell is the padded cell (5, 9, 9).
    let cells: Vec<([usize; 3], BlockStateId)> = (0..9)
      .map(|cell| {
        let number = usize::from(cell);
        let place = [5 + number % 3, 9 + number / 3, 9];
        let state = blocks.with_value(gate, PropertyKey::GateCell, cell);
        (place, state)
      })
      .collect();
    let snap = snapshot_with(&cells);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.mounts(), &[BlockPos::new(5, 9, 8)], "its heart");
    assert_eq!(mesh.triangle_count(), 0, "it is drawn apart");
    assert!(!mesh.is_empty(), "and still it is to be drawn");
  }

  #[test]
  fn r695_no_cell_of_a_tally_gate_is_meshed_or_listed() {
    // The session lists the gates that a frame draws (`TallySight`), so a
    // section with nothing else has nothing to draw.
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let blocks = &content.blocks;
    let gate = blocks.default_state(BlockKind::TallyGate);
    let cells: Vec<([usize; 3], BlockStateId)> = (0..12)
      .map(|cell| {
        let number = usize::from(cell);
        let place = [5 + number % 3, 5 + number / 3, 9];
        let state = blocks.with_value(gate, PropertyKey::TallyCell, cell);
        (place, state)
      })
      .collect();
    let snap = snapshot_with(&cells);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(mesh.is_empty() && mesh.mounts().is_empty());
    assert_eq!(mesh.triangle_count(), 0);
  }

  #[test]
  fn r600_a_helm_is_meshed_as_its_foot_its_post_and_its_wheel() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let helm = content.blocks.default_state(BlockKind::Helm);
    let snap = snapshot_with(&[([9, 9, 9], helm)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // Foot, post, four bars and four spokes, of six faces each.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 10 * 6 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  /// The tiles of the solid faces of the block `state` alone in its
  /// section, and the light of each of their corners from the block.
  fn lone_cube(state: BlockStateId) -> Vec<(u32, f32)> {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(&[([9, 9, 9], state)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(solid.len(), 6 * 6, "a full cube");
    solid.iter().map(|v| (v.tile, v.block_light)).collect()
  }

  #[test]
  fn r600_a_lit_ship_lamp_shows_its_lit_tile_on_every_face() {
    let blocks = &Content::get().blocks;
    let block = blocks.id(BlockKind::ShipLamp);
    let lit_tile = TextureId::for_lit(block).index() as u32;
    let dark = blocks.default_state(BlockKind::ShipLamp);
    assert!(lone_cube(dark).iter().all(|(tile, _)| *tile != lit_tile));
    let lit = blocks.with_value(dark, PropertyKey::Lit, 1);
    assert!(lone_cube(lit).iter().all(|(tile, _)| *tile == lit_tile));
  }

  #[test]
  fn r600_a_wing_loom_at_work_has_a_glowing_top_and_its_front_stays() {
    let blocks = &Content::get().blocks;
    let block = blocks.id(BlockKind::WingLoom);
    let top = TextureId::for_face(block, Direction::Up, None);
    let bright = TextureId::for_filled_top(block);
    let count = |tiles: &[(u32, f32)], tile: TextureId| {
      let tile = tile.index() as u32;
      tiles.iter().filter(|(t, _)| *t == tile).count()
    };
    let idle = blocks.default_state(BlockKind::WingLoom);
    let tiles = lone_cube(idle);
    assert_eq!((count(&tiles, top), count(&tiles, bright)), (6, 0));
    assert!(tiles.iter().all(|(_, light)| *light == 0.0), "it is dark");
    let busy = blocks.with_value(idle, PropertyKey::Lit, 1);
    let tiles = lone_cube(busy);
    assert_eq!((count(&tiles, top), count(&tiles, bright)), (0, 6));
    // Only the top glows, and the block gives no light to its other faces.
    for (tile, light) in tiles {
      let glows = tile == bright.index() as u32;
      assert_eq!(light, if glows { FULL_LIGHT } else { 0.0 });
    }
  }

  #[test]
  fn r679_a_catalyst_in_bloom_glows_and_shows_its_bloom() {
    let blocks = &Content::get().blocks;
    let block = blocks.id(BlockKind::SculkCatalyst);
    let bottom = TextureId::for_face(block, Direction::Down, None);
    let (top, side) =
      (TextureId::for_filled_top(block), TextureId::for_lit(block));
    let count = |tiles: &[(u32, f32)], tile: TextureId| {
      let tile = tile.index() as u32;
      tiles.iter().filter(|(t, _)| *t == tile).count()
    };
    let rest = blocks.default_state(BlockKind::SculkCatalyst);
    let tiles = lone_cube(rest);
    assert_eq!((count(&tiles, top), count(&tiles, side)), (0, 0));
    assert!(tiles.iter().all(|(_, light)| *light == 0.0));
    let open = blocks.with_value(rest, PropertyKey::Bloom, 1);
    let tiles = lone_cube(open);
    let counts = [top, side, bottom].map(|tile| count(&tiles, tile));
    assert_eq!(counts, [6, 24, 6], "the top, four sides, the bottom");
    assert!(tiles.iter().all(|(_, light)| *light == FULL_LIGHT));
  }

  #[test]
  fn r439_each_sign_form_is_listed_for_its_text() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let oak = WoodType::Oak;
    let forms = [
      BlockKind::WoodSign(oak),
      BlockKind::WoodWallSign(oak),
      BlockKind::WoodHangingSign(oak),
      BlockKind::WoodWallHangingSign(oak),
    ];
    for kind in forms {
      let state = content.blocks.default_state(kind);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert_eq!(mesh.signs(), &[BlockPos::new(8, 8, 8)], "{kind:?}");
      assert!(mesh.chests().is_empty(), "a sign is no chest");
    }
  }

  #[test]
  fn a_furnace_draws_its_front_tile_on_the_face_it_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let furnace = content.blocks.default_state(BlockKind::Furnace);
    // Index 0 is north, so the front is on the north face (R200).
    let facing_north =
      content
        .blocks
        .with_value(furnace, PropertyKey::HorizontalFacing, 0);
    let snap = snapshot_with(&[([9, 9, 9], facing_north)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Furnace).index();
    let front = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_FRONT) as u32;
    let fronts = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.tile == front)
      .count();
    assert_eq!(fronts, 6, "one face of six vertices shows the front");
  }

  #[test]
  fn r234_a_dispenser_facing_up_shows_its_vertical_front_on_top() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let dispenser = content.blocks.default_state(BlockKind::Dispenser);
    // Index 1 is up, so the front is on the top face (R234).
    let up = content.blocks.with_value(dispenser, PropertyKey::Facing, 1);
    let snap = snapshot_with(&[([9, 9, 9], up)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Dispenser).index();
    let vertical = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_FRONT_VERTICAL) as u32;
    let fronts = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.tile == vertical)
      .count();
    let msg = "one face of six vertices shows the vertical front";
    assert_eq!(fronts, 6, "{msg}");
  }

  #[test]
  fn a_full_block_above_a_bottom_slab_leaves_the_slab_top_drawn() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let snap = snapshot_with(&[
      ([9, 9, 9], stone_slab(content, 0)),
      ([9, 10, 9], stone),
    ]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    // The slab top lies at height 8.5 (cell 8 plus half a block), and the
    // block above it does not cover that face.
    assert_eq!(on_plane(solid, 1, 8.5, SHADE_TOP), 6);
    // The block bottom lies at height 9 and is still drawn.
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_BOTTOM), 6);
    assert_eq!(solid.len(), 12 * 6);
  }

  #[test]
  fn a_bottom_slab_on_a_full_block_hides_the_shared_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let snap = snapshot_with(&[
      ([9, 9, 9], stone),
      ([9, 10, 9], stone_slab(content, 0)),
    ]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    // The block top and the slab bottom both lie at height 9 and are
    // hidden by each other.
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_TOP), 0);
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_BOTTOM), 0);
    // The slab top, at height 9.5, is still drawn.
    assert_eq!(on_plane(solid, 1, 9.5, SHADE_TOP), 6);
    assert_eq!(solid.len(), 10 * 6);
  }

  #[test]
  fn two_bottom_slabs_side_by_side_hide_their_shared_sides() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(&[
      ([9, 9, 9], stone_slab(content, 0)),
      ([10, 9, 9], stone_slab(content, 0)),
    ]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    // The shared side lies at x = 9 on both slabs and is drawn by neither.
    assert_eq!(on_plane(solid, 0, 9.0, SHADE_WEST_EAST), 0);
    // Each slab keeps its five other faces.
    assert_eq!(solid.len(), 10 * 6);
  }

  #[test]
  fn a_slab_side_corner_at_half_height_has_uv_one_half() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(&[([9, 9, 9], stone_slab(content, 0))]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let west: Vec<&Vertex> = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.position[0] == 8.0 && v.shade == SHADE_WEST_EAST)
      .collect();
    // The top edge of the side is at height 8.5, half a block up the cell,
    // so its tile row is 0.5, as a full block's row at that height is.
    let top: Vec<f32> = west
      .iter()
      .filter(|v| v.position[1] == 8.5)
      .map(|v| v.uv[1])
      .collect();
    assert!(!top.is_empty(), "the slab side has no top edge");
    assert!(top.iter().all(|&uv| uv == 0.5), "top edge uv: {top:?}");
    // The bottom edge at height 8 keeps the tile row of a full block's
    // bottom, 1.
    let bottom: Vec<f32> = west
      .iter()
      .filter(|v| v.position[1] == 8.0)
      .map(|v| v.uv[1])
      .collect();
    assert!(!bottom.is_empty(), "the slab side has no bottom edge");
    assert!(bottom.iter().all(|&uv| uv == 1.0), "bottom uv: {bottom:?}");
  }

  /// The heights of the top-face vertices of `verts`, measured from the
  /// base of snapshot cell 9, which lies at height 8.
  fn top_heights(verts: &[Vertex]) -> Vec<f32> {
    verts
      .iter()
      .filter(|v| v.shade == SHADE_TOP)
      .map(|v| v.position[1] - 8.0)
      .collect()
  }

  #[test]
  fn a_fence_post_alone_draws_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let fence = content
      .blocks
      .default_state(BlockKind::Fence(WoodType::Oak));
    let snap = snapshot_with(&[([9, 9, 9], fence)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // The post has no arms, and no neighbour hides any of its faces.
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn r625_an_open_gate_is_drawn_as_two_leaves_at_its_ends() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let gate = BlockKind::FenceGate(WoodType::Oak);
    let shut = content.blocks.default_state(gate);
    let open = content.blocks.with_value(shut, PropertyKey::Open, 1);
    let mesh = |state: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      MeshBuilder::new(content, &atlas, &snap, false).build()
    };
    let (shut, open) = (mesh(shut), mesh(open));
    assert_eq!(shut.layer(RenderLayer::Solid).len(), 6 * 6);
    let leaves = open.layer(RenderLayer::Solid);
    assert_eq!(leaves.len(), 2 * 6 * 6, "two leaves of six faces each");
    assert!(open.layer(RenderLayer::Cutout).is_empty());
    // The gate faces north, where z is low, and its middle is free. The
    // cell lies at 8 on each axis.
    for v in leaves {
      let (x, z) = (v.position[0] - 8.0, v.position[2] - 8.0);
      assert!(x <= 3.0 / 16.0 || x >= 13.0 / 16.0, "x {x}");
      assert!((2.0 / 16.0..=10.0 / 16.0).contains(&z), "z {z}");
    }
    let tiles = (solid_tiles(&shut), solid_tiles(&open));
    assert_eq!(tiles.0, tiles.1, "the pictures of the shut gate");
  }

  #[test]
  fn r230_scaffolding_alone_draws_its_five_boxes_in_the_cutout() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let scaffold = content.blocks.default_state(BlockKind::Scaffolding);
    let snap = snapshot_with(&[([9, 9, 9], scaffold)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // The plate and four posts are five boxes of six faces each, and no
    // neighbour is solid, so none is hidden. A cube would draw six faces
    // in the solid layer instead.
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 5 * 6 * 6);
  }

  #[test]
  fn r231_a_composter_alone_draws_its_four_walls_in_the_solid_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let composter = content.blocks.default_state(BlockKind::Composter);
    let snap = snapshot_with(&[([9, 9, 9], composter)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // Four walls of six faces each. No neighbour is a full cube, so none
    // is hidden, and the open middle draws nothing.
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 4 * 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn r306_an_inverted_detector_shows_its_inverted_top_only() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = content.blocks.id(BlockKind::DaylightDetector);
    let plain_state =
      content.blocks.default_state(BlockKind::DaylightDetector);
    let inverted_state =
      content
        .blocks
        .with_value(plain_state, PropertyKey::Inverted, 1);
    let plain = TextureId::for_face(block, Direction::Up, None).index();
    let filled = TextureId::for_filled_top(block).index();
    let count = |state: BlockStateId, tile: usize| {
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let solid = mesh.layer(RenderLayer::Solid);
      solid.iter().filter(|v| v.tile == tile as u32).count()
    };
    // The one top face of a lone cube is six vertices (R306).
    assert_eq!(count(plain_state, plain), 6);
    assert_eq!(count(plain_state, filled), 0);
    assert_eq!(count(inverted_state, plain), 0);
    assert_eq!(count(inverted_state, filled), 6);
  }

  #[test]
  fn r231_a_ready_composter_shows_its_filled_top_on_each_wall() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = content.blocks.id(BlockKind::Composter);
    let empty = content.blocks.default_state(BlockKind::Composter);
    let ready =
      content
        .blocks
        .with_value(empty, PropertyKey::Level, COMPOSTER_READY_LEVEL);
    let plain = TextureId::for_face(block, Direction::Up, None).index();
    let filled = TextureId::for_filled_top(block).index();
    let count = |state: BlockStateId, tile: usize| {
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let solid = mesh.layer(RenderLayer::Solid);
      solid.iter().filter(|v| v.tile == tile as u32).count()
    };
    // Each wall has one top face of six vertices. Only level 8 shows the
    // ready top (L1741, R231).
    assert_eq!(count(empty, plain), 4 * 6);
    assert_eq!(count(empty, filled), 0);
    assert_eq!(count(ready, plain), 0);
    assert_eq!(count(ready, filled), 4 * 6);
  }

  #[test]
  fn r300_a_redstone_wire_draws_a_flat_dot_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let wire = content.blocks.default_state(BlockKind::RedstoneWire);
    let snap = snapshot_with(&[([9, 9, 9], wire)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // One dot on both faces: two orders of six vertices each.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 12);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn r311_a_tripwire_string_and_hook_are_drawn_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    for kind in [BlockKind::Tripwire, BlockKind::TripwireHook] {
      let state = content.blocks.default_state(kind);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      assert!(!mesh.layer(RenderLayer::Cutout).is_empty(), "{kind:?}");
      assert!(mesh.layer(RenderLayer::Solid).is_empty(), "{kind:?}");
    }
  }

  #[test]
  fn r300_a_powered_wire_is_brighter_red_than_an_unpowered_one() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let off = content.blocks.default_state(BlockKind::RedstoneWire);
    let full = content.blocks.with_value(off, PropertyKey::Power, 15);
    let red_of = |s: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], s)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      mesh.layer(RenderLayer::Cutout)[0].tint[0]
    };
    assert!(red_of(full) > red_of(off), "level 15 beats level 0");
  }

  #[test]
  fn r310_a_rail_draws_a_flat_picture_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let rail = content.blocks.default_state(BlockKind::Rail);
    let snap = snapshot_with(&[([9, 9, 9], rail)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // One picture on both faces: two orders of six vertices each.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 12);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
    let ys: Vec<f32> = mesh
      .layer(RenderLayer::Cutout)
      .iter()
      .map(|v| v.position[1])
      .collect();
    let lo = ys.iter().copied().fold(f32::MAX, f32::min);
    let hi = ys.iter().copied().fold(f32::MIN, f32::max);
    assert!(hi - lo < 1e-6, "a straight rail is flat (APPROX)");
  }

  #[test]
  fn r310_a_powered_rail_shows_its_on_picture_only_while_powered() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = BlockKind::PoweredRail;
    let off = content.blocks.default_state(block);
    let on = content.blocks.with_value(off, PropertyKey::Powered, 1);
    let tile_of = |s: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], s)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      mesh.layer(RenderLayer::Cutout)[0].tile
    };
    let lit_tile = TextureId::for_lit(content.blocks.block_of(on)).index();
    assert_eq!(tile_of(on), lit_tile as u32, "the lit tile while powered");
    assert_ne!(tile_of(off), lit_tile as u32, "the plain tile when off");
  }

  #[test]
  fn r310_a_rising_rail_is_a_slope_one_block_high() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let flat = content.blocks.default_state(BlockKind::Rail);
    let rising = content.blocks.with_value(
      flat,
      PropertyKey::RailShape,
      RailShape::AscendingEast.index(),
    );
    let span = |s: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], s)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let ys: Vec<f32> = mesh
        .layer(RenderLayer::Cutout)
        .iter()
        .map(|v| v.position[1])
        .collect();
      let lo = ys.iter().copied().fold(f32::MAX, f32::min);
      let hi = ys.iter().copied().fold(f32::MIN, f32::max);
      hi - lo
    };
    assert!((span(rising) - 1.0).abs() < 1e-6, "one block of rise");
    assert!(span(flat) < 1e-6, "a flat rail has no rise");
  }

  #[test]
  fn r310_an_east_west_rail_is_turned_a_quarter_turn() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let flat = content.blocks.default_state(BlockKind::Rail);
    let east_west = content.blocks.with_value(
      flat,
      PropertyKey::RailShape,
      RailShape::EastWest.index(),
    );
    let uv_of = |s: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], s)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      mesh.layer(RenderLayer::Cutout)[0].uv
    };
    assert_eq!(uv_of(flat), CROSS_UV[0], "north-south as the file");
    assert_eq!(uv_of(east_west), ROTATED_UV[0], "east-west turned");
  }

  #[test]
  fn r310_a_curve_takes_the_corner_picture() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let flat = content.blocks.default_state(BlockKind::Rail);
    let curve = content.blocks.with_value(
      flat,
      PropertyKey::RailShape,
      RailShape::NorthEast.index(),
    );
    let snap = snapshot_with(&[([9, 9, 9], curve)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.block_of(curve);
    let corner = TextureId::for_part(block, ROLE_RAIL_CORNER);
    assert_eq!(
      mesh.layer(RenderLayer::Cutout)[0].tile,
      corner.index() as u32,
      "the rail_corner picture (R310)"
    );
  }

  #[test]
  fn r302_a_pressure_plate_is_one_sixteenth_high_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let plate = content.blocks.default_state(BlockKind::StonePressurePlate);
    let snap = snapshot_with(&[([9, 9, 9], plate)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
    let heights = top_heights(mesh.layer(RenderLayer::Cutout));
    assert_eq!(heights.len(), 6, "one top face");
    for h in heights {
      assert!((h - 1.0 / 16.0).abs() < 1e-6, "plate top at {h}");
    }
  }

  #[test]
  fn a_carpet_top_is_one_sixteenth_of_a_block_high() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let carpet = content
      .blocks
      .default_state(BlockKind::Carpet(DyeColor::White));
    let snap = snapshot_with(&[([9, 9, 9], carpet)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let heights = top_heights(mesh.layer(RenderLayer::Solid));
    // One top face is two triangles of three vertices each.
    assert_eq!(heights.len(), 6);
    for h in heights {
      assert!((h - 1.0 / 16.0).abs() < 1e-6, "carpet top at {h}");
    }
  }

  #[test]
  fn a_snow_stack_of_three_has_its_top_at_six_sixteenths() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snow = content.blocks.default_state(BlockKind::SnowLayer);
    let three = content.blocks.with_value(snow, PropertyKey::Layers, 3);
    let snap = snapshot_with(&[([9, 9, 9], three)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let heights = top_heights(mesh.layer(RenderLayer::Solid));
    assert_eq!(heights.len(), 6);
    for h in heights {
      assert!((h - 6.0 / 16.0).abs() < 1e-6, "snow top at {h}");
    }
  }

  #[test]
  fn farmland_top_is_fifteen_sixteenths_of_a_block_high() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let farmland = content.blocks.default_state(BlockKind::Farmland);
    let snap = snapshot_with(&[([9, 9, 9], farmland)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let heights = top_heights(mesh.layer(RenderLayer::Solid));
    assert_eq!(heights.len(), 6);
    for h in heights {
      assert!((h - 15.0 / 16.0).abs() < 1e-6, "farmland top at {h}");
    }
  }

  #[test]
  fn a_lit_furnace_draws_its_lit_front_on_the_face_it_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let furnace = content.blocks.default_state(BlockKind::Furnace);
    let facing_north =
      content
        .blocks
        .with_value(furnace, PropertyKey::HorizontalFacing, 0);
    let lit = content.blocks.with_value(facing_north, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Furnace).index();
    let lit_front = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_FRONT_LIT) as u32;
    let fronts = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.tile == lit_front)
      .count();
    assert_eq!(fronts, 6, "one face of six vertices shows the lit front");
  }

  #[test]
  fn r233_a_lit_redstone_lamp_draws_its_lit_tile_on_all_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let lamp = content.blocks.default_state(BlockKind::RedstoneLamp);
    let lit = content.blocks.with_value(lamp, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::RedstoneLamp).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let solid = mesh.layer(RenderLayer::Solid);
    let faces = solid.iter().filter(|v| v.tile == lit_tile).count();
    assert_eq!(faces, 36, "six faces of six vertices show the lit tile");
    assert_eq!(faces, solid.len(), "no other tile is drawn");
  }

  #[test]
  fn r240_a_lit_copper_bulb_shows_its_lit_tile_on_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let kind = BlockKind::CopperBulb(CopperStage::Weathered);
    let bulb = content.blocks.default_state(kind);
    let lit = content.blocks.with_value(bulb, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(kind).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let solid = mesh.layer(RenderLayer::Solid);
    let faces = solid.iter().filter(|v| v.tile == lit_tile).count();
    assert_eq!(faces, 36, "six faces of six vertices show the lit tile");
    assert_eq!(faces, solid.len(), "no other tile is drawn");
  }

  #[test]
  fn r528_a_lit_brazier_draws_its_lit_tile_and_an_unlit_one_does_not() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let unlit = content.blocks.default_state(BlockKind::Brazier);
    let lit = content.blocks.with_value(unlit, PropertyKey::Lit, 1);
    let block = content.blocks.id(BlockKind::Brazier).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    assert!(!solid.is_empty(), "the bowl is drawn");
    assert!(solid.iter().all(|v| v.tile == lit_tile), "every face lit");
    let snap = snapshot_with(&[([9, 9, 9], unlit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    assert!(!solid.is_empty(), "the bowl is drawn");
    assert!(solid.iter().all(|v| v.tile != lit_tile), "no lit tile");
  }

  #[test]
  fn r528_a_pedestal_is_meshed_as_boxes_and_not_as_a_cube() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let pedestal = content.blocks.default_state(BlockKind::Pedestal);
    let snap = snapshot_with(&[([9, 9, 9], pedestal)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let faces = mesh.layer(RenderLayer::Solid).len() / 6;
    assert!(faces > 6, "three boxes show more than the faces of a cube");
  }

  #[test]
  fn r233_an_unlit_redstone_lamp_draws_no_lit_tile() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let lamp = content.blocks.default_state(BlockKind::RedstoneLamp);
    let snap = snapshot_with(&[([9, 9, 9], lamp)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::RedstoneLamp).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let lit = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.tile == lit_tile)
      .count();
    assert_eq!(lit, 0, "an unlit lamp shows its plain tiles");
  }

  #[test]
  fn r253_a_lit_campfire_draws_its_lit_tile_on_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let fire = content.blocks.default_state(BlockKind::Campfire);
    let lit = content.blocks.with_value(fire, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Campfire).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let solid = mesh.layer(RenderLayer::Solid);
    let faces = solid.iter().filter(|v| v.tile == lit_tile).count();
    assert_eq!(faces, 36, "six faces of six vertices show the lit tile");
    assert_eq!(faces, solid.len(), "no other tile is drawn");
  }

  #[test]
  fn r253_a_dried_ghast_draws_its_hydration_tiles_on_top_and_sides() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let ghast = content.blocks.default_state(BlockKind::DriedGhast);
    let wet = content.blocks.with_value(ghast, PropertyKey::Hydration, 2);
    let snap = snapshot_with(&[([9, 9, 9], wet)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::DriedGhast).index();
    let base = block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_HYDRATION_FIRST
      + 2 * 3;
    let top = (base + ROLE_TOP) as u32;
    let side = (base + ROLE_SIDE) as u32;
    let solid = mesh.layer(RenderLayer::Solid);
    let tops = solid.iter().filter(|v| v.tile == top).count();
    let sides = solid.iter().filter(|v| v.tile == side).count();
    assert_eq!(tops, 6, "one top face of six vertices");
    assert_eq!(sides, 24, "four side faces of six vertices");
  }

  #[test]
  fn r232_a_beehive_at_honey_level_5_draws_its_honey_front() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let hive = content.blocks.default_state(BlockKind::Beehive);
    let north =
      content
        .blocks
        .with_value(hive, PropertyKey::HorizontalFacing, 0);
    let full = content.blocks.with_value(north, PropertyKey::HoneyLevel, 5);
    let snap = snapshot_with(&[([9, 9, 9], full)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Beehive).index();
    let honey = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_FRONT_LIT) as u32;
    let fronts = mesh
      .layer(RenderLayer::Solid)
      .iter()
      .filter(|v| v.tile == honey)
      .count();
    assert_eq!(fronts, 6, "one face of six vertices shows the honey front");
  }

  #[test]
  fn r232_a_beehive_below_level_5_draws_its_plain_front() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let hive = content.blocks.default_state(BlockKind::Beehive);
    let north =
      content
        .blocks
        .with_value(hive, PropertyKey::HorizontalFacing, 0);
    let low = content.blocks.with_value(north, PropertyKey::HoneyLevel, 4);
    let snap = snapshot_with(&[([9, 9, 9], low)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::Beehive).index();
    let base = block * crate::texture_id::ROLES_PER_BLOCK;
    let plain = (base + crate::texture_id::ROLE_FRONT) as u32;
    let honey = (base + crate::texture_id::ROLE_FRONT_LIT) as u32;
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(solid.iter().filter(|v| v.tile == plain).count(), 6);
    assert_eq!(solid.iter().filter(|v| v.tile == honey).count(), 0);
  }

  #[test]
  fn a_bed_alone_draws_its_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let bed = content
      .blocks
      .default_state(BlockKind::Bed(haiku_content::DyeColor::White));
    let snap = snapshot_with(&[([9, 9, 9], bed)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let drawn: usize = [
      RenderLayer::Solid,
      RenderLayer::Cutout,
      RenderLayer::Translucent,
    ]
    .iter()
    .map(|layer| mesh.layer(*layer).len())
    .sum();
    assert_eq!(drawn, 6 * 6, "a bed is a box of six faces");
  }

  #[test]
  fn r235_a_candle_alone_draws_one_box_of_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let candle = content.blocks.default_state(BlockKind::Candle);
    let snap = snapshot_with(&[([9, 9, 9], candle)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 6 * 6, "one candle is one box of six faces");
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn r235_four_candles_draw_four_boxes_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let candle = content.blocks.default_state(BlockKind::Candle);
    let four = content.blocks.with_value(candle, PropertyKey::Candles, 4);
    let snap = snapshot_with(&[([9, 9, 9], four)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 4 * 6 * 6, "four candles, no face hidden");
  }

  #[test]
  fn r235_a_lit_candle_draws_its_lit_tile_on_all_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let candle = content
      .blocks
      .default_state(BlockKind::DyedCandle(haiku_content::DyeColor::Red));
    let lit = content.blocks.with_value(candle, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content
      .blocks
      .id(BlockKind::DyedCandle(haiku_content::DyeColor::Red))
      .index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let cutout = mesh.layer(RenderLayer::Cutout);
    let faces = cutout.iter().filter(|v| v.tile == lit_tile).count();
    assert_eq!(faces, 36, "six faces of six vertices show the lit tile");
    assert_eq!(faces, cutout.len(), "no other tile is drawn");
  }

  #[test]
  fn r260_a_candle_cake_alone_draws_its_cake_box_and_its_candle_box() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let cake = content.blocks.default_state(BlockKind::CandleCake);
    let snap = snapshot_with(&[([9, 9, 9], cake)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 2 * 6 * 6, "a cake box and a candle box");
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn r260_a_lit_candle_cake_shows_its_lit_tile_on_the_candle_only() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let base = content.blocks.default_state(BlockKind::CandleCake);
    let lit = content.blocks.with_value(base, PropertyKey::Lit, 1);
    let snap = snapshot_with(&[([9, 9, 9], lit)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::CandleCake).index();
    let lit_tile = (block * crate::texture_id::ROLES_PER_BLOCK
      + crate::texture_id::ROLE_LIT) as u32;
    let cutout = mesh.layer(RenderLayer::Cutout);
    let faces = cutout.iter().filter(|v| v.tile == lit_tile).count();
    assert_eq!(faces, 36, "the candle's six faces show the lit tile");
  }

  #[test]
  fn r238_a_sea_pickle_alone_draws_one_box_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let pickle = content.blocks.default_state(BlockKind::SeaPickle);
    let snap = snapshot_with(&[([9, 9, 9], pickle)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 6 * 6, "one pickle is one box of six faces");
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  #[test]
  fn r238_four_turtle_eggs_draw_four_boxes_in_the_cutout_layer() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let egg = content.blocks.default_state(BlockKind::TurtleEgg);
    let four = content.blocks.with_value(egg, PropertyKey::Eggs, 4);
    let snap = snapshot_with(&[([9, 9, 9], four)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 4 * 6 * 6, "four eggs, no face hidden");
  }

  #[test]
  fn r238_a_cracked_turtle_egg_shows_its_stage_tile_on_all_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let egg = content.blocks.default_state(BlockKind::TurtleEgg);
    let block = content.blocks.id(BlockKind::TurtleEgg).index();
    for (hatch, role) in [
      (1_u8, crate::texture_id::ROLE_CRACKED_SLIGHT),
      (2_u8, crate::texture_id::ROLE_CRACKED_VERY),
    ] {
      let state = content.blocks.with_value(egg, PropertyKey::Hatch, hatch);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let tile = (block * crate::texture_id::ROLES_PER_BLOCK + role) as u32;
      let cutout = mesh.layer(RenderLayer::Cutout);
      let faces = cutout.iter().filter(|v| v.tile == tile).count();
      assert_eq!(faces, 36, "stage {hatch} shows its tile on six faces");
      assert_eq!(faces, cutout.len(), "stage {hatch} draws no other tile");
    }
  }

  #[test]
  fn r238_a_whole_turtle_egg_shows_the_plain_tile() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let egg = content.blocks.default_state(BlockKind::TurtleEgg);
    let snap = snapshot_with(&[([9, 9, 9], egg)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let block = content.blocks.id(BlockKind::TurtleEgg).index();
    let cracked = [
      crate::texture_id::ROLE_CRACKED_SLIGHT,
      crate::texture_id::ROLE_CRACKED_VERY,
    ];
    for role in cracked {
      let tile = (block * crate::texture_id::ROLES_PER_BLOCK + role) as u32;
      let cutout = mesh.layer(RenderLayer::Cutout);
      assert!(cutout.iter().all(|v| v.tile != tile), "role {role}");
    }
  }

  #[test]
  fn r239_a_bitten_cake_shows_its_inside_on_the_cut_face_only() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let cake = content.blocks.id(BlockKind::Cake);
    let whole = content.blocks.default_state(BlockKind::Cake);
    let bitten = content.blocks.with_value(whole, PropertyKey::Bites, 3);
    let inside = TextureId::for_inside(cake).index() as u32;
    let count = |state: BlockStateId| {
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let solid = mesh.layer(RenderLayer::Solid);
      assert_eq!(solid.len(), 6 * 6, "one cake is one box of six faces");
      solid.iter().filter(|v| v.tile == inside).count()
    };
    assert_eq!(count(whole), 0, "a whole cake shows no cut face");
    assert_eq!(count(bitten), 6, "the +X face is the cut (APPROX)");
  }

  #[test]
  fn r239_a_chiseled_bookshelf_shows_its_filled_sides_once_a_slot_is_full() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let shelf = content.blocks.id(BlockKind::ChiseledBookshelf);
    let empty = content.blocks.default_state(BlockKind::ChiseledBookshelf);
    let filled =
      content
        .blocks
        .with_value(empty, PropertyKey::Slot2Occupied, 1);
    let side =
      TextureId::for_face(shelf, Direction::North, None).index() as u32;
    let filled_tile = TextureId::for_filled_side(shelf).index() as u32;
    let count = |state: BlockStateId, tile: u32| {
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let solid = mesh.layer(RenderLayer::Solid);
      solid.iter().filter(|v| v.tile == tile).count()
    };
    // Four horizontal faces of six vertices each (APPROX, R239).
    assert_eq!(count(empty, side), 4 * 6);
    assert_eq!(count(empty, filled_tile), 0);
    assert_eq!(count(filled, side), 0);
    assert_eq!(count(filled, filled_tile), 4 * 6);
  }

  #[test]
  fn r239_a_flower_pot_alone_draws_one_box_of_six_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let pot = content.blocks.default_state(BlockKind::FlowerPot);
    let snap = snapshot_with(&[([9, 9, 9], pot)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn r243_an_anvil_alone_draws_its_base_column_and_top() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let anvil = content.blocks.default_state(BlockKind::Anvil);
    let snap = snapshot_with(&[([9, 9, 9], anvil)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // Three boxes of six faces each, six vertices a face, and no neighbour
    // hides a face of a lone anvil.
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 3 * 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn r244_an_enchanting_table_alone_draws_its_one_box() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let table = content.blocks.default_state(BlockKind::EnchantingTable);
    let snap = snapshot_with(&[([9, 9, 9], table)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // One box of six faces, six vertices a face, in the solid layer.
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
  }

  #[test]
  fn r254_a_nether_portal_surface_glows_at_full_light() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let state = content.blocks.default_state(BlockKind::NetherPortal);
    // The snapshot's cells hold no block light, so only the glow lifts it.
    let snap = snapshot_with(&[([9, 9, 9], state)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let portal = mesh.layer(RenderLayer::Translucent);
    assert!(
      !portal.is_empty(),
      "a portal is drawn in the translucent layer"
    );
    assert!(
      portal
        .iter()
        .all(|v| v.block_light == FULL_LIGHT && v.sky_light == FULL_LIGHT),
      "every face of a portal takes full light"
    );
  }

  #[test]
  fn r245_a_cauldron_alone_draws_five_boxes_and_its_inner_floor() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = content.blocks.id(BlockKind::Cauldron);
    let state = content.blocks.default_state(BlockKind::Cauldron);
    let snap = snapshot_with(&[([9, 9, 9], state)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // Four walls and a floor of six faces each, in the solid layer. No
    // neighbour is a full cube, so none is hidden.
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(solid.len(), 5 * 6 * 6);
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
    // Only the top of the floor is the inside picture (R245).
    let inner = TextureId::for_part(block, ROLE_INNER).index() as u32;
    assert_eq!(solid.iter().filter(|v| v.tile == inner).count(), 6);
  }

  #[test]
  fn r245_a_brewing_stand_alone_draws_its_base_and_its_rod() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = content.blocks.id(BlockKind::BrewingStand);
    let state = content.blocks.default_state(BlockKind::BrewingStand);
    let snap = snapshot_with(&[([9, 9, 9], state)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // A base and a rod of six faces each. The base shows the base picture
    // on all six of its faces, and the rod shows the plain picture.
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(solid.len(), 2 * 6 * 6);
    let base = TextureId::for_part(block, ROLE_BASE).index() as u32;
    assert_eq!(solid.iter().filter(|v| v.tile == base).count(), 6 * 6);
  }

  #[test]
  fn r246_a_hopper_alone_shows_its_inside_on_the_bowl_tops() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let block = content.blocks.id(BlockKind::Hopper);
    let state = content.blocks.default_state(BlockKind::Hopper);
    let snap = snapshot_with(&[([9, 9, 9], state)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    // The floor ring and the funnel walls top out at 10 or 11 of 16, and
    // their tops show the inside picture (APPROX, R246). The spout's top is
    // lower and shows the side picture, so it is not counted.
    let solid = mesh.layer(RenderLayer::Solid);
    let inner = TextureId::for_part(block, ROLE_INNER).index() as u32;
    assert!(solid.iter().any(|v| v.tile == inner), "the inside shows");
  }

  /// The cells of a `side` cubed block at snapshot cell 1, all `state`
  /// (R365).
  fn cube_cells(
    side: usize,
    state: BlockStateId,
  ) -> Vec<([usize; 3], BlockStateId)> {
    let mut cells = Vec::new();
    for y in 1..=side {
      for z in 1..=side {
        for x in 1..=side {
          cells.push(([x, y, z], state));
        }
      }
    }
    cells
  }

  /// A snapshot with stone in the bottom half of section (0, 0, 0): cell
  /// rows 1 to 8 of the snapshot, with open air elsewhere (R365).
  fn flat_stone(content: &Content) -> SectionSnapshot {
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let mut cells = Vec::new();
    for y in 1..=8 {
      for z in 1..=16 {
        for x in 1..=16 {
          cells.push(([x, y, z], stone));
        }
      }
    }
    snapshot_with(&cells)
  }

  /// The tiles of the solid layer of `mesh`, in sorted order (R365).
  fn solid_tiles(mesh: &SectionMesh) -> std::collections::BTreeSet<u32> {
    mesh
      .layer(RenderLayer::Solid)
      .iter()
      .map(|v| v.tile)
      .collect()
  }

  #[test]
  fn r365_a_flat_stone_section_has_fewer_quads_at_lod_1() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = flat_stone(content);
    let level =
      |lod| MeshBuilder::new(content, &atlas, &snap, false).build_lod(lod);
    // The near mesh draws 1024 quads: 256 on each of the top and bottom,
    // and 512 on the four sides. LOD 1 draws one quad per 2 by 2 face of
    // groups: 64 on each of the top and bottom, and 128 on the sides.
    assert_eq!(level(Lod::Near).triangle_count(), 2048);
    assert_eq!(level(Lod::Mid).triangle_count(), 512);
    assert_eq!(level(Lod::Far).triangle_count(), 128);
  }

  #[test]
  fn r365_a_flat_stone_section_keeps_its_tiles_at_lod_1() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = flat_stone(content);
    let near = MeshBuilder::new(content, &atlas, &snap, false).build();
    let mid =
      MeshBuilder::new(content, &atlas, &snap, false).build_lod(Lod::Mid);
    let far =
      MeshBuilder::new(content, &atlas, &snap, false).build_lod(Lod::Far);
    assert!(!solid_tiles(&near).is_empty());
    assert_eq!(solid_tiles(&mid), solid_tiles(&near));
    assert_eq!(solid_tiles(&far), solid_tiles(&near));
    for v in mid.layer(RenderLayer::Solid) {
      assert!(v.uv[0] >= 0.0 && v.uv[0] <= 1.0, "uv {:?}", v.uv);
      assert!(v.uv[1] >= 0.0 && v.uv[1] <= 1.0, "uv {:?}", v.uv);
    }
  }

  #[test]
  fn r365_the_near_level_is_the_normal_mesh() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = flat_stone(content);
    for smooth in [false, true] {
      let direct = MeshBuilder::new(content, &atlas, &snap, smooth).build();
      let level = MeshBuilder::new(content, &atlas, &snap, smooth)
        .build_lod(Lod::Near);
      assert_eq!(level, direct);
      assert_eq!(level.lod(), Lod::Near);
    }
  }

  #[test]
  fn r365_a_group_takes_its_most_common_block() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let dirt = content.blocks.default_state(BlockKind::Dirt);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    // Five dirt, two stone, and one air cell in the group at (0, 0, 0).
    let mixed = [
      ([1, 1, 1], dirt),
      ([2, 1, 1], dirt),
      ([1, 2, 1], dirt),
      ([2, 2, 1], dirt),
      ([1, 1, 2], dirt),
      ([2, 1, 2], stone),
      ([1, 2, 2], stone),
    ];
    let a = snapshot_with(&mixed);
    let b = snapshot_with(&cube_cells(2, dirt));
    let mesh_a =
      MeshBuilder::new(content, &atlas, &a, false).build_lod(Lod::Mid);
    let mesh_b =
      MeshBuilder::new(content, &atlas, &b, false).build_lod(Lod::Mid);
    assert_eq!(
      mesh_a.layer(RenderLayer::Solid),
      mesh_b.layer(RenderLayer::Solid)
    );
    // A lone group draws its six faces.
    assert_eq!(mesh_a.triangle_count(), 12);
  }

  #[test]
  fn r365_a_tie_goes_to_the_block_met_first() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let dirt = content.blocks.default_state(BlockKind::Dirt);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    // Four stone in the lowest layer, four dirt above them: a tie. The
    // stone is met first in y, z, x order, so the group shows stone.
    let mut cells = Vec::new();
    for x in 1..=2 {
      for z in 1..=2 {
        cells.push(([x, 1, z], stone));
        cells.push(([x, 2, z], dirt));
      }
    }
    let tie = snapshot_with(&cells);
    let stones = snapshot_with(&cube_cells(2, stone));
    let mesh_tie =
      MeshBuilder::new(content, &atlas, &tie, false).build_lod(Lod::Mid);
    let mesh_stone =
      MeshBuilder::new(content, &atlas, &stones, false).build_lod(Lod::Mid);
    assert_eq!(
      mesh_tie.layer(RenderLayer::Solid),
      mesh_stone.layer(RenderLayer::Solid)
    );
  }

  #[test]
  fn r365_touching_groups_hide_their_shared_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    // Stone over snapshot x 1 to 4, y 1 to 2, z 1 to 2: two groups side by
    // side. Each draws five faces, and the face between them is hidden.
    let mut cells = Vec::new();
    for x in 1..=4 {
      for y in 1..=2 {
        for z in 1..=2 {
          cells.push(([x, y, z], stone));
        }
      }
    }
    let snap = snapshot_with(&cells);
    let mesh =
      MeshBuilder::new(content, &atlas, &snap, false).build_lod(Lod::Mid);
    assert_eq!(mesh.triangle_count(), 2 * 5 * 2);
  }

  #[test]
  fn r572_touching_fluid_groups_hide_their_shared_face() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    // As the test above, with a fluid, which is never a full cube.
    for kind in [BlockKind::Water, BlockKind::Lava] {
      let fluid = content.blocks.default_state(kind);
      let mut cells = Vec::new();
      for x in 1..=4 {
        for y in 1..=2 {
          for z in 1..=2 {
            cells.push(([x, y, z], fluid));
          }
        }
      }
      let snap = snapshot_with(&cells);
      let mesh =
        MeshBuilder::new(content, &atlas, &snap, false).build_lod(Lod::Mid);
      assert_eq!(mesh.triangle_count(), 2 * 5 * 2, "{kind:?}");
    }
  }

  #[test]
  fn r572_a_section_inside_an_ocean_has_no_coarse_faces() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let water = content.blocks.default_state(BlockKind::Water);
    let kelp = content.blocks.default_state(BlockKind::Kelp);
    // The section and its border are full of water. Kelp stands in the
    // layer above it, and its cell holds water too.
    let mut cells = Vec::new();
    for x in 0..SIDE {
      for y in 0..SIDE {
        for z in 0..SIDE {
          let planted = (x, y, z) == (5, SIDE - 1, 5);
          cells.push(([x, y, z], if planted { kelp } else { water }));
        }
      }
    }
    let snap = snapshot_with(&cells);
    for lod in [Lod::Mid, Lod::Far] {
      let mesh =
        MeshBuilder::new(content, &atlas, &snap, false).build_lod(lod);
      assert!(mesh.is_empty(), "{lod:?}: {}", mesh.triangle_count());
    }
  }

  #[test]
  fn r365_partial_models_are_left_out_at_lod_1() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(&[([9, 9, 9], stone_slab(content, 0))]);
    let near = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(!near.is_empty(), "the slab draws at the near level");
    let mesh =
      MeshBuilder::new(content, &atlas, &snap, false).build_lod(Lod::Mid);
    assert!(mesh.is_empty(), "a slab is left out at LOD 1");
    assert!(mesh.chests().is_empty());
  }

  /// The PNG of a 16 by 16 picture of `colour`, opaque, with a clear
  /// square in its middle when `caged` (R564).
  fn block_png(colour: [u8; 3], caged: bool) -> Vec<u8> {
    let mut data = Vec::new();
    for y in 0..16_u32 {
      for x in 0..16_u32 {
        let clear = caged && (4..12).contains(&x) && (4..12).contains(&y);
        let alpha = if clear { 0 } else { 0xFF };
        data.extend_from_slice(&[colour[0], colour[1], colour[2], alpha]);
      }
    }
    encode_png(16, 16, png::ColorType::Rgba, &data)
  }

  /// The sheet of a pack that holds the block files `files`, each caged
  /// or not (R564).
  fn atlas_of(content: &Content, files: &[(&str, bool)]) -> TextureAtlas {
    let files = files
      .iter()
      .map(|(name, caged)| {
        ((*name).to_string(), block_png([0x40, 0x60, 0x80], *caged))
      })
      .collect();
    let pack = TexturePack::from_files(content, files, Vec::new())
      .expect("the pack loads");
    TextureAtlas::with_pack(content, &pack)
  }

  #[test]
  fn r564_a_caged_block_does_not_hide_the_floor_under_it() {
    let content = Content::get();
    let atlas = atlas_of(content, &[("spawner.png", true)]);
    let spawner = content.blocks.default_state(BlockKind::Spawner);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let snap = snapshot_with(&[([9, 9, 9], stone), ([9, 10, 9], spawner)]);
    let caged = |kind| atlas.has_holes(content.blocks.id(kind));
    assert!(caged(BlockKind::Spawner));
    assert!(!caged(BlockKind::Rock(RockKind::Stone)));
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    let cutout = mesh.layer(RenderLayer::Cutout);
    // The top of the stone, at height 9, shows through the cage.
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_TOP), 6);
    assert_eq!(solid.len(), 6 * 6);
    // The cage is cut out, and its bottom lies on stone that hides it.
    assert_eq!(on_plane(cutout, 1, 9.0, SHADE_BOTTOM), 0);
    assert_eq!(cutout.len(), 5 * 6);
  }

  #[test]
  fn r564_two_caged_blocks_hide_the_face_between_them() {
    let content = Content::get();
    let atlas = atlas_of(content, &[("spawner.png", true)]);
    let spawner = content.blocks.default_state(BlockKind::Spawner);
    let snap = snapshot_with(&[([9, 9, 9], spawner), ([10, 9, 9], spawner)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 10 * 6);
  }

  #[test]
  fn r564_a_turned_log_with_clear_ends_hides_by_the_face_it_shows() {
    let content = Content::get();
    let atlas = atlas_of(
      content,
      &[("oak_log.png", false), ("oak_log_top.png", true)],
    );
    let upright = content
      .blocks
      .default_state(BlockKind::Log(WoodType::Oak));
    // Axis 0 is x: the ends of the log face west and east.
    let log = content.blocks.with_value(upright, PropertyKey::Axis, 0);
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    // Stone against the east end, whose picture has a hole: the west
    // face of the stone, at x 9, is drawn.
    let snap = snapshot_with(&[([9, 9, 9], log), ([10, 9, 9], stone)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(on_plane(solid, 0, 9.0, SHADE_WEST_EAST), 6);
    // Stone on the bark, which has no hole: both faces at height 9 are
    // hidden.
    let snap = snapshot_with(&[([9, 9, 9], log), ([9, 10, 9], stone)]);
    let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
    let solid = mesh.layer(RenderLayer::Solid);
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_TOP), 0);
    assert_eq!(on_plane(solid, 1, 9.0, SHADE_BOTTOM), 0);
  }
}
