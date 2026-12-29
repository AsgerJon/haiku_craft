//! Glass that joins: a window of glass blocks or of panes shows one frame
//! round it and none between its parts (R615).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockId;

use super::*;
use crate::glass_art::GLASS_EDGE;
use crate::glass_picture::{GlassPicture, NEIGHBOURS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The two sides of the glass of a pane, across the way it runs, in blocks:
/// 2 of 16 thick, as its arms are (L1557). The middle is drawn as thin as
/// the arms, or a wall of panes would have a rib in every cell (APPROX,
/// ours); the outline that the player aims at keeps its post of 4 of 16.
const PLATE_LOW: f32 = 7.0 / 16.0;
const PLATE_HIGH: f32 = 9.0 / 16.0;

/// The middle of a cell, where the two halves of a pane meet.
const MIDDLE: f32 = 0.5;

/// The side of half a pane that meets the other half, which has no frame.
const OPEN: PaneEnd = (true, [true; 2]);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Whether the window goes on beside the outer side of half a pane, and
/// whether it does so one cell above and one cell below.
type PaneEnd = (bool, [bool; 2]);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshBuilder<'_> {
  /// Meshes the glass block or the pane of `info` at `cell`, whose tiles of
  /// joined glass start with `first`.
  pub(super) fn glass(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    first: TextureId,
  ) {
    if self.content.blocks.def(info.block).model != BlockModel::Pane {
      self.glass_block(cell, info, first);
      return;
    }
    for face in Direction::ALL {
      match face {
        Direction::Up | Direction::Down => {
          self.pane_rim(cell, info, first, face);
        }
        _ => self.pane_side(cell, first, face),
      }
    }
  }

  /// Emits the faces of the glass block at `cell` that are not hidden, each
  /// with the frame where its window ends.
  fn glass_block(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    first: TextureId,
  ) {
    for face in Direction::ALL {
      let outside = offset_cell(cell, offset_of(face));
      if self.hides(outside, info, face, WHOLE_FACE) {
        continue;
      }
      let joined = steps_around(face).map(|step| {
        self.window_goes_on(offset_cell(cell, step), info, face)
      });
      let axis = usize::from(face.axis().index());
      let plane = if is_positive(face) { 1.0 } else { 0.0 };
      let mut b = UNIT_BOX;
      b[0][axis] = plane;
      b[1][axis] = plane;
      let texture = joined_tile(first, joined);
      self.glass_face(cell, face, &b, texture, |uv| uv);
    }
  }

  /// Whether the window that the glass block of `info` shows on its face
  /// `face` goes on in the cell `beside`, which is next to it in the plane
  /// of that face.
  ///
  /// It does when the same block stands there and its face is seen. Where a
  /// full opaque block stands before that face, the window ends at it and
  /// has its frame there (APPROX, ours). Where the same glass stands before
  /// it, the window goes round an inner corner, which has no frame (APPROX,
  /// ours).
  fn window_goes_on(
    &self,
    beside: [usize; 3],
    info: StateInfo,
    face: Direction,
  ) -> bool {
    if !self.holds(beside, info.block) {
      return false;
    }
    let before = offset_cell(beside, offset_of(face));
    self.holds(before, info.block)
      || !self.hides(before, info, face, WHOLE_FACE)
  }

  /// Whether snapshot cell `cell` holds `block`.
  fn holds(&self, cell: [usize; 3], block: BlockId) -> bool {
    self.content.blocks.block_of(self.state_at(cell)) == block
  }

  /// Whether the pane or the bars at snapshot cell `cell` have an arm toward
  /// `side`.
  fn pane_arm(&self, cell: [usize; 3], side: Direction) -> bool {
    let key = match side {
      Direction::North => PropertyKey::North,
      Direction::East => PropertyKey::East,
      Direction::South => PropertyKey::South,
      Direction::West => PropertyKey::West,
      Direction::Up | Direction::Down => return false,
    };
    self.content.blocks.value(self.state_at(cell), key) == Some(1)
  }

  /// Emits what the pane at `cell` shows to one who looks at it from the
  /// horizontal way `face`: its broad side when it runs across that way, or
  /// its end when it runs away from the viewer and stops here.
  ///
  /// The broad side has two halves, left and right of the middle of the
  /// cell. A half is an arm, or, where the pane stops, half of the middle;
  /// there it shows the end of its picture, so that the frame is seen. A
  /// half with an arm is joined to the same panes over it, under it and
  /// beside it that have the arm to meet it. Whatever else it touches, a
  /// wall or a pane of another colour, leaves its frame. Where an arm comes
  /// toward the viewer the middle is not seen, and the halves meet that arm
  /// without a frame, as at an inner corner of glass blocks.
  ///
  /// The end of an arm at the side of its cell is never drawn: an arm is
  /// there only for the neighbour that it touches, and two faces in one
  /// plane would flicker (APPROX, ours).
  fn pane_side(
    &mut self,
    cell: [usize; 3],
    first: TextureId,
    face: Direction,
  ) {
    let (right, _) = picture_ways(face);
    let sides = [right.opposite(), right];
    let arms = sides.map(|side| self.pane_arm(cell, side));
    let middle = !self.pane_arm(cell, face);
    if arms == [false; 2] && self.pane_arm(cell, face.opposite()) {
      if middle {
        let end = plate(face, PLATE_LOW, PLATE_HIGH);
        self.glass_face(cell, face, &end, edge_tile(first), |uv| uv);
      }
      return;
    }
    let block = self.content.blocks.block_of(self.state_at(cell));
    let levels = [Direction::Up, Direction::Down]
      .map(|way| offset_cell(cell, offset_of(way)));
    let halves = [0, 1].map(|k: usize| {
      let side = sides[k];
      let over = levels.map(|at| {
        self.holds(at, block) && (!arms[k] || self.pane_arm(at, side))
      });
      let beside = |at: [usize; 3]| {
        let next = offset_cell(at, offset_of(side));
        arms[k]
          && self.holds(next, block)
          && self.pane_arm(next, side.opposite())
      };
      (over, (beside(cell), levels.map(beside)))
    });
    let tile = |over: [bool; 2], left: PaneEnd, right: PaneEnd| {
      let [above_left, below_left] = left.1;
      let [above_right, below_right] = right.1;
      let joined = [
        over[0],
        over[1],
        left.0,
        right.0,
        above_left,
        above_right,
        below_left,
        below_right,
      ];
      joined_tile(first, joined)
    };
    let [(over, left), (other, right)] = halves;
    if arms == [true; 2] && middle && over == other {
      let whole = plate(face, 0.0, 1.0);
      let texture = tile(over, left, right);
      self.glass_face(cell, face, &whole, texture, |uv| uv);
      return;
    }
    for (k, (over, end)) in halves.into_iter().enumerate() {
      // The span of the half from its outer side inward, and how far the
      // end of the picture is moved in.
      let (outer, inner, moved) = match (arms[k], middle) {
        (true, true) => (0.0, MIDDLE, 0.0),
        (true, false) => (0.0, PLATE_LOW, 0.0),
        (false, true) => (PLATE_LOW, MIDDLE, PLATE_LOW),
        (false, false) => continue,
      };
      let (b, texture, moved) = if k == 0 {
        (plate(face, outer, inner), tile(over, end, OPEN), -moved)
      } else {
        let b = plate(face, 1.0 - inner, 1.0 - outer);
        (b, tile(over, OPEN, end), moved)
      };
      self.glass_face(cell, face, &b, texture, |[u, v]| [u + moved, v]);
    }
  }

  /// Emits the upper or the lower edges of the pane of `info` at `cell`, as
  /// `face` says.
  ///
  /// An edge is not drawn where a pane or bars beyond it, of whatever kind,
  /// go on with the same arm, nor where a full block shows its own face in
  /// the same plane or hides the edge (APPROX, ours).
  fn pane_rim(
    &mut self,
    cell: [usize; 3],
    info: StateInfo,
    first: TextureId,
    face: Direction,
  ) {
    let beyond = offset_cell(cell, offset_of(face));
    if self.solid_at(beyond) {
      return;
    }
    let next = self.content.blocks.block_of(self.state_at(beyond));
    let pane = self.content.blocks.def(next).model == BlockModel::Pane;
    let shown = |side: Direction| {
      self.pane_arm(cell, side) && !(pane && self.pane_arm(beyond, side))
    };
    let along_x = [Direction::West, Direction::East].map(shown);
    let along_z = [Direction::North, Direction::South].map(shown);
    // The middle is a part of the edge along x, or else of that along z.
    let by_x = along_x.contains(&true);
    let (_, u, v) = plane_axes(face);
    let plane = if is_positive(face) { 1.0 } else { 0.0 };
    for (axis, arms, middle) in
      [(0, along_x, !pane && by_x), (2, along_z, !pane && !by_x)]
    {
      let spans = if middle {
        let low = if arms[0] { 0.0 } else { PLATE_LOW };
        let high = if arms[1] { 1.0 } else { PLATE_HIGH };
        [Some((low, high)), None]
      } else {
        [
          arms[0].then_some((0.0, PLATE_LOW)),
          arms[1].then_some((PLATE_HIGH, 1.0)),
        ]
      };
      for (low, high) in spans.into_iter().flatten() {
        let mut b = [[PLATE_LOW; 3], [PLATE_HIGH; 3]];
        (b[0][1], b[1][1]) = (plane, plane);
        (b[0][axis], b[1][axis]) = (low, high);
        let area = [b[0][u], b[1][u], b[0][v], b[1][v]];
        if self.hides(beyond, info, face, area) {
          continue;
        }
        // The picture of the edge runs from its top to its bottom, which
        // is along z, so along x it is turned.
        self.glass_face(cell, face, &b, edge_tile(first), |[u, v]| {
          if axis == 0 {
            [v, u]
          } else {
            [u, v]
          }
        });
      }
    }
  }

  /// Emits the flat box `b` as the face `face` of the glass at `cell`.
  /// `place` gives the texture coordinates of a point from those that it has
  /// on the face of a cube. As in `boxed`, a face at the edge of the cell is
  /// lit from the cell beyond it, and one inside from its own. It is seen
  /// from its outer side alone (R683).
  fn glass_face(
    &mut self,
    cell: [usize; 3],
    face: Direction,
    b: &CellBox,
    texture: TextureId,
    place: impl Fn([f32; 2]) -> [f32; 2],
  ) {
    let own = self.content.blocks.info(self.state_at(cell)).render_layer;
    let layer = self.layer_for(own, texture);
    let (axis, u, v) = plane_axes(face);
    let edge = if is_positive(face) { 1.0 } else { 0.0 };
    let outside = if b[0][axis] == edge {
      offset_cell(cell, offset_of(face))
    } else {
      cell
    };
    for corner in quad_order(face) {
      let (cu, cv) = FACE_CORNERS[corner];
      let mut p = b[0];
      p[u] = b[cu][u];
      p[v] = b[cv][v];
      let mut vertex = self.corner(face, cell, outside, p, texture, WHITE);
      vertex.uv = place(vertex.uv);
      vertex.looks = Some(face);
      self.layer_mut(layer).push(vertex);
    }
  }
}

/// The ways in which a picture runs on the face `face`, from its left to its
/// right and from its top to its bottom, as `face_uv` lays it there.
fn picture_ways(face: Direction) -> (Direction, Direction) {
  match face {
    Direction::Up | Direction::Down => (Direction::East, Direction::South),
    Direction::North => (Direction::West, Direction::Down),
    Direction::South => (Direction::East, Direction::Down),
    Direction::West => (Direction::South, Direction::Down),
    Direction::East => (Direction::North, Direction::Down),
  }
}

/// The steps to the eight cells round a cell in the plane of its face
/// `face`, as one who looks at the picture there sees them, in the order of
/// `GlassPicture::of`.
pub(super) fn steps_around(face: Direction) -> [[i32; 3]; NEIGHBOURS] {
  let (right, down) = picture_ways(face);
  let (right, down) = (offset_of(right), offset_of(down));
  let beside = [(0, -1), (0, 1), (-1, 0), (1, 0)];
  let across = [(-1, -1), (1, -1), (-1, 1), (1, 1)];
  let mut steps = [[0; 3]; NEIGHBOURS];
  for (step, (x, y)) in
    steps.iter_mut().zip(beside.into_iter().chain(across))
  {
    *step = [0, 1, 2].map(|k: usize| x * right[k] + y * down[k]);
  }
  steps
}

/// The tile of a face whose window goes on in the cells `joined`, in the
/// order of `GlassPicture::of`, for glass whose tiles start with `first`.
pub(super) fn joined_tile(
  first: TextureId,
  joined: [bool; NEIGHBOURS],
) -> TextureId {
  TextureId::from_index(first.index() + GlassPicture::of(joined).number())
}

/// The tile of the edges of a pane whose tiles start with `first`.
fn edge_tile(first: TextureId) -> TextureId {
  TextureId::from_index(first.index() + GLASS_EDGE)
}

/// The part of the side of a pane that looks to the horizontal way `face`,
/// from `left` to `right` across its picture, as a flat box as high as the
/// cell.
fn plate(face: Direction, left: f32, right: f32) -> CellBox {
  let (way, _) = picture_ways(face);
  let axis = usize::from(face.axis().index());
  let across = usize::from(way.axis().index());
  let plane = if is_positive(face) {
    PLATE_HIGH
  } else {
    PLATE_LOW
  };
  let (low, high) = if is_positive(way) {
    (left, right)
  } else {
    (1.0 - right, 1.0 - left)
  };
  let mut b = UNIT_BOX;
  (b[0][axis], b[1][axis]) = (plane, plane);
  (b[0][across], b[1][across]) = (low, high);
  b
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::glass_art::EDGE_STRIP;
  use crate::section_snapshot::SIDE;
  use crate::texture_atlas::TILE_SIDE;
  use haiku_content::{Biome, DyeColor};
  use haiku_core::SectionPos;

  /// The cell in the middle of the test windows.
  const HERE: [usize; 3] = [9, 9, 9];

  /// The keys of the four arms of a pane, with the way of each.
  const ARMS: [(PropertyKey, Direction); 4] = [
    (PropertyKey::North, Direction::North),
    (PropertyKey::East, Direction::East),
    (PropertyKey::South, Direction::South),
    (PropertyKey::West, Direction::West),
  ];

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

  /// The mesh of the section with `cells` set, with smooth light.
  fn mesh_of(
    atlas: &TextureAtlas,
    cells: &[([usize; 3], BlockStateId)],
  ) -> SectionMesh {
    let snap = snapshot_with(cells);
    MeshBuilder::new(Content::get(), atlas, &snap, true).build()
  }

  /// The default state of `kind`.
  fn plain(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  /// The pane `kind` with the arms of `ARMS` that the bits of `arms` name.
  fn pane(kind: BlockKind, arms: usize) -> BlockStateId {
    let blocks = &Content::get().blocks;
    let mut state = plain(kind);
    for (bit, (key, _)) in ARMS.into_iter().enumerate() {
      let on = u8::from(arms & (1 << bit) != 0);
      state = blocks.with_value(state, key, on);
    }
    state
  }

  /// The arms of a pane toward `sides`, as `pane` takes them.
  fn arms(sides: &[Direction]) -> usize {
    ARMS
      .into_iter()
      .enumerate()
      .filter(|(_, (_, way))| sides.contains(way))
      .map(|(bit, _)| 1_usize << bit)
      .sum()
  }

  /// The lowest and the highest corner of the face `quad`.
  fn span(quad: &[Vertex]) -> CellBox {
    let along = |k: usize| quad.iter().map(move |v| v.position[k]);
    let low = |k| along(k).fold(f32::INFINITY, f32::min);
    let high = |k| along(k).fold(f32::NEG_INFINITY, f32::max);
    [[0, 1, 2].map(low), [0, 1, 2].map(high)]
  }

  /// The faces of `mesh` in `layer`, six vertices each.
  fn quads(mesh: &SectionMesh, layer: RenderLayer) -> Vec<&[Vertex]> {
    mesh.layer(layer).chunks(6).collect()
  }

  /// The face `face` of the whole cube at `cell`, and its picture of the
  /// glass `kind`.
  fn seen<'m>(
    atlas: &TextureAtlas,
    mesh: &'m SectionMesh,
    kind: BlockKind,
    cell: [usize; 3],
    face: Direction,
  ) -> (&'m [Vertex], GlassPicture) {
    let axis = usize::from(face.axis().index());
    let mut b = UNIT_BOX.map(|p| local_position(cell, p));
    let plane = b[usize::from(is_positive(face))][axis];
    (b[0][axis], b[1][axis]) = (plane, plane);
    let content = Content::get();
    let layer = content.blocks.info(plain(kind)).render_layer;
    let quad = quads(mesh, layer)
      .into_iter()
      .find(|quad| span(quad) == b)
      .expect("the face is drawn whole");
    let first = atlas
      .glass(content.blocks.id(kind))
      .expect("a kind of glass");
    let number = quad[0].tile as usize - first.index();
    (quad, GlassPicture::numbered(number))
  }

  /// The cell across the side or the corner of the face `quad` of the cube
  /// at `cell` on which the texture coordinates are `u` and `v`, of which
  /// None stands for both ends of the picture.
  fn cell_at(
    quad: &[Vertex],
    cell: [usize; 3],
    u: Option<f32>,
    v: Option<f32>,
  ) -> [usize; 3] {
    let there: Vec<Vertex> = quad
      .iter()
      .filter(|p| u.is_none_or(|u| p.uv[0] == u))
      .filter(|p| v.is_none_or(|v| p.uv[1] == v))
      .copied()
      .collect();
    let (whole, part) = (span(quad), span(&there));
    [0, 1, 2].map(|k| {
      let toward = part[0][k] + part[1][k] - whole[0][k] - whole[1][k];
      let step = if toward > 0.0 {
        1
      } else if toward < 0.0 {
        -1
      } else {
        0
      };
      cell[k].checked_add_signed(step).expect("inside the snapshot")
    })
  }

  #[test]
  fn r615_an_l_of_glass_has_its_frame_where_it_ends_on_every_face() {
    let atlas = TextureAtlas::build(Content::get());
    let glass = plain(BlockKind::Glass);
    for face in Direction::ALL {
      for one in Direction::ALL {
        for other in Direction::ALL {
          let axes = [face.axis(), one.axis(), other.axis()];
          if axes[0] == axes[1] || axes[0] == axes[2] || axes[1] == axes[2] {
            continue;
          }
          let cells = [
            HERE,
            offset_cell(HERE, offset_of(one)),
            offset_cell(HERE, offset_of(other)),
          ];
          let mesh = mesh_of(&atlas, &cells.map(|cell| (cell, glass)));
          for cell in cells {
            let (quad, picture) =
              seen(&atlas, &mesh, BlockKind::Glass, cell, face);
            let joined = |u, v| cells.contains(&cell_at(quad, cell, u, v));
            let (low, high) = (Some(0.0), Some(1.0));
            // The top, the bottom, the left and the right of the picture,
            // read off the mesh and not off `steps_around`.
            let sides = [
              joined(None, low),
              joined(None, high),
              joined(low, None),
              joined(high, None),
            ];
            let what = format!("{face:?}, {one:?}, {other:?}, {cell:?}");
            assert_eq!(picture.framed(), sides.map(|on| !on), "{what}");
            let [up, down, left, right] = sides;
            let dots = [
              up && left && !joined(low, low),
              up && right && !joined(high, low),
              down && left && !joined(low, high),
              down && right && !joined(high, high),
            ];
            assert_eq!(picture.dotted(), dots, "{what}");
          }
        }
      }
    }
  }

  #[test]
  fn r615_a_square_of_glass_has_one_frame_round_it() {
    let atlas = TextureAtlas::build(Content::get());
    let kind = BlockKind::StainedGlass(DyeColor::Red);
    let mut cells = Vec::new();
    for y in [9, 10] {
      for x in [9, 10] {
        cells.push(([x, y, 9], plain(kind)));
      }
    }
    let mesh = mesh_of(&atlas, &cells);
    // Four faces to the north and to the south, and two to each other way.
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 16 * 6);
    let number = |x, y, face| {
      seen(&atlas, &mesh, kind, [x, y, 9], face).1.number()
    };
    let south = Direction::South;
    let seen_there = [
      number(9, 10, south),
      number(10, 10, south),
      number(9, 9, south),
      number(10, 9, south),
    ];
    assert_eq!(seen_there, [13, 15, 37, 39]);
    // From the north the left and the right are the other way round.
    assert_eq!(number(9, 10, Direction::North), 15);
    assert_eq!(number(10, 9, Direction::North), 37);
  }

  #[test]
  fn r615_glass_of_two_colours_keeps_both_frames() {
    let atlas = TextureAtlas::build(Content::get());
    let red = BlockKind::StainedGlass(DyeColor::Red);
    let blue = BlockKind::StainedGlass(DyeColor::Blue);
    let beside = [10, 9, 9];
    let mesh = mesh_of(&atlas, &[(HERE, plain(red)), (beside, plain(blue))]);
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 12 * 6);
    let up = Direction::Up;
    assert_eq!(seen(&atlas, &mesh, red, HERE, up).1.number(), 0);
    assert_eq!(seen(&atlas, &mesh, blue, beside, up).1.number(), 0);
  }

  #[test]
  fn r615_a_window_ends_at_the_stone_before_it() {
    let atlas = TextureAtlas::build(Content::get());
    let glass = plain(BlockKind::Glass);
    let stone = plain(BlockKind::Rock(RockKind::Stone));
    let number = |before: Option<BlockStateId>| {
      let mut cells = vec![(HERE, glass), ([10, 9, 9], glass)];
      cells.extend(before.map(|state| ([10, 9, 10], state)));
      let mesh = mesh_of(&atlas, &cells);
      let south = Direction::South;
      seen(&atlas, &mesh, BlockKind::Glass, HERE, south).1.number()
    };
    assert_eq!(number(None), 1, "open to the right");
    assert_eq!(number(Some(stone)), 0, "stone hides the next face");
    assert_eq!(number(Some(glass)), 1, "round an inner corner");
  }

  #[test]
  fn r615_a_window_goes_on_over_the_border_of_its_section() {
    let atlas = TextureAtlas::build(Content::get());
    let glass = plain(BlockKind::Glass);
    // Cell 16 is the last of the section, and 17 lies in the border.
    let (cell, south) = ([16, 16, 9], Direction::South);
    let mut cells = vec![(cell, glass), ([17, 16, 9], glass)];
    cells.push(([16, 17, 9], glass));
    let number = |cells: &[([usize; 3], BlockStateId)]| {
      let mesh = mesh_of(&atlas, cells);
      seen(&atlas, &mesh, BlockKind::Glass, cell, south).1.number()
    };
    assert_eq!(number(&cells), 16, "a dot at the top right");
    cells.push(([17, 17, 9], glass));
    assert_eq!(number(&cells), 37, "the cell across the corner is seen");
  }

  #[test]
  fn r615_a_wall_of_panes_is_one_window() {
    let atlas = TextureAtlas::build(Content::get());
    let kind = BlockKind::GlassPane;
    let (west, east) = (Direction::West, Direction::East);
    let ways = [vec![east], vec![west, east], vec![west]];
    let mut cells = Vec::new();
    for y in [9, 10] {
      for (x, ways) in ways.iter().enumerate() {
        cells.push(([8 + x, y, 9], pane(kind, arms(ways))));
      }
    }
    let mesh = mesh_of(&atlas, &cells);
    let quads = quads(&mesh, RenderLayer::Cutout);
    // In each row one broad face to each side in the middle cell and two
    // in each of the outer ones, and an end at the left and at the right.
    // The edges are drawn over the upper row and under the lower one.
    assert_eq!(quads.len(), 2 * (2 + 8 + 2) + 2 * 3);
    let first = atlas
      .glass(Content::get().blocks.id(kind))
      .expect("a pane is glass");
    let edge = quads
      .iter()
      .filter(|quad| quad[0].tile as usize == first.index() + GLASS_EDGE);
    assert_eq!(edge.count(), 2 * 2 + 2 * 3);
    // The faces to the south, by their left side and their height.
    let south = |left: f32, floor: f32| {
      let quad = quads
        .iter()
        .find(|quad| {
          let b = span(quad);
          b[0] == [left, floor, 8.0 + PLATE_HIGH] && b[1][2] == b[0][2]
        })
        .expect("a face to the south");
      quad[0].tile as usize - first.index()
    };
    // The free end, its arm, the middle, the last arm and its free end.
    let lefts = [7.0 + PLATE_LOW, 7.5, 8.0, 9.0, 9.5];
    assert_eq!(lefts.map(|left| south(left, 9.0)), [13, 14, 14, 14, 15]);
    assert_eq!(lefts.map(|left| south(left, 8.0)), [37, 38, 38, 38, 39]);
  }

  #[test]
  fn r615_a_lone_pane_shows_both_ends_of_its_picture() {
    let atlas = TextureAtlas::build(Content::get());
    let state = pane(BlockKind::GlassPane, 0);
    let mesh = mesh_of(&atlas, &[(HERE, state)]);
    let quads = quads(&mesh, RenderLayer::Cutout);
    // Two halves on each of the four sides, the top and the bottom.
    assert_eq!(quads.len(), 10);
    let mut ends: Vec<(f32, f32)> = quads
      .iter()
      .filter(|quad| {
        let b = span(quad);
        b[0][2] == 8.0 + PLATE_HIGH && b[1][2] == b[0][2]
      })
      .map(|quad| {
        let across = quad.iter().map(|v| v.uv[0]);
        (
          across.clone().fold(f32::INFINITY, f32::min),
          across.fold(f32::NEG_INFINITY, f32::max),
        )
      })
      .collect();
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(ends, [(0.0, 1.0 / 16.0), (15.0 / 16.0, 1.0)]);
  }

  #[test]
  fn r615_the_edges_of_a_pane_show_the_strip_of_their_picture() {
    let atlas = TextureAtlas::build(Content::get());
    let kind = BlockKind::GlassPane;
    let first = atlas
      .glass(Content::get().blocks.id(kind))
      .expect("a pane is glass");
    let strip =
      [EDGE_STRIP.start, EDGE_STRIP.end].map(|column| column as f32);
    for (_, way) in ARMS {
      let mesh = mesh_of(&atlas, &[(HERE, pane(kind, arms(&[way])))]);
      let edges: Vec<&[Vertex]> = quads(&mesh, RenderLayer::Cutout)
        .into_iter()
        .filter(|quad| quad[0].tile as usize == first.index() + GLASS_EDGE)
        .collect();
      assert_eq!(edges.len(), 3, "the free end, the top and the bottom");
      for vertex in edges.into_iter().flatten() {
        let column = vertex.uv[0] * TILE_SIDE as f32;
        assert!(strip.contains(&column), "{way:?}: column {column}");
      }
    }
  }

  /// Whether two faces lie in one plane and cover a part of each other.
  fn fight(a: &CellBox, b: &CellBox) -> bool {
    let shared = [0, 1, 2]
      .map(|k| a[1][k].min(b[1][k]) - a[0][k].max(b[0][k]));
    let flat = |f: &CellBox, k: usize| f[0][k] == f[1][k];
    (0..3).any(|k| {
      flat(a, k)
        && flat(b, k)
        && shared[k] == 0.0
        && (0..3).all(|other| other == k || shared[other] > 0.0)
    })
  }

  #[test]
  fn r615_no_two_faces_of_panes_lie_in_one_plane() {
    let atlas = TextureAtlas::build(Content::get());
    let clear = BlockKind::GlassPane;
    let red = BlockKind::StainedGlassPane(DyeColor::Red);
    for below in 0..16 {
      for above in 0..16 {
        for over in [clear, red] {
          let mut cells = vec![(HERE, pane(clear, below))];
          cells.push(([9, 10, 9], pane(over, above)));
          // Each arm has a pane or a block of glass that it touches.
          for (bit, (_, way)) in ARMS.into_iter().enumerate() {
            let next = offset_cell(HERE, offset_of(way));
            if below & (1 << bit) != 0 {
              let back = pane(over, arms(&[way.opposite()]));
              cells.push((next, back));
            }
            if above & (1 << bit) != 0 {
              let up = offset_cell(next, [0, 1, 0]);
              cells.push((up, plain(BlockKind::Glass)));
            }
          }
          let mesh = mesh_of(&atlas, &cells);
          let mut faces = Vec::new();
          for layer in [RenderLayer::Cutout, RenderLayer::Translucent] {
            faces.extend(quads(&mesh, layer).into_iter().map(span));
          }
          for (at, face) in faces.iter().enumerate() {
            let rest = &faces[at + 1..];
            assert!(
              !rest.iter().any(|other| fight(face, other)),
              "{below:04b} under {above:04b} of {over:?}: {face:?}"
            );
          }
        }
      }
    }
  }

  #[test]
  fn r615_a_pane_with_all_its_arms_shows_no_middle() {
    let atlas = TextureAtlas::build(Content::get());
    let state = pane(BlockKind::GlassPane, 0b1111);
    let mesh = mesh_of(&atlas, &[(HERE, state)]);
    // Two sides for each arm, and at the top and the bottom one edge
    // through and two arms across it.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), (8 + 6) * 6);
    let straight = pane(BlockKind::GlassPane, 0b0101);
    let mesh = mesh_of(&atlas, &[(HERE, straight)]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 4 * 6);
  }

  #[test]
  fn r615_far_glass_has_its_frame_round_the_window_too() {
    let atlas = TextureAtlas::build(Content::get());
    let glass = plain(BlockKind::Glass);
    let mut cells = Vec::new();
    for y in 1..=4 {
      for x in 1..=4 {
        cells.push(([x, y, 1], glass));
      }
    }
    let snap = snapshot_with(&cells);
    let mesh = MeshBuilder::new(Content::get(), &atlas, &snap, false)
      .build_lod(Lod::Mid);
    let first = atlas
      .glass(Content::get().blocks.id(BlockKind::Glass))
      .expect("clear glass");
    let mut shown: Vec<usize> = quads(&mesh, RenderLayer::Cutout)
      .into_iter()
      .filter(|quad| {
        let b = span(quad);
        b[0][2] == 2.0 && b[1][2] == 2.0
      })
      .map(|quad| quad[0].tile as usize - first.index())
      .collect();
    shown.sort_unstable();
    assert_eq!(shown, [13, 15, 37, 39]);
  }
}
