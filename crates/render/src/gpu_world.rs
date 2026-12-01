//! GpuWorld: draws one frame of the world on the GPU and reads the colour
//! back into the CPU framebuffer (architecture section 8).
//!
//! Order of the passes, as on the CPU path: the sky and its stars; the
//! opaque and cutout terrain front to back; the translucent terrain back
//! to front; the entities and the player with fog; the hand without fog;
//! then the hitbox, chunk border, and outline lines.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos, SectionPos, Vec3};

use crate::adapter_report::AdapterReport;
use crate::framebuffer::Framebuffer;
use crate::gpu_atlas::GpuAtlas;
use crate::gpu_device::GpuDevice;
use crate::gpu_draw_uniform::{DrawUniform, DRAW_BYTES, DRAW_STRIDE};
use crate::gpu_error::GpuError;
use crate::gpu_flat::{
  line_bytes, triangle_bytes, GpuFlat, FLAT_VERTEX_BYTES,
};
use crate::gpu_frame::FRAME_BYTES;
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_layouts::{
  GpuLayouts, DRAW_GROUP, FRAME_GROUP, TERRAIN_GROUP,
};
use crate::gpu_light::GpuLight;
use crate::gpu_sections::{GpuLayer, GpuSections, TERRAIN_VERTEX_BYTES};
use crate::gpu_sky::GpuSky;
use crate::gpu_target::{GpuTarget, COLOUR_FORMAT, DEPTH_FORMAT};
use crate::gpu_terrain::GpuTerrain;
use crate::gpu_textured::textured_bytes;
use crate::gpu_world_frame::WorldFrame;
use crate::section_mesh::SectionMesh;
use crate::sky_input::SkyInput;
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The clear colour of the world target, black as on the CPU path.
const CLEAR_COLOUR: wgpu::Color = wgpu::Color {
  r: 0.0,
  g: 0.0,
  b: 0.0,
  a: 1.0,
};

/// The depth a cleared pixel holds: the far end of reversed-Z.
const CLEAR_DEPTH: f32 = 0.0;

/// The bytes of a frame uniform, as a constant for the buffer size.
const FRAME_SIZE: u64 = FRAME_BYTES as u64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The GPU side of the world: device, pipelines, textures, and buffers.
///
/// Built once by `Renderer::use_gpu`. Section meshes are uploaded as they
/// arrive from the mesh threads.
#[derive(Debug)]
pub(crate) struct GpuWorld {
  /// The device, queue, and adapter.
  device: GpuDevice,
  /// The colour and depth textures and the readback buffer, at frame size.
  target: Option<GpuTarget>,
  /// The bind group layouts all world pipelines share.
  layouts: GpuLayouts,
  /// The terrain pipelines and the light map sampler.
  terrain: GpuTerrain,
  /// The flat triangle and line pipelines.
  flat: GpuFlat,
  /// The sky, sun, moon, stars, and clouds.
  sky: GpuSky,
  /// The light map texture, rewritten every frame.
  light: GpuLight,
  /// Group 2 for the terrain: sheet, light map, sampler, and tiles.
  terrain_group: wgpu::BindGroup,
  /// The sheet and its tile table, kept to rewrite animated tiles (R254).
  sheet: GpuAtlas,
  /// The frame uniform buffer.
  frame_buffer: wgpu::Buffer,
  /// Group 0: the frame uniform.
  frame_group: wgpu::BindGroup,
  /// The per-draw slots, read at dynamic offsets.
  draw_slots: GpuGrowBuffer,
  /// Group 1: one draw slot, selected by a dynamic offset.
  draw_group: wgpu::BindGroup,
  /// The vertex buffers of every section layer, by position.
  sections: GpuSections,
  /// The triangle vertices of the entities and the player.
  world_verts: GpuGrowBuffer,
  /// The triangle vertices of the hand.
  hand_verts: GpuGrowBuffer,
  /// The line vertices of the hitboxes, borders, and outline.
  line_verts: GpuGrowBuffer,
  /// The vertices of the textured geometry, in the terrain layout (R156).
  textured_verts: GpuGrowBuffer,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuWorld {
  /// The GPU world on `device`, with the atlas of `atlas` uploaded.
  ///
  /// `fancy` selects the thick clouds of the Fancy setting.
  pub(crate) fn new(
    device: GpuDevice,
    atlas: &TextureAtlas,
    fancy: bool,
  ) -> GpuWorld {
    let layouts = GpuLayouts::new(&device.device);
    let terrain = GpuTerrain::new(&device.device, &layouts);
    let flat = GpuFlat::new(&device.device, &layouts);
    let sky =
      GpuSky::new(&device.device, COLOUR_FORMAT, DEPTH_FORMAT, fancy);
    let gpu_atlas = GpuAtlas::new(&device.device, &device.queue, atlas);
    let light = GpuLight::new(&device.device);
    let terrain_group =
      terrain.texture_group(&device.device, &layouts, &gpu_atlas, &light);
    let frame_buffer =
      device.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("frame uniform"),
        size: FRAME_SIZE,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      });
    let frame_group = bind_frame(&device.device, &layouts, &frame_buffer);
    let draw_slots = GpuGrowBuffer::new(
      &device.device,
      "draw slots",
      wgpu::BufferUsages::UNIFORM,
    );
    let draw_group =
      bind_draw(&device.device, &layouts, draw_slots.buffer());
    let world_verts = GpuGrowBuffer::new(
      &device.device,
      "world vertices",
      wgpu::BufferUsages::VERTEX,
    );
    let hand_verts = GpuGrowBuffer::new(
      &device.device,
      "hand vertices",
      wgpu::BufferUsages::VERTEX,
    );
    let textured_verts = GpuGrowBuffer::new(
      &device.device,
      "textured vertices",
      wgpu::BufferUsages::VERTEX,
    );
    let line_verts = GpuGrowBuffer::new(
      &device.device,
      "line vertices",
      wgpu::BufferUsages::VERTEX,
    );
    GpuWorld {
      device,
      target: None,
      layouts,
      terrain,
      flat,
      sky,
      light,
      terrain_group,
      sheet: gpu_atlas,
      frame_buffer,
      frame_group,
      draw_slots,
      draw_group,
      sections: GpuSections::new(),
      world_verts,
      hand_verts,
      line_verts,
      textured_verts,
    }
  }

  /// The adapter the world is drawn on.
  pub(crate) fn adapter(&self) -> &AdapterReport {
    &self.device.adapter
  }

  /// Switches the clouds between thick and flat from the next frame on.
  pub(crate) fn set_fancy_clouds(&mut self, on: bool) {
    self.sky.set_fancy_clouds(on);
  }

  /// Rewrites the animated tiles `tiles` of `atlas` on the GPU (R254).
  pub(crate) fn write_tiles(
    &mut self,
    atlas: &TextureAtlas,
    tiles: &[TextureId],
  ) {
    self.sheet.write_tiles(&self.device.queue, atlas, tiles);
  }

  /// Uploads the layers of `mesh`, replacing the section's older buffers.
  pub(crate) fn upload_section(&mut self, mesh: &SectionMesh) {
    self
      .sections
      .upload(&self.device.device, &self.device.queue, mesh);
  }

  /// Drops the buffers of every section, when the world changes (R139).
  pub(crate) fn clear_sections(&mut self) {
    self.sections = GpuSections::new();
  }

  /// Drops the buffers of every section of chunk `pos`.
  pub(crate) fn forget_chunk(&mut self, pos: ChunkPos) {
    self.sections.forget_chunk(pos);
  }

  /// Draws `world` and reads the colour into `out` (`0x00RRGGBB`).
  ///
  /// `out` is the CPU framebuffer colour, `frame.size` pixels.
  ///
  /// # Errors
  ///
  /// When the colour cannot be read back from the GPU.
  ///
  /// # Panics
  ///
  /// When `out` does not hold `width` times `height` pixels.
  pub(crate) fn draw(
    &mut self,
    world: &WorldFrame<'_>,
    sky: &SkyInput<'_>,
    out: &mut Framebuffer,
  ) -> Result<(), GpuError> {
    let (w, h) = world.size;
    self.ensure_target(w, h);
    let queue = &self.device.queue;
    let device = &self.device.device;
    queue.write_buffer(&self.frame_buffer, 0, &world.frame.to_bytes());
    self.light.write(queue, world.light);
    self.sky.write(queue, sky);
    let slots = slot_bytes(world);
    if self.draw_slots.write(device, queue, &slots) {
      self.draw_group =
        bind_draw(device, &self.layouts, self.draw_slots.buffer());
    }
    let section_slots = world.sections.len();
    let world_tris = triangle_bytes(world.world, world.eye);
    let hand_tris = triangle_bytes(world.hand, world.eye);
    let line_data = line_bytes(world.lines, world.eye);
    self.world_verts.write(device, queue, &world_tris);
    self.hand_verts.write(device, queue, &hand_tris);
    self.line_verts.write(device, queue, &line_data);
    let textured_data = textured_bytes(world.textured, world.eye);
    self.textured_verts.write(device, queue, &textured_data);
    let flats = [
      (&self.world_verts, world_tris.len(), FlatSource::World),
      (&self.hand_verts, hand_tris.len(), FlatSource::Hand),
      (&self.line_verts, line_data.len(), FlatSource::Lines),
    ];
    let target = self
      .target
      .as_ref()
      .expect("the target exists after ensure");
    let colour = target.colour_view();
    let depth = target.depth_view();
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("world frame"),
      });
    {
      let mut pass =
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
          label: Some("world"),
          color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &colour,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
              load: wgpu::LoadOp::Clear(CLEAR_COLOUR),
              store: wgpu::StoreOp::Store,
            },
          })],
          depth_stencil_attachment: Some(
            wgpu::RenderPassDepthStencilAttachment {
              view: &depth,
              depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(CLEAR_DEPTH),
                store: wgpu::StoreOp::Store,
              }),
              stencil_ops: None,
            },
          ),
          occlusion_query_set: None,
          timestamp_writes: None,
          multiview_mask: None,
        });
      self.sky.draw(&mut pass);
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      pass.set_bind_group(TERRAIN_GROUP, &self.terrain_group, &[]);
      let order = world.sections;
      draw_layers(&mut pass, self, order, Layer::Solid);
      draw_layers(&mut pass, self, order, Layer::Cutout);
      draw_layers(&mut pass, self, order, Layer::Translucent);
      draw_textured_layer(
        &mut pass,
        self,
        textured_data.len(),
        section_slots + 3,
      );
      for (i, &(buffer, bytes, kind)) in flats.iter().enumerate() {
        draw_flat(&mut pass, self, buffer, bytes, kind, section_slots + i);
      }
    }
    target.record_readback(&mut encoder);
    queue.submit([encoder.finish()]);
    target.read(device, out.color.as_mut_slice())
  }

  /// Makes the target match a `width` by `height` frame.
  fn ensure_target(&mut self, width: u32, height: u32) {
    let fits = self
      .target
      .as_ref()
      .is_some_and(|t| t.width() == width && t.height() == height);
    if !fits {
      self.target = Some(GpuTarget::new(&self.device.device, width, height));
    }
  }
}

/// The layer a terrain pass draws.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
  /// Opaque triangles, front to back.
  Solid,
  /// Cutout triangles, front to back.
  Cutout,
  /// Translucent triangles, back to front.
  Translucent,
}

/// The batch a flat draw reads.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FlatSource {
  /// Entities and the player, with fog.
  World,
  /// The hand, without fog.
  Hand,
  /// The overlay lines.
  Lines,
}

/// Binds the frame uniform as group 0.
fn bind_frame(
  device: &wgpu::Device,
  layouts: &GpuLayouts,
  buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("frame"),
    layout: &layouts.frame,
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: buffer.as_entire_binding(),
    }],
  })
}

/// Binds one draw slot as group 1, to be read at a dynamic offset.
fn bind_draw(
  device: &wgpu::Device,
  layouts: &GpuLayouts,
  buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
  let size = wgpu::BufferSize::new(DRAW_BYTES as u64)
    .expect("a draw slot has a non-zero size");
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("draw"),
    layout: &layouts.draw,
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer,
        offset: 0,
        size: Some(size),
      }),
    }],
  })
}

/// The bytes of every draw slot: one per section in order, then the
/// world, hand, and line batches. Each slot sits at a 256-byte stride.
fn slot_bytes(world: &WorldFrame<'_>) -> Vec<u8> {
  let count = world.sections.len() + 4;
  let mut out = vec![0_u8; count * DRAW_STRIDE as usize];
  for (k, &(pos, fade)) in world.sections.iter().enumerate() {
    let origin = section_origin_relative(pos, world.eye);
    let draw = DrawUniform {
      origin,
      fade,
      fog: true,
    };
    place(&mut out, k, &draw);
  }
  let base = world.sections.len();
  let batches = [
    (world.world, true),
    (world.hand, false),
    (world.lines, false),
  ];
  for (i, (_, fog)) in batches.iter().enumerate() {
    let draw = DrawUniform {
      origin: [0.0; 3],
      fade: 1.0,
      fog: *fog,
    };
    place(&mut out, base + i, &draw);
  }
  let textured = DrawUniform {
    origin: [0.0; 3],
    fade: 1.0,
    fog: true,
  };
  place(&mut out, base + 3, &textured);
  out
}

/// Writes one slot's bytes at the start of its 256-byte stride.
fn place(out: &mut [u8], slot: usize, draw: &DrawUniform) {
  let start = slot * DRAW_STRIDE as usize;
  out[start..start + DRAW_BYTES].copy_from_slice(&draw.to_bytes());
}

/// The minimum corner of section `pos` relative to `eye`, in blocks.
fn section_origin_relative(pos: SectionPos, eye: Vec3) -> [f32; 3] {
  let o: BlockPos = pos.min_block();
  let world = Vec3::new(f64::from(o.x), f64::from(o.y), f64::from(o.z));
  let rel = world - eye;
  [rel.x as f32, rel.y as f32, rel.z as f32]
}

/// Draws the textured geometry, which sits over the sections, with the
/// cutout pipeline and the slot at `slot` (R156).
fn draw_textured_layer(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  bytes: usize,
  slot: usize,
) {
  let vertices = (bytes / TERRAIN_VERTEX_BYTES as usize) as u32;
  if vertices == 0 {
    return;
  }
  pass.set_pipeline(gpu.terrain.cutout());
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  pass.set_bind_group(TERRAIN_GROUP, &gpu.terrain_group, &[]);
  let offset = slot as u32 * DRAW_STRIDE as u32;
  pass.set_bind_group(DRAW_GROUP, &gpu.draw_group, &[offset]);
  pass.set_vertex_buffer(0, gpu.textured_verts.buffer().slice(..));
  pass.draw(0..vertices, 0..1);
}

/// Draws one layer of every section in `order`, in the order given, or
/// reversed for the translucent layer.
fn draw_layers(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  order: &[(SectionPos, f32)],
  layer: Layer,
) {
  let pipeline = match layer {
    Layer::Solid => gpu.terrain.opaque(),
    Layer::Cutout => gpu.terrain.cutout(),
    Layer::Translucent => gpu.terrain.translucent(),
  };
  pass.set_pipeline(pipeline);
  let mut slots: Vec<usize> = (0..order.len()).collect();
  if layer == Layer::Translucent {
    slots.reverse();
  }
  for slot in slots {
    let (pos, _) = order[slot];
    let Some(section) = gpu.sections.get(pos) else {
      continue;
    };
    let chosen: Option<&GpuLayer> = match layer {
      Layer::Solid => section.solid.as_ref(),
      Layer::Cutout => section.cutout.as_ref(),
      Layer::Translucent => section.translucent.as_ref(),
    };
    let Some(buffer) = chosen else {
      continue;
    };
    let offset = slot as u32 * DRAW_STRIDE as u32;
    pass.set_bind_group(DRAW_GROUP, &gpu.draw_group, &[offset]);
    pass.set_vertex_buffer(0, buffer.buffer.slice(..));
    pass.draw(0..buffer.vertices, 0..1);
  }
}

/// Draws one flat batch of `bytes` bytes from `buffer`, reading its draw
/// slot. Lines use the line pipeline; triangles use the triangle one.
fn draw_flat(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  buffer: &GpuGrowBuffer,
  bytes: usize,
  kind: FlatSource,
  slot: usize,
) {
  let vertices = (bytes / FLAT_VERTEX_BYTES as usize) as u32;
  if vertices == 0 {
    return;
  }
  let pipeline = match kind {
    FlatSource::Lines => gpu.flat.lines(),
    FlatSource::World | FlatSource::Hand => gpu.flat.triangles(),
  };
  pass.set_pipeline(pipeline);
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  let offset = slot as u32 * DRAW_STRIDE as u32;
  pass.set_bind_group(DRAW_GROUP, &gpu.draw_group, &[offset]);
  pass.set_vertex_buffer(0, buffer.buffer().slice(..));
  pass.draw(0..vertices, 0..1);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn slot_count_follows_the_sections() {
    assert_eq!(DRAW_STRIDE, 256);
  }
}
