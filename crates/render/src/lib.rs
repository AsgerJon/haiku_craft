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
mod archer_pose;
mod armour_sheet;
mod armour_texture;
mod biome_tint;
mod bitmap_font;
mod block_outline;
mod boat_model;
mod boss_bars;
mod burst_draw;
mod camera;
mod chat_line_view;
mod chest_lid;
mod clear_faces;
mod cloud_map;
mod cloud_puff;
mod cloud_rays;
mod cloud_sky;
mod cloud_veil;
mod cloud_walk;
mod compass_art;
mod compass_needle;
mod creature_model;
mod display_pose;
mod dream_look;
mod eat_motion;
mod entity_model;
mod entity_range;
mod face_order;
mod flat_batch;
mod flat_line;
mod flat_triangle;
mod fog;
mod frame_sizes;
mod framebuffer;
mod glow_batch;
mod glow_shapes;
mod glow_triangle;
mod gpu_atlas;
mod gpu_cloud_uniform;
mod gpu_clouds;
mod gpu_device;
mod gpu_dragon;
mod gpu_draw_uniform;
mod gpu_error;
mod gpu_flat;
mod gpu_frame;
mod gpu_grow_buffer;
#[allow(dead_code)] // R710: two layouts wait for the rain and the drops.
mod gpu_layouts;
mod gpu_light;
mod gpu_page;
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
mod effect_icon;
mod effect_look;
mod gui_painter;
mod hand_frame;
mod hud;
mod hud_state;
mod hud_view;
mod island;
mod item_model;
#[cfg(test)]
mod land_fixture;
mod light_map;
mod light_stream;
mod lod;
mod lod_cache;
mod map_colours;
mod mesh_builder;
mod mesh_need;
mod mesh_place;
mod mesh_range;
mod mesh_workers;
mod mob_held;
mod moving_tile;
mod overlay;
mod overlay_stage;
mod own_arms;
mod pedestal_draw;
mod potion_look;
mod pack_image;
mod paint_key;
mod packed_faces;
mod range_allocator;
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
mod shield_model;
mod ship_layer;
mod shown;
mod shulker_lid;
mod shulker_picture;
mod sight_draw;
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
mod sky_tones;
mod small_entities;
mod soul_draw;
mod stale_queue;
mod sweep_draw;
mod stand_in;
mod surface_state;
mod surface_step;
mod target_readout;
mod terrain_column;
mod terrain_grid;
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
mod view_frustum;
mod visible_section;
mod visible_terrain;
mod wing_model;
mod wing_gate;
mod wing_mount;
mod baby_model;
mod coat_model;
mod look_pictures;
mod mob_look;
mod sky_art;
mod sky_bodies;
mod gui_skin;
mod nine_slice;
mod pack_font;
mod pack_glyph;
mod window_art;
mod armour_looks;
mod arms_key;
mod arms_looks;
mod arms_model;
mod arms_page;
mod arms_set;
mod banner_draw;
mod banner_model;
mod dye_look;
mod item_layer;
mod look_tiles;
mod trim_look;
mod worn_piece;
mod stranded_sign;
mod totem_json;
mod totem_packs;
mod totem_painter;
mod totem_sounds;
mod glass_art;
mod glass_files;
mod glass_picture;
mod glint_art;
mod glint_marks;
mod glint_scroll;
mod gpu_glint;
mod world_glint;
mod book_texts;
mod gate_art;
mod tally_art;
mod tally_face;
mod tally_gate;
mod tally_group;
mod tally_halo;
mod tally_ink;
mod tally_look;
mod tally_marks;
mod tally_model;
mod tally_numbers;
mod tally_paint;
mod tally_part;
mod tally_pose;
mod tally_quad;
mod tally_shine;
mod tally_side;
mod tally_solid;
mod tally_tiles;
mod gpu_picture;
mod world_landscape;
mod world_picture;
mod world_shot;
mod island_look;
mod crystal_draw;
mod dragon_body_mesh;
mod dragon_bone_mesh;
mod dragon_draw;
mod dragon_hang;
mod dragon_heart_mesh;
mod dragon_hues;
mod dragon_joints;
mod dragon_kind;
mod dragon_look;
mod dragon_mesh;
mod dragon_net;
mod dragon_numbers;
mod dragon_part;
mod dragon_point;
mod dragon_sheet;
mod dragon_skull_mesh;
mod dragon_slot;
mod dragon_spine;
mod dragon_spot;
mod dragon_teeth_mesh;
mod dragon_wing_mesh;
mod fight_pictures;
mod net_piece;
mod shade_draw;
mod sight_pen;

// The evening sky, and the ground of the weather and the rainbows (R710;
// docs/sky_design.md, 8). The twilight is switched on (R718). The showers,
// the falling rain, the drops and the lightning are not built, so some of
// what is laid for them has no caller yet. Those are the modules that say so
// here; each of these words goes when its part is built.
#[allow(dead_code)] // R717: a bolt is not drawn yet.
mod bolt_draw;
mod cloud_light;
mod cloud_store;
mod cloud_touch;
mod gpu_cloud_table;
#[allow(dead_code)] // R716: the drops have no pass yet.
mod gpu_drops;
mod gpu_mood;
#[allow(dead_code)] // R715: the falling rain has no pass yet.
mod gpu_rain;
mod land_look;
mod light_pair;
#[allow(dead_code)] // R716: the drops ask it where their rain comes from.
mod overhead;
#[allow(dead_code)] // R715: the falling rain asks what falls where.
mod rain_climate;
#[allow(dead_code)] // R716: the drops ask for the roofs over the eye.
mod rain_columns;
#[allow(dead_code)] // R716: nothing falls about the eye yet.
mod rain_drops;
#[allow(dead_code)] // R715: no ray meets rain yet.
mod rain_met;
#[allow(dead_code)] // R715: the same.
mod rain_rays;
mod rainbow;
#[allow(dead_code)] // R711: nothing gathers yet.
mod shower;
#[allow(dead_code)] // R711: the same.
mod shower_sky;
#[allow(dead_code)] // R717: the figures of a bolt are for the processor.
mod sky_constants;
#[allow(dead_code)] // R717: there is no lightning in the picture yet.
mod sky_flash;
#[allow(dead_code)] // R711: `SkyMood::of` alone takes it.
mod sky_hour;
mod sky_look;
mod sky_mood;
mod twilight_colour;
mod twilight_keys;
mod twilight_tones;

pub use adapter_report::AdapterReport;
pub use camera::Camera;
pub use chat_line_view::ChatLineView;
pub use effect_icon::EffectIcon;
pub use effect_look::EffectLook;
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
pub use arms_looks::ArmsLooks;
pub use totem_packs::TotemPacks;
pub use glint_art::GlintArt;
pub use book_texts::BookTexts;
pub use world_landscape::default_world_picture;
pub use world_picture::{decode_world_picture, encode_world_picture};
pub use world_shot::WorldShot;
pub use island_look::IslandLook;
pub use skin_key::SkinKey;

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
