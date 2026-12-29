//! GpuClouds: the clouds and the haze on the GPU, laid over the finished
//! land (R587).
//!
//! The pass draws one triangle over the frame, and shaders/clouds.wgsl
//! sends a ray through each pixel as `CloudRays` does. Both read the
//! tables of the same `CloudMap` and the same constants, which `sky_shader`
//! writes before the shader, so the pictures are the same but for the
//! rounding of single precision.
//!
//! What a ray costs is one read of a table for each step, and a frame takes
//! 2 to 8 steps a pixel on the mean. None takes more than `MOST_STEPS`: a
//! ray leaves the clouds after 20 blocks of height or 2,000 blocks of way,
//! goes over a lump of 32 blocks in one step where all its clouds are under
//! it, and stops at the first cloud that fills it.
//!
//! In the evening and in the weather the clouds are those of the uniforms of
//! `GpuMood` (R714): a cloud that is met asks the map in three places more,
//! toward the sun, a shaft of light in twelve, and between the towers of a
//! storm a ray may go through 96 blocks of height.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::camera::Camera;
use crate::cloud_rays::CloudRays;
use crate::gpu_cloud_table::GpuCloudTable;
use crate::gpu_cloud_uniform::{GpuCloudUniform, CLOUD_BYTES};
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_mood::GpuMood;
use crate::gpu_target::{COLOUR_FORMAT, DEPTH_FORMAT};
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bind group index of the uniform and the tables of the map.
const MAP_GROUP: u32 = 0;

/// The bind group index of the depth of the land.
const LAND_GROUP: u32 = 1;

/// The WGSL source of the shader itself.
const SHADER: &str = include_str!("shaders/clouds.wgsl");

/// The vertices of the full-screen triangle (structural, R123).
const TRIANGLE_VERTICES: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cloud pass of the GPU frame and what it reads (R587).
///
/// `write` comes before `draw` in every frame that shows clouds. The tables
/// of the map are those of the GPU world (`GpuCloudTable`), which binds them
/// here when they are those of another world (`bind_map`).
#[derive(Debug)]
pub(crate) struct GpuClouds {
  /// The full-screen pass, which blends its colour over the land.
  pipeline: wgpu::RenderPipeline,
  /// The uniform block, rewritten by each `write`.
  uniform: wgpu::Buffer,
  /// The bind group of the uniform, of the tables of the map, and of the
  /// uniforms of the twilight and the showers (R710).
  map: wgpu::BindGroup,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuClouds {
  /// The pass on `device`, built on the shared `layouts`, over the tables
  /// `table` and in the mood `mood`.
  pub(crate) fn new(
    device: &wgpu::Device,
    layouts: &GpuLayouts,
    table: &GpuCloudTable,
    mood: &GpuMood,
  ) -> GpuClouds {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("cloud shader"),
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
    });
    let pipeline = cloud_pipeline(device, &module, layouts);
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("cloud uniform"),
      size: CLOUD_BYTES as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let map = bind_tables(device, layouts, &uniform, (table, mood));
    GpuClouds {
      pipeline,
      uniform,
      map,
    }
  }

  /// Binds the tables `table` for the frames that follow: those of another
  /// world. `mood` is what `new` was given.
  pub(crate) fn bind_map(
    &mut self,
    device: &wgpu::Device,
    layouts: &GpuLayouts,
    table: &GpuCloudTable,
    mood: &GpuMood,
  ) {
    self.map = bind_tables(device, layouts, &self.uniform, (table, mood));
  }

  /// The bind group of the uniform and of the tables, which the pass of the
  /// rain reads too (`GpuLayouts::cloud_map`, R710).
  pub(crate) fn map_group(&self) -> &wgpu::BindGroup {
    &self.map
  }

  /// Sends the clouds `rays`, as `cam` sees them in a frame of `size`
  /// (width, height) pixels, to `queue`.
  ///
  /// # Panics
  ///
  /// When the frame has no height.
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    rays: &CloudRays<'_>,
    cam: &Camera,
    size: (u32, u32),
  ) {
    let uniform = GpuCloudUniform::of(rays, cam, size);
    queue.write_buffer(&self.uniform, 0, &uniform.to_bytes());
  }

  /// Binds the depth of the land, of which `depth` is a view, for `draw`.
  /// It is made for every frame, so a texture that was made again after a
  /// resize never stays bound.
  pub(crate) fn bind_land(
    device: &wgpu::Device,
    layouts: &GpuLayouts,
    depth: &wgpu::TextureView,
  ) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("cloud land"),
      layout: &layouts.cloud_land,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(depth),
      }],
    })
  }

  /// Records the clouds and the haze into `pass`, over the land that
  /// `land` holds the depth of (`bind_land`).
  ///
  /// The pass has the colour and the depth of the world target. Its depth
  /// is that of the land, and takes that of the clouds where they hide half
  /// of what is behind them.
  pub(crate) fn draw(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    land: &wgpu::BindGroup,
  ) {
    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(MAP_GROUP, &self.map, &[]);
    pass.set_bind_group(LAND_GROUP, land, &[]);
    pass.draw(0..TRIANGLE_VERTICES, 0..1);
  }
}

/// The bind group of the uniform `uniform` and of what the pass shares with
/// others: the tables of the map, and the uniforms of the twilight and of
/// the showers, in the order of `GpuLayouts::cloud_map`.
fn bind_tables(
  device: &wgpu::Device,
  layouts: &GpuLayouts,
  uniform: &wgpu::Buffer,
  shared: (&GpuCloudTable, &GpuMood),
) -> wgpu::BindGroup {
  let (table, mood) = shared;
  let entry = |binding: u32, resource| wgpu::BindGroupEntry {
    binding,
    resource,
  };
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("cloud map"),
    layout: &layouts.cloud_map,
    entries: &[
      entry(0, uniform.as_entire_binding()),
      entry(1, table.strengths()),
      entry(2, table.lumps()),
      entry(3, table.haze()),
      entry(4, mood.twilight()),
      entry(5, mood.shower()),
    ],
  })
}

/// The pipeline of the pass: one triangle over the frame, whose colour is
/// blended by its share, and whose depth is written as it is.
fn cloud_pipeline(
  device: &wgpu::Device,
  module: &wgpu::ShaderModule,
  layouts: &GpuLayouts,
) -> wgpu::RenderPipeline {
  let layout =
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("cloud layout"),
      bind_group_layouts: &[
        Some(&layouts.cloud_map),
        Some(&layouts.cloud_land),
      ],
      immediate_size: 0,
    });
  let targets = [Some(wgpu::ColorTargetState {
    format: COLOUR_FORMAT,
    blend: Some(veil_blend()),
    write_mask: wgpu::ColorWrites::ALL,
  })];
  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("clouds"),
    layout: Some(&layout),
    vertex: wgpu::VertexState {
      module,
      entry_point: Some("vs_clouds"),
      buffers: &[],
      compilation_options: wgpu::PipelineCompilationOptions::default(),
    },
    primitive: wgpu::PrimitiveState::default(),
    depth_stencil: Some(wgpu::DepthStencilState {
      format: DEPTH_FORMAT,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Always),
      stencil: wgpu::StencilState::default(),
      bias: wgpu::DepthBiasState::default(),
    }),
    multisample: wgpu::MultisampleState::default(),
    fragment: Some(wgpu::FragmentState {
      module,
      entry_point: Some("fs_clouds"),
      targets: &targets,
      compilation_options: wgpu::PipelineCompilationOptions::default(),
    }),
    multiview_mask: None,
    cache: None,
  })
}

/// The blend of a veil: its colour, which holds its share already, over
/// what is left of the picture (`CloudVeil::over`). The alpha of the target
/// is kept. The rain is laid over the picture in the same way (R710).
pub(crate) fn veil_blend() -> wgpu::BlendState {
  wgpu::BlendState {
    color: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
      operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::Zero,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    },
  }
}

/// The shader source: the figures of the look, as the processor's way has
/// them, the texts that this shader shares, and then its own (R587, R710).
fn shader_source() -> String {
  let texts = [
    SkyText::Twilight,
    SkyText::Shower,
    SkyText::CloudBase,
    SkyText::CloudLight,
  ];
  sky_shader(&texts, SHADER)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cloud_map::CloudMap;

  #[test]
  fn r587_the_cloud_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("clouds.wgsl", &source);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["vs_clouds", "fs_clouds"]);
  }

  #[test]
  fn r587_the_shader_has_the_constants_of_the_processor() {
    let source = shader_source();
    for line in [
      "const MOST_STEPS: u32 = 320u;",
      "const MAP_CELLS: i32 = 1024;",
      "const LUMP_CELLS: i32 = 8;",
      "const HAZE_CELLS: i32 = 256;",
      "const MOST_RISE: f32 = 20.0;",
      "const FAR_END: f32 = 2000.0;",
      "const RIM_BLOCKS: f32 = 0.5;",
      "const LEVEL_SLOPE: f32 = 0.0001;",
      "const HAZE_LEVEL: f32 = 0.08;",
      "const SHELTER_START: f32 = 8.0;",
      "const SHELTER_END: f32 = 32.0;",
    ] {
      assert!(source.lines().any(|have| have == line), "{line}");
    }
    // Each is written once: the shader has none of its own.
    for name in ["MOST_STEPS", "FAR_START", "HAZE_LEVEL", "SHELTER_END"] {
      let defined = format!("const {name}:");
      assert_eq!(source.matches(&defined).count(), 1, "{name}");
    }
  }

  #[test]
  fn r587_the_shader_binds_what_the_layouts_hold() {
    for line in [
      "@group(0) @binding(0) var<uniform> cloud: CloudFrame;",
      "@group(0) @binding(1) var strengths: texture_2d<u32>;",
      "@group(0) @binding(2) var lumps: texture_2d<u32>;",
      "@group(0) @binding(3) var haze_map: texture_2d<u32>;",
      "@group(0) @binding(4) var<uniform> twilight: Twilight;",
      "@group(0) @binding(5) var<uniform> shower: Shower;",
      "@group(1) @binding(0) var land_depth: texture_depth_2d;",
    ] {
      assert!(SHADER.contains(line), "{line}");
    }
    // The tables are square, in the order of the bindings.
    let sides = CloudMap::title().tables().map(|(_, side)| side);
    assert_eq!(sides, [1_024, 128, 256]);
  }
}
