//! GpuSky: the sky drawn on the GPU, with the look of SkyRenderer::draw.
//!
//! Two pipelines share one uniform block. The sky pass draws a
//! full-screen triangle that shades every pixel, and the star pass draws
//! one-pixel points over it, one for each pixel of a star (architecture
//! section 8, R706). Neither writes a depth. The clouds come after the land
//! (`GpuClouds`, R587).
//!
//! Both read the sky sheet too: the pictures of the sun, the moon, and
//! the End sky that a resource pack gives, as `SkyArt` lays them out
//! (R570). The sheet is read texel by texel, with no sampler, as the
//! skin sheet is. And both ask for the twilight (`GpuMood`, R710): the sky
//! lays an evening over that of the day, and few stars are left beside it
//! (R712).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use wgpu::util::DeviceExt;

use crate::gpu_mood::GpuMood;
use crate::gpu_sky_uniform::{GpuSkyUniform, UNIFORM_BYTES};
use crate::sky_art::SkyArt;
use crate::sky_constants::{sky_shader, SkyText};
use crate::sky_input::SkyInput;
use crate::sky_renderer::SkyRenderer;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the sky shader itself (`shader_source`).
const SHADER: &str = include_str!("shaders/sky.wgsl");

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
  /// The one bind group: the uniform block, the sky sheet, and the uniform
  /// of the twilight.
  bind_group: wgpu::BindGroup,
  /// The uniform block, rewritten by each `write`.
  uniform_buffer: wgpu::Buffer,
  /// One vec4 per star direction, in the layout order.
  star_buffer: wgpu::Buffer,
  /// The number of stars in `star_buffer`.
  star_count: u32,
  /// Whether the last `write` left any star visible.
  stars_on: bool,
  /// The pixels on a side of a star (`set_star_side`, R706).
  star_side: u32,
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
  /// `sync` takes the pictures of a pack (R570). `mood` has the uniform of
  /// the twilight (R710).
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    colour_format: wgpu::TextureFormat,
    depth_format: wgpu::TextureFormat,
    mood: &GpuMood,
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
          // The twilight (R710).
          wgpu::BindGroupLayoutEntry {
            binding: 2,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
              ty: wgpu::BufferBindingType::Uniform,
              has_dynamic_offset: false,
              min_binding_size: None,
            },
            count: None,
          },
        ],
      });
    let art = SkyArt::default();
    let uniforms = (&uniform_buffer, mood);
    let bind_group = bind_art(device, queue, &layout, uniforms, &art);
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
    // The stars are the same for either style of the clouds.
    let sky = SkyRenderer::new(true);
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
      stars_on: false,
      star_side: 1,
      art,
      art_revision: None,
    }
  }

  /// Takes the pictures of the sky from `sky`, the CPU sky of the same
  /// renderer, when they changed since the last call (R570). The sheet
  /// is uploaded again, and the uniform of the frames that follow reads
  /// the places of its pictures. `mood` is what `new` was given.
  pub(crate) fn sync(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &SkyRenderer,
    mood: &GpuMood,
  ) {
    let revision = sky.art_revision();
    if self.art_revision == Some(revision) {
      return;
    }
    let uniforms = (&self.uniform_buffer, mood);
    self.bind_group =
      bind_art(device, queue, &self.layout, uniforms, sky.art());
    self.art = sky.art().clone();
    self.art_revision = Some(revision);
  }

  /// Makes the stars of the frames that follow squares of `side` by `side`
  /// pixels, so that they look as large in a finer world (R706). A new sky
  /// has stars of one pixel.
  ///
  /// The next `write` panics for a `side` of 0.
  pub(crate) fn set_star_side(&mut self, side: u32) {
    self.star_side = side;
  }

  /// Uploads the sky uniform of one frame to `queue`. The evening of the
  /// frame is in the `GpuMood` that `new` was given, which has to be written
  /// with `SkyInput::hour` for the same frame.
  ///
  /// # Panics
  ///
  /// When the input breaks a precondition of the CPU sky, as
  /// `GpuSkyUniform::of` documents.
  pub(crate) fn write(&mut self, queue: &wgpu::Queue, input: &SkyInput<'_>) {
    let uniform = GpuSkyUniform::of(input)
      .with_pictures(&self.art, input)
      .with_star_side(self.star_side);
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
      // One instance of all the stars for each pixel of a star (R706).
      pass.draw(0..self.star_count, 0..self.star_side * self.star_side);
    }
  }
}

/// The bind group of the sky: the uniform block, a new texture that holds
/// the sheet of `art`, four bytes a texel (R570), and the uniform of the
/// twilight. `uniforms` is the first and what holds the last (R710).
fn bind_art(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  layout: &wgpu::BindGroupLayout,
  uniforms: (&wgpu::Buffer, &GpuMood),
  art: &SkyArt,
) -> wgpu::BindGroup {
  let (uniform, mood) = uniforms;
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
      wgpu::BindGroupEntry {
        binding: 2,
        resource: mood.twilight(),
      },
    ],
  })
}

/// The shader source: the figures of the look, the twilight, and then the
/// sky itself (R710).
fn shader_source() -> String {
  sky_shader(&[SkyText::Twilight], SHADER)
}

/// The depth state of a sky pass or a star pass, neither of which writes a
/// depth.
fn depth_state(
  format: wgpu::TextureFormat,
  compare: wgpu::CompareFunction,
) -> wgpu::DepthStencilState {
  wgpu::DepthStencilState {
    format,
    depth_write_enabled: Some(false),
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
  use crate::sky_mood::SkyMood;
  use crate::write_png;
  use haiku_core::Rgb;
  use haiku_mobs::EndMood;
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

  /// The shot scenes: name, total ticks, yaw, and pitch (own test values,
  /// R122). The eye is at the origin, where the CPU projects a star or a
  /// disc along its direction.
  const SHOT_SCENES: [(&str, u64, f32, f32); 3] = [
    ("noon", 4_500, 270.0, -40.0),
    ("midnight", 18_000, 270.0, -60.0),
    ("dusk", 2 * 24_000 + 12_600, 270.0, -15.0),
  ];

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
    let mood = GpuMood::new(&device.device, &device.queue);
    let mut sky = GpuSky::new(
      &device.device,
      &device.queue,
      wgpu::TextureFormat::Rgba8Unorm,
      wgpu::TextureFormat::Depth32Float,
      &mood,
    );
    for (name, ticks, yaw, pitch) in SHOT_SCENES {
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
        mood: EndMood::STILL,
        dream: false,
        hour: &SkyMood::PLAIN,
      };
      let gpu = render_gpu(&device, &mut sky, &input)?;
      let mut cpu = Framebuffer::new(SHOT_WIDTH, SHOT_HEIGHT);
      cpu.clear(Rgb::from_hex(0));
      SkyRenderer::new(true).draw(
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
      "sun_disc",
      "moon_disc",
      "glow",
      "params",
      "sun_art",
      "moon_art",
      "end_art",
      "art_right",
      "art_up",
      "art_params",
      "end_tint",
    ];
    let fields = uniform_fields(SHADER);
    assert_eq!(fields, rows);
    // Each field is one vec4 of f32: 16 bytes, aligned to 16, so the
    // struct has no gap and is as long as the bytes written.
    assert_eq!(fields.len() * 16, UNIFORM_BYTES);
  }

  #[test]
  fn r712_the_pattern_of_the_evening_is_that_of_the_processor() {
    // The figures of `STEPS` in sky_renderer.rs, row by row.
    for line in [
      "0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,",
      "3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0",
      "let at = vec2<u32>(pixel) & vec2<u32>(3u);",
      "(steps[at.y * 4u + at.x] + 0.5) / 16.0;",
      "min(floor(shown + vec3<f32>(more)), vec3<f32>(255.0));",
    ] {
      assert!(SHADER.contains(line), "the shader holds: {line}");
    }
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r712_both_ways_draw_the_same_evening() -> Result<(), GpuError> {
    use crate::cloud_sky::rain_sky;
    use crate::sky_hour::SkyHour;
    use haiku_world::SkyLevels;
    let sun = shot_picture(16, 0xFFFF_FFD9);
    let moon = shot_picture(16, 0xFF60_6060);
    let mut cpu_sky = SkyRenderer::new(true);
    let moons = [Some(&moon); MOON_PHASES];
    cpu_sky.set_art(SkyArt::new(Some(&sun), moons, None));
    let device = GpuDevice::new()?;
    let mut mood = GpuMood::new(&device.device, &device.queue);
    let half = SkyLevels {
      rain: 0.5,
      gather: 0.75,
      cover: 0.8,
      ..SkyLevels::CLEAR
    };
    // The low sun, the height of an evening, its last red, a morning, and
    // clouds that have shut half of the sky.
    let scenes = [
      (SkyLevels::CLEAR, 11_800, 90.0),
      (SkyLevels::CLEAR, 12_300, 90.0),
      (SkyLevels::CLEAR, 12_300, 270.0),
      (SkyLevels::CLEAR, 13_400, 60.0),
      (SkyLevels::CLEAR, 23_800, 270.0),
      (half, 12_000, 90.0),
    ];
    // With the pictures and with the built-in discs.
    for bare in [false, true] {
      let art = if bare {
        SkyArt::default()
      } else {
        cpu_sky.art().clone()
      };
      cpu_sky.set_art(art);
      let mut sky = GpuSky::new(
        &device.device,
        &device.queue,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Depth32Float,
        &mood,
      );
      sky.sync(&device.device, &device.queue, &cpu_sky, &mood);
      for (levels, time, yaw) in scenes {
        let mut clock = Clock::new();
        clock.set(4 * 24_000 + time);
        let hour = SkyMood::of(levels, &SkyHour::reference(&clock));
        let grey = |own: Rgb| rain_sky(own, hour.closed, hour.storm);
        let cam = Camera {
          eye: Vec3::new(0.0, 90.0, 0.0),
          yaw,
          pitch: -10.0,
          roll: 0.0,
          fov_y_degrees: SHOT_FOV_DEGREES,
          near: 0.05,
          far: 512.0,
        };
        let input = SkyInput {
          cam: &cam,
          clock: &clock,
          rain: hour.closed,
          colours: (grey(SHOT_SKY), grey(SHOT_FOG)),
          partial: 0.0,
          size: (160, 90),
          plain: false,
          end_sky: false,
          mood: EndMood::STILL,
          dream: false,
          hour: &hour,
        };
        mood.write(&device.queue, &hour);
        let gpu = render_gpu(&device, &mut sky, &input)?;
        let mut cpu = Framebuffer::new(160, 90);
        cpu_sky.draw_hour(&mut cpu, &input);
        report(&format!("tick {time}"), &gpu, &cpu);
        let unlike = gpu.color.iter().zip(&cpu.color).filter(|(g, c)| {
          let apart = |shift: u32| {
            let byte = |px: u32| ((px >> shift) & 0xFF) as u8;
            byte(**g).abs_diff(byte(**c))
          };
          apart(16).max(apart(8)).max(apart(0)) > 2
        });
        // The edge of a body and a star may be a pixel off.
        let wrong = unlike.count();
        assert!(wrong <= 160 * 90 / 50, "{wrong} differ at tick {time}");
      }
    }
    Ok(())
  }

  #[test]
  fn r706_a_star_is_a_square_of_pixels_about_its_place() {
    // An instance is a pixel of the square: its column and its row, from
    // half the square before the place of the star.
    for line in [
      "@builtin(instance_index) part: u32,",
      "let side = u32(sky.params.x);",
      "let back = (sky.params.x - 1.0) * 0.5;",
      "floor((1.0 + x) * 0.5 * w - back) + f32(part % side);",
      "floor((1.0 - y) * 0.5 * h - back) + f32(part / side);",
    ] {
      assert!(SHADER.contains(line), "the shader holds: {line}");
    }
  }

  #[test]
  fn r570_the_shader_binds_the_sky_sheet_beside_the_uniform() {
    // The bind group layout of `GpuSky::new` has the uniform block at
    // binding 0, the sky sheet at binding 1, and the twilight at binding 2
    // of group 0.
    let uniform = "@group(0) @binding(0) var<uniform> sky: SkyUniform;";
    let sheet = "@group(0) @binding(1) var sky_sheet: texture_2d<f32>;";
    assert!(SHADER.contains(uniform), "the uniform block is binding 0");
    assert!(SHADER.contains(sheet), "the sky sheet is binding 1");
    let twilight =
      "@group(0) @binding(2) var<uniform> twilight: Twilight;";
    assert!(SHADER.contains(twilight), "the twilight is binding 2");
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
    let mood = GpuMood::new(&device.device, &device.queue);
    let mut sky = GpuSky::new(
      &device.device,
      &device.queue,
      wgpu::TextureFormat::Rgba8Unorm,
      wgpu::TextureFormat::Depth32Float,
      &mood,
    );
    sky.sync(&device.device, &device.queue, &cpu_sky, &mood);
    // The scenes of the Overworld, then the first one again in the End.
    let end_scene: [(&str, u64, f32, f32); 1] =
      [("end", 4_500, 270.0, -40.0)];
    let scenes = SHOT_SCENES.iter().chain(&end_scene);
    for &(name, ticks, yaw, pitch) in scenes {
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
        mood: EndMood::ANGER,
        dream: false,
        hour: &SkyMood::PLAIN,
      };
      let gpu = render_gpu(&device, &mut sky, &input)?;
      let mut cpu = Framebuffer::new(SHOT_WIDTH, SHOT_HEIGHT);
      cpu.clear(Rgb::from_hex(0));
      if end_sky {
        cpu_sky.draw_end(&mut cpu, &cam, &EndMood::ANGER);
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
