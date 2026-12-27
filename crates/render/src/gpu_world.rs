//! GpuWorld: draws one frame of the world on the GPU, lays the HUD and
//! the screens over it there, and shows the composed picture in the
//! window or reads it back into the CPU framebuffer (architecture
//! section 8).
//!
//! Order of the world pass, as on the CPU path: the sky and its stars;
//! the opaque and cutout terrain front to back; the translucent terrain
//! back to front; the entities and the player with fog; the hitbox,
//! chunk border, and outline lines; then the skin faces of the entities
//! and the player with fog (lag stage 16). The skin faces test and write
//! depth, so their place in the order does not show.
//!
//! The first-person hand follows in a pass of its own, which keeps the
//! colour and clears the depth, so that no block between the eye and the
//! hand hides it (R171, lag stage 27): the flat triangles, the held
//! item's textured triangles, and the arm's skin faces, all without fog.
//!
//! The composite pass comes last, when the HUD and the screens have been
//! painted (lag stage 27). It reads the world's colour, applies the
//! screen effects, and lays the overlay over it. `show` runs it into the
//! texture of the window's surface, at the size of the window, and
//! presents that: nothing is read back. `compose_to` runs it into a
//! target of its own that is read back, for a screenshot and for the
//! modes with no window. `compose_offscreen` runs it into a stand-in
//! for the surface and waits for the GPU, for the frame bench.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Instant;

use haiku_core::{BlockPos, ChunkPos, Rgb, SectionPos, Vec3};

use crate::adapter_report::AdapterReport;
use crate::entity_model::EntityModel;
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
use crate::gpu_present::GpuPresent;
use crate::gpu_sections::{GpuLayer, GpuSections, TERRAIN_VERTEX_BYTES};
use crate::gpu_shot::{GpuShot, SHOT_FORMAT};
use crate::gpu_skins::GpuSkins;
use crate::gpu_sky::GpuSky;
use crate::gpu_surface::GpuSurface;
use crate::gpu_target::{GpuTarget, COLOUR_FORMAT, DEPTH_FORMAT};
use crate::gpu_terrain::GpuTerrain;
use crate::gpu_textured::textured_bytes;
use crate::gpu_world_frame::WorldFrame;
use crate::overlay::Overlay;
use crate::render_parts::RenderParts;
use crate::screen_effects::ScreenEffects;
use crate::section_mesh::SectionMesh;
use crate::shown::Shown;
use crate::sky_input::SkyInput;
use crate::sky_renderer::SkyRenderer;
use crate::texture_atlas::TextureAtlas;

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

/// The largest colour channel value, 255, which a clear colour of 1.0
/// stands for.
const BYTE_MAX: f64 = 255.0;

/// The colour format of the offscreen target that stands in for the
/// window's surface in the frame bench. APPROX: our own choice, since no
/// window is there to ask: `Bgra8Unorm` is the format the GPU library
/// documents as offered by every surface, and one of the two that
/// `GpuSurface` shows frames in.
const STAND_IN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The GPU side of the world: device, pipelines, textures, and buffers.
///
/// Built once by `Renderer::use_gpu` or `Renderer::use_window`. Section
/// meshes are uploaded as they arrive from the mesh threads.
#[derive(Debug)]
pub(crate) struct GpuWorld {
  /// The device, queue, and adapter.
  device: GpuDevice,
  /// The colour and depth textures of the world, at frame size, or None
  /// before the first frame.
  target: Option<GpuTarget>,
  /// The colour the world target was cleared to by a frame that drew no
  /// world (`clear_world`), or None when the last frame drew one. The
  /// composite pass shows it under the overlay in place of the world.
  backdrop: Option<Rgb>,
  /// The composite pass, which lays the overlay over the world (lag
  /// stage 27).
  present: GpuPresent,
  /// The target the composite pass draws into and its readback buffer,
  /// at the size last asked for, or None before the first composite
  /// that is read back.
  shot: Option<GpuShot>,
  /// The surface of the window, when the frames are shown in one
  /// (`Renderer::use_window`), or None when every picture is read back.
  surface: Option<GpuSurface>,
  /// The offscreen target that stands in for the window's surface in
  /// the frame bench (`compose_offscreen`), at the size last asked for,
  /// or None before the first such composite.
  stand_in: Option<GpuShot>,
  /// The bind group layouts all world pipelines share.
  layouts: GpuLayouts,
  /// The terrain pipelines and the light map sampler.
  terrain: GpuTerrain,
  /// The flat triangle and line pipelines.
  flat: GpuFlat,
  /// The skin sheet and the pipeline of the skin faces (lag stage 16).
  skins: GpuSkins,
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
  /// `surface` is the surface of the window the frames are shown in, or
  /// None when every picture is read back. `fancy` selects the thick
  /// clouds of the Fancy setting.
  pub(crate) fn new(
    device: GpuDevice,
    surface: Option<GpuSurface>,
    atlas: &TextureAtlas,
    fancy: bool,
  ) -> GpuWorld {
    let layouts = GpuLayouts::new(&device.device);
    let terrain = GpuTerrain::new(&device.device, &layouts);
    let flat = GpuFlat::new(&device.device, &layouts);
    let skins = GpuSkins::new(&device.device, &device.queue, &layouts);
    let sky = GpuSky::new(
      &device.device,
      &device.queue,
      COLOUR_FORMAT,
      DEPTH_FORMAT,
      fancy,
    );
    let gpu_atlas = GpuAtlas::new(&device.device, &device.queue, atlas);
    let light = GpuLight::new(&device.device);
    let present = GpuPresent::new(&device.device);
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
      backdrop: None,
      present,
      shot: None,
      surface,
      stand_in: None,
      layouts,
      terrain,
      flat,
      skins,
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

  /// Rewrites the slots `slots` of the sheet, the top-left texels that
  /// `TextureAtlas::animate` gives, on the GPU (R254, R556).
  pub(crate) fn write_slots(
    &mut self,
    atlas: &TextureAtlas,
    slots: &[(u32, u32)],
  ) {
    self.sheet.write_slots(&self.device.queue, atlas, slots);
  }

  /// Rebuilds the skin sheet from the pictures of `models`, when they
  /// changed since the last call (lag stage 16).
  pub(crate) fn sync_skins(&mut self, models: &EntityModel) {
    self
      .skins
      .sync(&self.device.device, &self.device.queue, models);
  }

  /// Takes the pictures of the sky from `sky`, the CPU sky of the
  /// renderer, when they changed since the last call (R570).
  pub(crate) fn sync_sky(&mut self, sky: &SkyRenderer) {
    self.sky.sync(&self.device.device, &self.device.queue, sky);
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

  /// Tells the window's surface that the window is now `size` (width,
  /// height) pixels. The surface is configured for it when the next
  /// frame is shown. Without a surface nothing follows the window.
  pub(crate) fn resize_window(&mut self, size: (u32, u32)) {
    if let Some(surface) = self.surface.as_mut() {
      surface.resize(size);
    }
  }

  /// Draws `world` into the world target, which the composite pass
  /// reads. Nothing is read back here.
  ///
  /// Returns the draw calls issued for the section layers, the textured
  /// batch, and the flat batches; the sky is not counted (stage 13). The
  /// parts hold the times of the upload and the submit, and the batch
  /// bytes written (lag stage 15).
  ///
  /// # Panics
  ///
  /// When the line batch holds skin faces: the faces of the world and
  /// the hand batch are drawn, so faces elsewhere would vanish.
  pub(crate) fn draw(
    &mut self,
    world: &WorldFrame<'_>,
    sky: &SkyInput<'_>,
  ) -> (u32, RenderParts) {
    let upload_started = Instant::now();
    assert!(
      world.lines.faces().is_empty(),
      "the GPU draws the skin faces of the world and the hand batch only"
    );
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
    // The textured vertices of the world, then those of the hand, in
    // one buffer.
    let mut textured_data = textured_bytes(world.textured, world.eye);
    let world_textured = vertex_count(textured_data.len());
    textured_data
      .extend_from_slice(&textured_bytes(world.hand_textured, world.eye));
    let hand_textured = vertex_count(textured_data.len()) - world_textured;
    self.textured_verts.write(device, queue, &textured_data);
    let skin_batches = (world.world, world.hand);
    let skin_bytes =
      self.skins.write(device, queue, skin_batches, world.eye);
    let batch_bytes = world_tris.len()
      + hand_tris.len()
      + line_data.len()
      + textured_data.len()
      + skin_bytes;
    let upload = upload_started.elapsed();
    let submit_started = Instant::now();
    // The flat batches of the world pass, each with its draw slot.
    let flats = [
      (&self.world_verts, world_tris.len(), FlatSource::World, 0),
      (&self.line_verts, line_data.len(), FlatSource::Lines, 2),
    ];
    let hand_slot = section_slots + 1;
    let target = self
      .target
      .as_ref()
      .expect("the target exists after ensure");
    let colour = target.colour_view();
    let depth = target.depth_view();
    let mut calls: u32 = 0;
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
      calls += draw_layers(&mut pass, self, order, Layer::Solid);
      calls += draw_layers(&mut pass, self, order, Layer::Cutout);
      calls += draw_layers(&mut pass, self, order, Layer::Translucent);
      calls += draw_textured_range(
        &mut pass,
        self,
        (0, world_textured),
        section_slots + 3,
      );
      for &(buffer, bytes, kind, slot) in &flats {
        calls += draw_flat(
          &mut pass,
          self,
          buffer,
          bytes,
          kind,
          section_slots + slot,
        );
      }
      // The skin faces of the entities and the player take the slot of
      // the world batch, and so its fog (lag stage 16).
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      let offset = section_slots as u32 * DRAW_STRIDE as u32;
      pass.set_bind_group(DRAW_GROUP, &self.draw_group, &[offset]);
      calls += self.skins.draw_world(&mut pass);
    }
    let hand_drawn = !hand_tris.is_empty()
      || hand_textured > 0
      || !world.hand.faces().is_empty();
    if hand_drawn {
      // The hand keeps the colour of the world pass and starts from a
      // cleared depth, so that it is drawn over every block (R171).
      let mut pass =
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
          label: Some("hand"),
          color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &colour,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
              load: wgpu::LoadOp::Load,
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
      calls += draw_flat(
        &mut pass,
        self,
        &self.hand_verts,
        hand_tris.len(),
        FlatSource::Hand,
        hand_slot,
      );
      calls += draw_textured_range(
        &mut pass,
        self,
        (world_textured, hand_textured),
        hand_slot,
      );
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      let offset = hand_slot as u32 * DRAW_STRIDE as u32;
      pass.set_bind_group(DRAW_GROUP, &self.draw_group, &[offset]);
      calls += self.skins.draw_hand(&mut pass);
    }
    queue.submit([encoder.finish()]);
    self.backdrop = None;
    let parts = RenderParts {
      upload,
      submit: submit_started.elapsed(),
      batch_bytes: batch_bytes as u64,
      ..RenderParts::default()
    };
    (calls, parts)
  }

  /// Makes the world target a frame of `size` (width, height) pixels in
  /// the plain colour `rgb`, for a frame that draws no world: the title
  /// screen, or a menu before any world.
  ///
  /// The composite pass always has a world layer this way, and it is
  /// never the world of an earlier frame. The pass is also told the
  /// colour, and shows it from its uniform, so the picture does not rest
  /// on how the driver turns a clear colour into bytes.
  ///
  /// # Panics
  ///
  /// When `size` has a zero side.
  pub(crate) fn clear_world(&mut self, size: (u32, u32), rgb: Rgb) {
    self.ensure_target(size.0, size.1);
    let target = self
      .target
      .as_ref()
      .expect("the target exists after ensure");
    let colour = target.colour_view();
    let device = &self.device.device;
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("world clear"),
      });
    // A pass with no draw: its load operation clears the colour.
    let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("world clear"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &colour,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(clear_colour(rgb)),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: None,
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    });
    drop(pass);
    self.device.queue.submit([encoder.finish()]);
    self.backdrop = Some(rgb);
  }

  /// Lays `overlay` over the world target on the GPU, under the screen
  /// effects `effects`, and reads the composed picture into `out`
  /// (`0x00RRGGBB`), at the size of `out` (lag stage 27).
  ///
  /// The overlay bytes are uploaded, with the tint table and the shifts
  /// of `effects` when one is in use. The composite pass then draws into
  /// the shot target, which takes the size of `out`: the frame size
  /// shows the frame as it is, and a larger size scales it up as
  /// `Renderer::present` does. The parts hold the times of the overlay
  /// upload, the composite pass, and the readback.
  ///
  /// # Errors
  ///
  /// When the composed picture cannot be read back from the GPU.
  ///
  /// # Panics
  ///
  /// When no frame was started for the size of `overlay`: the world
  /// target is made by `draw` or `clear_world`, and it must have the
  /// size of the overlay. Also when `out` has a zero side, or `effects`
  /// were made for a frame of another size than `overlay`.
  pub(crate) fn compose_to(
    &mut self,
    overlay: &Overlay,
    effects: &ScreenEffects,
    out: &mut Framebuffer,
  ) -> Result<RenderParts, GpuError> {
    let overlay_started = Instant::now();
    let world = self.world_view((overlay.width(), overlay.height()));
    let size = (out.width, out.height);
    let device = &self.device.device;
    let queue = &self.device.queue;
    self
      .present
      .write(&self.device, overlay, effects, size, self.backdrop);
    let fits = self
      .shot
      .as_ref()
      .is_some_and(|shot| (shot.width(), shot.height()) == size);
    if !fits {
      self.shot = Some(GpuShot::new(device, size.0, size.1, SHOT_FORMAT));
    }
    let shot = self.shot.as_ref().expect("the shot target was just made");
    let overlay_time = overlay_started.elapsed();
    let composite_started = Instant::now();
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("composite"),
      });
    let target = shot.colour_view();
    self
      .present
      .draw(device, &mut encoder, &world, (&target, shot.format()));
    shot.record_readback(&mut encoder);
    queue.submit([encoder.finish()]);
    let composite = composite_started.elapsed();
    let readback_started = Instant::now();
    shot.read(device, out.color.as_mut_slice())?;
    Ok(RenderParts {
      overlay: overlay_time,
      composite,
      readback: readback_started.elapsed(),
      ..RenderParts::default()
    })
  }

  /// Lays `overlay` over the world target on the GPU, under the screen
  /// effects `effects`, into the texture of the window's surface, and
  /// presents it (lag stage 27, the present to the window). The picture
  /// has the size of the window: the composite pass scales the frame up
  /// as `Renderer::present` does. Nothing is read back, and nothing
  /// waits for the GPU beyond the surface's own texture.
  ///
  /// The overlay rows that changed are uploaded only when the surface
  /// gave a texture, so a frame that is not shown costs no upload.
  ///
  /// # Errors
  ///
  /// As for `GpuSurface::show`.
  ///
  /// # Panics
  ///
  /// When the world has no surface (`Renderer::use_window` made none),
  /// and as for `compose_to` when no frame was started for the size of
  /// `overlay` or `effects` were made for another size.
  pub(crate) fn show(
    &mut self,
    overlay: &Overlay,
    effects: &ScreenEffects,
  ) -> Result<Shown, GpuError> {
    let world = self.world_view((overlay.width(), overlay.height()));
    let gpu = &self.device;
    let present = &mut self.present;
    let backdrop = self.backdrop;
    let Some(surface) = self.surface.as_mut() else {
      panic!(
        "there is no window surface to show the frame in: the renderer \
         was not started with use_window()"
      );
    };
    surface.show(gpu, |target, format, size| {
      let upload_started = Instant::now();
      present.write(gpu, overlay, effects, size, backdrop);
      let upload = upload_started.elapsed();
      let mut encoder =
        gpu
          .device
          .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("show"),
          });
      present.draw(&gpu.device, &mut encoder, &world, (target, format));
      gpu.queue.submit([encoder.finish()]);
      upload
    })
  }

  /// Lays `overlay` over the world target on the GPU, under the screen
  /// effects `effects`, into an offscreen target of `window` (width,
  /// height) pixels that stands in for the window's surface, and waits
  /// for the GPU to finish it. Nothing is read back.
  ///
  /// The frame bench times this in place of `show`, which needs a
  /// window: the steps are those of a shown frame, with the wait for
  /// the GPU where a window presents. The parts hold the times of the
  /// overlay upload, the composite pass, and the wait.
  ///
  /// # Errors
  ///
  /// When the device cannot be polled.
  ///
  /// # Panics
  ///
  /// As for `compose_to`, with `window` in the place of the size of
  /// `out`.
  pub(crate) fn compose_offscreen(
    &mut self,
    overlay: &Overlay,
    effects: &ScreenEffects,
    window: (u32, u32),
  ) -> Result<RenderParts, GpuError> {
    let overlay_started = Instant::now();
    let world = self.world_view((overlay.width(), overlay.height()));
    let device = &self.device.device;
    self
      .present
      .write(&self.device, overlay, effects, window, self.backdrop);
    let fits = self
      .stand_in
      .as_ref()
      .is_some_and(|shot| (shot.width(), shot.height()) == window);
    if !fits {
      let shot = GpuShot::new(device, window.0, window.1, STAND_IN_FORMAT);
      self.stand_in = Some(shot);
    }
    let stand_in = self
      .stand_in
      .as_ref()
      .expect("the stand-in target was just made");
    let overlay_time = overlay_started.elapsed();
    let composite_started = Instant::now();
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("stand-in composite"),
      });
    let target = stand_in.colour_view();
    self.present.draw(
      device,
      &mut encoder,
      &world,
      (&target, stand_in.format()),
    );
    self.device.queue.submit([encoder.finish()]);
    let composite = composite_started.elapsed();
    let wait_started = Instant::now();
    device
      .poll(wgpu::PollType::wait_indefinitely())
      .map_err(GpuError::Poll)?;
    Ok(RenderParts {
      overlay: overlay_time,
      composite,
      wait: wait_started.elapsed(),
      ..RenderParts::default()
    })
  }

  /// Reads the picture that `compose_offscreen` last drew into the
  /// stand-in target into `out` (`0x00RRGGBB`), for the test that holds
  /// it against `Renderer::present`.
  ///
  /// # Errors
  ///
  /// When the picture cannot be read back from the GPU.
  ///
  /// # Panics
  ///
  /// When `compose_offscreen` has not run, or `out` does not have the
  /// size of the stand-in target.
  #[cfg(test)]
  pub(crate) fn read_stand_in(
    &self,
    out: &mut [u32],
  ) -> Result<(), GpuError> {
    let stand_in = self
      .stand_in
      .as_ref()
      .expect("compose_offscreen made the stand-in target");
    let device = &self.device.device;
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("stand-in readback"),
      });
    stand_in.record_readback(&mut encoder);
    self.device.queue.submit([encoder.finish()]);
    stand_in.read(device, out)
  }

  /// The view of the world's colour for a composite of an overlay of
  /// `frame` (width, height) texels.
  ///
  /// # Panics
  ///
  /// When no frame was started for that size: the world target is made
  /// by `draw` or `clear_world`, and it must have the size of the
  /// overlay.
  fn world_view(&self, frame: (u32, u32)) -> wgpu::TextureView {
    match self.target.as_ref() {
      Some(target) if (target.width(), target.height()) == frame => {
        target.colour_view()
      }
      Some(target) => panic!(
        "the world target is {} by {} and the overlay {} by {}: draw \
         the world or clear it before the composite",
        target.width(),
        target.height(),
        frame.0,
        frame.1
      ),
      None => panic!(
        "there is no world target: draw the world or clear it before \
         the composite"
      ),
    }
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

/// The clear colour that leaves the bytes of `rgb` in an 8-bit target.
fn clear_colour(rgb: Rgb) -> wgpu::Color {
  wgpu::Color {
    r: f64::from(rgb.r) / BYTE_MAX,
    g: f64::from(rgb.g) / BYTE_MAX,
    b: f64::from(rgb.b) / BYTE_MAX,
    a: 1.0,
  }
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

/// The whole textured vertices in `bytes` bytes of them.
fn vertex_count(bytes: usize) -> u32 {
  u32::try_from(bytes / TERRAIN_VERTEX_BYTES as usize)
    .expect("the textured vertex count fits in a u32")
}

/// Draws `range.1` vertices of the textured geometry from vertex
/// `range.0`, with the cutout pipeline and the slot at `slot` (R156).
/// The world's part sits over the sections, and the hand's part is
/// drawn in the hand pass. Returns the draw calls issued, zero or one.
fn draw_textured_range(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  range: (u32, u32),
  slot: usize,
) -> u32 {
  let (first, vertices) = range;
  if vertices == 0 {
    return 0;
  }
  pass.set_pipeline(gpu.terrain.cutout());
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  pass.set_bind_group(TERRAIN_GROUP, &gpu.terrain_group, &[]);
  let offset = slot as u32 * DRAW_STRIDE as u32;
  pass.set_bind_group(DRAW_GROUP, &gpu.draw_group, &[offset]);
  pass.set_vertex_buffer(0, gpu.textured_verts.buffer().slice(..));
  pass.draw(first..first + vertices, 0..1);
  1
}

/// Draws one layer of every section in `order`, in the order given, or
/// reversed for the translucent layer. Returns the draw calls issued.
fn draw_layers(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  order: &[(SectionPos, f32)],
  layer: Layer,
) -> u32 {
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
  let mut calls: u32 = 0;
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
    calls += 1;
  }
  calls
}

/// Draws one flat batch of `bytes` bytes from `buffer`, reading its draw
/// slot. Lines use the line pipeline; triangles use the triangle one.
/// Returns the draw calls issued, zero or one.
fn draw_flat(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  buffer: &GpuGrowBuffer,
  bytes: usize,
  kind: FlatSource,
  slot: usize,
) -> u32 {
  let vertices = (bytes / FLAT_VERTEX_BYTES as usize) as u32;
  if vertices == 0 {
    return 0;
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
  1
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

  #[test]
  fn a_clear_colour_stands_for_the_bytes_of_its_colour() {
    let colour = clear_colour(Rgb::from_hex(0x00_33_FF));
    assert_eq!(colour.r, 0.0);
    assert_eq!(colour.g, 0.2);
    assert_eq!(colour.b, 1.0);
    assert_eq!(colour.a, 1.0);
    // Every byte comes back from its clear value, rounded to the nearest.
    for value in 0..=255_u8 {
      let grey = Rgb {
        r: value,
        g: value,
        b: value,
      };
      let back = (clear_colour(grey).g * BYTE_MAX).round();
      assert_eq!(back, f64::from(value), "the value {value}");
    }
  }
}
