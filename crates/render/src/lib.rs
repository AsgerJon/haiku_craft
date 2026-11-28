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

mod bitmap_font;
mod camera;
mod chat_line_view;
mod entity_model;
mod fog;
mod framebuffer;
mod gui_painter;
mod hud;
mod hud_state;
mod light_map;
mod mesh_builder;
mod mesh_workers;
mod rasterizer;
mod render_settings;
mod render_stats;
mod renderer;
mod scene;
mod screenshot;
mod screenshot_error;
mod section_mesh;
mod section_snapshot;
mod sky_renderer;
mod texture_atlas;
mod texture_id;
mod vertex;

pub use camera::Camera;
pub use chat_line_view::ChatLineView;
pub use framebuffer::Framebuffer;
pub use gui_painter::GuiPainter;
pub use hud_state::HudState;
pub use render_settings::RenderSettings;
pub use render_stats::RenderStats;
pub use renderer::Renderer;
pub use scene::Scene;
pub use screenshot::write_png;
pub use screenshot_error::ScreenshotError;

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
