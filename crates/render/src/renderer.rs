//! Renderer: the frame rendering entry point (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use haiku_content::{
  ArmorMaterial, ArmorPiece, Biome, BiomeDef, Content, ItemKind, ItemUse,
  MobKind, RenderLayer, StatusEffect,
};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, Rgb, SectionPos, Vec3, CHUNK_WIDTH, SECTION_SIZE,
};
use haiku_items::{Hand, ItemStack};
use haiku_mobs::{Entity, EntityKind};
use haiku_player::{MainHand, Perspective, FULL_DRAW_TICKS};
use haiku_world::{ChunkStatus, World};

use crate::adapter_report::AdapterReport;
use crate::mob_look::MobLook;
use crate::armour_looks::ArmourLooks;
use crate::boat_model::{push_boat, seated_creature};
use crate::camera::Camera;
use crate::compass_needle::{NeedleView, GLOW_FRAME};
use crate::eat_motion::eat_shift;
use crate::entity_model::{draw_wire_box, EntityModel};
use crate::entity_range::draw_list;
use crate::flat_batch::FlatBatch;
use crate::fog::Fog;
use crate::framebuffer::Framebuffer;
use crate::gpu_device::GpuDevice;
use crate::gpu_error::GpuError;
use crate::gpu_frame::FrameUniform;
use crate::gpu_surface::GpuSurface;
use crate::gpu_world::GpuWorld;
use crate::gpu_world_frame::WorldFrame;
use crate::gui_painter::GuiPainter;
use crate::hud::draw as draw_hud_overlay;
use crate::item_layer::look_layers;
use crate::hud_state::HudState;
use crate::light_map::{
  night_vision_floor, LightMap, NETHER_AMBIENT, OVERWORLD_AMBIENT,
};
use crate::lod::{chunk_reach, Lod};
use crate::lod_cache::LodCache;
use crate::mesh_need::MeshNeed;
use crate::mesh_workers::MeshWorkers;
use crate::overlay::Overlay;
use crate::overlay_stage::OverlayStage;
use crate::pedestal_draw::push_pedestal;
use crate::pack_image::PackImage;
use crate::range_section::RangeSection;
use crate::rasterizer::Rasterizer;
use crate::render_counts::RenderCounts;
use crate::render_parts::RenderParts;
use crate::render_settings::RenderSettings;
use crate::render_stats::RenderStats;
use crate::render_timing::RenderTiming;
use crate::scene::Scene;
use crate::screen_effects::ScreenEffects;
use crate::section_mesh::SectionMesh;
use crate::section_snapshot::SectionSnapshot;
use crate::shown::Shown;
use crate::sign_face::push_sign_text;
use crate::skin::Skin;
use crate::sky_art::SkyArt;
use crate::sky_input::SkyInput;
use crate::sky_renderer::{fog_colour, SkyRenderer, END_FOG_COLOUR};
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::textured_batch::TexturedBatch;
use crate::textured_draw::draw_textured;
use crate::chest_lid::push_chest_lid;
use crate::shulker_lid::push_shulker_lid;
use crate::small_entities::push_small_entity;
use crate::textured_items::{
  block_boxes, block_face_tiles, is_box_model, light_at, push_crack,
  push_dropped_item,
};
use crate::potion_look::{potion_look, tint_of};
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The black of cleared frames and sleep darkening (L6016 step 6).
const BLACK: Rgb = Rgb::from_hex(0x00_00_00);

/// The share of a full draw at which a bow shows its second picture
/// (L6101).
const SECOND_PULL: f64 = 0.65;

/// The share of a full draw at which a bow shows its last picture
/// (L6101).
const LAST_PULL: f64 = 0.9;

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

/// The most pixels the internal frame may have (R160). The limit dates
/// from the time the composed picture was read back to the CPU every
/// frame: at 4K that readback alone took about 50 ms, so a bigger window
/// renders at a higher scale. It stays now that the window shows the
/// frame without a readback, since the HUD and the screens are still
/// painted on the CPU at frame size, and a frame that is read back (a
/// screenshot, the old way of presenting) still pays for its size.
/// 1920 by 1080 fits.
const MAX_FRAME_PIXELS: u64 = 2_100_000;

/// The largest render scale the budget may raise a window to (R160).
const MAX_RENDER_SCALE: u32 = 8;

/// Where the Nether's fog starts, in blocks from the eye (Spec 13.1.5
/// (L6035)).
const NETHER_FOG_START: f64 = 10.0;

/// Where the Nether's fog is full, in blocks from the eye (Spec 13.1.5
/// (L6035)).
const NETHER_FOG_END: f64 = 96.0;

/// The height of the Nether roof's top surface: the bedrock layer is
/// 127, so an eye at or above this stands on the roof (stronghold design
/// 13.4, R538).
const NETHER_ROOF_Y: f64 = 128.0;

/// How far full rain blends the light of the sky toward that of the night
/// (L246).
const RAIN_BLEND: f32 = 0.3125;

/// How far full thunder blends the light of the sky toward that of the
/// night (L246).
const THUNDER_BLEND: f32 = 0.527_343_75;

/// The colour of the sky's light at night (L204).
const NIGHT_LIGHT_RGB: Rgb = Rgb::from_hex(0x7A_7AFF);

/// The factor of the sky's light at night (L204).
const NIGHT_LIGHT_FACTOR: f32 = 0.24;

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
/// the first-person hand, and the screen effects. `draw_hud` and `gui`
/// paint the HUD and the screens into the overlay, a layer of their own,
/// and `compose` lays it over the frame (lag stage 27). A frame is
/// `draw_world` or `clear_gui_background`, then the painting, then
/// `compose`, and only then is it read with `framebuffer` or `present`.
/// Chunk meshes are built on worker threads and kept until their chunk
/// is forgotten.
///
/// On the GPU path the world stays on the GPU after `draw_world`. The
/// screen effects and the overlay are laid over it there by `compose`,
/// which reads the finished picture back into the framebuffer, so the
/// framebuffer holds nothing of the frame before `compose`.
///
/// In a window (`use_window`) the frame ends with `show` in place of
/// `compose`: the same composite pass draws the finished picture into
/// the window's own surface, at the size of the window, and nothing is
/// read back (lag stage 27, the present to the window). A frame that is
/// wanted on the CPU as well, as for a screenshot, calls `compose`
/// before `show`.
#[derive(Debug)]
pub struct Renderer {
  /// The catalog, for biomes, mobs, items, and blocks.
  content: &'static Content,
  /// The settings the frames are drawn with.
  settings: RenderSettings,
  /// The colour and depth buffers at window size over `render_scale`.
  frame: Framebuffer,
  /// The HUD and the screens of the frame, at the size of `frame`, which
  /// `compose` lays over it (lag stage 27).
  overlay: Overlay,
  /// Where the overlay stands between the start of the frame and its
  /// reading.
  overlay_stage: OverlayStage,
  /// Whether a painter was handed out since the overlay was last
  /// emptied, so that its texels may hold paint: that of this frame, or
  /// that of an earlier frame when this one has not painted. `compose`
  /// empties such old paint before it shows the overlay.
  overlay_holds_paint: bool,
  /// The screen effects of the frame. The CPU path applies them to the
  /// frame in `draw_world`. The GPU path keeps them here until `compose`
  /// sends them to the composite pass. A frame with no world has none.
  effects: ScreenEffects,
  /// The framebuffer the sky of the title panorama is drawn into before
  /// the painter copies it into the overlay. It is empty until a
  /// panorama is painted, and the painter gives it the size of `frame`.
  sky_frame: Framebuffer,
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
  /// The viewer whose reading the needle of an Ender Compass shows in the
  /// screens, set whenever a world frame or the HUD is drawn (R537).
  needle: Option<NeedleView>,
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
      overlay: Overlay::new(fw, fh),
      overlay_stage: OverlayStage::Fresh,
      overlay_holds_paint: false,
      effects: ScreenEffects::none((fw, fh)),
      sky_frame: Framebuffer::new(0, 0),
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
      needle: None,
    }
  }

  /// Resizes the window to `width` by `height` pixels.
  ///
  /// The surface of the window, when there is one (`use_window`), is
  /// only marked stale here. It is configured once, by the next `show`,
  /// so a window that is dragged to a new size does not wait for the GPU
  /// on every size on the way.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0.
  pub fn resize(&mut self, width: u32, height: u32) {
    assert!(width > 0 && height > 0, "the window must not be empty");
    self.window = (width, height);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.resize_window(self.window);
    }
    let (fw, fh) = frame_size(self.window, self.settings.render_scale);
    self.size_frame(fw, fh);
  }

  /// Makes the frame and its overlay `width` by `height` pixels, both
  /// empty, as at the start of a frame. The screen effects are sized for
  /// a frame, so those of the old size are dropped with it.
  fn size_frame(&mut self, width: u32, height: u32) {
    self.frame = Framebuffer::new(width, height);
    self.overlay = Overlay::new(width, height);
    self.overlay_stage = OverlayStage::Fresh;
    self.overlay_holds_paint = false;
    self.effects = ScreenEffects::none((width, height));
  }

  /// Sets the skin the inventory draws the player with, or None for the
  /// plain colours (R162).
  pub fn set_skin(&mut self, skin: Option<Skin>) {
    self.models.set_skin(skin);
  }

  /// Sets the picture a mob of `kind` is drawn with, or None for its
  /// colours (R437).
  pub fn set_mob_skin(&mut self, kind: MobKind, skin: Option<PackImage>) {
    self.models.set_mob_skin(kind, skin);
  }

  /// Sets the picture of a sheep's white wool, or None to draw it plain
  /// (R557).
  ///
  /// # Panics
  ///
  /// When the picture does not hold the nets of the wool (R564).
  pub fn set_wool(&mut self, picture: Option<&PackImage>) {
    self.models.set_wool(picture);
  }

  /// Sets the picture of the worn wings, or None for the plain ones (R558).
  ///
  /// # Panics
  ///
  /// When the picture is in no layout of the wings.
  pub fn set_wings(&mut self, picture: Option<PackImage>) {
    self.models.set_wings(picture);
  }

  /// Sets the pictures of worn armour that is dyed or trimmed (R565, R566).
  /// Without them dyed leather is the built-in one in the colour of the
  /// dye, and a trim shows nothing.
  pub fn set_armour_looks(&mut self, looks: ArmourLooks) {
    self.models.set_armour_looks(looks);
  }

  /// Sets the texture of worn armour of `piece` in `material`, or None for
  /// the built-in one (R556).
  pub fn set_armour(
    &mut self,
    piece: ArmorPiece,
    material: ArmorMaterial,
    picture: Option<PackImage>,
  ) {
    self.models.set_armour(piece, material, picture);
  }

  /// The picture a mob of `kind` is drawn with, or None for its colours
  /// (R437, R438).
  pub fn mob_skin(&self, kind: MobKind) -> Option<&PackImage> {
    self.models.mob_skin(kind)
  }

  /// Sets the picture that a creature of the look `look` is drawn with: a
  /// baby, or a cold or a warm coat (R571). None draws it with a nearer
  /// picture. Returns false, and keeps nothing, for a picture that does
  /// not hold the layout of the look.
  ///
  /// # Panics
  ///
  /// When `look` is a plain one, whose picture `set_mob_skin` sets.
  pub fn set_look_skin(
    &mut self,
    look: MobLook,
    skin: Option<PackImage>,
  ) -> bool {
    self.models.set_look_skin(look, skin)
  }

  /// Sets the picture of a lamb's white wool, or None to draw it plain
  /// (R571). Returns false, and keeps nothing, for a picture that does
  /// not hold the layout of the lamb's wool.
  pub fn set_baby_wool(&mut self, picture: Option<&PackImage>) -> bool {
    self.models.set_baby_wool(picture)
  }

  /// The picture a creature of the look `look` is drawn with, or None
  /// when it has none of its own (R571).
  pub fn look_skin(&self, look: MobLook) -> Option<&PackImage> {
    self.models.look_skin(look)
  }

  /// Replaces the render settings used from the next frame on.
  ///
  /// A new `render_scale` resizes the framebuffer and its overlay at
  /// once.
  pub fn set_settings(&mut self, s: RenderSettings) {
    self.sky.set_fancy_clouds(s.fancy_clouds);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.set_fancy_clouds(s.fancy_clouds);
    }
    let (fw, fh) = frame_size(self.window, s.render_scale);
    if (fw, fh) != (self.frame.width, self.frame.height) {
      self.size_frame(fw, fh);
    }
    self.settings = s;
  }

  /// Sets the pictures of the sky that a resource pack gives: the sun,
  /// the moon of each phase, and the End sky (R570). A part without a
  /// picture keeps its built-in look, and the art of no pack
  /// (`SkyArt::default`) gives the whole built-in sky back. Both ways of
  /// drawing take the pictures from the next frame on.
  pub fn set_sky_art(&mut self, art: SkyArt) {
    self.sky.set_art(art);
  }

  /// Draws the world of `scene` into the framebuffer.
  ///
  /// Order (architecture section 8): sky and celestial bodies, the chunk
  /// meshes (opaque and cutout front to back, translucent back to
  /// front), entities, fog, the first-person hand, the hitbox, chunk
  /// border, and block outline overlays, then the screen effects of
  /// nausea, freezing, and sleep. The GPU path draws the same passes on
  /// the GPU when `use_gpu` was called. It leaves the picture there, and
  /// keeps the screen effects for the composite pass of `compose`, which
  /// applies them on the GPU and reads the colour back (lag stage 27).
  /// Nothing waits for the GPU here. A caller that draws frame after
  /// frame ends each with a call that waits or paces: `compose`, whose
  /// readback waits, `show`, which waits for the surface's next texture,
  /// or `show_offscreen`, which waits for the GPU. Without one it submits
  /// frames faster than the GPU draws them.
  ///
  /// A new frame starts here, so the overlay counts as empty: what was
  /// painted into it before is not shown again.
  ///
  /// Returns the wall time of its parts (stage 10b). The steps of the
  /// composite are not among them: `compose` returns those.
  ///
  /// # Panics
  ///
  /// When the eye's chunk is not loaded, or the camera settings are out
  /// of range (see `Camera::of`).
  pub fn draw_world(&mut self, scene: &Scene<'_>) -> RenderTiming {
    let started = Instant::now();
    self.begin_overlay();
    // Water, lava, fire and the Nether Portal move with time, and the
    // slots that changed go to the GPU (R254, R556).
    let changed = self.atlas.animate(scene.seconds);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.write_slots(&self.atlas, &changed);
      // The skin sheet follows the pictures of the models (lag stage 16).
      gpu.sync_skins(&self.models);
      // The sky sheet follows the pictures of the sky (R570).
      gpu.sync_sky(&self.sky);
    }
    let cam = Camera::of(scene, &self.settings);
    let biome = eye_biome(scene.world, cam.eye, self.content);
    let partial = scene.partial_tick;
    let needle = NeedleView::of(scene);
    self.needle = Some(needle);
    let rain = scene.world.weather.rain(partial);
    let thunder = scene.world.weather.thunder(partial);
    let (light_colour, sky_factor) =
      weathered_light(scene.world.clock.light_tint(), rain, thunder);
    // A dimension with no sky (the Nether) has no daylight, a warm light
    // floor, a fixed fog colour, and its own fog band (Spec 13.1.3,
    // 13.1.5, R249).
    let plain = !scene.world.dimension.has_skylight;
    // The End has a fixed black sky over purple fog and no day cycle, so
    // its fog is the End fog whatever the clock says (Spec 1.8.3 [L324],
    // R394).
    let end_sky = scene.world.dimension.end_sky;
    // Night Vision raises the ambient floor of every cell (Spec 13.1.3
    // step 2, 10.9.2).
    let night =
      scene.player.effects.get(StatusEffect::NightVision).is_some();
    let light = if plain {
      let gamma = self.settings.gamma;
      let ambient = night_vision_floor(NETHER_AMBIENT, night);
      LightMap::build_in(0.0, light_colour, gamma, ambient)
    } else {
      let ambient = night_vision_floor(OVERWORLD_AMBIENT, night);
      LightMap::build_in(
        sky_factor,
        light_colour,
        self.settings.gamma,
        ambient,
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
    let ramp = if plain { nether_fog(cam.eye.y) } else { None };
    let fog = Fog::for_view(scene.world, cam.eye, biome, overworld)
      .with_dimension_ramp(ramp);
    // Inside a fluid or powder snow the sky lies past the end of the fog,
    // so it is the fog colour alone, as in a dimension with no sky (L6034,
    // R572).
    let flat_sky = plain || fog.environment().is_some();
    let sky_fog = if flat_sky {
      fog.colour()
    } else {
      biome.fog_color
    };
    let render_blocks =
      f64::from(self.settings.render_distance) * f64::from(CHUNK_WIDTH);
    let eye_chunk = BlockPos::containing(cam.eye).chunk();
    let sections = in_range_sections(
      scene.world,
      eye_chunk,
      self.settings.render_distance,
    );
    let mesh_started = Instant::now();
    let meshes_built = self.refresh_meshes(scene, cam.eye, &sections);
    let mesh_build = mesh_started.elapsed();
    let (order, culled) =
      self.visible_sections(&cam, scene.seconds, &sections);
    let held = u32::try_from(self.meshes.held())
      .expect("a mesh count fits in a u32");
    self.world_batch.clear();
    self.hand_batch.clear();
    self.overlay_batch.clear();
    self.textured.clear();
    self.hand_textured.clear();
    let mut triangles = 0;
    // The draw calls of the section layers and the batches (stage 13).
    let mut draws: u32 = 0;
    // The steps of the GPU frame, which stay zero on the CPU path.
    let mut parts = RenderParts::default();
    let mut entities_drawn = 0;
    let distance = self.settings.render_distance;
    let entities_started = Instant::now();
    let view = half_tangents(&cam, self.frame.width, self.frame.height);
    for id in draw_list(scene.entities, &cam, distance, view) {
      let Some(entity) = scene.entities.get(id) else {
        continue;
      };
      let mark = self.world_batch.mark();
      if let EntityKind::Item(item) = &entity.kind {
        let textured = push_dropped_item(
          &mut self.textured,
          entity,
          &item.stack,
          partial,
          &self.atlas,
          (scene.world, &needle),
        );
        if textured {
          entities_drawn += 1;
          continue;
        }
      }
      if let EntityKind::Boat(boat) = &entity.kind {
        push_boat(&mut self.textured, entity, boat, partial, scene.world);
        entities_drawn += 1;
        continue;
      }
      // TNT, falling blocks, thrown items, arrows and orbs show the
      // pictures of the pack, when it has them (R556).
      if push_small_entity(
        &mut self.textured,
        entity,
        partial,
        cam.eye,
        (&self.atlas, scene.world),
      ) {
        entities_drawn += 1;
        continue;
      }
      // A creature in the back seat of a boat is drawn seated (R568).
      let seated = seated_creature(scene.entities, entity, self.content);
      let entity: &Entity = &seated;
      let mut drawn =
        self
          .models
          .draw_entity(&mut self.world_batch, entity, partial);
      // What a creature holds in its hand (R537). A creature that holds
      // nothing costs one check.
      drawn += self.models.push_mob_held(
        (&mut self.textured, &mut self.world_batch),
        entity,
        partial,
        (&self.atlas, scene.world),
      );
      // A model takes the light of its place, but a lightning bolt and an
      // experience orb glow (L5997, R572).
      let glows = matches!(
        entity.kind,
        EntityKind::LightningBolt(_) | EntityKind::ExperienceOrb(_)
      );
      if !glows {
        let place = body_cell(&entity.body, partial);
        let lit = lit_colour(scene.world, &light, place);
        self.world_batch.darken_since(mark, lit);
      }
      if drawn > 0 {
        entities_drawn += 1;
      }
      triangles += drawn;
    }
    let mut entities_time = entities_started.elapsed();
    // The lids of the chests and shulker boxes in the visible sections,
    // drawn apart from their bodies (R223, R237), and the text on the
    // front faces of their signs (R439).
    for (pos, _) in &order {
      let Some((mesh, _)) = self.meshes.shown(*pos) else {
        continue;
      };
      for &chest in mesh.chests() {
        push_chest_lid(&mut self.textured, scene, chest, partial);
        push_shulker_lid(&mut self.textured, scene, chest, partial);
      }
      for &sign in mesh.signs() {
        push_sign_text(&mut self.world_batch, scene, sign);
      }
      // The items on pedestals and the ritual of the eyes (R537).
      for &pedestal in mesh.pedestals() {
        push_pedestal(
          (&mut self.textured, &mut self.world_batch),
          scene,
          (&self.atlas, &needle),
          pedestal,
        );
      }
    }
    let first_person = scene.player.perspective == Perspective::FirstPerson;
    // APPROX: an invisible player's model, with its armor and held
    // items, is not drawn in the third person (Spec 10.9.2). The shadow
    // is not checked for this.
    let invisible =
      scene.player.effects.get(StatusEffect::Invisibility).is_some();
    if !first_person && !invisible {
      let time = scene.world.game_time as f64 + f64::from(partial);
      let mark = self.world_batch.mark();
      triangles += self.models.draw_player(
        &mut self.world_batch,
        scene.player,
        time,
        partial,
      );
      let place = body_cell(&scene.player.body, partial);
      let lit = lit_colour(scene.world, &light, place);
      self.world_batch.darken_since(mark, lit);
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
      // The bare arm takes the light at the eye, as a held item does.
      let place = BlockPos::containing(cam.eye);
      let lit = lit_colour(scene.world, &light, place);
      self.hand_batch.darken_since((0, 0), lit);
    }
    if let Some(mining) = scene.player.mining {
      // No crack shows before a tenth of the progress (the block
      // breaking spec, section 7 rule 5).
      let stage = mining
        .crack_stage()
        .filter(|_| scene.world.block(mining.pos).is_some());
      if let Some(stage) = stage {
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
      let hitboxes_started = Instant::now();
      self.draw_hitboxes(scene, &cam);
      entities_time += hitboxes_started.elapsed();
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
      colours: (biome.sky_color, sky_fog),
      partial,
      size: (self.frame.width, self.frame.height),
      plain: flat_sky,
      end_sky: end_sky && !flat_sky,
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
      // The hand is drawn on the GPU, in a pass with its own depth.
      let world = WorldFrame {
        frame,
        eye: cam.eye,
        size: (self.frame.width, self.frame.height),
        light: &light,
        sections: &order,
        world: &self.world_batch,
        hand: &self.hand_batch,
        lines: &self.overlay_batch,
        textured: &self.textured,
        hand_textured: &self.hand_textured,
      };
      let (calls, gpu_parts) = gpu.draw(&world, &sky);
      draws += calls;
      parts = gpu_parts;
    } else {
      if flat_sky {
        self.frame.clear(sky_fog);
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
      let (section_draws, section_tris) =
        self.draw_sections(&cam, &light, overworld, &order);
      // The section layers, then the textured, world, and line batches,
      // which are one call each (stage 13).
      draws += section_draws + 3;
      triangles += section_tris;
      triangles += draw_textured(
        &mut self.frame,
        &cam,
        &self.atlas,
        &light,
        overworld,
        &self.textured,
      );
      self.world_batch.fill(&mut self.frame, &cam, &self.models);
      fog.apply(&mut self.frame, &cam, render_blocks);
      self.overlay_batch.draw_lines(&mut self.frame, &cam);
    }
    let hand_started = Instant::now();
    // The GPU path has drawn the hand in its own pass. The CPU path
    // draws it over the finished frame here.
    if hand_shown && self.gpu.is_none() {
      self.draw_hand_overlay(&cam, &light, overworld);
    }
    let hand_time = hand_started.elapsed();
    let effects_started = Instant::now();
    let size = (self.frame.width, self.frame.height);
    self.effects = ScreenEffects::of(scene, size);
    // The GPU path applies the effects in its composite pass (`compose`).
    if self.gpu.is_none() {
      self.effects.apply(&mut self.frame);
    }
    let parts = parts.with_overlays(hand_time, effects_started.elapsed());
    let frame_time = started.elapsed();
    let frame_ms = frame_time.as_secs_f32() * 1000.0;
    self.stats = RenderStats {
      sections_drawn,
      sections_meshing: self.workers.in_flight() as u32,
      triangles,
      entities_drawn,
      frame_ms,
    };
    let counts = RenderCounts::new(draws, sections_drawn, culled, held);
    RenderTiming::new(frame_time, entities_time, mesh_build, meshes_built)
      .with_counts(counts)
      .with_parts(parts)
  }

  /// Draws the world on the GPU from the next frame on (architecture
  /// section 8, R135). The HUD and the screens are still painted on the
  /// CPU, into the overlay, and the GPU lays the overlay over the world
  /// (lag stage 27).
  ///
  /// Meshes already built are uploaded now, and later ones as they
  /// arrive.
  ///
  /// Every picture is read back from here on: `compose` brings it to
  /// the framebuffer, for the modes with no window and for a window that
  /// presents the old way. `show` needs `use_window` instead.
  ///
  /// # Errors
  ///
  /// When no GPU adapter or device is available. The caller decides
  /// whether that ends the program; there is no silent fallback.
  pub fn use_gpu(&mut self) -> Result<(), GpuError> {
    let device = GpuDevice::new()?;
    self.start_gpu(device, None);
    Ok(())
  }

  /// Draws the world on the GPU from the next frame on, as `use_gpu`
  /// does, and shows the frames in `window` (lag stage 27, the present
  /// to the window). `show` then draws the finished picture straight
  /// into the window's surface, at the size the renderer was last told
  /// (`with_atlas`, `resize`), with no readback and no scaling on the
  /// CPU. `compose` still reads a frame back when it is asked to.
  ///
  /// `display` is the connection to the window system that `window`
  /// belongs to, as the event loop hands it out. The window is kept for
  /// as long as the renderer lives, since its surface is made from it,
  /// and made again from it after a loss.
  ///
  /// # Errors
  ///
  /// When the surface of the window cannot be made, no GPU adapter can
  /// draw to it, no device is available, or the surface offers no 8-bit
  /// format without a gamma step (`GpuError::SurfaceFormat`, which lists
  /// what it offers). The caller decides whether that ends the program;
  /// there is no silent fallback, neither to another format nor to
  /// `use_gpu`.
  pub fn use_window<W>(
    &mut self,
    display: Box<dyn wgpu::wgt::WgpuHasDisplayHandle>,
    window: W,
  ) -> Result<(), GpuError>
  where
    W: wgpu::WindowHandle + 'static,
  {
    let window: Arc<dyn wgpu::WindowHandle> = Arc::new(window);
    let (device, surface) =
      GpuDevice::for_window(display, window, self.window)?;
    self.start_gpu(device, Some(surface));
    Ok(())
  }

  /// Builds the GPU world on `device`, which shows its frames in
  /// `surface` when there is one, and uploads the meshes already built.
  fn start_gpu(&mut self, device: GpuDevice, surface: Option<GpuSurface>) {
    let fancy = self.settings.fancy_clouds;
    let mut gpu = GpuWorld::new(device, surface, &self.atlas, fancy);
    for mesh in self.meshes.shown_meshes() {
      gpu.upload_section(mesh);
    }
    self.gpu = Some(gpu);
  }

  /// The GPU adapter in use, or None when the world is drawn on the CPU.
  pub fn gpu_adapter(&self) -> Option<&AdapterReport> {
    self.gpu.as_ref().map(GpuWorld::adapter)
  }

  /// Fills the whole framebuffer with `rgb`, for screens with no world.
  ///
  /// A new frame starts here, so the overlay counts as empty. The frame
  /// under it is the plain colour, so no world of an earlier frame shows
  /// where a screen leaves the overlay empty or translucent. Such a
  /// frame has no screen effects.
  ///
  /// On the GPU path the world target is cleared to the colour, and the
  /// framebuffer takes it when `compose` reads the picture back.
  pub fn clear_gui_background(&mut self, rgb: Rgb) {
    let size = (self.frame.width, self.frame.height);
    self.effects = ScreenEffects::none(size);
    match self.gpu.as_mut() {
      Some(gpu) => gpu.clear_world(size, rgb),
      None => self.frame.clear(rgb),
    }
    self.begin_overlay();
  }

  /// Starts the overlay of a new frame. Its texels are not emptied here
  /// but when the first painter of the frame is handed out (`gui`), so a
  /// frame that paints nothing does not pay for it, and the time of the
  /// emptying falls to the painting.
  fn begin_overlay(&mut self) {
    self.overlay_stage = OverlayStage::Fresh;
  }

  /// Draws the first-person hand over the finished frame. The hand has its
  /// own depth, cleared first, so no block between the eye and the hand
  /// hides it (R171).
  fn draw_hand_overlay(&mut self, cam: &Camera, light: &LightMap, fog: Rgb) {
    let (w, h) = (self.frame.width, self.frame.height);
    if self.hand_frame.width != w || self.hand_frame.height != h {
      self.hand_frame = Framebuffer::new(w, h);
    }
    self.hand_frame.clear(Rgb::from_hex(0));
    self
      .hand_batch
      .fill(&mut self.hand_frame, cam, &self.models);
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

  /// Paints the HUD into the overlay, unless it is hidden (12.5). The
  /// overlay is laid over the hand and the screen effects, so the HUD
  /// stays on top of both (R171).
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0, or the overlay of this frame was already laid
  /// over it (see `gui`).
  pub fn draw_hud(
    &mut self,
    scene: &Scene<'_>,
    hud: &HudState,
    gui_scale: u32,
  ) {
    if hud.hidden {
      return;
    }
    let main_hand = self.settings.main_hand;
    self.needle = Some(NeedleView::of(scene));
    let mut gui = self.gui(gui_scale);
    draw_hud_overlay(&mut gui, scene, hud, main_hand);
  }

  /// A painter into the overlay of the frame, for the game's screens.
  /// The first painter of a frame empties the overlay first. What is
  /// painted shows in the frame once `compose` has laid it over.
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0, or the overlay of this frame was already laid
  /// over it or shown: a frame is painted in full before `compose` and
  /// `show`, and the next painting starts with `draw_world` or
  /// `clear_gui_background`.
  pub fn gui(&mut self, gui_scale: u32) -> GuiPainter<'_> {
    match self.overlay_stage {
      OverlayStage::Fresh => self.overlay.clear(),
      OverlayStage::Painted => {}
      OverlayStage::Composed | OverlayStage::Shown => panic!(
        "the overlay was laid over the frame: start the next frame \
         before painting again"
      ),
    }
    self.overlay_stage = OverlayStage::Painted;
    self.overlay_holds_paint = true;
    let mut painter = GuiPainter::new(
      &mut self.overlay,
      &mut self.sky_frame,
      gui_scale,
      self.content,
      &self.sky,
      &self.models,
      &self.atlas,
    );
    if let Some(view) = self.needle {
      painter.set_needle(view);
    }
    painter
  }

  /// Lays the overlay over the frame, which finishes the picture of the
  /// frame: the world, the hand and the screen effects under the HUD and
  /// the screens. Call it after the painting and before the frame is
  /// read, written to a file, or presented. A second call in a frame
  /// does nothing.
  ///
  /// On the CPU path a frame in which nothing was painted is left as it
  /// is. On the GPU path the composite pass applies the screen effects
  /// and lays the overlay over the world, and the finished picture is
  /// read back into the framebuffer (lag stage 27), so there every frame
  /// needs this call before it is read.
  ///
  /// A frame in which no painter was handed out shows no HUD: paint that
  /// an earlier frame left in the overlay is emptied first, once.
  ///
  /// In a window the frame is shown with `show`, which reads nothing
  /// back. This call is then only for a frame that is wanted on the CPU,
  /// as for a screenshot: it runs the composite pass once more, into a
  /// target of frame size, and reads that back. It may come before
  /// `show` or after it.
  ///
  /// Returns the times of the composite's steps on the GPU: the overlay
  /// upload, the composite pass, and the readback. They are zero on the
  /// CPU path and for a second call.
  ///
  /// # Panics
  ///
  /// On the GPU path, when no frame was started with `draw_world` or
  /// `clear_gui_background` since the frame size last changed, or when
  /// the composed picture cannot be read back.
  pub fn compose(&mut self) -> RenderParts {
    if self.overlay_stage == OverlayStage::Composed {
      return RenderParts::default();
    }
    self.drop_old_paint();
    let parts = match self.gpu.as_mut() {
      Some(gpu) => gpu
        .compose_to(&self.overlay, &self.effects, &mut self.frame)
        .expect("the composed frame could not be read back"),
      None => {
        if self.overlay_stage == OverlayStage::Painted {
          self.overlay.lay_over(&mut self.frame);
        }
        RenderParts::default()
      }
    };
    self.overlay_stage = OverlayStage::Composed;
    parts
  }

  /// Shows the frame in the window: the composite pass lays the overlay
  /// over the world under the screen effects, as `compose` does, but
  /// into the window's own surface and at the size of the window, and
  /// the surface presents it (lag stage 27, the present to the window).
  /// Nothing is read back and nothing is scaled on the CPU. Call it
  /// after the painting, once a frame.
  ///
  /// The surface is configured here when the window was resized since
  /// the last call, once, whatever the number of resizes. The picture is
  /// that of `present` of the composed frame, texel for texel: the pass
  /// takes the frame texel of each window pixel with the same whole
  /// number map.
  ///
  /// The outcome says what became of the frame. `Shown::Presented` is
  /// the normal case, with the time of the overlay upload inside the
  /// call. `Shown::Skipped` means the surface gave no texture in time or
  /// the window is hidden, and nothing is wrong. `Shown::Outdated` means
  /// the surface no longer fits the window: the caller reads the size of
  /// the window again and gives it to `resize`. A suboptimal surface
  /// still presents, and is configured again before the next frame. A
  /// lost surface is made again once.
  ///
  /// The framebuffer does not hold the frame after this call. A frame
  /// that is read as well calls `compose` too.
  ///
  /// # Errors
  ///
  /// When the surface refuses its configuration, is lost again right
  /// after it was made again, or reports a request that is not valid,
  /// and when the device is lost. Each of them ends the showing of
  /// frames: nothing falls back to another way of presenting.
  ///
  /// # Panics
  ///
  /// When the renderer was not started with `use_window`, or no frame
  /// was started with `draw_world` or `clear_gui_background` since the
  /// frame size last changed.
  pub fn show(&mut self) -> Result<Shown, GpuError> {
    assert!(
      self.gpu.is_some(),
      "show() draws into the surface of the window: start the renderer \
       with use_window() first"
    );
    self.end_painting();
    let gpu = self.gpu.as_mut().expect("the GPU world was checked above");
    gpu.show(&self.overlay, &self.effects)
  }

  /// Composes the frame as `show` does, at the size of the window, into
  /// an offscreen target that stands in for the window's surface, and
  /// waits for the GPU to finish it. Nothing is read back. The frame
  /// bench times this where no window can be opened, so its frames run
  /// the steps of a shown frame.
  ///
  /// Returns the times of the overlay upload, the composite pass, and
  /// the wait for the GPU, which covers the world's passes as well.
  ///
  /// The framebuffer does not hold the frame after this call. A frame
  /// that is read as well calls `compose` too.
  ///
  /// # Errors
  ///
  /// When the device cannot be polled.
  ///
  /// # Panics
  ///
  /// When the world is drawn on the CPU (neither `use_gpu` nor
  /// `use_window` was called), or no frame was started with `draw_world`
  /// or `clear_gui_background` since the frame size last changed.
  pub fn show_offscreen(&mut self) -> Result<RenderParts, GpuError> {
    assert!(
      self.gpu.is_some(),
      "show_offscreen() composes on the GPU: start the renderer with \
       use_gpu() first"
    );
    self.end_painting();
    let gpu = self.gpu.as_mut().expect("the GPU world was checked above");
    gpu.compose_offscreen(&self.overlay, &self.effects, self.window)
  }

  /// Empties the paint that an earlier frame left in the overlay, when
  /// this frame has handed out no painter, so that no composite shows
  /// it. It does so once: an emptied overlay holds no paint.
  fn drop_old_paint(&mut self) {
    if self.overlay_stage == OverlayStage::Fresh && self.overlay_holds_paint
    {
      self.overlay.clear();
      self.overlay_holds_paint = false;
    }
  }

  /// Ends the painting of a frame whose picture is not read back: old
  /// paint is emptied, and the overlay counts as shown, unless `compose`
  /// has already laid it over the frame, which stays readable. Only the
  /// GPU path ends a frame this way, since the CPU path has no picture
  /// but the framebuffer.
  fn end_painting(&mut self) {
    self.drop_old_paint();
    if self.overlay_stage != OverlayStage::Composed {
      self.overlay_stage = OverlayStage::Shown;
    }
  }

  /// The size of the framebuffer in pixels, width then height. Unlike
  /// `framebuffer`, it may be asked at any point of a frame.
  pub fn frame_size(&self) -> (u32, u32) {
    (self.frame.width, self.frame.height)
  }

  /// The framebuffer of the last frame.
  ///
  /// # Panics
  ///
  /// When the HUD or a screen was painted and `compose` was not called,
  /// since the frame would be read without them. On the GPU path, also
  /// when nothing was painted and `compose` was not called, since the
  /// picture of the frame is still on the GPU then: `show` and
  /// `show_offscreen` do not bring it to the framebuffer.
  pub fn framebuffer(&self) -> &Framebuffer {
    self.assert_composed();
    &self.frame
  }

  /// Refuses to read a frame whose overlay was painted and not laid over
  /// it yet, and on the GPU path a frame whose picture was not read back
  /// yet.
  ///
  /// # Panics
  ///
  /// When the overlay is in the `Painted` stage, or the world is drawn
  /// on the GPU and the overlay is not in the `Composed` stage.
  fn assert_composed(&self) {
    assert!(
      self.overlay_stage != OverlayStage::Painted,
      "the overlay was painted and not laid over the frame: call \
       compose() before the frame is read"
    );
    assert!(
      self.gpu.is_none() || self.overlay_stage == OverlayStage::Composed,
      "the picture of the frame is still on the GPU: call compose() \
       before the frame is read"
    );
  }

  /// Copies the framebuffer into `out` by nearest-neighbour upscaling.
  ///
  /// `out` is `width` by `height` pixels in `0x00RRGGBB`, the window's
  /// size.
  ///
  /// # Panics
  ///
  /// When `out` does not hold exactly `width` times `height` pixels, or
  /// the frame may not be read yet (see `framebuffer`).
  pub fn present(&self, out: &mut [u32], width: u32, height: u32) {
    self.assert_composed();
    let (w, h) = (width as usize, height as usize);
    assert!(
      out.len() == w * h,
      "output holds {} pixels, not {w} by {h}",
      out.len()
    );
    let (fw, fh) = (self.frame.width as usize, self.frame.height as usize);
    // The source column of each output column is worked out once, so the
    // per-pixel loop only indexes (the division per pixel was the cost).
    let columns: Vec<usize> =
      (0..w).map(|x| nearest_source(x, w, fw)).collect();
    for y in 0..h {
      let source_row = nearest_source(y, h, fh) * fw;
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
  /// It draws that level once a mesh of it has arrived, and until then it
  /// keeps drawing the level it has. At most `SUBMIT_BUDGET` meshes are
  /// submitted per frame. A section whose chunk border is not loaded yet
  /// is retried on a later frame.
  ///
  /// `sections` holds the sections of `Full` chunks only, so a chunk is
  /// not meshed before it is lit (lag stage 25). A stale section follows
  /// `MeshNeed`: an all-air section stores an empty mesh at once, and a
  /// section far from the eye has one job in flight at a time, whose
  /// result is shown when it arrives.
  ///
  /// Returns the number of meshes the workers finished, the stale ones
  /// included (stage 10b).
  fn refresh_meshes(
    &mut self,
    scene: &Scene<'_>,
    eye: Vec3,
    sections: &[RangeSection],
  ) -> u64 {
    let eye_chunk = BlockPos::containing(eye).chunk();
    let radius = self.settings.render_distance;
    let finished = self.workers.take_finished();
    let built = u64::try_from(finished.len())
      .expect("a mesh count fits in a u64");
    let mut arrived = HashSet::new();
    for mesh in finished {
      let key = (mesh.pos(), mesh.lod());
      // A mesh whose revision is no longer pending was superseded or
      // forgotten, so it is dropped here.
      if self.pending.get(&key) != Some(&mesh.revision()) {
        continue;
      }
      self.pending.remove(&key);
      self.store_mesh(mesh);
      arrived.insert(key);
    }
    let mut wanted = Vec::new();
    let mut done = 0;
    for section in sections {
      let (pos, revision) = (section.pos, section.revision);
      let distance = chunk_reach(pos.chunk(), eye_chunk);
      let lod = Lod::for_distance(distance, radius);
      if self.meshes.is_current(pos, lod, revision) {
        done += 1;
        self.show_level(pos, lod, scene.seconds);
        continue;
      }
      // The section changed while its mesh was made. The mesh is shown all
      // the same (R507), and a newer one is asked for below (R572).
      if !section.empty && arrived.contains(&(pos, lod)) {
        self.show_level(pos, lod, scene.seconds);
      }
      let in_flight = self.pending.get(&(pos, lod)).copied();
      match MeshNeed::of(section.empty, in_flight, revision, distance) {
        MeshNeed::StoreEmpty => {
          // A job in flight for an older state is dropped when it comes.
          self.pending.remove(&(pos, lod));
          self.store_mesh(SectionMesh::new(
            pos,
            revision,
            lod,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
          ));
          done += 1;
          self.show_level(pos, lod, scene.seconds);
        }
        MeshNeed::Wait => {}
        MeshNeed::Submit => {
          let gap = (section_centre(pos) - eye).length_sq();
          wanted.push((gap, pos, lod));
        }
      }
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
    built
  }

  /// Caches `mesh` as the mesh of its section and level. When the section
  /// draws that level, the GPU gets the new mesh in place of the old one
  /// (R365).
  fn store_mesh(&mut self, mesh: SectionMesh) {
    if self.meshes.shows(mesh.pos(), mesh.lod()) {
      if let Some(gpu) = self.gpu.as_mut() {
        gpu.upload_section(&mesh);
      }
    }
    self.meshes.store(mesh);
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

  /// The meshed sections in view, nearest first, each with its fade, and
  /// the number of meshed sections the frustum culled (stage 13).
  ///
  /// A section is in view when its box reaches the frustum (R22). The
  /// fade runs from the second the section first drew (L5973).
  fn visible_sections(
    &self,
    cam: &Camera,
    now: f64,
    sections: &[RangeSection],
  ) -> (Vec<(SectionPos, f32)>, u32) {
    let rast = Rasterizer::new(cam, self.frame.width, self.frame.height);
    let tangents = half_tangents(cam, self.frame.width, self.frame.height);
    let fade_seconds = self.settings.chunk_fade_seconds;
    let mut order: Vec<(f64, SectionPos, f32)> = Vec::new();
    let mut culled: u32 = 0;
    for section in sections {
      // An all-air section shows an empty mesh once `refresh_meshes` has
      // run, so it is passed over without a lookup (lag stage 25).
      if section.empty {
        continue;
      }
      let pos = section.pos;
      let Some((mesh, first)) = self.meshes.shown(pos) else {
        continue;
      };
      if mesh.is_empty() {
        continue;
      }
      let corners = section_corners(&rast, section_origin(pos));
      if !in_frustum(&corners, cam, tangents) {
        culled += 1;
        continue;
      }
      let amount = fade_amount(now, first, fade_seconds);
      let distance = (section_centre(pos) - cam.eye).length_sq();
      order.push((distance, pos, amount));
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let visible: Vec<(SectionPos, f32)> = order
      .into_iter()
      .map(|(_, pos, amount)| (pos, amount))
      .collect();
    (visible, culled)
  }

  /// Draws the visible sections on the CPU, in the order `visible_sections`
  /// gives.
  ///
  /// Opaque and cutout layers go front to back. Translucent layers go
  /// back to front after them. Each section fades in from the fog
  /// colour over `chunk_fade_seconds`. Returns the number of layer draw
  /// calls and the triangle count (stage 13).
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
    let mut calls: u32 = 0;
    for &(pos, amount) in order {
      let (mesh, _) = meshes.shown(pos).expect("a visible section is shown");
      let origin = section_origin(pos);
      let fade = (fog, amount);
      calls += 1;
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Solid,
        origin,
        false,
        |v: &Vertex| Some(texel_colour(atlas, light, fade, v)),
      );
      calls += 1;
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
      calls += 1;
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
    (calls, triangles)
  }

  /// Records the hitboxes of every entity in view and the player
  /// (12.10.2).
  fn draw_hitboxes(&mut self, scene: &Scene<'_>, cam: &Camera) {
    let distance = self.settings.render_distance;
    let view = half_tangents(cam, self.frame.width, self.frame.height);
    for id in draw_list(scene.entities, cam, distance, view) {
      if let Some(entity) = scene.entities.get(id) {
        let aabb = entity.body.aabb();
        self.models.draw_hitbox(&mut self.overlay_batch, aabb);
      }
    }
    let aabb = scene.player.body.aabb();
    self.models.draw_hitbox(&mut self.overlay_batch, aabb);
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

/// The source pixel that window pixel `out` reads along one axis: `out`
/// times `src_len` over `out_len`, rounded down.
///
/// This is the nearest-neighbour map of `present`. A GPU blit that
/// samples at pixel centres would pick other source pixels, so the
/// composite pass of the GPU path computes this integer map itself
/// (present.wgsl), and its tests hold it against this function.
///
/// # Panics
///
/// When `out_len` is 0 or `out` is not below `out_len`.
pub(crate) fn nearest_source(
  out: usize,
  out_len: usize,
  src_len: usize,
) -> usize {
  assert!(out_len > 0, "an axis needs at least one pixel");
  assert!(out < out_len, "pixel {out} is past the axis of {out_len}");
  out * src_len / out_len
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

/// The colour and the factor of the sky's light after the weather: `clear`,
/// those of the clock, blended toward those of the night by the stronger of
/// `rain` and `thunder` (L246, R572). `Weather::thunder` is already scaled
/// by the rain, so in a storm both are high, and their sum would darken
/// twice.
fn weathered_light(
  clear: (Rgb, f32),
  rain: f32,
  thunder: f32,
) -> (Rgb, f32) {
  let (colour, factor) = clear;
  let blend = (RAIN_BLEND * rain).max(THUNDER_BLEND * thunder);
  (
    colour.lerp(NIGHT_LIGHT_RGB, blend),
    factor + (NIGHT_LIGHT_FACTOR - factor) * blend,
  )
}

/// The cell at the middle of `body` at `partial` of the way to the next
/// tick, whose light its model takes (APPROX, R572: the documents name no
/// cell).
fn body_cell(body: &haiku_player::Body, partial: f32) -> BlockPos {
  let aabb = body.aabb();
  let half = 0.5 * (aabb.max.y - aabb.min.y);
  let middle = body.lerp_pos(partial) + Vec3::new(0.0, half, 0.0);
  BlockPos::containing(middle)
}

/// The colour that `light` gives a surface in the cell `pos` (L5997).
fn lit_colour(world: &World, light: &LightMap, pos: BlockPos) -> Rgb {
  let (block, sky) = light_at(world, pos);
  light.sample(block, sky)
}

/// The sections of the `Full` chunks within `radius` chunks of `eye`,
/// each with its revision and whether it holds only air.
///
/// A chunk that is not `Full` yet has no light, and it is lit again when
/// it is finished. Its sections are left out, so that it is meshed once,
/// lit, instead of once dark and once more after its light (lag stage
/// 25). A `Full` chunk stays `Full`, so a section that was meshed is
/// never dropped from the list while its chunk is loaded.
///
/// # Panics
///
/// When a chunk listed as loaded cannot be found.
fn in_range_sections(
  world: &World,
  eye: ChunkPos,
  radius: u32,
) -> Vec<RangeSection> {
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
    if chunk.status != ChunkStatus::Full {
      continue;
    }
    out.reserve(chunk.section_count());
    for i in 0..chunk.section_count() {
      let section = chunk.section(i);
      out.push(RangeSection {
        pos: SectionPos {
          x: chunk_pos.x,
          y: base + i as i32,
          z: chunk_pos.z,
        },
        revision: section.revision(),
        empty: section.is_empty(),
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
pub(crate) fn scale_channels(colour: Rgb, factor: [f32; 3]) -> Rgb {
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
/// Right comes from the yaw alone, so the axes exist at every pitch. A
/// positive roll lowers the left side of the view.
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
/// player's last first-person swing swings. The item that is being eaten
/// or drunk moves to the mouth and bobs there (R504). `side` is the main
/// hand's side (R211). Returns the number of flat triangles recorded.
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
  // The offset of the item of `hand` while it is eaten or drunk (R504).
  let shift_of = |hand: Hand| match player.using {
    Some(using)
      if using.hand == hand
        && matches!(using.kind, ItemUse::Eat | ItemUse::DrinkPotion) =>
    {
      eat_shift(f64::from(using.ticks) + f64::from(scene.partial_tick))
    }
    _ => Vec3::ZERO,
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
      (stack, side, main_swing, shift_of(Hand::Main)),
    ),
    None => models.draw_hand(batch, cam, side, None, main_swing),
  };
  if let Some(stack) = player.inventory.hand(Hand::Off) {
    let held = (
      stack,
      side.opposite(),
      swing_of(Hand::Off),
      shift_of(Hand::Off),
    );
    triangles += draw_held(batch, textured, models, atlas, cam, scene, held);
  }
  triangles
}

/// Records one held item in first person, on `side`, at the swing `swing`
/// (R216), moved by `shift` in the hand frame (R504): a block with box
/// geometry as its textured boxes, an item with a sprite as its extruded
/// model, and anything else as a plain box. The light is the light at the
/// eye, whatever the shift. Returns the number of flat triangles
/// recorded.
fn draw_held(
  batch: &mut FlatBatch,
  textured: &mut TexturedBatch,
  models: &EntityModel,
  atlas: &TextureAtlas,
  cam: &Camera,
  scene: &Scene<'_>,
  (stack, side, swing, shift): (&ItemStack, MainHand, f64, Vec3),
) -> u32 {
  let content = scene.world.content();
  let light = light_at(scene.world, BlockPos::containing(cam.eye));
  // The item is placed from the eye, so the shift moves the eye it is
  // placed from. The frame is still drawn from `cam`.
  let moved = models.held_camera(cam, side, shift);
  let cam = &moved;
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
  // An Ender Compass is held with the picture of its needle, and a
  // needle that glows is fully lit (R537).
  if kind == ItemKind::EnderCompass {
    let frame = NeedleView::of(scene)
      .frame(stack, content)
      .expect("an Ender Compass has a needle picture");
    let light = if frame == GLOW_FRAME { (15.0, 15.0) } else { light };
    let model = atlas.compass_model(frame);
    models.push_held_model(textured, cam, side, model, light, swing);
    return 0;
  }
  // A dyed or a trimmed item is held as its own pictures, each in its
  // colour (R565, R566).
  let layers = look_layers(stack, content, atlas);
  if !layers.is_empty() {
    for layer in layers {
      let look = (swing, tint_of(layer.tint));
      models
        .push_held_tinted(textured, cam, side, layer.model, light, look);
    }
    return 0;
  }
  // A bow that is being drawn shows its pull (R553).
  let drawn = bow_picture(scene, stack).and_then(|p| atlas.bow_model(p));
  let model = drawn.or_else(|| atlas.item_model(content.items.id(kind)));
  match model {
    Some(model) => {
      models.push_held_model(textured, cam, side, model, light, swing);
      // A potion bottle or a tipped arrow holds its coloured layer in the
      // colour of the potion (R547).
      if let Some((layer, color)) = potion_look(stack, content) {
        if let Some((_, layer_model)) = atlas.liquid(layer) {
          let look = (swing, tint_of(color));
          models
            .push_held_tinted(textured, cam, side, layer_model, light, look);
        }
      }
      0
    }
    None => models.draw_hand(batch, cam, side, Some(stack), swing),
  }
}

/// The picture of a drawn bow that `stack` shows in the player's hand: 0
/// the first pull, 1 from 0.65 and 2 from 0.9 of a full draw (L6101), or
/// None when the player is not drawing this stack (R553).
fn bow_picture(scene: &Scene<'_>, stack: &ItemStack) -> Option<usize> {
  let player = scene.player;
  let using = player.using.filter(|u| u.kind == ItemUse::DrawBow)?;
  let held = player.inventory.hand(using.hand)?;
  if !std::ptr::eq(held, stack) {
    return None;
  }
  let ticks = f64::from(using.ticks) + f64::from(scene.partial_tick);
  Some(match ticks / f64::from(FULL_DRAW_TICKS) {
    pull if pull < SECOND_PULL => 0,
    pull if pull < LAST_PULL => 1,
    _ => 2,
  })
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

/// The environmental fog ramp of a dimension with no sky, for an eye at
/// height `eye_y`: the Nether's 10 to 96 blocks below the roof, and none
/// above it, so that there the fog reaches as far as the render distance
/// allows and the sanctuary is seen from 100 cells (stronghold design
/// 13.4, T15). APPROX: the design gives only the sighting; the spec's
/// Nether ramp stays under the roof.
fn nether_fog(eye_y: f64) -> Option<(f64, f64)> {
  if eye_y >= NETHER_ROOF_Y {
    None
  } else {
    Some((NETHER_FOG_START, NETHER_FOG_END))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r538_the_nether_fog_ends_at_96_below_the_roof_and_not_above() {
    assert_eq!(nether_fog(64.0), Some((10.0, 96.0)));
    assert_eq!(nether_fog(127.9), Some((10.0, 96.0)));
    assert_eq!(nether_fog(128.0), None, "the roof's surface");
    assert_eq!(nether_fog(131.6), None, "an eye in the sanctuary");
  }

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

  /// A world with the chunks of `chunks` loaded, each with its status,
  /// all air except one stone block in the lowest section of each.
  fn world_of(chunks: &[(ChunkPos, ChunkStatus)]) -> World {
    use haiku_content::{BlockKind, RockKind};
    use haiku_core::{DimensionHeights, Rng};
    use haiku_world::Chunk;
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for &(pos, status) in chunks {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      chunk.set_raw(0, DimensionHeights::OVERWORLD.min_y, 0, stone, content);
      chunk.status = status;
      world.insert_chunk(chunk);
    }
    world
  }

  #[test]
  fn lag25_only_full_chunks_give_sections_to_mesh() {
    let full = ChunkPos::new(0, 0);
    let world = world_of(&[
      (full, ChunkStatus::Full),
      (ChunkPos::new(1, 0), ChunkStatus::Decorated),
      (ChunkPos::new(0, 1), ChunkStatus::Terrain),
    ]);
    let sections = in_range_sections(&world, full, 4);
    let per_chunk = world.dimension.heights.section_count();
    assert_eq!(sections.len(), per_chunk, "one chunk of sections");
    assert!(sections.iter().all(|s| s.pos.chunk() == full));
  }

  #[test]
  fn lag25_a_section_reports_its_revision_and_whether_it_is_air() {
    let at = ChunkPos::new(0, 0);
    let world = world_of(&[(at, ChunkStatus::Full)]);
    let sections = in_range_sections(&world, at, 0);
    let lowest = world.dimension.heights.min_section();
    for section in &sections {
      let expected = world
        .section_revision(section.pos)
        .expect("a listed section is loaded");
      assert_eq!(section.revision, expected);
      // Only the lowest section holds the stone block.
      assert_eq!(section.empty, section.pos.y != lowest, "{section:?}");
    }
    assert!(sections.iter().any(|s| !s.empty), "no section holds stone");
  }

  #[test]
  fn lag25_a_full_chunk_past_the_render_distance_is_left_out() {
    let world = world_of(&[
      (ChunkPos::new(0, 0), ChunkStatus::Full),
      (ChunkPos::new(3, 0), ChunkStatus::Full),
    ]);
    let near = in_range_sections(&world, ChunkPos::new(0, 0), 2);
    assert!(near.iter().all(|s| s.pos.chunk() == ChunkPos::new(0, 0)));
    let both = in_range_sections(&world, ChunkPos::new(0, 0), 3);
    assert_eq!(both.len(), 2 * near.len());
  }

  #[test]
  fn r559_a_positive_roll_lowers_the_left_side_of_the_view() {
    let mut cam = camera(30.0, 10.0);
    cam.roll = 20.0;
    let (_, right, up) = view_basis(&cam);
    assert!(right.y > 0.3, "the right side is up");
    assert!(up.y > 0.8);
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

  // This replaces `weather_takes_r10_levels_off_the_sky_light`: R10 counts
  // the levels of the game rules, and the light that is drawn follows L246.
  #[test]
  fn r572_weather_blends_the_sky_light_toward_that_of_the_night() {
    let white = Rgb::from_hex(0xFF_FF_FF);
    let factor = |clear: f32, rain: f32, thunder: f32| {
      weathered_light((white, clear), rain, thunder).1
    };
    assert_eq!(factor(1.0, 0.0, 0.0), 1.0);
    assert!((factor(1.0, 1.0, 0.0) - 0.7625).abs() < 1e-6);
    // In a storm the rain is full too, and only the thunder counts.
    assert!((factor(1.0, 1.0, 1.0) - 0.599_219).abs() < 1e-5);
    // The night is as dark as the light of the sky gets.
    for (rain, thunder) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
      let night = factor(NIGHT_LIGHT_FACTOR, rain, thunder);
      assert!((night - NIGHT_LIGHT_FACTOR).abs() < 1e-6, "{night}");
    }
    let (clear, _) = weathered_light((white, 1.0), 0.0, 0.0);
    assert_eq!(clear, white);
    let (storm, _) = weathered_light((white, 1.0), 1.0, 1.0);
    assert_eq!(storm, white.lerp(NIGHT_LIGHT_RGB, THUNDER_BLEND));
  }

  #[test]
  fn spec_13_1_1_chunk_fades_in_over_its_fade_time() {
    assert_eq!(fade_amount(5.0, 4.0, 0.0), 1.0);
    assert!((fade_amount(4.375, 4.0, 0.75) - 0.5).abs() < 1e-6);
    assert_eq!(fade_amount(9.0, 4.0, 0.75), 1.0);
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

  #[test]
  fn nearest_source_maps_a_720p_frame_into_a_1080p_window() {
    assert_eq!(nearest_source(0, 1920, 1280), 0);
    assert_eq!(nearest_source(1, 1920, 1280), 0);
    assert_eq!(nearest_source(2, 1920, 1280), 1);
    assert_eq!(nearest_source(3, 1920, 1280), 2);
    assert_eq!(nearest_source(1919, 1920, 1280), 1279);
    assert_eq!(nearest_source(1, 1080, 720), 0);
    assert_eq!(nearest_source(2, 1080, 720), 1);
    assert_eq!(nearest_source(1079, 1080, 720), 719);
  }

  #[test]
  fn nearest_source_is_the_identity_for_equal_sizes() {
    for x in 0..64 {
      assert_eq!(nearest_source(x, 64, 64), x);
    }
  }

  #[test]
  fn nearest_source_stays_inside_the_frame() {
    for out in 0..1920 {
      assert!(nearest_source(out, 1920, 1280) < 1280);
    }
  }

  #[test]
  #[should_panic(expected = "past the axis")]
  fn nearest_source_rejects_a_pixel_past_the_axis() {
    nearest_source(8, 8, 4);
  }

  /// A renderer on the CPU path whose frame is `width` by `height`
  /// pixels: a window of that size at render scale 1.
  fn cpu_renderer(width: u32, height: u32) -> Renderer {
    let settings = RenderSettings {
      render_scale: 1,
      ..RenderSettings::default()
    };
    Renderer::new(Content::get(), settings, width, height)
  }

  /// Gives every pixel of the frame of `r` a colour of its own, in place
  /// of a drawn world, and returns the colours.
  fn number_frame(r: &mut Renderer) -> Vec<u32> {
    for (i, c) in r.frame.color.iter_mut().enumerate() {
      *c = (i as u32).wrapping_mul(2_654_435_761) & 0x00FF_FFFF;
    }
    r.frame.color.clone()
  }

  /// The largest difference between the same channel of two colours.
  fn apart(a: u32, b: u32) -> u32 {
    [16, 8, 0]
      .into_iter()
      .map(|shift| ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF))
      .fold(0, u32::max)
  }

  #[test]
  #[should_panic(expected = "call compose()")]
  fn lag27_reading_a_painted_frame_before_compose_panics() {
    let mut r = cpu_renderer(4, 4);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_FF_FF);
    r.framebuffer();
  }

  #[test]
  #[should_panic(expected = "call compose()")]
  fn lag27_presenting_a_painted_frame_before_compose_panics() {
    let mut r = cpu_renderer(4, 4);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_FF_FF);
    let mut out = vec![0_u32; 16];
    r.present(&mut out, 4, 4);
  }

  #[test]
  fn lag27_after_compose_the_frame_shows_the_painting() {
    let mut r = cpu_renderer(4, 2);
    let world = number_frame(&mut r);
    r.gui(1).fill((1, 0, 2, 1), 0xFF_12_34_56);
    assert_eq!(r.frame_size(), (4, 2), "the size is read at any point");
    r.compose();
    let mut expected = world;
    expected[1] = 0x12_34_56;
    expected[2] = 0x12_34_56;
    assert_eq!(r.framebuffer().color, expected);
    let mut out = vec![0_u32; 8];
    r.present(&mut out, 4, 2);
    assert_eq!(out, expected);
  }

  #[test]
  fn lag27_a_frame_with_no_painting_is_read_as_it_is() {
    let mut r = cpu_renderer(3, 2);
    let world = number_frame(&mut r);
    assert_eq!(r.framebuffer().color, world, "no compose is owed");
    r.compose();
    assert_eq!(r.framebuffer().color, world, "compose changes nothing");
  }

  #[test]
  #[should_panic(expected = "start the next frame")]
  fn lag27_painting_after_compose_panics() {
    let mut r = cpu_renderer(4, 4);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_FF_FF);
    r.compose();
    r.gui(1).fill((1, 0, 1, 1), 0xFF_FF_FF_FF);
  }

  #[test]
  fn lag27_a_second_compose_changes_nothing() {
    // A translucent texel laid twice would darken the frame twice.
    let mut r = cpu_renderer(1, 1);
    r.frame.color[0] = 0x80_C0_FF;
    r.gui(1).fill((0, 0, 1, 1), 0xA0_10_10_10);
    r.compose();
    let once = r.framebuffer().color.clone();
    assert_ne!(once, vec![0x80_C0_FF_u32], "the fill is laid over it");
    r.compose();
    assert_eq!(r.framebuffer().color, once);
  }

  #[test]
  fn lag27_a_new_frame_starts_with_an_empty_overlay() {
    let background = Rgb::from_hex(0x10_20_30);
    let mut r = cpu_renderer(2, 1);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.compose();
    assert_eq!(r.framebuffer().color, vec![0xFF_00_00_u32, 0]);
    // A frame that paints nothing shows the background alone.
    r.clear_gui_background(background);
    r.compose();
    assert_eq!(r.framebuffer().color, vec![0x10_20_30, 0x10_20_30]);
    // The next painter does not find the red of two frames ago.
    r.clear_gui_background(background);
    r.gui(1).fill((1, 0, 1, 1), 0xFF_00_00_FF);
    r.compose();
    assert_eq!(r.framebuffer().color, vec![0x10_20_30, 0x00_00_FF]);
    // A painting that was never laid over its frame is dropped with it.
    r.clear_gui_background(background);
    r.gui(1).fill((0, 0, 2, 1), 0xFF_FF_FF_FF);
    r.clear_gui_background(background);
    assert_eq!(r.framebuffer().color, vec![0x10_20_30, 0x10_20_30]);
  }

  #[test]
  fn lag27_a_frame_that_paints_nothing_shows_no_paint_of_the_last() {
    use crate::gpu_present::composed_model;
    let background = Rgb::from_hex(0x10_20_30);
    let mut r = cpu_renderer(4, 2);
    r.clear_gui_background(background);
    r.gui(1).fill((0, 0, 2, 1), 0xFF_FF_00_00);
    r.gui(1).fill((2, 1, 2, 1), 0x80_00_FF_00);
    r.compose();
    assert!(r.overlay_holds_paint);
    assert!(
      r.overlay.bytes().iter().any(|&b| b != 0),
      "a HUD is painted"
    );
    // The second frame hands out no painter, so nothing has emptied the
    // overlay: it still holds the HUD of the first frame.
    r.clear_gui_background(background);
    assert!(r.overlay.bytes().iter().any(|&b| b != 0), "the old HUD");
    let stale = r.overlay.clone();
    r.compose();
    assert!(r.overlay.bytes().iter().all(|&b| b == 0), "it is emptied");
    assert!(!r.overlay_holds_paint);
    // The picture the GPU composite makes of what it is sent: the model
    // of its shader, over the world layer and over the background.
    let plain = vec![background.to_u32(); 8];
    let effects = &r.effects;
    // Sent as they were, the old texels would show the old HUD.
    let wrong = composed_model(&plain, &stale, effects, (4, 2), None);
    assert_ne!(wrong, plain, "the old paint would show");
    let shown = composed_model(&plain, &r.overlay, effects, (4, 2), None);
    assert_eq!(shown, plain, "the composed picture has no HUD");
    let scaled =
      composed_model(&plain, &r.overlay, effects, (8, 4), Some(background));
    assert_eq!(scaled, vec![background.to_u32(); 32]);
    assert_eq!(r.framebuffer().color, plain, "nor has the CPU frame");
  }

  #[test]
  fn lag27_old_paint_is_emptied_once_and_new_paint_is_kept() {
    let background = Rgb::from_hex(0x10_20_30);
    let mut r = cpu_renderer(2, 1);
    assert!(!r.overlay_holds_paint, "a new overlay is empty");
    // A frame that paints: the composite keeps its paint.
    r.clear_gui_background(background);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.compose();
    assert_eq!(r.overlay.texel(0), 0xFF_FF_00_00, "its own paint stays");
    assert!(r.overlay_holds_paint);
    // Two frames that paint nothing: the first empties the overlay, and
    // the second finds nothing left to empty.
    for _ in 0..2 {
      r.clear_gui_background(background);
      r.compose();
      assert_eq!(r.overlay.texel(0), 0);
      assert!(!r.overlay_holds_paint);
    }
    // A frame of a new size starts with a new, empty overlay.
    r.clear_gui_background(background);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    assert!(r.overlay_holds_paint);
    r.resize(3, 1);
    assert!(!r.overlay_holds_paint);
    assert!(r.overlay.bytes().iter().all(|&b| b == 0));
  }

  #[test]
  fn lag27_compose_on_the_cpu_path_reports_no_gpu_step() {
    let mut r = cpu_renderer(2, 1);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_FF_FF);
    assert_eq!(r.compose(), RenderParts::default());
    assert_eq!(r.compose(), RenderParts::default(), "a second call");
    assert_eq!(r.framebuffer().color, vec![0x00FF_FFFF_u32, 0]);
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn lag27_the_gpu_frame_of_a_screen_is_the_cpu_frame(
  ) -> Result<(), GpuError> {
    // A frame with no world, through the whole GPU path of the renderer:
    // the cleared world target, the overlay upload, the composite pass,
    // and the readback.
    let background = Rgb::from_hex(0x10_20_30);
    let paint = |r: &mut Renderer| {
      r.clear_gui_background(background);
      r.gui(1).fill((1, 1, 20, 10), 0xFF_12_34_56);
      r.gui(1).fill((8, 4, 30, 20), 0xA0_10_10_10);
      r.compose();
    };
    let mut cpu = cpu_renderer(64, 48);
    let mut gpu = cpu_renderer(64, 48);
    gpu.use_gpu()?;
    paint(&mut cpu);
    paint(&mut gpu);
    assert_eq!(gpu.framebuffer().color, cpu.framebuffer().color);
    // A second frame that paints nothing shows the background alone.
    for r in [&mut cpu, &mut gpu] {
      r.clear_gui_background(background);
      r.compose();
    }
    let plain = vec![background.to_u32(); 64 * 48];
    assert_eq!(cpu.framebuffer().color, plain);
    assert_eq!(gpu.framebuffer().color, plain);
    Ok(())
  }

  #[test]
  #[should_panic(expected = "use_window() first")]
  fn stage21_showing_needs_the_surface_of_a_window() {
    let mut r = cpu_renderer(4, 4);
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.show().expect("show() refuses before it returns");
  }

  #[test]
  #[should_panic(expected = "use_gpu() first")]
  fn stage21_the_offscreen_composite_needs_the_gpu() {
    let mut r = cpu_renderer(4, 4);
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.show_offscreen()
      .expect("show_offscreen() refuses before it returns");
  }

  #[test]
  fn stage21_a_refused_show_leaves_the_frame_as_it_was() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    // The refusal comes before the overlay is touched, so the painting
    // is still laid over the frame by the composite of the CPU path.
    let mut r = cpu_renderer(2, 1);
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    let refused = catch_unwind(AssertUnwindSafe(|| r.show().is_ok()));
    assert!(refused.is_err(), "show() did not refuse");
    assert_eq!(r.overlay_stage, OverlayStage::Painted);
    r.compose();
    assert_eq!(r.framebuffer().color, vec![0xFF_00_00_u32, 0x10_20_30]);
  }

  #[test]
  fn stage21_a_shown_frame_keeps_its_paint_and_counts_as_shown() {
    let mut r = cpu_renderer(2, 1);
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.end_painting();
    assert_eq!(r.overlay_stage, OverlayStage::Shown);
    assert_eq!(r.overlay.texel(0), 0xFF_FF_00_00, "its own paint stays");
    assert!(r.overlay_holds_paint);
    // A second end of the same frame changes nothing.
    r.end_painting();
    assert_eq!(r.overlay_stage, OverlayStage::Shown);
    assert_eq!(r.overlay.texel(0), 0xFF_FF_00_00);
  }

  #[test]
  fn stage21_a_shown_frame_that_paints_nothing_shows_no_old_paint() {
    let background = Rgb::from_hex(0x10_20_30);
    let mut r = cpu_renderer(2, 1);
    r.clear_gui_background(background);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.end_painting();
    // The next frame hands out no painter: the overlay still holds the
    // paint of the frame before, and showing must not send it.
    r.clear_gui_background(background);
    assert_eq!(r.overlay.texel(0), 0xFF_FF_00_00, "the old paint");
    r.end_painting();
    assert!(r.overlay.bytes().iter().all(|&b| b == 0), "it is emptied");
    assert!(!r.overlay_holds_paint);
    assert_eq!(r.overlay_stage, OverlayStage::Shown);
  }

  #[test]
  #[should_panic(expected = "start the next frame")]
  fn stage21_painting_after_the_frame_was_shown_panics() {
    let mut r = cpu_renderer(4, 4);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_FF_FF);
    r.end_painting();
    r.gui(1).fill((1, 0, 1, 1), 0xFF_FF_FF_FF);
  }

  #[test]
  fn stage21_a_composed_frame_stays_readable_when_it_is_shown_too() {
    // A screenshot frame: composed for the picture, then shown.
    let mut r = cpu_renderer(2, 1);
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.compose();
    r.end_painting();
    assert_eq!(r.overlay_stage, OverlayStage::Composed);
    assert_eq!(r.framebuffer().color, vec![0xFF_00_00_u32, 0x10_20_30]);
    // The next frame starts afresh either way.
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    assert_eq!(r.overlay_stage, OverlayStage::Fresh);
  }

  #[test]
  fn stage21_a_resize_without_a_window_surface_only_sizes_the_frame() {
    let mut r = cpu_renderer(8, 6);
    r.resize(10, 4);
    assert_eq!(r.window, (10, 4));
    assert_eq!(r.frame_size(), (10, 4));
    assert!(r.gpu.is_none());
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn stage21_the_composite_at_window_size_is_present_of_the_cpu_frame(
  ) -> Result<(), GpuError> {
    // The picture a window would show: the composite pass at the size of
    // the window, into an offscreen target of the format a surface most
    // often has (Bgra8Unorm), against `present` of the frame that the
    // CPU path composed. The first window shows its frame one to one.
    // The second is 97 by 61 over a frame of 48 by 30, which is no whole
    // multiple on either axis.
    let background = Rgb::from_hex(0x10_20_30);
    for (window, scale) in [((64_u32, 48_u32), 1_u32), ((97, 61), 2)] {
      let settings = RenderSettings {
        render_scale: scale,
        ..RenderSettings::default()
      };
      let (w, h) = window;
      let mut cpu = Renderer::new(Content::get(), settings, w, h);
      let mut gpu = Renderer::new(Content::get(), settings, w, h);
      gpu.use_gpu()?;
      assert_eq!(gpu.frame_size(), (w / scale, h / scale));
      for r in [&mut cpu, &mut gpu] {
        r.clear_gui_background(background);
        r.gui(1).fill((1, 1, 20, 10), 0xFF_12_34_56);
        r.gui(1).fill((8, 4, 30, 20), 0xA0_10_10_10);
        r.gui(1).fill((40, 2, 7, 27), 0x60_FF_E0_20);
      }
      cpu.compose();
      let mut want = vec![0_u32; w as usize * h as usize];
      cpu.present(&mut want, w, h);
      let parts = gpu.show_offscreen()?;
      assert_eq!(parts.readback, std::time::Duration::ZERO);
      let mut got = vec![0_u32; want.len()];
      let world = gpu.gpu.as_ref().expect("use_gpu() built the GPU world");
      world.read_stand_in(&mut got)?;
      let wrong = got.iter().zip(&want).filter(|(a, b)| a != b).count();
      assert_eq!(wrong, 0, "window {window:?}: {wrong} pixels differ");
      // The frame was shown and not read back, and can still be read.
      assert_eq!(gpu.overlay_stage, OverlayStage::Shown);
      gpu.compose();
      assert_eq!(gpu.framebuffer().color, cpu.framebuffer().color);
    }
    Ok(())
  }

  #[test]
  fn lag27_a_frame_with_no_world_has_no_screen_effects() {
    let mut r = cpu_renderer(8, 6);
    assert!(r.effects.is_plain(), "a new renderer has no effect");
    assert_eq!(r.effects.size(), (8, 6));
    // The effects of a world frame do not stay for a screen with no
    // world.
    let violet = Rgb::from_hex(0x8E_3C_FF);
    let warps = (Some(6.0), Some(10.0));
    r.effects = ScreenEffects::build(&[(violet, 0.4)], warps, 1.0, (8, 6));
    assert!(!r.effects.is_plain());
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    assert!(r.effects.is_plain());
    // They follow the size of the frame, as the overlay does.
    r.effects = ScreenEffects::build(&[], warps, 1.0, (8, 6));
    r.resize(10, 4);
    assert!(r.effects.is_plain());
    assert_eq!(r.effects.size(), (10, 4));
  }

  #[test]
  fn lag27_the_overlay_follows_the_size_of_the_frame() {
    let mut r = cpu_renderer(8, 6);
    r.resize(10, 4);
    assert_eq!(r.frame_size(), (10, 4));
    assert_eq!((r.overlay.width(), r.overlay.height()), (10, 4));
    let halved = RenderSettings {
      render_scale: 2,
      ..RenderSettings::default()
    };
    r.set_settings(halved);
    assert_eq!(r.frame_size(), (5, 2));
    assert_eq!((r.overlay.width(), r.overlay.height()), (5, 2));
    // The overlay is laid over the frame of the new size.
    r.gui(1).fill((0, 0, 5, 2), 0xFF_FF_FF_FF);
    r.compose();
    assert!(r.framebuffer().color.iter().all(|&c| c == 0x00FF_FFFF));
  }

  #[test]
  fn lag27_the_hud_over_a_world_frame_is_the_frame_of_the_old_painter() {
    use crate::chat_line_view::ChatLineView;
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[]);
    let player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let scene = Scene {
      world: &world,
      player: &player,
      entities: &entities,
      block_entities: &block_entities,
      partial_tick: 0.0,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
    };
    let (width, height) = (320, 240);
    let mut r = cpu_renderer(width, height);
    let world_frame = number_frame(&mut r);
    // A hidden HUD paints nothing, so the frame is read as it is.
    let hidden = HudState {
      hidden: true,
      ..HudState::default()
    };
    r.draw_hud(&scene, &hidden, 1);
    assert_eq!(r.framebuffer().color, world_frame);
    // The hotbar, the hearts, the food, the experience bar and the
    // crosshair, with a chat line and a debug line on their strips.
    let hud = HudState {
      chat: vec![ChatLineView {
        text: "hello".to_string(),
        alpha: 1.0,
        system: false,
      }],
      debug_left: vec!["60 fps".to_string()],
      ..HudState::default()
    };
    // The old painter blended every fill straight over the frame. A fill
    // over an opaque texel of an overlay is that blend, value for value
    // (the tests of overlay.rs), so an overlay that starts as the world
    // frame ends as the frame the old painter left.
    let mut old = Overlay::new(width, height);
    for (index, &colour) in world_frame.iter().enumerate() {
      old.put(index, colour);
    }
    let mut sky_frame = Framebuffer::new(0, 0);
    {
      let mut gui = GuiPainter::new(
        &mut old,
        &mut sky_frame,
        1,
        content,
        &r.sky,
        &r.models,
        &r.atlas,
      );
      draw_hud_overlay(&mut gui, &scene, &hud, r.settings.main_hand);
    }
    r.draw_hud(&scene, &hud, 1);
    let painted = r.overlay.clone();
    r.compose();
    let frame = r.framebuffer();
    let (mut opaque, mut translucent, mut empty) = (0_u32, 0_u32, 0_u32);
    for (index, &shown) in frame.color.iter().enumerate() {
      let expected = old.texel(index) & 0x00FF_FFFF;
      match painted.texel(index) >> 24 {
        0 => {
          empty += 1;
          assert_eq!(shown, world_frame[index], "the world at {index}");
          assert_eq!(shown, expected, "the old frame at {index}");
        }
        255 => {
          opaque += 1;
          assert_eq!(shown, expected, "opaque texel {index}");
        }
        _ => {
          translucent += 1;
          let gap = apart(shown, expected);
          assert!(gap <= 1, "texel {index}: {shown:06x} {expected:06x}");
        }
      }
    }
    assert!(opaque > 0, "the HUD has no opaque texel");
    assert!(translucent > 0, "the HUD has no translucent texel");
    assert!(empty > 0, "the HUD covers the whole frame");
  }

  /// A scene over `world` with the player at (8.5, 71, 0.5) looking along
  /// +Z, and over `entities` and `blocks` (R537).
  fn gear_scene<'a>(
    world: &'a World,
    player: &'a haiku_player::Player,
    entities: &'a haiku_mobs::EntityStore,
    blocks: &'a haiku_items::BlockEntities,
  ) -> Scene<'a> {
    Scene {
      world,
      player,
      entities,
      block_entities: blocks,
      partial_tick: 0.0,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
    }
  }

  /// Adds `mob` standing at `feet`, facing +Z (R537).
  fn put_mob(
    entities: &mut haiku_mobs::EntityStore,
    mob: haiku_mobs::Mob,
    feet: Vec3,
  ) {
    let def = Content::get().mob(mob.kind);
    let params = haiku_mobs::Mob::body_params(def, mob.is_baby());
    entities.spawn(
      haiku_mobs::EntityKind::Mob(mob),
      haiku_player::Body::new(feet, params),
      haiku_mobs::SpawnReason::Command,
    );
  }

  #[test]
  fn r537_a_frame_with_no_gear_and_no_pedestal_pushes_nothing_extra() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    let blocks = BlockEntities::new();
    let mut entities = EntityStore::new(content);
    // A zombie with nothing, and a creeper, ahead of the player.
    for (kind, z) in [
      (haiku_content::MobKind::Zombie, 6.0),
      (haiku_content::MobKind::Creeper, 9.0),
    ] {
      let mut mob =
        haiku_mobs::Mob::new(kind, content, &mut haiku_core::Rng::new(3));
      if kind == haiku_content::MobKind::Zombie {
        mob.clear_equipment();
      }
      put_mob(&mut entities, mob, Vec3::new(8.5, 70.0, z));
    }
    let scene = gear_scene(&world, &player, &entities, &blocks);
    let mut r = cpu_renderer(64, 48);
    r.draw_world(&scene);
    assert!(r.textured.triangles().is_empty(), "nothing is textured");
    // Two creatures of six boxes each, twelve triangles a box and a
    // creeper of six: the zombie 72, the creeper 6 boxes of 12 = 72.
    assert_eq!(r.world_batch.triangles().len(), 72 + 72);
    assert!(r.world_batch.faces().is_empty());
  }

  /// The brightest channel of the flat triangles of `batch` (R572).
  fn brightest(batch: &FlatBatch) -> u8 {
    batch
      .triangles()
      .iter()
      .map(|t| t.colour.r.max(t.colour.g).max(t.colour.b))
      .max()
      .expect("the model has flat triangles")
  }

  #[test]
  fn r572_a_creature_the_player_and_the_arm_take_the_light() {
    use crate::skin::SKIN_SIDE;
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let at = ChunkPos::new(0, 0);
    // The chunk is not lit, so it is dark at noon.
    let mut world = world_of(&[(at, ChunkStatus::Full)]);
    world.clock.set(6_000);
    let feet = Vec3::new(8.5, 71.0, 0.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    let blocks = BlockEntities::new();
    let mut entities = EntityStore::new(content);
    let mut mob = haiku_mobs::Mob::new(
      haiku_content::MobKind::Zombie,
      content,
      &mut haiku_core::Rng::new(3),
    );
    mob.clear_equipment();
    put_mob(&mut entities, mob, Vec3::new(8.5, 70.0, 6.0));
    let mut r = cpu_renderer(64, 48);
    r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
    // The light map of a dark cell is about a tenth of full light.
    let zombie = brightest(&r.world_batch);
    assert!(zombie < 30, "the zombie in the dark: {zombie}");
    let arm = brightest(&r.hand_batch);
    assert!(arm < 30, "the arm in the dark: {arm}");
    // The skin faces of the player from outside carry the light too.
    let texels = vec![0xFF_80_80_80; (SKIN_SIDE * SKIN_SIDE) as usize];
    r.set_skin(Some(Skin::from_texels(texels)));
    player.perspective = Perspective::ThirdPersonBack;
    r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
    let faces = r.world_batch.faces();
    assert!(!faces.is_empty(), "the player has skin faces");
    assert!(faces.iter().all(|face| face.light < 0.12));
    // By daylight nothing is darkened.
    world.finish_chunk(at);
    assert_eq!(world.sky_light(BlockPos::new(8, 71, 6)), Some(15));
    r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
    assert!(brightest(&r.world_batch) > 100, "the zombie by day");
    let faces = r.world_batch.faces();
    assert!(faces.iter().any(|face| face.light == 1.0), "a lit top");
    assert!(faces.iter().all(|face| face.light > 0.39), "the ambient");
  }

  #[test]
  fn r572_the_sky_is_the_fog_colour_for_an_eye_in_water() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    // The neighbours of the chunk are missing, so nothing is meshed and
    // the whole frame is sky.
    let mut world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut r = cpu_renderer(64, 48);
    let water = content.biome(Biome::Plains).water_fog_color.to_u32();
    for under in [false, true] {
      if under {
        // The eye is 1.62 blocks up, in this cell.
        world
          .set_block(
            BlockPos::new(8, 72, 8),
            content.blocks.default_state(haiku_content::BlockKind::Water),
            haiku_world::SetBlockFlags::RAW,
          )
          .expect("the cell is loaded");
        player.body.update_fluids(&world);
      }
      assert_eq!(player.body.eyes_in_water, under);
      let mut scene = gear_scene(&world, &player, &entities, &blocks);
      scene.hide_hand = true;
      r.draw_world(&scene);
      let flat = r.frame.color.iter().all(|&c| c == water);
      assert_eq!(flat, under, "an eye under water: {under}");
    }
    // From outside the camera is 4 blocks behind the eye, in the air, so
    // the sky in the corner of the frame is that of the open air.
    player.perspective = Perspective::ThirdPersonBack;
    r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
    assert_ne!(r.frame.color[0], water, "a camera out of the water");
  }

  #[test]
  fn r572_a_mesh_overtaken_on_its_way_is_shown_all_the_same() {
    use haiku_content::{BlockKind, RockKind};
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    // The changing section is two chunks from the eye, where one job at a
    // time is in flight (R507), and its neighbours are loaded.
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (0..=3)
      .flat_map(|x| {
        (-1..=1).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let mut world = world_of(&chunks);
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut r = cpu_renderer(64, 48);
    let cell = BlockPos::new(40, 70, 8);
    let states = [
      content.blocks.default_state(BlockKind::Dirt),
      content
        .blocks
        .default_state(BlockKind::Rock(RockKind::Stone)),
    ];
    // The section changes before every frame, so the mesh that arrives
    // in a frame is never that of the section as it is now.
    let mut shown = None;
    for frame in 0..400 {
      world
        .set_block(cell, states[frame % 2], haiku_world::SetBlockFlags::RAW)
        .expect("the cell is loaded");
      r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
      shown = r.meshes.shown(cell.section()).map(|(m, _)| m.revision());
      if shown.is_some() {
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(shown.is_some(), "the section was never drawn");
    assert_ne!(shown, world.section_revision(cell.section()));
  }

  #[test]
  fn r537_a_zombie_with_a_sword_and_a_helmet_draws_both() {
    use haiku_items::{BlockEntities, EquipmentSlot, ItemStack};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    let blocks = BlockEntities::new();
    let mut entities = EntityStore::new(content);
    let mut mob = haiku_mobs::Mob::new(
      haiku_content::MobKind::Zombie,
      content,
      &mut haiku_core::Rng::new(3),
    );
    let sword = haiku_content::ItemKind::Tool(
      haiku_content::ToolKind::Sword,
      haiku_content::ToolMaterial::Iron,
    );
    let helmet = haiku_content::ItemKind::Armor(
      haiku_content::ArmorPiece::Helmet,
      haiku_content::ArmorMaterial::Iron,
    );
    mob.clear_equipment();
    mob.equip(
      EquipmentSlot::Mainhand,
      Some(ItemStack::of(sword, 1, content)),
      content,
    );
    mob.equip(
      EquipmentSlot::Head,
      Some(ItemStack::of(helmet, 1, content)),
      content,
    );
    put_mob(&mut entities, mob, Vec3::new(8.5, 70.0, 6.0));
    let scene = gear_scene(&world, &player, &entities, &blocks);
    let mut r = cpu_renderer(64, 48);
    r.draw_world(&scene);
    // The body is 72 triangles, the sword with no pack a bar of twelve
    // beside it, and the helmet six faces of the armour picture.
    assert_eq!(r.world_batch.triangles().len(), 72 + 12);
    assert_eq!(r.world_batch.faces().len(), 6);
  }

  #[test]
  fn r537_a_pedestal_in_view_shows_its_item_and_an_empty_one_nothing() {
    use haiku_items::{BlockEntities, BlockEntity, ItemStack, Pedestal};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    // The neighbours of the chunk are loaded, as a mesh needs them.
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (-1..=1)
      .flat_map(|x| {
        (-1..=1).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let mut world = world_of(&chunks);
    let at = BlockPos::new(8, 70, 8);
    let state =
      content.blocks.default_state(haiku_content::BlockKind::Pedestal);
    world
      .set_block(at, state, haiku_world::SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let mut blocks = BlockEntities::new();
    let mut pedestal = Pedestal::new();
    let eye = haiku_content::ItemKind::EyeOfEnder;
    pedestal.set(ItemStack::of(eye, 1, content));
    blocks.insert(at, BlockEntity::Pedestal(Box::new(pedestal)));
    let mut r = cpu_renderer(64, 48);
    // The sections are meshed on other threads: draw until the one
    // with the pedestal is in, as the other mesh tests wait.
    let mut shown = false;
    for frame in 0..400 {
      let mut scene = gear_scene(&world, &player, &entities, &blocks);
      scene.seconds = f64::from(frame) * 0.05;
      r.draw_world(&scene);
      // No pack: the eye is a plain cube of twelve flat triangles.
      if r.world_batch.triangles().len() == 12 {
        shown = true;
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
      shown,
      "the pedestal's item never showed: {:?} {} {}",
      r.stats,
      r.world_batch.triangles().len(),
      r.terrain_idle
    );
    // The same world with the pedestal emptied shows nothing of it.
    let empty = BlockEntities::new();
    let scene = gear_scene(&world, &player, &entities, &empty);
    r.draw_world(&scene);
    assert!(r.world_batch.triangles().is_empty());
    assert!(r.textured.triangles().is_empty());
  }

  #[test]
  fn r537_a_held_compass_shows_the_needle_picture_of_the_reading() {
    use haiku_core::DimensionId;
    use haiku_items::{BlockEntities, CompassTarget, Hand, ItemStack};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let mut player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    let target = CompassTarget {
      door: BlockPos::new(8, 70, 500),
      dimension: DimensionId::Overworld,
    };
    let kind = haiku_content::ItemKind::EnderCompass;
    let compass =
      ItemStack::of(kind, 1, content).with_compass(target, content);
    *player.inventory.hand_mut(Hand::Main) = Some(compass);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let scene = gear_scene(&world, &player, &entities, &blocks);
    let mut r = cpu_renderer(64, 48);
    r.draw_world(&scene);
    // Facing +Z with the door 500 cells ahead, the needle points up.
    let ahead = r.atlas.compass_tile(16).index() as u32;
    assert!(!r.hand_textured.triangles().is_empty());
    assert!(r.hand_textured.triangles().iter().all(|t| t.tile == ahead));
    // Turned about, the needle points back: picture 0.
    player.body.yaw = 180.0;
    player.body.prev_yaw = 180.0;
    let scene = gear_scene(&world, &player, &entities, &blocks);
    r.draw_world(&scene);
    let back = r.atlas.compass_tile(0).index() as u32;
    assert!(r.hand_textured.triangles().iter().all(|t| t.tile == back));
  }

  #[test]
  fn r565_a_held_dyed_piece_is_drawn_in_its_dye() {
    use haiku_content::ItemKind;
    use haiku_items::{BlockEntities, Hand, ItemStack};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let data = [0xFF_u8; 16 * 16 * 4];
    let png = crate::texture_pack_image::encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &data,
    );
    let files = vec![("leather_helmet.png".to_string(), png)];
    let pack = crate::texture_pack::TexturePack::from_files(
      content,
      Vec::new(),
      files,
    )
    .expect("the sprite loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let settings = RenderSettings {
      render_scale: 1,
      ..RenderSettings::default()
    };
    let mut r = Renderer::with_atlas(content, settings, 64, 48, atlas);
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let mut player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    let dye = Rgb::from_hex(0x89_32_B8);
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather);
    let helmet = ItemStack::of(kind, 1, content).with_dyed(dye, content);
    *player.inventory.hand_mut(Hand::Main) = Some(helmet);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let scene = gear_scene(&world, &player, &entities, &blocks);
    r.draw_world(&scene);
    let held = r.hand_textured.triangles();
    assert!(!held.is_empty(), "the helmet is held");
    assert!(held.iter().all(|t| t.tint == tint_of(dye)));
  }
}
