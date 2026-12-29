//! GpuDragon: the dragon on the GPU (docs/dragon_design.md, 23.4; R649).
//!
//! Her mesh is uploaded once. A frame sends the uniform of a `DragonLook`,
//! 8 KB, and not one triangle, and `shaders/dragon.wgsl` bends the mesh by
//! it and works out all that is on her for each pixel.
//!
//! It is made with the GPU world and not at the first frame that shows her:
//! a fault in the shader then stops the game at its start and not in the
//! fight, and nothing waits for a pipeline in the moment in which she comes.
//! The mesh takes some 3 MB of the card.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use crate::dragon_look::{DragonLook, LOOK_BYTES};
use crate::dragon_mesh::DragonMesh;
use crate::dragon_part::{DragonPart, PARTS};
use crate::dragon_point::POINT_BYTES;
use crate::gpu_device::GpuDevice;
use crate::gpu_layouts::{GpuLayouts, FRAME_GROUP};
use crate::gpu_pipeline::{create_pipeline, PipelineDesc};
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the shader itself (`shader_source`).
const SHADER: &str = include_str!("shaders/dragon.wgsl");

/// The bind group index of the uniform `Look`.
const LOOK_GROUP: u32 = 1;

/// The attributes of a point in the order of `PointIn` in the shader: place
/// with the way from the heart, normal with the share, way with the number
/// more, uv, shift, turn, colour, and marks (`DragonPoint::push_bytes`).
const ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
  0 => Float32x4,
  1 => Float32x4,
  2 => Float32x4,
  3 => Float32x2,
  4 => Float32x3,
  5 => Float32x3,
  6 => Unorm8x4,
  7 => Uint8x4,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Her mesh on the card, her uniform, and the three pipelines.
#[derive(Debug)]
pub(crate) struct GpuDragon {
  /// What is solid, with depth test and write.
  solid: wgpu::RenderPipeline,
  /// Bones and heart, laid over the picture as light. They are tested
  /// against the depth as if they lay nearer, so the skin before them does
  /// not hide them and a block does. They write no depth.
  inner: wgpu::RenderPipeline,
  /// The curtains of light, laid over the picture and with depth test alone.
  veils: wgpu::RenderPipeline,
  /// The points of the mesh.
  points: wgpu::Buffer,
  /// The numbers of the points of its triangles.
  indices: wgpu::Buffer,
  /// Which of these numbers belong to each part of the mesh.
  ranges: [Range<u32>; PARTS],
  /// The uniform, rewritten by each `write`.
  uniform: wgpu::Buffer,
  /// Its bind group.
  group: wgpu::BindGroup,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuDragon {
  /// She on the device of `gpu`, with the pipelines built on the shared
  /// `layouts` and her mesh uploaded.
  pub(crate) fn new(gpu: &GpuDevice, layouts: &GpuLayouts) -> GpuDragon {
    let device = &gpu.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("dragon shader"),
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
    });
    let look =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("dragon"),
        entries: &[wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX
            | wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        }],
      });
    let layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("dragon layout"),
        bind_group_layouts: &[Some(&layouts.frame), Some(&look)],
        immediate_size: 0,
      });
    let pipeline =
      |label: &str, entries: (&str, &str), light: bool| {
        create_pipeline(
          device,
          &PipelineDesc {
            label,
            layout: &layout,
            module: &module,
            vertex_entry: entries.0,
            fragment_entry: entries.1,
            vertex: wgpu::VertexBufferLayout {
              array_stride: POINT_BYTES,
              step_mode: wgpu::VertexStepMode::Vertex,
              attributes: &ATTRIBUTES,
            },
            topology: wgpu::PrimitiveTopology::TriangleList,
            blend: light.then(laid_light),
            depth_write: !light,
            depth_compare: wgpu::CompareFunction::Greater,
          },
        )
      };
    let solid = pipeline("dragon", ("vs_main", "fs_solid"), false);
    let inner = pipeline("dragon bones", ("vs_inner", "fs_inner"), true);
    let veils = pipeline("dragon veils", ("vs_main", "fs_veil"), true);

    let mesh = DragonMesh::new();
    let (numbers, ranges) = mesh.index_bytes();
    let points = uploaded(
      gpu,
      "dragon points",
      wgpu::BufferUsages::VERTEX,
      &mesh.point_bytes(),
    );
    let indices = uploaded(
      gpu,
      "dragon triangles",
      wgpu::BufferUsages::INDEX,
      &numbers,
    );
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("dragon uniform"),
      size: LOOK_BYTES as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("dragon"),
      layout: &look,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: uniform.as_entire_binding(),
      }],
    });
    GpuDragon {
      solid,
      inner,
      veils,
      points,
      indices,
      ranges,
      uniform,
      group,
    }
  }

  /// Sends `look` to the queue, for the draws of this frame. Returns the
  /// bytes written.
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    look: &DragonLook,
  ) -> usize {
    let bytes = look.to_bytes();
    queue.write_buffer(&self.uniform, 0, &bytes);
    bytes.len()
  }

  /// Draws what is solid of her, as `look` has it, which `write` sent: with
  /// the land, before the translucent sections. `frame` is the bind group of
  /// the frame. Returns the draw calls issued.
  pub(crate) fn draw_solid(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    frame: &wgpu::BindGroup,
    look: &DragonLook,
  ) -> u32 {
    self.begin(pass, frame);
    pass.set_pipeline(&self.solid);
    self.draw(pass, DragonPart::Solid);
    if look.anger <= 0.0 {
      return 1;
    }
    self.draw(pass, DragonPart::Flakes);
    2
  }

  /// Draws what of her is light: after the translucent sections. In phase
  /// one there is none. Returns the draw calls issued.
  pub(crate) fn draw_light(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    frame: &wgpu::BindGroup,
    look: &DragonLook,
  ) -> u32 {
    if look.anger <= 0.0 {
      return 0;
    }
    self.begin(pass, frame);
    pass.set_pipeline(&self.inner);
    self.draw(pass, DragonPart::Inner);
    pass.set_pipeline(&self.veils);
    self.draw(pass, DragonPart::Veils);
    2
  }

  /// Binds what all of her draws read.
  fn begin(&self, pass: &mut wgpu::RenderPass<'_>, frame: &wgpu::BindGroup) {
    pass.set_bind_group(FRAME_GROUP, frame, &[]);
    pass.set_bind_group(LOOK_GROUP, &self.group, &[]);
    pass.set_vertex_buffer(0, self.points.slice(..));
    pass
      .set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
  }

  /// Draws the triangles of `part`.
  fn draw(&self, pass: &mut wgpu::RenderPass<'_>, part: DragonPart) {
    pass.draw_indexed(self.ranges[part as usize].clone(), 0, 0..1);
  }
}

/// The shader source: the figures of the look, the twilight, and then the
/// dragon herself (R710).
fn shader_source() -> String {
  sky_shader(&[SkyText::Twilight], SHADER)
}

/// The blend of a light that is laid over the picture: what is there keeps
/// the share 1 - light of itself. So many of them never grow brighter than
/// white, in whatever order they come. The alpha of the target is kept.
fn laid_light() -> wgpu::BlendState {
  wgpu::BlendState {
    color: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::OneMinusDst,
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

/// A new buffer on the device of `gpu` that holds `bytes`.
fn uploaded(
  gpu: &GpuDevice,
  label: &str,
  usage: wgpu::BufferUsages,
  bytes: &[u8],
) -> wgpu::Buffer {
  let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size: bytes.len() as u64,
    usage: usage | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  gpu.queue.write_buffer(&buffer, 0, bytes);
  buffer
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r649_the_shader_of_the_dragon_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("dragon.wgsl", &source);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    let want = ["vs_main", "vs_inner", "fs_solid", "fs_inner", "fs_veil"];
    assert_eq!(names, want);
  }

  #[test]
  fn r649_a_point_is_as_long_as_its_attributes() {
    let total: u64 = ATTRIBUTES.iter().map(|a| a.format.size()).sum();
    assert_eq!(total, POINT_BYTES);
    let last = ATTRIBUTES[7];
    assert_eq!(last.offset + last.format.size(), POINT_BYTES);
  }

  #[test]
  fn r649_the_frame_and_its_fog_are_those_of_the_other_shaders() {
    // The text from `head` to the end of that struct or function.
    let part = |source: &'static str, head: &str| -> &'static str {
      let start = source.find(head).expect("the shader has it");
      let rest = &source[start..];
      &rest[..rest.find("\n}").expect("it ends")]
    };
    let flat = include_str!("shaders/flat.wgsl");
    for head in ["struct Frame {", "fn fog_toward("] {
      assert_eq!(part(SHADER, head), part(flat, head));
    }
  }
}
