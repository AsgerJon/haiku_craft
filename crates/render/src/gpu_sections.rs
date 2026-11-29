//! GpuSections: the vertex buffers of the section meshes on the GPU.
//!
//! A section is uploaded once when its mesh arrives and kept until its
//! chunk is forgotten. The CPU keeps the same meshes for the CPU path.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_content::RenderLayer;
use haiku_core::{ChunkPos, SectionPos};

use crate::gpu_frame::push_floats;
use crate::section_mesh::SectionMesh;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one terrain vertex: three position, two uv, one tile,
/// two light, one shade, and three tint words, each four bytes.
pub(crate) const TERRAIN_VERTEX_BYTES: u64 = 48;

/// The layers of a section, in the order the terrain pass draws them.
const LAYERS: [RenderLayer; 3] = [
  RenderLayer::Solid,
  RenderLayer::Cutout,
  RenderLayer::Translucent,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One layer of one section: a vertex buffer and its vertex count.
#[derive(Debug)]
pub(crate) struct GpuLayer {
  /// The vertex buffer, one terrain vertex after another.
  pub(crate) buffer: wgpu::Buffer,
  /// The number of vertices to draw.
  pub(crate) vertices: u32,
}

/// The three layers of one section; a layer with no triangles is None.
#[derive(Debug)]
pub(crate) struct GpuSection {
  /// Opaque triangles, drawn first, front to back.
  pub(crate) solid: Option<GpuLayer>,
  /// Cutout triangles, tested against their alpha in the shader.
  pub(crate) cutout: Option<GpuLayer>,
  /// Translucent triangles, drawn last, back to front.
  pub(crate) translucent: Option<GpuLayer>,
}

/// The GPU buffers of every section that has a mesh.
#[derive(Debug, Default)]
pub(crate) struct GpuSections {
  /// The buffers by section position.
  sections: HashMap<SectionPos, GpuSection>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSections {
  /// An empty set of section buffers.
  pub(crate) fn new() -> GpuSections {
    GpuSections {
      sections: HashMap::new(),
    }
  }

  /// Uploads `mesh` for its section, replacing any older upload.
  pub(crate) fn upload(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mesh: &SectionMesh,
  ) {
    let [solid, cutout, translucent] =
      LAYERS.map(|layer| upload_layer(device, queue, mesh.layer(layer)));
    self.sections.insert(
      mesh.pos(),
      GpuSection {
        solid,
        cutout,
        translucent,
      },
    );
  }

  /// The buffers of section `pos`, if it has a mesh.
  pub(crate) fn get(&self, pos: SectionPos) -> Option<&GpuSection> {
    self.sections.get(&pos)
  }

  /// Drops the buffers of every section of chunk `pos`.
  pub(crate) fn forget_chunk(&mut self, pos: ChunkPos) {
    self.sections.retain(|section, _| section.chunk() != pos);
  }
}

/// Uploads one layer, or returns None when it holds no triangles.
fn upload_layer(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  vertices: &[Vertex],
) -> Option<GpuLayer> {
  if vertices.is_empty() {
    return None;
  }
  let mut bytes = Vec::with_capacity(vertices.len() * 48);
  for v in vertices {
    push_floats(&mut bytes, &v.position);
    push_floats(&mut bytes, &v.uv);
    bytes.extend_from_slice(&v.tile.to_le_bytes());
    push_floats(&mut bytes, &[v.block_light, v.sky_light, v.shade]);
    push_floats(&mut bytes, &v.tint);
  }
  let buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("section layer"),
    size: bytes.len() as u64,
    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  queue.write_buffer(&buffer, 0, &bytes);
  let count = u32::try_from(vertices.len())
    .expect("a section layer holds fewer than 2^32 vertices");
  Some(GpuLayer {
    buffer,
    vertices: count,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn vertex_bytes_match_the_terrain_layout() {
    assert_eq!(TERRAIN_VERTEX_BYTES, 48);
  }
}
