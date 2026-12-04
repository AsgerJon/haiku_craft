//! GpuPresent: the composite pass of a GPU frame, which takes the world's
//! picture to its target, applies the screen effects, and lays the HUD
//! and the screens over it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::gpu_device::GpuDevice;
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_present_uniform::{PresentUniform, PRESENT_BYTES};
use crate::overlay::Overlay;
use crate::screen_effects::{ScreenEffects, CHANNEL_VALUES};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the composite shader.
const SHADER: &str = include_str!("shaders/present.wgsl");

/// The format of the overlay texture: the byte order that `Overlay`
/// keeps, blue, green, red, alpha, so its bytes are uploaded as they are.
const OVERLAY_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

/// The format of the tint table texture: the byte order of
/// `ScreenEffects::tint_texels`, red, green, blue, alpha.
const TINT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The bytes of one texel of the overlay and of the tint table.
const TEXEL_BYTES: u32 = 4;

/// The width of the tint table in texels: one texel per channel value.
const TINT_WIDTH: u32 = CHANNEL_VALUES as u32;

/// The unchanged overlay rows between two changed rows that are still
/// sent with them as one piece (R518). Each piece is one write to the
/// queue, so nearby changes go together. APPROX: our own tunable; the
/// bench gives no value for it.
const ROW_GAP: u32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The composite pass of the GPU frame and what it reads (lag stage 27).
///
/// The pass draws one triangle over its target. For each target pixel it
/// takes the frame texel that `Renderer::present` would take, moves it by
/// the ripple and the wobble of the frame's `ScreenEffects`, reads the
/// world there, sends it through the tint table, and lays the texel of
/// the `Overlay` over it as `Overlay::lay_over` does. A frame with no
/// world shows a background colour under the overlay instead. Every step
/// is in whole numbers, so the picture is the CPU path's, value for
/// value.
///
/// Each target format has its own pipeline, made when the format is
/// first drawn into. The bind group is made for every pass from the
/// views of that frame, so a texture that was made again after a resize
/// never stays bound.
#[derive(Debug)]
pub(crate) struct GpuPresent {
  /// The shader module of the pass.
  module: wgpu::ShaderModule,
  /// The layout of group 0: the uniform, the world, the overlay, the
  /// tint table, and the shifts.
  layout: wgpu::BindGroupLayout,
  /// The pipeline layout built on `layout`.
  pipeline_layout: wgpu::PipelineLayout,
  /// The pipeline of each target format drawn into so far.
  pipelines: Vec<(wgpu::TextureFormat, wgpu::RenderPipeline)>,
  /// The `Present` uniform of the shader.
  uniform: wgpu::Buffer,
  /// The tint table: `TINT_WIDTH` by 1 texels. It is written only for a
  /// frame with a tint, and the pass reads it only then.
  tint: wgpu::Texture,
  /// The view of `tint`.
  tint_view: wgpu::TextureView,
  /// The shifts of the ripple and the wobble, as words. They are written
  /// only for a frame with one of the two, and read only then.
  shifts: GpuGrowBuffer,
  /// The overlay texture and its view, at the size of the frame it was
  /// last written for, or None before the first write.
  overlay: Option<(wgpu::Texture, wgpu::TextureView)>,
  /// The overlay bytes the texture holds, or empty when the texture is
  /// new. A write sends only the rows that differ from them (R518): the
  /// whole overlay is 2 MiB at 960 by 540, and sending it every frame
  /// cost 2.8 ms in the frame bench, while most frames change no HUD
  /// texel at all.
  sent: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuPresent {
  /// The pass on `device`, with no pipeline and no overlay texture yet.
  pub(crate) fn new(device: &wgpu::Device) -> GpuPresent {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("present shader"),
      source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let layout =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("present"),
        entries: &[
          wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: fragment,
            ty: wgpu::BindingType::Buffer {
              ty: wgpu::BufferBindingType::Uniform,
              has_dynamic_offset: false,
              min_binding_size: None,
            },
            count: None,
          },
          texel_entry(1),
          texel_entry(2),
          texel_entry(3),
          wgpu::BindGroupLayoutEntry {
            binding: 4,
            visibility: fragment,
            ty: wgpu::BindingType::Buffer {
              ty: wgpu::BufferBindingType::Storage { read_only: true },
              has_dynamic_offset: false,
              min_binding_size: None,
            },
            count: None,
          },
        ],
      });
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("present layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
      });
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("present uniform"),
      size: PRESENT_BYTES as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let tint = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("tint table"),
      size: wgpu::Extent3d {
        width: TINT_WIDTH,
        height: 1,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: TINT_FORMAT,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    let tint_view =
      tint.create_view(&wgpu::TextureViewDescriptor::default());
    let shifts = GpuGrowBuffer::new(
      device,
      "present shifts",
      wgpu::BufferUsages::STORAGE,
    );
    GpuPresent {
      module,
      layout,
      pipeline_layout,
      pipelines: Vec::new(),
      uniform,
      tint,
      tint_view,
      shifts,
      overlay: None,
      sent: Vec::new(),
    }
  }

  /// Sends the inputs of one composite to the queue of `gpu`: the rows
  /// of `overlay` that changed since the last write, the uniform, and
  /// the tables of `effects` that are in use (the tint table when a tint
  /// changes a value, the shifts when the wobble or the ripple is on).
  ///
  /// `window` is the size of the target in pixels. `background` is the
  /// colour under the overlay when the frame drew no world, or None when
  /// it drew one.
  ///
  /// # Panics
  ///
  /// When `window` has a zero side, or `effects` were made for a frame of
  /// another size than `overlay`.
  pub(crate) fn write(
    &mut self,
    gpu: &GpuDevice,
    overlay: &Overlay,
    effects: &ScreenEffects,
    window: (u32, u32),
    background: Option<Rgb>,
  ) {
    let uniform = uniform_of(overlay, effects, window, background);
    let (device, queue) = (&gpu.device, &gpu.queue);
    queue.write_buffer(&self.uniform, 0, &uniform.to_bytes());
    if uniform.tint {
      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &self.tint,
          mip_level: 0,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        &effects.tint_texels(),
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(TINT_WIDTH * TEXEL_BYTES),
          rows_per_image: Some(1),
        },
        wgpu::Extent3d {
          width: TINT_WIDTH,
          height: 1,
          depth_or_array_layers: 1,
        },
      );
    }
    if uniform.warps != (false, false) {
      let words = effects.shift_words();
      let mut bytes = Vec::with_capacity(words.len() * 4);
      for word in &words {
        bytes.extend_from_slice(&word.to_le_bytes());
      }
      self.shifts.write(device, queue, &bytes);
    }
    let (width, height) = uniform.frame;
    self.ensure_overlay(device, uniform.frame);
    let bytes = overlay.bytes();
    let stride = (width * TEXEL_BYTES) as usize;
    let runs = if self.sent.len() == bytes.len() {
      changed_rows(&self.sent, bytes, stride)
    } else {
      vec![(0, height)]
    };
    let (texture, _) = self
      .overlay
      .as_ref()
      .expect("the overlay texture was just ensured");
    for &(first, count) in &runs {
      let from = first as usize * stride;
      let to = from + count as usize * stride;
      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture,
          mip_level: 0,
          origin: wgpu::Origin3d {
            x: 0,
            y: first,
            z: 0,
          },
          aspect: wgpu::TextureAspect::All,
        },
        &bytes[from..to],
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(width * TEXEL_BYTES),
          rows_per_image: Some(count),
        },
        wgpu::Extent3d {
          width,
          height: count,
          depth_or_array_layers: 1,
        },
      );
    }
    if self.sent.len() == bytes.len() {
      for &(first, count) in &runs {
        let from = first as usize * stride;
        let to = from + count as usize * stride;
        self.sent[from..to].copy_from_slice(&bytes[from..to]);
      }
    } else {
      self.sent.clear();
      self.sent.extend_from_slice(bytes);
    }
  }

  /// Records the composite pass into `encoder`: `world` is the view of
  /// the world's colour at frame size, and `target` the view drawn into
  /// with its format. Call `write` first, for the same frame.
  ///
  /// # Panics
  ///
  /// When `write` has not been called.
  pub(crate) fn draw(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    world: &wgpu::TextureView,
    target: (&wgpu::TextureView, wgpu::TextureFormat),
  ) {
    let (target_view, format) = target;
    self.ensure_pipeline(device, format);
    let (_, overlay_view) = self
      .overlay
      .as_ref()
      .expect("the overlay is written before the composite is drawn");
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("present"),
      layout: &self.layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: self.uniform.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::TextureView(world),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::TextureView(overlay_view),
        },
        wgpu::BindGroupEntry {
          binding: 3,
          resource: wgpu::BindingResource::TextureView(&self.tint_view),
        },
        wgpu::BindGroupEntry {
          binding: 4,
          resource: self.shifts.buffer().as_entire_binding(),
        },
      ],
    });
    let pipeline = self
      .pipelines
      .iter()
      .find(|(held, _)| *held == format)
      .map(|(_, pipeline)| pipeline)
      .expect("the pipeline of the format was just ensured");
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("present"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: target_view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: None,
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
  }

  /// Makes the pipeline for targets of `format`, when there is none yet.
  /// It has no depth, no blend and no vertex buffer: the one triangle is
  /// made from the vertex index.
  fn ensure_pipeline(
    &mut self,
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
  ) {
    if self.pipelines.iter().any(|(held, _)| *held == format) {
      return;
    }
    let targets = [Some(wgpu::ColorTargetState {
      format,
      blend: None,
      write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline =
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("present"),
        layout: Some(&self.pipeline_layout),
        vertex: wgpu::VertexState {
          module: &self.module,
          entry_point: Some("vs_main"),
          buffers: &[],
          compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
          module: &self.module,
          entry_point: Some("fs_main"),
          targets: &targets,
          compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        multiview_mask: None,
        cache: None,
      });
    self.pipelines.push((format, pipeline));
  }

  /// Makes sure the overlay texture is that of a frame of `size`: it is
  /// made again when the frame size changed, and a new texture holds no
  /// bytes yet, so the next write sends every row.
  fn ensure_overlay(&mut self, device: &wgpu::Device, size: (u32, u32)) {
    let fits = self.overlay.as_ref().is_some_and(|(texture, _)| {
      (texture.width(), texture.height()) == size
    });
    if !fits {
      let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("overlay"),
        size: wgpu::Extent3d {
          width: size.0,
          height: size.1,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OVERLAY_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
          | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
      });
      let view =
        texture.create_view(&wgpu::TextureViewDescriptor::default());
      self.overlay = Some((texture, view));
      self.sent.clear();
    }
  }
}

/// The rows in which `now` differs from `sent`, as pieces of (first row,
/// row count), top to bottom. Both slices hold rows of `stride` bytes.
/// Two changed rows with fewer than `ROW_GAP` unchanged rows between
/// them are in one piece, with the rows between them.
///
/// # Panics
///
/// When `stride` is 0, the slices differ in length, or the length is
/// not a whole number of rows.
fn changed_rows(sent: &[u8], now: &[u8], stride: usize) -> Vec<(u32, u32)> {
  assert!(stride > 0, "a row has bytes");
  assert_eq!(sent.len(), now.len(), "both hold the same frame");
  assert_eq!(now.len() % stride, 0, "whole rows");
  let mut runs: Vec<(u32, u32)> = Vec::new();
  let rows = sent.chunks_exact(stride).zip(now.chunks_exact(stride));
  for (row, (old, new)) in rows.enumerate() {
    if old == new {
      continue;
    }
    let row = u32::try_from(row).expect("a frame has fewer rows than 2^32");
    match runs.last_mut() {
      Some((first, count)) if row - (*first + *count) < ROW_GAP => {
        *count = row - *first + 1;
      }
      _ => runs.push((row, 1)),
    }
  }
  runs
}

/// A layout entry at `binding` for a texture whose texels the fragment
/// shader reads one by one with `textureLoad`, never through a sampler.
fn texel_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility: wgpu::ShaderStages::FRAGMENT,
    ty: wgpu::BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Float { filterable: false },
      view_dimension: wgpu::TextureViewDimension::D2,
      multisampled: false,
    },
    count: None,
  }
}

/// The uniform of a composite of `overlay` and `effects` into a target
/// of `window` pixels, over the world or over `background` when the frame
/// drew none.
///
/// # Panics
///
/// When `window` has a zero side, or `effects` were made for a frame of
/// another size than `overlay`.
fn uniform_of(
  overlay: &Overlay,
  effects: &ScreenEffects,
  window: (u32, u32),
  background: Option<Rgb>,
) -> PresentUniform {
  assert!(
    window.0 > 0 && window.1 > 0,
    "the target of the composite must not be empty"
  );
  let frame = (overlay.width(), overlay.height());
  assert!(
    effects.size() == frame,
    "the effects of a {} by {} frame do not fit an overlay of {} by {}",
    effects.size().0,
    effects.size().1,
    frame.0,
    frame.1
  );
  PresentUniform {
    frame,
    window,
    warps: effects.warps(),
    tint: effects.tints(),
    background,
  }
}

/// The picture that the composite pass makes on a target of `window`
/// pixels, worked out on the CPU: the model of present.wgsl that the
/// tests hold against the CPU path. `world` is the world's picture as
/// `0x00RRGGBB`, at the size of `overlay`.
///
/// The model is given what `GpuPresent::write` sends, in the same bytes:
/// the uniform, the overlay, the tint texels, and the shift words.
///
/// # Panics
///
/// As for `uniform_of`, and when `world` does not have the size of
/// `overlay`.
#[cfg(test)]
pub(crate) fn composed_model(
  world: &[u32],
  overlay: &Overlay,
  effects: &ScreenEffects,
  window: (u32, u32),
  background: Option<Rgb>,
) -> Vec<u32> {
  let uniform = uniform_of(overlay, effects, window, background).to_bytes();
  let texels = overlay.width() as usize * overlay.height() as usize;
  assert!(
    world.len() == texels,
    "the world holds {} texels, not the {texels} of the overlay",
    world.len()
  );
  let world = world_bytes(world);
  let tint = effects.tint_texels();
  let shift = effects.shift_words();
  let textures = (world.as_slice(), overlay.bytes(), tint.as_slice());
  let mut out = Vec::with_capacity(window.0 as usize * window.1 as usize);
  for y in 0..window.1 {
    for x in 0..window.0 {
      out.push(model_fragment(&uniform, textures, &shift, (x, y)));
    }
  }
  out
}

/// The world's picture `world` (`0x00RRGGBB`) as the bytes of its
/// `Rgba8Unorm` texture: red, green, blue, and an alpha of 255.
#[cfg(test)]
fn world_bytes(world: &[u32]) -> Vec<u8> {
  world
    .iter()
    .flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8, u8::MAX])
    .collect()
}

/// The colour (`0x00RRGGBB`) that `fs_main` of present.wgsl gives the
/// target pixel `at`, in the shader's own whole-number steps and in its
/// order. `uniform` holds the bytes of `Present`, `textures` the bytes of
/// the world, the overlay and the tint table, and `shift` the shift
/// words.
#[cfg(test)]
fn model_fragment(
  uniform: &[u8; PRESENT_BYTES],
  textures: (&[u8], &[u8], &[u8]),
  shift: &[i32],
  at: (u32, u32),
) -> u32 {
  let (world, overlay, tint) = textures;
  let (words, _) = uniform.as_chunks::<4>();
  let word = |index: usize| u32::from_le_bytes(words[index]);
  let frame = (word(0), word(1));
  let window = (word(2), word(3));
  let flags = [word(4), word(5), word(6), word(7)];
  let background = [word(8), word(9), word(10), word(11)];
  // textureLoad, as the four bytes of the texel at (x, y).
  let load = |bytes: &[u8], x: i32, y: i32, width: u32| -> [u32; 4] {
    let first = (y as usize * width as usize + x as usize) * 4;
    [0, 1, 2, 3].map(|k| u32::from(bytes[first + k]))
  };
  // let src = out_px * present.frame / present.window;
  let src = (at.0 * frame.0 / window.0, at.1 * frame.1 / window.1);
  let size = (frame.0 as i32, frame.1 as i32);
  let mut p = (src.0 as i32, src.1 as i32);
  if flags[1] != 0 {
    let sx = (p.0 + shift[p.1 as usize]).clamp(0, size.0 - 1);
    let sy = (p.1 + shift[(size.1 + p.0) as usize]).clamp(0, size.1 - 1);
    p = (sx, sy);
  }
  if flags[0] != 0 {
    let moved = p.0 + shift[(size.1 + size.0 + p.1) as usize];
    p.0 = moved.clamp(0, size.0 - 1);
  }
  let mut seen = background;
  if flags[3] != 0 {
    seen = load(world, p.0, p.1, frame.0);
  }
  let mut tinted = [seen[0], seen[1], seen[2]];
  if flags[2] != 0 {
    tinted = [0, 1, 2].map(|k| load(tint, seen[k] as i32, 0, TINT_WIDTH)[k]);
  }
  // The overlay is a Bgra8Unorm texture: its bytes are blue, green, red,
  // alpha, and the shader reads them as red, green, blue, alpha.
  let [blue, green, red, alpha] =
    load(overlay, src.0 as i32, src.1 as i32, frame.0);
  let over = [red, green, blue];
  let keep = 255 - alpha;
  let laid =
    [0, 1, 2].map(|k| (over[k] * 255 + tinted[k] * keep + 127) / 255);
  assert!(
    laid.iter().all(|&channel| channel <= 255),
    "the overlay texel {over:?} with alpha {alpha} is not premultiplied"
  );
  (laid[0] << 16) | (laid[1] << 8) | laid[2]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::framebuffer::Framebuffer;
  use crate::gpu_error::GpuError;
  use crate::gpu_shot::{GpuShot, SHOT_FORMAT};
  use crate::renderer::nearest_source;

  /// The frame size of the tests, in texels. Own value.
  const FRAME: (u32, u32) = (64, 48);

  /// The targets larger than the frame that the tests compose into: twice
  /// the frame, and two sizes that are no whole multiple of it. Own
  /// values.
  const UPSCALES: [(u32, u32); 3] = [(128, 96), (100, 75), (97, 61)];

  /// The background of the tests' frame with no world. Own value.
  const BACKGROUND: Rgb = Rgb::from_hex(0x33_66_FF);

  /// The formats of the targets the GPU test composes into: that of the
  /// shot every screenshot is read from, and the byte order a window's
  /// surface most often has (lag stage 27, the present to the window).
  const TARGET_FORMATS: [wgpu::TextureFormat; 2] =
    [SHOT_FORMAT, wgpu::TextureFormat::Bgra8Unorm];

  /// A world picture of `FRAME` whose texels all differ.
  fn numbered() -> Vec<u32> {
    (0..FRAME.0 * FRAME.1)
      .map(|i| i.wrapping_mul(2_654_435_761) & 0x00FF_FFFF)
      .collect()
  }

  /// An overlay of `FRAME` with every kind of texel, in columns: empty,
  /// opaque, one translucent colour, and two translucent colours laid
  /// over each other. The colours and the alphas change from texel to
  /// texel.
  fn painted() -> Overlay {
    let mut overlay = Overlay::new(FRAME.0, FRAME.1);
    for index in 0..FRAME.0 * FRAME.1 {
      // Another multiplier than `numbered` uses, so that no texel of the
      // overlay has the colour of the world under it.
      let colour = index.wrapping_mul(0x85EB_CA6B) & 0x00FF_FFFF;
      let alpha = (index * 7) % 256;
      let at = index as usize;
      match index % 4 {
        0 => {}
        1 => overlay.put(at, colour),
        2 => overlay.blend(at, (alpha << 24) | colour),
        _ => {
          overlay.blend(at, 0x8000_0000 | colour);
          overlay.blend(at, (alpha << 24) | (colour ^ 0x00FF_FFFF));
        }
      }
    }
    overlay
  }

  /// The effects the tests compose under, each with its name: none, a
  /// chain of tints, the wobble, the ripple, and all of them together.
  fn effect_cases() -> Vec<(&'static str, ScreenEffects)> {
    let ice = Rgb::from_hex(0xA0_C8_FF);
    let black = Rgb::from_hex(0x00_00_00);
    let violet = Rgb::from_hex(0x8E_3C_FF);
    let tints = [(ice, 0.45), (black, 0.5), (violet, 0.25)];
    let build = ScreenEffects::build;
    vec![
      ("no effect", ScreenEffects::none(FRAME)),
      ("the tints", build(&tints, (None, None), 0.0, FRAME)),
      ("the wobble", build(&[], (Some(12.0), None), 2.75, FRAME)),
      ("the ripple", build(&[], (None, Some(10.0)), 1.5, FRAME)),
      (
        "every effect",
        build(&tints, (Some(12.0), Some(10.0)), 3.25, FRAME),
      ),
    ]
  }

  /// The picture of the CPU path in a window of `window` pixels: the
  /// effects applied to the frame `world`, the overlay laid over it, and
  /// the frame scaled with the map of `Renderer::present`.
  fn reference(
    world: &[u32],
    overlay: &Overlay,
    effects: &ScreenEffects,
    window: (u32, u32),
  ) -> Vec<u32> {
    let mut frame = Framebuffer::new(FRAME.0, FRAME.1);
    frame.color.copy_from_slice(world);
    effects.apply(&mut frame);
    overlay.lay_over(&mut frame);
    let (w, h) = (window.0 as usize, window.1 as usize);
    let (fw, fh) = (FRAME.0 as usize, FRAME.1 as usize);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
      let row = nearest_source(y, h, fh) * fw;
      for x in 0..w {
        out.push(frame.color[row + nearest_source(x, w, fw)]);
      }
    }
    out
  }

  /// The number of texels in which `got` and `want` differ.
  fn differing(got: &[u32], want: &[u32]) -> usize {
    assert_eq!(got.len(), want.len(), "the pictures differ in size");
    got.iter().zip(want).filter(|(a, b)| a != b).count()
  }

  #[test]
  fn the_present_shader_parses_and_is_valid() {
    let module = crate::gpu_pipeline::validated_wgsl("present.wgsl", SHADER);
    let names: Vec<&str> = module
      .entry_points
      .iter()
      .map(|e| e.name.as_str())
      .collect();
    assert_eq!(names, vec!["vs_main", "fs_main"]);
  }

  #[test]
  fn the_uniform_of_the_shader_has_the_layout_of_the_bytes() {
    use wgpu::naga::TypeInner;
    let module = crate::gpu_pipeline::validated_wgsl("present.wgsl", SHADER);
    let (_, present) = module
      .types
      .iter()
      .find(|(_, ty)| ty.name.as_deref() == Some("Present"))
      .expect("the shader declares the Present struct");
    let TypeInner::Struct { members, span } = &present.inner else {
      panic!("Present is not a struct: {:?}", present.inner);
    };
    assert_eq!(*span as usize, PRESENT_BYTES);
    let fields: Vec<(Option<&str>, u32)> = members
      .iter()
      .map(|member| (member.name.as_deref(), member.offset))
      .collect();
    let expected = vec![
      (Some("frame"), 0),
      (Some("window"), 8),
      (Some("flags"), 16),
      (Some("background"), 32),
    ];
    assert_eq!(fields, expected);
  }

  #[test]
  fn the_shader_takes_the_frame_texel_as_present_does() {
    // Renderer::present reads `out * frame / window`, rounded down
    // (nearest_source). The shader uses the same whole-number map.
    assert!(
      SHADER.contains("let src = out_px * present.frame / present.window;")
    );
    assert!(SHADER.contains("let out_px = vec2<u32>(at.xy);"));
  }

  #[test]
  fn the_shader_lays_the_overlay_as_lay_over_does() {
    // Overlay::lay_over: (c * 255 + w * (255 - k) + 127) / 255.
    let sum = "let sum = over.rgb * 255u + tinted * (255u - over.a) + \
               vec3<u32>(127u);";
    assert!(SHADER.contains(sum));
    assert!(SHADER.contains("let laid = sum / 255u;"));
  }

  /// A frame of `rows` rows of 4 bytes, all zero but the rows listed.
  fn rows_frame(rows: usize, changed: &[usize]) -> Vec<u8> {
    let mut bytes = vec![0_u8; rows * 4];
    for &row in changed {
      bytes[row * 4 + 1] = 9;
    }
    bytes
  }

  #[test]
  fn r518_an_unchanged_overlay_sends_no_row() {
    let frame = rows_frame(40, &[3, 17]);
    assert!(changed_rows(&frame, &frame, 4).is_empty());
  }

  #[test]
  fn r518_changed_rows_go_in_pieces_and_near_ones_together() {
    let sent = rows_frame(40, &[]);
    // Rows 2 and 3 touch; row 9 is 5 unchanged rows on (under the gap
    // of 8), so it joins them; row 30 is far, and row 39 is the last.
    let now = rows_frame(40, &[2, 3, 9, 30, 39]);
    assert_eq!(changed_rows(&sent, &now, 4), vec![(2, 8), (30, 1), (39, 1)]);
    // A change back to the sent bytes is a change as well.
    assert_eq!(changed_rows(&now, &sent, 4), vec![(2, 8), (30, 1), (39, 1)]);
    // The gap counts unchanged rows: 7 between rows 0 and 8 join, 8
    // between rows 0 and 9 do not.
    let near = rows_frame(40, &[0, 8]);
    assert_eq!(changed_rows(&sent, &near, 4), vec![(0, 9)]);
    let far = rows_frame(40, &[0, 9]);
    assert_eq!(changed_rows(&sent, &far, 4), vec![(0, 1), (9, 1)]);
  }

  #[test]
  fn r518_the_pieces_hold_every_changed_row_and_stay_in_the_frame() {
    // Every third row changes: all pieces together cover each changed
    // row, never overlap, and end inside the frame.
    let sent = rows_frame(50, &[]);
    let changed: Vec<usize> = (0..50).step_by(3).collect();
    let now = rows_frame(50, &changed);
    let runs = changed_rows(&sent, &now, 4);
    let mut covered = [false; 50];
    let mut end = 0;
    for (first, count) in runs {
      assert!(first >= end, "the pieces do not overlap");
      end = first + count;
      assert!(end <= 50, "a piece ends inside the frame");
      for row in first..end {
        covered[row as usize] = true;
      }
    }
    for row in changed {
      assert!(covered[row], "row {row} is sent");
    }
  }

  #[test]
  fn the_shader_reads_the_tables_as_the_model_does() {
    // The model is tied to the shader by its text: the shift words, the
    // rounding to bytes, the tint picks, and the background branch.
    for line in [
      "let sx = clamp(p.x + shift[p.y], 0, size.x - 1);",
      "let sy = clamp(p.y + shift[size.y + p.x], 0, size.y - 1);",
      "p.x = clamp(p.x + shift[size.y + size.x + p.y], 0, size.x - 1);",
      "return vec4<u32>(c * 255.0 + vec4<f32>(0.5));",
      "bytes(textureLoad(tint, vec2<i32>(i32(seen.r), 0), 0)).r;",
      "bytes(textureLoad(tint, vec2<i32>(i32(seen.g), 0), 0)).g;",
      "bytes(textureLoad(tint, vec2<i32>(i32(seen.b), 0), 0)).b;",
      "var seen = present.background;",
      "if (present.flags.w != 0u) {",
      "seen = bytes(textureLoad(world, p, 0));",
      "let over = bytes(textureLoad(overlay, vec2<i32>(src), 0));",
    ] {
      assert!(SHADER.contains(line), "the shader holds: {line}");
    }
  }

  #[test]
  fn the_shader_keeps_the_order_of_the_cpu_path() {
    // The ripple map, the wobble map, the world read, the tint table,
    // then the overlay, read at the texel the effects did not move.
    let steps = [
      "if (present.flags.y != 0u)",
      "if (present.flags.x != 0u)",
      "textureLoad(world, p, 0)",
      "textureLoad(tint,",
      "textureLoad(overlay, vec2<i32>(src), 0)",
      "let sum =",
    ];
    let places: Vec<usize> = steps
      .iter()
      .map(|&step| {
        SHADER
          .find(step)
          .unwrap_or_else(|| panic!("the shader lacks `{step}`"))
      })
      .collect();
    assert!(places.is_sorted(), "the steps are out of order: {places:?}");
  }

  #[test]
  fn the_test_overlay_holds_every_kind_of_texel() {
    let overlay = painted();
    let alphas: Vec<u32> = (0..(FRAME.0 * FRAME.1) as usize)
      .map(|index| overlay.texel(index) >> 24)
      .collect();
    assert!(alphas.contains(&0), "no empty texel");
    assert!(alphas.contains(&255), "no opaque texel");
    assert!(
      alphas.iter().any(|a| (1..255).contains(a)),
      "no translucent"
    );
  }

  #[test]
  fn the_test_effects_set_each_flag() {
    let flags: Vec<((bool, bool), bool)> = effect_cases()
      .iter()
      .map(|(_, effects)| (effects.warps(), effects.tints()))
      .collect();
    let expected = vec![
      ((false, false), false),
      ((false, false), true),
      ((true, false), false),
      ((false, true), false),
      ((true, true), true),
    ];
    assert_eq!(flags, expected);
  }

  #[test]
  fn the_model_is_the_cpu_path_at_one_to_one() {
    let world = numbered();
    let overlay = painted();
    for (name, effects) in effect_cases() {
      let got = composed_model(&world, &overlay, &effects, FRAME, None);
      let want = reference(&world, &overlay, &effects, FRAME);
      assert_eq!(differing(&got, &want), 0, "{name}");
    }
  }

  #[test]
  fn the_model_is_the_cpu_path_at_an_upscale() {
    let world = numbered();
    let overlay = painted();
    for (name, effects) in effect_cases() {
      for window in UPSCALES {
        let got = composed_model(&world, &overlay, &effects, window, None);
        let want = reference(&world, &overlay, &effects, window);
        assert_eq!(differing(&got, &want), 0, "{name} into {window:?}");
      }
    }
  }

  #[test]
  fn the_effects_change_the_picture_the_model_makes() {
    // The comparison above would pass on effects that do nothing.
    let world = numbered();
    let overlay = painted();
    let plain = ScreenEffects::none(FRAME);
    let base = composed_model(&world, &overlay, &plain, FRAME, None);
    for (name, effects) in effect_cases().into_iter().skip(1) {
      let got = composed_model(&world, &overlay, &effects, FRAME, None);
      assert!(differing(&got, &base) > 0, "{name} changes nothing");
    }
  }

  #[test]
  fn an_empty_overlay_shows_the_world_as_it_is() {
    let world = numbered();
    let overlay = Overlay::new(FRAME.0, FRAME.1);
    let plain = ScreenEffects::none(FRAME);
    let got = composed_model(&world, &overlay, &plain, FRAME, None);
    assert_eq!(differing(&got, &world), 0);
  }

  #[test]
  fn a_frame_with_no_world_shows_its_background_under_the_overlay() {
    // The world's texture holds an older picture here, and none of it
    // may show.
    let stale = numbered();
    let overlay = painted();
    let plain = ScreenEffects::none(FRAME);
    let cleared = vec![BACKGROUND.to_u32(); stale.len()];
    for window in [FRAME, UPSCALES[0], UPSCALES[2]] {
      let got =
        composed_model(&stale, &overlay, &plain, window, Some(BACKGROUND));
      let want = reference(&cleared, &overlay, &plain, window);
      assert_eq!(differing(&got, &want), 0, "into {window:?}");
    }
  }

  #[test]
  #[should_panic(expected = "do not fit an overlay")]
  fn effects_of_another_frame_size_are_refused() {
    let overlay = Overlay::new(8, 8);
    uniform_of(&overlay, &ScreenEffects::none((8, 4)), (8, 8), None);
  }

  #[test]
  #[should_panic(expected = "must not be empty")]
  fn an_empty_target_is_refused() {
    let overlay = Overlay::new(8, 8);
    uniform_of(&overlay, &ScreenEffects::none((8, 8)), (8, 0), None);
  }

  /// A texture of `FRAME` that holds the world picture `world`, as the
  /// world target holds it after the world's passes, and its view.
  fn world_texture(gpu: &GpuDevice, world: &[u32]) -> wgpu::TextureView {
    let extent = wgpu::Extent3d {
      width: FRAME.0,
      height: FRAME.1,
      depth_or_array_layers: 1,
    };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
      label: Some("test world"),
      size: extent,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: crate::gpu_target::COLOUR_FORMAT,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    gpu.queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &texture,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      &world_bytes(world),
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(FRAME.0 * TEXEL_BYTES),
        rows_per_image: Some(FRAME.1),
      },
      extent,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Runs the real composite pass into a shot target of `target`, its
  /// size in pixels and its format, and reads the picture back.
  fn composed_on_the_gpu(
    gpu: &GpuDevice,
    present: &mut GpuPresent,
    world: &wgpu::TextureView,
    inputs: (&Overlay, &ScreenEffects, Option<Rgb>),
    target: ((u32, u32), wgpu::TextureFormat),
  ) -> Result<Vec<u32>, GpuError> {
    let (overlay, effects, background) = inputs;
    let (window, format) = target;
    let shot = GpuShot::new(&gpu.device, window.0, window.1, format);
    present.write(gpu, overlay, effects, window, background);
    let mut encoder =
      gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
          label: Some("test composite"),
        });
    let view = shot.colour_view();
    present.draw(&gpu.device, &mut encoder, world, (&view, format));
    shot.record_readback(&mut encoder);
    gpu.queue.submit([encoder.finish()]);
    let mut out = vec![0_u32; window.0 as usize * window.1 as usize];
    shot.read(&gpu.device, &mut out)?;
    Ok(out)
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn the_gpu_composite_is_the_cpu_path() -> Result<(), GpuError> {
    let gpu = GpuDevice::new()?;
    let mut present = GpuPresent::new(&gpu.device);
    let world = numbered();
    let view = world_texture(&gpu, &world);
    let overlay = painted();
    // Every size in each format: the frame as it is, and the upscales,
    // two of which are no whole multiple of the frame.
    let mut targets = Vec::new();
    for format in TARGET_FORMATS {
      targets.push((FRAME, format));
      targets.extend(UPSCALES.map(|window| (window, format)));
    }
    for (name, effects) in effect_cases() {
      for &target in &targets {
        let inputs = (&overlay, &effects, None);
        let got =
          composed_on_the_gpu(&gpu, &mut present, &view, inputs, target)?;
        let want = reference(&world, &overlay, &effects, target.0);
        let wrong = differing(&got, &want);
        assert_eq!(wrong, 0, "{name} into {target:?}: {wrong} texels");
      }
    }
    // A frame with no world: the background shows, not the texture.
    let plain = ScreenEffects::none(FRAME);
    let cleared = vec![BACKGROUND.to_u32(); world.len()];
    for &target in &targets {
      let inputs = (&overlay, &plain, Some(BACKGROUND));
      let got =
        composed_on_the_gpu(&gpu, &mut present, &view, inputs, target)?;
      let want = reference(&cleared, &overlay, &plain, target.0);
      let wrong = differing(&got, &want);
      assert_eq!(wrong, 0, "no world into {target:?}: {wrong} texels");
    }
    Ok(())
  }
}
