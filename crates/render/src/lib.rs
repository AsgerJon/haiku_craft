//! Software rendering: rasterizer, chunk meshes, sky, fog, entity
//! models, HUD, bitmap font, GUI painting, and PNG screenshots.
//!
//! Contract: docs/architecture.md section 3.9.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// Keeps the declared dependency linked until a real import of it
// lands; delete the line once the crate imports from haiku_mobs
// (docs/architecture.md, Risks R33).
use haiku_mobs as _;

mod acquire_status;
mod adapter_report;
mod armour_sheet;
mod armour_texture;
mod bitmap_font;
mod boat_model;
mod camera;
mod chat_line_view;
mod chest_lid;
mod compass_art;
mod compass_needle;
mod creature_model;
mod display_pose;
mod eat_motion;
mod entity_model;
mod entity_range;
mod flat_batch;
mod flat_line;
mod flat_triangle;
mod fog;
mod framebuffer;
mod gpu_atlas;
mod gpu_device;
mod gpu_draw_uniform;
mod gpu_error;
mod gpu_flat;
mod gpu_frame;
mod gpu_grow_buffer;
mod gpu_layouts;
mod gpu_light;
mod gpu_pipeline;
mod gpu_present;
mod gpu_present_uniform;
mod gpu_probe;
mod gpu_sections;
mod gpu_shot;
mod gpu_skins;
mod gpu_sky;
mod gpu_sky_uniform;
mod gpu_surface;
mod gpu_target;
mod gpu_terrain;
mod gpu_textured;
mod gpu_world;
mod gpu_world_frame;
mod gui_painter;
mod hand_frame;
mod hud;
mod hud_state;
mod item_model;
mod light_map;
mod light_stream;
mod lod;
mod lod_cache;
mod mesh_builder;
mod mesh_need;
mod mesh_workers;
mod mob_held;
mod moving_tile;
mod overlay;
mod overlay_stage;
mod pedestal_draw;
mod potion_look;
mod pack_image;
mod range_section;
mod rasterizer;
mod render_counts;
mod render_parts;
mod render_settings;
mod render_stats;
mod render_timing;
mod renderer;
mod resource_pack_stack;
mod scene;
mod screen_effects;
mod screenshot;
mod screenshot_error;
mod section_mesh;
mod section_snapshot;
mod sheet_builder;
mod shown;
mod shulker_lid;
mod sign_face;
mod skin;
mod skin_error;
mod skin_face;
mod skin_faces;
mod skin_key;
mod skin_place;
mod skin_region;
mod sky_input;
mod sky_renderer;
mod small_entities;
mod stand_in;
mod surface_state;
mod surface_step;
mod target_readout;
mod texture_atlas;
mod texture_id;
mod texture_pack;
mod texture_pack_error;
mod texture_pack_image;
mod texture_pack_source;
mod textured_batch;
mod textured_draw;
mod textured_items;
mod textured_triangle;
mod ui_sprite;
mod vertex;
mod wing_model;
mod baby_model;
mod coat_model;
mod look_pictures;
mod mob_look;
mod end_portal_face;
mod sky_art;
mod sky_bodies;
mod gui_skin;
mod nine_slice;
mod pack_font;
mod pack_glyph;
mod window_art;
mod armour_looks;
mod dye_look;
mod item_layer;
mod look_tiles;
mod trim_look;
mod worn_piece;
mod stranded_sign;

pub use adapter_report::AdapterReport;
pub use camera::Camera;
pub use chat_line_view::ChatLineView;
pub use framebuffer::Framebuffer;
pub use gpu_error::GpuError;
pub use gpu_probe::probe_adapter;
pub use gui_painter::GuiPainter;
pub use hud_state::HudState;
pub use pack_image::PackImage;
pub use render_counts::RenderCounts;
pub use render_parts::RenderParts;
pub use render_settings::RenderSettings;
pub use render_stats::RenderStats;
pub use render_timing::RenderTiming;
pub use renderer::Renderer;
pub use resource_pack_stack::ResourcePackStack;
pub use scene::Scene;
pub use screenshot::write_png;
pub use screenshot_error::ScreenshotError;
pub use shown::Shown;
pub use skin::Skin;
pub use skin_error::SkinError;
pub use texture_atlas::TextureAtlas;
pub use texture_pack::{ArmourTextures, TexturePack};
pub use texture_pack_error::TexturePackError;
pub use ui_sprite::UiSprite;
pub use mob_look::MobLook;
pub use sky_art::SkyArt;
pub use armour_looks::ArmourLooks;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
