//! MeshBuilder: face culling, lighting, and tints of one section (Spec
//! 13.1.2 to 13.1.4 and 13.1.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockModel, BlockStateId, Content, GrassModifier, PropertyKey,
  RenderLayer, StateFlags, StateInfo, TintKind,
};
use haiku_core::{mix64, Axis, Direction, Rgb, SECTION_SIZE};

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

/// Corners of a face as (`u`, `v`) offsets of 0 or 1 (structural, R123).
const FACE_CORNERS: [(usize, usize); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];

/// The seed mixed into column noise (own value, R127).
const COLUMN_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Builds the triangles of one section from its snapshot.
///
/// Faces are culled when the neighbour fully covers them (Spec 13.1.2),
/// lit from the neighbour cell, optionally smoothed with ambient
/// occlusion (Spec 13.1.4), and tinted by the biome (Spec 13.1.7). Only
/// the cube, column, and cross models are meshed (Spec 13.2.1).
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
  /// Models other than cube, column, and cross are not meshed here (the
  /// slab, stair, and fluid rows are outside this step).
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
      BlockModel::Cross => self.cross(cell, info),
      BlockModel::Invisible
      | BlockModel::Crop
      | BlockModel::Slab
      | BlockModel::Stairs
      | BlockModel::Fence
      | BlockModel::FenceGate
      | BlockModel::Wall
      | BlockModel::Pane
      | BlockModel::Carpet
      | BlockModel::SnowLayer
      | BlockModel::Fluid
      | BlockModel::Torch
      | BlockModel::WallTorch
      | BlockModel::Ladder
      | BlockModel::Bed
      | BlockModel::Chest
      | BlockModel::Cactus
      | BlockModel::Lantern
      | BlockModel::Fire
      | BlockModel::Farmland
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
    for face in Direction::ALL {
      let neighbour = offset_cell(cell, offset_of(face));
      if self.hides(self.state_at(neighbour), info) {
        continue;
      }
      let texture = TextureId::for_face(info.block, face, axis);
      let tint = self.face_tint(info.tint, texture, cell);
      self.face(face, cell, texture, tint, info.render_layer);
    }
  }

  /// Whether the neighbour `other` hides a face of a block described by
  /// `info` (Spec 13.1.2).
  ///
  /// A face is hidden by a neighbour that fully covers that side and is
  /// opaque, or by the same block, so glass does not hide stone.
  fn hides(&self, other: BlockStateId, info: StateInfo) -> bool {
    let neighbour = self.content.blocks.info(other);
    neighbour.flags.contains(StateFlags::FULL_CUBE)
      && (neighbour.render_layer == RenderLayer::Solid
        || neighbour.block == info.block)
  }

  /// Emits one face of the cube at `cell` with its light and occlusion.
  fn face(
    &mut self,
    face: Direction,
    cell: [usize; 3],
    texture: TextureId,
    tint: Rgb,
    layer: RenderLayer,
  ) {
    let outside = offset_cell(cell, offset_of(face));
    for corner in quad_order(face) {
      let (cu, cv) = FACE_CORNERS[corner];
      let vertex = self.corner(face, cell, outside, (cu, cv), texture, tint);
      self.layer_mut(layer).push(vertex);
    }
  }

  /// One corner of a face, with its light and shade (Spec 13.1.4).
  fn corner(
    &self,
    face: Direction,
    cell: [usize; 3],
    outside: [usize; 3],
    (cu, cv): (usize, usize),
    texture: TextureId,
    tint: Rgb,
  ) -> Vertex {
    let axis = usize::from(face.axis().index());
    let u = (axis + 1) % 3;
    let v = (axis + 2) % 3;
    let mut p = [0.0_f32; 3];
    p[axis] = if is_positive(face) { 1.0 } else { 0.0 };
    p[u] = cu as f32;
    p[v] = cv as f32;
    let mut along_u = [0; 3];
    along_u[u] = if cu == 1 { 1 } else { -1 };
    let mut along_v = [0; 3];
    along_v[v] = if cv == 1 { 1 } else { -1 };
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

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use haiku_content::{BlockKind, RockKind};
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
}
