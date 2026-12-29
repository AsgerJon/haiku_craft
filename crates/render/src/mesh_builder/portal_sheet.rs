//! The surface of an End Portal and the two parts of its frame (R662).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest value of a byte, by which a tint is divided for the card.
const BYTE: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshBuilder<'_> {
  /// Meshes the End Portal at `cell` as one flat surface without sides,
  /// which is seen from above and from below.
  ///
  /// Its tile takes no tint of a biome, so the tint of a corner is free. It
  /// carries the place of the corner in its section across and along, from 0
  /// to 16, as whole steps of a byte: from that the shader draws one
  /// starfield over all blocks of a portal (`portal_colour` in
  /// shaders/terrain.wgsl).
  pub(super) fn portal_sheet(&mut self, cell: [usize; 3], info: StateInfo) {
    let content = self.content;
    let bounds = content.blocks.shape(info.outline)[0];
    let height = bounds.max.y as f32;
    let layer = info.render_layer;
    for face in [Direction::Up, Direction::Down] {
      let (_, u, v) = plane_axes(face);
      let texture = TextureId::for_face(info.block, Direction::Up, None);
      let tint = self.face_tint(info.tint, texture, cell);
      for corner in quad_order(face) {
        let (cu, cv) = FACE_CORNERS[corner];
        let mut p = [0.0_f32, height, 0.0];
        p[u] = cu as f32;
        p[v] = cv as f32;
        let mut vertex = self.corner(face, cell, cell, p, texture, tint);
        vertex.tint =
          [vertex.position[0] / BYTE, vertex.position[2] / BYTE, 0.0];
        vertex.shade = 1.0;
        vertex.block_light = FULL_LIGHT;
        vertex.sky_light = FULL_LIGHT;
        self.layer_mut(layer).push(vertex);
      }
    }
  }

  /// The tile of the box `b` of an End Portal Frame that has a tile of its
  /// own: the eye, which stands on the frame.
  pub(super) fn end_frame_part(
    &self,
    info: StateInfo,
    b: &CellBox,
  ) -> Option<TextureId> {
    let model = self.content.blocks.def(info.block).model;
    let on_top = model == BlockModel::EndPortalFrame && b[0][1] > 0.0;
    on_top.then(|| TextureId::for_filled_top(info.block))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use haiku_content::Biome;
  use haiku_core::SectionPos;

  /// The mesh of a section with `cells` set and open sky all around, built
  /// without smoothing.
  fn mesh_of(cells: &[([usize; 3], BlockStateId)]) -> SectionMesh {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let count = SIDE * SIDE * SIDE;
    let mut states = vec![BlockStateId::AIR; count];
    for (c, state) in cells {
      states[(c[1] * SIDE + c[2]) * SIDE + c[0]] = *state;
    }
    let snap = SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      1,
      states,
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    );
    MeshBuilder::new(content, &atlas, &snap, false).build()
  }

  #[test]
  fn r662_an_end_portal_is_one_flat_sheet_without_sides() {
    let blocks = &Content::get().blocks;
    let portal = blocks.default_state(BlockKind::EndPortal);
    let mesh = mesh_of(&[([9, 9, 9], portal), ([10, 9, 9], portal)]);
    assert!(mesh.layer(RenderLayer::Translucent).is_empty());
    assert!(mesh.layer(RenderLayer::Cutout).is_empty());
    let sheet = mesh.layer(RenderLayer::Solid);
    assert_eq!(sheet.len(), 2 * 2 * 6, "from above and from below");
    for v in sheet {
      // Cell 9 begins at 8 in the section.
      assert_eq!(v.position[1], 8.75, "flat");
      let place = [v.position[0] / 255.0, v.position[2] / 255.0, 0.0];
      assert_eq!(v.tint, place, "the shader reads it from the tint");
      assert_eq!((v.shade, v.block_light), (1.0, 15.0));
    }
  }

  #[test]
  fn r662_a_filled_frame_keeps_its_top_and_has_the_eye_on_it() {
    let blocks = &Content::get().blocks;
    let empty = blocks.default_state(BlockKind::EndPortalFrame);
    let filled = blocks.with_value(empty, PropertyKey::Eye, 1);
    let block = blocks.id(BlockKind::EndPortalFrame);
    let eye = TextureId::for_filled_top(block).index() as u32;
    let top =
      TextureId::for_face(block, Direction::Up, None).index() as u32;
    for (state, eyes) in [(empty, 0), (filled, 6 * 6)] {
      let mesh = mesh_of(&[([9, 9, 9], state)]);
      let all: Vec<_> = [RenderLayer::Solid, RenderLayer::Cutout]
        .into_iter()
        .flat_map(|layer| mesh.layer(layer).iter().copied())
        .collect();
      let of = |tile: u32| all.iter().filter(move |v| v.tile == tile);
      assert_eq!(of(eye).count(), eyes, "six faces of the eye");
      assert_eq!(all.len(), 6 * 6 + eyes, "a closed box, and the eye");
      let lid = of(top).filter(|v| v.position[1] == 8.8125).count();
      assert_eq!(lid, 6, "the top of the frame is there");
      assert!(of(eye).all(|v| v.position[1] >= 8.8125));
    }
  }
}
