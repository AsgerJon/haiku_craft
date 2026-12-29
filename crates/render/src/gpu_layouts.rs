//! GpuLayouts: the bind group layouts shared by the world pipelines.
//!
//! Group 0 is the frame uniform with what the hour and the weather make of
//! the frame (R710), group 1 the per-draw slot read at a dynamic offset,
//! group 2 the terrain textures (architecture section 8), and group 3 the
//! shimmer over enchanted things (R590).
//!
//! The passes that lay a triangle over the finished land have groups of
//! their own: that of the map of the clouds, which the clouds and the rain
//! share, and that of the depth of the land (R587, R710).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bind group index of the frame uniform.
pub(crate) const FRAME_GROUP: u32 = 0;

/// The bind group index of the per-draw slot.
pub(crate) const DRAW_GROUP: u32 = 1;

/// The bind group index of the terrain textures and tile table.
pub(crate) const TERRAIN_GROUP: u32 = 2;

/// The bind group index of the shimmer over enchanted items and armour
/// (R590). The device is asked for the default limits, which allow four
/// groups, so this is the last one.
pub(crate) const GLINT_GROUP: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The bind group layouts the world pipelines are built from.
#[derive(Debug)]
pub(crate) struct GpuLayouts {
  /// Group 0: the frame uniform, the uniforms of the twilight and of the
  /// showers, and the table of the cells of the clouds, in this order. Every
  /// world pass has it, and both stages may read all of it (R710).
  pub(crate) frame: wgpu::BindGroupLayout,
  /// Group 1: the per-draw slot, read at a dynamic offset.
  pub(crate) draw: wgpu::BindGroupLayout,
  /// Group 2: the atlas, the light map, the sampler, and the tile table.
  pub(crate) terrain: wgpu::BindGroupLayout,
  /// Group 3: the picture of the shimmer, read by the pipelines of the
  /// textured batches and of the skin faces (R590).
  pub(crate) glint: wgpu::BindGroupLayout,
  /// Group 0 of the passes of the clouds and of the rain: the uniform of the
  /// clouds, the cells, the lumps and the haze of their map, and the
  /// uniforms of the twilight and of the showers, in this order (R710).
  pub(crate) cloud_map: wgpu::BindGroupLayout,
  /// Group 1 of the pass of the clouds: the depth of the land (R587).
  pub(crate) cloud_land: wgpu::BindGroupLayout,
  /// Group 1 of the pass of the rain: the depth of the land, and the table
  /// of what falls where (R710).
  pub(crate) rain_land: wgpu::BindGroupLayout,
  /// Group 1 of the pass of the drops: their uniform, and the table of the
  /// columns about the eye. Group 0 is `frame` (R710).
  pub(crate) drops: wgpu::BindGroupLayout,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuLayouts {
  /// The layouts on `device`.
  pub(crate) fn new(device: &wgpu::Device) -> GpuLayouts {
    let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
    let frame =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frame"),
        entries: &[
          uniform_entry(0, both, false),
          uniform_entry(1, both, false),
          uniform_entry(2, both, false),
          texel_entry(3, both, wgpu::TextureSampleType::Uint),
        ],
      });
    let draw =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("draw"),
        entries: &[uniform_entry(0, both, true)],
      });
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let terrain =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("terrain"),
        entries: &[
          texture_entry(0, fragment),
          texture_entry(1, fragment),
          wgpu::BindGroupLayoutEntry {
            binding: 2,
            visibility: fragment,
            ty: wgpu::BindingType::Sampler(
              wgpu::SamplerBindingType::Filtering,
            ),
            count: None,
          },
          wgpu::BindGroupLayoutEntry {
            binding: 3,
            visibility: fragment,
            ty: wgpu::BindingType::Buffer {
              ty: wgpu::BufferBindingType::Storage { read_only: true },
              has_dynamic_offset: false,
              min_binding_size: None,
            },
            count: None,
          },
        ],
      });
    let glint =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("shimmer"),
        entries: &[texture_entry(0, fragment)],
      });
    let cloud_map =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud map"),
        entries: &[
          uniform_entry(0, fragment, false),
          texel_entry(1, fragment, wgpu::TextureSampleType::Uint),
          texel_entry(2, fragment, wgpu::TextureSampleType::Uint),
          texel_entry(3, fragment, wgpu::TextureSampleType::Uint),
          uniform_entry(4, fragment, false),
          uniform_entry(5, fragment, false),
        ],
      });
    let depth = || texel_entry(0, fragment, wgpu::TextureSampleType::Depth);
    let cloud_land =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud land"),
        entries: &[depth()],
      });
    let plain = wgpu::TextureSampleType::Float { filterable: false };
    let rain_land =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("rain land"),
        entries: &[depth(), texel_entry(1, fragment, plain)],
      });
    let drops =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("drops"),
        entries: &[
          uniform_entry(0, both, false),
          texel_entry(1, both, wgpu::TextureSampleType::Sint),
        ],
      });
    GpuLayouts {
      frame,
      draw,
      terrain,
      glint,
      cloud_map,
      cloud_land,
      rain_land,
      drops,
    }
  }
}

/// A uniform buffer entry at `binding`, optionally with a dynamic offset.
fn uniform_entry(
  binding: u32,
  visibility: wgpu::ShaderStages,
  dynamic: bool,
) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility,
    ty: wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Uniform,
      has_dynamic_offset: dynamic,
      min_binding_size: None,
    },
    count: None,
  }
}

/// A texture entry at `binding` that is read texel by texel, with no
/// sampler, as `sample_type` (R587, R710).
fn texel_entry(
  binding: u32,
  visibility: wgpu::ShaderStages,
  sample_type: wgpu::TextureSampleType,
) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility,
    ty: wgpu::BindingType::Texture {
      sample_type,
      view_dimension: wgpu::TextureViewDimension::D2,
      multisampled: false,
    },
    count: None,
  }
}

/// A filterable float texture entry at `binding`.
fn texture_entry(
  binding: u32,
  visibility: wgpu::ShaderStages,
) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility,
    ty: wgpu::BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Float { filterable: true },
      view_dimension: wgpu::TextureViewDimension::D2,
      multisampled: false,
    },
    count: None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn groups_are_numbered_frame_draw_terrain() {
    assert_eq!(FRAME_GROUP, 0);
    assert_eq!(DRAW_GROUP, 1);
    assert_eq!(TERRAIN_GROUP, 2);
    assert_eq!(GLINT_GROUP, 3);
  }
}
