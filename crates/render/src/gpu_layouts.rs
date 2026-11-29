//! GpuLayouts: the bind group layouts shared by the world pipelines.
//!
//! Group 0 is the frame uniform, group 1 the per-draw slot read at a
//! dynamic offset, and group 2 the terrain textures (architecture
//! section 8).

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

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The three bind group layouts the world pipelines are built from.
#[derive(Debug)]
pub(crate) struct GpuLayouts {
  /// Group 0: the frame uniform, read by every world pass.
  pub(crate) frame: wgpu::BindGroupLayout,
  /// Group 1: the per-draw slot, read at a dynamic offset.
  pub(crate) draw: wgpu::BindGroupLayout,
  /// Group 2: the atlas, the light map, the sampler, and the tile table.
  pub(crate) terrain: wgpu::BindGroupLayout,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuLayouts {
  /// The three layouts on `device`.
  pub(crate) fn new(device: &wgpu::Device) -> GpuLayouts {
    let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
    let frame =
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frame"),
        entries: &[uniform_entry(0, both, false)],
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
    GpuLayouts {
      frame,
      draw,
      terrain,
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
  }
}
