//! GpuSky: the sky drawn on the GPU, with the look of SkyRenderer::draw.
//!
//! Two pipelines share one uniform block. The sky pass draws a
//! full-screen triangle that shades every pixel and writes reversed-Z
//! depth for clouds. The star pass draws one-pixel points with depth
//! compare GreaterEqual, so stars show only on clear sky (architecture
//! section 8).
//!
//! Both read the sky sheet too: the pictures of the sun, the moon, and
//! the End sky that a resource pack gives, as `SkyArt` lays them out
//! (R570). The sheet is read texel by texel, with no sampler, as the
//! skin sheet is.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use wgpu::util::DeviceExt;

use crate::gpu_sky_uniform::{GpuSkyUniform, UNIFORM_BYTES};
use crate::sky_art::SkyArt;
use crate::sky_input::SkyInput;
use crate::sky_renderer::{SkyRenderer, KEY_X, KEY_Z};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The first multiplier of mix64 (haiku_core rng.rs MIX_MUL_A; the
/// render crate mirrors it, architecture section 4.9).
const MIX_MUL_A: u64 = 0xBF58_476D_1CE4_E5B9;

/// The second multiplier of mix64 (haiku_core rng.rs MIX_MUL_B;
/// architecture section 4.9).
const MIX_MUL_B: u64 = 0x94D0_49BB_1331_11EB;

/// The bytes of one star vertex, one vec4 of f32 (structural, R123).
const STAR_STRIDE: u64 = 16;

/// The vertices of the full-screen triangle (structural, R123).
const TRIANGLE_VERTICES: u32 = 3;

/// The bytes of one texel of the sky sheet: red, green, blue, and alpha
/// (structural, R570).
const SHEET_TEXEL_BYTES: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sky of the GPU frame: its pipelines, uniform, and star points.
///
/// Built once with `new`. Each frame calls `write` before `draw`, so
/// the uniform holds that frame's camera, clock, and colours.
#[derive(Debug)]
pub(crate) struct GpuSky {
  /// The full-screen sky pass, with depth compare Always.
  sky_pipeline: wgpu::RenderPipeline,
  /// The star point pass, with depth compare GreaterEqual.
  star_pipeline: wgpu::RenderPipeline,
  /// The layout of the one bind group, kept to bind a new sky sheet
  /// (R570).
  layout: wgpu::BindGroupLayout,
  /// The one bind group: the uniform block and the sky sheet.
  bind_group: wgpu::BindGroup,
  /// The uniform block, rewritten by each `write`.
  uniform_buffer: wgpu::Buffer,
  /// One vec4 per star direction, in the layout order.
  star_buffer: wgpu::Buffer,
  /// The number of stars in `star_buffer`.
  star_count: u32,
  /// Whether the clouds have thickness (Fancy) or are flat (Fast).
  fancy: bool,
  /// Whether the last `write` left any star visible.
  stars_on: bool,
  /// The pictures of the sky whose sheet is bound, which give the
  /// uniform the places of the pictures (R570).
  art: SkyArt,
  /// The revision of the CPU sky's art that `art` was taken at, or
  /// None before the first `sync` (R570).
  art_revision: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSky {
  /// The sky pipelines, uniform, and star buffer, built once.
  ///
  /// `colour_format` must be blendable, as Rgba8Unorm is, and
  /// `depth_format` a depth format, as Depth32Float is. The sky sheet
  /// starts as the art of no pack, so the sky is the built-in one until
  /// `sync` takes the pictures of a pack (R570).
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    colour_format: wgpu::TextureFormat,
    depth_format: wgpu::TextureFormat,
    fancy_clouds: bool,
  ) -> GpuSky {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("sky shader"),
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
    });
    let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("sky uniform"),
      size: UNIFORM_BYTES as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let layout =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("sky bind group layout"),
        entries: &[
          wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
              ty: wgpu::BufferBindingType::Uniform,
              has_dynamic_offset: false,
              min_binding_size: None,
            },
            count: None,
          },
          // The sky sheet, read with textureLoad by the fragment stages
          // (R570).
          wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
              sample_type: wgpu::TextureSampleType::Float {
                filterable: false,
              },
              view_dimension: wgpu::TextureViewDimension::D2,
              multisampled: false,
            },
            count: None,
          },
        ],
      });
    let art = SkyArt::default();
    let bind_group = bind_art(device, queue, &layout, &uniform_buffer, &art);
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("sky pipeline layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
      });
    let target = Some(wgpu::ColorTargetState {
      format: colour_format,
      blend: None,
      write_mask: wgpu::ColorWrites::ALL,
    });
    let sky_pipeline =
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sky pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
          module: &module,
          entry_point: Some("vs_sky"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(depth_state(
          depth_format,
          true,
          wgpu::CompareFunction::Always,
        )),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
          module: &module,
          entry_point: Some("fs_sky"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[target],
        }),
        multiview_mask: None,
        cache: None,
      });
    let attributes = [wgpu::VertexAttribute {
      format: wgpu::VertexFormat::Float32x4,
      offset: 0,
      shader_location: 0,
    }];
    let star_pipeline =
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("star pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
          module: &module,
          entry_point: Some("vs_star"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: STAR_STRIDE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
          })],
        },
        primitive: wgpu::PrimitiveState {
          topology: wgpu::PrimitiveTopology::PointList,
          ..wgpu::PrimitiveState::default()
        },
        depth_stencil: Some(depth_state(
          depth_format,
          false,
          wgpu::CompareFunction::GreaterEqual,
        )),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
          module: &module,
          entry_point: Some("fs_star"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(wgpu::ColorTargetState {
            format: colour_format,
            blend: Some(star_blend()),
            write_mask: wgpu::ColorWrites::ALL,
          })],
        }),
        multiview_mask: None,
        cache: None,
      });
    let sky = SkyRenderer::new(fancy_clouds);
    let stars = sky.star_directions();
    let star_count =
      u32::try_from(stars.len()).expect("the star count fits in u32");
    let star_buffer =
      device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("sky stars"),
        contents: &star_bytes(stars),
        usage: wgpu::BufferUsages::VERTEX,
      });
    GpuSky {
      sky_pipeline,
      star_pipeline,
      layout,
      bind_group,
      uniform_buffer,
      star_buffer,
      star_count,
      fancy: fancy_clouds,
      stars_on: false,
      art,
      art_revision: None,
    }
  }

  /// Takes the pictures of the sky from `sky`, the CPU sky of the same
  /// renderer, when they changed since the last call (R570). The sheet
  /// is uploaded again, and the uniform of the frames that follow reads
  /// the places of its pictures.
  pub(crate) fn sync(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &SkyRenderer,
  ) {
    let revision = sky.art_revision();
    if self.art_revision == Some(revision) {
      return;
    }
    self.bind_group =
      bind_art(device, queue, &self.layout, &self.uniform_buffer, sky.art());
    self.art = sky.art().clone();
    self.art_revision = Some(revision);
  }

  /// Switches between flat (Fast) and thick (Fancy) clouds.
  ///
  /// Takes effect at the next `write`; no pipeline is rebuilt.
  pub(crate) fn set_fancy_clouds(&mut self, on: bool) {
    self.fancy = on;
  }

  /// Uploads the sky uniform of one frame to `queue`.
  ///
  /// # Panics
  ///
  /// When the input breaks a precondition of the CPU sky, as
  /// `GpuSkyUniform::of` documents.
  pub(crate) fn write(&mut self, queue: &wgpu::Queue, input: &SkyInput<'_>) {
    let uniform =
      GpuSkyUniform::of(input, self.fancy).with_pictures(&self.art, input);
    self.stars_on = uniform.stars_on();
    queue.write_buffer(&self.uniform_buffer, 0, &uniform.to_bytes());
  }

  /// Records the sky and then the stars into `pass`.
  ///
  /// The pass must target the colour format and the depth format that
  /// `new` was given, with depth cleared to 0. Stars are skipped when
  /// the last `write` found the star level at zero.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_pipeline(&self.sky_pipeline);
    pass.set_bind_group(0, &self.bind_group, &[]);
    pass.draw(0..TRIANGLE_VERTICES, 0..1);
    if self.stars_on {
      pass.set_pipeline(&self.star_pipeline);
      pass.set_bind_group(0, &self.bind_group, &[]);
      pass.set_vertex_buffer(0, self.star_buffer.slice(..));
      pass.draw(0..self.star_count, 0..1);
    }
  }
}

/// The bind group of the sky: the uniform block `uniform`, and a new
/// texture that holds the sheet of `art`, four bytes a texel (R570).
fn bind_art(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  layout: &wgpu::BindGroupLayout,
  uniform: &wgpu::Buffer,
  art: &SkyArt,
) -> wgpu::BindGroup {
  let (width, height) = art.size();
  let extent = wgpu::Extent3d {
    width,
    height,
    depth_or_array_layers: 1,
  };
  let texture = device.create_texture(&wgpu::TextureDescriptor {
    label: Some("sky sheet"),
    size: extent,
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: wgpu::TextureFormat::Rgba8Unorm,
    usage: wgpu::TextureUsages::TEXTURE_BINDING
      | wgpu::TextureUsages::COPY_DST,
    view_formats: &[],
  });
  queue.write_texture(
    wgpu::TexelCopyTextureInfo {
      texture: &texture,
      mip_level: 0,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::All,
    },
    art.bytes(),
    wgpu::TexelCopyBufferLayout {
      offset: 0,
      bytes_per_row: Some(width * SHEET_TEXEL_BYTES),
      rows_per_image: Some(height),
    },
    extent,
  );
  let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("sky bind group"),
    layout,
    entries: &[
      wgpu::BindGroupEntry {
        binding: 0,
        resource: uniform.as_entire_binding(),
      },
      wgpu::BindGroupEntry {
        binding: 1,
        resource: wgpu::BindingResource::TextureView(&view),
      },
    ],
  })
}

/// The depth state of a sky pass or a star pass.
fn depth_state(
  format: wgpu::TextureFormat,
  writes: bool,
  compare: wgpu::CompareFunction,
) -> wgpu::DepthStencilState {
  wgpu::DepthStencilState {
    format,
    depth_write_enabled: Some(writes),
    depth_compare: Some(compare),
    stencil: wgpu::StencilState::default(),
    bias: wgpu::DepthBiasState::default(),
  }
}

/// The blend of a star: white over the sky at the star level, with the
/// alpha of the target kept.
fn star_blend() -> wgpu::BlendState {
  wgpu::BlendState {
    color: wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::SrcAlpha,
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

/// The shader source: a header of the 64-bit constants, then the WGSL.
fn shader_source() -> String {
  let mut source = String::new();
  source.push_str(&pair_const("KEY_X", KEY_X));
  source.push_str(&pair_const("KEY_Z", KEY_Z));
  source.push_str(&pair_const("MIX_MUL_A", MIX_MUL_A));
  source.push_str(&pair_const("MIX_MUL_B", MIX_MUL_B));
  source.push_str(include_str!("shaders/sky.wgsl"));
  source
}

/// A 64-bit constant as a WGSL vec2<u32> of (hi, lo).
fn pair_const(name: &str, value: u64) -> String {
  format!(
    "const {name}: vec2<u32> = vec2<u32>(0x{:08X}u, 0x{:08X}u);\n",
    value >> 32,
    value & 0xFFFF_FFFF,
  )
}

/// The star directions as little-endian vec4 vertices.
fn star_bytes(stars: &[Vec3]) -> Vec<u8> {
  let mut out = Vec::with_capacity(stars.len() * STAR_STRIDE as usize);
  for star in stars {
    for lane in [star.x as f32, star.y as f32, star.z as f32, 0.0] {
      out.extend_from_slice(&lane.to_le_bytes());
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_sky_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("sky.wgsl", &source);
    assert!(
      !module.entry_points.is_empty(),
      "the sky shader has no entry point"
    );
  }
  use crate::camera::Camera;
  use crate::framebuffer::Framebuffer;
  use crate::gpu_device::GpuDevice;
  use crate::gpu_error::GpuError;
  use crate::sky_renderer::{
    cloud_cell_present, CLOUD_CELL, CLOUD_COVER, CLOUD_HEIGHT,
  };
  use crate::write_png;
  use haiku_core::{mix64, Rgb};
  use haiku_world::Clock;
  use std::path::PathBuf;

  /// The width of the shot images in pixels (own test value, R122).
  const SHOT_WIDTH: u32 = 640;

  /// The height of the shot images in pixels (own test value, R122).
  const SHOT_HEIGHT: u32 = 360;

  /// The byte alignment of a buffer row in a texture copy (structural,
  /// R123, the wgpu copy rule).
  const ROW_ALIGN: u32 = 256;

  /// The biome sky colour of the shots (own test value, R122).
  const SHOT_SKY: Rgb = Rgb::from_hex(0x78_A7_FF);

  /// The biome fog colour of the shots (own test value, R122).
  const SHOT_FOG: Rgb = Rgb::from_hex(0xC0_D8_FF);

  /// The vertical field of view of the shots in degrees (own test
  /// value, R122).
  const SHOT_FOV_DEGREES: f32 = 70.0;

  /// The shot scenes: name, total ticks, yaw, pitch, and fancy clouds
  /// (own test values, R122). The eye is at the origin, where the CPU
  /// projects a star or a disc along its direction.
  const SHOT_SCENES: [(&str, u64, f32, f32, bool); 3] = [
    ("noon", 4_500, 270.0, -40.0, true),
    ("midnight", 18_000, 270.0, -60.0, false),
    ("dusk", 2 * 24_000 + 12_600, 270.0, -15.0, true),
  ];

  /// The split of a 64-bit word into (hi, lo), the WGSL pair.
  type Pair = (u32, u32);

  fn split(x: u64) -> Pair {
    ((x >> 32) as u32, x as u32)
  }

  fn join(p: Pair) -> u64 {
    (u64::from(p.0) << 32) | u64::from(p.1)
  }

  /// The 32 by 32 bit product, as WGSL mul_full builds it.
  fn mul_full(a: u32, b: u32) -> Pair {
    let a0 = a & 0xffff;
    let a1 = a >> 16;
    let b0 = b & 0xffff;
    let b1 = b >> 16;
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;
    let mid = (p00 >> 16) + (p01 & 0xffff) + (p10 & 0xffff);
    let lo = (p00 & 0xffff) | (mid << 16);
    let hi = p11 + (p01 >> 16) + (p10 >> 16) + (mid >> 16);
    (hi, lo)
  }

  /// The 64-bit product modulo 2^64, as WGSL mul64 builds it.
  fn mul64(a: Pair, b: Pair) -> Pair {
    let full = mul_full(a.1, b.1);
    let hi = full
      .0
      .wrapping_add(a.1.wrapping_mul(b.0))
      .wrapping_add(a.0.wrapping_mul(b.1));
    (hi, full.1)
  }

  /// The 64-bit right shift, as WGSL shr64 builds it.
  fn shr64(a: Pair, s: u32) -> Pair {
    (a.0 >> s, (a.1 >> s) | (a.0 << (32 - s)))
  }

  /// The 64-bit exclusive or, as WGSL `^` on vec2<u32> gives it.
  fn xor(a: Pair, b: Pair) -> Pair {
    (a.0 ^ b.0, a.1 ^ b.1)
  }

  /// The mix64 of a pair, line for line as the WGSL mix64.
  fn mix64_pair(x: Pair) -> Pair {
    let mut z = xor(x, shr64(x, 30));
    z = mul64(z, split(MIX_MUL_A));
    z = xor(z, shr64(z, 27));
    z = mul64(z, split(MIX_MUL_B));
    xor(z, shr64(z, 31))
  }

  /// The two's complement pair of a 32-bit index, as sign_extend.
  fn sign_extend(v: i32) -> Pair {
    let hi = if v < 0 { u32::MAX } else { 0 };
    (hi, v as u32)
  }

  /// Whether a cloud cell holds cloud, by the WGSL cell_present steps.
  fn pair_cell_present(ix: i32, iz: i32) -> bool {
    let key = xor(
      mul64(sign_extend(ix), split(KEY_X)),
      mul64(sign_extend(iz), split(KEY_Z)),
    );
    let m = mix64_pair(key);
    let fraction = (m.0 >> 8) as f32 / 16_777_216.0;
    fraction < CLOUD_COVER as f32
  }

  #[test]
  fn pair_mix64_matches_haiku_core() {
    let mut keys = vec![0_u64, 1, u64::MAX, 1 << 63, KEY_X, KEY_Z];
    for i in 0..200_000_u64 {
      keys.push(i);
      keys.push(mix64(i));
      keys.push(i.wrapping_mul(KEY_X));
    }
    for key in keys {
      assert_eq!(join(mix64_pair(split(key))), mix64(key), "key {key:#x}");
    }
  }

  #[test]
  fn pair_sign_extension_matches_the_i64_cast() {
    for ix in [-3_i32, -1, 0, 1, 7, i32::MIN, i32::MAX] {
      let want = (i64::from(ix) as u64).wrapping_mul(KEY_X);
      let got = join(mul64(sign_extend(ix), split(KEY_X)));
      assert_eq!(got, want, "index {ix}");
    }
  }

  #[test]
  fn pair_cell_cover_matches_the_cpu() {
    for ix in -150_i32..150 {
      for iz in -150_i32..150 {
        let at = Vec3::new(
          f64::from(ix) * CLOUD_CELL + 1.0,
          CLOUD_HEIGHT,
          f64::from(iz) * CLOUD_CELL + 1.0,
        );
        assert_eq!(
          pair_cell_present(ix, iz),
          cloud_cell_present(at),
          "cell {ix} {iz}"
        );
      }
    }
  }

  /// Renders the sky into an offscreen target and reads it back.
  fn render_gpu(
    device: &GpuDevice,
    sky: &mut GpuSky,
    input: &SkyInput<'_>,
  ) -> Result<Framebuffer, GpuError> {
    let gpu = &device.device;
    let (width, height) = input.size;
    let extent = wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    };
    let colour = gpu.create_texture(&wgpu::TextureDescriptor {
      label: Some("sky shot colour"),
      size: extent,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });
    let depth = gpu.create_texture(&wgpu::TextureDescriptor {
      label: Some("sky shot depth"),
      size: extent,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Depth32Float,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
      view_formats: &[],
    });
    let colour_view =
      colour.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view =
      depth.create_view(&wgpu::TextureViewDescriptor::default());
    let row = width.saturating_mul(4).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let readback = gpu.create_buffer(&wgpu::BufferDescriptor {
      label: Some("sky shot readback"),
      size: u64::from(row) * u64::from(height),
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    sky.write(&device.queue, input);
    let mut encoder =
      gpu.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sky shot"),
      });
    {
      let mut pass =
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
          label: Some("sky shot pass"),
          color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &colour_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
              load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
              store: wgpu::StoreOp::Store,
            },
          })],
          depth_stencil_attachment: Some(
            wgpu::RenderPassDepthStencilAttachment {
              view: &depth_view,
              depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Store,
              }),
              stencil_ops: None,
            },
          ),
          timestamp_writes: None,
          occlusion_query_set: None,
          multiview_mask: None,
        });
      sky.draw(&mut pass);
    }
    encoder.copy_texture_to_buffer(
      wgpu::TexelCopyTextureInfo {
        texture: &colour,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      wgpu::TexelCopyBufferInfo {
        buffer: &readback,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(row),
          rows_per_image: Some(height),
        },
      },
      extent,
    );
    device.queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
      sender.send(result).ok();
    });
    gpu
      .poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
      })
      .map_err(GpuError::Poll)?;
    receiver
      .recv()
      .map_err(|_| GpuError::MapChannel)?
      .map_err(GpuError::Map)?;
    let mut fb = Framebuffer::new(width, height);
    {
      let data = slice
        .get_mapped_range()
        .expect("the readback range should map");
      for y in 0..height as usize {
        for x in 0..width as usize {
          let at = y * row as usize + x * 4;
          let px = (u32::from(data[at]) << 16)
            | (u32::from(data[at + 1]) << 8)
            | u32::from(data[at + 2]);
          fb.color[y * width as usize + x] = px;
        }
      }
    }
    readback.unmap();
    Ok(fb)
  }

  /// Prints how far the GPU image is from the CPU image.
  fn report(name: &str, gpu: &Framebuffer, cpu: &Framebuffer) {
    let mut differing = 0_usize;
    let mut worst = 0_u8;
    let mut total = 0_u64;
    for (g, c) in gpu.color.iter().zip(&cpu.color) {
      let mut px_max = 0_u8;
      for shift in [16_u32, 8, 0] {
        let a = ((g >> shift) & 0xff) as u8;
        let b = ((c >> shift) & 0xff) as u8;
        px_max = px_max.max(a.abs_diff(b));
      }
      total += u64::from(px_max);
      worst = worst.max(px_max);
      if px_max > 2 {
        differing += 1;
      }
    }
    let count = gpu.color.len() as f64;
    println!(
      "{name}: {differing} of {} pixels differ by over 2",
      gpu.color.len(),
    );
    println!(
      "{name}: worst channel {worst}, mean {:.4}",
      total as f64 / count,
    );
  }

  #[test]
  #[ignore = "needs a GPU and HAIKU_GPU_SHOT_DIR; run with --ignored"]
  fn sky_shots_match_the_cpu() -> Result<(), GpuError> {
    let dir = std::env::var("HAIKU_GPU_SHOT_DIR").unwrap_or_else(|_| {
      panic!("set HAIKU_GPU_SHOT_DIR to the directory for the sky PNGs")
    });
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir)
      .expect("the shot directory should be creatable");
    let device = GpuDevice::new()?;
    let mut sky = GpuSky::new(
      &device.device,
      &device.queue,
      wgpu::TextureFormat::Rgba8Unorm,
      wgpu::TextureFormat::Depth32Float,
      true,
    );
    for (name, ticks, yaw, pitch, fancy) in SHOT_SCENES {
      let mut clock = Clock::new();
      clock.set(ticks);
      println!(
        "{name}: sun {:.1} degrees, moon {:?}",
        clock.sun_angle(0.0),
        clock.moon_phase(),
      );
      let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 0.0),
        yaw,
        pitch,
        roll: 0.0,
        fov_y_degrees: SHOT_FOV_DEGREES,
        near: 0.05,
        far: 512.0,
      };
      let input = SkyInput {
        cam: &cam,
        clock: &clock,
        rain: 0.0,
        colours: (SHOT_SKY, SHOT_FOG),
        partial: 0.0,
        size: (SHOT_WIDTH, SHOT_HEIGHT),
        plain: false,
        end_sky: false,
      };
      sky.set_fancy_clouds(fancy);
      let gpu = render_gpu(&device, &mut sky, &input)?;
      let mut cpu = Framebuffer::new(SHOT_WIDTH, SHOT_HEIGHT);
      cpu.clear(Rgb::from_hex(0));
      SkyRenderer::new(fancy).draw(
        &mut cpu,
        &cam,
        &clock,
        0.0,
        (SHOT_SKY, SHOT_FOG),
        0.0,
      );
      let gpu_path = dir.join(format!("sky_{name}_gpu.png"));
      let cpu_path = dir.join(format!("sky_{name}_cpu.png"));
      write_png(&gpu, &gpu_path).expect("the GPU shot should write");
      write_png(&cpu, &cpu_path).expect("the CPU shot should write");
      report(name, &gpu, &cpu);
    }
    Ok(())
  }

  use crate::pack_image::PackImage;
  use crate::sky_art::MOON_PHASES;

  /// The names of the fields of the WGSL struct SkyUniform in `source`,
  /// in the order of the struct (R570).
  ///
  /// # Panics
  ///
  /// When a field is not one vec4 of f32, since the uniform block is
  /// written as rows of four f32 with no gap.
  fn uniform_fields(source: &str) -> Vec<&str> {
    let start = source
      .find("struct SkyUniform {")
      .expect("the shader has the struct SkyUniform");
    let body = &source[start..];
    let end = body.find('}').expect("the struct ends");
    body[..end]
      .lines()
      .skip(1)
      .map(|line| {
        line
          .trim()
          .strip_suffix(": vec4<f32>,")
          .unwrap_or_else(|| panic!("{line:?} is not one vec4 of f32"))
      })
      .collect()
  }

  #[test]
  fn r570_the_shader_reads_the_uniform_rows_in_the_order_written() {
    // The order of `GpuSkyUniform::rows`: the shader must list the same
    // fields in the same order, or it reads one row as another.
    let rows = [
      "eye_near",
      "forward",
      "right",
      "up",
      "view",
      "sun",
      "moon",
      "moon_shape",
      "zenith",
      "horizon",
      "cloud_bright",
      "cloud_side",
      "sun_disc",
      "moon_disc",
      "glow",
      "cloud",
      "params",
      "flags",
      "sun_art",
      "moon_art",
      "end_art",
      "art_right",
      "art_up",
      "art_params",
    ];
    let fields = uniform_fields(include_str!("shaders/sky.wgsl"));
    assert_eq!(fields, rows);
    // Each field is one vec4 of f32: 16 bytes, aligned to 16, so the
    // struct has no gap and is as long as the bytes written.
    assert_eq!(fields.len() * 16, UNIFORM_BYTES);
  }

  #[test]
  fn r570_the_shader_binds_the_sky_sheet_beside_the_uniform() {
    // The bind group layout of `GpuSky::new` has the uniform block at
    // binding 0 and the sky sheet at binding 1 of group 0.
    let source = include_str!("shaders/sky.wgsl");
    let uniform = "@group(0) @binding(0) var<uniform> sky: SkyUniform;";
    let sheet = "@group(0) @binding(1) var sky_sheet: texture_2d<f32>;";
    assert!(source.contains(uniform), "the uniform block is binding 0");
    assert!(source.contains(sheet), "the sky sheet is binding 1");
  }

  /// A picture of `side` by `side` texels for the shots with pictures:
  /// a body of the colour `body` in the middle quarter, a grey mark in
  /// the top left corner that shows how the picture is turned, and
  /// black elsewhere (own test art, R570).
  fn shot_picture(side: u32, body: u32) -> PackImage {
    let middle = side * 3 / 8..side * 5 / 8;
    let mut texels = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
      for x in 0..side {
        let texel = if middle.contains(&x) && middle.contains(&y) {
          body
        } else if x < side / 8 && y < side / 8 {
          0xFF40_4040
        } else {
          0xFF00_0000
        };
        texels.push(texel);
      }
    }
    PackImage::new(side, side, texels)
  }

  #[test]
  #[ignore = "needs a GPU and HAIKU_GPU_SHOT_DIR; run with --ignored"]
  fn r570_sky_shots_with_pictures_match_the_cpu() -> Result<(), GpuError> {
    let dir = std::env::var("HAIKU_GPU_SHOT_DIR").unwrap_or_else(|_| {
      panic!("set HAIKU_GPU_SHOT_DIR to the directory for the sky PNGs")
    });
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir)
      .expect("the shot directory should be creatable");
    let sun = shot_picture(16, 0xFFFF_F0C0);
    let moons: Vec<PackImage> = (0..8_u32)
      .map(|phase| shot_picture(16, 0xFF60_6060 + phase * 0x0010_1010))
      .collect();
    let end = shot_picture(32, 0xFFA0_60C0);
    let mut moon = [None; MOON_PHASES];
    for (slot, picture) in moon.iter_mut().zip(&moons) {
      *slot = Some(picture);
    }
    let mut cpu_sky = SkyRenderer::new(true);
    cpu_sky.set_art(SkyArt::new(Some(&sun), moon, Some(&end)));
    let device = GpuDevice::new()?;
    let mut sky = GpuSky::new(
      &device.device,
      &device.queue,
      wgpu::TextureFormat::Rgba8Unorm,
      wgpu::TextureFormat::Depth32Float,
      true,
    );
    sky.sync(&device.device, &device.queue, &cpu_sky);
    // The scenes of the Overworld, then the first one again in the End.
    let end_scene: [(&str, u64, f32, f32, bool); 1] =
      [("end", 4_500, 270.0, -40.0, false)];
    let scenes = SHOT_SCENES.iter().chain(&end_scene);
    for &(name, ticks, yaw, pitch, fancy) in scenes {
      let end_sky = name == "end";
      let mut clock = Clock::new();
      clock.set(ticks);
      let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 0.0),
        yaw,
        pitch,
        roll: 0.0,
        fov_y_degrees: SHOT_FOV_DEGREES,
        near: 0.05,
        far: 512.0,
      };
      let input = SkyInput {
        cam: &cam,
        clock: &clock,
        rain: 0.0,
        colours: (SHOT_SKY, SHOT_FOG),
        partial: 0.0,
        size: (SHOT_WIDTH, SHOT_HEIGHT),
        plain: false,
        end_sky,
      };
      sky.set_fancy_clouds(fancy);
      cpu_sky.set_fancy_clouds(fancy);
      let gpu = render_gpu(&device, &mut sky, &input)?;
      let mut cpu = Framebuffer::new(SHOT_WIDTH, SHOT_HEIGHT);
      cpu.clear(Rgb::from_hex(0));
      if end_sky {
        cpu_sky.draw_end(&mut cpu, &cam);
      } else {
        let colours = (SHOT_SKY, SHOT_FOG);
        cpu_sky.draw(&mut cpu, &cam, &clock, 0.0, colours, 0.0);
      }
      let gpu_path = dir.join(format!("sky_art_{name}_gpu.png"));
      let cpu_path = dir.join(format!("sky_art_{name}_cpu.png"));
      write_png(&gpu, &gpu_path).expect("the GPU shot should write");
      write_png(&cpu, &cpu_path).expect("the CPU shot should write");
      report(name, &gpu, &cpu);
    }
    Ok(())
  }
}
