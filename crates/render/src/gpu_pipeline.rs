//! GpuPipeline: the one place the world render pipelines are configured.
//!
//! Every world pass draws into the same colour and depth formats with
//! reversed-Z, no culling, and triangles in any winding, as the CPU
//! rasterizer does (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::gpu_target::{COLOUR_FORMAT, DEPTH_FORMAT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The corner of a quad that each of the six vertices of its instance
/// takes, of the corners top left, top right, bottom right, and bottom
/// left: the triangles 0, 1, 2 and 0, 2, 3, as the CPU path splits a quad.
/// `skin.wgsl` and `terrain.wgsl` hold the same list (R648).
pub(crate) const CORNER_ORDER: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// The vertices that the instance of a quad is drawn with (R648).
pub(crate) const QUAD_VERTICES: u32 = CORNER_ORDER.len() as u32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What makes one world pipeline differ from another.
pub(crate) struct PipelineDesc<'a> {
  /// The label shown in GPU debuggers.
  pub(crate) label: &'a str,
  /// The layout of the bind groups the pipeline reads.
  pub(crate) layout: &'a wgpu::PipelineLayout,
  /// The shader module holding both entry points.
  pub(crate) module: &'a wgpu::ShaderModule,
  /// The name of the vertex entry point.
  pub(crate) vertex_entry: &'a str,
  /// The name of the fragment entry point.
  pub(crate) fragment_entry: &'a str,
  /// The layout of one vertex in the first vertex buffer.
  pub(crate) vertex: wgpu::VertexBufferLayout<'a>,
  /// Triangles for solid geometry, lines for the overlays.
  pub(crate) topology: wgpu::PrimitiveTopology,
  /// The blend of the colour target, None to overwrite.
  pub(crate) blend: Option<wgpu::BlendState>,
  /// Whether the pass writes depth.
  pub(crate) depth_write: bool,
  /// The depth test; reversed-Z tests use `Greater`.
  pub(crate) depth_compare: wgpu::CompareFunction,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The render pipeline described by `desc` on `device`.
pub(crate) fn create_pipeline(
  device: &wgpu::Device,
  desc: &PipelineDesc<'_>,
) -> wgpu::RenderPipeline {
  build_pipeline(device, desc, &[Some(desc.vertex.clone())])
}

/// The render pipeline described by `desc` on `device`, which reads what
/// the vertices of one instance share from a second vertex buffer with the
/// layout `instance` (R583).
pub(crate) fn create_instanced_pipeline(
  device: &wgpu::Device,
  desc: &PipelineDesc<'_>,
  instance: &wgpu::VertexBufferLayout<'_>,
) -> wgpu::RenderPipeline {
  let buffers = [Some(desc.vertex.clone()), Some(instance.clone())];
  build_pipeline(device, desc, &buffers)
}

/// The render pipeline described by `desc` on `device`, whose vertex
/// buffers have the layouts `buffers`.
fn build_pipeline(
  device: &wgpu::Device,
  desc: &PipelineDesc<'_>,
  buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
) -> wgpu::RenderPipeline {
  let targets = [Some(wgpu::ColorTargetState {
    format: COLOUR_FORMAT,
    blend: desc.blend,
    write_mask: wgpu::ColorWrites::ALL,
  })];
  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some(desc.label),
    layout: Some(desc.layout),
    vertex: wgpu::VertexState {
      module: desc.module,
      entry_point: Some(desc.vertex_entry),
      buffers,
      compilation_options: wgpu::PipelineCompilationOptions::default(),
    },
    primitive: wgpu::PrimitiveState {
      topology: desc.topology,
      strip_index_format: None,
      front_face: wgpu::FrontFace::Ccw,
      cull_mode: None,
      unclipped_depth: false,
      polygon_mode: wgpu::PolygonMode::Fill,
      conservative: false,
    },
    depth_stencil: Some(wgpu::DepthStencilState {
      format: DEPTH_FORMAT,
      depth_write_enabled: Some(desc.depth_write),
      depth_compare: Some(desc.depth_compare),
      stencil: wgpu::StencilState::default(),
      bias: wgpu::DepthBiasState::default(),
    }),
    multisample: wgpu::MultisampleState::default(),
    fragment: Some(wgpu::FragmentState {
      module: desc.module,
      entry_point: Some(desc.fragment_entry),
      targets: &targets,
      compilation_options: wgpu::PipelineCompilationOptions::default(),
    }),
    multiview_mask: None,
    cache: None,
  })
}

/// `CORNER_ORDER` as the shaders that draw quads hold it (R648).
#[cfg(test)]
pub(crate) fn corner_order_wgsl() -> String {
  let corners = CORNER_ORDER.map(|corner| format!("{corner}u")).join(", ");
  format!("var order = array<u32, {QUAD_VERTICES}>({corners});")
}

/// Parses and validates the WGSL `source`, as a device does when it
/// builds the shader module, and returns the module. It needs no GPU, so
/// the tests of every shader run it on any machine.
///
/// # Panics
///
/// When `source` does not parse or is not valid, with the error text
/// under the name `label`.
#[cfg(test)]
pub(crate) fn validated_wgsl(
  label: &str,
  source: &str,
) -> wgpu::naga::Module {
  use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};
  let module = wgpu::naga::front::wgsl::parse_str(source).unwrap_or_else(
    |err| panic!("{label} does not parse: {}", err.emit_to_string(source)),
  );
  let mut validator =
    Validator::new(ValidationFlags::all(), Capabilities::empty());
  if let Err(err) = validator.validate(&module) {
    panic!("{label} is not valid: {err:?}");
  }
  module
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
