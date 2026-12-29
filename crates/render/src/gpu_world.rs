//! GpuWorld: draws one frame of the world on the GPU, lays the HUD and
//! the screens over it there, and shows the composed picture in the
//! window or reads it back into the CPU framebuffer (architecture
//! section 8).
//!
//! Order of the world, as on the CPU path (R587): the sky and its stars;
//! the opaque and cutout terrain front to back; the textured batch, the
//! entities and the player, their skin faces (lag stage 16), and what is
//! solid of the dragon (R649), all with fog; the translucent terrain on the
//! far side of the underside of the clouds from the eye, back to front.
//! There the pass ends, and the depth of the land is copied. The next pass
//! lays the clouds and the haze over it by that depth, then draws the
//! translucent terrain on the side of the eye, lays over it what of the
//! dragon is light (R649), adds the lights of her story and the bolts of
//! lightning (R646, R710), draws the drops about the eye (R710), and last
//! the hitbox, chunk border, and outline lines. The falling rain and the
//! rainbow end at the same copy of the depth: from over the clouds they come
//! right before them, from under them after the translucent terrain (R710).
//! Inside a section the translucent faces go from the back to the front too
//! (R684). Behind the menus outside a world there are the sky and the clouds
//! alone (R592). The dream has a second layer of clouds, laid over the same
//! copy of the depth: the layer further from the eye first (R617).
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

use haiku_content::RenderLayer;
use haiku_core::Rgb;

use crate::adapter_report::AdapterReport;
use crate::cloud_map::CloudMap;
use crate::cloud_rays::CloudRays;
use crate::cloud_sky::CLOUD_BASE;
use crate::entity_model::EntityModel;
use crate::framebuffer::Framebuffer;
use crate::glint_art::GlintArt;
use crate::gpu_atlas::GpuAtlas;
use crate::gpu_cloud_table::GpuCloudTable;
use crate::gpu_clouds::GpuClouds;
use crate::gpu_device::GpuDevice;
use crate::gpu_dragon::GpuDragon;
use crate::gpu_draw_uniform::{DrawUniform, DRAW_BYTES, DRAW_STRIDE};
use crate::gpu_drops::GpuDrops;
use crate::gpu_error::GpuError;
use crate::gpu_flat::{
  push_lines, push_triangles, GpuFlat, FLAT_VERTEX_BYTES,
};
use crate::gpu_frame::FRAME_BYTES;
use crate::gpu_glint::GpuGlint;
use crate::gpu_grow_buffer::GpuGrowBuffer;
use crate::gpu_layouts::{
  GpuLayouts, DRAW_GROUP, FRAME_GROUP, GLINT_GROUP, TERRAIN_GROUP,
};
use crate::gpu_light::GpuLight;
use crate::gpu_mood::GpuMood;
use crate::gpu_picture::GpuPicture;
use crate::gpu_pipeline::QUAD_VERTICES;
use crate::gpu_present::GpuPresent;
use crate::gpu_rain::GpuRain;
use crate::gpu_sections::GpuSections;
use crate::gpu_shot::{GpuShot, SHOT_FORMAT};
use crate::gpu_skins::GpuSkins;
use crate::gpu_sky::GpuSky;
use crate::gpu_surface::GpuSurface;
use crate::gpu_target::{
  GpuTarget, CLEAR_DEPTH, COLOUR_FORMAT, DEPTH_FORMAT,
};
use crate::gpu_terrain::GpuTerrain;
use crate::gpu_textured::{push_textured, quad_count};
use crate::gpu_world_frame::WorldFrame;
use crate::mesh_range::MeshRange;
use crate::overlay::Overlay;
use crate::packed_faces::PackedFaces;
use crate::render_parts::RenderParts;
use crate::screen_effects::ScreenEffects;
use crate::shown::Shown;
use crate::sky_input::SkyInput;
use crate::sky_renderer::SkyRenderer;
use crate::texture_atlas::TextureAtlas;
use crate::visible_terrain::VisibleTerrain;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of a frame uniform, as a constant for the buffer size.
const FRAME_SIZE: u64 = FRAME_BYTES as u64;

/// The draw slot of what stands in the world: it takes the fog.
const FOGGED_SLOT: usize = 0;

/// The draw slot of the hand and of the overlay lines, which take none.
const PLAIN_SLOT: usize = 1;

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
/// meshes are uploaded as they arrive from the mesh threads, and stay for
/// as long as the terrain grid holds them.
#[derive(Debug)]
pub(crate) struct GpuWorld {
  /// The device, queue, and adapter.
  device: GpuDevice,
  /// The layouts of the bind groups that more than one pass shares.
  layouts: GpuLayouts,
  /// The colour and depth textures of the world, at frame size, or None
  /// before the first frame.
  target: Option<GpuTarget>,
  /// The colour the world target was cleared to by a frame that drew no
  /// world (`clear_world`), or None when the last frame drew one, or the
  /// sky behind the menus (`draw_sky`). The composite pass shows it under
  /// the overlay in place of the world.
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
  /// The copy of the world of a frame that was to be kept, until it can be
  /// read and is taken, or None (R606).
  picture: Option<GpuPicture>,
  /// The terrain pipelines and the light map sampler.
  terrain: GpuTerrain,
  /// The flat triangle and line pipelines.
  flat: GpuFlat,
  /// The skin sheet and the pipeline of the skin faces (lag stage 16).
  skins: GpuSkins,
  /// The dragon: her mesh, her uniform and her pipelines (R649).
  dragon: GpuDragon,
  /// The shimmer over enchanted items and worn armour (R590).
  glint: GpuGlint,
  /// The sky, sun, moon, and stars.
  sky: GpuSky,
  /// The clouds and the haze, which are drawn after the land (R587).
  clouds: GpuClouds,
  /// The second layer of clouds, which the dream alone has. It is a pass of
  /// its own, since both layers are in one frame and each has its uniform
  /// (R617).
  high_clouds: GpuClouds,
  /// The twilight and the showers of the frame, which every pass of the
  /// world may read (R710).
  mood: GpuMood,
  /// The tables of the map of the clouds, those of the last world or menu
  /// that had clouds (R710).
  table: GpuCloudTable,
  /// The falling rain far away and the rainbow (R710).
  rain: GpuRain,
  /// The drops, the flakes and the splashes about the eye (R710).
  drops: GpuDrops,
  /// The light map texture, rewritten every frame.
  light: GpuLight,
  /// Group 2 for the terrain: sheet, light map, sampler, and tiles.
  terrain_group: wgpu::BindGroup,
  /// The sheet and its tile table, kept to rewrite animated tiles (R254).
  sheet: GpuAtlas,
  /// The frame uniform buffer.
  frame_buffer: wgpu::Buffer,
  /// Group 0: the frame uniform, those of `mood`, and the cells of `table`.
  frame_group: wgpu::BindGroup,
  /// Group 1: one draw slot, selected by a dynamic offset. The slots do
  /// not change, since a section has its place in an instance (R583).
  draw_group: wgpu::BindGroup,
  /// The faces of every section mesh.
  sections: GpuSections,
  /// The triangle vertices of the entities and the player.
  world_verts: GpuGrowBuffer,
  /// The triangle vertices of the hand.
  hand_verts: GpuGrowBuffer,
  /// The line vertices of the hitboxes, borders, and outline.
  line_verts: GpuGrowBuffer,
  /// The triangle vertices of the lights (R646).
  glow_verts: GpuGrowBuffer,
  /// The quads of the textured geometry, one instance each (R156, R648):
  /// those of the world, then those of the hand.
  textured_quads: GpuGrowBuffer,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuWorld {
  /// The GPU world on `device`, with the atlas of `atlas` uploaded.
  ///
  /// `surface` is the surface of the window the frames are shown in, or
  /// None when every picture is read back.
  pub(crate) fn new(
    device: GpuDevice,
    surface: Option<GpuSurface>,
    atlas: &TextureAtlas,
  ) -> GpuWorld {
    let layouts = GpuLayouts::new(&device.device);
    let terrain = GpuTerrain::new(&device.device, &layouts);
    let flat = GpuFlat::new(&device.device, &layouts);
    let skins = GpuSkins::new(&device.device, &device.queue, &layouts);
    let dragon = GpuDragon::new(&device, &layouts);
    let glint = GpuGlint::new(&device.device, &layouts);
    let mood = GpuMood::new(&device.device, &device.queue);
    let table = GpuCloudTable::empty(&device);
    let sky = GpuSky::new(
      &device.device,
      &device.queue,
      COLOUR_FORMAT,
      DEPTH_FORMAT,
      &mood,
    );
    let layer = || GpuClouds::new(&device.device, &layouts, &table, &mood);
    let (clouds, high_clouds) = (layer(), layer());
    let rain = GpuRain::new(&device.device, &layouts);
    let drops = GpuDrops::new(&device.device, &layouts);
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
    let shared = (&mood, &table);
    let frame_group =
      bind_frame(&device.device, &layouts, &frame_buffer, shared);
    let mut draw_slots = GpuGrowBuffer::new(
      &device.device,
      "draw slots",
      wgpu::BufferUsages::UNIFORM,
    );
    draw_slots.write(&device.device, &device.queue, &slot_bytes());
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
    let textured_quads = GpuGrowBuffer::new(
      &device.device,
      "textured quads",
      wgpu::BufferUsages::VERTEX,
    );
    let line_verts = GpuGrowBuffer::new(
      &device.device,
      "line vertices",
      wgpu::BufferUsages::VERTEX,
    );
    let glow_verts = GpuGrowBuffer::new(
      &device.device,
      "glow vertices",
      wgpu::BufferUsages::VERTEX,
    );
    let sections = GpuSections::new(&device.device);
    GpuWorld {
      device,
      layouts,
      target: None,
      backdrop: None,
      present,
      shot: None,
      surface,
      stand_in: None,
      picture: None,
      terrain,
      flat,
      skins,
      dragon,
      glint,
      sky,
      clouds,
      high_clouds,
      mood,
      table,
      rain,
      drops,
      light,
      terrain_group,
      sheet: gpu_atlas,
      frame_buffer,
      frame_group,
      draw_group,
      sections,
      world_verts,
      hand_verts,
      line_verts,
      glow_verts,
      textured_quads,
    }
  }

  /// The adapter the world is drawn on.
  pub(crate) fn adapter(&self) -> &AdapterReport {
    &self.device.adapter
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
    let (device, queue) = (&self.device.device, &self.device.queue);
    self.sky.sync(device, queue, sky, &self.mood);
  }

  /// Takes the tables of `map` and binds them wherever they are read, when
  /// they are those of another world than the ones that are here (R710).
  fn sync_table(&mut self, map: &CloudMap) {
    if self.table.seed() == Some(map.seed()) {
      return;
    }
    self.table = GpuCloudTable::of(&self.device, map);
    let device = &self.device.device;
    let (layouts, table, mood) = (&self.layouts, &self.table, &self.mood);
    self.clouds.bind_map(device, layouts, table, mood);
    self.high_clouds.bind_map(device, layouts, table, mood);
    self.frame_group =
      bind_frame(device, layouts, &self.frame_buffer, (mood, table));
  }

  /// Takes the light of the shimmer from `art`, for the screens and for
  /// what is enchanted in the world. It is called for each resource pack
  /// that is loaded, not for each frame (R590).
  pub(crate) fn set_glint(&mut self, art: &GlintArt) {
    self.present.set_glint(&self.device, art);
    self.glint.set(&self.device, art);
  }

  /// Puts the faces of a section mesh on the GPU, where they stay for as
  /// long as the hold on them that is returned lives. None when there are
  /// none.
  pub(crate) fn upload_section(
    &mut self,
    faces: &PackedFaces,
  ) -> Option<MeshRange> {
    self
      .sections
      .upload(&self.device.device, &self.device.queue, faces)
  }

  /// Tells the window's surface that the window is now `size` (width,
  /// height) pixels. The surface is configured for it when the next
  /// frame is shown. Without a surface nothing follows the window.
  pub(crate) fn resize_window(&mut self, size: (u32, u32)) {
    if let Some(surface) = self.surface.as_mut() {
      surface.resize(size);
    }
  }

  /// Makes the stars squares of `side` by `side` pixels from the next frame
  /// on (`FrameSizes::thickness`, R706).
  pub(crate) fn set_star_side(&mut self, side: u32) {
    self.sky.set_star_side(side);
  }

  /// Has the frames of the window wait for the screen, or not (VSync,
  /// L5769; R586). Without a surface there is nothing to wait for.
  pub(crate) fn set_vsync(&mut self, on: bool) {
    if let Some(surface) = self.surface.as_mut() {
      surface.set_vsync(on);
    }
  }

  /// Draws `world` into the world target, which the composite pass
  /// reads. Nothing is read back here. A frame that is to be kept is
  /// copied for the CPU before its hand is drawn, and `take_picture` gives
  /// the copy out later (R606).
  ///
  /// Returns the draw calls issued for the section layers, the textured
  /// batch, and the flat batches; the sky and the clouds are not counted,
  /// each of which is one triangle over the frame (stage 13). The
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
    // Both layers of the dream lie on one map.
    if let Some(rays) = &world.clouds {
      self.sync_table(rays.map);
    }
    let queue = &self.device.queue;
    let device = &self.device.device;
    queue.write_buffer(&self.frame_buffer, 0, &world.frame.to_bytes());
    self.light.write(queue, world.lights);
    self.mood.write(queue, sky.hour);
    self.sky.write(queue, sky);
    if let Some(rays) = &world.clouds {
      self.clouds.write(queue, rays, sky.cam, world.size);
    }
    if let Some(rays) = &world.high_clouds {
      self.high_clouds.write(queue, rays, sky.cam, world.size);
    }
    if let Some(climate) = world.rain {
      self.rain.write(&self.device, climate);
    }
    if let Some(drops) = &world.drops {
      let layouts = &self.layouts;
      self
        .drops
        .write(&self.device, layouts, drops, sky.cam, world.size);
    }
    let seen = world.terrain;
    self
      .sections
      .write_instances(device, queue, seen, world.eye);
    self.sections.write_orders(queue, seen, world.eye);
    // The bytes of each batch are packed in a list that its buffer keeps, so
    // that a frame allocates none of them anew (R648).
    let eye = world.eye;
    let world_tris = self.world_verts.fill(device, queue, |out| {
      push_triangles(out, world.world, eye);
    });
    let hand_tris = self.hand_verts.fill(device, queue, |out| {
      push_triangles(out, world.hand, eye);
    });
    let line_ends = self.line_verts.fill(device, queue, |out| {
      push_lines(out, world.lines, eye);
    });
    self.glow_verts.write(device, queue, &world.glow);
    // The textured quads of the world, then those of the hand, in one
    // buffer.
    let mut world_textured = 0;
    let textured_bytes = self.textured_quads.fill(device, queue, |out| {
      push_textured(out, world.textured, eye);
      world_textured = quad_count(out.len());
      push_textured(out, world.hand_textured, eye);
    });
    let hand_textured = quad_count(textured_bytes) - world_textured;
    let skin_batches = (world.world, world.hand);
    let skin_bytes = self.skins.write(device, queue, skin_batches, eye);
    let dragon_bytes = world
      .dragon
      .as_ref()
      .map_or(0, |look| self.dragon.write(queue, look));
    let batch_bytes = world_tris
      + hand_tris
      + line_ends
      + world.glow.len()
      + textured_bytes
      + skin_bytes
      + dragon_bytes;
    let upload = upload_started.elapsed();
    let submit_started = Instant::now();
    // The side of the underside of the clouds that the eye is on.
    let high = world.eye.y >= CLOUD_BASE;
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
      let mut pass = target.begin(&mut encoder);
      self.sky.draw(&mut pass);
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      pass.set_bind_group(TERRAIN_GROUP, &self.terrain_group, &[]);
      // The sections read nothing from the slot, but their pipelines
      // share the layout of the textured one, which has it.
      self.set_slot(&mut pass, FOGGED_SLOT);
      for layer in [RenderLayer::Solid, RenderLayer::Cutout] {
        pass.set_pipeline(self.terrain.layer(layer));
        calls += self.sections.draw(&mut pass, seen, layer, None);
      }
      calls += draw_textured_range(
        &mut pass,
        self,
        (0, world_textured),
        FOGGED_SLOT,
      );
      calls += draw_flat(
        &mut pass,
        self,
        &self.world_verts,
        world_tris,
        FlatSource::World,
      );
      // The skin faces of the entities and the player take the slot of
      // the world batch, and so its fog (lag stage 16).
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      self.set_slot(&mut pass, FOGGED_SLOT);
      pass.set_bind_group(GLINT_GROUP, self.glint.armour(), &[]);
      calls += self.skins.draw_world(&mut pass);
      if let Some(look) = &world.dragon {
        calls += self.dragon.draw_solid(&mut pass, &self.frame_group, look);
      }
      calls += draw_translucent(&mut pass, self, seen, !high);
    }
    // The clouds end at the depth of all that is drawn so far, and what is
    // drawn after them is hidden by theirs (R587). Both layers of the dream
    // end at one copy of it (R617), and so does the rain, which falls out of
    // the clouds and is drawn with them alone (R710).
    let layers = self.cloud_layers(world);
    let copy =
      (!layers.is_empty()).then(|| target.copy_depth(&mut encoder));
    let wet = copy.as_ref().filter(|_| world.rain.is_some());
    {
      let mut pass = target.resume(&mut encoder);
      if let Some(copy) = wet.filter(|_| high) {
        self.draw_rain(&mut pass, copy);
      }
      if let Some(copy) = &copy {
        let land = GpuClouds::bind_land(device, &self.layouts, copy);
        for clouds in layers {
          clouds.draw(&mut pass, &land);
        }
      }
      calls += draw_translucent(&mut pass, self, seen, high);
      if let Some(copy) = wet.filter(|_| !high) {
        self.draw_rain(&mut pass, copy);
      }
      // What of her is light lies over the water and the glass before her
      // as over the sky behind her (R649).
      if let Some(look) = &world.dragon {
        calls += self.dragon.draw_light(&mut pass, &self.frame_group, look);
      }
      calls += draw_flat(
        &mut pass,
        self,
        &self.glow_verts,
        world.glow.len(),
        FlatSource::Glow,
      );
      if world.drops.is_some() {
        calls += self.drops.draw(&mut pass, &self.frame_group);
      }
      calls += draw_flat(
        &mut pass,
        self,
        &self.line_verts,
        line_ends,
        FlatSource::Lines,
      );
    }
    let picture = world
      .keep
      .then(|| GpuPicture::record(device, &mut encoder, target));
    let hand_drawn = hand_tris > 0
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
        hand_tris,
        FlatSource::Hand,
      );
      calls += draw_textured_range(
        &mut pass,
        self,
        (world_textured, hand_textured),
        PLAIN_SLOT,
      );
      pass.set_bind_group(FRAME_GROUP, &self.frame_group, &[]);
      self.set_slot(&mut pass, PLAIN_SLOT);
      pass.set_bind_group(GLINT_GROUP, self.glint.armour(), &[]);
      calls += self.skins.draw_hand(&mut pass);
    }
    queue.submit([encoder.finish()]);
    if let Some(mut picture) = picture {
      picture.ask();
      self.picture = Some(picture);
    }
    self.backdrop = None;
    let parts = RenderParts {
      upload,
      submit: submit_started.elapsed(),
      batch_bytes: batch_bytes as u64,
      ..RenderParts::default()
    };
    (calls, parts)
  }

  /// Records the falling rain and the bow into `pass`, before the land whose
  /// depth `copy` is a view of a copy of (R710).
  fn draw_rain(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    copy: &wgpu::TextureView,
  ) {
    let (device, map) = (&self.device.device, self.clouds.map_group());
    self.rain.draw(device, &self.layouts, pass, map, copy);
  }

  /// The passes of the layers of cloud that `world` has, the one further
  /// from its eye first, so that the nearer one is laid over it (R617).
  fn cloud_layers(&self, world: &WorldFrame<'_>) -> Vec<&GpuClouds> {
    let low = world.clouds.as_ref().map(|_| &self.clouds);
    let Some(rays) = &world.high_clouds else {
      return low.into_iter().collect();
    };
    let high = Some(&self.high_clouds);
    let layers = if rays.is_overhead() {
      [high, low]
    } else {
      [low, high]
    };
    layers.into_iter().flatten().collect()
  }

  /// The copy of the last world that was to be kept, once it can be read,
  /// and None before that and when there is none (R606). With `wait` this
  /// thread waits for the GPU to finish it; without, it asks and goes on.
  ///
  /// # Errors
  ///
  /// When the device cannot be polled or the copy cannot be mapped. There
  /// is no copy any more then.
  pub(crate) fn take_picture(
    &mut self,
    wait: bool,
  ) -> Result<Option<GpuPicture>, GpuError> {
    let Some(picture) = self.picture.take() else {
      return Ok(None);
    };
    let poll = if wait {
      wgpu::PollType::wait_indefinitely()
    } else {
      wgpu::PollType::Poll
    };
    self.device.device.poll(poll).map_err(GpuError::Poll)?;
    if picture.is_ready()? {
      return Ok(Some(picture));
    }
    self.picture = Some(picture);
    Ok(None)
  }

  /// Draws the open sky `sky` with the clouds `rays` into the world
  /// target, and no land: the turning sky behind the menus outside a world
  /// (R592). The composite pass shows it under the overlay as it shows a
  /// world. Nothing is read back here.
  ///
  /// These are the passes of `draw` for the sky and for the clouds. The
  /// depth between them is the cleared one, so no ray ends at land.
  ///
  /// # Panics
  ///
  /// When the size in `sky` has a zero side.
  pub(crate) fn draw_sky(
    &mut self,
    sky: &SkyInput<'_>,
    rays: &CloudRays<'_>,
  ) {
    self.ensure_target(sky.size.0, sky.size.1);
    self.sync_table(rays.map);
    let queue = &self.device.queue;
    self.mood.write(queue, sky.hour);
    self.sky.write(queue, sky);
    self.clouds.write(queue, rays, sky.cam, sky.size);
    let device = &self.device.device;
    let target = self
      .target
      .as_ref()
      .expect("the target exists after ensure");
    let mut encoder =
      device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("menu sky"),
      });
    {
      let mut pass = target.begin(&mut encoder);
      self.sky.draw(&mut pass);
    }
    let depth = target.copy_depth(&mut encoder);
    let land = GpuClouds::bind_land(device, &self.layouts, &depth);
    {
      let mut pass = target.resume(&mut encoder);
      self.clouds.draw(&mut pass, &land);
    }
    self.device.queue.submit([encoder.finish()]);
    self.backdrop = None;
  }

  /// Makes the world target a frame of `size` (width, height) pixels in
  /// the plain colour `rgb`, for a frame that draws no world: the loading
  /// screen until the land about the player is there.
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
  /// the shot target, which takes the size of `out`: the size of the world
  /// shows the world as it is, with an overlay that has fewer pixels scaled
  /// up over it (R706), and a larger size scales both up as
  /// `Renderer::present` does. The parts hold the times of the overlay
  /// upload, the composite pass, and the readback.
  ///
  /// # Errors
  ///
  /// When the composed picture cannot be read back from the GPU.
  ///
  /// # Panics
  ///
  /// When no frame was started for the size of `effects`: the world
  /// target is made by `draw`, `draw_sky` or `clear_world`, and it must
  /// have the size of the frame that the effects were made for. Also when
  /// `out` has a zero side, or `overlay` has more pixels than that frame.
  pub(crate) fn compose_to(
    &mut self,
    overlay: &Overlay,
    effects: &ScreenEffects,
    out: &mut Framebuffer,
  ) -> Result<RenderParts, GpuError> {
    let overlay_started = Instant::now();
    let world = self.world_view(effects.size());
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
  /// `effects` or `overlay` has more pixels.
  pub(crate) fn show(
    &mut self,
    overlay: &Overlay,
    effects: &ScreenEffects,
  ) -> Result<Shown, GpuError> {
    let world = self.world_view(effects.size());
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
    let world = self.world_view(effects.size());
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

  /// The view of the world's colour for a composite of a frame of `frame`
  /// (width, height) pixels.
  ///
  /// # Panics
  ///
  /// When no frame was started for that size: the world target is made
  /// by `draw`, `draw_sky` or `clear_world`, and it must have the size of
  /// the frame.
  fn world_view(&self, frame: (u32, u32)) -> wgpu::TextureView {
    match self.target.as_ref() {
      Some(target) if (target.width(), target.height()) == frame => {
        target.colour_view()
      }
      Some(target) => panic!(
        "the world target is {} by {} and the frame {} by {}: draw \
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

  /// Binds the draw slot `slot` for the draws of `pass` that follow.
  fn set_slot(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize) {
    let offset = slot as u32 * DRAW_STRIDE as u32;
    pass.set_bind_group(DRAW_GROUP, &self.draw_group, &[offset]);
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

/// The batch a flat draw reads.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FlatSource {
  /// Entities and the player, with fog.
  World,
  /// The hand, without fog.
  Hand,
  /// The overlay lines.
  Lines,
  /// The lights, whose fog is in their colours already (R646).
  Glow,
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

/// Binds the frame uniform `buffer` as group 0, with the uniforms of the
/// twilight and of the showers and the cells of the map of the clouds, which
/// `shared` holds, in the order of `GpuLayouts::frame` (R710).
fn bind_frame(
  device: &wgpu::Device,
  layouts: &GpuLayouts,
  buffer: &wgpu::Buffer,
  shared: (&GpuMood, &GpuCloudTable),
) -> wgpu::BindGroup {
  let (mood, table) = shared;
  let entry = |binding: u32, resource| wgpu::BindGroupEntry {
    binding,
    resource,
  };
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("frame"),
    layout: &layouts.frame,
    entries: &[
      entry(0, buffer.as_entire_binding()),
      entry(1, mood.twilight()),
      entry(2, mood.shower()),
      entry(3, table.strengths()),
    ],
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

/// The bytes of the draw slots, each at a 256-byte stride. What they draw
/// is given from the eye and has no fade, so only the fog differs.
fn slot_bytes() -> Vec<u8> {
  let mut out = vec![0_u8; 2 * DRAW_STRIDE as usize];
  for (slot, fog) in [(FOGGED_SLOT, true), (PLAIN_SLOT, false)] {
    let draw = DrawUniform {
      origin: [0.0; 3],
      fade: 1.0,
      fog,
    };
    let start = slot * DRAW_STRIDE as usize;
    out[start..start + DRAW_BYTES].copy_from_slice(&draw.to_bytes());
  }
  out
}

/// Draws `range.1` quads of the textured geometry from quad `range.0`, with
/// the textured pipeline and the slot at `slot` (R156). The world's part
/// sits over the sections, and the hand's part is drawn in the hand pass.
/// Returns the draw calls issued, zero or one.
fn draw_textured_range(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  range: (u32, u32),
  slot: usize,
) -> u32 {
  let (first, quads) = range;
  if quads == 0 {
    return 0;
  }
  pass.set_pipeline(gpu.terrain.textured());
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  pass.set_bind_group(TERRAIN_GROUP, &gpu.terrain_group, &[]);
  pass.set_bind_group(GLINT_GROUP, gpu.glint.items(), &[]);
  gpu.set_slot(pass, slot);
  pass.set_vertex_buffer(0, gpu.textured_quads.buffer().slice(..));
  pass.draw(0..QUAD_VERTICES, first..first + quads);
  1
}

/// Draws the translucent layer of the visible sections that lie over the
/// underside of the clouds, or of those under it, back to front (R587).
/// Returns the draw calls issued.
///
/// It may follow draws of any kind: the groups of the terrain and the slot
/// are bound here, since the skin faces and the clouds have theirs in the
/// same places.
fn draw_translucent(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  seen: &VisibleTerrain,
  over: bool,
) -> u32 {
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  pass.set_bind_group(TERRAIN_GROUP, &gpu.terrain_group, &[]);
  gpu.set_slot(pass, FOGGED_SLOT);
  let layer = RenderLayer::Translucent;
  pass.set_pipeline(gpu.terrain.layer(layer));
  gpu.sections.draw(pass, seen, layer, Some(over))
}

/// Draws one flat batch of `bytes` bytes from `buffer`. Lines use the line
/// pipeline, lights the one that adds them, triangles the triangle one, and
/// only those of the world take the fog. Returns the draw calls issued, zero
/// or one.
fn draw_flat(
  pass: &mut wgpu::RenderPass<'_>,
  gpu: &GpuWorld,
  buffer: &GpuGrowBuffer,
  bytes: usize,
  kind: FlatSource,
) -> u32 {
  let vertices = (bytes / FLAT_VERTEX_BYTES as usize) as u32;
  if vertices == 0 {
    return 0;
  }
  let (pipeline, slot) = match kind {
    FlatSource::World => (gpu.flat.triangles(), FOGGED_SLOT),
    FlatSource::Hand => (gpu.flat.triangles(), PLAIN_SLOT),
    FlatSource::Lines => (gpu.flat.lines(), PLAIN_SLOT),
    FlatSource::Glow => (gpu.flat.glow(), PLAIN_SLOT),
  };
  pass.set_pipeline(pipeline);
  pass.set_bind_group(FRAME_GROUP, &gpu.frame_group, &[]);
  gpu.set_slot(pass, slot);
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
  fn r583_the_two_draw_slots_differ_in_their_fog() {
    let bytes = slot_bytes();
    assert_eq!(bytes.len(), 2 * 256, "the stride of a dynamic offset");
    for (slot, fog) in [(FOGGED_SLOT, 1.0), (PLAIN_SLOT, 0.0)] {
      let start = slot * DRAW_STRIDE as usize;
      let (words, _) = bytes[start..start + DRAW_BYTES].as_chunks::<4>();
      let values: Vec<f32> =
        words.iter().map(|word| f32::from_le_bytes(*word)).collect();
      assert_eq!(values, vec![0.0, 0.0, 0.0, 1.0, fog, 0.0, 0.0, 0.0]);
    }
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
