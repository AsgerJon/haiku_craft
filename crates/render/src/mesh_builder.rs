//! MeshBuilder: face culling, lighting, and tints of one section (Spec
//! 13.1.2 to 13.1.4 and 13.1.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, BlockModel, BlockStateId, Content, GrassModifier,
  PropertyKey, RenderLayer, StateFlags, StateInfo, TintKind,
};
use haiku_core::{mix64, Aabb, Axis, Direction, Rgb, SECTION_SIZE};

use crate::section_mesh::SectionMesh;
use crate::section_snapshot::SectionSnapshot;
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::vertex::Vertex;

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

/// Darkening per solid neighbour at a corner, as a fraction of the light
/// (architecture section 8, APPROX).
const AO_DARKEN_PER_SOLID: f32 = 0.2;

/// Occlusion count when both side neighbours of a corner are solid,
/// which hides the diagonal (architecture section 8).
const AO_BOTH_SIDES: u32 = 3;

/// Cells averaged for one smooth light sample (structural, R123).
const SAMPLES: f32 = 4.0;

/// No tint: white multiplies nothing (Spec 13.1.7).
const WHITE: Rgb = Rgb::from_hex(0xFFFFFF);

/// Grass colour at cold and dry climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_COLD_DRY: u32 = 0x8DB36A;

/// Grass colour at hot and dry climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_HOT_DRY: u32 = 0xBFB755;

/// Grass colour at cold and wet climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_COLD_WET: u32 = 0x6AB060;

/// Grass colour at hot and wet climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_HOT_WET: u32 = 0x4BA83A;

/// Foliage colour at cold and dry climate (Spec 13.1.7, R21).
const FOLIAGE_COLD_DRY: u32 = 0x7CA56E;

/// Foliage colour at hot and dry climate (Spec 13.1.7, R21).
const FOLIAGE_HOT_DRY: u32 = 0xAEA42A;

/// Foliage colour at cold and wet climate (Spec 13.1.7, R21).
const FOLIAGE_COLD_WET: u32 = 0x4FA14B;

/// Foliage colour at hot and wet climate (Spec 13.1.7, R21).
const FOLIAGE_HOT_WET: u32 = 0x3CA23A;

/// The grey-green swamp tone that varies across a swamp (Spec 13.1.7
/// (L6050), R21).
const SWAMP_GRASS_TONE: u32 = 0x4C6B3A;

/// How far the swamp tone reaches into the grass colour (Spec 13.1.7,
/// R21).
const SWAMP_GRASS_MIX: f32 = 0.35;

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

/// How far a wall torch's base stands out from its wall, in blocks (own
/// placement, R167).
const WALL_TORCH_OUT: f32 = 0.3;

/// The height of a wall torch's base in its cell, in blocks (own placement,
/// R167).
const WALL_TORCH_BASE: f32 = 0.3;

/// The length of a wall torch's stick, in blocks (own placement, R167).
const WALL_TORCH_LENGTH: f32 = 0.8;

/// How far a wall torch leans away from its wall, in degrees from upright
/// (own placement, R167).
const WALL_TORCH_LEAN: f32 = 22.5;

/// Corners of a face as (`u`, `v`) offsets of 0 or 1 (structural, R123).
const FACE_CORNERS: [(usize, usize); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];

/// The whole cell as one box in cell units (structural, R123; Spec 13.1.2
/// (L5991)).
const UNIT_BOX: CellBox = [[0.0; 3], [1.0; 3]];

/// The seed mixed into column noise (own value, R127).
const COLUMN_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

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
/// meshed by `cell` (Spec 13.2.1).
#[derive(Debug)]
pub struct MeshBuilder<'a> {
  content: &'static Content,
  atlas: &'a TextureAtlas,
  snapshot: &'a SectionSnapshot,
  smooth: bool,
  solid: Vec<Vertex>,
  cutout: Vec<Vertex>,
  translucent: Vec<Vertex>,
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
    }
  }

  /// Meshes every cell of the section and returns the result.
  ///
  /// Models with no mesh yet, such as ladders and chests, are skipped
  /// (the other rows are outside this step).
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
    SectionMesh::new(pos, revision, solid, cutout, translucent)
  }

  /// Meshes the block at snapshot cell `cell`, if its model is drawn.
  fn cell(&mut self, cell: [usize; 3]) {
    let state = self.state_at(cell);
    if state == BlockStateId::AIR {
      return;
    }
    let info = *self.content.blocks.info(state);
    let model = self.content.blocks.def(info.block).model;
    match model {
      BlockModel::Cube => self.cube(cell, info, None),
      BlockModel::Column => {
        let axis = self.column_axis(state);
        self.cube(cell, info, Some(axis));
      }
      BlockModel::Cross | BlockModel::Torch => self.cross(cell, info),
      BlockModel::WallTorch => self.wall_torch(cell, state, info),
      // Water is meshed as a full block, so its surface is visible. The
      // surface sits at the top of the cell, not at the fluid level (APPROX,
      // R144).
      BlockModel::Fluid => self.cube(cell, info, None),
      BlockModel::Slab
      | BlockModel::Stairs
      | BlockModel::Fence
      | BlockModel::FenceGate
      | BlockModel::Wall
      | BlockModel::Pane
      | BlockModel::Carpet
      | BlockModel::SnowLayer
      | BlockModel::Farmland => self.shaped(cell, info),
      BlockModel::Invisible
      | BlockModel::Crop
      | BlockModel::Ladder
      | BlockModel::Bed
      | BlockModel::Chest
      | BlockModel::Cactus
      | BlockModel::Lantern
      | BlockModel::Fire
      | BlockModel::Stem
      | BlockModel::Chain
      | BlockModel::Rod
      | BlockModel::Vine
      | BlockModel::LilyPad
      | BlockModel::Cocoa => {}
    }
  }

  /// Emits the faces of a full cube at `cell` that are not hidden.
  fn cube(&mut self, cell: [usize; 3], info: StateInfo, axis: Option<Axis>) {
    self.boxed(cell, info, axis, std::iter::once(UNIT_BOX));
  }

  /// Emits the faces of a slab or stairs at `cell`, box by box (Spec 4.3).
  fn shaped(&mut self, cell: [usize; 3], info: StateInfo) {
    let content = self.content;
    let boxes = content.blocks.shape(info.outline).iter().map(cell_box);
    self.boxed(cell, info, None, boxes);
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
    boxes: impl Iterator<Item = CellBox>,
  ) {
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
          if self.hides(self.state_at(neighbour), info, face, area) {
            continue;
          }
          neighbour
        } else {
          cell
        };
        let texture = TextureId::for_face(info.block, face, axis);
        let tint = self.face_tint(info.tint, texture, cell);
        for corner in quad_order(face) {
          let (cu, cv) = FACE_CORNERS[corner];
          let mut p = [0.0_f32; 3];
          p[a] = plane;
          p[u] = b[cu][u];
          p[v] = b[cv][v];
          let vertex = self.corner(face, cell, outside, p, texture, tint);
          self.layer_mut(info.render_layer).push(vertex);
        }
      }
    }
  }

  /// Whether neighbour `other` hides the face `face` of a box of `info`
  /// that spans `area` in the plane of the face (Spec 13.1.2).
  ///
  /// The neighbour's boxes lying flush against the shared plane must cover
  /// `area`, and the neighbour must be opaque (solid layer) or the same
  /// block, so glass does not hide stone. A slab or stairs neighbour
  /// covers by its boxes; any other neighbour covers only as a full cube.
  fn hides(
    &self,
    other: BlockStateId,
    info: StateInfo,
    face: Direction,
    area: [f32; 4],
  ) -> bool {
    let neighbour = self.content.blocks.info(other);
    let opaque = neighbour.render_layer == RenderLayer::Solid
      || neighbour.block == info.block;
    if !opaque {
      return false;
    }
    let content = self.content;
    match content.blocks.def(neighbour.block).model {
      BlockModel::Slab | BlockModel::Stairs => {
        let shape = content.blocks.shape(neighbour.outline);
        covers_area(area, &flush_areas(shape, face))
      }
      _ => neighbour.flags.contains(StateFlags::FULL_CUBE),
    }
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
    let (axis, u, v) = plane_axes(face);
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
    let uv = if axis == 1 {
      [p[0], p[2]]
    } else {
      let across = if axis == 0 { p[2] } else { p[0] };
      [across, 1.0 - p[1]]
    };
    Vertex {
      position: local_position(cell, p),
      uv,
      tile: texture.index() as u32,
      block_light,
      sky_light,
      shade: face_shade(face) * ao,
      tint: unit_rgb(tint),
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
    let texture = TextureId::for_face(info.block, Direction::North, None);
    let tint = self.face_tint(info.tint, texture, cell);
    let (block_light, sky_light) = self.light_at(cell);
    let local = local_position(cell, [0.0; 3]);
    for plane in &CROSS_PLANES {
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
      other => other,
    };
    let texture = TextureId::for_face(
      self.content.blocks.id(standing),
      Direction::North,
      None,
    );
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
    self.biome_tint(kind, biome, wx, wz)
  }

  /// The biome colour of a tint kind at world column (`wx`, `wz`).
  fn biome_tint(
    &self,
    kind: TintKind,
    biome: Biome,
    wx: i32,
    wz: i32,
  ) -> Rgb {
    let def = self.content.biome(biome);
    match kind {
      TintKind::None => WHITE,
      TintKind::Grass => {
        let base = match def.grass_color {
          Some(colour) => colour,
          None => gradient(
            (GRASS_COLD_DRY, GRASS_HOT_DRY),
            (GRASS_COLD_WET, GRASS_HOT_WET),
            def.temperature,
            def.downfall,
          ),
        };
        match def.grass_modifier {
          GrassModifier::None => base,
          GrassModifier::Swamp => base.lerp(
            Rgb::from_hex(SWAMP_GRASS_TONE),
            SWAMP_GRASS_MIX * column_noise(wx, wz),
          ),
        }
      }
      TintKind::Foliage => match def.foliage_color {
        Some(colour) => colour,
        None => gradient(
          (FOLIAGE_COLD_DRY, FOLIAGE_HOT_DRY),
          (FOLIAGE_COLD_WET, FOLIAGE_HOT_WET),
          def.temperature,
          def.downfall,
        ),
      },
      TintKind::Water => def.water_color,
      TintKind::Fixed(colour) => colour,
    }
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

/// The triangle order of a face: front when its normal points positive.
fn quad_order(face: Direction) -> [usize; 6] {
  if is_positive(face) {
    QUAD_FRONT
  } else {
    QUAD_BACK
  }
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

/// A colour from a climate map (Spec 13.1.7).
///
/// `dry` and `wet` are the (cold, hot) corners of the dry and wet rows.
/// Temperature picks the column; downfall, scaled by temperature, picks
/// the row. Both are clamped to 0 to 1 (APPROX, R21).
fn gradient(
  dry: (u32, u32),
  wet: (u32, u32),
  temperature: f32,
  downfall: f32,
) -> Rgb {
  let t = temperature.clamp(0.0, 1.0);
  let h = downfall.clamp(0.0, 1.0) * t;
  let dry_row = Rgb::from_hex(dry.0).lerp(Rgb::from_hex(dry.1), t);
  let wet_row = Rgb::from_hex(wet.0).lerp(Rgb::from_hex(wet.1), t);
  dry_row.lerp(wet_row, h)
}

/// A deterministic value in [0, 1] for world column (`wx`, `wz`).
fn column_noise(wx: i32, wz: i32) -> f32 {
  let key = (u64::from(wx as u32) << 32) | u64::from(wz as u32);
  let hash = mix64(key ^ COLUMN_SEED);
  (hash >> 40) as f32 / (1_u64 << 24) as f32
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
  use haiku_content::{BlockKind, DyeColor, PropertyKey, RockKind, WoodType};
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
    // 0.3 blocks from that wall, and its top leans away from the wall.
    let low = cutout
      .iter()
      .min_by(|a, b| a.position[1].total_cmp(&b.position[1]));
    let high = cutout
      .iter()
      .max_by(|a, b| a.position[1].total_cmp(&b.position[1]));
    let (low, high) = (low.expect("vertices"), high.expect("vertices"));
    assert!(
      (low.position[2] - 8.7).abs() < 1e-3,
      "base at {}",
      low.position[2]
    );
    assert!(
      high.position[2] < low.position[2] - 0.2,
      "the top does not lean away from the wall"
    );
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
}
