//! Renderer: the frame rendering entry point (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use haiku_content::{
  ArmorMaterial, ArmorPiece, Biome, BiomeDef, Content, ItemKind, ItemUse,
  MobKind, RenderLayer, StatusEffect,
};
use haiku_core::{
  BlockPos, ChunkPos, ChunkRect, Drift, EntityId, Rgb, SectionPos, Vec3,
  CHUNK_WIDTH, SECTION_SIZE, TICKS_PER_SECOND,
};
use haiku_items::{Hand, ItemStack};
use haiku_mobs::{EndMood, Entity, EntityKind, EntityStore};
use haiku_player::{MainHand, Perspective, TotemView, FULL_DRAW_TICKS};
use haiku_world::{LandMap, World};

use crate::adapter_report::AdapterReport;
use crate::mob_look::MobLook;
use crate::armour_looks::ArmourLooks;
use crate::arms_looks::ArmsLooks;
use crate::block_outline::draw_block_outline;
use crate::bolt_draw::push_bolts;
use crate::boat_model::{push_boat, seated_creature};
use crate::burst_draw::push_bursts;
use crate::camera::Camera;
use crate::cloud_map::CloudMap;
use crate::cloud_rays::{openness, CloudRays};
use crate::cloud_sky::{over_clouds, rain_sky, CloudSky, CLOUD_BASE};
use crate::cloud_store::CloudStore;
use crate::compass_needle::{NeedleView, GLOW_FRAME};
use crate::dragon_draw::push_dragon;
use crate::dragon_look::DragonLook;
use crate::dragon_mesh::DragonMesh;
use crate::dream_look::{
  dream_clock, dream_haze, dream_view, DREAM_AMBIENT, DREAM_HORIZON,
  DREAM_SKY_FACTOR, DREAM_SKY_RGB, HAS_HEAPS, HEAPS_RISE, HEAPS_SHIFT,
};
use crate::eat_motion::eat_shift;
use crate::entity_model::EntityModel;
use crate::entity_range::draw_list;
use crate::flat_batch::FlatBatch;
use crate::fog::{blindness_share, Fog};
use crate::frame_sizes::FrameSizes;
use crate::framebuffer::Framebuffer;
use crate::glint_art::GlintArt;
use crate::glint_scroll::GlintScroll;
use crate::glow_batch::GlowBatch;
use crate::glow_shapes::push_lights;
use crate::gpu_device::GpuDevice;
use crate::gpu_error::GpuError;
use crate::gpu_frame::FrameUniform;
use crate::gpu_surface::GpuSurface;
use crate::gpu_world::GpuWorld;
use crate::gpu_world_frame::WorldFrame;
use crate::gui_painter::{GuiPainter, PANORAMA_BIOME};
use crate::hud::{draw as draw_hud_overlay, view_of};
use crate::island::{flat_land, island as paint_island};
use crate::item_layer::look_layers;
use crate::hud_state::HudState;
use crate::light_map::{
  night_vision_floor, LightMap, END_AMBIENT, NETHER_AMBIENT,
  OVERWORLD_AMBIENT,
};
use crate::land_look::LandLook;
use crate::light_pair::LightPair;
use crate::map_colours::MapColours;
use crate::mesh_workers::MeshWorkers;
use crate::overhead::Overhead;
use crate::overlay::Overlay;
use crate::overlay_stage::OverlayStage;
use crate::paint_key::PaintKey;
use crate::banner_draw::{push_arms_item, push_placed_banner};
use crate::pedestal_draw::{arms_on, push_pedestal};
use crate::pack_image::PackImage;
use crate::rain_climate::RainClimate;
use crate::rain_columns::RainColumns;
use crate::rain_drops::RainDrops;
use crate::rain_rays::RainRays;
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
use crate::ship_layer::ShipLayer;
use crate::shown::Shown;
use crate::sight_draw::{push_sight, OPEN_SKY};
use crate::soul_draw::push_souls;
use crate::sign_face::push_sign_text;
use crate::skin::Skin;
use crate::skin_key::SkinKey;
use crate::sky_art::SkyArt;
use crate::sky_input::SkyInput;
use crate::sky_mood::SkyMood;
use crate::sky_renderer::{
  fog_colour, panorama_view, sun_direction, SkyRenderer,
};
use crate::terrain_grid::TerrainGrid;
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::textured_batch::TexturedBatch;
use crate::textured_draw::draw_textured;
use crate::chest_lid::push_chest_lid;
use crate::clear_faces::ClearFaces;
use crate::shulker_lid::push_shulker_lid;
use crate::small_entities::push_small_entity;
use crate::sweep_draw::push_sweep_arc;
use crate::tally_gate::push_tally_gates;
use crate::textured_items::{
  block_boxes, block_face_tiles, dropped_place, is_box_model, light_at,
  push_crack, push_dropped_item,
};
use crate::potion_look::{potion_look, tint_of};
use crate::totem_painter::TotemPainter;
use crate::vertex::Vertex;
use crate::view_frustum::ViewFrustum;
use crate::visible_section::VisibleSection;
use crate::visible_terrain::VisibleTerrain;
use crate::world_glint::WorldGlint;
use crate::wing_gate::push_wing_gate;
use crate::wing_mount::push_wing_mount;

#[cfg(test)]
mod glass_tests;
#[cfg(test)]
mod ship_tests;
#[cfg(test)]
mod tally_tests;
use crate::world_shot::WorldShot;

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

/// The most sections submitted for meshing in one frame. APPROX: our own
/// tunable (R22, 32 before R583). A new chunk asks for about 30 meshes,
/// since its light changes the sections of the eight chunks around it
/// too, so 100 new chunks a second need 3,000 jobs a second. At 60 frames
/// a second this gives 3,840 of them, and the land ahead of a flying
/// player keeps up. A snapshot and the upload of its mesh cost the main
/// thread about 45 microseconds, so a frame with a full budget pays for
/// it with about 3 ms, and a frame with nothing stale with none.
const SUBMIT_BUDGET: usize = 64;

/// The most sections that one frame passes over because a chunk beside
/// them is not loaded yet (own tunable, R583). They do not count against
/// `SUBMIT_BUDGET`, or the edge of the loaded land would hold up every
/// section behind it while the player flies towards it.
const MAX_WAITING: usize = 256;

/// The most mesh jobs under way at once. APPROX: our own tunable (R583).
/// The jobs run in the order they were submitted, so a long row of them
/// would make a block that the player changes wait for all the others.
/// What is not submitted stays in the list of the stale sections, which
/// is ordered by the distance from the eye. These are two frames of
/// `SUBMIT_BUDGET`, so the mesh threads still have work when a frame
/// comes late, and no frame has more meshes than this to upload.
const MAX_JOBS: usize = 128;

/// The lowest alpha a cutout texel keeps (architecture section 8).
pub(crate) const CUTOUT_ALPHA: f32 = 0.5;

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
pub(crate) const RAIN_BLEND: f32 = 0.3125;

/// How far full thunder blends the light of the sky toward that of the
/// night (L246).
pub(crate) const THUNDER_BLEND: f32 = 0.527_343_75;

/// The largest colour channel value, 255 (structural, R123).
const BYTE_MAX: f32 = 255.0;

/// The panic message when the eye's chunk is not loaded, a broken
/// invariant of the game that loads the chunks around the player.
/// Own text, R128.
const EYE_CHUNK_MESSAGE: &str =
  "the eye's chunk is loaded while a frame is drawn";

/// The panic message when a section in view has no mesh, a broken
/// invariant of the terrain grid. Own text, R583.
const VISIBLE_MESH_MESSAGE: &str = "a section in view draws a mesh";

/// The panic message when a frame has more End ships than a layer number
/// counts, a broken invariant of the game, which knows a handful. Own
/// text, R603.
const LAYERS_MESSAGE: &str = "at most 255 End ships are in view";

/// The share of the render distance up to which what belongs to the story
/// of the dragon is drawn where it is. What lies further off is drawn nearer
/// and smaller, so that it looks the same (APPROX, R640), and its lights go
/// with it (`glow_shapes.rs`, R646).
pub(crate) const SIGHT_NEAR: f64 = 0.85;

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
/// `draw_world`, `draw_panorama` or `clear_gui_background`, then the
/// painting, then `compose`, and only then is it read with `framebuffer`
/// or `present`.
/// Chunk meshes are built on worker threads and kept until their chunk
/// is forgotten, in a grid that lives between the frames, so that a frame
/// of a still world costs one comparison for each loaded chunk (R583).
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
///
/// The world and the overlay have a size each (`FrameSizes`, R706). On the
/// GPU the world has every pixel of the window over the `render_scale` of
/// the settings, and in a window over Full HD the overlay has fewer: the
/// composite lays each of its texels over a square of the world. Where the
/// processor draws the world, or `limit_world` was called, both have the
/// size of the overlay.
#[derive(Debug)]
pub struct Renderer {
  /// The catalog, for biomes, mobs, items, and blocks.
  content: &'static Content,
  /// The settings the frames are drawn with.
  settings: RenderSettings,
  /// The colour and depth buffers at the size of the world
  /// (`FrameSizes::world`, R706).
  frame: Framebuffer,
  /// The HUD and the screens of the frame, at the size of the GUI
  /// (`FrameSizes::gui`, R706), which `compose` lays over it (lag stage
  /// 27).
  overlay: Overlay,
  /// Where the overlay stands between the start of the frame and its
  /// reading.
  overlay_stage: OverlayStage,
  /// Whether a painter was handed out since the overlay was last
  /// emptied, so that its texels may hold paint: that of this frame, or
  /// that of an earlier frame when this one has not painted. `compose`
  /// empties such old paint before it shows the overlay.
  overlay_holds_paint: bool,
  /// What the paint in the overlay was made from, or None when no
  /// `paint_needed` came before it (R586).
  painted: Option<PaintKey>,
  /// What the paint of this frame is to be made from, from `paint_needed`
  /// to the first painter of the frame (R586).
  painting: Option<PaintKey>,
  /// The screen effects of the frame. The CPU path applies them to the
  /// frame in `draw_world`. The GPU path keeps them here until `compose`
  /// sends them to the composite pass. A frame with no world has none.
  effects: ScreenEffects,
  /// The framebuffer the sky of the title panorama is drawn into before
  /// the painter copies it into the overlay. It is empty until a
  /// panorama is painted, and the painter gives it the size of `overlay`.
  sky_frame: Framebuffer,
  /// The sky, sun, moon, and stars.
  sky: SkyRenderer,
  /// Where the clouds of the world lie, made for its seed while the world
  /// loads (R587, R710).
  clouds: CloudStore,
  /// What falls where, rain, snow or nothing, about the eye. It is asked for
  /// while the clouds have gathered (R710).
  climate: RainClimate,
  /// The columns about the eye, by which no drop falls through a roof. They
  /// are asked for while it rains (R710).
  columns: RainColumns,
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
  /// The lights of the story of the dragon, in the coordinates of the land.
  /// They are added to the picture before the lines (R646).
  glow: GlowBatch,
  /// The mesh of the dragon for the way without a GPU, made at the first
  /// frame that shows her (R649).
  her: Option<DragonMesh>,
  /// Counters and timing of the last frame.
  stats: RenderStats,
  /// The procedural texture sheet. The mesh threads hold their own copy,
  /// since the Nether Portal's swirl repaints this one each frame (R254).
  atlas: TextureAtlas,
  /// The threads that mesh sections off the main thread.
  workers: MeshWorkers,
  /// The section meshes of every level of detail, the level each section
  /// draws with the second its fade began (R365), and the sections that
  /// wait for a mesh (R583). These are those of the land.
  terrain: TerrainGrid,
  /// The same for each End ship in view, in the order of `Scene::ships` of
  /// the last frame (R603).
  ships: Vec<ShipLayer>,
  /// The sections the last world frame drew, in the order of the draws
  /// (R583).
  visible: VisibleTerrain,
  /// The window size in pixels, which the framebuffer scales down.
  window: (u32, u32),
  /// Whether the world has no more pixels than the GUI, since each of its
  /// frames goes through the processor: on the CPU path, and after
  /// `limit_world` (R160, R706).
  world_limited: bool,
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
  /// The pictures of a totem's pop (R580).
  totem: TotemPainter,
  /// The light of the shimmer over enchanted items (R590).
  glint: GlintArt,
  /// The mean colours of the blocks, for the maps of the dream (R619).
  map_colours: MapColours,
  /// Whether the next world that is drawn is kept (`keep_world`, R606).
  keep_wanted: bool,
  /// The world that was kept on the CPU path, until it is taken. On the
  /// GPU path the GPU world has it (R606).
  kept: Option<WorldShot>,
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
  /// The framebuffer is the window divided by `render_scale`, and by more
  /// in a window over Full HD, until the GPU draws the world (`use_gpu`,
  /// `use_window`; R706). Starts the mesh threads.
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
    let sizes = FrameSizes::of((width, height), s.render_scale, true);
    let (fw, fh) = sizes.world;
    let mesh_atlas = Arc::new(atlas.clone());
    let mut models = EntityModel::new(c);
    models.set_main_hand(s.main_hand);
    Renderer {
      content: c,
      sky: SkyRenderer::new(s.fancy_clouds),
      clouds: CloudStore::new(),
      climate: RainClimate::default(),
      columns: RainColumns::default(),
      settings: s,
      frame: Framebuffer::new(fw, fh),
      overlay: Overlay::new(sizes.gui.0, sizes.gui.1),
      overlay_stage: OverlayStage::Fresh,
      overlay_holds_paint: false,
      painted: None,
      painting: None,
      effects: ScreenEffects::none((fw, fh)),
      sky_frame: Framebuffer::new(0, 0),
      window: (width, height),
      world_limited: true,
      models,
      world_batch: FlatBatch::new(),
      hand_batch: FlatBatch::new(),
      hand_textured: TexturedBatch::new(),
      hand_frame: Framebuffer::new(fw, fh),
      overlay_batch: FlatBatch::new(),
      textured: TexturedBatch::new(),
      glow: GlowBatch::new(),
      her: None,
      stats: RenderStats {
        sections_drawn: 0,
        sections_meshing: 0,
        triangles: 0,
        entities_drawn: 0,
        frame_ms: 0.0,
      },
      workers: MeshWorkers::new(c, mesh_atlas),
      totem: TotemPainter::new(c, &atlas),
      atlas,
      terrain: TerrainGrid::new(),
      ships: Vec::new(),
      visible: VisibleTerrain::default(),
      gpu: None,
      terrain_idle: false,
      terrain_done: 0,
      terrain_expected: 0,
      needle: None,
      glint: GlintArt::default(),
      map_colours: MapColours::new(c),
      keep_wanted: false,
      kept: None,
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
    self.size_frame(self.sizes());
  }

  /// The sizes that the frame and its overlay are to have for the window,
  /// the settings, and the way the world is drawn (R706).
  fn sizes(&self) -> FrameSizes {
    let scale = self.settings.render_scale;
    FrameSizes::of(self.window, scale, self.world_limited)
  }

  /// Gives the frame and its overlay the sizes `sizes`, both empty, as at
  /// the start of a frame. The screen effects are sized for a frame, so
  /// those of the old size are dropped with it. A star keeps the size of a
  /// pixel of the overlay (R706).
  fn size_frame(&mut self, sizes: FrameSizes) {
    self.frame = Framebuffer::new(sizes.world.0, sizes.world.1);
    self.overlay = Overlay::new(sizes.gui.0, sizes.gui.1);
    self.overlay_stage = OverlayStage::Fresh;
    self.overlay_holds_paint = false;
    self.effects = ScreenEffects::none(sizes.world);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.set_star_side(sizes.thickness());
    }
  }

  /// Sizes the frame and its overlay anew when they do not have the sizes
  /// that they are to have (`sizes`). A frame that fits stays as it is.
  fn fit_frame(&mut self) {
    let sizes = self.sizes();
    let held = FrameSizes {
      world: (self.frame.width, self.frame.height),
      gui: (self.overlay.width(), self.overlay.height()),
    };
    if sizes != held {
      self.size_frame(sizes);
    }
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

  /// Sets the picture of the shield, or None for the plain one (R650).
  ///
  /// # Panics
  ///
  /// When the picture is in no layout of the shield.
  pub fn set_shield(&mut self, picture: Option<PackImage>) {
    self.models.set_shield(picture);
  }

  /// Sets the picture of the story of the dragon that `key` names, or None
  /// for the plain one (R641): `Crystal`, `Shade` or `Ball`.
  ///
  /// # Panics
  ///
  /// When the picture is in no layout of its sheet, or `key` is none of the
  /// three.
  pub fn set_fight_picture(
    &mut self,
    key: SkinKey,
    picture: Option<PackImage>,
  ) {
    self.models.set_fight_picture(key, picture);
  }

  /// Sets the pictures of banners and of shields with arms (R652). Without
  /// them they are our own.
  pub fn set_arms_looks(&mut self, looks: ArmsLooks) {
    self.models.set_arms_looks(looks);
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
    self.models.set_main_hand(s.main_hand);
    self.settings = s;
    self.fit_frame();
  }

  /// Has the frames of the window wait for the screen from the next one
  /// on, or not (VSync, L5769; R586). It does nothing for a renderer that
  /// shows no frames in a window of its own (`use_window`).
  pub fn set_vsync(&mut self, on: bool) {
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.set_vsync(on);
    }
  }

  /// Sets the pictures of the sky that a resource pack gives: the sun,
  /// the moon of each phase, and the End sky (R570). A part without a
  /// picture keeps its built-in look, and the art of no pack
  /// (`SkyArt::default`) gives the whole built-in sky back. Both ways of
  /// drawing take the pictures from the next frame on.
  pub fn set_sky_art(&mut self, art: SkyArt) {
    self.sky.set_art(art);
  }

  /// Sets the shimmer over enchanted items: that of a resource pack, or the
  /// built-in one (`GlintArt::default`), which a new renderer has (R590).
  pub fn set_glint(&mut self, art: GlintArt) {
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.set_glint(&art);
    }
    self.glint = art;
  }

  /// Sets the pictures of the totem animations of the resource packs, by
  /// the names of the animations (R580): `TotemPacks::films`, whose
  /// library the game takes. Those that were set before are dropped.
  pub fn set_totem_films(&mut self, films: HashMap<String, Vec<PackImage>>) {
    self.totem.set_films(films);
  }

  /// Draws the world of `scene` into the framebuffer.
  ///
  /// Order (architecture section 8): sky and celestial bodies, the opaque
  /// and cutout chunk meshes front to back, entities, fog, the translucent
  /// meshes back to front with the clouds and the haze between those on
  /// the far side of the clouds and those on the side of the eye (R587),
  /// the first-person hand, the hitbox, chunk border, and block outline
  /// overlays, then the screen effects of nausea, freezing, and sleep. The
  /// GPU path draws the same passes on the GPU when `use_gpu` was called.
  /// It leaves the picture there, and keeps the screen effects for the
  /// composite pass of `compose`, which applies them on the GPU and reads
  /// the colour back (lag stage 27). Nothing waits for the GPU here. A
  /// caller that draws frame after frame ends each with a call that waits
  /// or paces: `compose`, whose readback waits, `show`, which waits for
  /// the surface's next texture, or `show_offscreen`, which waits for the
  /// GPU. Without one it submits frames faster than the GPU draws them.
  ///
  /// A new frame starts here, so the overlay counts as empty: what was
  /// painted into it before is not shown again.
  ///
  /// The End ships of `Scene::ships` are drawn as layers of their own, each
  /// where her drift puts her from the eye (R603). The eye may lie in the
  /// docks, aboard one of them; then the land is the layer that is moved.
  /// All that is read at the eye or at the player is read in his own
  /// coordinates: the biome, the fog, the light of his hand, the block he
  /// looks at.
  ///
  /// Returns the wall time of its parts (stage 10b). The steps of the
  /// composite are not among them: `compose` returns those.
  ///
  /// # Panics
  ///
  /// When the eye's chunk is not loaded, that of the docks for an eye
  /// aboard an End ship, or the camera settings are out of range (see
  /// `Camera::of`).
  pub fn draw_world(&mut self, scene: &Scene<'_>) -> RenderTiming {
    let started = Instant::now();
    let keep = std::mem::take(&mut self.keep_wanted);
    self.begin_overlay();
    // The map of the clouds comes from a thread of its own (R710).
    self.clouds.settle();
    // The designs of banners that this frame does not show may give up their
    // places (R652).
    self.models.begin_arms_frame();
    // The shimmer moves over an overlay that is not painted anew (R590).
    self.overlay.set_seconds(scene.seconds);
    // Water, lava, fire and the Nether Portal move with time, and the
    // slots that changed go to the GPU (R254, R556).
    let changed = self.atlas.animate(scene.seconds);
    if let Some(gpu) = self.gpu.as_mut() {
      gpu.write_slots(&self.atlas, &changed);
      // The sky sheet follows the pictures of the sky (R570).
      gpu.sync_sky(&self.sky);
    }
    let cam = Camera::of(scene, &self.settings);
    let biome = eye_biome(scene.world, cam.eye, self.content);
    let partial = scene.partial_tick;
    let needle = NeedleView::of(scene);
    self.needle = Some(needle);
    // The weather of the Overworld travels along through a portal, and does
    // nothing in a dimension without one (R617).
    let (rain, thunder) = if scene.world.dimension.has_weather {
      let weather = &scene.world.weather;
      (weather.rain(partial), weather.thunder(partial))
    } else {
      (0.0, 0.0)
    };
    // A dimension with no sky (the Nether) has no daylight, a warm light
    // floor, a fixed fog colour, and its own fog band (Spec 13.1.3,
    // 13.1.5, R249).
    let plain = !scene.world.dimension.has_skylight;
    // The End has a fixed black sky over purple fog and no day cycle, so
    // its fog is the End fog whatever the clock says (Spec 1.8.3 [L324],
    // R394).
    let end_sky = scene.world.dimension.end_sky;
    // What the story of the dragon does with its sky, its light and its
    // fog. Where she has no part, the End is as it always was (R646).
    let mood = scene.sight.map_or(EndMood::STILL, |sight| sight.mood);
    // The dream over the clouds has a look of its own, by which it is
    // always the same evening (`dream_look.rs`, R617).
    let dream = scene.world.dimension.dream;
    let open = openness(scene.world, cam.eye);
    let factor = scene.world.clock.sky_color_factor();
    // Rain and thunder take the colour out of the open sky, and out of the
    // fog that the land melts into (L246, R587).
    let open_sky = rain_sky(biome.sky_color, rain, thunder);
    let open_fog = rain_sky(biome.fog_color, rain, thunder);
    let overworld = if plain {
      biome.fog_color
    } else if end_sky {
      mood.fog
    } else if dream {
      DREAM_HORIZON
    } else {
      fog_colour(open_fog, factor)
    };
    let ramp = if plain { nether_fog(cam.eye.y) } else { None };
    let render_blocks =
      f64::from(self.settings.render_distance) * f64::from(CHUNK_WIDTH);
    // Blindness is black fog close by (suspicious stew document, 5; R596).
    let blindness = scene.player.effects.get(StatusEffect::Blindness);
    let share = blindness_share(blindness, partial);
    // In the dream the haze has the colour of the sky behind each place
    // (R617).
    let haze = Fog::for_view(scene.world, cam.eye, biome, overworld)
      .with_dimension_ramp(ramp)
      .with_blindness(share, render_blocks)
      .into_sky(dream.then(dream_haze));
    // Inside a fluid or powder snow, and for a blind player, the sky lies
    // past the end of the fog, so it is the fog colour alone, as in a
    // dimension with no sky (L6034, R572).
    let flat_sky = plain || haze.environment().is_some();
    // The evening or the morning lies over the look that `rain` and
    // `thunder` give the frame, and the fog goes into its sky (R718).
    let hour = hour_of(scene, flat_sky, rain, open);
    let fog = haze.into_mood(&hour);
    let sky_fog = if flat_sky {
      fog.colour()
    } else {
      open_fog
    };
    // The Nether and the End have no clouds, and an eye in a fluid sees none
    // (R587). Nor are there any while their map is still being made, which
    // is behind the loading screen (R710).
    let clouds = if flat_sky || end_sky {
      None
    } else {
      self.cloud_sky(scene, (rain, thunder), &hour)
    };
    let lie = clouds.as_ref().map(|(map, sky)| (&**map, sky));
    let over = Overhead::new(lie, cam.eye, &hour);
    // Night Vision raises the ambient floor of every cell (Spec 13.1.3
    // step 2, 10.9.2).
    let night =
      scene.player.effects.get(StatusEffect::NightVision).is_some();
    let gamma = self.settings.gamma;
    let tint = scene.world.clock.light_tint();
    let lights = if plain {
      let ambient = night_vision_floor(NETHER_AMBIENT, night);
      LightPair::one(LightMap::build_in(0.0, tint.0, gamma, ambient))
    } else if end_sky {
      // The End has no day, so its light does not follow the clock of the
      // Overworld (R603, which closes gap 3 of R394).
      let ambient = night_vision_floor(END_AMBIENT, night);
      let (factor, colour) = (mood.light, mood.light_rgb);
      LightPair::one(LightMap::build_in(factor, colour, gamma, ambient))
    } else if dream {
      let ambient = night_vision_floor(DREAM_AMBIENT, night);
      let (factor, colour) = (DREAM_SKY_FACTOR, DREAM_SKY_RGB);
      LightPair::one(LightMap::build_in(factor, colour, gamma, ambient))
    } else {
      let ambient = night_vision_floor(OVERWORLD_AMBIENT, night);
      let room = (gamma, ambient);
      LightPair::under_the_sky(tint, (rain, thunder), &over, room)
    };
    // What is close to the eye takes the light there.
    let light = &lights.here;
    if hour.shower.is_some() {
      self.climate.follow(scene.world, cam.eye);
    }
    let raining = hour.rain > 0.0;
    if raining {
      self.columns.follow(scene.world, cam.eye);
    }
    let mesh_started = Instant::now();
    let meshes_built = self.refresh_meshes(scene, cam.eye);
    let mesh_build = mesh_started.elapsed();
    self.terrain.set_open_air(in_open_air(scene.world, cam.eye));
    self.find_visible(&cam, scene);
    let culled = self.visible.culled;
    let ship_meshes: usize =
      self.ships.iter().map(|layer| layer.grid.held()).sum();
    let held = u32::try_from(self.terrain.held() + ship_meshes)
      .expect("a mesh count fits in a u32");
    self.world_batch.clear();
    self.hand_batch.clear();
    self.overlay_batch.clear();
    self.textured.clear();
    self.hand_textured.clear();
    self.glow.clear();
    let mut triangles = 0;
    // The draw calls of the section layers and the batches (stage 13).
    let mut draws: u32 = 0;
    // The steps of the GPU frame, which stay zero on the CPU path.
    let mut parts = RenderParts::default();
    let mut entities_drawn = 0;
    let entities_started = Instant::now();
    for (shift, docks) in scene.layers() {
      let from = layer_camera(&cam, shift);
      let marks = (self.textured.mark(), self.world_batch.mark());
      let (drawn, filled) =
        self.draw_entities(scene, &from, docks, (light, &needle));
      // R679: a catalyst stands in the land, and its souls with it. R710: so
      // do the bolts of lightning, and the gates before the challenge rooms
      // (R696), whose light is not moved with the land, as for the dragon.
      if docks.is_none() {
        push_souls(&mut self.world_batch, scene.world, partial);
        push_bolts(
          &mut self.glow,
          scene.entities,
          partial,
          from.eye,
          (&fog, render_blocks),
        );
        let (wide, high) = (self.frame.width, self.frame.height);
        let view = ViewFrustum::new(&from, half_tangents(&cam, wide, high));
        push_tally_gates(
          (&mut self.textured, &mut self.glow),
          scene,
          &self.atlas,
          &view,
        );
      }
      // R640: the dragon and all that belongs to her lie in the land, and
      // are moved with it.
      if let (None, Some(sight)) = (docks, scene.sight) {
        // R649: on the GPU she is drawn by a mesh of her own (`WorldFrame`).
        if let (None, Some(pose)) = (&self.gpu, &sight.dragon) {
          let mesh = self.her.get_or_insert_with(DragonMesh::new);
          push_dragon(
            &mut self.world_batch,
            mesh,
            light.sample(0.0, OPEN_SKY),
            pose,
            from.eye,
            SIGHT_NEAR * render_blocks,
          );
        }
        push_sight(
          &mut self.world_batch,
          &mut self.textured,
          &self.models,
          light,
          sight,
          from.eye,
          SIGHT_NEAR * render_blocks,
        );
        // R646: the stones of a burst are among what is moved with the land.
        // The lights are not, and are drawn by an eye that is in it.
        push_bursts(
          (&mut self.textured, &mut self.glow),
          &sight.bursts,
          from.eye,
          scene.world,
        );
        let body = &scene.player.body;
        push_lights(
          &mut self.glow,
          sight,
          (from.eye, body.pos - body.prev_pos),
          (&fog, render_blocks),
        );
      }
      self.textured.shift_since(marks.0, shift);
      self.world_batch.shift_since(marks.1, shift);
      entities_drawn += drawn;
      triangles += filled;
    }
    let mut entities_time = entities_started.elapsed();
    // The lids of the chests and shulker boxes in the visible sections,
    // drawn apart from their bodies (R223, R237), and the text on the
    // front faces of their signs (R439). Those of an End ship are read
    // where they are, in the docks, and moved to where she is seen (R603).
    for &place in &self.visible.extras {
      let section = self.visible.sections[place];
      let by = section.corner - section_origin(section.pos);
      let marks = (self.textured.mark(), self.world_batch.mark());
      let mesh = mesh_of(&self.terrain, &self.ships, &section);
      for &chest in mesh.chests() {
        push_chest_lid(&mut self.textured, scene, chest, partial);
        push_shulker_lid(&mut self.textured, scene, chest, partial);
      }
      for &sign in mesh.signs() {
        push_sign_text(&mut self.world_batch, scene, sign);
      }
      // The items on pedestals and the ritual of the eyes (R537).
      for &pedestal in mesh.pedestals() {
        // A banner or a shield with arms on it is no sprite (R652).
        if let Some((stack, place)) = arms_on(scene, pedestal) {
          let batch = &mut self.world_batch;
          let mark = batch.mark();
          push_arms_item(batch, &self.models, stack, place, self.content);
          let above = BlockPos::new(pedestal.x, pedestal.y + 1, pedestal.z);
          batch.darken_since(mark, lit_colour(scene.world, light, above));
          continue;
        }
        push_pedestal(
          (&mut self.textured, &mut self.world_batch),
          scene,
          (&self.atlas, &needle),
          pedestal,
        );
      }
      // The great wings on the wall of an End ship (R600), and the gates
      // of her castle (R632).
      for &mount in mesh.mounts() {
        let world = scene.world;
        push_wing_mount(&mut self.world_batch, &self.models, world, mount);
        push_wing_gate(&mut self.textured, scene, mount);
      }
      // The banners, each in the light of its cell (R652).
      for &banner in mesh.banners() {
        let batch = &mut self.world_batch;
        let mark = batch.mark();
        let eye = cam.eye - by;
        let models = &self.models;
        triangles +=
          push_placed_banner(batch, models, scene, banner, eye, &over);
        batch.darken_since(mark, lit_colour(scene.world, light, banner));
      }
      self.textured.shift_since(marks.0, by);
      self.world_batch.shift_since(marks.1, by);
    }
    // R671: the arc is where he is, in the coordinates of his eye.
    push_sweep_arc(&mut self.textured, &self.atlas, scene, cam.eye);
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
        (scene.look, scene.player.bed_yaw(scene.world)),
        time,
        partial,
      );
      let place = body_cell(&scene.player.body, partial);
      let lit = lit_colour(scene.world, light, place);
      self.world_batch.darken_since(mark, lit);
    }
    // One who sleeps sees the ceiling and not his hand (R672).
    let asleep = scene.player.bed_yaw(scene.world).is_some();
    let hand_shown = first_person && !scene.hide_hand && !asleep;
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
      let lit = lit_colour(scene.world, light, place);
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
      let batch = &mut self.overlay_batch;
      draw_block_outline(batch, scene.world, hit.pos, OUTLINE_RGB);
    }
    // A line is as thick as a pixel of the GUI, however fine the world is
    // (R706).
    let sizes = self.sizes();
    let (rows, wide) = (sizes.world.1, sizes.thickness());
    self.overlay_batch.thicken_lines(&cam, rows, wide);
    // The sun and the moon of the dream stand still, whatever the clock of
    // the world says (R617).
    let evening = dream_clock();
    let bodies = if dream {
      (&evening, 0.0)
    } else {
      (&scene.world.clock, clock_part(scene))
    };
    let sky = SkyInput {
      cam: &cam,
      clock: bodies.0,
      rain,
      colours: (open_sky, sky_fog),
      partial: bodies.1,
      size: (self.frame.width, self.frame.height),
      plain: flat_sky,
      end_sky: end_sky && !flat_sky,
      mood,
      dream: dream && !flat_sky,
      hour: &hour,
    };
    // Both ways draw the clouds after the land. In the dream the sea under
    // the island has a body with every setting, and Fast leaves out the
    // heaps over it (R617).
    let fancy = self.settings.fancy_clouds || dream;
    let has_heaps = HAS_HEAPS && self.settings.fancy_clouds;
    let heaps = (has_heaps && dream && !flat_sky)
      .then(|| CloudSky::dream(cloud_ticks(scene), true));
    let melt = fog.melt(render_blocks);
    let low = clouds.as_ref().map(|(map, sky)| {
      CloudRays::new(map, sky, cam.eye, fancy)
        .lit(open)
        .melting(melt)
        .in_mood(&hour)
    });
    let high = clouds.as_ref().zip(heaps.as_ref()).map(|((map, _), sky)| {
      high_rays(map, sky, cam.eye).lit(open).melting(melt)
    });
    // The camera in the coordinates of the land, in which the lights are
    // (R646).
    let land = layer_camera(&cam, scene.shift_of(Drift::NONE));
    let sections_drawn = u32::try_from(self.visible.sections.len())
      .expect("the section count fits in a u32");
    if let Some(gpu) = self.gpu.as_mut() {
      // The skin sheet follows the pictures of the models (lag stage 16).
      // All that this frame shows is recorded by now, so the designs of
      // banners that it was the first to show are among them (R652).
      gpu.sync_skins(&self.models);
      triangles += self.visible.triangles;
      let frame = FrameUniform::new(
        &cam,
        (self.frame.width, self.frame.height),
        (fog.colour(), fog.environment()),
        overworld,
        render_blocks,
      )
      .with_glint(GlintScroll::in_world(scene.seconds))
      .with_drift(scene.seconds)
      .with_sky(fog.sky())
      .with_clouds(&over, open);
      // The hand is drawn on the GPU, in a pass with its own depth.
      let pose = scene.sight.and_then(|sight| sight.dragon.as_ref());
      let world = WorldFrame {
        frame,
        eye: cam.eye,
        dragon: pose.map(|pose| {
          DragonLook::of(
            pose,
            land.eye,
            light.sample(0.0, OPEN_SKY),
            scene.seconds,
            SIGHT_NEAR * render_blocks,
          )
        }),
        size: (self.frame.width, self.frame.height),
        lights: &lights,
        terrain: &self.visible,
        clouds: low,
        high_clouds: high,
        rain: hour.has_rain().then_some(&self.climate),
        drops: raining.then(|| {
          let about = (over, &self.columns);
          drops_about(scene, &cam, about, (&fog, light))
        }),
        world: &self.world_batch,
        hand: &self.hand_batch,
        glow: self.glow.bytes(land.eye, &fog, render_blocks),
        lines: &self.overlay_batch,
        textured: &self.textured,
        hand_textured: &self.hand_textured,
        keep,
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
          self.sky.draw_end(&mut self.frame, &cam, &mood);
        } else if dream {
          self.sky.draw_dream(&mut self.frame, &cam);
        } else {
          self.sky.draw_hour(&mut self.frame, &sky);
        }
      }
      let look = LandLook {
        lights: &lights,
        over,
        fog: &fog,
        new: overworld,
        render_blocks,
        axes: view_basis(&cam),
      };
      let (section_draws, section_tris) = self.draw_sections(&cam, &look);
      let ground = look.land_depth(&self.frame);
      // The section layers, then the textured, world, and line batches,
      // which are one call each (stage 13), and the lights when there are
      // any (R646).
      draws += section_draws + 3 + u32::from(!self.glow.is_empty());
      triangles += section_tris;
      // The shimmer is in the colours before the fog, as on the GPU (R590).
      let glint = WorldGlint::at(&self.glint, scene.seconds);
      triangles += draw_textured(
        &mut self.frame,
        &cam,
        &self.atlas,
        light,
        overworld,
        &self.textured,
        &glint,
      );
      self.world_batch.fill_lit(
        &mut self.frame,
        &cam,
        &self.models,
        |shown, texel, fine| glint.over_texel(shown, texel, fine).to_u32(),
      );
      look.lay_fog(&mut self.frame, &cam, ground.as_deref());
      // What is translucent lies before a cloud or behind it by the side
      // of the clouds that the eye is on (R587).
      let above = cam.eye.y >= CLOUD_BASE;
      triangles += self.draw_translucent(&cam, &look, !above);
      // The rain ends at the depth of the land, as the clouds do, and they
      // write one of their own. From over them they lie before it, from
      // under them behind it (R710).
      let depth = hour.has_rain().then(|| self.frame.depth.clone());
      let rain = low.zip(depth.as_deref());
      if above {
        draw_rain(&mut self.frame, &cam, rain, &self.climate);
      }
      // The layer further from the eye comes first (R617).
      let layers = match high {
        Some(rays) if rays.is_overhead() => [high, low],
        _ => [low, high],
      };
      for rays in layers.into_iter().flatten() {
        rays.draw(&mut self.frame, &cam);
      }
      triangles += self.draw_translucent(&cam, &look, above);
      if !above {
        draw_rain(&mut self.frame, &cam, rain, &self.climate);
      }
      self.glow.fill(&mut self.frame, &land, (&fog, render_blocks));
      if raining {
        let about = (over, &self.columns);
        drops_about(scene, &cam, about, (&fog, light))
          .draw(&mut self.frame, &cam);
      }
      self.overlay_batch.draw_lines(&mut self.frame, &cam);
      if keep {
        self.kept = Some(WorldShot::of_frame(&self.frame));
      }
    }
    let hand_started = Instant::now();
    // The GPU path has drawn the hand in its own pass. The CPU path
    // draws it over the finished frame here.
    if hand_shown && self.gpu.is_none() {
      self.draw_hand_overlay(&cam, light, overworld, scene.seconds);
    }
    let hand_time = hand_started.elapsed();
    let effects_started = Instant::now();
    let size = (self.frame.width, self.frame.height);
    self.effects = ScreenEffects::of(scene, size, sizes.grain());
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

  /// Records the entities of one layer as `cam` sees them, the camera in
  /// the coordinates of the layer (`layer_camera`), so each of them is read
  /// and lit where it is. The caller moves what is recorded here to where
  /// the frame sees the layer (`Scene::shift_of`, R603).
  ///
  /// `docks` are the chunks of an End ship whose layer this is, or None for
  /// the land (`Scene::layers`). `light` is the light map of the frame, and
  /// `needle` the viewer whom a dropped compass answers.
  ///
  /// Returns how many entities and how many flat triangles are recorded.
  fn draw_entities(
    &mut self,
    scene: &Scene<'_>,
    cam: &Camera,
    docks: Option<ChunkRect>,
    (light, needle): (&LightMap, &NeedleView),
  ) -> (u32, u32) {
    let partial = scene.partial_tick;
    let view = half_tangents(cam, self.frame.width, self.frame.height);
    let range = (self.settings.render_distance, view);
    let mut entities_drawn = 0;
    let mut triangles = 0;
    for id in layer_list(scene.entities, cam, docks, range) {
      let Some(entity) = scene.entities.get(id) else {
        continue;
      };
      let mark = self.world_batch.mark();
      if let EntityKind::Item(item) = &entity.kind {
        // A banner, or a shield with arms, is a body of its own (R652).
        let place = dropped_place(entity, partial);
        let batch = &mut self.world_batch;
        let (models, stack) = (&self.models, &item.stack);
        if push_arms_item(batch, models, stack, place, self.content) {
          let cell = BlockPos::containing(place.0);
          batch.darken_since(mark, lit_colour(scene.world, light, cell));
          entities_drawn += 1;
          continue;
        }
        let textured = push_dropped_item(
          &mut self.textured,
          entity,
          &item.stack,
          partial,
          &self.atlas,
          (scene.world, needle),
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
        let lit = lit_colour(scene.world, light, place);
        self.world_batch.darken_since(mark, lit);
      }
      if drawn > 0 {
        entities_drawn += 1;
      }
      triangles += drawn;
    }
    (entities_drawn, triangles)
  }

  /// Has the next `draw_world` keep a copy of the world as it is before the
  /// hand and the screen effects, for the picture that a saved world has in
  /// the list (R606). `take_world_shot` gives it out. A world that was kept
  /// before and not taken gives way to it.
  ///
  /// On the GPU path the copy is one more step of that frame, which nothing
  /// waits for: no frame but that one is read back.
  pub fn keep_world(&mut self) {
    self.keep_wanted = true;
  }

  /// The world that `keep_world` had kept, once it is there, and None
  /// before that and when there is none (R606). On the CPU path it is there
  /// when its frame is drawn, and on the GPU path a frame or two later. With
  /// `wait` this thread waits for the GPU to finish it.
  ///
  /// # Errors
  ///
  /// When the GPU did not give the copy, which is lost then.
  pub fn take_world_shot(
    &mut self,
    wait: bool,
  ) -> Result<Option<WorldShot>, GpuError> {
    match self.gpu.as_mut() {
      Some(gpu) => Ok(gpu.take_picture(wait)?.map(WorldShot::of_copy)),
      None => Ok(self.kept.take()),
    }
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
  /// The world has every pixel of the window over `render_scale` from now
  /// on, as in a window (R706). Who reads back each frame of a run calls
  /// `limit_world` too.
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
  /// The world has every pixel of the window over `render_scale` from now
  /// on (R706), so `frame_size` may give another size than before. The
  /// GUI keeps its size.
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

  /// Keeps the world to the pixels of the GUI from the next frame on, at
  /// most about those of Full HD (`FrameSizes`, R160): for a run in which
  /// the processor reads back and scales every frame, as with
  /// `--cpu-present`. The readback alone takes about 50 ms at 4K.
  ///
  /// On the CPU path the world is always kept to them, and this changes
  /// nothing.
  pub fn limit_world(&mut self) {
    self.world_limited = true;
    self.fit_frame();
  }

  /// Builds the GPU world on `device`, which shows its frames in
  /// `surface` when there is one, and uploads the meshes already built.
  /// The world is not limited to the pixels of the GUI any more (R706).
  fn start_gpu(&mut self, device: GpuDevice, surface: Option<GpuSurface>) {
    let mut gpu = GpuWorld::new(device, surface, &self.atlas);
    let ships = self.ships.iter_mut().map(|layer| &mut layer.grid);
    for grid in std::iter::once(&mut self.terrain).chain(ships) {
      grid.upload_meshes(|mesh| gpu.upload_section(&mesh.pack()));
    }
    gpu.set_glint(&self.glint);
    self.gpu = Some(gpu);
    self.world_limited = false;
    self.fit_frame();
  }

  /// The GPU adapter in use, or None when the world is drawn on the CPU.
  pub fn gpu_adapter(&self) -> Option<&AdapterReport> {
    self.gpu.as_ref().map(GpuWorld::adapter)
  }

  /// Fills the whole framebuffer with `rgb`, for screens with no world
  /// and no sky behind them (`draw_panorama`).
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

  /// Draws the title panorama at `seconds` as the picture under the
  /// overlay, for a menu outside a world (R592).
  ///
  /// A new frame starts here, as with `clear_gui_background`, and the
  /// overlay stays clear wherever no menu is painted. The sky turns in
  /// every frame and the menu does not, so the menu is painted anew only
  /// when it changes (`paint_needed`).
  ///
  /// On the GPU path the passes of the sky and of the clouds that a world
  /// has draw it into the world target. On the CPU path the processor
  /// draws it into the framebuffer, as `GuiPainter::panorama` does into
  /// the overlay. The pictures are the same but for the rounding of single
  /// precision.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub fn draw_panorama(&mut self, seconds: f32) {
    let size = (self.frame.width, self.frame.height);
    self.effects = ScreenEffects::none(size);
    self.begin_overlay();
    let biome = self.content.biome(PANORAMA_BIOME);
    let colours = (biome.sky_color, biome.fog_color);
    let Some(gpu) = self.gpu.as_mut() else {
      self.sky.panorama(&mut self.frame, seconds, colours);
      return;
    };
    // The menus come before the first world, which takes the pictures of
    // the pack in `draw_world`.
    gpu.sync_sky(&self.sky);
    let (cam, clock, clouds) = panorama_view(seconds);
    let sky = SkyInput {
      cam: &cam,
      clock: &clock,
      rain: 0.0,
      colours,
      partial: 0.0,
      size,
      plain: false,
      end_sky: false,
      mood: EndMood::STILL,
      dream: false,
      hour: &SkyMood::PLAIN,
    };
    let fancy = self.settings.fancy_clouds;
    let rays = CloudRays::new(CloudMap::title(), &clouds, cam.eye, fancy);
    gpu.draw_sky(&sky, &rays);
  }

  /// Draws the sky of the dream at `seconds` as the picture under the
  /// overlay: its evening, and its sea of clouds from above, turning half a
  /// degree a second (docs/aether_design.md, 4 and 11; R617). It stands
  /// behind the screen of the maps, while the world is not drawn.
  ///
  /// A new frame starts here, as with `draw_panorama`. There is no white in
  /// it: the white that thins when the screen opens is a part of the screen,
  /// which is painted into the overlay.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub fn draw_dream_sky(&mut self, seconds: f32) {
    let size = (self.frame.width, self.frame.height);
    self.effects = ScreenEffects::none(size);
    self.begin_overlay();
    let Some(gpu) = self.gpu.as_mut() else {
      self.sky.dream_panorama(&mut self.frame, seconds);
      return;
    };
    gpu.sync_sky(&self.sky);
    let (cam, sea) = dream_view(seconds);
    let clock = dream_clock();
    let sky = SkyInput {
      cam: &cam,
      clock: &clock,
      rain: 0.0,
      colours: (DREAM_HORIZON, DREAM_HORIZON),
      partial: 0.0,
      size,
      plain: false,
      end_sky: false,
      mood: EndMood::STILL,
      dream: true,
      hour: &SkyMood::PLAIN,
    };
    let rays = CloudRays::new(CloudMap::title(), &sea, cam.eye, true);
    gpu.draw_sky(&sky, &rays);
  }

  /// Starts the overlay of a new frame. Its texels are not emptied here
  /// but when the first painter of the frame is handed out (`gui`), so a
  /// frame that paints nothing does not pay for it, and the time of the
  /// emptying falls to the painting.
  fn begin_overlay(&mut self) {
    self.overlay_stage = OverlayStage::Fresh;
    self.painting = None;
  }

  /// Whether the HUD and the screens of this frame have to be painted
  /// (R586). When they do not, the overlay keeps the picture of the frame
  /// before, which this frame shows as well, and the caller paints
  /// nothing. Call it after `draw_world`, `draw_panorama` or
  /// `clear_gui_background`, and before `draw_hud` and `gui`.
  ///
  /// `scene` is None on a frame with no world, and `screens_changed` says
  /// whether the primitives of the screens differ from those of the last
  /// frame. The picture is made from them, from the values of a
  /// `PaintKey`, and from the pictures of the pack, of which some move with
  /// time: an icon with such a tile is painted in every frame, and a
  /// compass when its needle has come to another picture.
  ///
  /// # Panics
  ///
  /// When the frame has been painted or shown already.
  pub fn paint_needed(
    &mut self,
    scene: Option<&Scene<'_>>,
    hud: &HudState,
    gui_scale: u32,
    screens_changed: bool,
  ) -> bool {
    assert!(
      self.overlay_stage == OverlayStage::Fresh,
      "whether to paint is asked before the painting of a frame"
    );
    let key = PaintKey {
      gui_scale,
      hud: hud.clone(),
      view: scene.map(|scene| view_of(scene, hud, &self.settings)),
    };
    if let Some(scene) = scene {
      self.needle = Some(NeedleView::of(scene));
    }
    let same = !screens_changed
      && self.overlay_holds_paint
      && self.painted.as_ref() == Some(&key)
      && self.paint_stands();
    if same {
      self.overlay_stage = OverlayStage::Kept;
      return false;
    }
    self.painting = Some(key);
    true
  }

  /// Whether nothing in the overlay has moved with time since it was
  /// painted: no icon has a moving tile, and every compass shows the
  /// picture of the needle that it would show now (R586).
  fn paint_stands(&self) -> bool {
    let turned = |(stack, frame): &(ItemStack, usize)| {
      let now = self.needle.map(|view| view.frame(stack, self.content));
      now.is_some_and(|now| now != Some(*frame))
    };
    !self.overlay.is_moving() && !self.overlay.needles().iter().any(turned)
  }

  /// Draws the first-person hand over the finished frame. The hand has its
  /// own depth, cleared first, so no block between the eye and the hand
  /// hides it (R171). The shimmer over what it holds is that of the moment
  /// `seconds` (R590).
  fn draw_hand_overlay(
    &mut self,
    cam: &Camera,
    light: &LightMap,
    fog: Rgb,
    seconds: f64,
  ) {
    let (w, h) = (self.frame.width, self.frame.height);
    if self.hand_frame.width != w || self.hand_frame.height != h {
      self.hand_frame = Framebuffer::new(w, h);
    }
    self.hand_frame.clear(Rgb::from_hex(0));
    // The shimmer lies over an enchanted shield too, which is of the faces
    // of the flat batch (R650).
    let glint = WorldGlint::at(&self.glint, seconds);
    self.hand_batch.fill_lit(
      &mut self.hand_frame,
      cam,
      &self.models,
      |shown, texel, fine| glint.over_texel(shown, texel, fine).to_u32(),
    );
    draw_textured(
      &mut self.hand_frame,
      cam,
      &self.atlas,
      light,
      fog,
      &self.hand_textured,
      &glint,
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
    let settings = self.settings;
    self.needle = Some(NeedleView::of(scene));
    let mut gui = self.gui(gui_scale);
    draw_hud_overlay(&mut gui, scene, hud, &settings);
  }

  /// Paints the pictures `views` of a totem's pop into the overlay, the
  /// first one farthest back (R580). Call it after `draw_hud` and before
  /// the screens are painted, so that the pop lies over the one and under
  /// the other. It shows with the HUD hidden too (APPROX). Without a view
  /// it does nothing.
  ///
  /// # Panics
  ///
  /// When a view is of an animation without pictures, which cannot be when
  /// the films set last and the library of the game are those of one
  /// `TotemPacks`, or the overlay of this frame was already laid over it
  /// (see `gui`).
  pub fn draw_totem(&mut self, views: &[TotemView<'_>]) {
    if views.is_empty() {
      return;
    }
    self.open_overlay();
    let pixel = self.overlay.width() as f32 / self.window.0 as f32;
    for view in views {
      self.totem.paint(&mut self.overlay, view, pixel);
    }
  }

  /// The land of `map` as a small island that hangs in the air, 129 by 144
  /// texels with holes, for the screen on which he chooses where he wakes
  /// (docs/aether_design.md, 10.3; R619). `light` is the colour of the light
  /// on its point, as 0x00RRGGBB. While there is no map the whole island is
  /// a bank of cloud.
  ///
  /// It is a picture of its own and touches no frame. The same map gives the
  /// same picture, so the caller keeps it.
  ///
  /// # Panics
  ///
  /// When `light` has bits above the low 24 set.
  pub fn island(&mut self, map: Option<&LandMap>, light: u32) -> PackImage {
    let light = Rgb::from_hex(light);
    paint_island(map, light, &self.atlas, &mut self.map_colours)
  }

  /// The same land flat from above, 129 by 129 texels, north at the top
  /// (R619). The owner sees it beside the island before he decides which of
  /// the two he wants (docs/aether_design.md, 15).
  ///
  /// # Panics
  ///
  /// When `light` has bits above the low 24 set.
  pub fn flat_land(&mut self, map: &LandMap, light: u32) -> PackImage {
    let light = Rgb::from_hex(light);
    flat_land(map, light, &self.atlas, &mut self.map_colours)
  }

  /// A painter into the overlay of the frame, for the game's screens.
  /// The first painter of a frame empties the overlay first. What is
  /// painted shows in the frame once `compose` has laid it over.
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0, or the overlay of this frame was already laid
  /// over it or shown: a frame is painted in full before `compose` and
  /// `show`, and the next painting starts with `draw_world`,
  /// `draw_panorama` or `clear_gui_background`. Also when `paint_needed`
  /// has kept the paint for this frame.
  pub fn gui(&mut self, gui_scale: u32) -> GuiPainter<'_> {
    self.open_overlay();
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

  /// Makes the overlay ready to be painted into: the first painting of a
  /// frame empties it first, and what it is painted from is noted (R586).
  ///
  /// # Panics
  ///
  /// When the overlay of this frame was already laid over it or shown, or
  /// when `paint_needed` has kept the paint for this frame.
  fn open_overlay(&mut self) {
    match self.overlay_stage {
      OverlayStage::Fresh => {
        self.overlay.clear();
        self.painted = self.painting.take();
      }
      OverlayStage::Painted => {}
      OverlayStage::Kept => panic!(
        "the frame keeps the paint of the frame before: paint only when \
         paint_needed() says so"
      ),
      OverlayStage::Composed | OverlayStage::Shown => panic!(
        "the overlay was laid over the frame: start the next frame \
         before painting again"
      ),
    }
    self.overlay_stage = OverlayStage::Painted;
    self.overlay_holds_paint = true;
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
  /// `show` or after it. The picture has every pixel of the world, with
  /// the overlay over it in squares as the window shows it (R706).
  ///
  /// Returns the times of the composite's steps on the GPU: the overlay
  /// upload, the composite pass, and the readback. They are zero on the
  /// CPU path and for a second call.
  ///
  /// # Panics
  ///
  /// On the GPU path, when no frame was started with `draw_world`,
  /// `draw_panorama` or `clear_gui_background` since the frame size last
  /// changed, or when the composed picture cannot be read back.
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
        let painted = matches!(
          self.overlay_stage,
          OverlayStage::Painted | OverlayStage::Kept
        );
        if painted {
          self.overlay.lay_over(&mut self.frame);
          self.overlay.shimmer_over(&mut self.frame, &self.glint);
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
  /// after the painting, once a frame. The world and the overlay are each
  /// scaled up from their own size (R706).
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
  /// was started with `draw_world`, `draw_panorama` or
  /// `clear_gui_background` since the frame size last changed.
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
  /// `use_window` was called), or no frame was started with `draw_world`,
  /// `draw_panorama` or `clear_gui_background` since the frame size last
  /// changed.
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

  /// The size of the framebuffer in pixels, width then height: that of the
  /// world. Unlike `framebuffer`, it may be asked at any point of a frame.
  /// What is laid out or hit by the mouse goes by `gui_size`.
  pub fn frame_size(&self) -> (u32, u32) {
    (self.frame.width, self.frame.height)
  }

  /// The size of the overlay in pixels, width then height, into which the
  /// HUD and the screens are painted (R706). The canvas, the GUI scale and
  /// the pointer go by it. In a window over Full HD it is smaller than
  /// `frame_size`, and everywhere else the same.
  pub fn gui_size(&self) -> (u32, u32) {
    (self.overlay.width(), self.overlay.height())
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
  /// When the overlay is in the `Painted` or the `Kept` stage, or the
  /// world is drawn on the GPU and the overlay is not in the `Composed`
  /// stage.
  fn assert_composed(&self) {
    let owed = matches!(
      self.overlay_stage,
      OverlayStage::Painted | OverlayStage::Kept
    );
    assert!(
      !owed,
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
  /// when they arrive.
  ///
  /// The layers of the End ships go as well. Every world has a ship of the
  /// same id, and hers would show the meshes of the old one and wait for
  /// jobs that never end (R603).
  pub fn begin_world(&mut self) {
    self.workers.begin_world();
    self.terrain.clear();
    self.ships.clear();
    self.terrain_idle = false;
    self.terrain_done = 0;
    self.terrain_expected = 0;
  }

  /// Begins the map of the clouds of the world with the seed `seed`, on a
  /// thread of its own, unless it is there (R710). Call it with
  /// `begin_world`, as soon as the world is open: the loading screen then
  /// waits for the map (`terrain_built`, `near_built`), and no frame makes
  /// it. A world that was not begun gets its map in its first frame.
  pub fn begin_sky(&mut self, seed: i64) {
    self.clouds.begin(seed);
  }

  /// The share of the sections the render distance needs that have their
  /// current mesh, from 0 to 1 (R143). Zero until a frame has counted them.
  pub fn terrain_progress(&self) -> f32 {
    if self.terrain_expected == 0 {
      return 0.0;
    }
    (self.terrain_done as f32 / self.terrain_expected as f32).clamp(0.0, 1.0)
  }

  /// Whether every section in range has its current mesh (R139), and the
  /// clouds of the world their map (`begin_sky`, R710). False until a frame
  /// has checked the sections of the open world.
  pub fn terrain_built(&self) -> bool {
    self.terrain_idle && !self.clouds.is_making()
  }

  /// Whether the land within `reach` chunks of the eye has all of its
  /// current meshes, or all of the land when the render distance is less,
  /// and so has each End ship in view (docs/aether_design.md, 8.4; R618).
  /// False until a frame has checked the sections of the open world, and
  /// while the map of the clouds is being made (R710).
  ///
  /// `terrain_progress` cannot answer this: a section of air counts as done
  /// as soon as its chunk is there, so most of the share comes before the
  /// first mesh.
  pub fn near_built(&self, reach: u32) -> bool {
    let hers = |layer: &ShipLayer| {
      layer.grid.has_built(layer.chunks_in_range())
    };
    let near = self.terrain_idle
      || (self.terrain.near_built(reach) && self.ships.iter().all(hers));
    near && !self.clouds.is_making()
  }

  /// Drops the meshes of every section of chunk `pos`, on the GPU too.
  ///
  /// The game calls this when a chunk unloads. A mesh still being built
  /// for the chunk is dropped when it arrives.
  pub fn forget_chunk(&mut self, pos: ChunkPos) {
    self.terrain.forget(pos);
    for layer in &mut self.ships {
      layer.grid.forget(pos);
    }
  }

  /// Takes the finished meshes, then submits the nearest stale sections.
  ///
  /// Each section asks for the level of detail its distance gives (R365).
  /// It draws that level once a mesh of it has arrived, and until then it
  /// keeps drawing the level it has. At most `SUBMIT_BUDGET` meshes are
  /// submitted per frame, and none while `MAX_JOBS` are under way. A
  /// section whose chunk border is not loaded yet is retried on a later
  /// frame, and up to `MAX_WAITING` of them are passed over in one.
  ///
  /// Only the sections of chunks that changed are looked at, and those of
  /// the columns whose level of detail changed when the eye entered
  /// another chunk (`TerrainGrid::follow`, R583). A chunk is not meshed
  /// before it is `Full`, and so lit (lag stage 25). A stale section
  /// follows `MeshNeed`: a section of air needs no mesh, and a section far
  /// from the eye has one job in flight at a time, whose result is shown
  /// when it arrives.
  ///
  /// On the GPU path a mesh comes packed, its faces go to the GPU here, and
  /// the CPU keeps no vertices (R583).
  ///
  /// Each End ship in view has a grid of her own, whose eye is the eye as
  /// her docks have it, so a new drift changes no mesh. Her jobs are taken
  /// first, within the same budgets, since she fills the view; the terrain
  /// is not built before her docks are (R603).
  ///
  /// Returns the number of meshes the workers finished, the stale ones
  /// included (stage 10b).
  fn refresh_meshes(&mut self, scene: &Scene<'_>, eye: Vec3) -> u64 {
    let world = scene.world;
    let radius = self.settings.render_distance;
    let heights = world.dimension.heights;
    let (lowest, layers) = (heights.min_section(), heights.section_count());
    let land_eye = eye - scene.shift_of(Drift::NONE);
    self.terrain.fit(lowest, layers);
    self
      .terrain
      .place(BlockPos::containing(land_eye).chunk(), radius);
    ShipLayer::keep(&mut self.ships, scene.ships, &mut self.terrain);
    for (layer, sight) in self.ships.iter_mut().zip(scene.ships) {
      let ship_eye = eye - scene.shift_of(sight.drift);
      layer.grid.fit(lowest, layers);
      layer
        .grid
        .place(BlockPos::containing(ship_eye).chunk(), radius);
    }
    let finished = self.workers.take_finished();
    let built = u64::try_from(finished.len())
      .expect("a mesh count fits in a u64");
    for (mut mesh, faces) in finished {
      let range = self.gpu.as_mut().and_then(|gpu| {
        // A mesh asked for before the GPU was started comes unpacked.
        let faces = faces.unwrap_or_else(|| mesh.pack());
        gpu.upload_section(&faces)
      });
      let at = mesh.pos().chunk();
      let ship =
        self.ships.iter_mut().find(|layer| layer.chunks.contains(at));
      let grid = match ship {
        Some(layer) => &mut layer.grid,
        None => &mut self.terrain,
      };
      grid.arrive(mesh, range, scene.seconds);
    }
    let columns = range_columns(radius);
    let chunks = world.loaded_chunks();
    let mut whole =
      self.terrain.follow(world, chunks, scene.seconds) == columns;
    self.terrain.order_stale(land_eye);
    let mut expected = columns;
    for (layer, sight) in self.ships.iter_mut().zip(scene.ships) {
      let hers = layer.chunks_in_range();
      whole &= layer.follow(world, scene.seconds) == hers;
      expected += hers;
      layer.grid.order_stale(eye - scene.shift_of(sight.drift));
    }
    let look = (self.settings.smooth_lighting, self.gpu.is_some());
    let mut left = SUBMIT_BUDGET;
    let ships = self.ships.iter_mut().map(|layer| &mut layer.grid);
    for grid in ships.chain(std::iter::once(&mut self.terrain)) {
      left -= send_jobs(grid, &mut self.workers, world, look, left);
    }
    let mut done = self.terrain.done();
    whole &= self.terrain.is_settled();
    for layer in &self.ships {
      done += layer.grid.done();
      whole &= layer.grid.is_settled();
    }
    self.terrain_done = done;
    self.terrain_expected = expected * layers;
    self.terrain_idle = whole;
    built
  }

  /// Finds the sections that `cam` sees in the frame of `scene`, in the
  /// order of the draws, and counts those the view leaves out (stage 13).
  ///
  /// A section is in view when its box reaches the frustum (R22). The
  /// fade runs from the second the section first drew (L5973). Each layer
  /// is asked with the camera as it has it, first the land and then the End
  /// ships, and the translucent parts of all are sorted together (R603).
  fn find_visible(&mut self, cam: &Camera, scene: &Scene<'_>) {
    let tangents = half_tangents(cam, self.frame.width, self.frame.height);
    let fade_seconds = self.settings.chunk_fade_seconds;
    self.visible.clear();
    let ships = self.ships.iter().map(|layer| &layer.grid);
    let grids = std::iter::once(&self.terrain).chain(ships);
    for (number, (grid, (shift, _))) in
      grids.zip(scene.layers()).enumerate()
    {
      let view = ViewFrustum::new(&layer_camera(cam, shift), tangents);
      grid.add_visible(
        &view,
        shift,
        u8::try_from(number).expect(LAYERS_MESSAGE),
        scene.seconds,
        fade_seconds,
        &mut self.visible,
      );
    }
    self.visible.sort_translucent(cam.eye);
  }

  /// Draws the opaque and cutout layers of the visible sections on the
  /// CPU, in the order `find_visible` gives, front to back.
  ///
  /// `look` is what their texels go through (R710). Each section fades in
  /// from the fog colour over `chunk_fade_seconds`.
  /// Returns the number of layer draw calls, three for each section, those
  /// of `draw_translucent` with them, and the triangle count (stage 13).
  fn draw_sections(
    &mut self,
    cam: &Camera,
    look: &LandLook<'_>,
  ) -> (u32, u32) {
    let (width, height) = (self.frame.width, self.frame.height);
    let rast = Rasterizer::new(cam, width, height);
    let atlas: &TextureAtlas = &self.atlas;
    let frame = &mut self.frame;
    let (terrain, ships) = (&self.terrain, &self.ships);
    let seen = &self.visible;
    let mut triangles = 0;
    let mut calls: u32 = 0;
    for section in &seen.sections {
      let mesh = mesh_of(terrain, ships, section);
      let (origin, fade) = (section.corner, section.fade);
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Solid,
        origin,
        false,
        |v: &Vertex| Some(look.solid(atlas, fade, v)),
      );
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Cutout,
        origin,
        false,
        |v: &Vertex| {
          let (colour, alpha) = look.solid(atlas, fade, v);
          (alpha >= CUTOUT_ALPHA).then_some((colour, 1.0))
        },
      );
      calls += 3;
    }
    (calls, triangles)
  }

  /// Draws the translucent layers of the visible sections on one side of
  /// the underside of the clouds on the CPU, back to front (R587).
  ///
  /// `over` picks the sections over it, and without it the sections under
  /// it are drawn (`over_clouds`). `look` is what their texels go through:
  /// each takes the fog by its own distance before it is blended, as on the
  /// GPU, since `LandLook::lay_fog` has been over the frame already. Returns
  /// the triangle count; `draw_sections` has counted the draw calls.
  fn draw_translucent(
    &mut self,
    cam: &Camera,
    look: &LandLook<'_>,
    over: bool,
  ) -> u32 {
    let rast = Rasterizer::new(cam, self.frame.width, self.frame.height);
    let atlas: &TextureAtlas = &self.atlas;
    let frame = &mut self.frame;
    let (terrain, ships) = (&self.terrain, &self.ships);
    let seen = &self.visible;
    let mut triangles = 0;
    for &place in &seen.translucent {
      let section = &seen.sections[place];
      if over_clouds(section.pos) != over {
        continue;
      }
      let mesh = mesh_of(terrain, ships, section);
      triangles += draw_layer(
        frame,
        &rast,
        mesh,
        RenderLayer::Translucent,
        section.corner,
        true,
        |v: &Vertex| Some(look.clear(atlas, section.fade, v)),
      );
    }
    triangles
  }

  /// The map of the clouds of `scene`, and the state of them and of the haze
  /// in the `weather`, the rain and the thunder level (R587), or in the
  /// dream that of the sea under the island (R617). None while the map is
  /// still being made (`begin_sky`, R710).
  ///
  /// The wind moves the clouds by the game time, which stands still in a
  /// pause and is saved with the world.
  ///
  /// A twilight in `hour`, the mood of the frame, lies over this layer by
  /// its level, whatever the weather is. Showers in it raise and darken the
  /// clouds by themselves, so the layer under them has to be that of clear
  /// weather, or the rain would count twice (R718).
  fn cloud_sky(
    &mut self,
    scene: &Scene<'_>,
    weather: (f32, f32),
    hour: &SkyMood,
  ) -> Option<(Arc<CloudMap>, CloudSky)> {
    let world = scene.world;
    let map = self.clouds.of(world.seed)?;
    let ticks = cloud_ticks(scene);
    let (clock, partial) = (&world.clock, clock_part(scene));
    let sky = if world.dimension.dream {
      CloudSky::dream(ticks, false)
    } else if hour.shower.is_some() {
      CloudSky::under(ticks, hour.closed, clock, partial)
    } else {
      CloudSky::of(ticks, weather, clock, partial)
    };
    Some((map, sky))
  }

  /// Records the hitboxes of every entity in view and the player
  /// (12.10.2).
  fn draw_hitboxes(&mut self, scene: &Scene<'_>, cam: &Camera) {
    let view = half_tangents(cam, self.frame.width, self.frame.height);
    let range = (self.settings.render_distance, view);
    for (shift, docks) in scene.layers() {
      let from = layer_camera(cam, shift);
      for id in layer_list(scene.entities, &from, docks, range) {
        if let Some(entity) = scene.entities.get(id) {
          let aabb = entity.body.aabb().offset(shift);
          self.models.draw_hitbox(&mut self.overlay_batch, aabb);
        }
      }
    }
    let aabb = scene.player.body.aabb();
    self.models.draw_hitbox(&mut self.overlay_batch, aabb);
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

/// What the hour makes of the frame of `scene`: the twilight of its world,
/// or nothing (R718). `rain` is the level of the rain, which takes the
/// twilight away, and `open` how open the sky is over the eye.
///
/// `flat` says that the sky is the colour of the fog alone: in the Nether,
/// in a fluid or powder snow, and for a blind player. There is no evening
/// there, nor in the End and the dream, which have a sky of their own. The
/// sky of the GPU takes no mood but a plain one in all of these places, and
/// panics for another (`GpuSkyUniform::of`).
fn hour_of(scene: &Scene<'_>, flat: bool, rain: f32, open: f64) -> SkyMood {
  let world = scene.world;
  let (clock, partial) = (&world.clock, clock_part(scene));
  if flat || world.dimension.end_sky || world.dimension.dream {
    return SkyMood::plain(sun_direction(clock.sun_angle(partial)));
  }
  SkyMood::twilight_alone(world.seed, (clock, partial), rain, open)
}

/// How far the day clock of `scene` has gone on since its last tick, from 0
/// to 1: the part of the game tick while it runs, as much less as it is
/// slower, and nothing while it stands still (`time pause`, `time rate`, the
/// rule advance_time).
///
/// With the part of the game tick alone the hour of a clock that stands
/// still ran a tick on and fell back, twenty times a second, and an evening
/// trembled (R718). A fast clock goes on by one tick at the most, as before.
fn clock_part(scene: &Scene<'_>) -> f32 {
  let clock = &scene.world.clock;
  if clock.paused || !scene.world.rules.advance_time {
    return 0.0;
  }
  scene.partial_tick * clock.rate.min(1.0) as f32
}

/// The game time of `scene` with the part of a tick, by which the wind moves
/// the clouds (R587).
fn cloud_ticks(scene: &Scene<'_>) -> f64 {
  scene.world.game_time as f64 + f64::from(scene.partial_tick)
}

/// The heaps over the island of the dream, in the state `sky`, before an eye
/// at `eye`: the clouds of `map` higher up and moved (R617).
fn high_rays<'a>(
  map: &'a CloudMap,
  sky: &'a CloudSky,
  eye: Vec3,
) -> CloudRays<'a> {
  CloudRays::new(map, sky, eye, true).raised(HEAPS_RISE, HEAPS_SHIFT)
}

/// Lays the falling rain and the bow in it over `frame`, on the way without
/// a GPU. `rain` is the clouds of the frame and the depth of the land from
/// before they were drawn, or None when no rain is in the air. `climate`
/// says what falls where (R710).
fn draw_rain(
  frame: &mut Framebuffer,
  cam: &Camera,
  rain: Option<(CloudRays<'_>, &[f32])>,
  climate: &RainClimate,
) {
  let Some((clouds, land)) = rain else {
    return;
  };
  let rays = RainRays {
    clouds,
    mood: clouds.mood,
    climate,
  };
  rays.draw(frame, cam, land);
}

/// What falls about the eye in the frame of `scene` that `cam` sees, while
/// it rains (R710). `about` is the clouds over the land and the columns
/// about the eye, and `lit` the fog of the frame and the light at the eye.
fn drops_about<'a>(
  scene: &Scene<'_>,
  cam: &Camera,
  about: (Overhead<'a>, &'a RainColumns),
  lit: (&Fog, &LightMap),
) -> RainDrops<'a> {
  let (over, columns) = about;
  let (fog, light) = lit;
  let body = &scene.player.body;
  let cell = BlockPos::containing(cam.eye);
  RainDrops {
    over,
    columns,
    eye: cam.eye,
    speed: (body.pos - body.prev_pos) * f64::from(TICKS_PER_SECOND),
    seconds: scene.seconds,
    ahead: fog.colour_along(Vec3::from_angles(cam.yaw, 0.0)),
    light: lit_colour(scene.world, light, cell),
  }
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

/// The camera `cam` in the coordinates of a layer that the frame sees moved
/// by `shift` (`Scene::shift_of`, R603).
fn layer_camera(cam: &Camera, shift: Vec3) -> Camera {
  Camera {
    eye: cam.eye - shift,
    ..cam.clone()
  }
}

/// The entities of one layer that may be drawn from `cam`, the camera in
/// the coordinates of the layer (`draw_list`, R603). `range` holds the
/// render distance and the tangents of half the field of the frame, and
/// `docks` the chunks that the layer of an End ship takes entities of.
fn layer_list(
  entities: &EntityStore,
  cam: &Camera,
  docks: Option<ChunkRect>,
  range: (u32, (f64, f64)),
) -> Vec<EntityId> {
  let mut ids = draw_list(entities, cam, range.0, range.1);
  if let Some(docks) = docks {
    ids.retain(|&id| {
      entities.get(id).is_some_and(|entity| {
        docks.contains(BlockPos::containing(entity.body.pos).chunk())
      })
    });
  }
  ids
}

/// The mesh that `section` draws: from the grid of the land `land`, or from
/// that of its ship among `ships` (R603).
///
/// # Panics
///
/// When the section is not of the last `Renderer::find_visible`.
fn mesh_of<'a>(
  land: &'a TerrainGrid,
  ships: &'a [ShipLayer],
  section: &VisibleSection,
) -> &'a SectionMesh {
  let grid = match usize::from(section.layer).checked_sub(1) {
    Some(ship) => &ships[ship].grid,
    None => land,
  };
  grid.mesh(section.id).expect(VISIBLE_MESH_MESSAGE)
}

/// Sends off the mesh jobs of the nearest stale sections of `grid`, at most
/// `left` of them, and none while `MAX_JOBS` are under way. A section whose
/// chunk border is not loaded yet goes back to the list, and up to
/// `MAX_WAITING` of them are passed over.
///
/// `look` is the smooth lighting setting, and whether the faces come packed
/// for the GPU. Returns the number of jobs sent.
fn send_jobs(
  grid: &mut TerrainGrid,
  workers: &mut MeshWorkers,
  world: &World,
  look: (bool, bool),
  left: usize,
) -> usize {
  let (smooth, pack) = look;
  let mut waiting = Vec::new();
  let mut started = 0;
  while started < left && waiting.len() < MAX_WAITING {
    if workers.in_flight() >= MAX_JOBS {
      break;
    }
    let Some((pos, lod)) = grid.next_stale() else {
      break;
    };
    match SectionSnapshot::capture(world, pos) {
      Some(snapshot) => {
        grid.launch(pos, lod, snapshot.revision());
        workers.submit(snapshot, smooth, lod, pack);
        started += 1;
      }
      None => waiting.push(pos),
    }
  }
  for pos in waiting {
    grid.put_back(pos);
  }
  started
}

/// The minimum corner of a section, as a world point.
pub(crate) fn section_origin(pos: SectionPos) -> Vec3 {
  let o = pos.min_block();
  Vec3::new(f64::from(o.x), f64::from(o.y), f64::from(o.z))
}

/// The centre of a section, as a world point.
pub(crate) fn section_centre(pos: SectionPos) -> Vec3 {
  section_middle(section_origin(pos))
}

/// The centre of a section whose minimum corner is at `corner`.
pub(crate) fn section_middle(corner: Vec3) -> Vec3 {
  let half = f64::from(SECTION_SIZE) / 2.0;
  corner + Vec3::new(half, half, half)
}

/// Whether the eye is in the open air of a world with a sky, over ground
/// that goes down to the floor of the world: the light of the sky reaches
/// the eye (R588). A place that is not loaded counts as open.
///
/// The islands of the End float, so their undersides are seen from beside
/// and from below, and the ground there hides nothing. Those of the dream
/// float as well (R617).
fn in_open_air(world: &World, eye: Vec3) -> bool {
  let rules = &world.dimension;
  let grounded = rules.has_skylight && !rules.end_sky && !rules.dream;
  let light = world.sky_light(BlockPos::containing(eye));
  grounded && light.is_none_or(|level| level > 0)
}

/// The chunks the render distance needs, loaded or not: the square of
/// chunks of the render distance (R143).
fn range_columns(radius: u32) -> usize {
  let side =
    2 * usize::try_from(radius).expect("the radius fits a usize") + 1;
  side * side
}

/// The fade-in amount of a section drawn first at `first`, at `now`.
///
/// It runs from 0 to 1 over `seconds`. A fade of 0 seconds is full at
/// once, which the `--screenshot` mode relies on.
pub(crate) fn fade_amount(now: f64, first: f64, seconds: f32) -> f32 {
  if seconds <= 0.0 {
    return 1.0;
  }
  ((now - first) / f64::from(seconds)).clamp(0.0, 1.0) as f32
}

/// Draws the triangles of one layer of `mesh`, placed at `origin`.
///
/// Each corner is moved to camera space in double precision before the
/// rasterizer sees it. A face that is seen from its outer side alone is left
/// out for an eye on the other side (R683), and the faces of the translucent
/// layer go from the back to the front (R684), both as on the GPU. Returns
/// the number of triangles filled.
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
  let vertices = mesh.layer(layer);
  let (triples, rest) = vertices.as_chunks::<3>();
  assert!(rest.is_empty(), "a mesh layer holds whole triangles");
  let mut fill = |tri: &[Vertex; 3]| -> u32 {
    if !rast.sees(tri[0].looks, origin + local_place(&tri[0])) {
      return 0;
    }
    let corners = [
      to_view(rast, origin, &tri[0]),
      to_view(rast, origin, &tri[1]),
      to_view(rast, origin, &tri[2]),
    ];
    rast.draw_triangle(frame, corners, translucent, &shade)
  };
  let clear = if translucent {
    ClearFaces::of(vertices, mesh.lod())
  } else {
    None
  };
  let mut triangles = 0;
  let Some(clear) = clear else {
    for tri in triples {
      triangles += fill(tri);
    }
    return triangles;
  };
  let eye = clear.eye_cell(origin, rast.eye());
  for face in clear.back_to_front(eye) {
    let first = 2 * face as usize;
    for tri in &triples[first..first + 2] {
      triangles += fill(tri);
    }
  }
  triangles
}

/// The place of `v` in its section.
fn local_place(v: &Vertex) -> Vec3 {
  let [x, y, z] = v.position.map(f64::from);
  Vec3::new(x, y, z)
}

/// A section vertex moved from section-local to camera space.
fn to_view(rast: &Rasterizer, origin: Vec3, v: &Vertex) -> Vertex {
  Vertex {
    position: rast.to_view(origin + local_place(v)),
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
  let lit = light.sample(v.block_light, v.sky_light);
  lit_texel(atlas, lit, fade, v)
}

/// The same with the light `lit` on it, whatever light that is: a section
/// has more than one (`LandLook`, R710).
pub(crate) fn lit_texel(
  atlas: &TextureAtlas,
  lit: Rgb,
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
/// or drunk moves to the mouth and bobs there (R504). A shield is a body of
/// its own, which rises before the player while it is raised (R650). The
/// shimmer lies over an enchanted item (R590). `side` is the main hand's
/// side (R211). Returns the number of flat triangles recorded.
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
        && matches!(
          using.kind,
          ItemUse::Eat | ItemUse::DrinkPotion | ItemUse::DrinkMilk
        ) =>
    {
      eat_shift(f64::from(using.ticks) + f64::from(scene.partial_tick))
    }
    _ => Vec3::ZERO,
  };
  let main_swing = swing_of(Hand::Main);
  let content = scene.world.content();
  let main_from = textured.triangles().len();
  let mut triangles = match player.inventory.hand(Hand::Main) {
    Some(stack) => {
      let hand = (Hand::Main, side);
      let held = (stack, hand, main_swing, shift_of(Hand::Main));
      let drawn =
        draw_held(batch, textured, models, atlas, cam, scene, held);
      textured.shimmer_from(main_from, stack, content);
      drawn
    }
    None => models.draw_hand(batch, cam, side, None, main_swing),
  };
  let off_from = textured.triangles().len();
  if let Some(stack) = player.inventory.hand(Hand::Off) {
    let held = (
      stack,
      (Hand::Off, side.opposite()),
      swing_of(Hand::Off),
      shift_of(Hand::Off),
    );
    triangles += draw_held(batch, textured, models, atlas, cam, scene, held);
    textured.shimmer_from(off_from, stack, content);
  }
  triangles
}

/// Records one held item in first person, in `hand` on `side`, at the swing
/// `swing` (R216), moved by `shift` in the hand frame (R504): a block with
/// box geometry as its textured boxes, a shield as its model (R650), an
/// item with a sprite as its extruded model, and anything else as a plain
/// box. The light is the light at the
/// eye, whatever the shift. Returns the number of flat triangles
/// recorded.
fn draw_held(
  batch: &mut FlatBatch,
  textured: &mut TexturedBatch,
  models: &EntityModel,
  atlas: &TextureAtlas,
  cam: &Camera,
  scene: &Scene<'_>,
  (stack, (hand, side), swing, shift): (
    &ItemStack,
    (Hand, MainHand),
    f64,
    Vec3,
  ),
) -> u32 {
  let content = scene.world.content();
  let light = light_at(scene.world, BlockPos::containing(cam.eye));
  // The item is placed from the eye, so the shift moves the eye it is
  // placed from. The frame is still drawn from `cam`.
  let moved = models.held_camera(cam, side, shift);
  let cam = &moved;
  let kind = stack.def(content).kind;
  // A banner is held as the body that it is where it stands (R652).
  if stack.banner_field(content).is_some() {
    let arms = stack.shown_arms(content).expect("a banner shows its field");
    return models.push_held_banner(batch, cam, side, arms, swing);
  }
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
  if kind == ItemKind::Shield {
    let guard = scene.player.guard();
    let partial = scene.partial_tick;
    let hold = (guard.share(hand, partial), guard.jolt(hand, partial));
    return models.push_held_shield(batch, cam, side, hold, swing, stack);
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
  use haiku_world::ChunkStatus;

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
  fn r588_the_ground_hides_nothing_in_the_end_and_the_nether() {
    use haiku_core::{DimensionType, Rng};
    let open = |dimension: DimensionType| {
      let content = Content::get();
      let world = World::new_in(dimension, 1, Rng::new(1), content);
      in_open_air(&world, Vec3::new(0.5, 150.0, 0.5))
    };
    assert!(open(DimensionType::OVERWORLD));
    assert!(!open(DimensionType::END), "its islands float");
    assert!(!open(DimensionType::NETHER), "it has no sky");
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
  fn spec_13_1_1_chunk_fades_in_over_its_fade_time() {
    assert_eq!(fade_amount(5.0, 4.0, 0.0), 1.0);
    assert!((fade_amount(4.375, 4.0, 0.75) - 0.5).abs() < 1e-6);
    assert_eq!(fade_amount(9.0, 4.0, 0.75), 1.0);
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
  fn r706_only_the_world_grows_where_nothing_limits_it() {
    let mut r = cpu_renderer(2560, 1440);
    assert_eq!(r.frame_size(), (1280, 720), "the processor draws it");
    assert_eq!(r.gui_size(), (1280, 720));
    // What `start_gpu` does once the GPU draws the world.
    r.world_limited = false;
    r.fit_frame();
    assert_eq!(r.frame_size(), (2560, 1440));
    assert_eq!(r.gui_size(), (1280, 720), "the GUI is as large as before");
    assert_eq!(r.effects.size(), (2560, 1440), "they move the world");
    // The options turn the world down and leave the GUI as it is.
    let mut settings = r.settings;
    settings.render_scale = 2;
    r.set_settings(settings);
    assert_eq!(r.frame_size(), (1280, 720));
    assert_eq!(r.gui_size(), (1280, 720));
    settings.render_scale = 1;
    r.set_settings(settings);
    assert_eq!(r.frame_size(), (2560, 1440));
    // In a small window there is nothing to be told apart.
    r.resize(1920, 1080);
    assert_eq!((r.frame_size(), r.gui_size()), ((1920, 1080), (1920, 1080)));
    r.resize(2560, 1440);
    r.limit_world();
    assert_eq!((r.frame_size(), r.gui_size()), ((1280, 720), (1280, 720)));
  }

  #[test]
  fn r706_settings_that_change_no_size_keep_what_is_painted() {
    let mut r = cpu_renderer(8, 6);
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    let settings = r.settings;
    r.set_settings(settings);
    assert!(r.overlay_holds_paint);
    assert_eq!(r.overlay.texel(0), 0xFF_FF_00_00);
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r706_a_large_window_shows_the_gui_in_squares() -> Result<(), GpuError> {
    let window = (2560, 1440);
    let mut r = cpu_renderer(window.0, window.1);
    r.use_gpu()?;
    assert_eq!((r.frame_size(), r.gui_size()), (window, (1280, 720)));
    r.clear_gui_background(Rgb::from_hex(0x10_20_30));
    r.gui(1).fill((3, 5, 1, 1), 0xFF_FF_00_00);
    r.show_offscreen()?;
    let mut shown = vec![0_u32; 2560 * 1440];
    let world = r.gpu.as_ref().expect("use_gpu() built the GPU world");
    world.read_stand_in(&mut shown)?;
    // One pixel of the GUI, and nothing beside its four of the window.
    let red: Vec<usize> = shown
      .iter()
      .enumerate()
      .filter(|&(_, &colour)| colour == 0xFF_00_00)
      .map(|(at, _)| at)
      .collect();
    let corner = 10 * 2560 + 6;
    let square = [corner, corner + 1, corner + 2560, corner + 2561];
    assert_eq!(red, square);
    let rest = shown.iter().filter(|&&colour| colour == 0x10_20_30).count();
    assert_eq!(rest, shown.len() - 4);
    // A picture that is read back is the same one.
    r.compose();
    assert_eq!(r.framebuffer().color, shown);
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
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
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
        rect: (2, 100, 120, 10),
        stamp: "[14:07]".to_string(),
        text: "hello".to_string(),
        indent: 48,
        alpha: 1.0,
      }],
      chat_scale: 1,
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
      draw_hud_overlay(&mut gui, &scene, &hud, &r.settings);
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
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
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
  fn r596_a_blind_player_sees_a_black_sky_at_noon_from_either_view() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{EffectInstance, GameMode, Player};
    let content = Content::get();
    // As above, the whole frame is sky, but for the player from outside.
    let mut world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    world.clock.set(6_000);
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut r = cpu_renderer(64, 48);
    let black = BLACK.to_u32();
    for blind in [false, true] {
      if blind {
        let effect = StatusEffect::Blindness;
        player.effects.add(EffectInstance::timed(effect, 0, 220));
      }
      player.perspective = Perspective::FirstPerson;
      let mut scene = gear_scene(&world, &player, &entities, &blocks);
      scene.hide_hand = true;
      r.draw_world(&scene);
      let dark = r.frame.color.iter().all(|&c| c == black);
      assert_eq!(dark, blind, "blind: {blind}");
      player.perspective = Perspective::ThirdPersonBack;
      r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
      assert_eq!(r.frame.color[0] == black, blind, "blind: {blind}");
    }
    // The black thins in the last second of the effect (L6037).
    player.effects.clear();
    let ending = EffectInstance::timed(StatusEffect::Blindness, 0, 10);
    player.effects.add(ending);
    r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
    assert_ne!(r.frame.color[0], black, "half of the black is gone");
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
      shown = r.terrain.shown(cell.section()).map(|(m, _)| m.revision());
      if shown.is_some() {
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(shown.is_some(), "the section was never drawn");
    assert_ne!(shown, world.section_revision(cell.section()));
  }

  #[test]
  fn r583_the_terrain_is_built_when_every_section_has_its_mesh() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    // The 9 chunks in range each hold one block, and the ring around them
    // is loaded, as their meshes need it.
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (-2..=2)
      .flat_map(|x| {
        (-2..=2).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let mut world = world_of(&chunks);
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let settings = RenderSettings {
      render_scale: 1,
      render_distance: 1,
      ..RenderSettings::default()
    };
    let mut r = Renderer::new(content, settings, 64, 48);
    let cell = BlockPos::new(8, 73, 8);
    let dirt =
      content.blocks.default_state(haiku_content::BlockKind::Dirt);
    for meshes in [9, 10] {
      let mut held = 0;
      for _ in 0..400 {
        let scene = gear_scene(&world, &player, &entities, &blocks);
        let counts = r.draw_world(&scene).counts;
        held = counts.meshes_held;
        if r.terrain_built() {
          assert_eq!(counts.sections_seen(), meshes);
          break;
        }
        assert!(r.terrain_progress() < 1.0, "a section is missing");
        std::thread::sleep(std::time::Duration::from_millis(10));
      }
      assert!(r.terrain_built(), "{held} of {meshes} meshes");
      assert_eq!(held, meshes);
      assert_eq!(r.terrain_progress(), 1.0);
      // A block in the air is a section more, asked for in the next frame.
      world
        .set_block(cell, dirt, haiku_world::SetBlockFlags::RAW)
        .expect("the cell is loaded");
    }
    r.begin_world();
    assert!(!r.terrain_built());
    assert_eq!(r.terrain_progress(), 0.0);
  }

  #[test]
  fn r583_a_frame_sends_off_a_whole_budget_of_mesh_jobs() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    // The 81 chunks in range each hold one section with a block, and the
    // ring around them is loaded, as their meshes need it.
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (-5..=5)
      .flat_map(|x| {
        (-5..=5).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let world = world_of(&chunks);
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let settings = RenderSettings {
      render_scale: 1,
      render_distance: 4,
      ..RenderSettings::default()
    };
    let mut r = Renderer::new(content, settings, 64, 48);
    let scene = gear_scene(&world, &player, &entities, &blocks);
    // Finished meshes are taken before the jobs of a frame are sent, so
    // all jobs of the first frame are still under way after it.
    r.draw_world(&scene);
    assert_eq!(r.workers.in_flight(), SUBMIT_BUDGET);
    // The other 17 go in the second frame. 32 a frame took three.
    r.draw_world(&scene);
    assert!(r.workers.in_flight() <= 81, "one job for each section");
    assert_eq!(r.terrain.next_stale(), None, "every section is asked for");
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r583_the_gpu_draws_the_sections_as_the_cpu_does(
  ) -> Result<(), GpuError> {
    both_ways_draw_a_floor(6_000)
  }

  /// Holds a floor of grass, water and a flower, seen from above at the tick
  /// `ticks` of the day clock, to one picture on both ways of drawing (R583,
  /// R718).
  fn both_ways_draw_a_floor(ticks: u64) -> Result<(), GpuError> {
    use haiku_content::{BlockKind, SmallFlower};
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let square: Vec<ChunkPos> = (-2..=2)
      .flat_map(|x| (-2..=2).map(move |z| ChunkPos::new(x, z)))
      .collect();
    let chunks: Vec<(ChunkPos, ChunkStatus)> =
      square.iter().map(|&pos| (pos, ChunkStatus::Full)).collect();
    let mut world = world_of(&chunks);
    // A floor of grass with a cell of water in it and a flower on it: a
    // face of each layer, of which two are tinted.
    let mut put = |x: i32, y: i32, z: i32, kind: BlockKind| {
      let state = content.blocks.default_state(kind);
      world
        .set_block(
          BlockPos::new(x, y, z),
          state,
          haiku_world::SetBlockFlags::RAW,
        )
        .expect("the cell is loaded");
    };
    for x in -4..=4 {
      for z in -4..=4 {
        put(x, 69, z, BlockKind::GrassBlock);
      }
    }
    put(-1, 69, 0, BlockKind::Water);
    put(1, 70, 0, BlockKind::Flower(SmallFlower::Poppy));
    for &pos in &square {
      world.finish_chunk(pos);
    }
    world.clock.set(ticks);
    // The player looks straight down, so that the floor fills the frame.
    let feet = Vec3::new(0.5, 70.0, 0.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    player.body.pitch = 90.0;
    player.body.prev_pitch = 90.0;
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut scene = gear_scene(&world, &player, &entities, &blocks);
    scene.hide_hand = true;
    let settings = RenderSettings {
      render_scale: 1,
      render_distance: 1,
      chunk_fade_seconds: 0.0,
      ..RenderSettings::default()
    };
    // On the CPU, on the GPU from the first mesh on, and on the GPU after
    // every mesh was built for the CPU.
    let mut frames = Vec::new();
    for (early, late) in [(false, false), (true, false), (false, true)] {
      let mut r = Renderer::new(content, settings, 320, 240);
      if early {
        r.use_gpu()?;
      }
      for _ in 0..400 {
        r.draw_world(&scene);
        r.compose();
        if r.terrain_built() {
          break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
      }
      assert!(r.terrain_built(), "the floor was never meshed");
      if late {
        r.use_gpu()?;
      }
      r.draw_world(&scene);
      r.compose();
      frames.push(r.framebuffer().color.clone());
    }
    let cpu = &frames[0];
    for gpu in &frames[1..] {
      let pairs = gpu.iter().zip(cpu);
      let near = pairs.filter(|(a, b)| apart(**a, **b) <= 3).count();
      // APPROX: at the edge of a texel the two paths may round apart.
      assert!(near * 100 >= cpu.len() * 95, "{near} of {}", cpu.len());
    }
    assert_eq!(frames[1], frames[2], "the same faces either way");
    Ok(())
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

  /// A frame of a dark world with a wing mount seven blocks before the
  /// player, or without one, drawn by the CPU or by the GPU, and the skin
  /// faces that it records in the world (R600).
  fn wing_frame(
    hung: bool,
    by_gpu: bool,
  ) -> Result<(Vec<u32>, usize), GpuError> {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (-2..=2)
      .flat_map(|x| {
        (-2..=2).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let mut world = world_of(&chunks);
    if hung {
      // It faces north, to the player, who looks south.
      let mount =
        content.blocks.default_state(haiku_content::BlockKind::WingMount);
      world
        .set_block(
          BlockPos::new(8, 72, 8),
          mount,
          haiku_world::SetBlockFlags::RAW,
        )
        .expect("the cell is loaded");
    }
    let feet = Vec3::new(8.5, 71.0, 0.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut scene = gear_scene(&world, &player, &entities, &blocks);
    scene.hide_hand = true;
    let settings = RenderSettings {
      render_scale: 1,
      render_distance: 1,
      chunk_fade_seconds: 0.0,
      ..RenderSettings::default()
    };
    let mut r = Renderer::new(content, settings, 160, 120);
    if by_gpu {
      r.use_gpu()?;
    }
    for _ in 0..400 {
      r.draw_world(&scene);
      r.compose();
      if r.terrain_built() {
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(r.terrain_built(), "the sections were never meshed");
    r.draw_world(&scene);
    r.compose();
    let faces = r.world_batch.faces().len();
    Ok((r.framebuffer().color.clone(), faces))
  }

  /// How many pixels of `a` and `b` are more than 3 steps apart (R600).
  fn unlike(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).filter(|(a, b)| apart(**a, **b) > 3).count()
  }

  #[test]
  fn r600_the_great_wings_are_in_the_frame_of_the_cpu(
  ) -> Result<(), GpuError> {
    let (hung, faces) = wing_frame(true, false)?;
    assert_eq!(faces, 12, "two wings of six faces");
    let (bare, none) = wing_frame(false, false)?;
    assert_eq!(none, 0, "nothing without the mount");
    // They are 7.5 blocks wide and some 8 away, so they fill a good part
    // of the view.
    let seen = unlike(&hung, &bare);
    assert!(seen > 300, "the wings cover {seen} pixels");
    Ok(())
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r600_the_great_wings_are_in_the_frame_of_the_gpu(
  ) -> Result<(), GpuError> {
    let (hung, faces) = wing_frame(true, true)?;
    assert_eq!(faces, 12, "two wings of six faces");
    let (bare, _) = wing_frame(false, true)?;
    let seen = unlike(&hung, &bare);
    assert!(seen > 300, "the wings cover {seen} pixels");
    // APPROX: at the edge of a texel the two paths may round apart.
    let (cpu, _) = wing_frame(true, false)?;
    let wrong = unlike(&hung, &cpu);
    assert!(wrong * 20 <= cpu.len(), "{wrong} of {}", cpu.len());
    Ok(())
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
  fn r586_a_frame_that_shows_the_same_keeps_the_paint_of_the_last() {
    let background = Rgb::from_hex(0x10_20_30);
    let hud = HudState::default();
    let mut r = cpu_renderer(2, 1);
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 1, false), "nothing is painted");
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.compose();
    let stamp = r.overlay.stamp();
    let red = vec![0xFF_00_00_u32, 0x10_20_30];
    assert_eq!(r.framebuffer().color, red);
    for _ in 0..2 {
      r.clear_gui_background(background);
      assert!(!r.paint_needed(None, &hud, 1, false), "nothing is new");
      r.compose();
      assert_eq!(r.framebuffer().color, red, "the paint is laid over");
      assert_eq!(r.overlay.stamp(), stamp, "it need not be sent again");
    }
    // Anything new has the frame painted: the screens, the scale of the
    // interface, a line of the HUD, and a tile that moves.
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 1, true));
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 2, false));
    let line = HudState {
      debug_left: vec!["60 FPS".to_string()],
      ..HudState::default()
    };
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &line, 1, false));
    r.overlay.note_moving();
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 1, false));
    // A paint that nobody asked about belongs to no key.
    r.clear_gui_background(background);
    r.gui(1).fill((1, 0, 1, 1), 0xFF_00_FF_00);
    r.compose();
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 1, false));
    r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
    r.compose();
    // A frame of a new size has an empty overlay.
    r.resize(3, 1);
    r.clear_gui_background(background);
    assert!(r.paint_needed(None, &hud, 1, false));
  }

  /// A Diamond Sword, enchanted or not. Without a pack its icon is a disc.
  fn sword(enchanted: bool) -> ItemStack {
    use haiku_content::{Enchantment, ToolKind, ToolMaterial};
    let content = Content::get();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);
    let sword = ItemStack::of(kind, 1, content);
    if !enchanted {
      return sword;
    }
    sword.with_enchants(vec![(Enchantment::Sharpness, 1)], content)
  }

  #[test]
  fn r590_the_shimmer_moves_in_frames_that_paint_nothing() {
    let background = Rgb::from_hex(0x10_20_30);
    let hud = HudState::default();
    // The frame of a sword at the moment `seconds`, which `draw_world` sets
    // in a frame with a world. Only the first frame paints.
    let frame_at = |r: &mut Renderer, sword: &ItemStack, seconds| {
      r.clear_gui_background(background);
      r.overlay.set_seconds(seconds);
      let painted = r.paint_needed(None, &hud, 1, false);
      if painted {
        r.gui(1).item(0, 0, sword);
      }
      r.compose();
      (painted, r.framebuffer().color.clone())
    };
    let mut plain = cpu_renderer(16, 16);
    let (_, still) = frame_at(&mut plain, &sword(false), 0.0);
    let (painted, later) = frame_at(&mut plain, &sword(false), 1.0);
    assert!(!painted && later == still, "a plain sword stands still");
    let mut r = cpu_renderer(16, 16);
    let mut seen = Vec::new();
    for (index, seconds) in [0.0, 0.5, 1.0, 1.5].into_iter().enumerate() {
      let (painted, shown) = frame_at(&mut r, &sword(true), seconds);
      assert_eq!(painted, index == 0, "one paint serves every frame");
      for (at, (&lit, &dark)) in shown.iter().zip(&still).enumerate() {
        if dark == background.to_u32() {
          assert_eq!(lit, dark, "texel {at} is not the sword's");
          continue;
        }
        // Every texel of the sword is lighter in blue, unless it is full.
        let blue = |colour: u32| colour & 0xFF;
        assert!(blue(lit) > blue(dark) || blue(dark) == 0xFF, "{at}");
      }
      assert!(!seen.contains(&shown), "it has moved at {seconds}");
      seen.push(shown);
    }
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r590_the_gpu_shows_the_shimmer_as_the_cpu_does() -> Result<(), GpuError>
  {
    // A picture that is set before the GPU starts, and one after it.
    let art = |colour: u32| {
      GlintArt::of(&PackImage::new(2, 1, vec![colour, 0xFF_40_20_80]))
    };
    let frame = |r: &mut Renderer, seconds: f64| {
      r.clear_gui_background(Rgb::from_hex(0x10_20_30));
      r.overlay.set_seconds(seconds);
      r.gui(2).item(1, 1, &sword(true));
      r.compose();
      r.framebuffer().color.clone()
    };
    let mut cpu = cpu_renderer(40, 40);
    let mut gpu = cpu_renderer(40, 40);
    cpu.set_glint(art(0xFF_C0_80_FF));
    gpu.set_glint(art(0xFF_C0_80_FF));
    gpu.use_gpu()?;
    for seconds in [0.0, 1.3, 7.9] {
      assert_eq!(frame(&mut gpu, seconds), frame(&mut cpu, seconds));
    }
    cpu.set_glint(art(0xFF_FF_FF_FF));
    gpu.set_glint(art(0xFF_FF_FF_FF));
    assert_eq!(frame(&mut gpu, 2.0), frame(&mut cpu, 2.0));
    Ok(())
  }

  /// A CPU renderer of 160 by 120 pixels with a pack whose Diamond Sword is
  /// dark grey in its left half and clear in the right one.
  fn sword_renderer() -> Renderer {
    let content = Content::get();
    let data: Vec<u8> = (0..256)
      .flat_map(|i| [0x30, 0x30, 0x30, if i % 16 < 8 { 0xFF } else { 0 }])
      .collect();
    let png = crate::texture_pack_image::encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &data,
    );
    let files = vec![("diamond_sword.png".to_string(), png)];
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
    Renderer::with_atlas(content, settings, 160, 120, atlas)
  }

  /// The frame that `r` draws at `seconds` of a player with a sword in the
  /// hand before a zombie with a helmet and a sword, and of a sword that
  /// lies between them, all of them enchanted or none. It is dark there, so
  /// no colour is near its full value.
  fn gear_frame(
    r: &mut Renderer,
    enchanted: bool,
    seconds: f64,
  ) -> Vec<u32> {
    use haiku_items::{BlockEntities, EquipmentSlot};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let feet = Vec3::new(8.5, 71.0, 0.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    *player.inventory.hand_mut(Hand::Main) = Some(sword(enchanted));
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let mut helmet = ItemStack::of(kind, 1, content);
    if enchanted {
      let safe = vec![(haiku_content::Enchantment::Protection, 1)];
      helmet = helmet.with_enchants(safe, content);
    }
    let mut mob = haiku_mobs::Mob::new(
      MobKind::Zombie,
      content,
      &mut haiku_core::Rng::new(3),
    );
    mob.clear_equipment();
    mob.equip(EquipmentSlot::Head, Some(helmet), content);
    mob.equip(EquipmentSlot::Mainhand, Some(sword(enchanted)), content);
    let mut entities = EntityStore::new(content);
    put_mob(&mut entities, mob, Vec3::new(8.5, 70.5, 3.5));
    let between = Vec3::new(9.5, 71.5, 2.5);
    entities.throw_item(sword(enchanted), between, Vec3::ZERO, None);
    let blocks = BlockEntities::new();
    let mut scene = gear_scene(&world, &player, &entities, &blocks);
    scene.seconds = seconds;
    r.draw_world(&scene);
    r.compose();
    r.framebuffer().color.clone()
  }

  /// What the shimmer adds to each channel of the pixels of `gear_frame`.
  fn shimmer_of(r: &mut Renderer, seconds: f64) -> Vec<[u32; 3]> {
    let dark = gear_frame(r, false, seconds);
    let lit = gear_frame(r, true, seconds);
    let channel = |colour: u32, shift: u32| (colour >> shift) & 0xFF;
    let added = |(&dark, &lit): (&u32, &u32)| {
      [16, 8, 0].map(|shift| {
        channel(lit, shift)
          .checked_sub(channel(dark, shift))
          .expect("the shimmer darkens nothing")
      })
    };
    dark.iter().zip(&lit).map(added).collect()
  }

  #[test]
  fn r650_a_shield_in_the_hand_is_a_body_and_shimmers_when_enchanted() {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut r = sword_renderer();
    let frame = |r: &mut Renderer, enchanted: bool| {
      let feet = Vec3::new(8.5, 71.0, 0.5);
      let mut player = Player::new(feet, GameMode::Survival, content);
      *player.inventory.hand_mut(Hand::Main) = Some(sword(false));
      let mut shield = ItemStack::of(ItemKind::Shield, 1, content);
      if enchanted {
        let lasting = vec![(haiku_content::Enchantment::Unbreaking, 1)];
        shield = shield.with_enchants(lasting, content);
      }
      *player.inventory.hand_mut(Hand::Off) = Some(shield);
      r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
      r.compose();
      r.framebuffer().color.clone()
    };
    let plain = frame(&mut r, false);
    assert_eq!(r.hand_batch.faces().len(), 5 * 6);
    assert!(r.hand_batch.triangles().is_empty(), "no plain box");
    let lit = frame(&mut r, true);
    assert!(r.hand_batch.faces().iter().all(|f| f.glint == Some(1)));
    assert!(plain != lit, "the shimmer is seen in the hand");
  }

  #[test]
  fn r590_the_shimmer_moves_over_what_is_enchanted_in_the_world() {
    let mut r = sword_renderer();
    let still = gear_frame(&mut r, false, 0.0);
    assert!(r.textured.triangles().iter().all(|t| !t.shimmers));
    assert!(r.hand_textured.triangles().iter().all(|t| !t.shimmers));
    assert!(r.world_batch.faces().iter().all(|f| f.glint.is_none()));
    let triangles = r.stats.triangles;
    let later = gear_frame(&mut r, false, 1.0);
    assert!(still == later, "nothing moves that is not enchanted");
    let first = shimmer_of(&mut r, 0.0);
    // The two swords that the world holds, the one in the hand, and the
    // six faces of the helmet.
    assert!(!r.textured.triangles().is_empty());
    assert!(r.textured.triangles().iter().all(|t| t.shimmers));
    assert!(!r.hand_textured.triangles().is_empty());
    assert!(r.hand_textured.triangles().iter().all(|t| t.shimmers));
    assert_eq!(r.world_batch.faces().len(), 6);
    assert!(r.world_batch.faces().iter().all(|f| f.glint == Some(1)));
    assert_eq!(r.stats.triangles, triangles, "no triangle more");
    let second = shimmer_of(&mut r, 1.0);
    assert!(first != second, "it moves");
    let lit = first.iter().filter(|added| added[2] > 0).count();
    assert!(lit > 200, "{lit} pixels shimmer");
    assert!(lit < first.len() / 2, "the sky does not: {lit}");
    // The built-in stripes add 31 or more to blue wherever they lie.
    let faint = first.iter().filter(|added| (1..31).contains(&added[2]));
    assert_eq!(faint.count(), 0, "the light does not depend on the place");
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r590_the_gpu_shimmers_in_the_world_as_the_cpu_does(
  ) -> Result<(), GpuError> {
    // One picture over items and another one over armour.
    let two = |colour: u32| {
      let other = 0xFF_40_20_80;
      PackImage::new(2, 2, vec![colour, other, other, colour])
    };
    let art =
      GlintArt::of(&two(0xFF_80_40_FF)).with_armour(&two(0xFF_FF_80_40));
    let mut cpu = sword_renderer();
    let mut gpu = sword_renderer();
    cpu.set_glint(art.clone());
    gpu.use_gpu()?;
    gpu.set_glint(art);
    for seconds in [0.0, 1.3, 7.9] {
      let want = shimmer_of(&mut cpu, seconds);
      let got = shimmer_of(&mut gpu, seconds);
      let lit = want.iter().filter(|added| added[2] > 0).count();
      assert!(lit > 200, "{lit} pixels shimmer");
      let pairs = got.iter().zip(&want);
      let wrong = pairs
        .filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > 2))
        .count();
      // APPROX: at the edge of a texel the two paths may round apart.
      assert!(wrong * 10 <= lit, "{wrong} of {lit} pixels at {seconds}");
    }
    Ok(())
  }

  #[test]
  fn r606_a_kept_world_is_the_frame_without_the_hand_and_the_hud() {
    use crate::world_picture::picture_of;
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let feet = Vec3::new(8.5, 71.0, 0.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut r = cpu_renderer(160, 120);
    let mut scene = gear_scene(&world, &player, &entities, &blocks);
    scene.hide_hand = true;
    r.draw_world(&scene);
    let bare = r.framebuffer().color.clone();
    let kept = |r: &mut Renderer| {
      r.take_world_shot(false).expect("there is no GPU")
    };
    assert!(kept(&mut r).is_none(), "nobody asked for that world");
    // The same moment with the hand in view and a HUD over it.
    scene.hide_hand = false;
    r.keep_world();
    r.draw_world(&scene);
    r.gui(1).fill((0, 0, 160, 60), 0xFF_FF_00_00);
    r.compose();
    assert_ne!(r.framebuffer().color, bare, "the frame shows them");
    let shot = kept(&mut r).expect("the world was kept");
    let picture = shot.picture().expect("it is on the CPU");
    let want =
      picture_of((160, 120), |x, y| bare[(y * 160 + x) as usize]);
    assert_eq!(picture, want);
    // One frame is kept for each time it is asked for, and given out once.
    assert!(kept(&mut r).is_none());
    r.draw_world(&scene);
    assert!(kept(&mut r).is_none());
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r606_both_ways_keep_the_same_world() -> Result<(), GpuError> {
    let mut cpu = sword_renderer();
    let mut gpu = sword_renderer();
    gpu.use_gpu()?;
    let mut pictures = Vec::new();
    for r in [&mut cpu, &mut gpu] {
      r.keep_world();
      gear_frame(r, false, 0.0);
      let shot = r.take_world_shot(true)?.expect("a world was kept");
      assert!(r.take_world_shot(true)?.is_none(), "it is given out once");
      pictures.push(shot.picture()?);
    }
    let pairs = pictures[1].texels().iter().zip(pictures[0].texels());
    let wrong = pairs.filter(|(a, b)| apart(**a, **b) > 8).count();
    // APPROX: at the edge of a texel the two paths may round apart.
    let all = pictures[0].texels().len();
    assert!(wrong * 20 <= all, "{wrong} of {all} pixels differ");
    Ok(())
  }

  #[test]
  #[should_panic(expected = "keeps the paint")]
  fn r586_painting_over_a_kept_paint_panics() {
    let hud = HudState::default();
    let mut r = cpu_renderer(2, 1);
    for _ in 0..2 {
      r.clear_gui_background(Rgb::from_hex(0));
      r.paint_needed(None, &hud, 1, false);
      r.gui(1).fill((0, 0, 1, 1), 0xFF_FF_00_00);
      r.compose();
    }
  }

  #[test]
  fn r586_the_hud_over_a_world_is_painted_for_something_new() {
    use haiku_core::DimensionId;
    use haiku_items::{BlockEntities, CompassTarget};
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let world = world_of(&[(ChunkPos::new(0, 0), ChunkStatus::Full)]);
    let mut player =
      Player::new(Vec3::new(8.5, 71.0, 0.5), GameMode::Survival, content);
    player.ticks_since_swing = 100;
    let target = CompassTarget {
      door: BlockPos::new(8, 70, 500),
      dimension: DimensionId::Overworld,
    };
    let compass = ItemStack::of(ItemKind::EnderCompass, 1, content)
      .with_compass(target, content);
    *player.inventory.hand_mut(Hand::Main) = Some(compass);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let hud = HudState::default();
    let mut r = cpu_renderer(240, 60);
    // Whether a frame of the player is painted, which it is when asked.
    let mut frame = |player: &Player| {
      let scene = gear_scene(&world, player, &entities, &blocks);
      r.clear_gui_background(Rgb::from_hex(0));
      let needed = r.paint_needed(Some(&scene), &hud, 1, false);
      if needed {
        r.draw_hud(&scene, &hud, 1);
      }
      r.compose();
      (needed, r.framebuffer().color.clone())
    };
    let (needed, first) = frame(&player);
    assert!(needed);
    assert!(first.iter().any(|&c| c != 0), "a HUD is painted");
    assert_eq!(frame(&player), (false, first.clone()));
    // The needle of the compass in the hotbar turns with the look.
    player.body.yaw = 180.0;
    player.body.prev_yaw = 180.0;
    let (needed, turned) = frame(&player);
    assert!(needed);
    assert_ne!(turned, first);
    assert_eq!(frame(&player), (false, turned.clone()));
    player.health = 9.0;
    let (needed, hurt) = frame(&player);
    assert!(needed);
    assert_ne!(hurt, turned);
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

  /// The frame that `r` draws at noon over a floor of a few stones, in a
  /// thunderstorm or in clear weather, seen from feet at the height and
  /// with the pitch of `view`. Unless the world is `lit` it is all dark, as
  /// a cave is. There is a block of ice over or under the feet at the
  /// height `ice`, if any, and the frame shows it when `drawn` sections are
  /// drawn (R587).
  fn cloud_frame(
    r: &mut Renderer,
    (storm, lit): (bool, bool),
    view: (f64, f32),
    ice: Option<i32>,
    drawn: u32,
  ) -> Vec<u32> {
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let chunks: Vec<(ChunkPos, ChunkStatus)> = (-1..=1)
      .flat_map(|x| {
        (-1..=1).map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect();
    let mut world = world_of(&chunks);
    world.clock.set(6_000);
    if lit {
      for &(at, _) in &chunks {
        world.finish_chunk(at);
      }
    }
    if storm {
      world.weather.rain_level = 1.0;
      world.weather.prev_rain_level = 1.0;
      world.weather.thunder_level = 1.0;
      world.weather.prev_thunder_level = 1.0;
    }
    if let Some(y) = ice {
      let ice = haiku_content::BlockKind::Ice;
      world
        .set_block(
          BlockPos::new(8, y, 8),
          content.blocks.default_state(ice),
          haiku_world::SetBlockFlags::RAW,
        )
        .expect("the cell is loaded");
    }
    let (feet, pitch) = view;
    let feet = Vec3::new(8.5, feet, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    player.body.pitch = pitch;
    player.body.prev_pitch = pitch;
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    let mut scene = gear_scene(&world, &player, &entities, &blocks);
    scene.hide_hand = true;
    for _ in 0..400 {
      r.draw_world(&scene);
      r.compose();
      if ice.is_none() || r.stats().sections_drawn == drawn {
        return r.framebuffer().color.clone();
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the ice was never drawn");
  }

  /// A renderer for `cloud_frame` with thick or flat clouds. The odd side
  /// of its frame has a middle pixel, which looks straight ahead, and a
  /// section does not fade in, so that its first frame is the last (R587).
  fn cloud_renderer(fancy: bool) -> Renderer {
    let settings = RenderSettings {
      render_scale: 1,
      chunk_fade_seconds: 0.0,
      fancy_clouds: fancy,
      ..RenderSettings::default()
    };
    Renderer::new(Content::get(), settings, 33, 33)
  }

  /// The middle pixel of `cloud_frame` in a thunderstorm, for a look
  /// straight up or down from `feet` (R587).
  fn storm_pixel(
    feet: f64,
    pitch: f32,
    ice: Option<i32>,
    drawn: u32,
  ) -> u32 {
    let mut r = cloud_renderer(true);
    let world = (true, true);
    cloud_frame(&mut r, world, (feet, pitch), ice, drawn)[16 * 33 + 16]
  }

  #[test]
  fn r587_the_mist_of_a_cloud_stays_out_of_the_dark() {
    // The eye is in the storm cloud over (8, 8), and looks level.
    let middle = |lit: bool| -> u32 {
      let mut r = cloud_renderer(true);
      cloud_frame(&mut r, (true, lit), (193.4, 0.0), None, 0)[16 * 33 + 16]
    };
    let outside = middle(true);
    assert_eq!(outside, 0x81_81_81, "white all round: {outside:06x}");
    let cave = middle(false);
    assert!(apart(cave, outside) > 0, "mist in a cave: {cave:06x}");
  }

  #[test]
  fn r587_ice_shows_before_a_cloud_and_not_behind_it() {
    // The storm of the world 1 has a cloud 7 blocks high over (8, 8), from
    // 192 to 199. The lowest section of the chunk holds a stone, which an
    // eye that looks down sees beside the ice.
    let above = storm_pixel(71.0, -90.0, None, 0);
    assert_eq!(above, 0x7A_7A_7A, "the underside: {above:06x}");
    let ice = storm_pixel(71.0, -90.0, Some(80), 1);
    assert_ne!(ice, above, "ice under the clouds, from below");
    let below = storm_pixel(229.0, 90.0, None, 0);
    assert_eq!(below, 0x7F_7F_7F, "the top: {below:06x}");
    let hidden = storm_pixel(229.0, 90.0, Some(180), 2);
    assert_eq!(hidden, below, "ice under the clouds, from above");
    let ice = storm_pixel(229.0, 90.0, Some(220), 2);
    assert_ne!(ice, below, "ice over the clouds, from above");
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r587_both_ways_draw_the_same_clouds() -> Result<(), GpuError> {
    // From below, from above, from the side and from inside, with ice
    // before the clouds and behind them, and once from a dark place. The
    // edges of the ice and of the sun may fall on another pixel, and a
    // channel may round another way.
    let scenes = [
      ((71.0, -90.0), Some(80), 1, true),
      ((229.0, 90.0), Some(180), 2, true),
      ((229.0, 90.0), Some(220), 2, true),
      ((71.0, -25.0), None, 0, true),
      ((184.0, 0.0), None, 0, true),
      ((190.4, 0.0), None, 0, true),
      ((195.0, 0.0), None, 0, true),
      ((195.0, 0.0), None, 0, false),
      ((240.0, 10.0), None, 0, true),
    ];
    for fancy in [true, false] {
      for storm in [true, false] {
        for (view, ice, drawn, lit) in scenes {
          let world = (storm, lit);
          let mut cpu = cloud_renderer(fancy);
          let want = cloud_frame(&mut cpu, world, view, ice, drawn);
          let mut gpu = cloud_renderer(fancy);
          gpu.use_gpu()?;
          let got = cloud_frame(&mut gpu, world, view, ice, drawn);
          let pairs = got.iter().zip(&want);
          let wrong = pairs.filter(|(a, b)| apart(**a, **b) > 3).count();
          assert!(
            wrong <= want.len() / 50,
            "{wrong} pixels differ from {view:?} with ice at {ice:?}, \
             fancy {fancy}, storm {storm}, lit {lit}"
          );
        }
      }
    }
    Ok(())
  }

  #[test]
  fn r592_the_sky_turns_under_a_menu_that_is_painted_once() {
    let hud = HudState::default();
    let mut r = cpu_renderer(64, 36);
    let fancy = r.settings.fancy_clouds;
    let biome = r.content.biome(PANORAMA_BIOME);
    let colours = (biome.sky_color, biome.fog_color);
    let sky_at = |seconds: f32| -> Vec<u32> {
      let mut fb = Framebuffer::new(64, 36);
      SkyRenderer::new(fancy).panorama(&mut fb, seconds, colours);
      fb.color
    };
    let (mut first, mut later) = (sky_at(0.0), sky_at(45.0));
    assert_ne!(first, later, "it has turned by a quarter");
    for sky in [&mut first, &mut later] {
      sky[..2].fill(0xFF_00_00);
    }
    r.draw_panorama(0.0);
    assert!(r.paint_needed(None, &hud, 1, true));
    r.gui(1).fill((0, 0, 2, 1), 0xFF_FF_00_00);
    r.compose();
    assert_eq!(r.framebuffer().color, first);
    let stamp = r.overlay.stamp();
    r.draw_panorama(45.0);
    assert!(!r.paint_needed(None, &hud, 1, false), "the same menu");
    r.compose();
    assert_eq!(r.framebuffer().color, later);
    assert_eq!(r.overlay.stamp(), stamp, "nothing is sent to the GPU");
    // The menu is gone, and so is its paint.
    r.draw_panorama(45.0);
    r.compose();
    assert_eq!(r.framebuffer().color, sky_at(45.0));
  }

  #[test]
  fn r592_the_sky_under_the_overlay_is_the_one_the_painter_draws() {
    let mut painted = cpu_renderer(64, 36);
    painted.clear_gui_background(BLACK);
    painted.gui(1).panorama(7.0);
    painted.compose();
    let mut under = cpu_renderer(64, 36);
    under.draw_panorama(7.0);
    under.compose();
    assert_eq!(under.framebuffer().color, painted.framebuffer().color);
  }

  #[test]
  #[ignore = "needs a GPU; run with --release and --ignored --nocapture"]
  fn r592_both_ways_draw_the_same_menu_sky() -> Result<(), GpuError> {
    let (width, height) = (1920, 1080);
    let mut cpu = cpu_renderer(width, height);
    let mut gpu = cpu_renderer(width, height);
    gpu.use_gpu()?;
    // A channel may round another way, and the edge of a cloud may fall on
    // the pixel beside it, as in a world.
    for (seconds, fancy) in [(0.0, true), (45.0, true), (101.5, false)] {
      for r in [&mut cpu, &mut gpu] {
        let settings = RenderSettings {
          fancy_clouds: fancy,
          ..r.settings
        };
        r.set_settings(settings);
        r.draw_panorama(seconds);
        r.gui(1).fill((900, 500, 100, 20), 0xFF_12_34_56);
        r.compose();
      }
      let want = &cpu.framebuffer().color;
      let pairs = gpu.framebuffer().color.iter().zip(want);
      let wrong = pairs.filter(|(a, b)| apart(**a, **b) > 3).count();
      assert!(
        wrong <= want.len() / 50,
        "{wrong} pixels differ at {seconds} s, fancy {fancy}"
      );
    }
    // What a frame of the title screen costs, with the wait for the GPU.
    for (way, r, frames) in [("CPU", &mut cpu, 5), ("GPU", &mut gpu, 60)] {
      let started = Instant::now();
      for frame in 0..frames {
        r.draw_panorama(frame as f32 / 60.0);
        if way == "GPU" {
          r.show_offscreen()?;
        }
      }
      let each = started.elapsed() / frames;
      println!("{way}: {each:?} a frame of {width} by {height}");
    }
    Ok(())
  }

  #[test]
  fn r587_only_the_overworld_has_clouds() {
    use haiku_core::{DimensionType, Rng};
    use haiku_items::BlockEntities;
    use haiku_mobs::EntityStore;
    use haiku_player::{GameMode, Player};
    let content = Content::get();
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let player = Player::new(feet, GameMode::Survival, content);
    let entities = EntityStore::new(content);
    let blocks = BlockEntities::new();
    for (dimension, clouds) in [
      (DimensionType::OVERWORLD, true),
      (DimensionType::NETHER, false),
      (DimensionType::END, false),
    ] {
      let heights = dimension.heights;
      let mut world = World::new_in(dimension, 1, Rng::new(1), content);
      let at = ChunkPos::new(0, 0);
      let mut chunk = haiku_world::Chunk::new(at, heights);
      chunk.status = ChunkStatus::Full;
      world.insert_chunk(chunk);
      let mut r = cpu_renderer(16, 12);
      r.draw_world(&gear_scene(&world, &player, &entities, &blocks));
      let made = r.clouds.holds_one();
      assert_eq!(made, clouds, "{:?}", world.dimension);
    }
  }

  #[test]
  fn r710_the_first_frame_of_a_world_makes_no_map_of_its_clouds() {
    let rules = haiku_core::DimensionType::OVERWORLD;
    let world = air_world(rules, 6_000, false);
    let view = (71.0, 90.0, -20.0);
    let mut r = cloud_renderer(true);
    // The map is under way on its own thread, as after `begin_sky`, until
    // the word is given.
    let (word, go) = std::sync::mpsc::channel();
    r.clouds.begin_after(world.seed, go);
    let (bare, _) = frame_of(&mut r, &world, view, 0);
    assert!(!r.clouds.holds_one(), "a frame has made a map");
    // The loading screen waits for it, though all of the land is there.
    r.terrain_idle = true;
    assert!(!r.terrain_built() && !r.near_built(2));
    word.send(()).expect("the thread waits for the word");
    for _ in 0..3_000 {
      r.clouds.settle();
      if !r.clouds.is_making() {
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(r.clouds.holds_one(), "the map was never made");
    r.terrain_idle = true;
    assert!(r.terrain_built() && r.near_built(2));
    // From then on the picture is that of a renderer that nobody told, which
    // makes the map in its first frame.
    let (clouded, _) = frame_of(&mut r, &world, view, 0);
    assert!(clouded != bare, "no cloud in the frame");
    let mut other = cloud_renderer(true);
    let (want, _) = frame_of(&mut other, &world, view, 0);
    assert!(clouded == want, "the clouds are other ones");
  }

  /// A world with the rules `rules` at the tick `ticks` of the day clock, in
  /// a thunderstorm or in clear weather: 25 chunks of air, lit by the sky,
  /// of which the nine in the middle can show a block (R617).
  fn air_world(
    rules: haiku_core::DimensionType,
    ticks: u64,
    storm: bool,
  ) -> World {
    let heights = rules.heights;
    let rng = haiku_core::Rng::new(1);
    let mut world = World::new_in(rules, 1, rng, Content::get());
    let places: Vec<ChunkPos> = (-2..=2)
      .flat_map(|x| (-2..=2).map(move |z| ChunkPos::new(x, z)))
      .collect();
    for &at in &places {
      world.insert_chunk(haiku_world::Chunk::new(at, heights));
    }
    for &at in &places {
      world.finish_chunk(at);
    }
    world.clock.set(ticks);
    if storm {
      world.weather.rain_level = 1.0;
      world.weather.prev_rain_level = 1.0;
      world.weather.thunder_level = 1.0;
      world.weather.prev_thunder_level = 1.0;
    }
    world
  }

  /// Someone who stands at (8.5, 8.5) with his feet at the height, and looks
  /// along the yaw and the pitch, of `view` (R617).
  fn stander(view: (f64, f32, f32)) -> haiku_player::Player {
    let (feet, yaw, pitch) = view;
    let mode = haiku_player::GameMode::Survival;
    let feet = Vec3::new(8.5, feet, 8.5);
    let mut player = haiku_player::Player::new(feet, mode, Content::get());
    player.body.yaw = yaw;
    player.body.prev_yaw = yaw;
    player.body.pitch = pitch;
    player.body.prev_pitch = pitch;
    player
  }

  /// The frame that `r` draws of `world` for `stander` with the `view`, once
  /// `drawn` sections are in it, and the camera that saw it (R617).
  fn frame_of(
    r: &mut Renderer,
    world: &World,
    view: (f64, f32, f32),
    drawn: u32,
  ) -> (Vec<u32>, Camera) {
    let player = stander(view);
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    let mut scene = gear_scene(world, &player, &entities, &blocks);
    scene.hide_hand = true;
    // Each world is another one, so no mesh of the last one is shown.
    r.begin_world();
    for _ in 0..400 {
      r.draw_world(&scene);
      r.compose();
      if r.stats().sections_drawn >= drawn {
        let cam = Camera::of(&scene, &r.settings);
        return (r.framebuffer().color.clone(), cam);
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{drawn} sections were never drawn");
  }

  #[test]
  fn r617_the_dream_is_one_evening_by_any_clock_and_in_any_storm() {
    use haiku_core::DimensionType;
    let mut r = cloud_renderer(true);
    let mut shot = |rules: DimensionType, ticks, storm, view| -> Vec<u32> {
      frame_of(&mut r, &air_world(rules, ticks, storm), view, 0).0
    };
    // From the lawn into the glow, from the pier in the sea, up to the heaps
    // before the moon, and down.
    for view in [
      (213.0, 90.0, 0.0),
      (204.0, 0.0, 0.0),
      (213.0, -90.0, -35.0),
      (213.0, 0.0, 60.0),
    ] {
      let first = shot(DimensionType::AETHER, 6_000, false, view);
      let others = [(18_000, false), (23_500, true), (6_000, true)];
      for (ticks, storm) in others {
        let here = shot(DimensionType::AETHER, ticks, storm, view);
        assert!(here == first, "at {ticks}, storm {storm}, from {view:?}");
      }
    }
    // The same changes are seen in the Overworld.
    let view = (71.0, 90.0, -10.0);
    let day = shot(DimensionType::OVERWORLD, 6_000, false, view);
    assert!(day != shot(DimensionType::OVERWORLD, 18_000, false, view));
    assert!(day != shot(DimensionType::OVERWORLD, 6_000, true, view));
  }

  #[test]
  fn r617_the_dream_has_a_closed_sea_and_heaps_over_the_island() {
    let world = air_world(haiku_core::DimensionType::AETHER, 6_000, false);
    let mut fancy = cloud_renderer(true);
    let mut fast = cloud_renderer(false);
    // Down from the lawn there is cloud in every pixel, and the sea has its
    // body with flat clouds too.
    let down = (213.0, 0.0, 90.0);
    let (sea, _) = frame_of(&mut fancy, &world, down, 0);
    assert!(fancy.frame.depth.iter().all(|&depth| depth > 0.0), "a hole");
    let (same, _) = frame_of(&mut fast, &world, down, 0);
    assert!(sea == same, "the sea of Fast is another one");
    // Over the horizon there are heaps, and with flat clouds the open sky.
    let up = (213.0, 0.0, -35.0);
    frame_of(&mut fancy, &world, up, 0);
    assert!(fancy.frame.depth.iter().any(|&depth| depth > 0.0), "no heap");
    frame_of(&mut fast, &world, up, 0);
    assert!(fast.frame.depth.iter().all(|&depth| depth == 0.0));
  }

  #[test]
  fn r617_overworld_nether_and_end_look_as_before() {
    use haiku_core::DimensionType;
    let sky = SkyRenderer::new(true);
    let map = CloudMap::of(1);
    let biome = Content::get().biome(Biome::Plains);
    let view = (100.0, 90.0, -20.0);
    let places =
      [DimensionType::OVERWORLD, DimensionType::NETHER, DimensionType::END];
    let mut r = cloud_renderer(true);
    for (ticks, storm) in
      [(6_000, false), (12_600, false), (12_600, true), (18_000, true)]
    {
      for rules in &places {
        let world = air_world(rules.clone(), ticks, storm);
        let (got, cam) = frame_of(&mut r, &world, view, 0);
        // What such a frame was made of before the dream came.
        let mut want = Framebuffer::new(33, 33);
        if rules.end_sky {
          sky.draw_end(&mut want, &cam, &EndMood::STILL);
        } else if !rules.has_skylight {
          want.clear(biome.fog_color);
        } else {
          let (rain, thunder) =
            (world.weather.rain(0.0), world.weather.thunder(0.0));
          let colours = (
            rain_sky(biome.sky_color, rain, thunder),
            rain_sky(biome.fog_color, rain, thunder),
          );
          let clock = &world.clock;
          sky.draw(&mut want, &cam, clock, rain, colours, 0.0);
          let clouds = CloudSky::of(0.0, (rain, thunder), clock, 0.0);
          CloudRays::new(&map, &clouds, cam.eye, true)
            .lit(openness(&world, cam.eye))
            .draw(&mut want, &cam);
        }
        // An evening that no rain hides is another one since R718.
        let home = rules.has_skylight && !rules.end_sky;
        let evening = home && ticks == 12_600 && !storm;
        let same = got == want.color;
        assert_eq!(same, !evening, "{ticks}, storm {storm}, in {rules:?}");
      }
    }
  }

  #[test]
  fn r617_the_ground_of_the_dream_hides_nothing() {
    let world = air_world(haiku_core::DimensionType::AETHER, 6_000, false);
    assert!(!in_open_air(&world, Vec3::new(8.5, 214.62, 8.5)));
    let land = air_world(haiku_core::DimensionType::OVERWORLD, 6_000, false);
    assert!(in_open_air(&land, Vec3::new(8.5, 214.62, 8.5)));
  }

  #[test]
  fn r617_the_sky_behind_the_maps_lies_under_the_overlay() {
    let sky_at = |seconds: f32| -> Vec<u32> {
      let mut fb = Framebuffer::new(64, 36);
      SkyRenderer::new(false).dream_panorama(&mut fb, seconds);
      fb.color
    };
    let mut r = cpu_renderer(64, 36);
    for seconds in [0.0, 45.0] {
      r.draw_dream_sky(seconds);
      r.gui(1).fill((0, 0, 2, 1), 0xFF_FF_00_00);
      r.compose();
      let mut want = sky_at(seconds);
      want[..2].fill(0xFF_00_00);
      assert!(r.framebuffer().color == want, "at {seconds} s");
    }
    assert!(sky_at(0.0) != sky_at(45.0), "it stands still");
  }

  /// The dream with a pillar of stone on each of `cells`, from the layer 209
  /// to 238. `stander` sees those about (-16, -16) with a yaw of 135, some
  /// 33 blocks away (R617).
  fn pillar_world(cells: &[(i32, i32)]) -> World {
    pillars_in(haiku_core::DimensionType::AETHER, 6_000, cells)
  }

  /// The pillars of `pillar_world` in the dimension `rules` at the tick
  /// `ticks` of the day clock (R718).
  fn pillars_in(
    rules: haiku_core::DimensionType,
    ticks: u64,
    cells: &[(i32, i32)],
  ) -> World {
    use haiku_content::{BlockKind, RockKind};
    let mut world = air_world(rules, ticks, false);
    let blocks = &Content::get().blocks;
    let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let raw = haiku_world::SetBlockFlags::RAW;
    for &(x, z) in cells {
      for y in 209..=238 {
        world
          .set_block(BlockPos::new(x, y, z), stone, raw)
          .expect("the cell is loaded");
      }
    }
    world
  }

  /// `cloud_renderer` with thick clouds and a haze that begins 28.8 blocks
  /// from the eye and has taken all at 32 (R617).
  fn hazy_renderer() -> Renderer {
    let mut r = cloud_renderer(true);
    let settings = RenderSettings {
      render_distance: 2,
      ..r.settings
    };
    r.set_settings(settings);
    r
  }

  #[test]
  fn r617_what_the_haze_has_taken_hides_neither_sky_nor_clouds() {
    let view = (213.0, 135.0, 0.0);
    let bare = pillar_world(&[]);
    // Their nearest edge is 32.5 blocks away.
    let stone = pillar_world(&[(-16, -16), (-16, -15), (-15, -16)]);
    let unlike = |r: &mut Renderer| -> usize {
      r.sky.hide_stars();
      let (open, _) = frame_of(r, &bare, view, 0);
      let (seen, _) = frame_of(r, &stone, view, 2);
      open.iter().zip(&seen).filter(|(a, b)| apart(**a, **b) > 1).count()
    };
    let clear = unlike(&mut cloud_renderer(true));
    assert!(clear > 20, "only {clear} pixels of stone with a wide view");
    assert_eq!(unlike(&mut hazy_renderer()), 0, "a shape in the sky");
  }

  /// How many pixels of two frames differ by more than 3 levels in a
  /// channel. Single precision rounds by less than that, but the edge of a
  /// cloud may fall on the pixel beside it (R617).
  fn unlike_pixels(a: &[u32], b: &[u32]) -> usize {
    far_pixels(a, b, 3)
  }

  /// How many pixels of two frames differ by more than `gap` levels in a
  /// channel (R718).
  fn far_pixels(a: &[u32], b: &[u32], gap: u32) -> usize {
    a.iter().zip(b).filter(|(a, b)| apart(**a, **b) > gap).count()
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r617_both_ways_draw_the_same_dream() -> Result<(), GpuError> {
    // From the pier in the sea, from the lawn into the glow, down and up,
    // from within the heaps and from over them, and with ice before the sea
    // and under it.
    let scenes = [
      ((204.0, 0.0, 0.0), None),
      ((213.0, 90.0, 0.0), None),
      ((213.0, 0.0, 90.0), None),
      ((213.0, -90.0, -35.0), None),
      ((260.0, 0.0, 10.0), None),
      ((300.0, 0.0, 60.0), None),
      ((230.0, 0.0, 90.0), Some(215)),
      ((230.0, 0.0, 90.0), Some(100)),
    ];
    for fancy in [true, false] {
      let mut cpu = cloud_renderer(fancy);
      let mut gpu = cloud_renderer(fancy);
      gpu.use_gpu()?;
      for (view, ice) in scenes {
        let rules = haiku_core::DimensionType::AETHER;
        let mut world = air_world(rules, 6_000, false);
        if let Some(y) = ice {
          let blocks = &Content::get().blocks;
          let ice = blocks.default_state(haiku_content::BlockKind::Ice);
          let raw = haiku_world::SetBlockFlags::RAW;
          world
            .set_block(BlockPos::new(8, y, 8), ice, raw)
            .expect("the cell is loaded");
        }
        let drawn = u32::from(ice.is_some());
        let (want, _) = frame_of(&mut cpu, &world, view, drawn);
        let (got, _) = frame_of(&mut gpu, &world, view, drawn);
        let wrong = unlike_pixels(&got, &want);
        assert!(
          wrong <= want.len() / 50,
          "{wrong} pixels differ from {view:?} with ice at {ice:?}, fancy \
           {fancy}"
        );
      }
    }
    Ok(())
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r617_both_ways_melt_the_same_land_into_the_sky(
  ) -> Result<(), GpuError> {
    // One pillar that the haze has taken whole, one on its edge, and three
    // that it has taken in part.
    let cells = [(-16, -16), (-16, -14), (-13, -14), (-16, -11), (-11, -16)];
    let world = pillar_world(&cells);
    let mut cpu = hazy_renderer();
    let mut gpu = hazy_renderer();
    gpu.use_gpu()?;
    for view in [
      (213.0, 135.0, 0.0),
      (204.0, 135.0, 0.0),
      (230.0, 135.0, 30.0),
    ] {
      let (want, _) = frame_of(&mut cpu, &world, view, 2);
      let (got, _) = frame_of(&mut gpu, &world, view, 2);
      let wrong = unlike_pixels(&got, &want);
      assert!(
        wrong <= want.len() / 50,
        "{wrong} pixels differ from {view:?}"
      );
    }
    Ok(())
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r617_both_ways_draw_the_same_sky_behind_the_maps(
  ) -> Result<(), GpuError> {
    let mut cpu = cpu_renderer(640, 360);
    let mut gpu = cpu_renderer(640, 360);
    gpu.use_gpu()?;
    for seconds in [0.0, 45.0, 101.5] {
      for r in [&mut cpu, &mut gpu] {
        r.draw_dream_sky(seconds);
        r.compose();
      }
      let want = &cpu.framebuffer().color;
      let wrong = unlike_pixels(&gpu.framebuffer().color, want);
      assert!(wrong <= want.len() / 50, "{wrong} differ at {seconds} s");
    }
    Ok(())
  }

  use crate::twilight_tones::TwilightTones;

  /// Lets it rain in `world` as hard as `level` says, from 0 to 1, without a
  /// storm (R718).
  fn let_it_rain(world: &mut World, level: f32) {
    world.weather.rain_level = level;
    world.weather.prev_rain_level = level;
  }

  #[test]
  fn r718_only_the_open_sky_of_the_overworld_has_an_evening() {
    use haiku_core::DimensionType;
    let player = stander((71.0, 90.0, 0.0));
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    for (rules, has_one) in [
      (DimensionType::OVERWORLD, true),
      (DimensionType::NETHER, false),
      (DimensionType::END, false),
      (DimensionType::AETHER, false),
    ] {
      let dark = !rules.has_skylight;
      let world = air_world(rules, 12_300, false);
      let scene = gear_scene(&world, &player, &entities, &blocks);
      let hour = hour_of(&scene, dark, 0.0, 0.5);
      assert_eq!(!hour.is_plain(), has_one, "{:?}", world.dimension);
      assert!(!hour.has_rain() && hour.shower.is_none());
      // In a fluid, in powder snow and for a blind player, and in full rain.
      assert!(hour_of(&scene, true, 0.0, 0.5).is_plain());
      assert!(hour_of(&scene, dark, 1.0, 0.5).is_plain());
    }
    let world = air_world(DimensionType::OVERWORLD, 6_000, false);
    let scene = gear_scene(&world, &player, &entities, &blocks);
    assert!(hour_of(&scene, false, 0.0, 0.5).is_plain(), "it is noon");
  }

  #[test]
  fn r718_the_evening_is_that_of_the_seed_of_the_world() {
    use haiku_core::DimensionType;
    let player = stander((71.0, 90.0, 0.0));
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    let mut world = air_world(DimensionType::OVERWORLD, 12_300, false);
    let mut colours = Vec::new();
    for (seed, day) in [(1, 0), (2, 0), (-77, 0), (1, 1)] {
      world.seed = seed;
      world.clock.set(day * 24_000 + 12_300);
      let mut scene = gear_scene(&world, &player, &entities, &blocks);
      scene.partial_tick = 0.25;
      let hour = hour_of(&scene, false, 0.0, 1.0);
      let want = TwilightTones::of(seed, &world.clock, 0.25, 0.0);
      assert_eq!(hour.twilight, want, "seed {seed}, day {day}");
      let tones = hour.twilight.expect("it is evening");
      assert!(!colours.contains(&tones.colours), "seed {seed}, day {day}");
      colours.push(tones.colours);
    }
  }

  #[test]
  fn r718_an_evening_stands_still_with_its_clock() {
    let player = stander((71.0, 90.0, 0.0));
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    // How far the clock has gone at a part of the game tick, and the mood.
    let at = |world: &World, partial: f32| -> (f32, SkyMood) {
      let mut scene = gear_scene(world, &player, &entities, &blocks);
      scene.partial_tick = partial;
      (clock_part(&scene), hour_of(&scene, false, 0.0, 1.0))
    };
    let rules = haiku_core::DimensionType::OVERWORLD;
    let mut world = air_world(rules, 11_500, false);
    let (part, going) = at(&world, 0.75);
    assert_eq!(part, 0.75, "it goes on between two ticks");
    assert!(going != at(&world, 0.0).1);
    // At a quarter of the pace a tick ends where the next one begins, and a
    // fast clock goes on as it did.
    world.clock.rate = 0.25;
    let (part, end) = at(&world, 1.0);
    assert_eq!(part, 0.25);
    world.tick_clock();
    assert_eq!(at(&world, 0.0).1, end);
    world.clock.rate = 20.0;
    assert_eq!(at(&world, 0.5).0, 0.5);
    // Stopped by the command, and then by the rule.
    world.clock.rate = 1.0;
    world.clock.paused = true;
    assert_eq!(at(&world, 0.75), at(&world, 0.0));
    world.clock.paused = false;
    world.rules.advance_time = false;
    assert_eq!(at(&world, 0.75), at(&world, 0.0));
  }

  #[test]
  fn r718_the_sky_over_the_sunset_is_orange_and_the_one_of_noon_is_not() {
    use haiku_core::DimensionType;
    let mut r = cloud_renderer(true);
    // The middle pixel looks level into the west, under the clouds.
    let mut middle = |ticks: u64, rain: f32| -> Rgb {
      let mut world = air_world(DimensionType::OVERWORLD, ticks, false);
      let_it_rain(&mut world, rain);
      let (frame, _) = frame_of(&mut r, &world, (71.0, 90.0, 0.0), 0);
      Rgb::from_hex(frame[16 * 33 + 16])
    };
    let dusk = middle(12_300, 0.0);
    assert!(dusk.r > 200 && dusk.r > dusk.b.saturating_add(90), "{dusk:?}");
    let noon = middle(6_000, 0.0);
    assert!(noon.b >= noon.r, "{noon:?}");
    // Half of the rain leaves half of it, and all of the rain nothing.
    let red = |c: Rgb| i32::from(c.r) - i32::from(c.b);
    let (half, wet) = (middle(12_300, 0.5), middle(12_300, 1.0));
    assert!(red(dusk) > red(half) && red(half) > red(wet), "{half:?}");
    assert!(red(wet) <= 0, "{wet:?}");
  }

  #[test]
  fn r718_the_twilight_comes_and_goes_without_a_jump() {
    let rules = haiku_core::DimensionType::OVERWORLD;
    // Each end of the evening and of the morning: the tick at which it is
    // not there, and one a thousandth of a tick away at which it is.
    let ends = [
      ((11_270, 0.0), (11_270, 0.001)),
      ((14_192, 0.0), (14_191, 0.999)),
      ((21_808, 0.0), (21_808, 0.001)),
      ((730, 0.0), (729, 0.999)),
    ];
    // Two pillars that the haze has taken and one that it has in part, with
    // clouds and sky behind them, and the open sky toward the sun.
    let pillars = [(-16, -16), (-16, -15), (-13, -14)];
    let none: &[(i32, i32)] = &[];
    let looks = [
      (&pillars[..], (213.0, 135.0, 0.0), 2),
      (none, (213.0, 90.0, -5.0), 0),
      (none, (100.0, -90.0, -5.0), 0),
    ];
    let mut r = hazy_renderer();
    for (without, with) in ends {
      for (cells, view, drawn) in looks {
        let [bare, seen] = [without, with].map(|(ticks, part)| {
          let mut world = pillars_in(rules.clone(), ticks, cells);
          world.clock.partial = part;
          let here = TwilightTones::of(1, &world.clock, 0.0, 0.0);
          assert_eq!(here.is_some(), part > 0.0, "tick {ticks} and {part}");
          frame_of(&mut r, &world, view, drawn).0
        });
        // The edge of the sun may fall on another pixel.
        let wrong = far_pixels(&bare, &seen, 2);
        assert!(wrong <= 2, "{wrong} jump at {without:?} from {view:?}");
      }
    }
  }

  #[test]
  fn r718_the_rain_takes_the_twilight_away_without_a_jump() {
    let sky = SkyRenderer::new(true);
    let map = CloudMap::of(1);
    let biome = Content::get().biome(Biome::Plains);
    let mut r = cloud_renderer(true);
    // The sun is a degree over the horizon, where its tint is strong.
    let rules = haiku_core::DimensionType::OVERWORLD;
    let mut world = air_world(rules, 11_900, false);
    for level in [0.999_999, 1.0] {
      let_it_rain(&mut world, level);
      for view in [(100.0, 90.0, -5.0), (100.0, -90.0, -20.0)] {
        let (got, cam) = frame_of(&mut r, &world, view, 0);
        // The frame in this rain as it was before there was a twilight.
        let colours = (
          rain_sky(biome.sky_color, level, 0.0),
          rain_sky(biome.fog_color, level, 0.0),
        );
        let clock = &world.clock;
        let mut want = Framebuffer::new(33, 33);
        sky.draw(&mut want, &cam, clock, level, colours, 0.0);
        let clouds = CloudSky::of(0.0, (level, 0.0), clock, 0.0);
        CloudRays::new(&map, &clouds, cam.eye, true)
          .lit(openness(&world, cam.eye))
          .draw(&mut want, &cam);
        let gap = u32::from(level < 1.0);
        let wrong = far_pixels(&got, &want.color, gap);
        assert_eq!(wrong, 0, "in rain of {level} from {view:?}");
      }
    }
  }

  #[test]
  fn r718_land_that_has_gone_into_an_evening_hides_no_cloud() {
    let view = (213.0, 135.0, 0.0);
    let stone = [(-16, -16), (-16, -15), (-15, -16)];
    let none: &[(i32, i32)] = &[];
    let mut r = hazy_renderer();
    r.sky.hide_stars();
    let mut shape = |ticks: u64| -> usize {
      let mut shot = |cells: &[(i32, i32)], drawn: u32| -> Vec<u32> {
        let rules = haiku_core::DimensionType::OVERWORLD;
        let world = pillars_in(rules, ticks, cells);
        frame_of(&mut r, &world, view, drawn).0
      };
      let (open, seen) = (shot(none, 0), shot(&stone, 2));
      far_pixels(&open, &seen, 1)
    };
    let day = shape(6_000);
    assert!(day > 20, "by day it stands there: {day}");
    assert_eq!(shape(12_300), 0, "a shape in the evening sky");
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r718_both_ways_draw_the_same_evening() -> Result<(), GpuError> {
    let rules = haiku_core::DimensionType::OVERWORLD;
    // Into the sunset and away from it, up through the clouds, from inside
    // of them and from over them, and past pillars that the fog takes.
    let cells = [(-16, -16), (-16, -14), (-13, -14), (-16, -11), (-11, -16)];
    let none: &[(i32, i32)] = &[];
    let looks = [
      (none, (71.0, 90.0, -15.0), 0),
      (none, (71.0, -90.0, -15.0), 0),
      (none, (71.0, 60.0, -50.0), 0),
      (none, (195.0, 90.0, 0.0), 0),
      (none, (240.0, 90.0, 10.0), 0),
      (none, (240.0, -90.0, 30.0), 0),
      (&cells[..], (213.0, 135.0, 0.0), 2),
      (&cells[..], (204.0, 135.0, 0.0), 2),
    ];
    // The hours of an evening and of a morning, and rain on its way.
    let hours = [
      (11_500, 0.0),
      (11_950, 0.0),
      (12_300, 0.0),
      (12_900, 0.0),
      (13_900, 0.0),
      (23_700, 0.0),
      (12_300, 0.5),
      (12_300, 1.0),
    ];
    for fancy in [true, false] {
      let mut cpu = hazy_renderer();
      let mut gpu = hazy_renderer();
      gpu.use_gpu()?;
      for r in [&mut cpu, &mut gpu] {
        let settings = RenderSettings {
          fancy_clouds: fancy,
          ..r.settings
        };
        r.set_settings(settings);
      }
      for (ticks, rain) in hours {
        for (cells, view, drawn) in looks {
          let mut world = pillars_in(rules.clone(), ticks, cells);
          let_it_rain(&mut world, rain);
          let (want, _) = frame_of(&mut cpu, &world, view, drawn);
          let (got, _) = frame_of(&mut gpu, &world, view, drawn);
          let wrong = unlike_pixels(&got, &want);
          assert!(
            wrong <= want.len() / 50,
            "{wrong} pixels differ from {view:?} at {ticks} in rain of \
             {rain}, fancy {fancy}"
          );
        }
      }
      // Nothing of it is left behind the menus.
      let evening = air_world(rules.clone(), 12_300, false);
      for r in [&mut cpu, &mut gpu] {
        frame_of(r, &evening, (71.0, 90.0, 0.0), 0);
        r.draw_panorama(0.0);
        r.compose();
      }
      let want = &cpu.framebuffer().color;
      let wrong = unlike_pixels(&gpu.framebuffer().color, want);
      assert!(wrong <= want.len() / 50, "{wrong} differ behind the menus");
    }
    Ok(())
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r718_both_ways_draw_the_same_land_at_dusk() -> Result<(), GpuError> {
    // The sun has gone under, the light is warm, and the water shows it.
    both_ways_draw_a_floor(12_300)
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r718_no_frame_at_dusk_ends_where_there_is_no_evening(
  ) -> Result<(), GpuError> {
    use haiku_content::BlockKind;
    use haiku_core::DimensionType;
    let mut cpu = cloud_renderer(true);
    let mut gpu = cloud_renderer(true);
    gpu.use_gpu()?;
    let same = |cpu: &Renderer, gpu: &Renderer, place: &str| {
      let want = &cpu.framebuffer().color;
      let wrong = unlike_pixels(&gpu.framebuffer().color, want);
      // APPROX: at the edge of a texel the two paths may round apart.
      assert!(wrong <= want.len() / 20, "{wrong} pixels differ {place}");
    };
    let view = (71.0, 90.0, 0.0);
    // An evening comes before each of them, so that one would be left over.
    let evening = air_world(DimensionType::OVERWORLD, 12_300, false);
    for kind in [BlockKind::Water, BlockKind::Lava, BlockKind::PowderSnow] {
      let mut world = air_world(DimensionType::OVERWORLD, 12_300, false);
      let state = Content::get().blocks.default_state(kind);
      let raw = haiku_world::SetBlockFlags::RAW;
      // The eye is 1.62 blocks up, in this cell.
      world
        .set_block(BlockPos::new(8, 72, 8), state, raw)
        .expect("the cell is loaded");
      for r in [&mut cpu, &mut gpu] {
        frame_of(r, &evening, view, 0);
        frame_of(r, &world, view, 1);
      }
      same(&cpu, &gpu, &format!("in {kind:?}"));
    }
    for rules in
      [DimensionType::NETHER, DimensionType::END, DimensionType::AETHER]
    {
      let place = format!("in {rules:?}");
      let world = air_world(rules, 12_300, false);
      for r in [&mut cpu, &mut gpu] {
        frame_of(r, &evening, view, 0);
        frame_of(r, &world, view, 0);
      }
      same(&cpu, &gpu, &place);
    }
    // A blind player, whose fog comes from no block.
    let effect = StatusEffect::Blindness;
    let mut player = stander(view);
    player.effects.add(haiku_player::EffectInstance::timed(effect, 0, 220));
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    let mut scene = gear_scene(&evening, &player, &entities, &blocks);
    scene.hide_hand = true;
    for r in [&mut cpu, &mut gpu] {
      r.draw_world(&scene);
      r.compose();
    }
    same(&cpu, &gpu, "for a blind player");
    Ok(())
  }

  use haiku_mobs::{
    BossBar, BossBarLook, Burst, BurstKind, EndSight, Halo, LightRay,
    LightRing,
  };

  /// The frame that `r` draws of `world` with `sight` in it, for `stander`
  /// with the `view`, once `drawn` sections are in it. The eye lies in a
  /// space with the drift `drift` (R646).
  fn sight_frame(
    r: &mut Renderer,
    world: &World,
    sight: Option<&EndSight>,
    view: (f64, f32, f32),
    (drawn, drift): (u32, Vec3),
  ) -> Vec<u32> {
    let player = stander(view);
    let entities = haiku_mobs::EntityStore::new(Content::get());
    let blocks = haiku_items::BlockEntities::new();
    let mut scene = gear_scene(world, &player, &entities, &blocks);
    scene.hide_hand = true;
    scene.sight = sight;
    scene.eye_drift = Drift {
      prev: drift,
      now: drift,
    };
    r.begin_world();
    for _ in 0..400 {
      r.draw_world(&scene);
      r.compose();
      if r.stats().sections_drawn >= drawn {
        return r.framebuffer().color.clone();
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{drawn} sections were never drawn");
  }

  /// A white round light with its middle at `at` (R646).
  fn white_light(at: Vec3) -> Halo {
    Halo {
      at,
      reach: 1.0,
      least: 0.0,
      rgb: Rgb::from_hex(0xFF_FF_FF),
      strength: 1.0,
    }
  }

  #[test]
  fn r646_the_still_end_is_drawn_as_it_always_was() {
    let world = air_world(haiku_core::DimensionType::END, 6_000, false);
    let mut r = cloud_renderer(true);
    for view in [(100.0, 0.0, 0.0), (100.0, 90.0, -40.0), (60.0, 0.0, 70.0)]
    {
      let rest = (0, Vec3::ZERO);
      let was = sight_frame(&mut r, &world, None, view, rest);
      let still = EndSight::default();
      assert_eq!(sight_frame(&mut r, &world, Some(&still), view, rest), was);
      let angry = EndSight {
        mood: EndMood::ANGER,
        ..EndSight::default()
      };
      assert_ne!(sight_frame(&mut r, &world, Some(&angry), view, rest), was);
    }
  }

  #[test]
  fn r646_a_light_shows_before_a_block_and_not_behind_it() {
    use haiku_content::{BlockKind, RockKind};
    let mut world = air_world(haiku_core::DimensionType::END, 6_000, false);
    let blocks = &Content::get().blocks;
    let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
    // A wall four blocks before the eye, which is at the height 101.62.
    for (x, y) in (5..=11).flat_map(|x| (99..=104).map(move |y| (x, y))) {
      let at = BlockPos::new(x, y, 12);
      world
        .set_block(at, stone, haiku_world::SetBlockFlags::RAW)
        .expect("the cell is loaded");
    }
    let mut r = cloud_renderer(true);
    let view = (100.0, 0.0, 0.0);
    let mut middle = |sight: Option<&EndSight>| -> u32 {
      let rest = (1, Vec3::ZERO);
      sight_frame(&mut r, &world, sight, view, rest)[16 * 33 + 16]
    };
    let lit = |z: f64| EndSight {
      halos: vec![white_light(Vec3::new(8.5, 101.62, z))],
      ..EndSight::default()
    };
    let bare = middle(None);
    assert_eq!(middle(Some(&lit(14.0))), bare, "the wall hides it");
    assert_eq!(middle(Some(&lit(11.0))), 0xFF_FF_FF, "it is before it");
  }

  #[test]
  fn r646_the_lights_lie_in_the_land_for_an_eye_that_drifts() {
    let world = air_world(haiku_core::DimensionType::END, 6_000, false);
    let mut r = cloud_renderer(true);
    let drift = Vec3::new(-4_194_304.0, 0.0, 160.0);
    let sight = |by: Vec3| EndSight {
      halos: vec![white_light(Vec3::new(8.0, 101.0, 14.0) + by)],
      rings: vec![LightRing {
        at: Vec3::new(8.5, 100.0, 8.5) + by,
        radius: 6.0,
        width: 1.0,
        slope: (0.0, 0.0),
        rgb: Rgb::from_hex(0xC2_2C_A0),
        strength: 0.7,
      }],
      ..EndSight::default()
    };
    let view = (100.0, 0.0, 10.0);
    let mut shot = |sight: EndSight, drift: Vec3| -> Vec<u32> {
      sight_frame(&mut r, &world, Some(&sight), view, (0, drift))
    };
    let here = shot(sight(Vec3::ZERO), Vec3::ZERO);
    let dark = shot(EndSight::default(), Vec3::ZERO);
    let lit = here.iter().zip(&dark).filter(|(a, b)| a != b).count();
    assert!(lit > 30, "only {lit} pixels are lit");
    let there = shot(sight(drift), drift);
    let off = here.iter().zip(&there).filter(|(a, b)| apart(**a, **b) > 1);
    assert_eq!(off.count(), 0);
  }

  /// Something of every light of the story round (8.5, 100, 20), in the mood
  /// `mood` (R646).
  fn every_light(mood: EndMood) -> EndSight {
    let blocks = &Content::get().blocks;
    let stone = haiku_content::BlockKind::Obsidian;
    let at = Vec3::new(8.5, 100.0, 20.0);
    let burst = |kind: BurstKind, age: f32| Burst {
      at: at + Vec3::new(0.0, 2.0, 0.0),
      kind,
      age,
      seed: 646,
    };
    EndSight {
      mood,
      motes: 1.0,
      rays: vec![LightRay {
        from: Vec3::new(-30.0, 130.0, 60.0),
        to: Vec3::new(9.0, 103.0, 18.0),
        half: 0.25,
        rgb: Rgb::from_hex(0x61_16_50),
        flow: Some(5.0),
      }],
      halos: vec![
        white_light(at + Vec3::new(3.0, 3.0, 0.0)),
        white_light(at + Vec3::new(-6.0, 1.0, 40.0)),
      ],
      rings: vec![LightRing {
        at,
        radius: 9.0,
        width: 1.5,
        slope: (0.1, -0.1),
        rgb: Rgb::from_hex(0xD0_7C_FF),
        strength: 0.8,
      }],
      bursts: vec![
        burst(BurstKind::Rubble(blocks.default_state(stone)), 6.0),
        burst(BurstKind::Dust, 20.0),
        burst(BurstKind::Embers, 9.0),
        burst(BurstKind::Shards, 9.0),
        burst(BurstKind::Sparks, 3.0),
      ],
      ..EndSight::default()
    }
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r646_both_ways_draw_the_same_lights() -> Result<(), GpuError> {
    use haiku_content::{BlockKind, RockKind};
    let mut world = air_world(haiku_core::DimensionType::END, 6_000, false);
    let blocks = &Content::get().blocks;
    let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
    // A floor under the lights and a pillar before them.
    let floor = (4..=12).flat_map(|x| (12..=28).map(move |z| (x, 99, z)));
    let pillar = (100..=106).map(|y| (7, y, 14));
    for (x, y, z) in floor.chain(pillar) {
      world
        .set_block(
          BlockPos::new(x, y, z),
          stone,
          haiku_world::SetBlockFlags::RAW,
        )
        .expect("the cell is loaded");
    }
    let mut cpu = cpu_renderer(320, 180);
    let mut gpu = cpu_renderer(320, 180);
    gpu.use_gpu()?;
    for r in [&mut cpu, &mut gpu] {
      let settings = RenderSettings {
        chunk_fade_seconds: 0.0,
        ..r.settings
      };
      r.set_settings(settings);
    }
    for mood in [EndMood::STILL, EndMood::ANGER, EndMood::WHITE] {
      for view in [(100.0, 0.0, 0.0), (108.0, 10.0, 30.0)] {
        let sight = every_light(mood);
        let rest = (2, Vec3::ZERO);
        let want = sight_frame(&mut cpu, &world, Some(&sight), view, rest);
        let got = sight_frame(&mut gpu, &world, Some(&sight), view, rest);
        let pairs = got.iter().zip(&want);
        let wrong = pairs.filter(|(a, b)| apart(**a, **b) > 2).count();
        // The edge of a stone or of a splinter may fall on the pixel beside.
        assert!(
          wrong <= want.len() / 50,
          "{wrong} pixels differ from {view:?} in {mood:?}"
        );
      }
    }
    Ok(())
  }

  #[test]
  fn r646_the_bars_are_painted_anew_only_when_one_changes() {
    let hers = |filled: i32, flash: u8| HudState {
      boss_bars: vec![BossBar {
        name: "Ender Dragon".to_owned(),
        look: BossBarLook::Locked { studs: 15, lock: 0 },
        filled,
        flash,
      }],
      boss_scale: 3,
      ..HudState::default()
    };
    let mut r = cpu_renderer(64, 36);
    let mut asks = |hud: &HudState| -> bool {
      r.draw_panorama(0.0);
      let asked = r.paint_needed(None, hud, 1, false);
      if asked {
        r.gui(1).fill((0, 0, 2, 1), 0xFF_FF_00_00);
      }
      r.compose();
      asked
    };
    assert!(asks(&hers(182, 0)), "the first one");
    for _ in 0..20 {
      assert!(!asks(&hers(182, 0)), "nothing has changed");
    }
    assert!(asks(&hers(182, 3)), "it is lit");
    assert!(asks(&hers(181, 3)), "a unit is gone");
    assert!(!asks(&hers(181, 3)));
    assert!(asks(&HudState::default()), "and so is the bar");
  }
}
