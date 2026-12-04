//! GpuTerrain: the three terrain pipelines, one per layer.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::gpu_atlas::GpuAtlas;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_light::GpuLight;
use crate::gpu_pipeline::{create_pipeline, PipelineDesc};
use crate::gpu_sections::TERRAIN_VERTEX_BYTES;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the terrain shader.
const SHADER: &str = include_str!("shaders/terrain.wgsl");

/// The vertex attributes of a terrain vertex, in the order of
/// `VertexIn` in the shader: position, uv, tile, light, shade, tint.
const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
  0 => Float32x3,
  1 => Float32x2,
  2 => Uint32,
  3 => Float32x2,
  4 => Float32,
  5 => Float32x3,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The terrain pipelines and the sampler the light map uses.
#[derive(Debug)]
pub(crate) struct GpuTerrain {
  /// Opaque layer: depth write, no blend.
  opaque: wgpu::RenderPipeline,
  /// Cutout layer: depth write, texels below half alpha are discarded.
  cutout: wgpu::RenderPipeline,
  /// Translucent layer: alpha blend, depth test without write.
  translucent: wgpu::RenderPipeline,
  /// The filter of the light map, linear and clamped at the edges.
  sampler: wgpu::Sampler,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuTerrain {
  /// The three pipelines built on the shared `layouts`.
  pub(crate) fn new(
    device: &wgpu::Device,
    layouts: &GpuLayouts,
  ) -> GpuTerrain {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("terrain shader"),
      source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("terrain layout"),
        bind_group_layouts: &[
          Some(&layouts.frame),
          Some(&layouts.draw),
          Some(&layouts.terrain),
        ],
        immediate_size: 0,
      });
    let vertex = wgpu::VertexBufferLayout {
      array_stride: TERRAIN_VERTEX_BYTES,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &ATTRIBUTES,
    };
    let desc = |label, fragment_entry, blend, depth_write| PipelineDesc {
      label,
      layout: &pipeline_layout,
      module: &module,
      vertex_entry: "vs_main",
      fragment_entry,
      vertex: vertex.clone(),
      topology: wgpu::PrimitiveTopology::TriangleList,
      blend,
      depth_write,
      depth_compare: wgpu::CompareFunction::Greater,
    };
    let opaque = create_pipeline(
      device,
      &desc("terrain opaque", "fs_opaque", None, true),
    );
    let cutout = create_pipeline(
      device,
      &desc("terrain cutout", "fs_cutout", None, true),
    );
    let translucent = create_pipeline(
      device,
      &desc(
        "terrain translucent",
        "fs_translucent",
        Some(wgpu::BlendState::ALPHA_BLENDING),
        false,
      ),
    );
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("light sampler"),
      address_mode_u: wgpu::AddressMode::ClampToEdge,
      address_mode_v: wgpu::AddressMode::ClampToEdge,
      address_mode_w: wgpu::AddressMode::ClampToEdge,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    GpuTerrain {
      opaque,
      cutout,
      translucent,
      sampler,
    }
  }

  /// The group 2 bind group: atlas, light map, sampler, and tile table.
  pub(crate) fn texture_group(
    &self,
    device: &wgpu::Device,
    layouts: &GpuLayouts,
    atlas: &GpuAtlas,
    light: &GpuLight,
  ) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("terrain textures"),
      layout: &layouts.terrain,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(atlas.view()),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::TextureView(light.view()),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::Sampler(&self.sampler),
        },
        wgpu::BindGroupEntry {
          binding: 3,
          resource: atlas.tiles().as_entire_binding(),
        },
      ],
    })
  }

  /// The opaque layer pipeline.
  pub(crate) fn opaque(&self) -> &wgpu::RenderPipeline {
    &self.opaque
  }

  /// The cutout layer pipeline.
  pub(crate) fn cutout(&self) -> &wgpu::RenderPipeline {
    &self.cutout
  }

  /// The translucent layer pipeline.
  pub(crate) fn translucent(&self) -> &wgpu::RenderPipeline {
    &self.translucent
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_terrain_shader_parses_and_is_valid() {
    let module =
      crate::gpu_pipeline::validated_wgsl("terrain.wgsl", SHADER);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    for wanted in ["vs_main", "fs_opaque", "fs_cutout", "fs_translucent"] {
      assert!(names.contains(&wanted), "no entry point {wanted}");
    }
  }

  #[test]
  fn attributes_fill_the_terrain_vertex() {
    let total: u64 = ATTRIBUTES.iter().map(|a| a.format.size()).sum();
    assert_eq!(total, TERRAIN_VERTEX_BYTES);
  }
}
