//! The coarse meshes of LOD 1 and LOD 2 (R365): one face per group of 2
//! by 2 by 2 or 4 by 4 by 4 blocks, read from the same snapshot as the
//! near mesh.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::glass::{joined_tile, steps_around};
use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshBuilder<'_> {
  /// Meshes the section at the coarse level `lod` (R365).
  ///
  /// Each group of `lod.group_side()` cubed blocks shows its most common
  /// full cube, and each group face that no neighbour covers is drawn as
  /// one quad over the whole face. Partial models (plants, slabs, doors,
  /// and the like) are left out at this level, and so are chest lids
  /// (APPROX, R365). The tile of a face is stretched over the quad, since
  /// the sampler clamps texture coordinates to the tile (APPROX, R365).
  ///
  /// # Panics
  ///
  /// When `lod` is `Lod::Near`, which `build` meshes.
  pub(super) fn build_coarse(mut self, lod: Lod) -> SectionMesh {
    let side = lod.group_side();
    assert!(side > 1, "the near level is meshed by build");
    let groups = SECTION_CELLS / side;
    let grid = self.coarse_grid(side, groups);
    for gy in 0..groups {
      for gz in 0..groups {
        for gx in 0..groups {
          let group = [gx, gy, gz];
          if let Some(state) = grid[grid_index(group, groups)] {
            self.coarse_group(group, state, side, groups, &grid);
          }
        }
      }
    }
    let pos = self.snapshot.pos();
    let revision = self.snapshot.revision();
    let (solid, cutout, translucent) =
      (self.solid, self.cutout, self.translucent);
    SectionMesh::new(
      pos,
      revision,
      lod,
      solid,
      cutout,
      translucent,
      Vec::new(),
    )
  }

  /// The state each group shows, or None when it holds no full cube.
  fn coarse_grid(
    &self,
    side: usize,
    groups: usize,
  ) -> Vec<Option<BlockStateId>> {
    let mut grid = vec![None; groups * groups * groups];
    for gy in 0..groups {
      for gz in 0..groups {
        for gx in 0..groups {
          let group = [gx, gy, gz];
          grid[grid_index(group, groups)] = self.majority(group, side);
        }
      }
    }
    grid
  }

  /// The most common full cube among the cells of `group`, or None when
  /// it holds none.
  ///
  /// A tie goes to the block met first in y, z, x order, which is the
  /// cell nearest the section's low corner. The spec gives no tie rule,
  /// and a cached mesh cannot depend on the eye (APPROX, R365).
  fn majority(
    &self,
    group: [usize; 3],
    side: usize,
  ) -> Option<BlockStateId> {
    let mut counts: Vec<(BlockStateId, usize)> = Vec::new();
    for dy in 0..side {
      for dz in 0..side {
        for dx in 0..side {
          let cell = [
            group[0] * side + dx + 1,
            group[1] * side + dy + 1,
            group[2] * side + dz + 1,
          ];
          let state = self.state_at(cell);
          if !self.is_full_cube(state) {
            continue;
          }
          match counts.iter().position(|(seen, _)| *seen == state) {
            Some(index) => counts[index].1 += 1,
            None => counts.push((state, 1)),
          }
        }
      }
    }
    let mut best: Option<(BlockStateId, usize)> = None;
    for (state, count) in counts {
      let beats = match best {
        Some((_, top)) => count > top,
        None => true,
      };
      if beats {
        best = Some((state, count));
      }
    }
    best.map(|(state, _)| state)
  }

  /// Whether `state` is a block the coarse levels draw: a cube, a log, or
  /// a fluid (APPROX, R365).
  fn is_full_cube(&self, state: BlockStateId) -> bool {
    if state == BlockStateId::AIR {
      return false;
    }
    let block = self.content.blocks.info(state).block;
    matches!(
      self.content.blocks.def(block).model,
      BlockModel::Cube | BlockModel::Column | BlockModel::Fluid
    )
  }

  /// Emits the faces of `group`, showing `state`, that no neighbour
  /// covers (R365).
  fn coarse_group(
    &mut self,
    group: [usize; 3],
    state: BlockStateId,
    side: usize,
    groups: usize,
    grid: &[Option<BlockStateId>],
  ) {
    let info = *self.content.blocks.info(state);
    let model = self.content.blocks.def(info.block).model;
    let axis = match model {
      BlockModel::Column => Some(self.column_axis(state)),
      _ => None,
    };
    let front = self.front_of(state);
    let one_sided = self.is_one_sided(info);
    let low = group.map(|g| g * side);
    let cell = low.map(|c| c + 1);
    let lo = low.map(|c| c as f32);
    let hi = lo.map(|c| c + side as f32);
    for face in Direction::ALL {
      if self.coarse_hides(group, face, info, side, groups, grid) {
        continue;
      }
      let outside = self.outside_cells(low, face, side);
      let (block_light, sky_light) = self.light_at(outside[0]);
      let texture = match self.atlas.glass(info.block) {
        Some(first) => {
          self.coarse_glass(first, state, group, face, side, grid)
        }
        None => TextureId::for_oriented(info.block, face, axis, front),
      };
      let tint = unit_rgb(self.face_tint(info.tint, texture, cell));
      let shade = face_shade(face);
      let (a, u, v) = plane_axes(face);
      let edge = if is_positive(face) { hi[a] } else { lo[a] };
      for corner in quad_order(face) {
        let (cu, cv) = FACE_CORNERS[corner];
        let mut p = [0.0_f32; 3];
        p[a] = edge;
        p[u] = if cu == 0 { lo[u] } else { hi[u] };
        p[v] = if cv == 0 { lo[v] } else { hi[v] };
        let side_f = side as f32;
        let rel = [0, 1, 2].map(|k| (p[k] - lo[k]) / side_f);
        let vertex = Vertex {
          position: p,
          uv: face_uv(face, rel),
          tile: texture.index() as u32,
          block_light: f32::from(block_light),
          sky_light: f32::from(sky_light),
          shade,
          tint,
          looks: one_sided.then_some(face),
        };
        self.layer_mut(info.render_layer).push(vertex);
      }
    }
  }

  /// The tile that a face of `group`, which shows the glass `state`, takes
  /// from the tiles of joined glass that start with `first`: the frame is
  /// where the group beside it shows another block (R615).
  ///
  /// Beyond the section one cell of its border stands for the group there:
  /// the one nearest the low corner of that group (APPROX, ours).
  fn coarse_glass(
    &self,
    first: TextureId,
    state: BlockStateId,
    group: [usize; 3],
    face: Direction,
    side: usize,
    grid: &[Option<BlockStateId>],
  ) -> TextureId {
    let groups = SECTION_CELLS / side;
    let joined = steps_around(face).map(|step| {
      let next = [0, 1, 2].map(|k| group[k] as i64 + i64::from(step[k]));
      if next.iter().all(|&c| c >= 0 && c < groups as i64) {
        let next = next.map(|c| c as usize);
        return grid[grid_index(next, groups)] == Some(state);
      }
      let last = SECTION_CELLS as i64 + 1;
      let cell = next.map(|c| (c * side as i64 + 1).clamp(0, last) as usize);
      self.state_at(cell) == state
    });
    joined_tile(first, joined)
  }

  /// Whether the group beyond `face` hides a face of a group of `info`
  /// (R365).
  ///
  /// Inside the section, the neighbour group's shown block decides. On
  /// the section edge, every border cell beyond the face must cover it,
  /// so a partly covered face is drawn.
  fn coarse_hides(
    &self,
    group: [usize; 3],
    face: Direction,
    info: StateInfo,
    side: usize,
    groups: usize,
    grid: &[Option<BlockStateId>],
  ) -> bool {
    let step = offset_of(face);
    let beyond = [0, 1, 2].map(|k| group[k] as i64 + i64::from(step[k]));
    let inside = beyond.iter().all(|&c| c >= 0 && c < groups as i64);
    if inside {
      let next = beyond.map(|c| c as usize);
      return grid[grid_index(next, groups)]
        .is_some_and(|other| self.covers(other, info));
    }
    let low = group.map(|g| g * side);
    self
      .outside_cells(low, face, side)
      .into_iter()
      .all(|cell| self.covers(self.state_at(cell), info))
  }

  /// Whether the neighbour `other` covers a face of a block of `info`:
  /// an opaque full cube, or the same block (R365). Unlike `hides` it does
  /// not ask for holes in the picture: a coarse face stays in the layer of
  /// its block and is not cut out (R564).
  ///
  /// A fluid has no collision box, so it is never a full cube, and its own
  /// block is asked for first. A face of a fluid is also covered by any
  /// block that holds the same fluid, such as Kelp in water, as at the
  /// near level (R457, R572).
  fn covers(&self, other: BlockStateId, info: StateInfo) -> bool {
    let neighbour = self.content.blocks.info(other);
    if neighbour.block == info.block {
      return true;
    }
    let model = self.content.blocks.def(info.block).model;
    if model == BlockModel::Fluid {
      let kind = |of: Option<FluidState>| of.map(|fluid| fluid.kind);
      if kind(neighbour.fluid) == kind(info.fluid) {
        return true;
      }
    }
    neighbour.render_layer == RenderLayer::Solid
      && neighbour.flags.contains(StateFlags::FULL_CUBE)
  }

  /// The snapshot cells of the `side` by `side` plane just beyond `face`
  /// of the group whose low corner is `low`, which is in section cell
  /// units. The snapshot cells are one higher on each axis. The first
  /// cell is the one nearest the low corner (R365).
  fn outside_cells(
    &self,
    low: [usize; 3],
    face: Direction,
    side: usize,
  ) -> Vec<[usize; 3]> {
    let (a, u, v) = plane_axes(face);
    // Snapshot coordinates run one past the section's cell coordinates.
    let plane = if is_positive(face) {
      low[a] + side + 1
    } else {
      low[a]
    };
    let mut cells = Vec::with_capacity(side * side);
    for j in 0..side {
      for i in 0..side {
        let mut cell = [0_usize; 3];
        cell[a] = plane;
        cell[u] = low[u] + 1 + i;
        cell[v] = low[v] + 1 + j;
        cells.push(cell);
      }
    }
    cells
  }
}

/// The index of `group` in a grid of `groups` groups per side (R365).
fn grid_index(group: [usize; 3], groups: usize) -> usize {
  (group[1] * groups + group[2]) * groups + group[0]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

