//! GpuFlat: the flat-coloured pipelines for entity boxes, the hand, the
//! overlay lines and the lights that are added to the picture (R646), and
//! the packing of a `FlatBatch` into vertices.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::flat_batch::FlatBatch;
use crate::gpu_frame::{from_eye, push_floats};
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_pipeline::{create_pipeline, PipelineDesc};
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the flat shader itself (`shader_source`).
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

/// The flat pipelines: one for triangles, one for line segments, and one for
/// light.
#[derive(Debug)]
pub(crate) struct GpuFlat {
  /// Triangles with depth test and write, fogged when the draw says so.
  triangles: wgpu::RenderPipeline,
  /// Line segments with depth test and write, never fogged.
  lines: wgpu::RenderPipeline,
  /// Triangles whose colour is added to what is there, hidden by what stands
  /// before them. They write no depth, and the fog of the draw is not for
  /// them: it is in their corners already (`GlowBatch::bytes`, R646).
  glow: wgpu::RenderPipeline,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuFlat {
  /// The three pipelines built on the shared `layouts`.
  pub(crate) fn new(device: &wgpu::Device, layouts: &GpuLayouts) -> GpuFlat {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("flat shader"),
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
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
        vertex: vertex.clone(),
        topology: wgpu::PrimitiveTopology::LineList,
        blend: None,
        depth_write: true,
        depth_compare: wgpu::CompareFunction::Greater,
      },
    );
    let glow = create_pipeline(
      device,
      &PipelineDesc {
        label: "flat glow",
        layout: &pipeline_layout,
        module: &module,
        vertex_entry: "vs_main",
        fragment_entry: "fs_main",
        vertex,
        topology: wgpu::PrimitiveTopology::TriangleList,
        blend: Some(added_light()),
        depth_write: false,
        depth_compare: wgpu::CompareFunction::Greater,
      },
    );
    GpuFlat {
      triangles,
      lines,
      glow,
    }
  }

  /// The triangle pipeline.
  pub(crate) fn triangles(&self) -> &wgpu::RenderPipeline {
    &self.triangles
  }

  /// The line pipeline.
  pub(crate) fn lines(&self) -> &wgpu::RenderPipeline {
    &self.lines
  }

  /// The pipeline of the lights (R646).
  pub(crate) fn glow(&self) -> &wgpu::RenderPipeline {
    &self.glow
  }
}

/// The shader source: the figures of the look, the twilight, and then the
/// flat shader itself (R710).
fn shader_source() -> String {
  sky_shader(&[SkyText::Twilight], SHADER)
}

/// The blend of a light: all of it is added to all that is there, and the
/// alpha of the target is kept (R646).
fn added_light() -> wgpu::BlendState {
  wgpu::BlendState {
    color: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::Zero,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    },
  }
}

/// Appends the triangle vertices of `batch` relative to `eye` to `out`, as
/// bytes.
pub(crate) fn push_triangles(
  out: &mut Vec<u8>,
  batch: &FlatBatch,
  eye: Vec3,
) {
  let vertices = batch.triangles().len() * TRIANGLE_VERTICES;
  out.reserve(vertices * FLAT_VERTEX_BYTES as usize);
  for tri in batch.triangles() {
    let colour = colour_of(tri.colour);
    for corner in tri.corners {
      push_vertex(out, from_eye(corner, eye), colour);
    }
  }
}

/// Appends the line vertices of `batch` relative to `eye` to `out`, as
/// bytes.
pub(crate) fn push_lines(out: &mut Vec<u8>, batch: &FlatBatch, eye: Vec3) {
  let vertices = batch.lines().len() * LINE_VERTICES;
  out.reserve(vertices * FLAT_VERTEX_BYTES as usize);
  for line in batch.lines() {
    let colour = colour_of(line.colour);
    for end in [line.a, line.b] {
      push_vertex(out, from_eye(end, eye), colour);
    }
  }
}

/// A colour as three floats from 0 to 1.
fn colour_of(c: haiku_core::Rgb) -> [f32; 3] {
  [
    f32::from(c.r) / 255.0,
    f32::from(c.g) / 255.0,
    f32::from(c.b) / 255.0,
  ]
}

/// Appends one flat vertex: its place from the eye, then its colour.
fn push_vertex(out: &mut Vec<u8>, at: [f32; 3], colour: [f32; 3]) {
  let [x, y, z] = at;
  let [red, green, blue] = colour;
  push_floats(out, &[x, y, z, red, green, blue]);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rgb;

  #[test]
  fn r648_the_flat_vertices_are_places_from_the_eye_and_colours() {
    let eye = Vec3::new(10.0, 64.0, -3.0);
    let at = |x: f64| eye + Vec3::new(x, 0.5, -1.0);
    let red = Rgb::from_hex(0xFF_00_00);
    let mut batch = FlatBatch::new();
    batch.push_triangle([at(1.0), at(2.0), at(3.0)], red);
    batch.push_line(at(4.0), at(5.0), red);
    let vertices = |places: &[f32]| -> Vec<u8> {
      let vertex = |&x: &f32| [x, 0.5, -1.0, 1.0, 0.0, 0.0];
      let floats = places.iter().flat_map(vertex);
      floats.flat_map(f32::to_le_bytes).collect()
    };
    let mut out = Vec::new();
    push_triangles(&mut out, &batch, eye);
    assert_eq!(out, vertices(&[1.0, 2.0, 3.0]));
    assert_eq!(out.len(), TRIANGLE_VERTICES * FLAT_VERTEX_BYTES as usize);
    // A second batch follows the first one.
    push_lines(&mut out, &batch, eye);
    assert_eq!(out, vertices(&[1.0, 2.0, 3.0, 4.0, 5.0]));
  }

  #[test]
  fn the_flat_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("flat.wgsl", &source);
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
