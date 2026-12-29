//! GpuGlint: the pictures of the shimmer over enchanted items and worn
//! armour in the world, as the shaders read them (R590).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::glint_art::{GlintArt, GLINT_SIDE};
use crate::gpu_device::GpuDevice;
use crate::gpu_layouts::GpuLayouts;
use crate::gpu_present::{new_texture, write_rows};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The format of the pictures: the byte order of `GlintArt::bytes`.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The bytes of a texel of the pictures.
const TEXEL_BYTES: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The light of the shimmer in the world: one picture for the items of the
/// textured batches and one for the skin faces of worn armour (R590).
///
/// The textures have the size of a `GlintArt` for good, so another resource
/// pack only writes their texels anew. Where the pictures lie at a moment
/// is in the frame uniform (`FrameUniform::with_glint`).
#[derive(Debug)]
pub(crate) struct GpuGlint {
  /// The picture over items and the group that binds it.
  items: (wgpu::Texture, wgpu::BindGroup),
  /// The picture over worn armour and wings and the group that binds it.
  armour: (wgpu::Texture, wgpu::BindGroup),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuGlint {
  /// The textures on `device`, black before the first `set`.
  pub(crate) fn new(
    device: &wgpu::Device,
    layouts: &GpuLayouts,
  ) -> GpuGlint {
    let picture = |label| {
      let size = (GLINT_SIDE, GLINT_SIDE);
      let (texture, view) = new_texture(device, label, size, FORMAT);
      let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &layouts.glint,
        entries: &[wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(&view),
        }],
      });
      (texture, group)
    };
    GpuGlint {
      items: picture("shimmer over items"),
      armour: picture("shimmer over armour"),
    }
  }

  /// Takes the light of `art`, once for each resource pack that is loaded.
  pub(crate) fn set(&self, gpu: &GpuDevice, art: &GlintArt) {
    let rows = (0, GLINT_SIDE);
    write_rows(gpu, &self.items.0, &art.bytes(), rows, TEXEL_BYTES);
    write_rows(gpu, &self.armour.0, &art.armour_bytes(), rows, TEXEL_BYTES);
  }

  /// The group of the picture over the items of a textured batch.
  pub(crate) fn items(&self) -> &wgpu::BindGroup {
    &self.items.1
  }

  /// The group of the picture over worn armour and wings.
  pub(crate) fn armour(&self) -> &wgpu::BindGroup {
    &self.armour.1
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
