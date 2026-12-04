//! GpuFlat: the flat-coloured pipelines for entity boxes, the hand, and
//! the overlay lines, and the packing of a `FlatBatch` into vertices.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::flat_batch::FlatBatch;
use crate::gpu_frame::push_floats;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_pipeline::{create_pipeline, PipelineDesc};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the flat shader.
const SHADER: &str = include_str!("shaders/flat.wgsl");

/// The bytes of one flat vertex: an eye-relative position and a colour.
pub(crate) const FLAT_VERTEX_BYTES: u64 = 24;

/// The vertex attributes of a flat vertex: position, then colour.
const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
  wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

/// The number of vertices of one triangle.
const TRIANGLE_VERTICES: usize = 3;

/// The number of vertices of one line segment.
const LINE_VERTICES: usize = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The flat pipelines: one for triangles, one for line segments.
#[derive(Debug)]
pub(crate) struct GpuFlat {
  /// Triangles with depth test and write, fogged when the draw says so.
  triangles: wgpu::RenderPipeline,
  /// Line segments with depth test and write, never fogged.
  lines: wgpu::RenderPipeline,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuFlat {
  /// The two pipelines built on the shared `layouts`.
  pub(crate) fn new(device: &wgpu::Device, layouts: &GpuLayouts) -> GpuFlat {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("flat shader"),
      source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("flat layout"),
        bind_group_layouts: &[Some(&layouts.frame), Some(&layouts.draw)],
        immediate_size: 0,
      });
    let vertex = wgpu::VertexBufferLayout {
      array_stride: FLAT_VERTEX_BYTES,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &ATTRIBUTES,
    };
    let triangles = create_pipeline(
      device,
      &PipelineDesc {
        label: "flat triangles",
        layout: &pipeline_layout,
        module: &module,
        vertex_entry: "vs_main",
        fragment_entry: "fs_main",
        vertex: vertex.clone(),
        topology: wgpu::PrimitiveTopology::TriangleList,
        blend: None,
        depth_write: true,
        depth_compare: wgpu::CompareFunction::Greater,
      },
    );
    let lines = create_pipeline(
      device,
      &PipelineDesc {
        label: "flat lines",
        layout: &pipeline_layout,
        module: &module,
        vertex_entry: "vs_line",
        fragment_entry: "fs_main",
        vertex,
        topology: wgpu::PrimitiveTopology::LineList,
        blend: None,
        depth_write: true,
        depth_compare: wgpu::CompareFunction::Greater,
      },
    );
    GpuFlat { triangles, lines }
  }

  /// The triangle pipeline.
  pub(crate) fn triangles(&self) -> &wgpu::RenderPipeline {
    &self.triangles
  }

  /// The line pipeline.
  pub(crate) fn lines(&self) -> &wgpu::RenderPipeline {
    &self.lines
  }
}

/// The triangle vertices of `batch` relative to `eye`, as bytes.
///
/// Each corner is moved to the eye in double precision before it is
/// narrowed, so far geometry keeps its accuracy.
pub(crate) fn triangle_bytes(batch: &FlatBatch, eye: Vec3) -> Vec<u8> {
  let mut out = Vec::with_capacity(batch.triangles().len() * 72);
  for tri in batch.triangles() {
    let colour = colour_of(tri.colour);
    for corner in tri.corners {
      push_relative(&mut out, corner - eye);
      push_floats(&mut out, &colour);
    }
  }
  debug_assert_eq!(out.len() % (TRIANGLE_VERTICES * 24), 0);
  out
}

/// The line vertices of `batch` relative to `eye`, as bytes.
pub(crate) fn line_bytes(batch: &FlatBatch, eye: Vec3) -> Vec<u8> {
  let mut out = Vec::with_capacity(batch.lines().len() * 48);
  for line in batch.lines() {
    let colour = colour_of(line.colour);
    for end in [line.a, line.b] {
      push_relative(&mut out, end - eye);
      push_floats(&mut out, &colour);
    }
  }
  debug_assert_eq!(out.len() % (LINE_VERTICES * 24), 0);
  out
}

/// A colour as three floats from 0 to 1.
fn colour_of(c: haiku_core::Rgb) -> [f32; 3] {
  [
    f32::from(c.r) / 255.0,
    f32::from(c.g) / 255.0,
    f32::from(c.b) / 255.0,
  ]
}

/// Appends a relative point as three single-precision floats.
fn push_relative(out: &mut Vec<u8>, p: Vec3) {
  push_floats(out, &[p.x as f32, p.y as f32, p.z as f32]);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_flat_shader_parses_and_is_valid() {
    let module = crate::gpu_pipeline::validated_wgsl("flat.wgsl", SHADER);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["vs_main", "vs_line", "fs_main"]);
  }

  #[test]
  fn flat_vertex_is_position_and_colour() {
    let total: u64 = ATTRIBUTES.iter().map(|a| a.format.size()).sum();
    assert_eq!(total, FLAT_VERTEX_BYTES);
  }
}
