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

mod adapter_report;
mod armour_texture;
mod bitmap_font;
mod camera;
mod chat_line_view;
mod chest_lid;
mod display_pose;
mod entity_model;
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
mod gpu_probe;
mod gpu_sections;
mod gpu_sky;
mod gpu_sky_uniform;
mod gpu_target;
mod gpu_terrain;
mod gpu_textured;
mod gpu_world;
mod gpu_world_frame;
mod gui_painter;
mod hud;
mod hud_state;
mod item_model;
mod light_map;
mod lod;
mod lod_cache;
mod mesh_builder;
mod mesh_workers;
mod pack_image;
mod rasterizer;
mod render_settings;
mod render_stats;
mod renderer;
mod resource_pack_stack;
mod scene;
mod screenshot;
mod screenshot_error;
mod section_mesh;
mod section_snapshot;
mod shulker_lid;
mod skin;
mod skin_error;
mod skin_faces;
mod skin_region;
mod sky_input;
mod sky_renderer;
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

pub use adapter_report::AdapterReport;
pub use camera::Camera;
pub use chat_line_view::ChatLineView;
pub use framebuffer::Framebuffer;
pub use gpu_error::GpuError;
pub use gpu_probe::probe_adapter;
pub use gui_painter::GuiPainter;
pub use hud_state::HudState;
pub use pack_image::PackImage;
pub use render_settings::RenderSettings;
pub use render_stats::RenderStats;
pub use renderer::Renderer;
pub use resource_pack_stack::ResourcePackStack;
pub use scene::Scene;
pub use screenshot::write_png;
pub use screenshot_error::ScreenshotError;
pub use skin::Skin;
pub use skin_error::SkinError;
pub use texture_atlas::TextureAtlas;
pub use texture_pack::TexturePack;
pub use texture_pack_error::TexturePackError;
pub use ui_sprite::UiSprite;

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
