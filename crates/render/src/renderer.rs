//! Renderer: the frame rendering entry point (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use haiku_content::{
  Biome, BiomeDef, Content, ItemKind, RenderLayer, StatusEffect,
};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, Rgb, SectionPos, Vec3, CHUNK_WIDTH, SECTION_SIZE,
};
use haiku_items::{Hand, ItemStack};
use haiku_mobs::EntityKind;
use haiku_player::{MainHand, Perspective, SleepState};
use haiku_world::{ChunkStatus, World};

use crate::adapter_report::AdapterReport;
use crate::camera::Camera;
use crate::entity_model::{draw_wire_box, EntityModel};
use crate::flat_batch::FlatBatch;
use crate::fog::Fog;
use crate::framebuffer::Framebuffer;
use crate::gpu_device::GpuDevice;
use crate::gpu_error::GpuError;
use crate::gpu_frame::FrameUniform;
use crate::gpu_world::GpuWorld;
use crate::gpu_world_frame::WorldFrame;
use crate::gui_painter::GuiPainter;
use crate::hud::draw as draw_hud_overlay;
use crate::hud_state::HudState;
use crate::light_map::{LightMap, NETHER_AMBIENT};
use crate::lod::{chunk_reach, Lod};
use crate::lod_cache::LodCache;
use crate::mesh_workers::MeshWorkers;
use crate::rasterizer::Rasterizer;
use crate::render_settings::RenderSettings;
use crate::render_stats::RenderStats;
use crate::scene::Scene;
use crate::section_mesh::SectionMesh;
use crate::section_snapshot::SectionSnapshot;
use crate::skin::Skin;
use crate::sky_input::SkyInput;
use crate::sky_renderer::{fog_colour, SkyRenderer, END_FOG_COLOUR};
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::textured_batch::TexturedBatch;
use crate::textured_draw::draw_textured;
use crate::chest_lid::push_chest_lid;
use crate::shulker_lid::push_shulker_lid;
use crate::textured_items::{
  block_boxes, block_face_tiles, is_box_model, light_at, push_crack,
  push_dropped_item,
};
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The black of cleared frames and sleep darkening (L6016 step 6).
const BLACK: Rgb = Rgb::from_hex(0x00_00_00);

/// The sleep darkening at its darkest, 0.8 (R62, own tunable).
const SLEEP_DARKEST: f32 = 0.8;

/// The ticks in bed before the darkening is at its darkest (R62, own
/// tunable).
const SLEEP_FULL_TICKS: f32 = 40.0;

/// The ticks over which the darkening fades after waking (R62, own
/// tunable).
const WAKE_FADE_TICKS: f32 = 20.0;

/// The powder snow freezing tint colour, a pale icy blue (R62, own
/// palette, R21).
const FREEZE_RGB: Rgb = Rgb::from_hex(0xA0_C8_FF);

/// The frozen ticks at which the freezing tint is at its strongest
/// (R62, own tunable).
const FREEZE_FULL_TICKS: f32 = 140.0;

/// The strongest freezing tint, 0.6 (R62, own tunable).
const FREEZE_MAX_ALPHA: f32 = 0.6;

/// The nausea wobble amplitude in pixels at amplifier 0 (R62, own
/// tunable).
const NAUSEA_AMPLITUDE_PX: f64 = 6.0;

/// The nausea wobble spatial frequency per row (R62, own tunable).
const NAUSEA_FREQUENCY: f64 = 0.05;

/// The nausea wobble speed in radians per second (R62, own tunable).
const NAUSEA_SPEED: f64 = 2.0;

/// The violet of the Nether Portal overlay, 0x00RRGGBB (APPROX, R254).
const PORTAL_RGB: Rgb = Rgb::from_hex(0x8E_3C_FF);

/// The overlay's alpha at full portal time (APPROX, R254). The spec's
/// swirl overlay has alpha at least 0.2 (Spec 12.5.13 (L5625)); this one
/// grows from 0, so that it builds up as the trip nears.
const PORTAL_TINT_MAX: f32 = 0.4;

/// The portal warp in pixels at full portal time (APPROX, R254).
const PORTAL_WARP_PX: f64 = 10.0;

/// The portal ripple's spatial frequency, in radians per pixel (APPROX,
/// R254).
const RIPPLE_FREQUENCY: f64 = 0.045;

/// The portal ripple's speed in radians per second (APPROX, R254).
const RIPPLE_SPEED: f64 = 3.0;

/// The ticks a hand swing takes to finish (own art, R21).
const HAND_SWING_TICKS: f64 = 6.0;

/// The colour of a loaded chunk's border lines (own palette, R21).
const BORDER_RGB: Rgb = Rgb::from_hex(0x20_80_FF);

/// The colour of the outline around the targeted block (own palette,
/// R21).
const OUTLINE_RGB: Rgb = Rgb::from_hex(0x00_00_00);

/// The most sections submitted for meshing in one frame (own tunable,
/// R22).
const SUBMIT_BUDGET: usize = 32;

/// The lowest alpha a cutout texel keeps (architecture section 8).
pub(crate) const CUTOUT_ALPHA: f32 = 0.5;

/// The most pixels the internal frame may have (R160). A frame is read
/// back to the CPU every frame, and at 4K that readback alone took about
/// 50 ms, so a bigger window renders at a higher scale. 1920 by 1080 fits.
const MAX_FRAME_PIXELS: u64 = 2_100_000;

/// The largest render scale the budget may raise a window to (R160).
const MAX_RENDER_SCALE: u32 = 8;

/// The highest light level, 15, of the light map (L5999).
const MAX_LIGHT: f32 = 15.0;

/// Where the Nether's fog starts, in blocks from the eye (Spec 13.1.5
/// (L6035)).
const NETHER_FOG_START: f64 = 10.0;

/// Where the Nether's fog is full, in blocks from the eye (Spec 13.1.5
/// (L6035)).
const NETHER_FOG_END: f64 = 96.0;

/// Sky light levels a rainy sky loses at full rain (R10, own rounding).
const RAIN_DARKENING: f32 = 3.0;

/// Sky light levels a thundering sky loses at full thunder (R10, own
/// rounding).
const THUNDER_DARKENING: f32 = 5.0;

/// The largest colour channel value, 255 (structural, R123).
const BYTE_MAX: f32 = 255.0;

/// The corners of a section box (structural, R123).
const BOX_CORNERS: usize = 8;

/// The panic message when the eye's chunk is not loaded, a broken
/// invariant of the game that loads the chunks around the player.
/// Own text, R128.
const EYE_CHUNK_MESSAGE: &str =
  "the eye's chunk is loaded while a frame is drawn";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The camera axes of a frame: forward, right, and up, all unit length.
pub(crate) type Axes = (Vec3, Vec3, Vec3);

/// Renders frames into a software framebuffer (architecture section 3.9).
///
/// `draw_world` fills the sky, the chunk meshes, the entities, the fog,
/// the first-person hand, and the screen effects; `draw_hud` and `gui`
/// paint over them. Chunk meshes are built on worker threads and kept
/// until their chunk is forgotten.
#[derive(Debug)]
pub struct Renderer {
  /// The catalog, for biomes, mobs, items, and blocks.
  content: &'static Content,
  /// The settings the frames are drawn with.
  settings: RenderSettings,
  /// The colour and depth buffers at window size over `render_scale`.
  frame: Framebuffer,
  /// The sky, sun, moon, stars, and clouds.
  sky: SkyRenderer,
  /// The box models of entities and the player.
  models: EntityModel,
  /// World-space triangles of the entities and the player, filled after
  /// the sections and before the fog.
  world_batch: FlatBatch,
  /// World-space triangles of the first-person hand, filled into the hand
  /// pass over the frame (R171).
  hand_batch: FlatBatch,
  /// The textured triangles of the held item, drawn in the hand pass (R171).
  hand_textured: TexturedBatch,
  /// The framebuffer the hand is drawn into, with its own depth, so that no
  /// block in front of the eye hides it (R171).
  hand_frame: Framebuffer,
  /// World-space lines of the hitboxes, chunk borders, and block
  /// outline, drawn last.
  overlay_batch: FlatBatch,
  /// The textured triangles of the frame: dropped items and the destroy
  /// overlay (R156). The held item is in `hand_textured`.
  textured: TexturedBatch,
  /// Counters and timing of the last frame.
  stats: RenderStats,
  /// The procedural texture sheet. The mesh threads hold their own copy,
  /// since the Nether Portal's swirl repaints this one each frame (R254).
  atlas: TextureAtlas,
  /// The threads that mesh sections off the main thread.
  workers: MeshWorkers,
  /// The section meshes of every level of detail, and the level each
  /// section draws with the second its fade began (R365).
  meshes: LodCache,
  /// The revision of each section and level submitted and not yet taken
  /// back (R365).
  pending: HashMap<(SectionPos, Lod), u32>,
  /// The window size in pixels, which the framebuffer scales down.
  window: (u32, u32),
  /// The GPU world, when the window draws on the GPU (R135).
  gpu: Option<GpuWorld>,
  /// Whether every section in range has its current mesh and nothing is
  /// pending, which lets the loading screen close (R139).
  terrain_idle: bool,
  /// The sections in range with their current mesh, for the progress bar.
  terrain_done: usize,
  /// The sections the render distance needs, for the progress bar (R143).
  terrain_expected: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Renderer {
  /// A renderer for a `width` by `height` window, with the built-in
  /// texture sheet.
  ///
  /// # Panics
  ///
  /// As for `with_atlas`.
  pub fn new(
    c: &'static Content,
    s: RenderSettings,
    width: u32,
    height: u32,
  ) -> Renderer {
    Renderer::with_atlas(c, s, width, height, TextureAtlas::build(c))
  }

  /// A renderer for a `width` by `height` window that draws the tiles of
  /// `atlas`, such as a sheet with a resource pack applied (R149).
  ///
  /// The framebuffer is the window divided by `render_scale`. Starts the
  /// mesh threads.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0, or `render_scale` is 0.
  pub fn with_atlas(
    c: &'static Content,
    s: RenderSettings,
    width: u32,
    height: u32,
    atlas: TextureAtlas,
  ) -> Renderer {
    assert!(width > 0 && height > 0, "the window must not be empty");
    let (fw, fh) = frame_size((width, height), s.render_scale);
    let mesh_atlas = Arc::new(atlas.clone());
    Renderer {
      content: c,
      sky: SkyRenderer::new(s.fancy_clouds),
      settings: s,
      frame: Framebuffer::new(fw, fh),
      window: (width, height),
      models: EntityModel::new(c),
      world_batch: FlatBatch::new(),
      hand_batch: FlatBatch::new(),
      hand_textured: TexturedBatch::new(),
      hand_frame: Framebuffer::new(fw, fh),
      overlay_batch: FlatBatch::new(),
      textured: TexturedBatch::new(),
      stats: RenderStats {
        sections_drawn: 0,
        sections_meshing: 0,
        triangles: 0,
        entities_drawn: 0,
        frame_ms: 0.0,
      },
      workers: MeshWorkers::new(c, mesh_atlas),
      atlas,
      meshes: LodCache::default(),
      pending: HashMap::new(),
      gpu: None,
      terrain_idle: false,
      terrain_done: 0,
      terrain_expected: 0,
    }
  }

  /// Resizes the window to `width` by `height` pixels.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0.
  pub fn resize(&mut self, width: u32, height: u32) {
    assert!(width > 0 && height > 0, "the window must not be empty");
    self.window = (width, height);
    let (fw, fh) = frame_size(self.window, self.settings.render_scale);
    self.frame = Framebuffer::new(fw, fh);
  }

  /// Sets the skin the inventory draws the player with, or None for the
  /// plain colours (R162).
  pub fn set_skin(&mut self, skin: Option<Skin>) {
    self.models.set_skin(skin);
  }

  /// Replaces the render settings used from the next frame on.
  ///
  /// A new `render_scale` resizes the framebuffer at once.
  pub fn set_settings(&mut self, s: RenderSettings) {
    self.sky.set_fancy_clouds(s.fancy_clouds);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.set_fancy_clouds(s.fancy_clouds);
    }
    let (fw, fh) = frame_size(self.window, s.render_scale);
    if (fw, fh) != (self.frame.width, self.frame.height) {
      self.frame = Framebuffer::new(fw, fh);
    }
    self.settings = s;
  }

  /// Draws the world of `scene` into the framebuffer.
  ///
  /// Order (architecture section 8): sky and celestial bodies, the chunk
  /// meshes (opaque and cutout front to back, translucent back to
  /// front), entities, fog, the first-person hand, the hitbox, chunk
  /// border, and block outline overlays, then the screen effects of
  /// nausea, freezing, and sleep. The GPU path draws the same passes on
  /// the GPU when `use_gpu` was called, and reads the colour back.
  ///
  /// # Panics
  ///
  /// When the eye's chunk is not loaded, the camera settings are out of
  /// range (see `Camera::of`), or the GPU frame cannot be read back.
  pub fn draw_world(&mut self, scene: &Scene<'_>) {
    let started = Instant::now();
    // The Nether Portal's swirl moves with time, so its tiles are repainted
    // every frame and sent to the GPU (R254).
    self.atlas.animate_portal(scene.seconds);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.write_tiles(&self.atlas, &self.atlas.portal_tiles());
    }
    let cam = Camera::of(scene, &self.settings);
    let biome = eye_biome(scene.world, cam.eye, self.content);
    let partial = scene.partial_tick;
    let rain = scene.world.weather.rain(partial);
    let thunder = scene.world.weather.thunder(partial);
    let (light_colour, tint_factor) = scene.world.clock.light_tint();
    // A dimension with no sky (the Nether) has no daylight, a warm light
    // floor, a fixed fog colour, and its own fog band (Spec 13.1.3,
    // 13.1.5, R249).
    let plain = !scene.world.dimension.has_skylight;
    // The End has a fixed black sky over purple fog and no day cycle, so
    // its fog is the End fog whatever the clock says (Spec 1.8.3 [L324],
    // R394).
    let end_sky = scene.world.dimension.end_sky;
    let light = if plain {
      let gamma = self.settings.gamma;
      LightMap::build_in(0.0, light_colour, gamma, NETHER_AMBIENT)
    } else {
      LightMap::build(
        tint_factor * weather_factor(rain, thunder),
        light_colour,
        self.settings.gamma,
      )
    };
    let factor = scene.world.clock.sky_color_factor();
    let overworld = if plain {
      biome.fog_color
    } else if end_sky {
      END_FOG_COLOUR
    } else {
      fog_colour(biome.fog_color, factor)
    };
    let ramp = plain.then_some((NETHER_FOG_START, NETHER_FOG_END));
    let fog = Fog::for_view(&scene.player.body, biome, overworld)
      .with_dimension_ramp(ramp);
    let render_blocks =
      f64::from(self.settings.render_distance) * f64::from(CHUNK_WIDTH);
    let eye_chunk = BlockPos::containing(cam.eye).chunk();
    let sections = in_range_sections(
      scene.world,
      eye_chunk,
      self.settings.render_distance,
    );
    self.refresh_meshes(scene, cam.eye, &sections);
    let order = self.visible_sections(&cam, scene.seconds, &sections);
    self.world_batch.clear();
    self.hand_batch.clear();
    self.overlay_batch.clear();
    self.textured.clear();
    self.hand_textured.clear();
    let mut triangles = 0;
    let mut entities_drawn = 0;
    for id in scene.entities.ids() {
      let Some(entity) = scene.entities.get(id) else {
        continue;
      };
      if let EntityKind::Item(item) = &entity.kind {
        let textured = push_dropped_item(
          &mut self.textured,
          entity,
          &item.stack,
          partial,
          &self.atlas,
          scene.world,
        );
        if textured {
          entities_drawn += 1;
          continue;
        }
      }
      let drawn =
        self
          .models
          .draw_entity(&mut self.world_batch, entity, partial);
      if drawn > 0 {
        entities_drawn += 1;
      }
      triangles += drawn;
    }
    // The lids of the chests and shulker boxes in the visible sections,
    // drawn apart from their bodies (R223, R237).
    for (pos, _) in &order {
      let Some((mesh, _)) = self.meshes.shown(*pos) else {
        continue;
      };
      for &chest in mesh.chests() {
        push_chest_lid(&mut self.textured, scene, chest, partial);
        push_shulker_lid(&mut self.textured, scene, chest, partial);
      }
    }
    let first_person = scene.player.perspective == Perspective::FirstPerson;
    if !first_person {
      let time = scene.world.game_time as f64 + f64::from(partial);
      triangles += self.models.draw_player(
        &mut self.world_batch,
        scene.player,
        time,
        partial,
      );
    }
    let hand_shown = first_person && !scene.hide_hand;
    if hand_shown {
      triangles += draw_hand(
        &mut self.hand_batch,
        &mut self.hand_textured,
        &self.models,
        &self.atlas,
        &cam,
        self.settings.main_hand,
        scene,
      );
    }
    if let Some(mining) = scene.player.mining {
      if scene.world.block(mining.pos).is_some() {
        let stage = mining.crack_stage();
        push_crack(
          &mut self.textured,
          mining.pos,
          stage,
          &self.atlas,
          scene.world,
        );
      }
    }
    if scene.show_hitboxes {
      self.draw_hitboxes(scene);
    }
    if scene.show_chunk_borders {
      draw_chunk_borders(&mut self.overlay_batch, scene.world);
    }
    if let Some(hit) = scene.target {
      draw_outline(&mut self.overlay_batch, hit.pos);
    }
    let sky = SkyInput {
      cam: &cam,
      clock: &scene.world.clock,
      rain,
      colours: (biome.sky_color, biome.fog_color),
      partial,
      size: (self.frame.width, self.frame.height),
      plain,
      end_sky,
    };
    let sections_drawn =
      u32::try_from(order.len()).expect("the section count fits in a u32");
    if let Some(gpu) = self.gpu.as_mut() {
      let section_tris: u32 = order
        .iter()
        .map(|&(pos, _)| {
          self
            .meshes
            .shown(pos)
            .map_or(0, |(mesh, _)| mesh.triangle_count() as u32)
        })
        .sum();
      triangles += section_tris;
      let frame = FrameUniform::new(
        &cam,
        (self.frame.width, self.frame.height),
        (fog.colour(), fog.environment()),
        overworld,
        render_blocks,
      );
      // The hand is drawn after the frame is read back, with its own depth.
      let no_hand = FlatBatch::new();
      let world = WorldFrame {
        frame,
        eye: cam.eye,
        size: (self.frame.width, self.frame.height),
        light: &light,
        sections: &order,
        world: &self.world_batch,
        hand: &no_hand,
        lines: &self.overlay_batch,
        textured: &self.textured,
      };
      gpu
        .draw(&world, &sky, &mut self.frame)
        .expect("the GPU frame could not be read back");
    } else {
      if plain {
        self.frame.clear(biome.fog_color);
      } else {
        self.frame.clear(BLACK);
        if end_sky {
          self.sky.draw_end(&mut self.frame, &cam);
        } else {
          self.sky.draw(
            &mut self.frame,
            &cam,
            &scene.world.clock,
            rain,
            (biome.sky_color, biome.fog_color),
            partial,
          );
        }
      }
      let (_, section_tris) =
        self.draw_sections(&cam, &light, overworld, &order);
      triangles += section_tris;
      triangles += draw_textured(
        &mut self.frame,
        &cam,
        &self.atlas,
        &light,
        overworld,
        &self.textured,
      );
      self.world_batch.fill(&mut self.frame, &cam);
      fog.apply(&mut self.frame, &cam, render_blocks);
      self.overlay_batch.draw_lines(&mut self.frame, &cam);
    }
    if hand_shown {
      self.draw_hand_overlay(&cam, &light, overworld);
    }
    self.screen_effects(scene);
    let frame_ms = started.elapsed().as_secs_f32() * 1000.0;
    self.stats = RenderStats {
      sections_drawn,
      sections_meshing: self.workers.in_flight() as u32,
      triangles,
      entities_drawn,
      frame_ms,
    };
  }

  /// Draws the world on the GPU from the next frame on (architecture
  /// section 8, R135). The HUD and the screens stay on the CPU.
  ///
  /// Meshes already built are uploaded now, and later ones as they
  /// arrive.
  ///
  /// # Errors
  ///
  /// When no GPU adapter or device is available. The caller decides
  /// whether that ends the program; there is no silent fallback.
  pub fn use_gpu(&mut self) -> Result<(), GpuError> {
    let device = GpuDevice::new()?;
    let mut gpu =
      GpuWorld::new(device, &self.atlas, self.settings.fancy_clouds);
    for mesh in self.meshes.shown_meshes() {
      gpu.upload_section(mesh);
    }
    self.gpu = Some(gpu);
    Ok(())
  }

  /// The GPU adapter in use, or None when the world is drawn on the CPU.
  pub fn gpu_adapter(&self) -> Option<&AdapterReport> {
    self.gpu.as_ref().map(GpuWorld::adapter)
  }

  /// Fills the whole framebuffer with `rgb`, for screens with no world.
  pub fn clear_gui_background(&mut self, rgb: Rgb) {
    self.frame.clear(rgb);
  }

  /// Draws the HUD over the frame, unless it is hidden (12.5).
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0.
  /// Draws the first-person hand over the finished frame. The hand has its
  /// own depth, cleared first, so no block between the eye and the hand
  /// hides it (R171).
  fn draw_hand_overlay(&mut self, cam: &Camera, light: &LightMap, fog: Rgb) {
    let (w, h) = (self.frame.width, self.frame.height);
    if self.hand_frame.width != w || self.hand_frame.height != h {
      self.hand_frame = Framebuffer::new(w, h);
    }
    self.hand_frame.clear(Rgb::from_hex(0));
    self.hand_batch.fill(&mut self.hand_frame, cam);
    draw_textured(
      &mut self.hand_frame,
      cam,
      &self.atlas,
      light,
      fog,
      &self.hand_textured,
    );
    let covered = self.hand_frame.depth.iter().zip(&self.hand_frame.color);
    for (dst, (&depth, &colour)) in self.frame.color.iter_mut().zip(covered)
    {
      if depth > 0.0 {
        *dst = colour;
      }
    }
  }

  /// Draws the HUD over the frame (R171 leaves it on top of the hand).
  pub fn draw_hud(
    &mut self,
    scene: &Scene<'_>,
    hud: &HudState,
    gui_scale: u32,
  ) {
    if hud.hidden {
      return;
    }
    let mut gui = GuiPainter::new(
      &mut self.frame,
      gui_scale,
      self.content,
      &self.sky,
      &self.models,
      &self.atlas,
    );
    draw_hud_overlay(&mut gui, scene, hud, self.settings.main_hand);
  }

  /// A painter over the framebuffer for the game's screens.
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0.
  pub fn gui(&mut self, gui_scale: u32) -> GuiPainter<'_> {
    GuiPainter::new(
      &mut self.frame,
      gui_scale,
      self.content,
      &self.sky,
      &self.models,
      &self.atlas,
    )
  }

  /// The framebuffer of the last frame.
  pub fn framebuffer(&self) -> &Framebuffer {
    &self.frame
  }

  /// Copies the framebuffer into `out` by nearest-neighbour upscaling.
  ///
  /// `out` is `width` by `height` pixels in `0x00RRGGBB`, the window's
  /// size.
  ///
  /// # Panics
  ///
  /// When `out` does not hold exactly `width` times `height` pixels.
  pub fn present(&self, out: &mut [u32], width: u32, height: u32) {
    let (w, h) = (width as usize, height as usize);
    assert!(
      out.len() == w * h,
      "output holds {} pixels, not {w} by {h}",
      out.len()
    );
    let (fw, fh) = (self.frame.width as usize, self.frame.height as usize);
    // The source column of each output column is worked out once, so the
    // per-pixel loop only indexes (the division per pixel was the cost).
    let columns: Vec<usize> = (0..w).map(|x| x * fw / w).collect();
    for y in 0..h {
      let source_row = (y * fh / h) * fw;
      let line = &mut out[y * w..(y + 1) * w];
      for (pixel, &sx) in line.iter_mut().zip(&columns) {
        *pixel = self.frame.color[source_row + sx];
      }
    }
  }

  /// The statistics of the last frame.
  pub fn stats(&self) -> RenderStats {
    self.stats
  }

  /// Forgets the meshes of the previous world, when the game opens a new
  /// one (R139). Meshes still being built for the old world are dropped
  /// when they arrive, since their revisions are no longer pending.
  pub fn begin_world(&mut self) {
    self.meshes.clear();
    self.pending.clear();
    self.terrain_idle = false;
    self.terrain_done = 0;
    self.terrain_expected = 0;
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.clear_sections();
    }
  }

  /// The share of the sections the render distance needs that have their
  /// current mesh, from 0 to 1 (R143). Zero until a frame has counted them.
  pub fn terrain_progress(&self) -> f32 {
    if self.terrain_expected == 0 {
      return 0.0;
    }
    (self.terrain_done as f32 / self.terrain_expected as f32).clamp(0.0, 1.0)
  }

  /// Whether every section in range has its current mesh (R139). False
  /// until a frame has checked the sections of the open world.
  pub fn terrain_built(&self) -> bool {
    self.terrain_idle
  }

  /// Drops the meshes of every section of chunk `pos`.
  ///
  /// The game calls this when a chunk unloads. A mesh still being built
  /// for the chunk is dropped when it arrives.
  pub fn forget_chunk(&mut self, pos: ChunkPos) {
    self.meshes.forget_chunk(pos);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.forget_chunk(pos);
    }
    self
      .pending
      .retain(|(section, _), _| section.chunk() != pos);
  }

  /// Takes the finished meshes, then submits the nearest stale sections.
  ///
  /// Each section asks for the level of detail its distance gives (R365).
  /// It draws that level once its mesh is current, and until then it keeps
  /// drawing the level it has. At most `SUBMIT_BUDGET` meshes are
  /// submitted per frame. A section whose chunk border is not loaded yet
  /// is retried on a later frame.
  fn refresh_meshes(
    &mut self,
    scene: &Scene<'_>,
    eye: Vec3,
    sections: &[SectionPos],
  ) {
    let eye_chunk = BlockPos::containing(eye).chunk();
    let radius = self.settings.render_distance;
    for mesh in self.workers.take_finished() {
      let key = (mesh.pos(), mesh.lod());
      // A mesh whose revision is no longer pending was superseded or
      // forgotten, so it is dropped here.
      if self.pending.get(&key) != Some(&mesh.revision()) {
        continue;
      }
      self.pending.remove(&key);
      // A replaced mesh that is drawn is uploaded again (R365).
      if self.meshes.shows(key.0, key.1) {
        if let Some(gpu) = self.gpu.as_mut() {
          gpu.upload_section(&mesh);
        }
      }
      self.meshes.store(mesh);
    }
    let mut wanted = Vec::new();
    let mut done = 0;
    for &pos in sections {
      let Some(revision) = scene.world.section_revision(pos) else {
        continue;
      };
      let distance = chunk_reach(pos.chunk(), eye_chunk);
      let lod = Lod::for_distance(distance, radius);
      if self.meshes.is_current(pos, lod, revision) {
        done += 1;
        self.show_level(pos, lod, scene.seconds);
        continue;
      }
      if self.pending.get(&(pos, lod)) == Some(&revision) {
        continue;
      }
      wanted.push(((section_centre(pos) - eye).length_sq(), pos, lod));
    }
    self.terrain_done = done;
    self.terrain_expected = expected_sections(scene.world, radius);
    let backlog = wanted.len();
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, pos, lod) in wanted.into_iter().take(SUBMIT_BUDGET) {
      if let Some(snapshot) = SectionSnapshot::capture(scene.world, pos) {
        self.pending.insert((pos, lod), snapshot.revision());
        let smooth = self.settings.smooth_lighting;
        self.workers.submit(snapshot, smooth, lod);
      }
    }
    let chunks_ready = chunks_full_within(scene.world, eye, radius);
    self.terrain_idle =
      chunks_ready && backlog == 0 && self.pending.is_empty();
  }

  /// Makes `lod` the level section `pos` draws, uploading its mesh to the
  /// GPU when the level changes (R365).
  fn show_level(&mut self, pos: SectionPos, lod: Lod, now: f64) {
    if !self.meshes.show(pos, lod, now) {
      return;
    }
    if let Some(gpu) = self.gpu.as_mut() {
      if let Some((mesh, _)) = self.meshes.shown(pos) {
        gpu.upload_section(mesh);
      }
    }
  }

  /// Draws the section meshes in view and returns the section and
  /// triangle counts.
  ///
  /// Opaque and cutout layers go front to back. Translucent layers go
  /// back to front after them. Each section fades in from the fog
  /// colour over `chunk_fade_seconds`.
  /// The meshed sections in view, nearest first, each with its fade.
  ///
  /// A section is in view when its box reaches the frustum (R22). The
  /// fade runs from the second the section first drew (L5973).
  fn visible_sections(
    &self,
    cam: &Camera,
    now: f64,
    sections: &[SectionPos],
  ) -> Vec<(SectionPos, f32)> {
    let rast = Rasterizer::new(cam, self.frame.width, self.frame.height);
    let tangents = half_tangents(cam, self.frame.width, self.frame.height);
    let fade_seconds = self.settings.chunk_fade_seconds;
    let mut order: Vec<(f64, SectionPos, f32)> = Vec::new();
    for &pos in sections {
      let Some((mesh, first)) = self.meshes.shown(pos) else {
        continue;
      };
      if mesh.is_empty() {
        continue;
      }
      let corners = section_corners(&rast, section_origin(pos));
      if !in_frustum(&corners, cam, tangents) {
        continue;
      }
      let amount = fade_amount(now, first, fade_seconds);
      let distance = (section_centre(pos) - cam.eye).length_sq();
      order.push((distance, pos, amount));
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    order
      .into_iter()
      .map(|(_, pos, amount)| (pos, amount))
      .collect()
  }

  /// Draws the visible sections on the CPU, in the order `visible_sections`
  /// gives. Returns the section and triangle counts.
  fn draw_sections(
    &mut self,
    cam: &Camera,
    light: &LightMap,
    fog: Rgb,
    order: &[(SectionPos, f32)],
  ) -> (u32, u32) {
    let (width, height) = (self.frame.width, self.frame.height);
    let rast = Rasterizer::new(cam, width, height);
    let atlas: &TextureAtlas = &self.atlas;
    let frame = &mut self.frame;
    let meshes = &self.meshes;
    let mut triangles = 0;
    for &(pos, amount) in order {
      let (mesh, _) = meshes.shown(pos).expect("a visible section is shown");
      let origin = section_origin(pos);
      let fade = (fog, amount);
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Solid,
        origin,
        false,
        |v: &Vertex| Some(texel_colour(atlas, light, fade, v)),
      );
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Cutout,
        origin,
        false,
        |v: &Vertex| {
          let (colour, alpha) = texel_colour(atlas, light, fade, v);
          (alpha >= CUTOUT_ALPHA).then_some((colour, 1.0))
        },
      );
    }
    for &(pos, amount) in order.iter().rev() {
      let (mesh, _) = meshes.shown(pos).expect("a visible section is shown");
      let origin = section_origin(pos);
      let fade = (fog, amount);
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Translucent,
        origin,
        true,
        |v: &Vertex| Some(texel_colour(atlas, light, fade, v)),
      );
    }
    let drawn =
      u32::try_from(order.len()).expect("the section count fits in a u32");
    (drawn, triangles)
  }

  /// Records the hitboxes of every entity and the player (12.10.2).
  fn draw_hitboxes(&mut self, scene: &Scene<'_>) {
    for id in scene.entities.ids() {
      if let Some(entity) = scene.entities.get(id) {
        let aabb = entity.body.aabb();
        self.models.draw_hitbox(&mut self.overlay_batch, aabb);
      }
    }
    let aabb = scene.player.body.aabb();
    self.models.draw_hitbox(&mut self.overlay_batch, aabb);
  }

  /// The full-screen effects: powder snow freezing, sleep darkening,
  /// and the nausea wobble (12.5.13, R62).
  fn screen_effects(&mut self, scene: &Scene<'_>) {
    let body = &scene.player.body;
    let frozen = body.frozen_ticks.max(0) as f32;
    if frozen > 0.0 {
      let ratio = (frozen / FREEZE_FULL_TICKS).clamp(0.0, 1.0);
      let amount = ratio * FREEZE_MAX_ALPHA;
      tint_frame(&mut self.frame, FREEZE_RGB, amount);
    }
    let darkness = match scene.player.sleep {
      SleepState::Asleep { ticks, .. } => {
        (ticks as f32 / SLEEP_FULL_TICKS).clamp(0.0, 1.0) * SLEEP_DARKEST
      }
      SleepState::Waking { ticks } => {
        let left = 1.0 - ticks as f32 / WAKE_FADE_TICKS;
        left.clamp(0.0, 1.0) * SLEEP_DARKEST
      }
      SleepState::Awake => 0.0,
    };
    if darkness > 0.0 {
      tint_frame(&mut self.frame, BLACK, darkness);
    }
    if let Some(effect) = scene.player.effects.get(StatusEffect::Nausea) {
      let strength = f64::from(effect.amplifier) + 1.0;
      wobble(
        &mut self.frame,
        scene.seconds,
        NAUSEA_AMPLITUDE_PX * strength,
      );
    }
    // Standing in a portal: the frame ripples and turns violet as the
    // portal time fills, so the trip reads as coming (R254).
    if scene.portal > 0.0 {
      let progress = scene.portal.clamp(0.0, 1.0);
      let amplitude = f64::from(progress) * PORTAL_WARP_PX;
      ripple(&mut self.frame, scene.seconds, amplitude);
      tint_frame(&mut self.frame, PORTAL_RGB, PORTAL_TINT_MAX * progress);
    }
  }
}

/// The framebuffer size of a `window` rendered at `scale` (section 8).
///
/// Each side is the window side divided by `scale`, at least 1 pixel.
///
/// # Panics
///
/// When `scale` is 0.
fn frame_size(window: (u32, u32), scale: u32) -> (u32, u32) {
  let scale = effective_scale(window, scale);
  ((window.0 / scale).max(1), (window.1 / scale).max(1))
}

/// The render scale a `window` uses: the requested scale, raised by whole
/// steps until the frame has at most `MAX_FRAME_PIXELS` pixels (R160).
fn effective_scale(window: (u32, u32), requested: u32) -> u32 {
  assert!(requested >= 1, "the render scale must be at least 1");
  let mut scale = requested;
  loop {
    let w = u64::from((window.0 / scale).max(1));
    let h = u64::from((window.1 / scale).max(1));
    if w * h <= MAX_FRAME_PIXELS || scale >= MAX_RENDER_SCALE {
      return scale;
    }
    scale += 1;
  }
}

/// The biome of the eye, read from the world and the catalog.
///
/// # Panics
///
/// When the eye's chunk is not loaded.
fn eye_biome(
  world: &World,
  eye: Vec3,
  content: &'static Content,
) -> &'static BiomeDef {
  let pos = BlockPos::containing(eye);
  let biome: Biome = world.biome(pos).expect(EYE_CHUNK_MESSAGE);
  content.biome(biome)
}

/// The sky light multiplier left after rain and thunder (R10).
///
/// Full rain takes `RAIN_DARKENING` levels off the 15 sky levels, and
/// full thunder takes `THUNDER_DARKENING`.
fn weather_factor(rain: f32, thunder: f32) -> f32 {
  let lost = RAIN_DARKENING * rain + THUNDER_DARKENING * thunder;
  ((MAX_LIGHT - lost) / MAX_LIGHT).clamp(0.0, 1.0)
}

/// The sections of the loaded chunks within `radius` chunks of `eye`.
///
/// # Panics
///
/// When a chunk listed as loaded cannot be found.
fn in_range_sections(
  world: &World,
  eye: ChunkPos,
  radius: u32,
) -> Vec<SectionPos> {
  let reach = i64::from(radius);
  let base = world.dimension.heights.min_section();
  let mut out = Vec::new();
  for chunk_pos in world.chunk_positions() {
    let dx = i64::from(chunk_pos.x) - i64::from(eye.x);
    let dz = i64::from(chunk_pos.z) - i64::from(eye.z);
    if dx.abs().max(dz.abs()) > reach {
      continue;
    }
    let chunk = world
      .chunk(chunk_pos)
      .expect("chunk_positions lists only loaded chunks");
    for i in 0..chunk.section_count() {
      let y = base + i as i32;
      out.push(SectionPos {
        x: chunk_pos.x,
        y,
        z: chunk_pos.z,
      });
    }
  }
  out
}

/// The minimum corner of a section, as a world point.
fn section_origin(pos: SectionPos) -> Vec3 {
  let o = pos.min_block();
  Vec3::new(f64::from(o.x), f64::from(o.y), f64::from(o.z))
}

/// The centre of a section, as a world point.
fn section_centre(pos: SectionPos) -> Vec3 {
  let half = f64::from(SECTION_SIZE) / 2.0;
  section_origin(pos) + Vec3::new(half, half, half)
}

/// The sections the render distance needs, loaded or not: the square of
/// chunks of the render distance times the sections of one column (R143).
fn expected_sections(world: &World, radius: u32) -> usize {
  let side =
    2 * usize::try_from(radius).expect("the radius fits a usize") + 1;
  side * side * world.dimension.heights.section_count()
}

/// Whether every chunk within `radius` chunks of `eye` is loaded and
/// fully generated (R139). The square matches the sections in range.
fn chunks_full_within(world: &World, eye: Vec3, radius: u32) -> bool {
  let centre = BlockPos::containing(eye).chunk();
  let reach =
    i32::try_from(radius).expect("the render distance fits an i32");
  for dz in -reach..=reach {
    for dx in -reach..=reach {
      let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
      let full = world
        .chunk(pos)
        .is_some_and(|chunk| chunk.status == ChunkStatus::Full);
      if !full {
        return false;
      }
    }
  }
  true
}

/// The eight corners of a section box in camera space.
fn section_corners(
  rast: &Rasterizer,
  origin: Vec3,
) -> [[f32; 3]; BOX_CORNERS] {
  let side = f64::from(SECTION_SIZE);
  let mut out = [[0.0_f32; 3]; BOX_CORNERS];
  for (i, slot) in out.iter_mut().enumerate() {
    let step = |bit: usize| if i & bit != 0 { side } else { 0.0 };
    let offset = Vec3::new(step(1), step(2), step(4));
    *slot = rast.to_view(origin + offset);
  }
  out
}

/// Whether a section box may reach the view, from its camera-space
/// corners.
///
/// The box is culled when every corner lies beyond one plane of the
/// view: the near or far plane, or a side of the field of view. Those
/// planes are linear, so the test is exact for the box as a whole (R22).
fn in_frustum(
  corners: &[[f32; 3]; BOX_CORNERS],
  cam: &Camera,
  tangents: (f64, f64),
) -> bool {
  let tx = tangents.0 as f32;
  let ty = tangents.1 as f32;
  let behind = corners.iter().all(|c| c[2] < cam.near);
  let beyond = corners.iter().all(|c| c[2] > cam.far);
  let left = corners.iter().all(|c| c[0] < -c[2] * tx);
  let right = corners.iter().all(|c| c[0] > c[2] * tx);
  let below = corners.iter().all(|c| c[1] < -c[2] * ty);
  let above = corners.iter().all(|c| c[1] > c[2] * ty);
  !(behind || beyond || left || right || below || above)
}

/// The fade-in amount of a section drawn first at `first`, at `now`.
///
/// It runs from 0 to 1 over `seconds`. A fade of 0 seconds is full at
/// once, which the `--screenshot` mode relies on.
fn fade_amount(now: f64, first: f64, seconds: f32) -> f32 {
  if seconds <= 0.0 {
    return 1.0;
  }
  ((now - first) / f64::from(seconds)).clamp(0.0, 1.0) as f32
}

/// Draws the triangles of one layer of `mesh`, placed at `origin`.
///
/// Each corner is moved to camera space in double precision before the
/// rasterizer sees it. Returns the number of triangles filled.
fn draw_layer<F>(
  frame: &mut Framebuffer,
  rast: &Rasterizer,
  mesh: &SectionMesh,
  layer: RenderLayer,
  origin: Vec3,
  translucent: bool,
  shade: F,
) -> u32
where
  F: Fn(&Vertex) -> Option<(Rgb, f32)>,
{
  let mut triangles = 0;
  let (triples, rest) = mesh.layer(layer).as_chunks::<3>();
  assert!(rest.is_empty(), "a mesh layer holds whole triangles");
  for tri in triples {
    let corners = [
      to_view(rast, origin, &tri[0]),
      to_view(rast, origin, &tri[1]),
      to_view(rast, origin, &tri[2]),
    ];
    triangles += rast.draw_triangle(frame, corners, translucent, &shade);
  }
  triangles
}

/// A section vertex moved from section-local to camera space.
fn to_view(rast: &Rasterizer, origin: Vec3, v: &Vertex) -> Vertex {
  let local = Vec3::new(
    f64::from(v.position[0]),
    f64::from(v.position[1]),
    f64::from(v.position[2]),
  );
  Vertex {
    position: rast.to_view(origin + local),
    ..*v
  }
}

/// The colour and alpha of one covered pixel of a section.
///
/// The texel is tinted by the biome when its tile is tinted, lit by the
/// light map at the vertex's light levels, and shaded by its face. The
/// colour mixes toward `fade.0` while `fade.1` is below 1.
pub(crate) fn texel_colour(
  atlas: &TextureAtlas,
  light: &LightMap,
  fade: (Rgb, f32),
  v: &Vertex,
) -> (Rgb, f32) {
  let id = TextureId::from_index(v.tile as usize);
  let texel = atlas.sample(id, v.uv[0], v.uv[1]);
  let alpha = (texel >> 24) as f32 / BYTE_MAX;
  let base = Rgb::from_hex(texel & 0x00_FF_FF_FF);
  let tint = if atlas.is_tinted(id) {
    v.tint
  } else {
    [1.0; 3]
  };
  let lit = light.sample(v.block_light, v.sky_light);
  let lift = [lit.r, lit.g, lit.b].map(|c| f32::from(c) / BYTE_MAX);
  let factor = [0, 1, 2].map(|k| tint[k] * lift[k] * v.shade);
  let mut colour = scale_channels(base, factor);
  let (fog, amount) = fade;
  if amount < 1.0 {
    colour = fog.lerp(colour, amount);
  }
  (colour, alpha)
}

/// `colour` with each channel scaled by its own factor, rounded and
/// clamped to a byte.
fn scale_channels(colour: Rgb, factor: [f32; 3]) -> Rgb {
  let mul = |c: u8, f: f32| -> u8 {
    (f32::from(c) * f).round().clamp(0.0, BYTE_MAX) as u8
  };
  Rgb {
    r: mul(colour.r, factor[0]),
    g: mul(colour.g, factor[1]),
    b: mul(colour.b, factor[2]),
  }
}

/// The forward, right, and up axes of a camera, with its roll applied.
///
/// Right comes from the yaw alone, so the axes exist at every pitch.
pub(crate) fn view_basis(cam: &Camera) -> Axes {
  let forward = Vec3::from_angles(cam.yaw, cam.pitch);
  let yaw = f64::from(cam.yaw).to_radians();
  let right0 = Vec3::new(-yaw.cos(), 0.0, -yaw.sin());
  let up0 = right0.cross(forward);
  let roll = f64::from(cam.roll).to_radians();
  let (s, c) = roll.sin_cos();
  let right = right0 * c + up0 * s;
  let up = up0 * c - right0 * s;
  (forward, right, up)
}

/// The tangents of half the horizontal and vertical field of view.
///
/// # Panics
///
/// When `height` is 0.
pub(crate) fn half_tangents(
  cam: &Camera,
  width: u32,
  height: u32,
) -> (f64, f64) {
  assert!(height > 0, "a frame needs a non-zero height");
  let ty = (f64::from(cam.fov_y_degrees) * 0.5).to_radians().tan();
  let aspect = f64::from(width) / f64::from(height);
  (ty * aspect, ty)
}

/// The unnormalised view direction of a pixel at normalised coordinates
/// `nx` and `ny`, each from -1 (left, bottom) to 1 (right, top).
///
/// Its forward component is 1, so a depth of `z` along it is `z` blocks
/// of view depth.
pub(crate) fn pixel_ray(
  basis: Axes,
  tangents: (f64, f64),
  nx: f64,
  ny: f64,
) -> Vec3 {
  let (forward, right, up) = basis;
  forward + right * (nx * tangents.0) + up * (ny * tangents.1)
}

/// Projects a world point to the framebuffer.
///
/// Returns the pixel x and y and the inverse view depth, or `None` when
/// the point is nearer than the near plane.
pub(crate) fn project(
  cam: &Camera,
  basis: Axes,
  tangents: (f64, f64),
  size: (u32, u32),
  p: Vec3,
) -> Option<(f64, f64, f64)> {
  let d = p - cam.eye;
  let z = d.dot(basis.0);
  if z < f64::from(cam.near) {
    return None;
  }
  let x = d.dot(basis.1) / (z * tangents.0);
  let y = d.dot(basis.2) / (z * tangents.1);
  let sx = (1.0 + x) * 0.5 * f64::from(size.0);
  let sy = (1.0 - y) * 0.5 * f64::from(size.1);
  Some((sx, sy, 1.0 / z))
}

/// Records the first-person hands (R216): the main hand's item, or its arm
/// when it is empty, and the off hand's item on the other side when it
/// holds one. An empty off hand is not drawn. Only the hand that made the
/// player's last first-person swing swings. `side` is the main hand's side
/// (R211). Returns the number of flat triangles recorded.
fn draw_hand(
  batch: &mut FlatBatch,
  textured: &mut TexturedBatch,
  models: &EntityModel,
  atlas: &TextureAtlas,
  cam: &Camera,
  side: MainHand,
  scene: &Scene<'_>,
) -> u32 {
  let player = scene.player;
  let since = f64::from(player.ticks_since_hand_swing)
    + f64::from(scene.partial_tick);
  let progress = (since / HAND_SWING_TICKS).min(1.0);
  let swing = (progress * std::f64::consts::PI).sin();
  let swing_of = |hand: Hand| {
    if player.swing_hand == hand {
      swing
    } else {
      0.0
    }
  };
  let main_swing = swing_of(Hand::Main);
  let mut triangles = match player.inventory.hand(Hand::Main) {
    Some(stack) => draw_held(
      batch,
      textured,
      models,
      atlas,
      cam,
      scene,
      (stack, side, main_swing),
    ),
    None => models.draw_hand(batch, cam, side, None, main_swing),
  };
  if let Some(stack) = player.inventory.hand(Hand::Off) {
    let held = (stack, side.opposite(), swing_of(Hand::Off));
    triangles += draw_held(batch, textured, models, atlas, cam, scene, held);
  }
  triangles
}

/// Records one held item in first person, on `side`, at the swing `swing`
/// (R216): a block with box geometry as its textured boxes, an item with a
/// sprite as its extruded model, and anything else as a plain box. Returns
/// the number of flat triangles recorded.
fn draw_held(
  batch: &mut FlatBatch,
  textured: &mut TexturedBatch,
  models: &EntityModel,
  atlas: &TextureAtlas,
  cam: &Camera,
  scene: &Scene<'_>,
  (stack, side, swing): (&ItemStack, MainHand, f64),
) -> u32 {
  let content = scene.world.content();
  let light = light_at(scene.world, BlockPos::containing(cam.eye));
  let kind = stack.def(content).kind;
  if let ItemKind::Block(block_kind) = kind {
    let block = content.blocks.id(block_kind);
    if is_box_model(content.blocks.def(block).model) {
      let tiles = block_face_tiles(block);
      let boxes = block_boxes(content, block);
      models.push_held_boxes(
        textured,
        cam,
        boxes,
        tiles,
        light,
        (side, swing),
      );
      return 0;
    }
  }
  match atlas.item_model(content.items.id(kind)) {
    Some(model) => {
      models.push_held_model(textured, cam, side, model, light, swing);
      0
    }
    None => models.draw_hand(batch, cam, side, Some(stack), swing),
  }
}

/// Records the outline of the block the player looks at (architecture
/// section 8).
fn draw_outline(batch: &mut FlatBatch, pos: BlockPos) {
  let min = Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let aabb = Aabb::new(min, min + Vec3::new(1.0, 1.0, 1.0));
  draw_wire_box(batch, aabb, OUTLINE_RGB);
}

/// Records the borders of every loaded chunk, floor to ceiling (F3+G).
fn draw_chunk_borders(batch: &mut FlatBatch, world: &World) {
  let low = f64::from(world.dimension.heights.min_section() * SECTION_SIZE);
  let high = f64::from(world.dimension.heights.max_y());
  let side = f64::from(CHUNK_WIDTH);
  for pos in world.chunk_positions() {
    draw_chunk_corners(batch, pos, (low, high, side));
  }
}

/// Records the four vertical border lines of one chunk.
fn draw_chunk_corners(
  batch: &mut FlatBatch,
  pos: ChunkPos,
  span: (f64, f64, f64),
) {
  let (low, high, side) = span;
  let x0 = f64::from(pos.min_block_x());
  let z0 = f64::from(pos.min_block_z());
  let x1 = x0 + side;
  let z1 = z0 + side;
  let corners = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)];
  for (x, z) in corners {
    batch.push_line(Vec3::new(x, low, z), Vec3::new(x, high, z), BORDER_RGB);
  }
}

/// Blends every pixel of the frame toward `colour` by `amount` (0 to 1).
fn tint_frame(frame: &mut Framebuffer, colour: Rgb, amount: f32) {
  for c in frame.color.iter_mut() {
    let current = Rgb::from_hex(*c & 0x00FF_FFFF);
    *c = current.lerp(colour, amount).to_u32();
  }
}

/// Moves the frame by a ripple (R254): each row shifts sideways by a sine
/// of its row and the time, and each column shifts up or down by a cosine
/// of its column and the time. Both shifts are at most `amplitude` pixels,
/// so an amplitude of 0 leaves the frame as it is.
fn ripple(frame: &mut Framebuffer, seconds: f64, amplitude: f64) {
  let width = frame.width as usize;
  let height = frame.height as usize;
  let source = frame.color.clone();
  let across: Vec<i64> = (0..height)
    .map(|y| {
      let phase = y as f64 * RIPPLE_FREQUENCY + seconds * RIPPLE_SPEED;
      (amplitude * phase.sin()).round() as i64
    })
    .collect();
  let down: Vec<i64> = (0..width)
    .map(|x| {
      let phase =
        x as f64 * RIPPLE_FREQUENCY * 1.3 - seconds * RIPPLE_SPEED * 0.7;
      (amplitude * phase.cos()).round() as i64
    })
    .collect();
  for y in 0..height {
    for x in 0..width {
      let sx = (x as i64 + across[y]).clamp(0, width as i64 - 1) as usize;
      let sy = (y as i64 + down[x]).clamp(0, height as i64 - 1) as usize;
      frame.color[y * width + x] = source[sy * width + sx];
    }
  }
}

/// Shifts each row of the frame sideways by a sine of its row and time.
fn wobble(frame: &mut Framebuffer, seconds: f64, amplitude: f64) {
  let width = frame.width as usize;
  let height = frame.height as usize;
  let source = frame.color.clone();
  for y in 0..height {
    let phase = y as f64 * NAUSEA_FREQUENCY + seconds * NAUSEA_SPEED;
    let shift = (amplitude * phase.sin()).round() as i64;
    for x in 0..width {
      let sx = (x as i64 + shift).clamp(0, width as i64 - 1) as usize;
      frame.color[y * width + x] = source[y * width + sx];
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn camera(yaw: f32, pitch: f32) -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw,
      pitch,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 256.0,
    }
  }

  #[test]
  fn axes_are_orthonormal_at_every_pitch() {
    for pitch in [-89.0_f32, 0.0, 45.0, 89.0] {
      let (f, r, u) = view_basis(&camera(30.0, pitch));
      assert!((f.length() - 1.0).abs() < 1e-9);
      assert!((r.length() - 1.0).abs() < 1e-9);
      assert!((u.length() - 1.0).abs() < 1e-9);
      assert!(f.dot(r).abs() < 1e-9);
      assert!(f.dot(u).abs() < 1e-9);
    }
  }

  #[test]
  fn centre_pixel_projects_to_the_centre_of_the_frame() {
    let cam = camera(0.0, 0.0);
    let basis = view_basis(&cam);
    let tangents = half_tangents(&cam, 200, 100);
    let p = Vec3::new(0.0, 0.0, 10.0);
    let (sx, sy, inv) = project(&cam, basis, tangents, (200, 100), p)
      .expect("a point ahead is in front of the near plane");
    assert!((sx - 100.0).abs() < 1e-6);
    assert!((sy - 50.0).abs() < 1e-6);
    assert!((inv - 0.1).abs() < 1e-9);
  }

  #[test]
  fn points_behind_the_camera_do_not_project() {
    let cam = camera(0.0, 0.0);
    let basis = view_basis(&cam);
    let tangents = half_tangents(&cam, 64, 64);
    let behind = Vec3::new(0.0, 0.0, -5.0);
    assert!(project(&cam, basis, tangents, (64, 64), behind).is_none());
  }

  #[test]
  fn frustum_keeps_a_section_ahead_and_culls_one_behind() {
    let cam = camera(0.0, 0.0);
    let tangents = half_tangents(&cam, 64, 64);
    let rast = Rasterizer::new(&cam, 64, 64);
    let ahead = section_corners(&rast, Vec3::new(-8.0, -8.0, 20.0));
    let behind = section_corners(&rast, Vec3::new(-8.0, -8.0, -40.0));
    assert!(in_frustum(&ahead, &cam, tangents));
    assert!(!in_frustum(&behind, &cam, tangents));
  }

  #[test]
  fn weather_takes_r10_levels_off_the_sky_light() {
    assert_eq!(weather_factor(0.0, 0.0), 1.0);
    assert!((weather_factor(1.0, 0.0) - 12.0 / 15.0).abs() < 1e-6);
    assert!((weather_factor(0.0, 1.0) - 10.0 / 15.0).abs() < 1e-6);
  }

  #[test]
  fn spec_13_1_1_chunk_fades_in_over_its_fade_time() {
    assert_eq!(fade_amount(5.0, 4.0, 0.0), 1.0);
    assert!((fade_amount(4.375, 4.0, 0.75) - 0.5).abs() < 1e-6);
    assert_eq!(fade_amount(9.0, 4.0, 0.75), 1.0);
  }

  #[test]
  fn r254_the_portal_ripple_grows_with_its_amplitude() {
    let moved = |amplitude: f64| {
      let mut frame = Framebuffer::new(64, 48);
      for (i, c) in frame.color.iter_mut().enumerate() {
        *c = i as u32;
      }
      let before = frame.color.clone();
      ripple(&mut frame, 1.5, amplitude);
      frame
        .color
        .iter()
        .zip(&before)
        .filter(|(after, before)| after != before)
        .count()
    };
    assert_eq!(moved(0.0), 0, "no portal, no warp");
    assert!(moved(2.0) > 0, "a small warp moves some pixels");
    assert!(moved(8.0) > moved(2.0), "more progress moves more pixels");
  }

  #[test]
  fn frame_is_the_window_over_the_render_scale() {
    assert_eq!(frame_size((640, 480), 2), (320, 240));
    assert_eq!(frame_size((3, 1), 2), (1, 1));
    assert_eq!(frame_size((1920, 1080), 1), (1920, 1080));
    assert_eq!(frame_size((2560, 1440), 1), (1280, 720));
    assert_eq!(frame_size((3840, 2160), 1), (1920, 1080));
  }

  #[test]
  fn present_upscales_by_nearest_neighbour() {
    let settings = RenderSettings {
      render_scale: 1,
      ..RenderSettings::default()
    };
    let mut r = Renderer::new(Content::get(), settings, 2, 2);
    r.frame.color = vec![1, 2, 3, 4];
    let mut out = vec![0_u32; 16];
    r.present(&mut out, 4, 4);
    assert_eq!(out[0], 1);
    assert_eq!(out[3], 2);
    assert_eq!(out[12], 3);
    assert_eq!(out[15], 4);
  }
}
