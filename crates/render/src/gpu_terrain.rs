//! GpuTerrain: the terrain pipelines, one per layer of the sections and
//! one for the textured batches.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RenderLayer;

use crate::gpu_atlas::GpuAtlas;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_light::GpuLight;
use crate::gpu_pipeline::{
  create_instanced_pipeline, create_pipeline, PipelineDesc,
};
use crate::gpu_sections::INSTANCE_BYTES;
use crate::gpu_textured::TEXTURED_QUAD_BYTES;
use crate::packed_faces::PACKED_VERTEX_BYTES;
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the terrain shader itself (`shader_source`).
const SHADER: &str = include_str!("shaders/terrain.wgsl");

/// The attributes of a packed vertex of a section, as `SectionIn` in the
/// shader reads them: position with shade, uv, tile with light and side,
/// and tint (R583, R683).
const SECTION_ATTRIBUTES: [wgpu::VertexAttribute; 4] =
  wgpu::vertex_attr_array![
    0 => Uint16x4,
    1 => Sint16x2,
    2 => Uint32,
    3 => Unorm8x4,
  ];

/// The attribute of the instance of a section: its corner from the eye
/// and its fade (R583).
const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 1] =
  wgpu::vertex_attr_array![4 => Float32x4];

/// The attributes of a textured quad, in the order of `QuadIn` in the
/// shader: the four corners, the uv of two corners each, tile, light,
/// shade, tint (R648). The device allows 16 (`wgpu::Limits::default`).
const TEXTURED_ATTRIBUTES: [wgpu::VertexAttribute; 10] =
  wgpu::vertex_attr_array![
    0 => Float32x3,
    1 => Float32x3,
    2 => Float32x3,
    3 => Float32x3,
    4 => Float32x4,
    5 => Float32x4,
    6 => Uint32,
    7 => Float32x2,
    8 => Float32,
    9 => Float32x3,
  ];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The terrain pipelines and the sampler the light map uses.
#[derive(Debug)]
pub(crate) struct GpuTerrain {
  /// Opaque layer: depth write, no blend.
  opaque: wgpu::RenderPipeline,
  /// Cutout layer: depth write, texels below half alpha are discarded.
  cutout: wgpu::RenderPipeline,
  /// Translucent layer: alpha blend, depth test without write.
  translucent: wgpu::RenderPipeline,
  /// The textured batches: as the cutout layer, with values that are not
  /// packed, since the batches are not bound to a section (R156), one
  /// instance for each quad (R648), and with the shimmer over enchanted
  /// items (R590).
  textured: wgpu::RenderPipeline,
  /// The filter of the light map, linear and clamped at the edges.
  sampler: wgpu::Sampler,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuTerrain {
  /// The four pipelines built on the shared `layouts`.
  pub(crate) fn new(
    device: &wgpu::Device,
    layouts: &GpuLayouts,
  ) -> GpuTerrain {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("terrain shader"),
      source: wgpu::ShaderSource::Wgsl(shader_source().into()),
    });
    let pipeline_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("terrain layout"),
        bind_group_layouts: &[
          Some(&layouts.frame),
          Some(&layouts.draw),
          Some(&layouts.terrain),
        ],
        immediate_size: 0,
      });
    // The sections do not know of the shimmer (R590).
    let textured_layout =
      device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("textured layout"),
        bind_group_layouts: &[
          Some(&layouts.frame),
          Some(&layouts.draw),
          Some(&layouts.terrain),
          Some(&layouts.glint),
        ],
        immediate_size: 0,
      });
    let vertex = wgpu::VertexBufferLayout {
      array_stride: PACKED_VERTEX_BYTES,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &SECTION_ATTRIBUTES,
    };
    let instance = wgpu::VertexBufferLayout {
      array_stride: INSTANCE_BYTES,
      step_mode: wgpu::VertexStepMode::Instance,
      attributes: &INSTANCE_ATTRIBUTES,
    };
    let desc = |label, fragment_entry, blend, depth_write| PipelineDesc {
      label,
      layout: &pipeline_layout,
      module: &module,
      vertex_entry: "vs_section",
      fragment_entry,
      vertex: vertex.clone(),
      topology: wgpu::PrimitiveTopology::TriangleList,
      blend,
      depth_write,
      depth_compare: wgpu::CompareFunction::Greater,
    };
    let opaque = create_instanced_pipeline(
      device,
      &desc("terrain opaque", "fs_opaque", None, true),
      &instance,
    );
    let cutout = create_instanced_pipeline(
      device,
      &desc("terrain cutout", "fs_cutout", None, true),
      &instance,
    );
    let translucent = create_instanced_pipeline(
      device,
      &desc(
        "terrain translucent",
        "fs_translucent",
        Some(wgpu::BlendState::ALPHA_BLENDING),
        false,
      ),
      &instance,
    );
    let textured = create_pipeline(
      device,
      &PipelineDesc {
        layout: &textured_layout,
        vertex_entry: "vs_main",
        vertex: wgpu::VertexBufferLayout {
          array_stride: TEXTURED_QUAD_BYTES,
          step_mode: wgpu::VertexStepMode::Instance,
          attributes: &TEXTURED_ATTRIBUTES,
        },
        ..desc("textured", "fs_textured", None, true)
      },
    );
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("light sampler"),
      address_mode_u: wgpu::AddressMode::ClampToEdge,
      address_mode_v: wgpu::AddressMode::ClampToEdge,
      address_mode_w: wgpu::AddressMode::ClampToEdge,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    GpuTerrain {
      opaque,
      cutout,
      translucent,
      textured,
      sampler,
    }
  }

  /// The group 2 bind group: atlas, light map, sampler, and tile table.
  pub(crate) fn texture_group(
    &self,
    device: &wgpu::Device,
    layouts: &GpuLayouts,
    atlas: &GpuAtlas,
    light: &GpuLight,
  ) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("terrain textures"),
      layout: &layouts.terrain,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(atlas.view()),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::TextureView(light.view()),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::Sampler(&self.sampler),
        },
        wgpu::BindGroupEntry {
          binding: 3,
          resource: atlas.tiles().as_entire_binding(),
        },
      ],
    })
  }

  /// The pipeline of `layer` of the sections.
  pub(crate) fn layer(&self, layer: RenderLayer) -> &wgpu::RenderPipeline {
    match layer {
      RenderLayer::Solid => &self.opaque,
      RenderLayer::Cutout => &self.cutout,
      RenderLayer::Translucent => &self.translucent,
    }
  }

  /// The pipeline of the textured batches.
  pub(crate) fn textured(&self) -> &wgpu::RenderPipeline {
    &self.textured
  }
}

/// The shader source: the figures of the look, the texts of the evening and
/// of the showers over the land, and then the terrain itself (R710).
fn shader_source() -> String {
  let texts = [SkyText::Twilight, SkyText::Shower, SkyText::Overhead];
  sky_shader(&texts, SHADER)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_terrain_shader_parses_and_is_valid() {
    let source = shader_source();
    let module =
      crate::gpu_pipeline::validated_wgsl("terrain.wgsl", &source);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    for wanted in [
      "vs_section",
      "vs_main",
      "fs_opaque",
      "fs_cutout",
      "fs_translucent",
      "fs_textured",
    ] {
      assert!(names.contains(&wanted), "no entry point {wanted}");
    }
  }

  #[test]
  fn r662_the_specks_of_a_portal_fit_the_section_and_their_shine() {
    // What the shader takes from the mesh and from the frame.
    for line in [
      format!("const PORTAL_SPAN: f32 = {}.0;", haiku_core::SECTION_SIZE),
      "const PORTAL_SPECKS: u32 = 9u;".to_string(),
      "tiles[in.tile].w == PORTAL_TILE".to_string(),
      "portal_colour(in.tint.xy * 255.0, in.rel, pixel)".to_string(),
      "layer.zw * (frame.fade_colour.w * PORTAL_SPAN)".to_string(),
    ] {
      assert!(SHADER.contains(&line), "the shader holds: {line}");
    }
    // The shine is what the specks come to on the average.
    let hues = [
      [0.10_f32, 0.62, 0.55],
      [0.14, 0.60, 0.32],
      [0.10, 0.34, 0.80],
      [0.66, 0.94, 0.88],
    ];
    let share = 9.0 / 256.0 * (0.35 + 0.65 * 0.5);
    let shine = [0.0059_f32, 0.0148, 0.0151];
    for (channel, want) in shine.into_iter().enumerate() {
      let sum: f32 = hues.iter().map(|hue| hue[channel]).sum();
      let mean = sum / 4.0 * share;
      assert!((mean - want).abs() < 2e-4, "channel {channel}: {mean}");
    }
  }

  #[test]
  fn r590_the_textured_shader_adds_the_shimmer_as_the_cpu_path_does() {
    use crate::glint_art::GLINT_SIDE;
    use crate::world_glint::TILE_GLINT;
    let start = SHADER.find("fn fs_textured").expect("the entry point");
    let (sections, textured) = SHADER.split_at(start);
    for line in [
      format!("const GLINT_SIDE: u32 = {GLINT_SIDE}u;"),
      format!("const TILE_GLINT: f32 = {TILE_GLINT:.1};"),
      "const SHIMMER_BIT: u32 = 0x80000000u;".to_string(),
    ] {
      assert!(SHADER.contains(&line), "the shader holds: {line}");
    }
    // Clear texels are cut out before, and the fog comes after the light.
    let steps = [
      "in.tile & ~SHIMMER_BIT",
      "shade_texel(face, LAST_CUTOUT_SHEET)",
      "discard;",
      "vec2<f32>(1.0)) * TILE_GLINT;",
      "floor(spot + frame.fog_flags.zw)",
      "vec2<i32>(place % vec2<u32>(GLINT_SIDE))",
      "min(colour + light.rgb, vec3<f32>(1.0));",
      "fog_mix(colour, in.rel, in.amounts.y, open_at(in))",
    ];
    let places: Vec<usize> = steps
      .iter()
      .map(|step| {
        textured
          .find(step)
          .unwrap_or_else(|| panic!("the shader holds: {step}"))
      })
      .collect();
    assert!(places.is_sorted(), "the order of the steps: {places:?}");
    // The layers of the sections read nothing of it.
    assert!(!sections.contains("textureLoad(glint"));
  }

  #[test]
  fn r713_the_shader_draws_the_evening_land_as_the_cpu_path_does() {
    // A place takes its light by the clouds over it, and a batch that at the
    // eye.
    for line in [
      "swell_of(depth_of(ready_over(rel)) - FALL_FROM);",
      "out.shade_over = -1.0;",
      "return light_in(EYE_LIGHT, level);",
      "return mix(dry, light_in(WET_LIGHT, level), shade_over);",
      "return fog_behind(frame.fade_colour.rgb, dir);",
      "return clamp(in.light.y / MAX_LEVEL, 0.0, 1.0);",
    ] {
      assert!(SHADER.contains(line), "the shader holds: {line}");
    }
    // The sky comes into the water before the fog.
    let start = SHADER.find("fn fs_translucent").expect("the entry point");
    let steps = [
      "shade_texel(in, LAST_SHEET)",
      "max(twilight.zenith.w, twilight.sun.w) > 0.0;",
      "tiles[in.tile].w == WATER_TILE",
      "water_face(colour, frame.fog_colour.rgb, dir, open);",
      "alpha = mix(alpha, 1.0, face.a);",
      "fog_mix(colour, in.rel, in.amounts.y, open), alpha);",
    ];
    let places: Vec<usize> = steps
      .iter()
      .map(|step| {
        SHADER[start..]
          .find(step)
          .unwrap_or_else(|| panic!("the shader holds: {step}"))
      })
      .collect();
    assert!(places.is_sorted(), "the order of the steps: {places:?}");
  }

  #[test]
  fn r713_every_shader_of_the_world_has_the_fog_of_the_evening() {
    // The batches, the creatures and the dragon have no light of the sky and
    // take the air by how open the sky is over the eye.
    let shaders = [
      (SHADER, "f32,"),
      (include_str!("shaders/flat.wgsl"), "twilight.halo.w;"),
      (include_str!("shaders/skin.wgsl"), "twilight.halo.w;"),
      (include_str!("shaders/dragon.wgsl"), "twilight.halo.w;"),
    ];
    for (source, open) in shaders {
      for line in [
        "if (twilight.zenith.w > 0.0 && frame.fog_flags.x < 0.5) {",
        "/ frame.fog_ramp.y;",
        "evening_fog(colour, fog_colour, dir, away, amount, open);",
        "mix(colour, fog_toward(rel), amount)",
        open,
      ] {
        assert!(source.contains(line), "it holds: {line}");
      }
    }
  }

  #[test]
  fn r648_the_textured_shader_unpacks_a_quad_in_the_corner_order() {
    for line in [
      crate::gpu_pipeline::corner_order_wgsl(),
      "var places = array<vec3<f32>, 4>(q.a, q.b, q.c, q.d);".to_string(),
      "q.uv_ab.xy, q.uv_ab.zw, q.uv_cd.xy, q.uv_cd.zw".to_string(),
      "let corner = order[index];".to_string(),
      "let rel = places[corner] + draw.origin.xyz;".to_string(),
      "out.uv = uvs[corner];".to_string(),
    ] {
      assert!(SHADER.contains(&line), "the shader holds: {line}");
    }
  }

  #[test]
  fn r683_the_section_shader_throws_away_what_looks_away() {
    let start = SHADER.find("fn vs_section").expect("the entry point");
    let end = SHADER.find("fn vs_main").expect("the entry point");
    let shift = crate::packed_faces::SIDE_SHIFT;
    assert!(SHADER.contains(&format!("const SIDE_SHIFT: u32 = {shift}u;")));
    // Only the sections have such faces.
    let call = "if (turned_away((v.word >> SIDE_SHIFT) & 7u, rel)) {";
    assert!(SHADER[start..end].contains(call));
    assert_eq!(SHADER.matches("turned_away(").count(), 2);
    // The rule, step by step as `r683_both_ways_throw_the_same_faces_away`
    // holds it against the CPU path.
    let steps = [
      "fn turned_away(side: u32, rel: vec3<f32>) -> bool {",
      "if (side == 0u) {",
      "var along = rel.y;",
      "if (side > 4u) {",
      "along = rel.x;",
      "} else if (side > 2u) {",
      "along = rel.z;",
      "if ((side & 1u) == 0u) {",
      "along = -along;",
      "return along <= 0.0;",
    ];
    let places: Vec<usize> = steps
      .iter()
      .map(|step| {
        SHADER
          .find(step)
          .unwrap_or_else(|| panic!("the shader holds: {step}"))
      })
      .collect();
    assert!(places.is_sorted(), "the order of the steps: {places:?}");
    assert!(places.iter().all(|&place| place < start));
  }

  #[test]
  fn r583_the_attributes_fill_their_vertices() {
    let total = |attributes: &[wgpu::VertexAttribute]| -> u64 {
      attributes.iter().map(|a| a.format.size()).sum()
    };
    assert_eq!(total(&TEXTURED_ATTRIBUTES), TEXTURED_QUAD_BYTES);
    assert_eq!(total(&SECTION_ATTRIBUTES), PACKED_VERTEX_BYTES);
    assert_eq!(total(&INSTANCE_ATTRIBUTES), INSTANCE_BYTES);
    // The two buffers of a section draw share the locations.
    let mut places: Vec<u32> = SECTION_ATTRIBUTES
      .iter()
      .chain(&INSTANCE_ATTRIBUTES)
      .map(|a| a.shader_location)
      .collect();
    places.dedup();
    assert_eq!(places, vec![0, 1, 2, 3, 4]);
  }
}
